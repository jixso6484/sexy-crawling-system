use anyhow::Result;
use sexy_crawling::DatabaseManager;

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 간단한 Repository 테스트!");

    // 환경 변수 로드
    dotenv::dotenv().ok();

    // DB 초기화 (스키마 재생성)
    let db = DatabaseManager::new().await?;
    println!("✅ DB 초기화 완료!");

    // 상품 저장 테스트
    let product_id = db.save_product(
        "Nintendo Switch OLED",
        "https://coupang.com/products/nintendo-switch-oled",
        "coupang.com",
        Some("게임기")
    ).await?;

    println!("📦 상품 저장 성공! ID: {}", product_id);

    // 가격 저장 테스트
    db.save_price(product_id, 389000.0, Some(429000.0), Some(9.3)).await?;
    println!("💰 가격 저장 성공!");

    // 두 번째 가격 저장 (가격 변동)
    db.save_price(product_id, 369000.0, Some(429000.0), Some(14.0)).await?;
    println!("📈 가격 업데이트 저장 성공!");

    // 또 다른 상품 추가
    let product_id2 = db.save_product(
        "AirPods Pro 3세대",
        "https://coupang.com/products/airpods-pro-3",
        "coupang.com",
        Some("이어폰")
    ).await?;

    db.save_price(product_id2, 299000.0, Some(359000.0), Some(16.7)).await?;

    println!("🎉 Repository 패턴 기본 테스트 완료!");
    println!("💡 저장된 상품: {} (닌텐도), {} (에어팟)", product_id, product_id2);

    Ok(())
}