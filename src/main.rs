use anyhow::Result;
use sexy_crawling::core::memory::DatabaseManager;
use tokio;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 Sexy Crawling System v1.0");
    println!("🎯 지능형 웹 크롤링 시스템 시작...");

    // 환경 변수 로드
    dotenv::dotenv().ok();

    // 1. 데이터베이스 초기화 및 테스트
    println!("💾 Neon DB 연결 중...");
    let db = DatabaseManager::new().await?;
    db.test_connection().await?;

    // 2. 테스트 데이터 저장
    println!("📊 테스트 데이터 저장 중...");

    let product_id = db.save_product(
        "테스트 상품",
        "https://example.com/product/123",
        "coupang.com",
        Some("전자제품")
    ).await?;

    db.save_price(product_id, 29900.0, Some(39900.0), Some(25.0)).await?;

    println!("✅ 데이터베이스 테스트 성공!");
    println!("📋 상품 ID: {}", product_id);

    // 3. 크롤러 초기화 (추후 구현)
    println!("\n🔄 크롤링 시스템은 개발 중입니다...");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_database_connection() {
        dotenv::dotenv().ok();
        let result = DatabaseManager::new().await;
        assert!(result.is_ok(), "데이터베이스 연결 실패");
    }
}