use anyhow::Result;
use sqlx::{PgPool, Row};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub url: String,
    pub site: String,
    pub category: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PriceHistory {
    pub id: i32,
    pub product_id: i32,
    pub price: f64,
    pub original_price: Option<f64>,
    pub discount_rate: Option<f64>,
    pub currency: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CrawlPattern {
    pub id: i32,
    pub site: String,
    pub selector: String,
    pub pattern_type: String,
    pub success_count: i32,
    pub failure_count: i32,
    pub last_used: DateTime<Utc>,
}

pub struct DatabaseManager {
    pub pool: PgPool,
}

impl DatabaseManager {
    pub async fn new() -> Result<Self> {
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set in .env file");

        let pool = PgPool::connect(&database_url).await?;

        let manager = Self { pool };
        manager.init_tables().await?;

        Ok(manager)
    }

    async fn init_tables(&self) -> Result<()> {
        // 기존 테이블 삭제
        sqlx::query("DROP TABLE IF EXISTS price_history CASCADE")
            .execute(&self.pool)
            .await?;

        sqlx::query("DROP TABLE IF EXISTS crawl_patterns CASCADE")
            .execute(&self.pool)
            .await?;

        sqlx::query("DROP TABLE IF EXISTS products CASCADE")
            .execute(&self.pool)
            .await?;

        println!("🗑️ 기존 테이블 삭제 완료");

        // Products 테이블 새로 생성
        sqlx::query(
            r#"
            CREATE TABLE products (
                id SERIAL PRIMARY KEY,
                name VARCHAR NOT NULL,
                url VARCHAR UNIQUE NOT NULL,
                site VARCHAR NOT NULL,
                category VARCHAR,
                created_at TIMESTAMPTZ DEFAULT NOW(),
                updated_at TIMESTAMPTZ DEFAULT NOW()
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Price History 테이블 새로 생성
        sqlx::query(
            r#"
            CREATE TABLE price_history (
                id SERIAL PRIMARY KEY,
                product_id INTEGER REFERENCES products(id) ON DELETE CASCADE,
                price FLOAT8 NOT NULL,
                original_price FLOAT8,
                discount_rate FLOAT8,
                currency VARCHAR(3) DEFAULT 'KRW',
                created_at TIMESTAMPTZ DEFAULT NOW()
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Crawl Patterns 테이블 새로 생성 (LLM 학습용)
        sqlx::query(
            r#"
            CREATE TABLE crawl_patterns (
                id SERIAL PRIMARY KEY,
                site VARCHAR NOT NULL,
                selector VARCHAR NOT NULL,
                pattern_type VARCHAR NOT NULL,
                success_count INTEGER DEFAULT 0,
                failure_count INTEGER DEFAULT 0,
                last_used TIMESTAMPTZ DEFAULT NOW(),
                UNIQUE(site, selector, pattern_type)
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // 인덱스 생성
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_products_site ON products(site)")
            .execute(&self.pool)
            .await?;

        sqlx::query("CREATE INDEX IF NOT EXISTS idx_price_history_product_id ON price_history(product_id)")
            .execute(&self.pool)
            .await?;

        sqlx::query("CREATE INDEX idx_price_history_created_at ON price_history(created_at)")
            .execute(&self.pool)
            .await?;

        println!("✅ 데이터베이스 테이블 초기화 완료!");
        Ok(())
    }

    // 상품 저장
    pub async fn save_product(&self, name: &str, url: &str, site: &str, category: Option<&str>) -> Result<i32> {
        let row = sqlx::query(
            r#"
            INSERT INTO products (name, url, site, category)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (url)
            DO UPDATE SET
                name = EXCLUDED.name,
                updated_at = NOW()
            RETURNING id
            "#,
        )
        .bind(name)
        .bind(url)
        .bind(site)
        .bind(category)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.get("id"))
    }

    // 가격 히스토리 저장
    pub async fn save_price(&self, product_id: i32, price: f64, original_price: Option<f64>, discount_rate: Option<f64>) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO price_history (product_id, price, original_price, discount_rate, currency)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(product_id)
        .bind(price)
        .bind(original_price)
        .bind(discount_rate)
        .bind("KRW")
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    // 데이터베이스 연결 테스트
    pub async fn test_connection(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await?;

        println!("✅ Neon DB 연결 성공!");
        Ok(())
    }
}