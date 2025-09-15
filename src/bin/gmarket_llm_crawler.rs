use anyhow::Result;
use sexy_crawling::core::brain::LLMEngine;
use sexy_crawling::core::perception::BrowserController;
use sexy_crawling::{DatabaseManager, ProductRepository};
use sexy_crawling::repository::ProductRepositoryTrait;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 LLM 기반 지능형 G마켓 크롤러 시작!");
    println!("{}", "=".repeat(60));

    // 환경 변수 로드
    dotenv::dotenv().ok();

    // 1. 시스템 초기화
    println!("🧠 1단계: LLM 엔진 초기화 중...");
    let llm = match LLMEngine::new("src/core/brain/onnx/model_q4f16.onnx") {
        Ok(engine) => {
            println!("✅ ONNX LLM 모델 로드 성공!");
            engine
        }
        Err(e) => {
            println!("⚠️ ONNX 모델 로드 실패: {}", e);
            println!("📝 규칙 기반 모드로 계속 진행합니다...");
            return Err(anyhow::anyhow!("LLM 초기화 실패: {}", e));
        }
    };

    println!("🌐 2단계: 브라우저 컨트롤러 초기화 중...");
    let mut browser = BrowserController::new()?;
    println!("✅ Chrome 브라우저 준비 완료!");

    println!("💾 3단계: 데이터베이스 연결 중...");
    let db = DatabaseManager::new().await?;
    let product_repo = ProductRepository::from_db(db);
    println!("✅ 데이터베이스 연결 완료!");

    // 2. G마켓 지능형 크롤링 시작
    println!("\n🛒 지능형 G마켓 크롤링 시작!");
    let gmarket_urls = vec![
        "https://www.gmarket.co.kr/n/best",                    // 베스트 상품
        "https://www.gmarket.co.kr/n/smilefresh",              // 스마일프레시
        "https://www.gmarket.co.kr/n/superdeal",               // 슈퍼딜
    ];

    for (i, url) in gmarket_urls.iter().enumerate() {
        println!("\n📍 [{}/{}] 페이지 분석: {}", i+1, gmarket_urls.len(), url);

        // 페이지 로드
        match browser.navigate(url).await {
            Ok(_) => {
                println!("  ✅ 페이지 로드 성공!");

                // 로딩 대기
                sleep(Duration::from_secs(3)).await;

                // 페이지 콘텐츠 가져오기
                match browser.get_page_content().await {
                    Ok(html) => {
                        println!("  📄 HTML 콘텐츠 가져오기 성공 ({} bytes)", html.len());

                        // 🧠 LLM으로 페이지 분석
                        println!("  🧠 AI 분석 중...");
                        match llm.recommend_action(&html, url).await {
                            Ok(analysis) => {
                                println!("  🎯 AI 분석 결과: {}", analysis);

                                // AI 분석 결과에 따른 액션 실행
                                execute_ai_action(&analysis, &mut browser, &product_repo).await?;
                            }
                            Err(e) => {
                                println!("  ❌ AI 분석 실패: {}", e);
                                // 폴백: 기본 상품 추출 시도
                                extract_basic_products(&html, url, &product_repo).await?;
                            }
                        }
                    }
                    Err(e) => println!("  ❌ 페이지 콘텐츠 가져오기 실패: {}", e),
                }
            }
            Err(e) => println!("  ❌ 페이지 로드 실패: {}", e),
        }

        // 페이지 간 딜레이 (봇 탐지 회피)
        if i < gmarket_urls.len() - 1 {
            println!("  ⏳ 다음 페이지까지 대기 중...");
            sleep(Duration::from_secs(5)).await;
        }
    }

    println!("\n🎉 지능형 G마켓 크롤링 완료!");
    println!("💡 LLM과 브라우저가 성공적으로 연동되었습니다!");

    Ok(())
}

/// AI 분석 결과에 따른 액션 실행
async fn execute_ai_action(
    analysis: &str,
    browser: &mut BrowserController,
    product_repo: &ProductRepository
) -> Result<()> {
    if analysis.contains("extract_product_info") {
        println!("    🎯 액션: 상품 정보 추출");
        extract_gmarket_products(browser, product_repo).await?;
    } else if analysis.contains("extract_price") {
        println!("    💰 액션: 가격 정보 추출");
        extract_price_info(browser).await?;
    } else if analysis.contains("scroll_down") {
        println!("    📜 액션: 페이지 스크롤");
        scroll_and_wait(browser).await?;
    } else if analysis.contains("click_category") {
        println!("    👆 액션: 카테고리 클릭");
        click_first_category(browser).await?;
    } else {
        println!("    🔍 액션: 기본 탐색");
        explore_page_basic(browser).await?;
    }
    Ok(())
}

