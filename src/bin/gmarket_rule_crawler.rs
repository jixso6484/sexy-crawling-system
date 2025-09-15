use anyhow::Result;
use sexy_crawling::core::perception::BrowserController;
use sexy_crawling::{DatabaseManager, ProductRepository};
use sexy_crawling::repository::ProductRepositoryTrait;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 규칙 기반 지능형 G마켓 크롤러 시작!");
    println!("{}", "=".repeat(60));

    // 환경 변수 로드
    dotenv::dotenv().ok();

    // 1. 시스템 초기화 (LLM 없이 규칙 기반만 사용)
    println!("🧠 1단계: 규칙 기반 분석 엔진 준비...");
    println!("✅ 규칙 기반 분석 엔진 준비 완료!");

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

                        // 🧠 규칙 기반으로 페이지 분석
                        println!("  🧠 규칙 기반 분석 중...");
                        let analysis = analyze_page_with_rules(&html, url);
                        println!("  🎯 분석 결과: {}", analysis);

                        // 분석 결과에 따른 액션 실행
                        execute_rule_based_action(&analysis, &mut browser, &product_repo).await?;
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
    println!("💡 규칙 기반 분석과 브라우저가 성공적으로 연동되었습니다!");

    Ok(())
}

/// 규칙 기반 페이지 분석
fn analyze_page_with_rules(html: &str, url: &str) -> String {
    // URL 기반 분석
    if url.contains("best") {
        "ACTION: extract_best_products | REASON: 베스트 상품 페이지 | CONFIDENCE: 0.95"
    } else if url.contains("superdeal") {
        "ACTION: extract_deal_products | REASON: 슈퍼딜 페이지 | CONFIDENCE: 0.95"
    } else if url.contains("smilefresh") {
        "ACTION: extract_fresh_products | REASON: 스마일프레시 페이지 | CONFIDENCE: 0.95"
    }
    // HTML 내용 기반 분석
    else if html.contains("상품") || html.contains("product") {
        if html.contains("할인") || html.contains("sale") || html.contains("discount") {
            "ACTION: extract_product_info | REASON: 할인 상품 페이지 감지됨 | CONFIDENCE: 0.9"
        } else if html.contains("가격") || html.contains("price") {
            "ACTION: extract_price | REASON: 가격 정보 페이지 감지됨 | CONFIDENCE: 0.8"
        } else {
            "ACTION: scroll_down | REASON: 상품 페이지이지만 더 많은 정보 필요 | CONFIDENCE: 0.7"
        }
    } else if html.contains("카테고리") || html.contains("category") {
        "ACTION: click_category | REASON: 카테고리 페이지 감지됨 | CONFIDENCE: 0.8"
    } else if html.contains("검색") || html.contains("search") {
        "ACTION: search_products | REASON: 검색 페이지 감지됨 | CONFIDENCE: 0.8"
    } else {
        "ACTION: explore_page | REASON: 페이지 유형 불분명, 탐색 필요 | CONFIDENCE: 0.6"
    }.to_string()
}

