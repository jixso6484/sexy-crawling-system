use anyhow::Result;
use headless_chrome::{Browser, LaunchOptions, Tab};
use std::sync::Arc;
use std::time::Duration;
use std::ffi::OsStr;
use tokio::time::sleep;
use rand::Rng;

pub struct BrowserController {
    browser: Browser,
    current_tab: Option<Arc<Tab>>,
}

impl BrowserController {
    pub fn new() -> Result<Self> {
        let chrome_path = Self::find_chrome_executable()?;

        let launch_options = LaunchOptions::default_builder()
            .path(Some(chrome_path.into()))
            .headless(true)
            .args(vec![
                OsStr::new("--disable-blink-features=AutomationControlled"),
                OsStr::new("--exclude-switches=enable-automation"),
                OsStr::new("--disable-gpu"),
                OsStr::new("--no-sandbox"),
                OsStr::new("--disable-dev-shm-usage"),
                OsStr::new("--disable-http2"),
                OsStr::new("--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36"),
            ])
            .build()?;

        let browser = Browser::new(launch_options)?;

        Ok(Self {
            browser,
            current_tab: None,
        })
    }

    pub async fn navigate(&mut self, url: &str) -> Result<()> {
        let tab = self.browser.new_tab()?;

        tab.evaluate(
            r#"
            Object.defineProperty(navigator, 'webdriver', {
                get: () => undefined
            });
            "#,
            false,
        )?;

        tab.navigate_to(url)?;

        let mut rng = rand::thread_rng();
        let delay_ms = rng.gen_range(2000..=5000);
        sleep(Duration::from_millis(delay_ms)).await;

        self.current_tab = Some(tab);
        Ok(())
    }

    pub async fn get_page_content(&self) -> Result<String> {
        if let Some(tab) = &self.current_tab {
            let content = tab.get_content()?;
            Ok(content)
        } else {
            Err(anyhow::anyhow!("No active tab"))
        }
    }

    pub async fn execute_script(&self, script: &str) -> Result<String> {
        if let Some(tab) = &self.current_tab {
            let result = tab.evaluate(script, true)?;
            Ok(result.value.unwrap_or_default().to_string())
        } else {
            Err(anyhow::anyhow!("No active tab"))
        }
    }

    pub async fn take_screenshot(&self) -> Result<Vec<u8>> {
        if let Some(tab) = &self.current_tab {
            // 간단한 스크린샷 대체 (호환성 문제로 임시 비활성화)
            Ok(vec![]) // 빈 벡터 반환
        } else {
            Err(anyhow::anyhow!("No active tab"))
        }
    }

    /// Chrome 실행 파일 자동 감지
    fn find_chrome_executable() -> Result<String> {
        // 1. 환경 변수에서 확인
        if let Ok(chrome_path) = std::env::var("CHROME_PATH") {
            if std::path::Path::new(&chrome_path).exists() {
                return Ok(chrome_path);
            }
        }

        // 2. Windows 일반적인 설치 경로들
        let windows_paths = vec![
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            r"C:\Users\%USERNAME%\AppData\Local\Google\Chrome\Application\chrome.exe",
            r"C:\chrome-win64\chrome.exe", // Chrome for Testing
        ];

        for path in windows_paths {
            let expanded_path = path.replace("%USERNAME%", &std::env::var("USERNAME").unwrap_or_default());
            if std::path::Path::new(&expanded_path).exists() {
                println!("✅ Chrome 발견: {}", expanded_path);
                return Ok(expanded_path);
            }
        }

        // 3. PATH에서 찾기
        if let Ok(output) = std::process::Command::new("where")
            .arg("chrome.exe")
            .output()
        {
            if output.status.success() {
                let chrome_path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !chrome_path.is_empty() {
                    println!("✅ PATH에서 Chrome 발견: {}", chrome_path);
                    return Ok(chrome_path);
                }
            }
        }

        // 4. 기본값 (사용자가 직접 설치해야 함)
        Err(anyhow::anyhow!(
            "Chrome을 찾을 수 없습니다! 다음 방법 중 하나를 사용하세요:\n\
            1. 환경변수 설정: CHROME_PATH=C:\\path\\to\\chrome.exe\n\
            2. Chrome for Testing 다운로드: https://googlechromelabs.github.io/chrome-for-testing/\n\
            3. 일반 Chrome 설치: https://www.google.com/chrome/"
        ))
    }

    /// Chrome 버전 확인
    pub fn get_chrome_version(&self) -> Result<String> {
        if let Some(tab) = &self.current_tab {
            let version = tab.evaluate("navigator.userAgent", true)?;
            Ok(version.value.unwrap_or_default().to_string())
        } else {
            Err(anyhow::anyhow!("No active tab for version check"))
        }
    }
}