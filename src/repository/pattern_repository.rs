use anyhow::Result;
use async_trait::async_trait;
use sqlx::PgPool;
use crate::core::memory::{CrawlPattern, DatabaseManager};

#[async_trait]
pub trait PatternRepositoryTrait {
    async fn save_success(&self, site: &str, selector: &str, pattern_type: &str) -> Result<()>;
    async fn save_failure(&self, site: &str, selector: &str, pattern_type: &str) -> Result<()>;
    async fn get_best_patterns(&self, site: &str, pattern_type: &str, limit: i32) -> Result<Vec<CrawlPattern>>;
    async fn get_success_rate(&self, site: &str, selector: &str, pattern_type: &str) -> Result<f64>;
    async fn find_by_site(&self, site: &str) -> Result<Vec<CrawlPattern>>;
}

pub struct PatternRepository {
    db: DatabaseManager,
}

impl PatternRepository {
    pub async fn new() -> Result<Self> {
        let db = DatabaseManager::new().await?;
        Ok(Self { db })
    }

    pub fn from_db(db: DatabaseManager) -> Self {
        Self { db }
    }
}

#[async_trait]
impl PatternRepositoryTrait for PatternRepository {
    async fn save_success(&self, site: &str, selector: &str, pattern_type: &str) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO crawl_patterns (site, selector, pattern_type, success_count)
            VALUES ($1, $2, $3, 1)
            ON CONFLICT (site, selector, pattern_type)
            DO UPDATE SET
                success_count = crawl_patterns.success_count + 1,
                last_used = NOW()
            "#,
        )
        .bind(site)
        .bind(selector)
        .bind(pattern_type)
        .execute(&self.db.pool)
        .await?;

        Ok(())
    }

    async fn save_failure(&self, site: &str, selector: &str, pattern_type: &str) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO crawl_patterns (site, selector, pattern_type, failure_count)
            VALUES ($1, $2, $3, 1)
            ON CONFLICT (site, selector, pattern_type)
            DO UPDATE SET
                failure_count = crawl_patterns.failure_count + 1,
                last_used = NOW()
            "#,
        )
        .bind(site)
        .bind(selector)
        .bind(pattern_type)
        .execute(&self.db.pool)
        .await?;

        Ok(())
    }

    async fn get_best_patterns(&self, site: &str, pattern_type: &str, limit: i32) -> Result<Vec<CrawlPattern>> {
        let results = sqlx::query_as::<_, CrawlPattern>(
            r#"
            SELECT * FROM crawl_patterns
            WHERE site = $1 AND pattern_type = $2
            ORDER BY (success_count::float / GREATEST(success_count + failure_count, 1)) DESC,
                     success_count DESC
            LIMIT $3
            "#,
        )
        .bind(site)
        .bind(pattern_type)
        .bind(limit)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }

    async fn get_success_rate(&self, site: &str, selector: &str, pattern_type: &str) -> Result<f64> {
        let result = sqlx::query_scalar::<_, Option<f64>>(
            r#"
            SELECT
                CASE
                    WHEN (success_count + failure_count) = 0 THEN 0.0
                    ELSE success_count::float / (success_count + failure_count)::float
                END as success_rate
            FROM crawl_patterns
            WHERE site = $1 AND selector = $2 AND pattern_type = $3
            "#,
        )
        .bind(site)
        .bind(selector)
        .bind(pattern_type)
        .fetch_optional(&self.db.pool)
        .await?;

        Ok(result.flatten().unwrap_or(0.0))
    }

    async fn find_by_site(&self, site: &str) -> Result<Vec<CrawlPattern>> {
        let results = sqlx::query_as::<_, CrawlPattern>(
            "SELECT * FROM crawl_patterns WHERE site = $1 ORDER BY last_used DESC"
        )
        .bind(site)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }
}

