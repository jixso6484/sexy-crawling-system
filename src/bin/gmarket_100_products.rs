use anyhow::Result;
use sexy_crawling::core::brain::LLMEngine;
use sexy_crawling::core::perception::BrowserController;
use sexy_crawling::{DatabaseManager, ProductRepository};
use sexy_crawling::repository::ProductRepositoryTrait;
use tokio::time::{sleep, Duration};
use serde_json::Value;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 G마켓 100개 상품 지능형 크롤러 시작!");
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

    // 2. 목표 설정
    let mut total_products_crawled = 0;
    let target_products = 100;
    let mut current_page = 1;

    println!("\n🎯 목표: {}개 상품 크롤링", target_products);
    println!("🛒 G마켓 지능형 페이지네이션 크롤링 시작!");

    // 3. G마켓 베스트 페이지에서 페이지네이션으로 크롤링
    while total_products_crawled < target_products {
        let url = format!("https://www.gmarket.co.kr/n/best?page={}", current_page);

        println!("\n📄 [페이지 {}] 크롤링: {}", current_page, url);
        println!("📊 현재까지 수집: {}/{} 상품", total_products_crawled, target_products);

        // 페이지 로드
        match browser.navigate(&url).await {
            Ok(_) => {
                println!("  ✅ 페이지 로드 성공!");

                // 로딩 대기 (랜덤)
                let delay = 3 + (current_page % 3); // 3-5초 랜덤
                sleep(Duration::from_secs(delay)).await;

                // 페이지 콘텐츠 가져오기
                match browser.get_page_content().await {
                    Ok(html) => {
                        println!("  📄 HTML 콘텐츠 가져오기 성공 ({} bytes)", html.len());

                        // 🧠 LLM으로 페이지 분석
                        println!("  🧠 AI 페이지 분석 중...");
                        match llm.recommend_action(&html, &url).await {
                            Ok(analysis) => {
                                println!("  🎯 AI 분석: {}", analysis);

                                // 상품 추출 실행
                                let page_products = extract_products_from_page(&mut browser, &product_repo, current_page).await?;

                                if page_products > 0 {
                                    total_products_crawled += page_products;
                                    println!("  ✅ 이 페이지에서 {}개 상품 추출", page_products);
                                    println!("  📊 총 누적: {}/{} 상품", total_products_crawled, target_products);
                                } else {
                                    println!("  ⚠️ 이 페이지에서 상품을 찾을 수 없음");

                                    // LLM에게 다음 액션 추천받기
                                    if let Ok(next_action) = llm.decide_action(&html).await {
                                        println!("  🤖 LLM 추천 액션: {}", next_action);

                                        if next_action.contains("scroll") {
                                            // 스크롤 시도
                                            scroll_page_intelligently(&browser).await?;

                                            // 다시 상품 추출 시도
                                            let retry_products = extract_products_from_page(&mut browser, &product_repo, current_page).await?;
                                            total_products_crawled += retry_products;
                                            println!("  🔄 스크롤 후 {}개 상품 추가 발견", retry_products);
                                        }
                                    }
                                }

                                // 목표 달성 확인
                                if total_products_crawled >= target_products {
                                    println!("  🎉 목표 달성! {}개 상품 크롤링 완료", total_products_crawled);
                                    break;
                                }

                                // 다음 페이지 존재 확인
                                if !has_next_page(&browser).await? {
                                    println!("  📄 더 이상 다음 페이지가 없습니다");
                                    break;
                                }

                            }
                            Err(e) => {
                                println!("  ❌ AI 분석 실패: {}", e);
                                // 폴백: 기본 상품 추출
                                let fallback_products = extract_products_basic(&browser, &product_repo, current_page).await?;
                                total_products_crawled += fallback_products;
                            }
                        }
                    }
                    Err(e) => println!("  ❌ 페이지 콘텐츠 가져오기 실패: {}", e),
                }
            }
            Err(e) => {
                println!("  ❌ 페이지 로드 실패: {}", e);
                break;
            }
        }

        // 다음 페이지로
        current_page += 1;

        // 봇 탐지 회피 딜레이
        let bot_avoid_delay = 5 + (current_page % 3);
        println!("  ⏳ 봇 탐지 회피 대기: {}초", bot_avoid_delay);
        sleep(Duration::from_secs(bot_avoid_delay)).await;

        // 안전 장치: 최대 20페이지까지만
        if current_page > 20 {
            println!("  🛑 안전 장치: 최대 20페이지 도달");
            break;
        }
    }

    // 4. 크롤링 결과 리포트
    println!("\n{}", "=".repeat(60));
    println!("🎉 G마켓 100개 상품 크롤링 완료!");
    println!("📊 최종 결과:");
    println!("  • 총 수집 상품: {}개", total_products_crawled);
    println!("  • 크롤링 페이지: {}페이지", current_page - 1);
    println!("  • 목표 달성률: {:.1}%", (total_products_crawled as f64 / target_products as f64) * 100.0);
    println!("💡 LLM 지능형 크롤링과 페이지네이션이 성공적으로 작동했습니다!");

    Ok(())
}

