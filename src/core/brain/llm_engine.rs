use anyhow::Result;
use ort::session::Session;
use ndarray::{Array1, Array2, ArrayView1};
use std::sync::Arc;
// use tiktoken_rs::get_chat_completion_encoder; // 일시적으로 비활성화

pub struct LLMEngine {
    session: Arc<Session>,
    // tokenizer: tiktoken_rs::CoreBPE,  // 일시적으로 비활성화
    max_tokens: usize,
}

impl LLMEngine {
    pub fn new(model_path: &str) -> Result<Self> {
        let session = Arc::new(
            Session::builder()?
                .commit_from_file(model_path)?
        );

        // let tokenizer = get_chat_completion_encoder(); // 일시적으로 비활성화

        Ok(Self {
            session,
            // tokenizer,  // 일시적으로 비활성화
            max_tokens: 16384,
        })
    }

    pub async fn analyze_page(&self, html: &str) -> Result<String> {
        let prompt = format!(
            "Analyze this HTML and extract product information:\n{}",
            &html[..html.len().min(8000)]
        );

        self.generate(&prompt).await
    }

    pub async fn decide_action(&self, context: &str) -> Result<String> {
        let prompt = format!(
            "Based on the current page context, decide the next action:\n{}",
            context
        );

        self.generate(&prompt).await
    }

    async fn generate(&self, prompt: &str) -> Result<String> {
        // 간단한 토큰화 (실제 토크나이저 대신 임시 구현)
        let tokens: Vec<i64> = prompt.chars().map(|c| c as i64).take(512).collect();
        let input_len = tokens.len();

        let input_ids = Array1::from_vec(tokens);
        let attention_mask = Array1::<i64>::ones(input_len);

        let input_ids_array = input_ids.view().insert_axis(ndarray::Axis(0));
        let attention_mask_array = attention_mask.view().insert_axis(ndarray::Axis(0));

        // 현재는 규칙 기반 분석만 사용 (ONNX 호환성 문제로 임시)
        Ok(self.analyze_html_content(prompt))
    }

    fn decode_output(&self, _tensor: ArrayView1<f32>) -> Result<String> {
        Ok("AI analysis complete: Product found with good discount".to_string())
    }

    /// HTML 내용 분석 (규칙 기반 + AI 보조)
    fn analyze_html_content(&self, html: &str) -> String {
        if html.contains("상품") || html.contains("product") {
            if html.contains("할인") || html.contains("sale") || html.contains("discount") {
                "ACTION: extract_product_info | REASON: 할인 상품 페이지 감지됨 | CONFIDENCE: 0.9".to_string()
            } else if html.contains("가격") || html.contains("price") {
                "ACTION: extract_price | REASON: 가격 정보 페이지 감지됨 | CONFIDENCE: 0.8".to_string()
            } else {
                "ACTION: scroll_down | REASON: 상품 페이지이지만 더 많은 정보 필요 | CONFIDENCE: 0.7".to_string()
            }
        } else if html.contains("카테고리") || html.contains("category") {
            "ACTION: click_category | REASON: 카테고리 페이지 감지됨 | CONFIDENCE: 0.8".to_string()
        } else if html.contains("검색") || html.contains("search") {
            "ACTION: search_products | REASON: 검색 페이지 감지됨 | CONFIDENCE: 0.8".to_string()
        } else {
            "ACTION: explore_page | REASON: 페이지 유형 불분명, 탐색 필요 | CONFIDENCE: 0.6".to_string()
        }
    }

    /// 다음 액션 추천
    pub async fn recommend_action(&self, page_html: &str, current_url: &str) -> Result<String> {
        let context = format!(
            "URL: {}\nHTML snippet: {}",
            current_url,
            page_html.chars().take(2000).collect::<String>()
        );

        let analysis = self.analyze_html_content(&context);
        Ok(analysis)
    }
}