// 추가 분석 메서드들
impl PatternRepository {
    /// 사이트별 전체 성공률
    pub async fn get_site_success_rate(&self, site: &str) -> Result<f64> {
        let result = sqlx::query_scalar::<_, Option<f64>>(
            r#"
            SELECT
                CASE
                    WHEN SUM(success_count + failure_count) = 0 THEN 0.0
                    ELSE SUM(success_count)::float / SUM(success_count + failure_count)::float
                END as site_success_rate
            FROM crawl_patterns
            WHERE site = $1
            "#,
        )
        .bind(site)
        .fetch_one(&self.db.pool)
        .await?;

        Ok(result.unwrap_or(0.0))
    }

    /// 패턴 타입별 최고 성능 셀렉터
    pub async fn get_top_selector(&self, site: &str, pattern_type: &str) -> Result<Option<String>> {
        let result = sqlx::query_scalar::<_, Option<String>>(
            r#"
            SELECT selector FROM crawl_patterns
            WHERE site = $1 AND pattern_type = $2
            ORDER BY (success_count::float / GREATEST(success_count + failure_count, 1)) DESC,
                     success_count DESC
            LIMIT 1
            "#,
        )
        .bind(site)
        .bind(pattern_type)
        .fetch_optional(&self.db.pool)
        .await?;

        Ok(result.flatten())
    }

    /// 최근 사용된 패턴들 (학습용)
    pub async fn get_recent_patterns(&self, site: &str, hours: i32) -> Result<Vec<CrawlPattern>> {
        let results = sqlx::query_as::<_, CrawlPattern>(
            r#"
            SELECT * FROM crawl_patterns
            WHERE site = $1 AND last_used >= NOW() - INTERVAL '%d hours'
            ORDER BY last_used DESC
            "#,
        )
        .bind(site)
        .bind(hours)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }

    /// 실패율이 높은 패턴들 (개선 필요)
    pub async fn get_failing_patterns(&self, site: &str, min_attempts: i32) -> Result<Vec<CrawlPattern>> {
        let results = sqlx::query_as::<_, CrawlPattern>(
            r#"
            SELECT * FROM crawl_patterns
            WHERE site = $1
            AND (success_count + failure_count) >= $2
            AND (failure_count::float / (success_count + failure_count)::float) > 0.5
            ORDER BY (failure_count::float / (success_count + failure_count)::float) DESC
            "#,
        )
        .bind(site)
        .bind(min_attempts)
        .fetch_all(&self.db.pool)
        .await?;

        Ok(results)
    }

    /// 패턴 통계 요약
    pub async fn get_pattern_stats(&self, site: &str) -> Result<PatternStats> {
        let total_patterns = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM crawl_patterns WHERE site = $1"
        )
        .bind(site)
        .fetch_one(&self.db.pool)
        .await?;

        let total_attempts = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT SUM(success_count + failure_count) FROM crawl_patterns WHERE site = $1"
        )
        .bind(site)
        .fetch_one(&self.db.pool)
        .await?
        .unwrap_or(0);

        let total_successes = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT SUM(success_count) FROM crawl_patterns WHERE site = $1"
        )
        .bind(site)
        .fetch_one(&self.db.pool)
        .await?
        .unwrap_or(0);

        let success_rate = if total_attempts > 0 {
            total_successes as f64 / total_attempts as f64
        } else {
            0.0
        };

        Ok(PatternStats {
            total_patterns,
            total_attempts,
            total_successes,
            success_rate,
        })
    }

    /// 사용하지 않은 오래된 패턴 정리
    pub async fn cleanup_old_patterns(&self, days: i32) -> Result<i64> {
        let result = sqlx::query(
            r#"
            DELETE FROM crawl_patterns
            WHERE last_used < NOW() - INTERVAL '%d days'
            AND success_count = 0
            "#,
        )
        .bind(days)
        .execute(&self.db.pool)
        .await?;

        Ok(result.rows_affected() as i64)
    }
}

#[derive(Debug)]
pub struct PatternStats {
    pub total_patterns: i64,
    pub total_attempts: i64,
    pub total_successes: i64,
    pub success_rate: f64,
}