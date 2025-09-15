use anyhow::Result;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedPage {
    pub page_type: PageType,
    pub elements: Vec<PageElement>,
    pub metadata: PageMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PageType {
    ProductList,
    ProductDetail,
    SearchResults,
    Category,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageElement {
    pub element_type: ElementType,
    pub selector: String,
    pub text: String,
    pub attributes: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ElementType {
    Price,
    ProductName,
    DiscountRate,
    Link,
    Image,
    Button,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageMetadata {
    pub title: String,
    pub url: String,
    pub timestamp: i64,
}

pub struct HTMLParser;

impl HTMLParser {
    pub fn parse(html: &str, url: &str) -> Result<ParsedPage> {
        let document = Html::parse_document(html);
        
        let page_type = Self::detect_page_type(&document);
        let elements = Self::extract_elements(&document, &page_type)?;
        let metadata = Self::extract_metadata(&document, url);

        Ok(ParsedPage {
            page_type,
            elements,
            metadata,
        })
    }

    fn detect_page_type(document: &Html) -> PageType {
        if Self::has_selector(document, ".product-detail") ||
           Self::has_selector(document, "#product-info") {
            PageType::ProductDetail
        } else if Self::has_selector(document, ".product-list") ||
                  Self::has_selector(document, ".search-results") {
            PageType::ProductList
        } else if Self::has_selector(document, ".category") {
            PageType::Category
        } else {
            PageType::Unknown
        }
    }

    fn extract_elements(document: &Html, page_type: &PageType) -> Result<Vec<PageElement>> {
        let mut elements = Vec::new();

        match page_type {
            PageType::ProductDetail => {
                elements.extend(Self::extract_price_elements(document)?);
                elements.extend(Self::extract_product_info(document)?);
            }
            PageType::ProductList => {
                elements.extend(Self::extract_product_links(document)?);
            }
            _ => {}
        }

        Ok(elements)
    }

    fn extract_price_elements(document: &Html) -> Result<Vec<PageElement>> {
        let price_selectors = vec![
            ".price", ".product-price", "[data-price]",
            ".sale-price", ".discount-price"
        ];

        let mut elements = Vec::new();
        
        for selector_str in price_selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                for element in document.select(&selector) {
                    elements.push(PageElement {
                        element_type: ElementType::Price,
                        selector: selector_str.to_string(),
                        text: element.text().collect::<Vec<_>>().join(" "),
                        attributes: element.value().attrs()
                            .map(|(k, v)| (k.to_string(), v.to_string()))
                            .collect(),
                    });
                }
            }
        }

        Ok(elements)
    }

    fn extract_product_info(document: &Html) -> Result<Vec<PageElement>> {
        let mut elements = Vec::new();

        let title_selectors = vec![".product-title", "h1", ".product-name"];
        for selector_str in title_selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                if let Some(element) = document.select(&selector).next() {
                    elements.push(PageElement {
                        element_type: ElementType::ProductName,
                        selector: selector_str.to_string(),
                        text: element.text().collect::<Vec<_>>().join(" "),
                        attributes: std::collections::HashMap::new(),
                    });
                    break;
                }
            }
        }

        Ok(elements)
    }

    fn extract_product_links(document: &Html) -> Result<Vec<PageElement>> {
        let link_selectors = vec![".product-link", "a[href*='product']"];
        let mut elements = Vec::new();

        for selector_str in link_selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                for element in document.select(&selector) {
                    if let Some(href) = element.value().attr("href") {
                        elements.push(PageElement {
                            element_type: ElementType::Link,
                            selector: selector_str.to_string(),
                            text: element.text().collect::<Vec<_>>().join(" "),
                            attributes: [("href".to_string(), href.to_string())]
                                .iter().cloned().collect(),
                        });
                    }
                }
            }
        }

        Ok(elements)
    }

    fn extract_metadata(document: &Html, url: &str) -> PageMetadata {
        let title = if let Ok(selector) = Selector::parse("title") {
            document.select(&selector)
                .next()
                .map(|el| el.text().collect::<Vec<_>>().join(" "))
                .unwrap_or_default()
        } else {
            String::new()
        };

        PageMetadata {
            title,
            url: url.to_string(),
            timestamp: chrono::Utc::now().timestamp(),
        }
    }

    fn has_selector(document: &Html, selector_str: &str) -> bool {
        if let Ok(selector) = Selector::parse(selector_str) {
            document.select(&selector).next().is_some()
        } else {
            false
        }
    }
}