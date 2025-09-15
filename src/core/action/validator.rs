use anyhow::Result;
use crate::core::brain::decision::Action;

pub struct ActionValidator {
    max_click_depth: u32,
    max_scroll_amount: i32,
    allowed_domains: Vec<String>,
}

impl ActionValidator {
    pub fn new() -> Self {
        Self {
            max_click_depth: 10,
            max_scroll_amount: 10000,
            allowed_domains: vec![
                "coupang.com".to_string(),
                "11st.co.kr".to_string(),
                "gmarket.co.kr".to_string(),
                "auction.co.kr".to_string(),
            ],
        }
    }

    pub fn validate_action(&self, action: &Action) -> Result<bool> {
        match action {
            Action::Click { selector } => self.validate_click(selector),
            Action::Scroll { amount, .. } => self.validate_scroll(*amount),
            Action::Navigate { url } => self.validate_navigation(url),
            Action::Extract { selector } => self.validate_extraction(selector),
            Action::Wait { milliseconds } => self.validate_wait(*milliseconds),
        }
    }

    fn validate_click(&self, selector: &str) -> Result<bool> {
        if selector.is_empty() {
            return Ok(false);
        }

        let dangerous_selectors = vec![
            "button[type='submit']",
            "form",
            "input[type='password']",
            ".logout",
            ".delete",
        ];

        for dangerous in dangerous_selectors {
            if selector.contains(dangerous) {
                return Ok(false);
            }
        }

        Ok(true)
    }

    fn validate_scroll(&self, amount: i32) -> Result<bool> {
        Ok(amount.abs() <= self.max_scroll_amount)
    }

    fn validate_navigation(&self, url: &str) -> Result<bool> {
        if !url.starts_with("https://") && !url.starts_with("http://") {
            return Ok(false);
        }

        let is_allowed = self.allowed_domains.iter().any(|domain| url.contains(domain));

        Ok(is_allowed)
    }

    fn validate_extraction(&self, selector: &str) -> Result<bool> {
        if selector.is_empty() {
            return Ok(false);
        }

        let safe_selectors = vec![
            ".price",
            ".product",
            ".discount",
            ".title",
            ".description",
        ];

        let is_safe = safe_selectors.iter().any(|safe| selector.contains(safe));

        Ok(is_safe || selector.starts_with("#") || selector.starts_with("."))
    }

    fn validate_wait(&self, milliseconds: u64) -> Result<bool> {
        Ok(milliseconds <= 30000)
    }

    pub fn sanitize_selector(&self, selector: &str) -> String {
        selector
            .replace("'", r"\'")
            .replace("\"", r#"\""#)
            .replace("<", "&lt;")
            .replace(">", "&gt;")
    }

    pub fn validate_sequence(&self, actions: &[Action]) -> Result<bool> {
        let mut click_count = 0;
        let mut navigate_count = 0;

        for action in actions {
            match action {
                Action::Click { .. } => {
                    click_count += 1;
                    if click_count > self.max_click_depth {
                        return Ok(false);
                    }
                }
                Action::Navigate { .. } => {
                    navigate_count += 1;
                    if navigate_count > 5 {
                        return Ok(false);
                    }
                    click_count = 0;
                }
                _ => {}
            }
        }

        Ok(true)
    }
}