use anyhow::Result;
use std::collections::HashMap;
use chrono::{DateTime, Utc};

pub struct LearningSystem {
    patterns: HashMap<String, Pattern>,
    success_rate: f32,
}

#[derive(Debug, Clone)]
struct Pattern {
    site: String,
    selector: String,
    success_count: u32,
    failure_count: u32,
    last_used: DateTime<Utc>,
}

impl LearningSystem {
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
            success_rate: 0.0,
        }
    }

    pub fn learn_from_success(&mut self, site: &str, selector: &str) {
        let key = format!("{}:{}", site, selector);
        self.patterns
            .entry(key)
            .and_modify(|p| {
                p.success_count += 1;
                p.last_used = Utc::now();
            })
            .or_insert(Pattern {
                site: site.to_string(),
                selector: selector.to_string(),
                success_count: 1,
                failure_count: 0,
                last_used: Utc::now(),
            });

        self.update_success_rate();
    }

    pub fn learn_from_failure(&mut self, site: &str, selector: &str) {
        let key = format!("{}:{}", site, selector);
        self.patterns
            .entry(key)
            .and_modify(|p| {
                p.failure_count += 1;
                p.last_used = Utc::now();
            })
            .or_insert(Pattern {
                site: site.to_string(),
                selector: selector.to_string(),
                success_count: 0,
                failure_count: 1,
                last_used: Utc::now(),
            });

        self.update_success_rate();
    }

    pub fn get_best_selector(&self, site: &str) -> Option<String> {
        self.patterns
            .values()
            .filter(|p| p.site == site)
            .max_by_key(|p| p.success_count)
            .map(|p| p.selector.clone())
    }

    pub fn adapt_strategy(&mut self, context: &str) -> Result<String> {
        let strategy = if self.success_rate > 0.8 {
            "aggressive"
        } else if self.success_rate > 0.5 {
            "balanced"
        } else {
            "cautious"
        };

        Ok(format!("Using {} strategy for {}", strategy, context))
    }

    fn update_success_rate(&mut self) {
        let total_success: u32 = self.patterns.values().map(|p| p.success_count).sum();
        let total_failure: u32 = self.patterns.values().map(|p| p.failure_count).sum();
        let total = total_success + total_failure;

        if total > 0 {
            self.success_rate = total_success as f32 / total as f32;
        }
    }
}