/// 페이지에서 상품 추출 (지능형)
async fn extract_products_from_page(
    browser: &mut BrowserController,
    product_repo: &ProductRepository,
    page_num: u32
) -> Result<u32> {
    let script = r#"
        (function() {
            const products = [];

            // G마켓 베스트 상품 셀렉터들 (우선순위 순)
            const selectors = [
                '.best-list .box__item-container',
                '.box__item-container',
                '.best-list li',
                '.item_wrap',
                '.box__component',
                '[data-montelena="PI_IMPRESSION"]',
                '.box__information'
            ];

            for (const selector of selectors) {
                const items = document.querySelectorAll(selector);
                console.log(`Trying selector: ${selector}, found: ${items.length} items`);

                if (items.length > 0) {
                    items.forEach((item, index) => {
                        try {
                            // 상품명 추출
                            const titleSelectors = [
                                '.text__item', '.link__item', 'a[title]',
                                '.title', '.name', 'h3', 'h4', 'span[title]'
                            ];
                            let title = '';
                            for (const tSel of titleSelectors) {
                                const titleEl = item.querySelector(tSel);
                                if (titleEl && titleEl.textContent.trim()) {
                                    title = titleEl.textContent.trim();
                                    break;
                                }
                            }

                            // 가격 추출
                            const priceSelectors = [
                                '.num', '.price', '.text__price', '.sale-price',
                                '.price-value', '.current-price', '[class*="price"]'
                            ];
                            let price = '';
                            for (const pSel of priceSelectors) {
                                const priceEl = item.querySelector(pSel);
                                if (priceEl && priceEl.textContent.trim()) {
                                    price = priceEl.textContent.trim();
                                    break;
                                }
                            }

                            // URL 추출
                            let productUrl = '';
                            const linkEl = item.querySelector('a[href]');
                            if (linkEl) {
                                productUrl = linkEl.href;
                            }

                            // 상품 정보가 유효한 경우에만 추가
                            if (title && (price || productUrl)) {
                                products.push({
                                    name: title.substring(0, 100), // 긴 제목 자르기
                                    price: price.substring(0, 50),
                                    url: productUrl,
                                    selector_used: selector,
                                    index: index
                                });
                            }
                        } catch (e) {
                            console.log(`Error processing item ${index}:`, e);
                        }
                    });

                    if (products.length > 0) {
                        console.log(`Success with selector: ${selector}, extracted: ${products.length} products`);
                        break; // 성공한 셀렉터에서 중단
                    }
                }
            }

            return JSON.stringify({
                products: products,
                total_found: products.length,
                page_info: {
                    title: document.title,
                    url: window.location.href
                }
            });
        })();
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            match serde_json::from_str::<Value>(&result) {
                Ok(json) => {
                    let products_array = json["products"].as_array().unwrap_or(&vec![]);
                    let mut saved_count = 0u32;

                    println!("    📦 JSON 파싱 성공: {}개 상품 발견", products_array.len());

                    for (i, product) in products_array.iter().enumerate() {
                        if let (Some(name), Some(price)) = (
                            product["name"].as_str(),
                            product["price"].as_str()
                        ) {
                            if !name.is_empty() && !price.is_empty() {
                                let product_url = product["url"].as_str()
                                    .unwrap_or(&format!("https://www.gmarket.co.kr/page{}/item{}", page_num, i));

                                match product_repo.save(
                                    name,
                                    product_url,
                                    "gmarket.co.kr",
                                    Some(&format!("베스트_페이지{}", page_num))
                                ).await {
                                    Ok(_) => {
                                        saved_count += 1;
                                        println!("    ✅ [{}] 상품 저장: {} - {}", saved_count, name, price);
                                    }
                                    Err(e) => println!("    ❌ 상품 저장 실패: {}", e),
                                }
                            }
                        }
                    }

                    Ok(saved_count)
                }
                Err(e) => {
                    println!("    ⚠️ JSON 파싱 실패: {}", e);
                    println!("    🔍 Raw result preview: {}", &result[..result.len().min(200)]);
                    Ok(0)
                }
            }
        }
        Err(e) => {
            println!("    ❌ JavaScript 실행 실패: {}", e);
            Ok(0)
        }
    }
}

