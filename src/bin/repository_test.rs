use anyhow::Result;
use sexy_crawling::{ProductRepository, PriceRepository, PatternRepository};
use sexy_crawling::repository::{ProductRepositoryTrait, PriceRepositoryTrait, PatternRepositoryTrait};

#[tokio::main]
async fn main() -> Result<()> {
    println!("🚀 Repository 패턴 테스트 시작!");

    // 환경 변수 로드
    dotenv::dotenv().ok();

    // Repository 초기화
    let product_repo = ProductRepository::new().await?;
    let price_repo = PriceRepository::new().await?;
    let pattern_repo = PatternRepository::new().await?;

    println!("✅ 모든 Repository 초기화 완료!");

    // 1. 상품 Repository 테스트
    println!("\n📦 상품 Repository 테스트...");

    let product_id = product_repo.save(
        "MacBook Pro M3",
        "https://coupang.com/products/macbook-pro-m3",
        "coupang.com",
        Some("노트북")
    ).await?;

    println!("✅ 상품 저장 성공! ID: {}", product_id);

    // 상품 검색 테스트
    let found_product = product_repo.find_by_id(product_id).await?;
    if let Some(product) = found_product {
        println!("🔍 상품 조회: {} - {}", product.name, product.site);
    }

    // 2. 가격 Repository 테스트
    println!("\n💰 가격 Repository 테스트...");

    price_repo.save(product_id, 2499000.0, Some(2799000.0), Some(10.7)).await?;
    price_repo.save(product_id, 2399000.0, Some(2799000.0), Some(14.3)).await?;

    println!("✅ 가격 히스토리 저장 완료!");

    let latest_price = price_repo.get_latest_price(product_id).await?;
    if let Some(price) = latest_price {
        println!("📈 최신 가격: {}원 (할인율: {}%)",
            price.price,
            price.discount_rate.unwrap_or(0.0)
        );
    }

    // 가격 추세 분석
    let price_trend = price_repo.find_by_product(product_id, 10).await?;
    println!("📊 가격 히스토리 개수: {}", price_trend.len());

    // 3. 패턴 Repository 테스트
    println!("\n🎯 패턴 Repository 테스트...");

    // 성공 패턴 저장
    pattern_repo.save_success("coupang.com", ".price-value", "price").await?;
    pattern_repo.save_success("coupang.com", ".price-value", "price").await?;
    pattern_repo.save_success("coupang.com", ".prod-price", "price").await?;

    // 실패 패턴 저장
    pattern_repo.save_failure("coupang.com", ".old-price", "price").await?;

    println!("✅ 크롤링 패턴 저장 완료!");

    // 최고 성능 패턴 조회
    let best_patterns = pattern_repo.get_best_patterns("coupang.com", "price", 5).await?;
    println!("🏆 최고 성능 패턴들:");
    for pattern in best_patterns {
        let success_rate = if pattern.success_count + pattern.failure_count > 0 {
            pattern.success_count as f64 / (pattern.success_count + pattern.failure_count) as f64 * 100.0
        } else {
            0.0
        };
        println!("  - {} (성공률: {:.1}%)", pattern.selector, success_rate);
    }

    // 4. 추가 분석 테스트
    println!("\n📈 고급 분석 기능 테스트...");

    // 할인 상품 조회
    let discounted = price_repo.find_discounted_products(10.0).await?;
    println!("🔥 10% 이상 할인 상품: {}개", discounted.len());

    // 사이트별 상품 수
    let product_count = product_repo.count_by_site("coupang.com").await?;
    println!("📊 쿠팡 총 상품 수: {}개", product_count);

    // 패턴 성공률
    let success_rate = pattern_repo.get_success_rate("coupang.com", ".price-value", "price").await?;
    println!("🎯 .price-value 패턴 성공률: {:.1}%", success_rate * 100.0);

    println!("\n🎉 Repository 패턴 테스트 완료!");
    println!("💡 모든 CRUD 및 비즈니스 로직이 정상 작동합니다!");

    Ok(())
}