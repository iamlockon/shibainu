use crate::providers::{Message, TokenStream};
use anyhow::Result;

pub struct OpenAIProvider {
    pub api_key: String,
    pub model: String,
}

impl OpenAIProvider {
    pub fn new(api_key: String, model: String) -> Self {
        Self { api_key, model }
    }

    pub async fn stream(&self, _messages: &[Message]) -> Result<TokenStream> {
        Ok(Box::pin(futures::stream::empty()))
    }
}
