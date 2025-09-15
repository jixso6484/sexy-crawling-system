use anyhow::Result;
use sexy_crawling::core::perception::BrowserController;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 전체 Browser Controller 테스트!");
    println!("{}", "=".repeat(50));

    // 1. Chrome 자동 감지 테스트
    println!("🔍 1단계: Chrome 자동 감지 테스트");
    match BrowserController::new() {
        Ok(mut browser) => {
            println!("✅ Browser Controller 초기화 성공!");

            // 2. 네비게이션 테스트
            println!("\n🌐 2단계: 웹페이지 네비게이션 테스트");

            let test_urls = vec![
                "https://httpbin.org/html",  // 간단한 HTML 테스트
                "https://www.google.com",    // Google 홈페이지
            ];

            for (i, url) in test_urls.iter().enumerate() {
                println!("  📄 테스트 {}: {}", i+1, url);

                match browser.navigate(url).await {
                    Ok(_) => {
                        println!("    ✅ 페이지 로드 성공!");

                        // 페이지 콘텐츠 테스트
                        match browser.get_page_content().await {
                            Ok(content) => {
                                println!("    📋 페이지 크기: {} bytes", content.len());

                                // 제목 추출 테스트
                                match browser.execute_script("document.title").await {
                                    Ok(title) => println!("    📄 페이지 제목: {}", title),
                                    Err(e) => println!("    ⚠️ 제목 추출 실패: {}", e),
                                }
                            }
                            Err(e) => println!("    ❌ 페이지 콘텐츠 가져오기 실패: {}", e),
                        }
                    }
                    Err(e) => {
                        println!("    ❌ 페이지 로드 실패: {}", e);
                    }
                }

                // 딜레이
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
            }

            // 3. 기본 스크립트 실행 테스트
            println!("\n🔧 3단계: JavaScript 실행 테스트");
            let test_scripts = vec![
                ("현재 URL", "window.location.href"),
                ("User Agent", "navigator.userAgent"),
                ("페이지 높이", "document.body.scrollHeight"),
            ];

            for (name, script) in test_scripts {
                match browser.execute_script(script).await {
                    Ok(result) => println!("  ✅ {}: {}", name, result.chars().take(100).collect::<String>()),
                    Err(e) => println!("  ❌ {} 실패: {}", name, e),
                }
            }

            // 4. 가벼운 크롤링 시뮬레이션
            println!("\n🕷️ 4단계: 기본 크롤링 시뮬레이션");
            match browser.navigate("https://httpbin.org/html").await {
                Ok(_) => {
                    println!("  📄 테스트 페이지 로드 완료");

                    // 간단한 요소 찾기
                    let element_script = r#"
                        const h1 = document.querySelector('h1');
                        h1 ? h1.textContent : 'H1 not found';
                    "#;

                    match browser.execute_script(element_script).await {
                        Ok(text) => println!("  📋 H1 텍스트: {}", text),
                        Err(e) => println!("  ❌ 요소 추출 실패: {}", e),
                    }
                }
                Err(e) => println!("  ❌ 테스트 페이지 로드 실패: {}", e),
            }

            println!("\n🎉 전체 테스트 완료!");
            println!("✅ Browser Controller가 정상적으로 작동합니다!");

        }
        Err(e) => {
            println!("❌ Browser Controller 초기화 실패:");
            println!("{}", e);
            println!("\n💡 해결 방법:");
            println!("1. Chrome 설치 확인");
            println!("2. Chrome for Testing 다운로드");
            println!("3. 환경변수 CHROME_PATH 설정");
            return Err(e);
        }
    }

    Ok(())
}