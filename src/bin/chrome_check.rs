use anyhow::Result;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🔍 Chrome 자동 감지 테스트!");

    match find_chrome_executable() {
        Ok(path) => {
            println!("✅ Chrome 발견: {}", path);
            println!("💡 이 경로의 Chrome을 사용할 수 있습니다!");
        }
        Err(e) => {
            println!("❌ Chrome 찾기 실패: {}", e);
        }
    }

    Ok(())
}

/// Chrome 실행 파일 자동 감지
fn find_chrome_executable() -> Result<String> {
    // 1. 환경 변수에서 확인
    if let Ok(chrome_path) = std::env::var("CHROME_PATH") {
        if Path::new(&chrome_path).exists() {
            return Ok(chrome_path);
        }
    }

    // 2. Windows 일반적인 설치 경로들
    let windows_paths = vec![
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\chrome-win64\chrome.exe", // Chrome for Testing
    ];

    for path in windows_paths {
        if Path::new(path).exists() {
            println!("✅ Chrome 발견: {}", path);
            return Ok(path.to_string());
        }
    }

    // 3. 사용자별 설치 경로
    if let Ok(username) = std::env::var("USERNAME") {
        let user_path = format!(r"C:\Users\{}\AppData\Local\Google\Chrome\Application\chrome.exe", username);
        if Path::new(&user_path).exists() {
            println!("✅ 사용자 Chrome 발견: {}", user_path);
            return Ok(user_path);
        }
    }

    // 4. PATH에서 찾기
    if let Ok(output) = std::process::Command::new("where")
        .arg("chrome.exe")
        .output()
    {
        if output.status.success() {
            let chrome_path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !chrome_path.is_empty() && Path::new(&chrome_path).exists() {
                println!("✅ PATH에서 Chrome 발견: {}", chrome_path);
                return Ok(chrome_path);
            }
        }
    }

    // 5. 실패
    Err(anyhow::anyhow!(
        "Chrome을 찾을 수 없습니다! 다음 방법 중 하나를 사용하세요:\n\
        1. 환경변수 설정: set CHROME_PATH=C:\\path\\to\\chrome.exe\n\
        2. Chrome for Testing 다운로드: https://googlechromelabs.github.io/chrome-for-testing/\n\
        3. 일반 Chrome 설치: https://www.google.com/chrome/\n\
        4. 수동 경로 지정: C:\\chrome-win64\\chrome.exe"
    ))
}