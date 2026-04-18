use crate::prompt::SHIBA_SYSTEM_PROMPT;
use crate::providers::{Message, TokenStream};
use anyhow::{Context, Result};
use async_stream::stream;
use futures::StreamExt;
use serde_json::Value;

pub struct OpenAIProvider {
    pub api_key: String,
    pub model: String,
}

impl OpenAIProvider {
    pub fn new(api_key: String, model: String) -> Self {
        Self { api_key, model }
    }

    pub async fn stream(&self, messages: &[Message]) -> Result<TokenStream> {
        let client = reqwest::Client::new();
        let mut all_messages = vec![serde_json::json!({
            "role": "system",
            "content": SHIBA_SYSTEM_PROMPT
        })];
        all_messages.extend(messages.iter().map(|m| serde_json::json!({
            "role": m.role.to_string(),
            "content": m.content
        })));

        let body = serde_json::json!({
            "model": self.model,
            "stream": true,
            "messages": all_messages
        });

        let response = client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .context("sending request to OpenAI")?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("OpenAI API error {}: {}", status, text);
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
                while let Some(rel_pos) = buf[offset..].find('\n') {
                    let line = buf[offset..offset + rel_pos].trim_end_matches('\r').to_string();
                    offset += rel_pos + 1;
                    if let Some(data) = line.strip_prefix("data: ") {
                        if data == "[DONE]" { return; }
                        if let Ok(json) = serde_json::from_str::<Value>(data) {
                            if let Some(content) = json["choices"][0]["delta"]["content"].as_str() {
                                if !content.is_empty() {
                                    yield Ok(content.to_string());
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
        let p = OpenAIProvider::new("key".into(), "gpt-4o".into());
        assert_eq!(p.model, "gpt-4o");
    }
}

#[cfg(all(test, feature = "integration-tests"))]
mod integration {
    use super::*;
    use crate::providers::{Message, Role};
    use futures::StreamExt;

    #[tokio::test]
    async fn streams_tokens_from_openai() {
        let key = std::env::var("OPENAI_API_KEY").expect("OPENAI_API_KEY required");
        let p = OpenAIProvider::new(key, "gpt-4o-mini".into());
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
