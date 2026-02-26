use crate::canonical::{ModelRequest, ModelResponse};
use crate::error::Result;

pub trait ModelProvider: Send + Sync {
    fn name(&self) -> &str;
    fn complete(
        &self,
        request: ModelRequest,
    ) -> impl std::future::Future<Output = Result<ModelResponse>> + Send;
    fn list_models(&self) -> impl std::future::Future<Output = Result<Vec<String>>> + Send;
    fn get_fingerprint(
        &self,
        model: &str,
    ) -> impl std::future::Future<Output = Result<String>> + Send;
}

/// Object-safe version of ModelProvider for use with `Arc<dyn DynModelProvider>`.
pub trait DynModelProvider: Send + Sync {
    fn name(&self) -> &str;
    fn complete_boxed<'a>(
        &'a self,
        request: ModelRequest,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<ModelResponse>> + Send + 'a>>;
    fn list_models_boxed<'a>(
        &'a self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<String>>> + Send + 'a>>;
}

impl<T: ModelProvider> DynModelProvider for T {
    fn name(&self) -> &str {
        ModelProvider::name(self)
    }

    fn complete_boxed<'a>(
        &'a self,
        request: ModelRequest,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<ModelResponse>> + Send + 'a>>
    {
        Box::pin(self.complete(request))
    }

    fn list_models_boxed<'a>(
        &'a self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<String>>> + Send + 'a>>
    {
        Box::pin(self.list_models())
    }
}