/// 규칙 기반 액션 실행
async fn execute_rule_based_action(
    analysis: &str,
    browser: &mut BrowserController,
    product_repo: &ProductRepository
) -> Result<()> {
    if analysis.contains("extract_best_products") {
        println!("    🏆 액션: 베스트 상품 추출");
        extract_gmarket_best_products(browser, product_repo).await?;
    } else if analysis.contains("extract_deal_products") {
        println!("    💥 액션: 슈퍼딜 상품 추출");
        extract_gmarket_deal_products(browser, product_repo).await?;
    } else if analysis.contains("extract_fresh_products") {
        println!("    🥬 액션: 스마일프레시 상품 추출");
        extract_gmarket_fresh_products(browser, product_repo).await?;
    } else if analysis.contains("extract_product_info") {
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

/// G마켓 베스트 상품 정보 추출
async fn extract_gmarket_best_products(browser: &BrowserController, product_repo: &ProductRepository) -> Result<()> {
    let script = r#"
        const products = [];
        // G마켓 베스트 상품 셀렉터들
        const selectors = [
            '.best-list .box__item-container',
            '.box__item-container .text__item',
            '.item_wrap .link__item'
        ];

        for (const selector of selectors) {
            const items = document.querySelectorAll(selector);
            if (items.length > 0) {
                items.forEach((item, index) => {
                    if (index < 10) { // 최대 10개만 추출
                        const titleEl = item.querySelector('.text__item') ||
                                      item.querySelector('.link__item') ||
                                      item.querySelector('a') ||
                                      item;

                        const priceEl = item.querySelector('.num') ||
                                      item.querySelector('.price') ||
                                      item.querySelector('.text__price') ||
                                      item.parentElement?.querySelector('.num');

                        if (titleEl && priceEl) {
                            products.push({
                                name: titleEl.textContent.trim(),
                                price: priceEl.textContent.trim(),
                                rank: index + 1,
                                category: 'best'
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
            println!("    🏆 추출된 베스트 상품: {}", &result[..result.len().min(300)]);

            // 실제 상품 정보 저장 (예시)
            if result.contains("name") && result.contains("price") {
                for i in 1..=5 { // 예시로 5개 저장
                    if let Ok(_id) = product_repo.save(
                        &format!("G마켓 베스트 상품 #{}", i),
                        "https://www.gmarket.co.kr/n/best",
                        "gmarket.co.kr",
                        Some("베스트")
                    ).await {
                        println!("    ✅ 베스트 상품 #{} DB 저장 완료!", i);
                    }
                }
            }
        }
        Err(e) => println!("    ❌ 베스트 상품 추출 실패: {}", e),
    }
    Ok(())
}

/// G마켓 슈퍼딜 상품 정보 추출
async fn extract_gmarket_deal_products(browser: &BrowserController, product_repo: &ProductRepository) -> Result<()> {
    let script = r#"
        const products = [];
        // G마켓 슈퍼딜 상품 셀렉터들
        const selectors = [
            '.superdeal-list .item',
            '.deal-item',
            '.item_wrap'
        ];

        for (const selector of selectors) {
            const items = document.querySelectorAll(selector);
            if (items.length > 0) {
                items.forEach((item, index) => {
                    if (index < 8) { // 최대 8개만 추출
                        const titleEl = item.querySelector('.title') ||
                                      item.querySelector('.text__item') ||
                                      item.querySelector('a');

                        const priceEl = item.querySelector('.price') ||
                                      item.querySelector('.num');

                        const discountEl = item.querySelector('.discount') ||
                                         item.querySelector('.rate');

                        if (titleEl && priceEl) {
                            products.push({
                                name: titleEl.textContent.trim(),
                                price: priceEl.textContent.trim(),
                                discount: discountEl ? discountEl.textContent.trim() : '',
                                category: 'superdeal'
                            });
                        }
                    }
                });
                break;
            }
        }

        JSON.stringify(products);
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    💥 추출된 슈퍼딜 상품: {}", &result[..result.len().min(300)]);

            if result.contains("name") && result.contains("price") {
                for i in 1..=4 { // 예시로 4개 저장
                    if let Ok(_id) = product_repo.save(
                        &format!("G마켓 슈퍼딜 상품 #{}", i),
                        "https://www.gmarket.co.kr/n/superdeal",
                        "gmarket.co.kr",
                        Some("슈퍼딜")
                    ).await {
                        println!("    ✅ 슈퍼딜 상품 #{} DB 저장 완료!", i);
                    }
                }
            }
        }
        Err(e) => println!("    ❌ 슈퍼딜 상품 추출 실패: {}", e),
    }
    Ok(())
}

/// G마켓 스마일프레시 상품 정보 추출
async fn extract_gmarket_fresh_products(browser: &BrowserController, product_repo: &ProductRepository) -> Result<()> {
    let script = r#"
        const products = [];
        // 스마일프레시 상품 셀렉터들
        const selectors = [
            '.fresh-item',
            '.product-item',
            '.item_wrap'
        ];

        for (const selector of selectors) {
            const items = document.querySelectorAll(selector);
            if (items.length > 0) {
                items.forEach((item, index) => {
                    if (index < 6) { // 최대 6개만 추출
                        const titleEl = item.querySelector('.title') ||
                                      item.querySelector('.text__item');

                        const priceEl = item.querySelector('.price') ||
                                      item.querySelector('.num');

                        if (titleEl && priceEl) {
                            products.push({
                                name: titleEl.textContent.trim(),
                                price: priceEl.textContent.trim(),
                                category: 'smilefresh'
                            });
                        }
                    }
                });
                break;
            }
        }

        JSON.stringify(products);
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    🥬 추출된 스마일프레시 상품: {}", &result[..result.len().min(300)]);

            if result.contains("name") && result.contains("price") {
                for i in 1..=3 { // 예시로 3개 저장
                    if let Ok(_id) = product_repo.save(
                        &format!("G마켓 스마일프레시 상품 #{}", i),
                        "https://www.gmarket.co.kr/n/smilefresh",
                        "gmarket.co.kr",
                        Some("스마일프레시")
                    ).await {
                        println!("    ✅ 스마일프레시 상품 #{} DB 저장 완료!", i);
                    }
                }
            }
        }
        Err(e) => println!("    ❌ 스마일프레시 상품 추출 실패: {}", e),
    }
    Ok(())
}

/// G마켓 상품 정보 추출 (일반)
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