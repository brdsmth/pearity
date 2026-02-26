use chrono::{DateTime, Utc};
use crate::hash::ContentHash;
use crate::run::StepId;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepType {
    ModelCall,
    ToolCall,
    Computation,
    Branch,
    Eval,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_estimate_usd: Option<f64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModelCallData {
    pub preset: String,
    pub request_hash: ContentHash,
    pub response_hash: ContentHash,
    pub provider: String,
    pub model_id: String,
    pub fingerprint: String,
    pub usage: TokenUsage,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolCallData {
    pub tool_name: String,
    pub tool_schema_hash: String,
    pub request_hash: ContentHash,
    pub response_hash: ContentHash,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ComputationData {
    pub description: String,
    pub input_hash: ContentHash,
    pub output_hash: ContentHash,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Step {
    pub id: StepId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_step_id: Option<StepId>,
    pub step_type: StepType,
    pub name: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_call: Option<ModelCallData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call: Option<ToolCallData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub computation: Option<ComputationData>,
    pub children: Vec<StepId>,
    pub content_hash: ContentHash,
}
