use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 단순화된 상품 모델 (가격 모니터링 전용)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: Option<Uuid>,
    pub name: String,
    pub url: String,
    pub site: String,
    pub category: String,
    pub current_price: Option<f64>,
    pub original_price: Option<f64>,
    pub image_url: String,
    pub last_checked: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl Product {
    pub fn new(name: String, url: String) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            name,
            url,
            site: "coupang".to_string(),
            category: "미분류".to_string(),
            current_price: None,
            original_price: None,
            image_url: String::new(),
            last_checked: now,
            created_at: now,
        }
    }
    
    /// 할인율 계산
    pub fn discount_percent(&self) -> Option<f64> {
        if let (Some(current), Some(original)) = (self.current_price, self.original_price) {
            if original > 0.0 && current < original {
                return Some(((original - current) / original * 100.0).round());
            }
        }
        None
    }
    
    /// 가격 업데이트
    pub fn update_price(&mut self, current: f64, original: Option<f64>) {
        self.current_price = Some(current);
        if let Some(orig) = original {
            self.original_price = Some(orig);
        }
        self.last_checked = Utc::now();
    }
}

/// 가격 히스토리
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceHistory {
    pub id: Uuid,
    pub product_id: Uuid,
    pub price: f64,
    pub original_price: Option<f64>,
    pub discount_percent: Option<f64>,
    pub recorded_at: DateTime<Utc>,
}

/// 새 상품 생성용
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateProduct {
    pub name: String,
    pub url: String,
    pub site: String,
    pub category: String,
    pub current_price: Option<f64>,
    pub original_price: Option<f64>,
    pub image_url: String,
}