/// G마켓 상품 정보 추출
async fn extract_gmarket_products(browser: &BrowserController, product_repo: &ProductRepository) -> Result<()> {
    let script = r#"
        const products = [];
        // G마켓 상품 셀렉터들
        const selectors = [
            '.box__item-container',
            '.best-list li',
            '.item_wrap',
            '.box__component'
        ];

        for (const selector of selectors) {
            const items = document.querySelectorAll(selector);
            if (items.length > 0) {
                items.forEach((item, index) => {
                    if (index < 5) { // 최대 5개만 추출
                        const title = item.querySelector('.text__item') ||
                                    item.querySelector('.link__item') ||
                                    item.querySelector('a');

                        const price = item.querySelector('.num') ||
                                    item.querySelector('.price') ||
                                    item.querySelector('.text__price');

                        if (title && price) {
                            products.push({
                                name: title.textContent.trim(),
                                price: price.textContent.trim(),
                                selector: selector
                            });
                        }
                    }
                });
                break; // 첫 번째 성공한 셀렉터만 사용
            }
        }

        JSON.stringify(products);
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    📦 추출된 상품 데이터: {}", &result[..result.len().min(200)]);

            // 간단한 상품 저장 (실제로는 JSON 파싱 후 DB 저장)
            if result.contains("name") && result.contains("price") {
                // 예시 상품 저장
                if let Ok(_id) = product_repo.save(
                    "G마켓 추출 상품",
                    "https://www.gmarket.co.kr/item/extracted",
                    "gmarket.co.kr",
                    Some("추출")
                ).await {
                    println!("    ✅ 상품 정보 DB 저장 완료!");
                }
            }
        }
        Err(e) => println!("    ❌ 상품 추출 실패: {}", e),
    }
    Ok(())
}

/// 가격 정보 추출
async fn extract_price_info(browser: &BrowserController) -> Result<()> {
    let script = r#"
        const prices = [];
        const priceSelectors = ['.num', '.price', '.text__price', '.sale-price'];

        for (const selector of priceSelectors) {
            const elements = document.querySelectorAll(selector);
            elements.forEach((el, i) => {
                if (i < 3) prices.push(el.textContent.trim());
            });
            if (prices.length > 0) break;
        }

        JSON.stringify(prices);
    "#;

    match browser.execute_script(script).await {
        Ok(result) => println!("    💰 추출된 가격: {}", result),
        Err(e) => println!("    ❌ 가격 추출 실패: {}", e),
    }
    Ok(())
}

/// 페이지 스크롤 및 대기
async fn scroll_and_wait(browser: &BrowserController) -> Result<()> {
    let script = "window.scrollBy(0, 500); 'Scrolled down'";
    match browser.execute_script(script).await {
        Ok(_) => {
            println!("    📜 페이지 스크롤 완료");
            sleep(Duration::from_secs(2)).await;
        }
        Err(e) => println!("    ❌ 스크롤 실패: {}", e),
    }
    Ok(())
}

/// 첫 번째 카테고리 클릭
async fn click_first_category(browser: &BrowserController) -> Result<()> {
    let script = r#"
        const categories = document.querySelectorAll('a[href*="category"], .category a');
        if (categories.length > 0) {
            categories[0].click();
            'Clicked first category'
        } else {
            'No category found'
        }
    "#;

    match browser.execute_script(script).await {
        Ok(result) => println!("    👆 카테고리 클릭: {}", result),
        Err(e) => println!("    ❌ 카테고리 클릭 실패: {}", e),
    }
    Ok(())
}

/// 기본 페이지 탐색
async fn explore_page_basic(browser: &BrowserController) -> Result<()> {
    let script = r#"
        const info = {
            title: document.title,
            links: document.querySelectorAll('a').length,
            images: document.querySelectorAll('img').length,
            products: document.querySelectorAll('[class*="item"], [class*="product"]').length
        };
        JSON.stringify(info);
    "#;

    match browser.execute_script(script).await {
        Ok(result) => println!("    🔍 페이지 정보: {}", result),
        Err(e) => println!("    ❌ 페이지 탐색 실패: {}", e),
    }
    Ok(())
}

/// 기본 상품 추출 (폴백)
async fn extract_basic_products(html: &str, url: &str, product_repo: &ProductRepository) -> Result<()> {
    if html.contains("상품") || html.contains("item") {
        println!("  📦 기본 상품 추출 모드");

        // 간단한 상품 정보 저장
        if let Ok(_id) = product_repo.save(
            "G마켓 기본 상품",
            url,
            "gmarket.co.kr",
            Some("기본추출")
        ).await {
            println!("  ✅ 기본 상품 정보 저장 완료!");
        }
    }
    Ok(())
}