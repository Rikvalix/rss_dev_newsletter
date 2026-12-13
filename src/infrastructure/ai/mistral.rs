use crate::config::AiProperties;

use crate::domain::ai::ai_file_properties_loader::AiFilePropertiesLoader;
use crate::domain::ai::errors::AiError;
use crate::domain::ai::model::{
    AiClassificationItemResponse, AiClassificationResponse, AiSummaryResponse, ShortFeedItem,
};
use crate::ports::ai_i::AiI;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone)]
pub struct MistralAdapter {
    pub api_key: String,
    pub endpoint: String,
    pub client: reqwest::Client,
    pub model: String,
    pub classification_prompt: String,
    pub summary_prompt: String,
    pub classification_schema: String,
    pub summary_schema: String,
    pub reasoning_effort: String,
    pub max_tokens: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatCompletionResponse {
    pub choices: Vec<Choice>,
    pub usage: Usage,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Choice {
    pub message: Message,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Message {
    pub content: Vec<ContentChunk>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ContentChunk {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "thinking")]
    Thinking {
        thinking: Vec<ThinkingChunk>,
        closed: Option<bool>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThinkingChunk {
    pub r#type: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

fn extract_text(response: &ChatCompletionResponse) -> String {
    let mut text = String::new();
    if let Some(choice) = response.choices.first() {
        for chunk in &choice.message.content {
            if let ContentChunk::Text { text: t } = chunk {
                text.push_str(t);
            }
        }
    }
    text
}

// AiI for
impl AiI for MistralAdapter {
    fn new(ai_settings: &AiProperties) -> Result<Self, AiError> {
        let mistral_properties = &ai_settings.mistral;

        Ok(MistralAdapter {
            api_key: ai_settings.mistral.api_key.clone(),
            endpoint: mistral_properties.endpoint.clone(),
            client: reqwest::Client::new(),
            model: mistral_properties.model.clone(),
            classification_prompt: ai_settings.classification_prompt_filename.clone(),
            summary_prompt: ai_settings.summary_prompt_filename.clone(),
            classification_schema: ai_settings
                .classification_json_output_schema_filename
                .clone(),
            summary_schema: ai_settings.summary_json_output_schema_filename.clone(),
            reasoning_effort: ai_settings.reasoning_effort.clone(),
            max_tokens: ai_settings.max_tokens,
        })
    }

    async fn generate_classification(
        &self,
        items: &[ShortFeedItem],
    ) -> Result<AiClassificationResponse, AiError> {
        let content = serde_json::to_string(items)?;
        let response_chat = self
            .post_conversation(
                &content,
                &self.classification_prompt,
                &self.classification_schema,
            )
            .await?;

        let response = extract_text(&response_chat);

        let short_feed_response = serde_json::from_str::<AiClassificationResponse>(&response)?;

        Ok(short_feed_response)
    }

    async fn generate_summary(
        &self,
        items: &[AiClassificationItemResponse],
    ) -> Result<AiSummaryResponse, AiError> {
        let content = serde_json::to_string(&items)?;

        let response_chat = self
            .post_conversation(&content, &self.summary_prompt, &self.summary_schema)
            .await?;

        let response = extract_text(&response_chat);

        let resume_response =
            serde_json::from_str::<AiSummaryResponse>(&response).map_err(|e| AiError {
                message: format!(
                    "summary decode error: {} | len={} | body: {}",
                    e,
                    response.len(),
                    response
                ),
            })?;

        Ok(resume_response)
    }
}

impl MistralAdapter {
    async fn post_conversation(
        &self,
        inputs: &str,
        prompt_path: &str,
        json_output_schema_path: &str,
    ) -> Result<ChatCompletionResponse, AiError> {
        let system_prompt = AiFilePropertiesLoader::load_prompt(prompt_path)?;
        let json_output_schema: serde_json::Value = serde_json::from_str(
            &AiFilePropertiesLoader::load_json_schema(json_output_schema_path)?,
        )?;

        let response = self
            .client
            .post(format!("{}/chat/completions", self.endpoint))
            .header("Content-Type", "application/json")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&json!({
                  "model": self.model,
                  "messages": [
                      { "role": "system", "content": system_prompt },
                      { "role": "user", "content": inputs },
                  ],
                  "max_tokens": self.max_tokens,
                  "reasoning_effort": self.reasoning_effort,
                  "response_format": {
                      "type": "json_schema",
                      "json_schema": {
                          "name": "structured_output",
                          "strict": true,
                          "schema": json_output_schema,
                      },
                  },
            }))
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            return Err(AiError {
                message: format!("HTTP {}: {}", status, body),
            });
        }
        serde_json::from_str::<ChatCompletionResponse>(&body).map_err(|e| AiError {
            message: format!("decode error: {} | body: {}", e, body),
        })
    }
}
