use anyhow::Result;
use crate::core::brain::decision::Action;
use std::time::Duration;
use tokio::time::sleep;

pub struct ActionExecutor {
    retry_count: u32,
    timeout: Duration,
}

impl ActionExecutor {
    pub fn new() -> Self {
        Self {
            retry_count: 3,
            timeout: Duration::from_secs(30),
        }
    }

    pub async fn execute(&self, action: &Action, browser: &mut crate::core::perception::BrowserController) -> Result<String> {
        match action {
            Action::Click { selector } => self.execute_click(selector, browser).await,
            Action::Scroll { direction, amount } => self.execute_scroll(direction, *amount, browser).await,
            Action::Navigate { url } => self.execute_navigate(url, browser).await,
            Action::Extract { selector } => self.execute_extract(selector, browser).await,
            Action::Wait { milliseconds } => self.execute_wait(*milliseconds).await,
        }
    }

    async fn execute_click(&self, selector: &str, browser: &crate::core::perception::BrowserController) -> Result<String> {
        let script = format!(
            r#"
            const element = document.querySelector('{}');
            if (element) {{
                element.click();
                'Clicked: {}'
            }} else {{
                'Element not found: {}'
            }}
            "#,
            selector, selector, selector
        );

        browser.execute_script(&script).await
    }

    async fn execute_scroll(&self, direction: &crate::core::brain::decision::ScrollDirection, amount: i32, browser: &crate::core::perception::BrowserController) -> Result<String> {
        let script = match direction {
            crate::core::brain::decision::ScrollDirection::Down => {
                format!("window.scrollBy(0, {}); 'Scrolled down {} pixels'", amount, amount)
            }
            crate::core::brain::decision::ScrollDirection::Up => {
                format!("window.scrollBy(0, -{}); 'Scrolled up {} pixels'", amount, amount)
            }
            crate::core::brain::decision::ScrollDirection::Left => {
                format!("window.scrollBy(-{}, 0); 'Scrolled left {} pixels'", amount, amount)
            }
            crate::core::brain::decision::ScrollDirection::Right => {
                format!("window.scrollBy({}, 0); 'Scrolled right {} pixels'", amount, amount)
            }
        };

        browser.execute_script(&script).await
    }

    async fn execute_navigate(&self, url: &str, browser: &mut crate::core::perception::BrowserController) -> Result<String> {
        browser.navigate(url).await?;
        Ok(format!("Navigated to: {}", url))
    }

    async fn execute_extract(&self, selector: &str, browser: &crate::core::perception::BrowserController) -> Result<String> {
        let script = format!(
            r#"
            const elements = document.querySelectorAll('{}');
            const data = [];
            elements.forEach(el => {{
                data.push({{
                    text: el.textContent.trim(),
                    html: el.innerHTML
                }});
            }});
            JSON.stringify(data);
            "#,
            selector
        );

        browser.execute_script(&script).await
    }

    async fn execute_wait(&self, milliseconds: u64) -> Result<String> {
        sleep(Duration::from_millis(milliseconds)).await;
        Ok(format!("Waited {} ms", milliseconds))
    }

    pub async fn execute_with_retry(&self, action: &Action, browser: &mut crate::core::perception::BrowserController) -> Result<String> {
        let mut last_error = None;

        for attempt in 1..=self.retry_count {
            match self.execute(action, browser).await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    last_error = Some(e);
                    if attempt < self.retry_count {
                        sleep(Duration::from_secs(attempt as u64)).await;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("Action execution failed")))
    }
}