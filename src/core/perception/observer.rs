use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DOMChange {
    pub element: String,
    pub change_type: ChangeType,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChangeType {
    Added,
    Removed,
    Modified,
    AttributeChanged,
}

pub struct DOMObserver {
    changes: Vec<DOMChange>,
    is_observing: bool,
}

impl DOMObserver {
    pub fn new() -> Self {
        Self {
            changes: Vec::new(),
            is_observing: false,
        }
    }

    pub fn start_observing(&mut self) -> Result<String> {
        self.is_observing = true;

        let observer_script = r#"
            const observer = new MutationObserver((mutations) => {
                mutations.forEach((mutation) => {
                    console.log('DOM changed:', mutation.type);
                    window.__domChanges = window.__domChanges || [];
                    window.__domChanges.push({
                        type: mutation.type,
                        target: mutation.target.tagName,
                        timestamp: Date.now()
                    });
                });
            });

            observer.observe(document.body, {
                childList: true,
                subtree: true,
                attributes: true,
                attributeOldValue: true
            });

            window.__observer = observer;
            'Observer started';
        "#;

        Ok(observer_script.to_string())
    }

    pub fn stop_observing(&mut self) -> Result<String> {
        self.is_observing = false;

        let stop_script = r#"
            if (window.__observer) {
                window.__observer.disconnect();
                delete window.__observer;
                'Observer stopped';
            } else {
                'No observer to stop';
            }
        "#;

        Ok(stop_script.to_string())
    }

    pub fn get_changes_script(&self) -> &'static str {
        r#"
            JSON.stringify(window.__domChanges || []);
        "#
    }

    pub fn process_changes(&mut self, changes_json: &str) -> Result<Vec<DOMChange>> {
        let changes: Vec<serde_json::Value> = serde_json::from_str(changes_json)?;

        let mut dom_changes = Vec::new();
        for change in changes {
            if let Ok(dom_change) = self.parse_change(change) {
                dom_changes.push(dom_change);
            }
        }

        self.changes.extend(dom_changes.clone());
        Ok(dom_changes)
    }

    fn parse_change(&self, change: serde_json::Value) -> Result<DOMChange> {
        let change_type = match change["type"].as_str() {
            Some("childList") => ChangeType::Added,
            Some("attributes") => ChangeType::AttributeChanged,
            _ => ChangeType::Modified,
        };

        Ok(DOMChange {
            element: change["target"].as_str().unwrap_or("unknown").to_string(),
            change_type,
            timestamp: change["timestamp"].as_i64().unwrap_or(0),
        })
    }

    pub fn clear_changes(&mut self) {
        self.changes.clear();
    }
}