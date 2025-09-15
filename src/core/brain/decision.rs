use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Action {
    Click { selector: String },
    Scroll { direction: ScrollDirection, amount: i32 },
    Navigate { url: String },
    Extract { selector: String },
    Wait { milliseconds: u64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

pub struct DecisionMaker {
    confidence_threshold: f32,
}

impl DecisionMaker {
    pub fn new() -> Self {
        Self {
            confidence_threshold: 0.7,
        }
    }

    pub fn decide_next_action(&self, page_state: &str, llm_response: &str) -> Result<Action> {
        if page_state.contains("product") {
            Ok(Action::Extract {
                selector: ".product-info".to_string(),
            })
        } else if page_state.contains("category") {
            Ok(Action::Click {
                selector: ".product-link".to_string(),
            })
        } else {
            Ok(Action::Scroll {
                direction: ScrollDirection::Down,
                amount: 500,
            })
        }
    }

    pub fn evaluate_confidence(&self, action: &Action) -> f32 {
        match action {
            Action::Extract { .. } => 0.9,
            Action::Click { .. } => 0.8,
            Action::Navigate { .. } => 0.85,
            Action::Scroll { .. } => 0.95,
            Action::Wait { .. } => 1.0,
        }
    }
}