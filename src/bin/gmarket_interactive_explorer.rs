use anyhow::Result;
use sexy_crawling::core::brain::LLMEngine;
use sexy_crawling::core::perception::BrowserController;
use tokio::time::{sleep, Duration};
use serde_json::Value;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 G마켓 대화형 탐색 크롤러 시작!");
    println!("🎯 목표: 정적 페이지가 아닌 실제 페이지 상호작용 테스트");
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

    // 2. G마켓 메인 페이지에서 시작
    let start_url = "https://www.gmarket.co.kr";
    println!("\n🏠 G마켓 메인 페이지로 이동: {}", start_url);

    match browser.navigate(start_url).await {
        Ok(_) => {
            println!("✅ 메인 페이지 로드 성공!");
            sleep(Duration::from_secs(3)).await;

            // 3. 메인 페이지 분석 및 상호작용 시작
            for step in 1..=10 {
                println!("\n🔍 [Step {}] 현재 페이지 분석 및 상호작용", step);

                // 현재 페이지 정보 가져오기
                match browser.get_page_content().await {
                    Ok(html) => {
                        println!("  📄 HTML 콘텐츠 크기: {} bytes", html.len());

                        // 현재 URL 확인
                        let current_url = get_current_url(&browser).await?;
                        println!("  🌐 현재 URL: {}", current_url);

                        // 🧠 LLM으로 페이지 분석 및 다음 액션 결정
                        println!("  🧠 AI가 페이지를 분석하고 다음 액션을 결정합니다...");
                        match llm.recommend_action(&html, &current_url).await {
                            Ok(analysis) => {
                                println!("  🎯 AI 분석 결과: {}", analysis);

                                // AI 추천에 따른 상호작용 실행
                                let success = execute_interactive_action(&analysis, &mut browser, &llm).await?;

                                if !success {
                                    println!("  ⚠️ 액션 실행 실패, 강제 탐색 시도");
                                    // 강제 액션: 실제로 뭔가 해보기
                                    perform_forced_interaction(&browser, step).await?;
                                }
                            }
                            Err(e) => {
                                println!("  ❌ AI 분석 실패: {}", e);
                                // 폴백: 기본 탐색
                                println!("  🔄 기본 탐색 모드로 전환");
                                explore_page_manually(&browser).await?;
                            }
                        }

                        // 페이지 변화 대기
                        sleep(Duration::from_secs(4)).await;

                        // 현재 상태 리포트
                        print_page_status(&browser).await?;
                    }
                    Err(e) => {
                        println!("  ❌ 페이지 콘텐츠 가져오기 실패: {}", e);
                        break;
                    }
                }

                // 단계별 딜레이 (봇 탐지 회피)
                let delay = 5 + (step % 3);
                println!("  ⏳ 다음 단계까지 {}초 대기...", delay);
                sleep(Duration::from_secs(delay as u64)).await;
            }

            // 4. 탐색 완료 리포트
            println!("\n{}", "=".repeat(60));
            println!("🎉 G마켓 대화형 탐색 완료!");
            println!("📊 최종 리포트:");

            let final_url = get_current_url(&browser).await?;
            println!("  • 시작 URL: {}", start_url);
            println!("  • 최종 URL: {}", final_url);
            println!("  • 탐색 단계: 10단계 완료");

            if final_url != start_url {
                println!("  ✅ 페이지 상호작용 성공! (페이지 이동 확인됨)");
            } else {
                println!("  ⚠️ 같은 페이지에 머물러 있음 (추가 디버깅 필요)");
            }

            println!("💡 LLM 기반 동적 페이지 탐색이 완료되었습니다!");
        }
        Err(e) => {
            println!("❌ 메인 페이지 로드 실패: {}", e);
            return Err(e);
        }
    }

    Ok(())
}

