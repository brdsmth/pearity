use regex::Regex;
use crate::config::RedactionRuleConfig;

#[derive(Debug, Clone, PartialEq)]
pub enum RedactionTarget {
    Inputs,
    ModelRequest,
    ModelResponse,
    ToolRequest,
    ToolResponse,
}

impl RedactionTarget {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "inputs" => Some(Self::Inputs),
            "model_request" => Some(Self::ModelRequest),
            "model_response" => Some(Self::ModelResponse),
            "tool_request" => Some(Self::ToolRequest),
            "tool_response" => Some(Self::ToolResponse),
            _ => None,
        }
    }
}

struct CompiledRule {
    pattern: Regex,
    replacement: String,
    targets: Vec<RedactionTarget>,
}

pub struct Redactor {
    rules: Vec<CompiledRule>,
}

impl Redactor {
    pub fn from_config(rules: &[RedactionRuleConfig]) -> anyhow::Result<Self> {
        let mut compiled = Vec::new();
        for rule in rules {
            let pattern = Regex::new(&rule.pattern)
                .map_err(|e| anyhow::anyhow!("Invalid redaction pattern '{}': {}", rule.pattern, e))?;

            let targets: Vec<RedactionTarget> = if rule.targets.is_empty() {
                // Default: apply to all targets
                vec![
                    RedactionTarget::Inputs,
                    RedactionTarget::ModelRequest,
                    RedactionTarget::ModelResponse,
                    RedactionTarget::ToolRequest,
                    RedactionTarget::ToolResponse,
                ]
            } else {
                rule.targets
                    .iter()
                    .filter_map(|t| RedactionTarget::from_str(t))
                    .collect()
            };

            compiled.push(CompiledRule {
                pattern,
                replacement: rule.replacement.clone(),
                targets,
            });
        }
        Ok(Self { rules: compiled })
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    pub fn redact_str(&self, text: &str, target: &RedactionTarget) -> String {
        let mut result = text.to_string();
        for rule in &self.rules {
            if rule.targets.contains(target) {
                result = rule.pattern.replace_all(&result, rule.replacement.as_str()).to_string();
            }
        }
        result
    }

    pub fn redact_value(&self, value: &mut serde_json::Value, target: &RedactionTarget) {
        redact_json_value(value, target, &self.rules);
    }
}

fn redact_json_value(value: &mut serde_json::Value, target: &RedactionTarget, rules: &[CompiledRule]) {
    match value {
        serde_json::Value::String(s) => {
            let mut result = s.clone();
            for rule in rules {
                if rule.targets.contains(target) {
                    result = rule.pattern.replace_all(&result, rule.replacement.as_str()).to_string();
                }
            }
            *s = result;
        }
        serde_json::Value::Object(map) => {
            for val in map.values_mut() {
                redact_json_value(val, target, rules);
            }
        }
        serde_json::Value::Array(arr) => {
            for val in arr.iter_mut() {
                redact_json_value(val, target, rules);
            }
        }
        _ => {}
    }
}
