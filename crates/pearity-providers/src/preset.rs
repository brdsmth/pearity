use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::Arc;

use crate::canonical::{Message, ModelRequest};
use crate::error::{ProviderError, Result};
use crate::traits::DynModelProvider;
use pearity_core::config::{PearityConfig, PresetConfig};
use pearity_core::ModelParams;

pub struct PresetResolver {
    presets: BTreeMap<String, PresetConfig>,
    providers: HashMap<String, Arc<dyn DynModelProvider>>,
}

impl PresetResolver {
    pub fn new(config: &PearityConfig) -> Self {
        let presets = config.presets.clone();
        let mut providers: HashMap<String, Arc<dyn DynModelProvider>> = HashMap::new();

        // Auto-detect providers from environment
        if let Some(p) = crate::openai::OpenAiProvider::from_env() {
            providers.insert("openai".to_string(), Arc::new(p));
        }
        if let Some(p) = crate::anthropic::AnthropicProvider::from_env() {
            providers.insert("anthropic".to_string(), Arc::new(p));
        }

        Self { presets, providers }
    }

    pub fn add_provider(&mut self, name: &str, provider: Arc<dyn DynModelProvider>) {
        self.providers.insert(name.to_string(), provider);
    }

    /// Resolve a preset name to a (provider, ModelRequest template) pair.
    pub fn resolve(
        &self,
        preset_name: &str,
        messages: Vec<Message>,
    ) -> Result<(Arc<dyn DynModelProvider>, ModelRequest)> {
        let preset = self
            .presets
            .get(preset_name)
            .ok_or_else(|| ProviderError::PresetNotFound {
                name: preset_name.to_string(),
            })?;

        let provider = self
            .providers
            .get(&preset.provider)
            .ok_or_else(|| ProviderError::ProviderNotConfigured {
                name: preset.provider.clone(),
            })?
            .clone();

        let parameters = preset_to_model_params(preset);

        let request = ModelRequest {
            messages,
            model: preset.model.clone(),
            parameters,
            tools: None,
            system: None,
            metadata: None,
        };

        Ok((provider, request))
    }

    pub fn preset_names(&self) -> Vec<String> {
        self.presets.keys().cloned().collect()
    }
}

fn preset_to_model_params(preset: &PresetConfig) -> ModelParams {
    ModelParams {
        temperature: preset.temperature,
        max_tokens: preset.max_tokens,
        top_p: None,
        stop_sequences: None,
        extra: BTreeMap::new(),
    }
}
