use anyhow::Result;
use async_trait::async_trait;
use sqlx::PgPool;
use crate::core::memory::{PriceHistory, DatabaseManager};

#[async_trait]
pub trait PriceRepositoryTrait {
    async fn save(&self, product_id: i32, price: f64, original_price: Option<f64>, discount_rate: Option<f64>) -> Result<()>;
    async fn find_by_product(&self, product_id: i32, limit: i32) -> Result<Vec<PriceHistory>>;
    async fn get_latest_price(&self, product_id: i32) -> Result<Option<PriceHistory>>;
    async fn get_price_trend(&self, product_id: i32, days: i32) -> Result<Vec<PriceHistory>>;
    async fn find_discounted_products(&self, min_discount: f64) -> Result<Vec<PriceHistory>>;
}

pub struct PriceRepository {
    db: DatabaseManager,
}

impl PriceRepository {
    pub async fn new() -> Result<Self> {
        let db = DatabaseManager::new().await?;
        Ok(Self { db })
    }

    pub fn from_db(db: DatabaseManager) -> Self {
        Self { db }
    }
}

#[async_trait]
impl PriceRepositoryTrait for PriceRepository {
    async fn save(&self, product_id: i32, price: f64, original_price: Option<f64>, discount_rate: Option<f64>) -> Result<()> {
        self.db.save_price(product_id, price, original_price, discount_rate).await
    }

    async fn find_by_product(&self, product_id: i32, limit: i32) -> Result<Vec<PriceHistory>> {
        let results = sqlx::query_as::<_, PriceHistory>(
            "SELECT * FROM price_history WHERE product_id = $1 ORDER BY created_at DESC LIMIT $2"
        )
        .bind(product_id)
        .bind(limit)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }

    async fn get_latest_price(&self, product_id: i32) -> Result<Option<PriceHistory>> {
        let result = sqlx::query_as::<_, PriceHistory>(
            "SELECT * FROM price_history WHERE product_id = $1 ORDER BY created_at DESC LIMIT 1"
        )
        .bind(product_id)
        .fetch_optional(&self.db.pool)
        .await?;

        Ok(result)
    }

    async fn get_price_trend(&self, product_id: i32, days: i32) -> Result<Vec<PriceHistory>> {
        let results = sqlx::query_as::<_, PriceHistory>(
            r#"
            SELECT * FROM price_history
            WHERE product_id = $1
            AND created_at >= CURRENT_DATE - INTERVAL '%d days'
            ORDER BY created_at ASC
            "#
        )
        .bind(product_id)
        .bind(days)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }

    async fn find_discounted_products(&self, min_discount: f64) -> Result<Vec<PriceHistory>> {
        let results = sqlx::query_as::<_, PriceHistory>(
            r#"
            SELECT ph.* FROM price_history ph
            INNER JOIN (
                SELECT product_id, MAX(created_at) as max_created_at
                FROM price_history
                GROUP BY product_id
            ) latest ON ph.product_id = latest.product_id AND ph.created_at = latest.max_created_at
            WHERE ph.discount_rate >= $1
            ORDER BY ph.discount_rate DESC
            "#
        )
        .bind(min_discount)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }
}

// 추가 분석 메서드들
impl PriceRepository {
    /// 가격 변동률 계산
    pub async fn calculate_price_change(&self, product_id: i32, days: i32) -> Result<Option<f64>> {
        let prices = self.get_price_trend(product_id, days).await?;

        if prices.len() < 2 {
            return Ok(None);
        }

        let oldest = &prices[0];
        let newest = &prices[prices.len() - 1];

        if oldest.price > 0.0 {
            let change_percent = ((newest.price - oldest.price) / oldest.price) * 100.0;
            Ok(Some(change_percent))
        } else {
            Ok(None)
        }
    }

    /// 평균 가격 계산
    pub async fn calculate_average_price(&self, product_id: i32, days: i32) -> Result<Option<f64>> {
        let result = sqlx::query_scalar::<_, Option<f64>>(
            r#"
            SELECT AVG(price) FROM price_history
            WHERE product_id = $1
            AND created_at >= CURRENT_DATE - INTERVAL '%d days'
            "#
        )
        .bind(product_id)
        .bind(days)
        .fetch_one(&self.db.pool)
        .await?;

        Ok(result)
    }

    /// 최저가 찾기
    pub async fn find_lowest_price(&self, product_id: i32, days: i32) -> Result<Option<PriceHistory>> {
        let result = sqlx::query_as::<_, PriceHistory>(
            r#"
            SELECT * FROM price_history
            WHERE product_id = $1
            AND created_at >= CURRENT_DATE - INTERVAL '%d days'
            ORDER BY price ASC
            LIMIT 1
            "#
        )
        .bind(product_id)
        .bind(days)
        .fetch_optional(&self.db.pool)
        .await?;

        Ok(result)
    }

    /// 최고가 찾기
    pub async fn find_highest_price(&self, product_id: i32, days: i32) -> Result<Option<PriceHistory>> {
        let result = sqlx::query_as::<_, PriceHistory>(
            r#"
            SELECT * FROM price_history
            WHERE product_id = $1
            AND created_at >= CURRENT_DATE - INTERVAL '%d days'
            ORDER BY price DESC
            LIMIT 1
            "#
        )
        .bind(product_id)
        .bind(days)
        .fetch_optional(&self.db.pool)
        .await?;

        Ok(result)
    }

    /// 할인 알림 대상 상품들 (할인율이 증가한 상품)
    pub async fn find_increased_discounts(&self, hours: i32) -> Result<Vec<(i32, f64, f64)>> {
        let results = sqlx::query_as::<_, (i32, f64, f64)>(
            r#"
            WITH recent_prices AS (
                SELECT DISTINCT ON (product_id)
                    product_id,
                    discount_rate as current_discount,
                    created_at
                FROM price_history
                ORDER BY product_id, created_at DESC
            ),
            old_prices AS (
                SELECT DISTINCT ON (product_id)
                    product_id,
                    discount_rate as old_discount
                FROM price_history
                WHERE created_at <= NOW() - INTERVAL '%d hours'
                ORDER BY product_id, created_at DESC
            )
            SELECT
                rp.product_id,
                COALESCE(rp.current_discount, 0) as current_discount,
                COALESCE(op.old_discount, 0) as old_discount
            FROM recent_prices rp
            LEFT JOIN old_prices op ON rp.product_id = op.product_id
            WHERE COALESCE(rp.current_discount, 0) > COALESCE(op.old_discount, 0)
            ORDER BY (COALESCE(rp.current_discount, 0) - COALESCE(op.old_discount, 0)) DESC
            "#
        )
        .bind(hours)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }

    /// 오늘 저장된 가격 데이터 수
    pub async fn count_today_prices(&self) -> Result<i64> {
        let result = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM price_history WHERE created_at >= CURRENT_DATE"
        )
        .fetch_one(&self.db.pool)
        .await?;

        Ok(result)
    }
}