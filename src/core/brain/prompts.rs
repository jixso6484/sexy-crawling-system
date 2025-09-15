pub struct PromptTemplate;

impl PromptTemplate {
    pub fn page_analysis() -> &'static str {
        r#"
        Analyze the current webpage and identify:
        1. Page type (product, category, search results, etc.)
        2. Key elements (prices, discounts, product names)
        3. Navigation options available
        4. Data extraction opportunities

        Provide a structured analysis.
        "#
    }

    pub fn action_decision() -> &'static str {
        r#"
        Based on the page analysis, decide the next best action:
        - Click: If there's a promising product link
        - Scroll: If more content needs to be loaded
        - Extract: If product information is available
        - Navigate: If we need to go to a different section
        - Wait: If the page is still loading

        Choose the most appropriate action.
        "#
    }

    pub fn price_extraction() -> &'static str {
        r#"
        Extract the following information from the product page:
        - Product name
        - Original price
        - Discounted price
        - Discount percentage
        - Availability status
        - Seller information

        Format as JSON.
        "#
    }

    pub fn error_recovery() -> &'static str {
        r#"
        An error occurred during crawling. Analyze the situation and suggest:
        1. Root cause of the error
        2. Recovery strategy
        3. Alternative approach
        4. Preventive measures

        Provide actionable recommendations.
        "#
    }
}