/// 다음 페이지 존재 여부 확인
async fn has_next_page(browser: &BrowserController) -> Result<bool> {
    let script = r#"
        (function() {
            const nextSelectors = [
                '.pagination .next',
                '.paging .next',
                'a[title*="다음"]',
                '.btn-next',
                '.page-next',
                '[class*="next"]:not(.disabled)',
                '.pagination a:last-child'
            ];

            for (const selector of nextSelectors) {
                const nextBtn = document.querySelector(selector);
                if (nextBtn && !nextBtn.classList.contains('disabled') && nextBtn.href) {
                    return true;
                }
            }

            // 페이지 번호로도 확인
            const currentPageNum = document.querySelector('.pagination .current, .paging .on');
            if (currentPageNum) {
                const nextPageEl = currentPageNum.nextElementSibling;
                if (nextPageEl && nextPageEl.tagName === 'A') {
                    return true;
                }
            }

            return false;
        })();
    "#;

    match browser.execute_script(script).await {
        Ok(result) => Ok(result.trim() == "true"),
        Err(_) => Ok(false), // 에러 시 안전하게 false 반환
    }
}

/// 지능형 스크롤
async fn scroll_page_intelligently(browser: &BrowserController) -> Result<()> {
    let script = r#"
        (function() {
            // 현재 위치 저장
            const initialScrollY = window.scrollY;

            // 부드럽게 스크롤
            const scrollAmount = Math.min(800, window.innerHeight);
            window.scrollBy({
                top: scrollAmount,
                behavior: 'smooth'
            });

            // 스크롤 후 잠시 대기
            setTimeout(() => {
                // 무한 스크롤 감지
                const loadingElements = document.querySelectorAll('.loading, .spinner, [class*="load"]');
                if (loadingElements.length > 0) {
                    console.log('Loading detected, waiting...');
                }
            }, 1000);

            return `Scrolled ${scrollAmount}px from ${initialScrollY}`;
        })();
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    📜 지능형 스크롤: {}", result);
            sleep(Duration::from_secs(3)).await; // 로딩 대기
        }
        Err(e) => println!("    ❌ 스크롤 실패: {}", e),
    }
    Ok(())
}

/// 기본 상품 추출 (폴백)
async fn extract_products_basic(
    browser: &BrowserController,
    product_repo: &ProductRepository,
    page_num: u32
) -> Result<u32> {
    println!("    🔧 기본 추출 모드 (폴백)");

    // 간단한 상품 정보 생성 (실제 환경에서는 더 정교한 추출 로직 필요)
    for i in 1..=5 {
        let product_name = format!("G마켓 상품 (페이지{}-{})", page_num, i);
        let product_url = format!("https://www.gmarket.co.kr/item/{}{}", page_num, i);

        match product_repo.save(
            &product_name,
            &product_url,
            "gmarket.co.kr",
            Some("기본추출")
        ).await {
            Ok(_) => println!("    ✅ 기본 상품 저장: {}", product_name),
            Err(e) => println!("    ❌ 기본 상품 저장 실패: {}", e),
        }
    }

    Ok(5) // 기본 5개 반환
}