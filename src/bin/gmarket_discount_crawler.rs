use anyhow::Result;
use sexy_crawling::core::brain::LLMEngine;
use sexy_crawling::core::perception::BrowserController;
use sexy_crawling::{DatabaseManager, ProductRepository};
use sexy_crawling::repository::ProductRepositoryTrait;
use tokio::time::{sleep, Duration};
use serde_json::Value;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🛒 G마켓 할인 정보 수집 크롤러 시작!");
    println!("🎯 목표: G마켓에서 할인 상품 정보를 실제로 수집하기");
    println!("{}", "=".repeat(60));

    // 환경 변수 로드
    dotenv::dotenv().ok();

    // 1. 시스템 초기화
    println!("🧠 1단계: LLM 엔진 초기화 중...");
    let llm = LLMEngine::new("src/core/brain/onnx/model_q4f16.onnx")?;
    println!("✅ ONNX LLM 모델 로드 성공!");

    println!("🌐 2단계: 브라우저 컨트롤러 초기화 중...");
    let mut browser = BrowserController::new()?;
    println!("✅ Chrome 브라우저 준비 완료!");

    println!("💾 3단계: 데이터베이스 연결 중...");
    let db = DatabaseManager::new().await?;
    let product_repo = ProductRepository::from_db(db);
    println!("✅ 데이터베이스 연결 완료!");

    // 2. G마켓 할인 페이지들 탐색
    let discount_pages = vec![
        ("슈퍼딜", "https://www.gmarket.co.kr/n/superdeal"),
        ("베스트", "https://www.gmarket.co.kr/n/best"),
        ("타임딜", "https://www.gmarket.co.kr/n/timedeal"),
        ("오늘만특가", "https://www.gmarket.co.kr/n/todayspecial")
    ];

    let mut total_products = 0;
    let mut total_discounts = 0;

    for (page_name, url) in discount_pages.iter() {
        println!("\n🔍 [{}/{}] {} 페이지 탐색 중...",
                 discount_pages.iter().position(|(name, _)| name == page_name).unwrap() + 1,
                 discount_pages.len(),
                 page_name);

        match browser.navigate(url).await {
            Ok(_) => {
                println!("  ✅ {} 페이지 로드 성공: {}", page_name, url);
                sleep(Duration::from_secs(3)).await;

                // 🧠 LLM으로 페이지 분석
                match browser.get_page_content().await {
                    Ok(html) => {
                        println!("  📄 HTML 크기: {} bytes", html.len());

                        // AI가 할인 상품 페이지인지 분석
                        match llm.recommend_action(&html, url).await {
                            Ok(analysis) => {
                                println!("  🎯 AI 분석: {}", analysis);

                                // 할인 상품 추출 실행
                                let page_results = extract_discount_products(&browser, &product_repo, page_name).await?;
                                total_products += page_results.products;
                                total_discounts += page_results.discounts;

                                println!("  📊 이 페이지 결과: 상품 {}개, 할인 {}개", page_results.products, page_results.discounts);
                            }
                            Err(e) => println!("  ❌ AI 분석 실패: {}", e),
                        }
                    }
                    Err(e) => println!("  ❌ 페이지 콘텐츠 가져오기 실패: {}", e),
                }

                // 페이지 간 딜레이
                sleep(Duration::from_secs(5)).await;
            }
            Err(e) => println!("  ❌ {} 페이지 로드 실패: {}", page_name, e),
        }
    }

    // 3. 크롤링 완료 리포트
    println!("\n{}", "=".repeat(60));
    println!("🎉 G마켓 할인 정보 수집 완료!");
    println!("📊 최종 결과:");
    println!("  • 탐색한 페이지: {}개", discount_pages.len());
    println!("  • 수집한 총 상품: {}개", total_products);
    println!("  • 발견한 할인: {}개", total_discounts);

    if total_products > 0 {
        let discount_rate = (total_discounts as f64 / total_products as f64) * 100.0;
        println!("  • 할인율: {:.1}%", discount_rate);
        println!("  ✅ 할인 정보 수집이 성공적으로 완료되었습니다!");
    } else {
        println!("  ⚠️ 상품 정보를 찾지 못했습니다. 페이지 구조를 확인해주세요.");
    }

    Ok(())
}

#[derive(Debug)]
struct PageResults {
    products: u32,
    discounts: u32,
}

