pub mod canonical;
pub mod error;
pub mod traits;
pub mod preset;
pub mod openai;
pub mod anthropic;
pub mod http;
pub mod local;

pub use canonical::{ModelRequest, ModelResponse, Message, Role, Content, ContentBlock, ToolCall, ToolDefinition, FinishReason};
pub use traits::ModelProvider;
pub use preset::PresetResolver;
pub use openai::OpenAiProvider;
pub use anthropic::AnthropicProvider;
pub use http::HttpProvider;
