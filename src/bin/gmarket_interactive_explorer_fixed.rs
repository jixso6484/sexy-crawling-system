use anyhow::Result;
use sexy_crawling::core::brain::LLMEngine;
use sexy_crawling::core::perception::BrowserController;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 G마켓 대화형 탐색 크롤러 시작!");
    println!("🎯 목표: 실제 페이지 상호작용 테스트 (스크롤, 클릭, 검색)");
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

            // 3. 실제 상호작용 테스트 (10단계)
            for step in 1..=10 {
                println!("\n🔍 [Step {}] 강제 페이지 상호작용", step);

                // 현재 URL 확인
                let current_url = get_current_url(&browser).await?;
                println!("  🌐 현재 URL: {}", current_url);

                // 단계별로 다른 액션 수행
                match step % 4 {
                    1 => {
                        println!("  📜 액션: 스크롤 다운");
                        scroll_page(&browser).await?;
                    }
                    2 => {
                        println!("  👆 액션: 링크 클릭");
                        click_random_link(&browser).await?;
                    }
                    3 => {
                        println!("  🔍 액션: 검색 수행");
                        perform_search(&browser, step).await?;
                    }
                    0 => {
                        println!("  🍔 액션: 메뉴 탐색");
                        navigate_menu(&browser).await?;
                    }
                    _ => {}
                }

                // 액션 후 상태 확인
                let new_url = get_current_url(&browser).await?;
                if new_url != current_url {
                    println!("  ✅ 페이지 이동 성공: {} → {}", current_url, new_url);
                } else {
                    println!("  📍 같은 페이지 유지: {}", current_url);
                }

                // 페이지 정보 출력
                print_page_info(&browser).await?;

                // 다음 단계까지 대기
                let delay = 4 + (step % 3);
                println!("  ⏳ 다음 단계까지 {}초 대기...", delay);
                sleep(Duration::from_secs(delay as u64)).await;
            }

            // 4. 최종 리포트
            println!("\n{}", "=".repeat(60));
            println!("🎉 G마켓 대화형 탐색 완료!");

            let final_url = get_current_url(&browser).await?;
            println!("📊 최종 결과:");
            println!("  • 시작 URL: {}", start_url);
            println!("  • 최종 URL: {}", final_url);
            println!("  • 탐색 단계: 10단계 완료");

            if final_url != start_url {
                println!("  ✅ 성공: 실제 페이지 상호작용 및 이동 확인됨!");
            } else {
                println!("  ⚠️ 개선 필요: 페이지 이동이 일어나지 않음");
            }

            println!("💡 브라우저 상호작용 테스트가 완료되었습니다!");
        }
        Err(e) => {
            println!("❌ 메인 페이지 로드 실패: {}", e);
            return Err(e);
        }
    }

    Ok(())
}

/// 페이지 스크롤
async fn scroll_page(browser: &BrowserController) -> Result<()> {
    let script = r"
        const beforeScroll = window.scrollY;
        window.scrollBy({
            top: 800,
            behavior: 'smooth'
        });

        // 잠깐 기다린 후 스크롤 결과 확인
        setTimeout(() => {
            const afterScroll = window.scrollY;
            console.log(`Scrolled from ${beforeScroll} to ${afterScroll}`);
        }, 1000);

        return `Scrolled down 800px from position ${beforeScroll}`;
    ";

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    📜 스크롤 결과: {}", result);
            sleep(Duration::from_secs(2)).await;
        }
        Err(e) => println!("    ❌ 스크롤 실패: {}", e),
    }
    Ok(())
}

/// 랜덤 링크 클릭
async fn click_random_link(browser: &BrowserController) -> Result<()> {
    let script = r"
        const links = Array.from(document.querySelectorAll('a[href]'))
            .filter(link => {
                const href = link.href;
                return href.includes('gmarket') &&
                       !href.includes('#') &&
                       !href.includes('javascript:') &&
                       !href.includes('mailto:') &&
                       link.textContent.trim().length > 0;
            });

        if (links.length > 0) {
            // 랜덤하게 링크 선택 (처음 5개 중에서)
            const randomIndex = Math.floor(Math.random() * Math.min(5, links.length));
            const selectedLink = links[randomIndex];

            console.log('Clicking link:', selectedLink.textContent, selectedLink.href);
            selectedLink.click();

            return {
                success: true,
                text: selectedLink.textContent.trim(),
                href: selectedLink.href
            };
        } else {
            return { success: false, reason: 'No suitable links found' };
        }
    ";

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    👆 링크 클릭 결과: {}", result);
            sleep(Duration::from_secs(4)).await; // 페이지 로딩 대기
        }
        Err(e) => println!("    ❌ 링크 클릭 실패: {}", e),
    }
    Ok(())
}

