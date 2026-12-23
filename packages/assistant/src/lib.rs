//! The language model behind the assistant (`LanguageModel` of the core): any server that speaks
//! the chat completions API, such as Ollama, llama.cpp, vLLM or a hosted one.

use std::fmt;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::StreamExt;
use inkspace_core::{DomainError, DomainResult, LanguageModel};
use inkspace_security::{ClientError, http_client};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use url::Url;

/// The longest wait for a whole answer. A model on a small machine needs a while.
const ANSWER_TIME: Duration = Duration::from_secs(120);
const MAX_ANSWER: usize = 1024 * 1024;

#[derive(Clone, Eq, PartialEq)]
pub struct ChatModelConfig {
    /// The part of the address before `/chat/completions`.
    pub url: Url,
    pub model: String,
    pub key: Option<String>,
}

impl fmt::Debug for ChatModelConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ChatModelConfig")
            .field("url", &self.url.as_str())
            .field("model", &self.model)
            .finish_non_exhaustive()
    }
}

pub struct ChatModel {
    config: ChatModelConfig,
    http: Client,
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    content: Option<String>,
}

impl ChatModel {
    pub fn new(config: ChatModelConfig) -> Result<Self, ClientError> {
        Ok(Self {
            http: http_client(config.url.as_str(), None)?,
            config,
        })
    }
}

#[async_trait]
impl LanguageModel for ChatModel {
    async fn answer(&self, instructions: &str, prompt: &str) -> DomainResult<String> {
        let failed = |detail: String| {
            tracing::warn!(detail, "assistant.answer.failed");
            DomainError::unavailable("The assistant does not answer right now.", "AI_UNAVAILABLE")
        };
        let address = format!(
            "{}/chat/completions",
            self.config.url.as_str().trim_end_matches('/')
        );
        let mut request = self.http.post(address).timeout(ANSWER_TIME).json(&json!({
            "model": self.config.model,
            "messages": [
                { "role": "system", "content": instructions },
                { "role": "user", "content": prompt },
            ],
            "stream": false,
        }));
        if let Some(key) = &self.config.key {
            request = request.bearer_auth(key);
        }
        let response = request
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|error| failed(error.without_url().to_string()))?;
        let mut body = Vec::new();
        let mut chunks = response.bytes_stream();
        while let Some(chunk) = chunks.next().await {
            let chunk = chunk.map_err(|error| failed(error.without_url().to_string()))?;
            body.extend_from_slice(&chunk);
            if body.len() > MAX_ANSWER {
                return Err(failed("too large".to_owned()));
            }
        }
        let completion: Completion =
            serde_json::from_slice(&body).map_err(|error| failed(error.to_string()))?;
        let content = completion.choices.into_iter().next();
        content
            .and_then(|choice| choice.message.content)
            .map(|content| without_thoughts(&content).to_owned())
            .filter(|content| !content.is_empty())
            .ok_or_else(|| failed("empty".to_owned()))
    }
}

/// Some models write what they think before the answer, between `<think>` marks.
fn without_thoughts(content: &str) -> &str {
    let content = content.trim();
    if content.starts_with("<think>") {
        content
            .split_once("</think>")
            .map_or("", |(_, answer)| answer.trim())
    } else {
        content
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{body_partial_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    async fn answer(response: ResponseTemplate) -> DomainResult<String> {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .and(header("authorization", "Bearer key"))
            .and(body_partial_json(json!({ "model": "small", "messages": [
                { "role": "system", "content": "be brief" },
                { "role": "user", "content": "hello" },
            ] })))
            .respond_with(response)
            .mount(&server)
            .await;
        let config = ChatModelConfig {
            url: Url::parse(&format!("{}/v1", server.uri())).expect("address"),
            model: "small".to_owned(),
            key: Some("key".to_owned()),
        };
        assert!(!format!("{config:?}").contains("key"));
        let model = ChatModel::new(config).expect("a client");
        model.answer("be brief", "hello").await
    }

    fn says(content: &str) -> ResponseTemplate {
        ResponseTemplate::new(200)
            .set_body_json(json!({ "choices": [{ "message": { "content": content } }] }))
    }

    #[tokio::test]
    async fn returns_the_answer_without_the_thoughts() {
        assert_eq!(answer(says(" Hi. ")).await.expect("answered"), "Hi.");
        let thinking = says("<think>a greeting</think>\n\nHi.");
        assert_eq!(answer(thinking).await.expect("answered"), "Hi.");
    }

    #[tokio::test]
    async fn says_when_there_is_no_answer() {
        for response in [
            says(""),
            says("<think>on and on"),
            ResponseTemplate::new(200).set_body_string("<html>"),
            ResponseTemplate::new(200).set_body_json(json!({ "choices": [] })),
            ResponseTemplate::new(401),
        ] {
            let error = answer(response).await.expect_err("no answer");
            assert_eq!(error.code(), "AI_UNAVAILABLE");
        }
    }
}
