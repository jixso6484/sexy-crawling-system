use anyhow::Result;
use crate::core::processing::parser::{ParsedPage, PageElement, ElementType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductInfo {
    pub name: String,
    pub price: Option<f64>,
    pub original_price: Option<f64>,
    pub discount_rate: Option<f64>,
    pub url: String,
    pub image_url: Option<String>,
    pub availability: bool,
}

pub struct DataExtractor;

impl DataExtractor {
    pub fn extract_products(parsed_page: &ParsedPage) -> Result<Vec<ProductInfo>> {
        let mut products = Vec::new();

        // 가격 정보 추출
        let prices = Self::extract_prices(&parsed_page.elements)?;

        // 상품명 추출
        let names = Self::extract_product_names(&parsed_page.elements)?;

        // 링크 추출
        let links = Self::extract_links(&parsed_page.elements)?;

        // 데이터 조합
        for (idx, name) in names.iter().enumerate() {
            let price = prices.get(idx).copied().flatten();
            let url = links.get(idx).cloned().unwrap_or_default();

            products.push(ProductInfo {
                name: name.clone(),
                price,
                original_price: None,
                discount_rate: None,
                url,
                image_url: None,
                availability: true,
            });
        }

        Ok(products)
    }

    fn extract_prices(elements: &[PageElement]) -> Result<Vec<Option<f64>>> {
        let mut prices = Vec::new();

        for element in elements {
            if matches!(element.element_type, ElementType::Price) {
                let price = Self::parse_price(&element.text)?;
                prices.push(price);
            }
        }

        Ok(prices)
    }

    fn extract_product_names(elements: &[PageElement]) -> Result<Vec<String>> {
        let mut names = Vec::new();

        for element in elements {
            if matches!(element.element_type, ElementType::ProductName) {
                names.push(element.text.clone());
            }
        }

        Ok(names)
    }

    fn extract_links(elements: &[PageElement]) -> Result<Vec<String>> {
        let mut links = Vec::new();

        for element in elements {
            if matches!(element.element_type, ElementType::Link) {
                if let Some(href) = element.attributes.get("href") {
                    links.push(href.clone());
                }
            }
        }

        Ok(links)
    }

    fn parse_price(price_text: &str) -> Result<Option<f64>> {
        let cleaned = price_text
            .replace(",", "")
            .replace("원", "")
            .replace("₩", "")
            .trim()
            .to_string();

        if let Ok(price) = cleaned.parse::<f64>() {
            Ok(Some(price))
        } else {
            Ok(None)
        }
    }
}