/// 강제 상호작용 수행 (실제 액션 보장)
async fn perform_forced_interaction(browser: &BrowserController, step: u32) -> Result<()> {
    println!("    💪 강제 상호작용 모드 활성화!");

    match step % 4 {
        0 => {
            // 스크롤 다운
            println!("    📜 강제 스크롤 다운 수행");
            let script = "window.scrollBy(0, 800); console.log('Force scrolled down 800px');";
            browser.execute_script(script).await?;
            sleep(Duration::from_secs(2)).await;
        }
        1 => {
            // 첫 번째 링크 클릭 시도
            println!("    👆 강제 링크 클릭 시도");
            let script = r"
                const links = Array.from(document.querySelectorAll('a[href]'))
                    .filter(link => !link.href.includes('#') && link.href.includes('gmarket'));
                if (links.length > 0) {
                    console.log('Clicking link:', links[0].href);
                    links[0].click();
                    'Link clicked: ' + links[0].href;
                } else {
                    'No suitable links found';
                }
            ";
            match browser.execute_script(script).await {
                Ok(result) => println!("    🎯 링크 클릭 결과: {}", result),
                Err(e) => println!("    ❌ 링크 클릭 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        2 => {
            // 검색창에 검색어 입력
            println!("    🔍 강제 검색 수행");
            let search_terms = vec!["컴퓨터", "휴대폰", "의류", "생활용품"];
            let term = search_terms[step as usize % search_terms.len()];

            let script = format!(r"
                const searchInput = document.querySelector('input[name*=search], input[placeholder*=검색], #query');
                if (searchInput) {{
                    searchInput.focus();
                    searchInput.value = '{}';

                    // Enter 키 이벤트
                    const enterEvent = new KeyboardEvent('keydown', {{
                        key: 'Enter',
                        code: 'Enter',
                        keyCode: 13
                    }});
                    searchInput.dispatchEvent(enterEvent);

                    'Search performed: {}';
                }} else {{
                    'No search input found';
                }}
            ", term, term);

            match browser.execute_script(&script).await {
                Ok(result) => println!("    🔍 검색 결과: {}", result),
                Err(e) => println!("    ❌ 검색 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        3 => {
            // 메인 메뉴 클릭 시도
            println!("    🍔 강제 메뉴 탐색");
            let script = r"
                const menuItems = document.querySelectorAll('.gnb a, .menu a, nav a, .category a');
                let clicked = false;

                for (let i = 0; i < Math.min(5, menuItems.length); i++) {
                    const item = menuItems[i];
                    if (item.href && !item.href.includes('#')) {
                        console.log('Clicking menu:', item.textContent, item.href);
                        item.click();
                        clicked = true;
                        break;
                    }
                }

                clicked ? 'Menu item clicked' : 'No menu items found';
            ";

            match browser.execute_script(script).await {
                Ok(result) => println!("    🍔 메뉴 클릭 결과: {}", result),
                Err(e) => println!("    ❌ 메뉴 클릭 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        _ => {}
    }

    Ok(())
}

/// AI 분석 결과에 따른 상호작용 실행
async fn execute_interactive_action(
    analysis: &str,
    browser: &mut BrowserController,
    llm: &LLMEngine
) -> Result<bool> {
    println!("    🤖 AI 추천 액션 실행 중...");

    if analysis.contains("click_category") || analysis.contains("카테고리") {
        println!("    👆 액션: 카테고리 클릭 시도");
        click_category_intelligently(browser).await
    } else if analysis.contains("search") || analysis.contains("검색") {
        println!("    🔍 액션: 검색 기능 사용 시도");
        perform_smart_search(browser).await
    } else if analysis.contains("scroll") || analysis.contains("스크롤") {
        println!("    📜 액션: 지능형 스크롤");
        scroll_and_discover(browser).await
    } else if analysis.contains("navigate") || analysis.contains("이동") {
        println!("    🌐 액션: 페이지 네비게이션");
        navigate_to_section(browser).await
    } else if analysis.contains("explore") || analysis.contains("탐색") {
        println!("    🔍 액션: 페이지 탐색");
        explore_current_page(browser).await
    } else {
        println!("    ❓ 알 수 없는 액션, 기본 탐색 수행");
        explore_current_page(browser).await
    }
}

/// 지능형 카테고리 클릭
async fn click_category_intelligently(browser: &BrowserController) -> Result<bool> {
    let script = r#"
        (function() {
            const categorySelectors = [
                'nav a[href*="category"]',
                '.category-menu a',
                '.gnb a[href*="category"]',
                '.main-category a',
                '[class*="category"] a',
                'a[href*="best"]',
                'a[href*="deal"]',
                '.menu a[href*="browse"]'
            ];

            for (const selector of categorySelectors) {
                const links = document.querySelectorAll(selector);
                if (links.length > 0) {
                    // 첫 번째 유효한 링크 클릭
                    const link = links[0];
                    if (link.href && !link.href.includes('#')) {
                        console.log('Clicking category:', link.textContent, link.href);
                        link.click();
                        return {
                            success: true,
                            action: 'clicked_category',
                            text: link.textContent.trim(),
                            url: link.href
                        };
                    }
                }
            }

            return { success: false, reason: 'No category links found' };
        })();
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    🎯 카테고리 클릭 결과: {}", result);
            sleep(Duration::from_secs(3)).await; // 페이지 로딩 대기
            Ok(result.contains("success\":true"))
        }
        Err(e) => {
            println!("    ❌ 카테고리 클릭 실패: {}", e);
            Ok(false)
        }
    }
}

/// 스마트 검색 수행
async fn perform_smart_search(browser: &BrowserController) -> Result<bool> {
    let search_terms = vec!["노트북", "스마트폰", "생활용품", "의류", "식품"];
    let term = search_terms[rand::random::<usize>() % search_terms.len()];

    let script = format!(r#"
        (function() {{
            const searchSelectors = [
                'input[name="keyword"]',
                'input[placeholder*="검색"]',
                '.search-input',
                '#searchKeyword',
                '.header-search input'
            ];

            for (const selector of searchSelectors) {{
                const searchBox = document.querySelector(selector);
                if (searchBox) {{
                    searchBox.value = '{}';

                    // 검색 버튼 찾기
                    const searchBtns = [
                        '.search-btn',
                        'button[type="submit"]',
                        '.btn-search',
                        'input[type="submit"]'
                    ];

                    for (const btnSel of searchBtns) {{
                        const btn = document.querySelector(btnSel);
                        if (btn) {{
                            btn.click();
                            return {{
                                success: true,
                                action: 'search_performed',
                                term: '{}'
                            }};
                        }}
                    }}

                    // Enter 키로 검색 시도
                    const event = new KeyboardEvent('keydown', {{ key: 'Enter' }});
                    searchBox.dispatchEvent(event);

                    return {{
                        success: true,
                        action: 'search_enter',
                        term: '{}'
                    }};
                }}
            }}

            return {{ success: false, reason: 'No search box found' }};
        }})();
    "#, term, term, term);

    match browser.execute_script(&script).await {
        Ok(result) => {
            println!("    🔍 검색 수행 결과: {}", result);
            sleep(Duration::from_secs(5)).await; // 검색 결과 로딩 대기
            Ok(result.contains("success\":true"))
        }
        Err(e) => {
            println!("    ❌ 검색 실패: {}", e);
            Ok(false)
        }
    }
}

/// 스크롤하며 새로운 콘텐츠 발견
async fn scroll_and_discover(browser: &BrowserController) -> Result<bool> {
    let script = r#"
        (function() {
            const initialHeight = document.body.scrollHeight;
            const scrollAmount = window.innerHeight * 0.8;

            window.scrollBy({
                top: scrollAmount,
                behavior: 'smooth'
            });

            // 스크롤 후 새로운 콘텐츠 로딩 대기
            setTimeout(() => {
                const newHeight = document.body.scrollHeight;
                console.log(`Scrolled: height changed from ${initialHeight} to ${newHeight}`);
            }, 2000);

            return {
                success: true,
                action: 'scrolled',
                amount: scrollAmount
            };
        })();
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    📜 스크롤 결과: {}", result);
            sleep(Duration::from_secs(4)).await; // 동적 로딩 대기
            Ok(true)
        }
        Err(e) => {
            println!("    ❌ 스크롤 실패: {}", e);
            Ok(false)
        }
    }
}

/// 섹션으로 네비게이션
async fn navigate_to_section(browser: &BrowserController) -> Result<bool> {
    let script = r"
        (function() {
            const navSelectors = [
                '.main-menu a',
                '.header-nav a',
                '.top-menu a',
                'nav a[href]',
                '.gnb-menu a'
            ];

            for (const selector of navSelectors) {
                const links = document.querySelectorAll(selector);
                for (const link of links) {
                    if (link.href && !link.href.includes('#') && link.textContent.trim()) {
                        console.log('Navigating to:', link.textContent, link.href);
                        link.click();
                        return {
                            success: true,
                            action: 'navigated',
                            text: link.textContent.trim(),
                            url: link.href
                        };
                    }
                }
            }

            return { success: false, reason: 'No navigation links found' };
        })();
    ";

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    🌐 네비게이션 결과: {}", result);
            sleep(Duration::from_secs(4)).await;
            Ok(result.contains("success\":true"))
        }
        Err(e) => {
            println!("    ❌ 네비게이션 실패: {}", e);
            Ok(false)
        }
    }
}

/// 현재 페이지 탐색
async fn explore_current_page(browser: &BrowserController) -> Result<bool> {
    let script = r#"
        (function() {
            const info = {
                title: document.title,
                url: window.location.href,
                links: document.querySelectorAll('a[href]').length,
                images: document.querySelectorAll('img').length,
                buttons: document.querySelectorAll('button').length,
                forms: document.querySelectorAll('form').length,
                scripts: document.querySelectorAll('script').length
            };

            // 주요 링크들 확인
            const mainLinks = [];
            document.querySelectorAll('a[href]').forEach((link, i) => {
                if (i < 5 && link.textContent.trim() && !link.href.includes('#')) {
                    mainLinks.push({
                        text: link.textContent.trim(),
                        href: link.href
                    });
                }
            });

            return {
                success: true,
                action: 'explored_page',
                page_info: info,
                main_links: mainLinks
            };
        })();
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    🔍 페이지 탐색 결과: {}", &result[..result.len().min(300)]);
            Ok(true)
        }
        Err(e) => {
            println!("    ❌ 페이지 탐색 실패: {}", e);
            Ok(false)
        }
    }
}

/// 메인 네비게이션 탐색
async fn explore_main_navigation(browser: &BrowserController) -> Result<()> {
    println!("    🧭 메인 네비게이션 탐색 시작");

    let script = r#"
        (function() {
            const navLinks = document.querySelectorAll('nav a, .menu a, .gnb a');
            const validLinks = [];

            navLinks.forEach(link => {
                if (link.href && !link.href.includes('#') && link.textContent.trim()) {
                    validLinks.push({
                        text: link.textContent.trim(),
                        href: link.href
                    });
                }
            });

            return validLinks.slice(0, 5); // 최대 5개
        })();
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    📋 발견된 네비게이션 링크: {}", result);
        }
        Err(e) => println!("    ❌ 네비게이션 탐색 실패: {}", e),
    }

    Ok(())
}

