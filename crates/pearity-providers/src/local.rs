use crate::canonical::{ModelRequest, ModelResponse};
use crate::error::Result;
use crate::http::HttpProvider;
use crate::traits::ModelProvider;

pub struct LocalProvider {
    inner: HttpProvider,
}

impl LocalProvider {
    pub fn new(endpoint: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            inner: HttpProvider::new(endpoint, model),
        }
    }
}

impl ModelProvider for LocalProvider {
    fn name(&self) -> &str {
        "local"
    }

    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse> {
        self.inner.complete(request).await
    }

    async fn list_models(&self) -> Result<Vec<String>> {
        self.inner.list_models().await
    }

    async fn get_fingerprint(&self, model: &str) -> Result<String> {
        self.inner.get_fingerprint(model).await
    }
}
