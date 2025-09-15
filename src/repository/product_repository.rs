use anyhow::Result;
use async_trait::async_trait;
use sqlx::PgPool;
use crate::core::memory::{Product, DatabaseManager};

#[async_trait]
pub trait ProductRepositoryTrait {
    async fn save(&self, name: &str, url: &str, site: &str, category: Option<&str>) -> Result<i32>;
    async fn find_by_id(&self, id: i32) -> Result<Option<Product>>;
    async fn find_by_url(&self, url: &str) -> Result<Option<Product>>;
    async fn find_by_site(&self, site: &str, limit: i32) -> Result<Vec<Product>>;
    async fn update_last_checked(&self, id: i32) -> Result<()>;
    async fn delete(&self, id: i32) -> Result<()>;
    async fn list_all(&self, limit: i32, offset: i32) -> Result<Vec<Product>>;
}

pub struct ProductRepository {
    db: DatabaseManager,
}

impl ProductRepository {
    pub async fn new() -> Result<Self> {
        let db = DatabaseManager::new().await?;
        Ok(Self { db })
    }

    pub fn from_db(db: DatabaseManager) -> Self {
        Self { db }
    }
}

#[async_trait]
impl ProductRepositoryTrait for ProductRepository {
    async fn save(&self, name: &str, url: &str, site: &str, category: Option<&str>) -> Result<i32> {
        self.db.save_product(name, url, site, category).await
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<Product>> {
        let result = sqlx::query_as::<_, Product>(
            "SELECT * FROM products WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&self.db.pool)
        .await?;

        Ok(result)
    }

    async fn find_by_url(&self, url: &str) -> Result<Option<Product>> {
        let result = sqlx::query_as::<_, Product>(
            "SELECT * FROM products WHERE url = $1"
        )
        .bind(url)
        .fetch_optional(&self.db.pool)
        .await?;

        Ok(result)
    }

    async fn find_by_site(&self, site: &str, limit: i32) -> Result<Vec<Product>> {
        let results = sqlx::query_as::<_, Product>(
            "SELECT * FROM products WHERE site = $1 ORDER BY created_at DESC LIMIT $2"
        )
        .bind(site)
        .bind(limit)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }

    async fn update_last_checked(&self, id: i32) -> Result<()> {
        sqlx::query(
            "UPDATE products SET updated_at = NOW() WHERE id = $1"
        )
        .bind(id)
        .execute(&self.db.pool)
        .await?;

        Ok(())
    }

    async fn delete(&self, id: i32) -> Result<()> {
        sqlx::query("DELETE FROM products WHERE id = $1")
            .bind(id)
            .execute(&self.db.pool)
            .await?;

        Ok(())
    }

    async fn list_all(&self, limit: i32, offset: i32) -> Result<Vec<Product>> {
        let results = sqlx::query_as::<_, Product>(
            "SELECT * FROM products ORDER BY created_at DESC LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }
}

// 추가 편의 메서드들
impl ProductRepository {
    /// 새로운 상품인지 확인
    pub async fn is_new_product(&self, url: &str) -> Result<bool> {
        let existing = self.find_by_url(url).await?;
        Ok(existing.is_none())
    }

    /// 사이트별 총 상품 수
    pub async fn count_by_site(&self, site: &str) -> Result<i64> {
        let result = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM products WHERE site = $1"
        )
        .bind(site)
        .fetch_one(&self.db.pool)
        .await?;

        Ok(result)
    }

    /// 오늘 추가된 상품들
    pub async fn today_products(&self) -> Result<Vec<Product>> {
        let results = sqlx::query_as::<_, Product>(
            r#"
            SELECT * FROM products
            WHERE created_at >= CURRENT_DATE
            ORDER BY created_at DESC
            "#
        )
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }

    /// 카테고리별 상품 검색
    pub async fn find_by_category(&self, category: &str, limit: i32) -> Result<Vec<Product>> {
        let results = sqlx::query_as::<_, Product>(
            "SELECT * FROM products WHERE category = $1 ORDER BY created_at DESC LIMIT $2"
        )
        .bind(category)
        .bind(limit)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }

    /// 상품명으로 검색 (Like 검색)
    pub async fn search_by_name(&self, keyword: &str, limit: i32) -> Result<Vec<Product>> {
        let search_pattern = format!("%{}%", keyword);
        let results = sqlx::query_as::<_, Product>(
            "SELECT * FROM products WHERE name ILIKE $1 ORDER BY created_at DESC LIMIT $2"
        )
        .bind(search_pattern)
        .bind(limit)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }
}