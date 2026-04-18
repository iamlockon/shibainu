mod anthropic;
mod openai;

pub use anthropic::AnthropicProvider;
pub use openai::OpenAIProvider;

use std::pin::Pin;
use futures::Stream;
use anyhow::Result;

#[derive(Debug, Clone, PartialEq)]
pub enum Mood {
    Idle,
    Thinking,
    Responding,
    Confused,
    Smug,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Role {
    User,
    Assistant,
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::User => write!(f, "user"),
            Self::Assistant => write!(f, "assistant"),
        }
    }
}

pub type TokenStream = Pin<Box<dyn Stream<Item = Result<String>> + Send>>;

pub enum ProviderClient {
    Anthropic(AnthropicProvider),
    OpenAI(OpenAIProvider),
}

impl ProviderClient {
    pub fn name(&self) -> &str {
        match self {
            Self::Anthropic(_) => "anthropic",
            Self::OpenAI(_) => "openai",
        }
    }

    pub fn current_model(&self) -> &str {
        match self {
            Self::Anthropic(p) => &p.model,
            Self::OpenAI(p) => &p.model,
        }
    }

    pub fn models(&self) -> Vec<&'static str> {
        match self {
            Self::Anthropic(_) => vec![
                "claude-opus-4-7",
                "claude-sonnet-4-6",
                "claude-haiku-4-5-20251001",
            ],
            Self::OpenAI(_) => vec!["gpt-4o", "gpt-4o-mini", "gpt-4-turbo"],
        }
    }

    pub async fn stream(&self, messages: &[Message]) -> Result<TokenStream> {
        match self {
            Self::Anthropic(p) => p.stream(messages).await,
            Self::OpenAI(p) => p.stream(messages).await,
        }
    }
}
