use crate::canonical::{Content, ContentBlock, FinishReason, Message, ModelRequest, ModelResponse, Role, ToolCall};
use crate::error::{ProviderError, Result};
use crate::traits::ModelProvider;
use pearity_core::TokenUsage;

pub struct AnthropicProvider {
    client: reqwest::Client,
    api_key: String,
    api_version: String,
}

impl AnthropicProvider {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            api_key: api_key.into(),
            api_version: "2023-06-01".to_string(),
        }
    }

    pub fn from_env() -> Option<Self> {
        std::env::var("ANTHROPIC_API_KEY").ok().map(Self::new)
    }
}

fn build_anthropic_messages(messages: &[Message]) -> Vec<serde_json::Value> {
    messages
        .iter()
        .filter(|m| !matches!(m.role, Role::System))
        .map(|msg| {
            let role = match &msg.role {
                Role::User => "user",
                Role::Assistant => "assistant",
                Role::Tool => "user",
                Role::System => "user",
            };

            let content = match &msg.content {
                crate::canonical::Content::Text(s) => serde_json::json!(s),
                crate::canonical::Content::Blocks(blocks) => {
                    let anthropic_blocks: Vec<serde_json::Value> = blocks
                        .iter()
                        .map(|b| match b {
                            ContentBlock::Text { text } => serde_json::json!({
                                "type": "text",
                                "text": text,
                            }),
                            ContentBlock::Image { url, .. } => serde_json::json!({
                                "type": "image",
                                "source": {
                                    "type": "url",
                                    "url": url,
                                }
                            }),
                            ContentBlock::ToolUse { id, name, input } => serde_json::json!({
                                "type": "tool_use",
                                "id": id,
                                "name": name,
                                "input": input,
                            }),
                            ContentBlock::ToolResult { tool_use_id, content } => serde_json::json!({
                                "type": "tool_result",
                                "tool_use_id": tool_use_id,
                                "content": content,
                            }),
                        })
                        .collect();
                    serde_json::Value::Array(anthropic_blocks)
                }
            };

            serde_json::json!({
                "role": role,
                "content": content,
            })
        })
        .collect()
}

impl ModelProvider for AnthropicProvider {
    fn name(&self) -> &str {
        "anthropic"
    }

    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse> {
        // Extract system prompt from messages (first message with role System)
        let system_prompt: Option<String> = request
            .messages
            .iter()
            .find(|m| matches!(m.role, Role::System))
            .map(|m| m.content.as_text());

        let messages = build_anthropic_messages(&request.messages);

        let max_tokens = request.parameters.max_tokens.unwrap_or(4096);

        let mut body = serde_json::json!({
            "model": request.model,
            "max_tokens": max_tokens,
            "messages": messages,
        });

        // Use system from the request field, or fall back to extracted system message
        let effective_system = request.system.as_deref()
            .map(|s| s.to_string())
            .or(system_prompt);

        if let Some(system) = effective_system {
            body["system"] = serde_json::Value::String(system);
        }

        if let Some(temp) = request.parameters.temperature {
            body["temperature"] = serde_json::json!(temp);
        }
        if let Some(top_p) = request.parameters.top_p {
            body["top_p"] = serde_json::json!(top_p);
        }
        if let Some(stop) = &request.parameters.stop_sequences {
            if !stop.is_empty() {
                body["stop_sequences"] = serde_json::json!(stop);
            }
        }

        if let Some(tools) = &request.tools {
            let tools_json: Vec<serde_json::Value> = tools
                .iter()
                .map(|t| {
                    serde_json::json!({
                        "name": t.name,
                        "description": t.description,
                        "input_schema": t.parameters,
                    })
                })
                .collect();
            body["tools"] = serde_json::Value::Array(tools_json);
        }

        let response = self
            .client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", &self.api_version)
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let body_text = response.text().await.unwrap_or_default();
            return Err(ProviderError::ApiError {
                provider: "anthropic".to_string(),
                status: status.as_u16(),
                body: body_text,
            });
        }

        let raw: serde_json::Value = response.json().await?;

        // Extract text and tool_use blocks from content array
        let content_blocks = raw["content"].as_array().cloned().unwrap_or_default();

        let mut text_parts: Vec<String> = Vec::new();
        let mut tool_calls: Vec<ToolCall> = Vec::new();

        for block in &content_blocks {
            match block["type"].as_str().unwrap_or("") {
                "text" => {
                    if let Some(text) = block["text"].as_str() {
                        text_parts.push(text.to_string());
                    }
                }
                "tool_use" => {
                    let id = block["id"].as_str().unwrap_or("").to_string();
                    let name = block["name"].as_str().unwrap_or("").to_string();
                    let input = block["input"].clone();
                    tool_calls.push(ToolCall { id, name, arguments: input });
                }
                _ => {}
            }
        }

        let finish_reason = match raw["stop_reason"].as_str().unwrap_or("end_turn") {
            "tool_use" => FinishReason::ToolUse,
            "max_tokens" => FinishReason::Length,
            _ => FinishReason::Stop,
        };

        let prompt_tokens = raw["usage"]["input_tokens"].as_u64().unwrap_or(0);
        let completion_tokens = raw["usage"]["output_tokens"].as_u64().unwrap_or(0);
        let total_tokens = prompt_tokens + completion_tokens;

        let usage = TokenUsage {
            prompt_tokens,
            completion_tokens,
            total_tokens,
            cost_estimate_usd: None,
        };

        let model = raw["model"]
            .as_str()
            .unwrap_or(&request.model)
            .to_string();

        let fingerprint = format!("anthropic:{}:{}", model, self.api_version);

        let content = if text_parts.is_empty() {
            Content::Text(String::new())
        } else {
            Content::Text(text_parts.join(""))
        };

        Ok(ModelResponse {
            content,
            tool_calls: if tool_calls.is_empty() { None } else { Some(tool_calls) },
            finish_reason,
            usage,
            model,
            fingerprint,
            raw_response: Some(raw),
        })
    }

    async fn list_models(&self) -> Result<Vec<String>> {
        Ok(vec![
            "claude-opus-4-5".to_string(),
            "claude-sonnet-4-5".to_string(),
            "claude-haiku-4-5".to_string(),
            "claude-opus-4".to_string(),
            "claude-sonnet-4".to_string(),
            "claude-haiku-3-5".to_string(),
            "claude-3-5-sonnet-20241022".to_string(),
            "claude-3-5-haiku-20241022".to_string(),
            "claude-3-opus-20240229".to_string(),
        ])
    }

    async fn get_fingerprint(&self, model: &str) -> Result<String> {
        Ok(format!("anthropic:{}:{}", model, self.api_version))
    }
}
