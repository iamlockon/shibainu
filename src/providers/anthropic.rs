use crate::prompt::SHIBA_SYSTEM_PROMPT;
use crate::providers::{Message, TokenStream};
use anyhow::{Context, Result};
use async_stream::stream;
use futures::StreamExt;
use serde_json::Value;

pub struct AnthropicProvider {
    pub api_key: String,
    pub model: String,
}

impl AnthropicProvider {
    pub fn new(api_key: String, model: String) -> Self {
        Self { api_key, model }
    }

    pub async fn stream(&self, messages: &[Message]) -> Result<TokenStream> {
        let client = reqwest::Client::new();
        let body = serde_json::json!({
            "model": self.model,
            "max_tokens": 1024,
            "system": SHIBA_SYSTEM_PROMPT,
            "stream": true,
            "messages": messages.iter().map(|m| serde_json::json!({
                "role": m.role.to_string(),
                "content": m.content
            })).collect::<Vec<_>>()
        });

        let response = client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .context("sending request to Anthropic")?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("Anthropic API error {}: {}", status, text);
        }

        let mut byte_stream = response.bytes_stream();
        let s = stream! {
            let mut buf = String::new();
            while let Some(chunk) = byte_stream.next().await {
                let bytes = match chunk {
                    Ok(b) => b,
                    Err(e) => { yield Err(anyhow::anyhow!(e)); return; }
                };
                buf.push_str(&String::from_utf8_lossy(&bytes));
                let mut offset = 0;
                while let Some(rel_pos) = buf[offset..].find("\n\n") {
                    let event = buf[offset..offset + rel_pos].to_string();
                    offset += rel_pos + 2;
                    for line in event.lines() {
                        if let Some(data) = line.strip_prefix("data: ") {
                            if data == "[DONE]" { return; }
                            if let Ok(json) = serde_json::from_str::<Value>(data) {
                                if json["type"] == "content_block_delta" {
                                    if let Some(text) = json["delta"]["text"].as_str() {
                                        yield Ok(text.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
                if offset > 0 {
                    buf = buf[offset..].to_string();
                }
            }
        };

        Ok(Box::pin(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_stores_model() {
        let p = AnthropicProvider::new("key".into(), "claude-sonnet-4-6".into());
        assert_eq!(p.model, "claude-sonnet-4-6");
    }
}

#[cfg(all(test, feature = "integration-tests"))]
mod integration {
    use super::*;
    use crate::providers::{Message, Role};
    use futures::StreamExt;

    #[tokio::test]
    async fn streams_tokens_from_anthropic() {
        let key = std::env::var("ANTHROPIC_API_KEY").expect("ANTHROPIC_API_KEY required");
        let p = AnthropicProvider::new(key, "claude-haiku-4-5-20251001".into());
        let messages = vec![Message {
            role: Role::User,
            content: "say wow".into(),
        }];
        let mut stream = p.stream(&messages).await.unwrap();
        let mut tokens = Vec::new();
        while let Some(tok) = stream.next().await {
            tokens.push(tok.unwrap());
        }
        assert!(!tokens.is_empty());
    }
}
