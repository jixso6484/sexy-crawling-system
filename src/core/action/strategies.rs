use anyhow::Result;
use crate::core::brain::decision::Action;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExecutionStrategy {
    Aggressive,
    Balanced,
    Cautious,
    Custom {
        delay_multiplier: f32,
        retry_count: u32,
        timeout_seconds: u64,
    },
}

pub struct StrategyPlanner {
    current_strategy: ExecutionStrategy,
    success_rate: f32,
    failure_count: u32,
}

impl StrategyPlanner {
    pub fn new() -> Self {
        Self {
            current_strategy: ExecutionStrategy::Balanced,
            success_rate: 0.0,
            failure_count: 0,
        }
    }

    pub fn adapt_strategy(&mut self, success_rate: f32) -> ExecutionStrategy {
        self.success_rate = success_rate;

        let new_strategy = if success_rate > 0.8 {
            ExecutionStrategy::Aggressive
        } else if success_rate > 0.5 {
            ExecutionStrategy::Balanced
        } else {
            ExecutionStrategy::Cautious
        };

        self.current_strategy = new_strategy.clone();
        new_strategy
    }

    pub fn get_strategy_params(&self) -> StrategyParams {
        match &self.current_strategy {
            ExecutionStrategy::Aggressive => StrategyParams {
                delay_multiplier: 0.5,
                retry_count: 1,
                timeout_seconds: 10,
                scroll_speed: 1000,
                click_confidence_threshold: 0.6,
            },
            ExecutionStrategy::Balanced => StrategyParams {
                delay_multiplier: 1.0,
                retry_count: 3,
                timeout_seconds: 30,
                scroll_speed: 500,
                click_confidence_threshold: 0.7,
            },
            ExecutionStrategy::Cautious => StrategyParams {
                delay_multiplier: 2.0,
                retry_count: 5,
                timeout_seconds: 60,
                scroll_speed: 200,
                click_confidence_threshold: 0.9,
            },
            ExecutionStrategy::Custom { delay_multiplier, retry_count, timeout_seconds } => {
                StrategyParams {
                    delay_multiplier: *delay_multiplier,
                    retry_count: *retry_count,
                    timeout_seconds: *timeout_seconds,
                    scroll_speed: 300,
                    click_confidence_threshold: 0.75,
                }
            }
        }
    }

    pub fn plan_action_sequence(&self, context: &str) -> Result<Vec<Action>> {
        let mut actions = Vec::new();

        if context.contains("product-list") {
            actions.push(Action::Scroll {
                direction: crate::core::brain::decision::ScrollDirection::Down,
                amount: self.get_strategy_params().scroll_speed,
            });
            actions.push(Action::Wait { milliseconds: 1000 });
            actions.push(Action::Extract {
                selector: ".product-item".to_string(),
            });
        } else if context.contains("product-detail") {
            actions.push(Action::Extract {
                selector: ".price-info".to_string(),
            });
            actions.push(Action::Extract {
                selector: ".product-title".to_string(),
            });
            actions.push(Action::Extract {
                selector: ".discount-rate".to_string(),
            });
        } else {
            actions.push(Action::Scroll {
                direction: crate::core::brain::decision::ScrollDirection::Down,
                amount: 300,
            });
            actions.push(Action::Wait { milliseconds: 2000 });
        }

        Ok(actions)
    }

    pub fn handle_failure(&mut self, action: &Action, error: &str) -> ExecutionStrategy {
        self.failure_count += 1;

        if self.failure_count > 3 {
            self.current_strategy = ExecutionStrategy::Cautious;
        }

        self.current_strategy.clone()
    }

    pub fn optimize_for_site(&mut self, site_domain: &str) -> ExecutionStrategy {
        let optimized = match site_domain {
            domain if domain.contains("coupang.com") => ExecutionStrategy::Custom {
                delay_multiplier: 1.5,
                retry_count: 4,
                timeout_seconds: 45,
            },
            domain if domain.contains("11st.co.kr") => ExecutionStrategy::Custom {
                delay_multiplier: 1.2,
                retry_count: 3,
                timeout_seconds: 30,
            },
            domain if domain.contains("gmarket.co.kr") => ExecutionStrategy::Balanced,
            _ => ExecutionStrategy::Cautious,
        };

        self.current_strategy = optimized.clone();
        optimized
    }
}

pub struct StrategyParams {
    pub delay_multiplier: f32,
    pub retry_count: u32,
    pub timeout_seconds: u64,
    pub scroll_speed: i32,
    pub click_confidence_threshold: f32,
}