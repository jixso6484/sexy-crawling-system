use anyhow::Result;
use sexy_crawling::core::perception::BrowserController;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 Browser Controller 테스트!");

    // Chrome 자동 감지 및 브라우저 초기화
    println!("🔍 Chrome 경로 자동 감지 중...");

    match BrowserController::new() {
        Ok(mut browser) => {
            println!("✅ Browser Controller 초기화 성공!");

            // 간단한 테스트 페이지 로드
            println!("🌐 테스트 페이지 로드 중...");

            if let Err(e) = browser.navigate("https://www.google.com").await {
                println!("❌ 페이지 로드 실패: {}", e);
            } else {
                println!("✅ Google 페이지 로드 성공!");

                // 페이지 제목 가져오기
                if let Ok(title_script) = browser.execute_script("document.title").await {
                    println!("📄 페이지 제목: {}", title_script);
                }
            }
        }
        Err(e) => {
            println!("❌ Browser Controller 초기화 실패:");
            println!("{}", e);
            println!("\n💡 해결 방법:");
            println!("1. 일반 Chrome 설치: https://www.google.com/chrome/");
            println!("2. Chrome for Testing: https://googlechromelabs.github.io/chrome-for-testing/");
            println!("3. 환경변수 설정: set CHROME_PATH=C:\\path\\to\\chrome.exe");
        }
    }

    Ok(())
}