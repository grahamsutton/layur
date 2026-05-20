//! layur-ai — pluggable AI provider abstraction (BYO model).
//!
//! Phase 0 scaffold. Real adapters (OpenAI-compatible, Anthropic native,
//! local ONNX vision) land in Phase 6. The trait surfaces are defined here
//! up front so downstream crates can take `dyn LlmProvider` parameters
//! without depending on a specific SDK.
//!
//! No other layur crate should import an AI SDK directly — all such use
//! goes through this crate.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[async_trait]
pub trait LlmProvider: Send + Sync + std::fmt::Debug {
    async fn complete(&self, req: ChatRequest) -> Result<ChatResponse, ProviderError>;

    fn capabilities(&self) -> Capabilities;
}

#[async_trait]
pub trait VisionProvider: Send + Sync + std::fmt::Debug {
    /// Detect salient subjects/faces in an image. Used for `crop: subject-aware`.
    ///
    /// The reference `LocalOnnxVisionProvider` (Phase 6) runs entirely offline.
    async fn detect_subjects(
        &self,
        image: DecodedImage<'_>,
    ) -> Result<Vec<BoundingBox>, ProviderError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub system: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub content: String,
    pub finish_reason: FinishReason,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    Stop,
    Length,
    Error,
}

#[derive(Debug, Clone)]
pub struct Capabilities {
    pub streaming: bool,
    pub tool_use: bool,
    pub vision: bool,
    pub max_context: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct DecodedImage<'a> {
    pub bytes: &'a [u8],
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BoundingBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub confidence: f32,
}

#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("transport error: {0}")]
    Transport(String),

    #[error("provider returned error: {0}")]
    Provider(String),

    #[error("response could not be parsed: {0}")]
    Parse(String),
}