/// 강제 상호작용 수행 (실제 액션 보장)
async fn perform_forced_interaction(browser: &BrowserController, step: u32) -> Result<()> {
    println!("    💪 강제 상호작용 모드 활성화!");

    match step % 4 {
        0 => {
            // 스크롤 다운
            println!("    📜 강제 스크롤 다운 수행");
            let script = "window.scrollBy(0, 800); console.log('Force scrolled down 800px');";
            browser.execute_script(script).await?;
            sleep(Duration::from_secs(2)).await;
        }
        1 => {
            // 첫 번째 링크 클릭 시도
            println!("    👆 강제 링크 클릭 시도");
            let script = r"
                const links = Array.from(document.querySelectorAll('a[href]'))
                    .filter(link => !link.href.includes('#') && link.href.includes('gmarket'));
                if (links.length > 0) {
                    console.log('Clicking link:', links[0].href);
                    links[0].click();
                    'Link clicked: ' + links[0].href;
                } else {
                    'No suitable links found';
                }
            ";
            match browser.execute_script(script).await {
                Ok(result) => println!("    🎯 링크 클릭 결과: {}", result),
                Err(e) => println!("    ❌ 링크 클릭 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        2 => {
            // 검색창에 검색어 입력
            println!("    🔍 강제 검색 수행");
            let search_terms = vec!["컴퓨터", "휴대폰", "의류", "생활용품"];
            let term = search_terms[step as usize % search_terms.len()];

            let script = format!(r"
                const searchInput = document.querySelector('input[name*=search], input[placeholder*=검색], #query');
                if (searchInput) {{
                    searchInput.focus();
                    searchInput.value = '{}';

                    // Enter 키 이벤트
                    const enterEvent = new KeyboardEvent('keydown', {{
                        key: 'Enter',
                        code: 'Enter',
                        keyCode: 13
                    }});
                    searchInput.dispatchEvent(enterEvent);

                    'Search performed: {}';
                }} else {{
                    'No search input found';
                }}
            ", term, term);

            match browser.execute_script(&script).await {
                Ok(result) => println!("    🔍 검색 결과: {}", result),
                Err(e) => println!("    ❌ 검색 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        3 => {
            // 메인 메뉴 클릭 시도
            println!("    🍔 강제 메뉴 탐색");
            let script = r"
                const menuItems = document.querySelectorAll('.gnb a, .menu a, nav a, .category a');
                let clicked = false;

                for (let i = 0; i < Math.min(5, menuItems.length); i++) {
                    const item = menuItems[i];
                    if (item.href && !item.href.includes('#')) {
                        console.log('Clicking menu:', item.textContent, item.href);
                        item.click();
                        clicked = true;
                        break;
                    }
                }

                clicked ? 'Menu item clicked' : 'No menu items found';
            ";

            match browser.execute_script(script).await {
                Ok(result) => println!("    🍔 메뉴 클릭 결과: {}", result),
                Err(e) => println!("    ❌ 메뉴 클릭 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        _ => {}
    }

    Ok(())
}

/// 수동 페이지 탐색 (폴백)
async fn explore_page_manually(browser: &BrowserController) -> Result<()> {
    println!("    🔧 수동 탐색 모드");

    // 기본적인 페이지 상호작용들
    let actions = vec![
        "window.scrollBy(0, 300);",
        "document.querySelector('a') && document.querySelector('a').focus();",
        "console.log('Page exploration:', window.location.href);"
    ];

    for action in actions {
        match browser.execute_script(action).await {
            Ok(_) => sleep(Duration::from_secs(1)).await,
            Err(_) => continue,
        }
    }

    Ok(())
}

/// 강제 상호작용 수행 (실제 액션 보장)
async fn perform_forced_interaction(browser: &BrowserController, step: u32) -> Result<()> {
    println!("    💪 강제 상호작용 모드 활성화!");

    match step % 4 {
        0 => {
            // 스크롤 다운
            println!("    📜 강제 스크롤 다운 수행");
            let script = "window.scrollBy(0, 800); console.log('Force scrolled down 800px');";
            browser.execute_script(script).await?;
            sleep(Duration::from_secs(2)).await;
        }
        1 => {
            // 첫 번째 링크 클릭 시도
            println!("    👆 강제 링크 클릭 시도");
            let script = r"
                const links = Array.from(document.querySelectorAll('a[href]'))
                    .filter(link => !link.href.includes('#') && link.href.includes('gmarket'));
                if (links.length > 0) {
                    console.log('Clicking link:', links[0].href);
                    links[0].click();
                    'Link clicked: ' + links[0].href;
                } else {
                    'No suitable links found';
                }
            ";
            match browser.execute_script(script).await {
                Ok(result) => println!("    🎯 링크 클릭 결과: {}", result),
                Err(e) => println!("    ❌ 링크 클릭 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        2 => {
            // 검색창에 검색어 입력
            println!("    🔍 강제 검색 수행");
            let search_terms = vec!["컴퓨터", "휴대폰", "의류", "생활용품"];
            let term = search_terms[step as usize % search_terms.len()];

            let script = format!(r"
                const searchInput = document.querySelector('input[name*=search], input[placeholder*=검색], #query');
                if (searchInput) {{
                    searchInput.focus();
                    searchInput.value = '{}';

                    // Enter 키 이벤트
                    const enterEvent = new KeyboardEvent('keydown', {{
                        key: 'Enter',
                        code: 'Enter',
                        keyCode: 13
                    }});
                    searchInput.dispatchEvent(enterEvent);

                    'Search performed: {}';
                }} else {{
                    'No search input found';
                }}
            ", term, term);

            match browser.execute_script(&script).await {
                Ok(result) => println!("    🔍 검색 결과: {}", result),
                Err(e) => println!("    ❌ 검색 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        3 => {
            // 메인 메뉴 클릭 시도
            println!("    🍔 강제 메뉴 탐색");
            let script = r"
                const menuItems = document.querySelectorAll('.gnb a, .menu a, nav a, .category a');
                let clicked = false;

                for (let i = 0; i < Math.min(5, menuItems.length); i++) {
                    const item = menuItems[i];
                    if (item.href && !item.href.includes('#')) {
                        console.log('Clicking menu:', item.textContent, item.href);
                        item.click();
                        clicked = true;
                        break;
                    }
                }

                clicked ? 'Menu item clicked' : 'No menu items found';
            ";

            match browser.execute_script(script).await {
                Ok(result) => println!("    🍔 메뉴 클릭 결과: {}", result),
                Err(e) => println!("    ❌ 메뉴 클릭 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        _ => {}
    }

    Ok(())
}

/// 현재 URL 가져오기
async fn get_current_url(browser: &BrowserController) -> Result<String> {
    match browser.execute_script("window.location.href").await {
        Ok(url) => Ok(url.trim_matches('"').to_string()),
        Err(_) => Ok("Unknown".to_string()),
    }
}

/// 페이지 상태 리포트
async fn print_page_status(browser: &BrowserController) -> Result<()> {
    let script = r#"
        JSON.stringify({
            title: document.title,
            url: window.location.href,
            readyState: document.readyState,
            links: document.querySelectorAll('a').length,
            forms: document.querySelectorAll('form').length
        });
    "#;

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("  📊 페이지 상태: {}", result);
        }
        Err(e) => println!("  ⚠️ 상태 확인 실패: {}", e),
    }

    Ok(())
}

/// 강제 상호작용 수행 (실제 액션 보장)
async fn perform_forced_interaction(browser: &BrowserController, step: u32) -> Result<()> {
    println!("    💪 강제 상호작용 모드 활성화!");

    match step % 4 {
        0 => {
            // 스크롤 다운
            println!("    📜 강제 스크롤 다운 수행");
            let script = "window.scrollBy(0, 800); console.log('Force scrolled down 800px');";
            browser.execute_script(script).await?;
            sleep(Duration::from_secs(2)).await;
        }
        1 => {
            // 첫 번째 링크 클릭 시도
            println!("    👆 강제 링크 클릭 시도");
            let script = r"
                const links = Array.from(document.querySelectorAll('a[href]'))
                    .filter(link => !link.href.includes('#') && link.href.includes('gmarket'));
                if (links.length > 0) {
                    console.log('Clicking link:', links[0].href);
                    links[0].click();
                    'Link clicked: ' + links[0].href;
                } else {
                    'No suitable links found';
                }
            ";
            match browser.execute_script(script).await {
                Ok(result) => println!("    🎯 링크 클릭 결과: {}", result),
                Err(e) => println!("    ❌ 링크 클릭 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        2 => {
            // 검색창에 검색어 입력
            println!("    🔍 강제 검색 수행");
            let search_terms = vec!["컴퓨터", "휴대폰", "의류", "생활용품"];
            let term = search_terms[step as usize % search_terms.len()];

            let script = format!(r"
                const searchInput = document.querySelector('input[name*=search], input[placeholder*=검색], #query');
                if (searchInput) {{
                    searchInput.focus();
                    searchInput.value = '{}';

                    // Enter 키 이벤트
                    const enterEvent = new KeyboardEvent('keydown', {{
                        key: 'Enter',
                        code: 'Enter',
                        keyCode: 13
                    }});
                    searchInput.dispatchEvent(enterEvent);

                    'Search performed: {}';
                }} else {{
                    'No search input found';
                }}
            ", term, term);

            match browser.execute_script(&script).await {
                Ok(result) => println!("    🔍 검색 결과: {}", result),
                Err(e) => println!("    ❌ 검색 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        3 => {
            // 메인 메뉴 클릭 시도
            println!("    🍔 강제 메뉴 탐색");
            let script = r"
                const menuItems = document.querySelectorAll('.gnb a, .menu a, nav a, .category a');
                let clicked = false;

                for (let i = 0; i < Math.min(5, menuItems.length); i++) {
                    const item = menuItems[i];
                    if (item.href && !item.href.includes('#')) {
                        console.log('Clicking menu:', item.textContent, item.href);
                        item.click();
                        clicked = true;
                        break;
                    }
                }

                clicked ? 'Menu item clicked' : 'No menu items found';
            ";

            match browser.execute_script(script).await {
                Ok(result) => println!("    🍔 메뉴 클릭 결과: {}", result),
                Err(e) => println!("    ❌ 메뉴 클릭 실패: {}", e),
            }
            sleep(Duration::from_secs(4)).await;
        }
        _ => {}
    }

    Ok(())
}