use crate::canonical::{Content, FinishReason, Message, ModelRequest, ModelResponse, Role, ToolCall};
use crate::error::{ProviderError, Result};
use crate::traits::ModelProvider;
use pearity_core::TokenUsage;

pub struct HttpProvider {
    client: reqwest::Client,
    endpoint: String,
    api_key: Option<String>,
    model: String,
}

impl HttpProvider {
    pub fn new(endpoint: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            endpoint: endpoint.into(),
            api_key: None,
            model: model.into(),
        }
    }

    pub fn with_api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }
}

fn build_messages(messages: &[Message]) -> Vec<serde_json::Value> {
    messages
        .iter()
        .map(|msg| {
            let role = match &msg.role {
                Role::System => "system",
                Role::User => "user",
                Role::Assistant => "assistant",
                Role::Tool => "tool",
            };

            let mut obj = serde_json::json!({
                "role": role,
                "content": msg.content.as_text(),
            });

            if let Some(tool_call_id) = &msg.tool_call_id {
                obj["tool_call_id"] = serde_json::Value::String(tool_call_id.clone());
            }

            if let Some(tool_calls) = &msg.tool_calls {
                let tc: Vec<serde_json::Value> = tool_calls
                    .iter()
                    .map(|tc| {
                        serde_json::json!({
                            "id": tc.id,
                            "type": "function",
                            "function": {
                                "name": tc.name,
                                "arguments": tc.arguments.to_string(),
                            }
                        })
                    })
                    .collect();
                obj["tool_calls"] = serde_json::Value::Array(tc);
            }

            obj
        })
        .collect()
}

impl ModelProvider for HttpProvider {
    fn name(&self) -> &str {
        "http"
    }

    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse> {
        let messages = build_messages(&request.messages);

        let model = if request.model.is_empty() {
            self.model.clone()
        } else {
            request.model.clone()
        };

        let mut body = serde_json::json!({
            "model": model,
            "messages": messages,
        });

        if let Some(temp) = request.parameters.temperature {
            body["temperature"] = serde_json::json!(temp);
        }
        if let Some(max_tokens) = request.parameters.max_tokens {
            body["max_tokens"] = serde_json::json!(max_tokens);
        }
        if let Some(top_p) = request.parameters.top_p {
            body["top_p"] = serde_json::json!(top_p);
        }
        if let Some(stop) = &request.parameters.stop_sequences {
            if !stop.is_empty() {
                body["stop"] = serde_json::json!(stop);
            }
        }

        if let Some(tools) = &request.tools {
            let tools_json: Vec<serde_json::Value> = tools
                .iter()
                .map(|t| {
                    serde_json::json!({
                        "type": "function",
                        "function": {
                            "name": t.name,
                            "description": t.description,
                            "parameters": t.parameters,
                        }
                    })
                })
                .collect();
            body["tools"] = serde_json::Value::Array(tools_json);
        }

        let url = format!("{}/chat/completions", self.endpoint);
        let mut req_builder = self
            .client
            .post(&url)
            .header("Content-Type", "application/json");

        if let Some(key) = &self.api_key {
            req_builder = req_builder.header("Authorization", format!("Bearer {}", key));
        }

        let response = req_builder.json(&body).send().await?;

        let status = response.status();
        if !status.is_success() {
            let body_text = response.text().await.unwrap_or_default();
            return Err(ProviderError::ApiError {
                provider: "http".to_string(),
                status: status.as_u16(),
                body: body_text,
            });
        }

        let raw: serde_json::Value = response.json().await?;

        let choice = raw["choices"]
            .get(0)
            .ok_or_else(|| ProviderError::Other("No choices in HTTP provider response".to_string()))?;

        let message = &choice["message"];
        let content_str = message["content"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let tool_calls: Option<Vec<ToolCall>> = message["tool_calls"]
            .as_array()
            .filter(|arr| !arr.is_empty())
            .map(|arr| {
                arr.iter()
                    .map(|tc| {
                        let id = tc["id"].as_str().unwrap_or("").to_string();
                        let name = tc["function"]["name"].as_str().unwrap_or("").to_string();
                        let args_str = tc["function"]["arguments"].as_str().unwrap_or("{}");
                        let arguments: serde_json::Value =
                            serde_json::from_str(args_str).unwrap_or(serde_json::Value::Null);
                        ToolCall { id, name, arguments }
                    })
                    .collect()
            });

        let finish_reason = match choice["finish_reason"].as_str().unwrap_or("stop") {
            "tool_calls" => FinishReason::ToolUse,
            "length" => FinishReason::Length,
            _ => FinishReason::Stop,
        };

        let prompt_tokens = raw["usage"]["prompt_tokens"].as_u64().unwrap_or(0);
        let completion_tokens = raw["usage"]["completion_tokens"].as_u64().unwrap_or(0);
        let total_tokens = raw["usage"]["total_tokens"]
            .as_u64()
            .unwrap_or(prompt_tokens + completion_tokens);

        let usage = TokenUsage {
            prompt_tokens,
            completion_tokens,
            total_tokens,
            cost_estimate_usd: None,
        };

        let response_model = raw["model"]
            .as_str()
            .unwrap_or(&model)
            .to_string();

        let fingerprint = raw["system_fingerprint"]
            .as_str()
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("http:{}", response_model));

        Ok(ModelResponse {
            content: Content::Text(content_str),
            tool_calls,
            finish_reason,
            usage,
            model: response_model,
            fingerprint,
            raw_response: Some(raw),
        })
    }

    async fn list_models(&self) -> Result<Vec<String>> {
        let url = format!("{}/models", self.endpoint);
        let mut req_builder = self.client.get(&url);

        if let Some(key) = &self.api_key {
            req_builder = req_builder.header("Authorization", format!("Bearer {}", key));
        }

        let response = req_builder.send().await?;

        let status = response.status();
        if !status.is_success() {
            let body_text = response.text().await.unwrap_or_default();
            return Err(ProviderError::ApiError {
                provider: "http".to_string(),
                status: status.as_u16(),
                body: body_text,
            });
        }

        let raw: serde_json::Value = response.json().await?;
        let empty = vec![];
        let models: Vec<String> = raw["data"]
            .as_array()
            .unwrap_or(&empty)
            .iter()
            .filter_map(|m| m["id"].as_str().map(|s| s.to_string()))
            .collect();

        Ok(models)
    }

    async fn get_fingerprint(&self, model: &str) -> Result<String> {
        Ok(format!("http:{}", model))
    }
}
