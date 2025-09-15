use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkRequest {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkResponse {
    pub url: String,
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body_size: usize,
    pub timestamp: i64,
}

pub struct NetworkInterceptor {
    requests: Vec<NetworkRequest>,
    responses: Vec<NetworkResponse>,
    is_intercepting: bool,
}

impl NetworkInterceptor {
    pub fn new() -> Self {
        Self {
            requests: Vec::new(),
            responses: Vec::new(),
            is_intercepting: false,
        }
    }

    pub fn start_intercepting(&mut self) -> Result<String> {
        self.is_intercepting = true;

        let intercept_script = r#"
            // Override fetch
            const originalFetch = window.fetch;
            window.fetch = function(...args) {
                const [url, options = {}] = args;

                window.__networkRequests = window.__networkRequests || [];
                window.__networkRequests.push({
                    url: url.toString(),
                    method: options.method || 'GET',
                    timestamp: Date.now()
                });

                return originalFetch.apply(this, args).then(response => {
                    window.__networkResponses = window.__networkResponses || [];
                    window.__networkResponses.push({
                        url: url.toString(),
                        status: response.status,
                        timestamp: Date.now()
                    });
                    return response;
                });
            };

            // Override XMLHttpRequest
            const originalXHROpen = XMLHttpRequest.prototype.open;
            XMLHttpRequest.prototype.open = function(method, url) {
                this.__url = url;
                this.__method = method;

                window.__networkRequests = window.__networkRequests || [];
                window.__networkRequests.push({
                    url: url,
                    method: method,
                    timestamp: Date.now()
                });

                return originalXHROpen.apply(this, arguments);
            };

            'Network interceptor started';
        "#;

        Ok(intercept_script.to_string())
    }

    pub fn stop_intercepting(&mut self) -> Result<()> {
        self.is_intercepting = false;
        Ok(())
    }

    pub fn get_requests_script(&self) -> &'static str {
        r#"
            JSON.stringify(window.__networkRequests || []);
        "#
    }

    pub fn get_responses_script(&self) -> &'static str {
        r#"
            JSON.stringify(window.__networkResponses || []);
        "#
    }

    pub fn process_requests(&mut self, requests_json: &str) -> Result<Vec<NetworkRequest>> {
        let requests: Vec<serde_json::Value> = serde_json::from_str(requests_json)?;

        let mut network_requests = Vec::new();
        for req in requests {
            if let Ok(request) = self.parse_request(req) {
                network_requests.push(request);
            }
        }

        self.requests.extend(network_requests.clone());
        Ok(network_requests)
    }

    pub fn process_responses(&mut self, responses_json: &str) -> Result<Vec<NetworkResponse>> {
        let responses: Vec<serde_json::Value> = serde_json::from_str(responses_json)?;

        let mut network_responses = Vec::new();
        for resp in responses {
            if let Ok(response) = self.parse_response(resp) {
                network_responses.push(response);
            }
        }

        self.responses.extend(network_responses.clone());
        Ok(network_responses)
    }

    fn parse_request(&self, req: serde_json::Value) -> Result<NetworkRequest> {
        Ok(NetworkRequest {
            url: req["url"].as_str().unwrap_or("").to_string(),
            method: req["method"].as_str().unwrap_or("GET").to_string(),
            headers: HashMap::new(),
            timestamp: req["timestamp"].as_i64().unwrap_or(0),
        })
    }

    fn parse_response(&self, resp: serde_json::Value) -> Result<NetworkResponse> {
        Ok(NetworkResponse {
            url: resp["url"].as_str().unwrap_or("").to_string(),
            status: resp["status"].as_u64().unwrap_or(0) as u16,
            headers: HashMap::new(),
            body_size: 0,
            timestamp: resp["timestamp"].as_i64().unwrap_or(0),
        })
    }

    pub fn find_api_endpoints(&self) -> Vec<String> {
        self.requests
            .iter()
            .filter(|r| r.url.contains("/api/") || r.url.contains("/graphql"))
            .map(|r| r.url.clone())
            .collect()
    }
}