/// 할인 상품 추출
async fn extract_discount_products(
    browser: &BrowserController,
    product_repo: &ProductRepository,
    page_name: &str
) -> Result<PageResults> {
    println!("    🛒 할인 상품 추출 중...");

    let script = r#"
        (function() {
            const products = [];

            // G마켓 상품 셀렉터들 (할인 정보 포함)
            const productSelectors = [
                '.box__item-container',
                '.best-list li',
                '.item_wrap',
                '.deal-item',
                '.superdeal-item',
                '.box__component'
            ];

            for (const selector of productSelectors) {
                const items = document.querySelectorAll(selector);

                if (items.length > 0) {
                    console.log(`Found ${items.length} products with selector: ${selector}`);

                    items.forEach((item, index) => {
                        try {
                            // 상품명 추출
                            const titleSelectors = [
                                '.text__item', '.link__item', 'a[title]',
                                '.title', '.name', 'h3', 'h4', '.item-title'
                            ];
                            let title = '';
                            for (const tSel of titleSelectors) {
                                const titleEl = item.querySelector(tSel);
                                if (titleEl && titleEl.textContent.trim()) {
                                    title = titleEl.textContent.trim();
                                    break;
                                }
                            }

                            // 가격 정보 추출 (원가, 할인가)
                            const priceSelectors = [
                                '.num', '.price', '.text__price', '.sale-price',
                                '.price-value', '.current-price'
                            ];
                            let currentPrice = '';
                            let originalPrice = '';

                            // 현재 가격
                            for (const pSel of priceSelectors) {
                                const priceEl = item.querySelector(pSel);
                                if (priceEl && priceEl.textContent.trim()) {
                                    currentPrice = priceEl.textContent.trim();
                                    break;
                                }
                            }

                            // 원가 (할인 전 가격)
                            const originalSelectors = [
                                '.original-price', '.before-price', '.list-price',
                                '.text-decoration-line-through', '.line-through'
                            ];
                            for (const oSel of originalSelectors) {
                                const originalEl = item.querySelector(oSel);
                                if (originalEl && originalEl.textContent.trim()) {
                                    originalPrice = originalEl.textContent.trim();
                                    break;
                                }
                            }

                            // 할인율 추출
                            const discountSelectors = [
                                '.discount', '.rate', '.percent', '.sale-rate',
                                '.discount-rate', '[class*="percent"]'
                            ];
                            let discountRate = '';
                            for (const dSel of discountSelectors) {
                                const discountEl = item.querySelector(dSel);
                                if (discountEl && discountEl.textContent.trim()) {
                                    discountRate = discountEl.textContent.trim();
                                    break;
                                }
                            }

                            // URL 추출
                            let productUrl = '';
                            const linkEl = item.querySelector('a[href]');
                            if (linkEl && linkEl.href) {
                                productUrl = linkEl.href;
                            }

                            // 할인 상품 여부 확인
                            const isDiscounted = discountRate !== '' ||
                                                originalPrice !== '' ||
                                                item.textContent.includes('할인') ||
                                                item.textContent.includes('특가') ||
                                                item.textContent.includes('%');

                            // 유효한 상품 정보가 있는 경우
                            if (title && currentPrice) {
                                products.push({
                                    name: title.substring(0, 150),
                                    currentPrice: currentPrice.substring(0, 50),
                                    originalPrice: originalPrice.substring(0, 50),
                                    discountRate: discountRate.substring(0, 20),
                                    url: productUrl,
                                    isDiscounted: isDiscounted,
                                    category: selector,
                                    index: index
                                });
                            }
                        } catch (e) {
                            console.log(`Error processing item ${index}:`, e);
                        }
                    });

                    break; // 첫 번째 성공한 셀렉터에서 중단
                }
            }

            return {
                products: products,
                total_found: products.length,
                discount_count: products.filter(p => p.isDiscounted).length,
                page_title: document.title,
                page_url: window.location.href
            };
        })();
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            match serde_json::from_str::<Value>(&result) {
                Ok(json) => {
                    let empty_vec = vec![];
                    let products_array = json["products"].as_array().unwrap_or(&empty_vec);
                    let discount_count = json["discount_count"].as_u64().unwrap_or(0) as u32;

                    println!("    📦 추출된 상품: {}개", products_array.len());
                    println!("    💰 할인 상품: {}개", discount_count);

                    let mut saved_count = 0;
                    let mut discount_saved = 0;

                    for product in products_array.iter().take(10) { // 최대 10개만 저장
                        if let (Some(name), Some(current_price)) = (
                            product["name"].as_str(),
                            product["currentPrice"].as_str()
                        ) {
                            let is_discounted = product["isDiscounted"].as_bool().unwrap_or(false);
                            let discount_rate = product["discountRate"].as_str().unwrap_or("");
                            let original_price = product["originalPrice"].as_str().unwrap_or("");
                            let default_url = format!("https://www.gmarket.co.kr/{}/item{}", page_name, saved_count);
                            let product_url = product["url"].as_str().unwrap_or(&default_url);

                            // 상품 정보에 할인 정보 포함
                            let full_name = if is_discounted {
                                format!("[할인{}] {} (원가: {}, 현재: {})",
                                       discount_rate, name, original_price, current_price)
                            } else {
                                format!("{} (가격: {})", name, current_price)
                            };

                            match product_repo.save(
                                &full_name,
                                product_url,
                                "gmarket.co.kr",
                                Some(&format!("{}_{}", page_name, if is_discounted { "할인" } else { "일반" }))
                            ).await {
                                Ok(_) => {
                                    saved_count += 1;
                                    if is_discounted {
                                        discount_saved += 1;
                                        println!("    ✅ [{}] 할인상품 저장: {} - {}", saved_count, name, discount_rate);
                                    } else {
                                        println!("    ✅ [{}] 일반상품 저장: {} - {}", saved_count, name, current_price);
                                    }
                                }
                                Err(e) => println!("    ❌ 상품 저장 실패: {}", e),
                            }
                        }
                    }

                    Ok(PageResults {
                        products: saved_count,
                        discounts: discount_saved
                    })
                }
                Err(e) => {
                    println!("    ⚠️ JSON 파싱 실패: {}", e);
                    println!("    🔍 Raw result preview: {}", &result[..result.len().min(300)]);
                    Ok(PageResults { products: 0, discounts: 0 })
                }
            }
        }
        Err(e) => {
            println!("    ❌ JavaScript 실행 실패: {}", e);
            Ok(PageResults { products: 0, discounts: 0 })
        }
    }
}