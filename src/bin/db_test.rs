use anyhow::Result;
use sexy_crawling::DatabaseManager;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 DB 테스트 시작!");

    // 환경 변수 로드
    dotenv::dotenv().ok();

    // 1. 데이터베이스 초기화 및 테스트
    println!("💾 Neon DB 연결 중...");
    let db = DatabaseManager::new().await?;
    db.test_connection().await?;

    // 2. 테스트 데이터 저장
    println!("📊 테스트 데이터 저장 중...");

    let product_id = db.save_product(
        "아이폰 15 Pro",
        "https://coupang.com/product/123456",
        "coupang.com",
        Some("스마트폰")
    ).await?;

    println!("✅ 상품 저장 성공! ID: {}", product_id);

    // 가격 저장
    db.save_price(product_id, 1299000.0, Some(1499000.0), Some(13.3)).await?;
    println!("✅ 가격 저장 성공!");

    // 추가 테스트 데이터
    let product_id2 = db.save_product(
        "갤럭시 S24",
        "https://coupang.com/product/789012",
        "coupang.com",
        Some("스마트폰")
    ).await?;

    db.save_price(product_id2, 999000.0, Some(1199000.0), Some(16.7)).await?;

    println!("✅ DB 테스트 완료!");
    println!("📋 저장된 상품: {}, {}", product_id, product_id2);

    Ok(())
}