/// 검색 수행
async fn perform_search(browser: &BrowserController, step: u32) -> Result<()> {
    let search_terms = vec!["노트북", "스마트폰", "의류", "생활용품", "가전제품"];
    let term = search_terms[step as usize % search_terms.len()];

    let script = format!(r"
        // 다양한 검색창 셀렉터 시도
        const searchSelectors = [
            'input[name*=keyword]',
            'input[placeholder*=검색]',
            'input[id*=search]',
            '.search-input',
            '#query',
            '.header-search input'
        ];

        let searchBox = null;
        for (const selector of searchSelectors) {{
            const element = document.querySelector(selector);
            if (element && element.type === 'text') {{
                searchBox = element;
                break;
            }}
        }}

        if (searchBox) {{
            // 검색어 입력
            searchBox.focus();
            searchBox.value = '{}';

            // 검색 버튼 찾기
            const searchButtons = [
                '.search-btn',
                '.btn-search',
                'button[type=submit]',
                'input[type=submit]'
            ];

            let searchBtn = null;
            for (const btnSelector of searchButtons) {{
                const btn = document.querySelector(btnSelector);
                if (btn) {{
                    searchBtn = btn;
                    break;
                }}
            }}

            if (searchBtn) {{
                searchBtn.click();
                return {{
                    success: true,
                    method: 'button_click',
                    term: '{}'
                }};
            }} else {{
                // Enter 키로 검색
                const enterEvent = new KeyboardEvent('keydown', {{
                    key: 'Enter',
                    code: 'Enter',
                    keyCode: 13,
                    bubbles: true
                }});
                searchBox.dispatchEvent(enterEvent);

                return {{
                    success: true,
                    method: 'enter_key',
                    term: '{}'
                }};
            }}
        }} else {{
            return {{ success: false, reason: 'No search box found' }};
        }}
    ", term, term, term);

    match browser.execute_script(&script).await {
        Ok(result) => {
            println!("    🔍 검색 결과: {}", result);
            sleep(Duration::from_secs(5)).await; // 검색 결과 로딩 대기
        }
        Err(e) => println!("    ❌ 검색 실패: {}", e),
    }
    Ok(())
}

/// 메뉴 네비게이션
async fn navigate_menu(browser: &BrowserController) -> Result<()> {
    let script = r"
        // 메뉴 항목들 찾기
        const menuSelectors = [
            '.gnb a',
            '.main-menu a',
            '.category-menu a',
            '.nav-menu a',
            'nav a',
            '.header-menu a'
        ];

        let menuItems = [];
        for (const selector of menuSelectors) {
            const items = Array.from(document.querySelectorAll(selector))
                .filter(item => item.href &&
                               !item.href.includes('#') &&
                               !item.href.includes('javascript:') &&
                               item.textContent.trim().length > 0);
            if (items.length > 0) {
                menuItems = items;
                break;
            }
        }

        if (menuItems.length > 0) {
            // 첫 번째 메뉴 아이템 클릭
            const firstMenu = menuItems[0];
            console.log('Clicking menu:', firstMenu.textContent, firstMenu.href);
            firstMenu.click();

            return {
                success: true,
                text: firstMenu.textContent.trim(),
                href: firstMenu.href
            };
        } else {
            return { success: false, reason: 'No menu items found' };
        }
    ";

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("    🍔 메뉴 네비게이션 결과: {}", result);
            sleep(Duration::from_secs(4)).await;
        }
        Err(e) => println!("    ❌ 메뉴 네비게이션 실패: {}", e),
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

/// 페이지 정보 출력
async fn print_page_info(browser: &BrowserController) -> Result<()> {
    let script = r"
        JSON.stringify({
            title: document.title,
            url: window.location.href,
            links: document.querySelectorAll('a').length,
            forms: document.querySelectorAll('form').length,
            images: document.querySelectorAll('img').length,
            readyState: document.readyState
        });
    ";

    match browser.execute_script(script).await {
        Ok(result) => {
            println!("  📊 페이지 정보: {}", result);
        }
        Err(e) => println!("  ⚠️ 페이지 정보 가져오기 실패: {}", e),
    }
    Ok(())
}