//! Inference Gateway SDK for Rust
//!
//! This crate provides a Rust client for the Inference Gateway API, allowing interaction
//! with various LLM providers through a unified interface.
//!
//! Data types in [`crate::generated::schemas`] are generated from the upstream
//! `openapi.yaml` and re-exported at the crate root. Run `task generate-types`
//! to regenerate them after a spec bump.

mod ext;
mod generated;

pub use ext::MCP_PROTOCOL_VERSION;
pub use generated::schemas::*;

/// The spec calls this `CreateSFXRequest`; typify lower-cases the acronym when
/// it camel-cases schema names, so the generated type is `CreateSfxRequest`.
/// These aliases keep the spec spelling available - both names refer to the
/// same type.
pub type CreateSFXRequest = CreateSfxRequest;
/// See [`CreateSFXRequest`].
pub type CreateSFXRequestResponseFormat = CreateSfxRequestResponseFormat;
/// See [`CreateSFXRequest`].
pub type CreateSFXRequestOutput = CreateSfxRequestOutput;

use std::future::Future;

use futures_util::{Stream, StreamExt};
use reqwest::multipart::{Form, Part};
use reqwest::{Client, StatusCode};
use thiserror::Error;

/// Stream of Server-Sent Events (SSE) yielded by [`InferenceGatewayAPI::generate_content_stream`].
///
/// This is the SDK's own SSE wrapper used by the streaming function. It is distinct
/// from the spec's [`SsEvent`] (which constrains `event` to a fixed enum) - the
/// streaming function may surface arbitrary event names produced by upstream providers.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct SSEvents {
    pub data: String,
    pub event: Option<String>,
    pub retry: Option<u64>,
}

/// Custom error types for the Inference Gateway SDK
#[derive(Error, Debug)]
pub enum GatewayError {
    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Internal server error: {0}")]
    InternalError(String),

    #[error("Stream error: {0}")]
    StreamError(reqwest::Error),

    #[error("Decoding error: {0}")]
    DecodingError(std::string::FromUtf8Error),

    #[error("Request error: {0}")]
    RequestError(#[from] reqwest::Error),

    #[error("Deserialization error: {0}")]
    DeserializationError(serde_json::Error),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Other error: {0}")]
    Other(#[from] Box<dyn std::error::Error + Send + Sync>),
}

/// Request for [`InferenceGatewayAPI::create_image_edit`].
///
/// The edits endpoint takes `multipart/form-data` with binary image uploads,
/// which the codegen cannot express, so this type is hand-written.
#[derive(Debug, Clone, Default)]
pub struct CreateImageEditRequest {
    /// The image to edit, as raw file bytes (png/webp/jpg).
    pub image: Vec<u8>,
    /// A text description of the desired image.
    pub prompt: String,
    /// Optional PNG mask whose transparent areas indicate where to edit.
    pub mask: Option<Vec<u8>>,
    pub model: Option<String>,
    /// Number of images to generate (1-10).
    pub n: Option<i64>,
    pub size: Option<ImageSize>,
    /// `auto`, `standard`, `low`, `medium`, or `high`.
    pub quality: Option<String>,
    /// `url` or `b64_json`.
    pub response_format: Option<String>,
}

/// Result of [`InferenceGatewayAPI::create_transcription`].
///
/// `text` holds the transcript for every `response_format` - the plain,
/// SRT or VTT body for the text formats. `verbose` is set for `verbose_json`.
#[derive(Debug, Clone)]
pub struct Transcription {
    pub text: String,
    pub verbose: Option<CreateTranscriptionResponseVerboseJson>,
}

/// Client for interacting with the Inference Gateway API
pub struct InferenceGatewayClient {
    base_url: String,
    client: Client,
    token: Option<String>,
    tools: Option<Vec<ChatCompletionTool>>,
    max_tokens: Option<i64>,
    temperature: Option<f64>,
}

impl std::fmt::Debug for InferenceGatewayClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InferenceGatewayClient")
            .field("base_url", &self.base_url)
            .field("token", &self.token.as_ref().map(|_| "*****"))
            .finish()
    }
}

/// Query parameters for `GET /v1/models` - every field is optional and only
/// non-empty ones are sent, so the metadata `include` list can be combined
/// with the modality filters in one call.
#[derive(Default, Clone, Debug)]
pub struct ListModelsQuery {
    pub provider: Option<Provider>,
    pub include: Vec<String>,
    pub input_modalities: Vec<Modality>,
    pub output_modalities: Vec<Modality>,
}

impl ListModelsQuery {
    fn to_query_string(&self) -> String {
        let csv = |values: &[String]| values.join(",");
        let modalities = |values: &[Modality]| {
            values
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        };
        let mut query = Vec::new();
        if let Some(provider) = &self.provider {
            query.push(format!("provider={provider}"));
        }
        for (name, value) in [
            ("include", csv(&self.include)),
            ("input_modalities", modalities(&self.input_modalities)),
            ("output_modalities", modalities(&self.output_modalities)),
        ] {
            if !value.is_empty() {
                query.push(format!("{name}={value}"));
            }
        }
        query.join("&")
    }
}

/// Core API interface for the Inference Gateway
pub trait InferenceGatewayAPI {
    /// Lists available models from all providers
    fn list_models(&self) -> impl Future<Output = Result<ListModelsResponse, GatewayError>> + Send;

    /// Lists available models filtered by a specific provider
    fn list_models_by_provider(
        &self,
        provider: Provider,
    ) -> impl Future<Output = Result<ListModelsResponse, GatewayError>> + Send;

    /// Lists available models with additional metadata included, optionally
    /// filtered by a provider. Supported `include` values: `"pricing"`,
    /// `"context_window"`, `"modalities"` - they populate
    /// [`Model::pricing`], [`Model::context_window`], and
    /// [`Model::modalities`] respectively.
    fn list_models_with_include(
        &self,
        provider: Option<Provider>,
        include: &[&str],
    ) -> impl Future<Output = Result<ListModelsResponse, GatewayError>> + Send;

    /// Lists available models whose modalities contain every given input and
    /// output [`Modality`], optionally filtered by a provider. Empty slices
    /// leave that side unfiltered.
    fn list_models_filtered(
        &self,
        provider: Option<Provider>,
        input_modalities: &[Modality],
        output_modalities: &[Modality],
    ) -> impl Future<Output = Result<ListModelsResponse, GatewayError>> + Send;

    /// Lists available models matching a [`ListModelsQuery`], combining the
    /// provider, `include` metadata and modality filters in one request.
    fn list_models_query(
        &self,
        query: &ListModelsQuery,
    ) -> impl Future<Output = Result<ListModelsResponse, GatewayError>> + Send;

    /// Generates content using a specified model
    fn generate_content(
        &self,
        provider: Provider,
        model: &str,
        messages: Vec<Message>,
    ) -> impl Future<Output = Result<CreateChatCompletionResponse, GatewayError>> + Send;

    /// Streams content generation as SSE events from the gateway.
    fn generate_content_stream(
        &self,
        provider: Provider,
        model: &str,
        messages: Vec<Message>,
    ) -> impl Stream<Item = Result<SSEvents, GatewayError>> + Send;

    /// Creates a message via the Anthropic-compatible Messages API.
    ///
    /// Providers without Messages support return [`GatewayError::BadRequest`];
    /// use [`InferenceGatewayAPI::generate_content`] for those providers.
    fn create_message(
        &self,
        provider: Option<Provider>,
        request: CreateMessagesRequest,
    ) -> impl Future<Output = Result<MessagesResponse, GatewayError>> + Send;

    /// Streams a message via the Messages API as SSE events. Each event's
    /// `data` field holds a JSON-serialized [`MessagesStreamEvent`].
    fn create_message_stream(
        &self,
        provider: Option<Provider>,
        request: CreateMessagesRequest,
    ) -> impl Stream<Item = Result<SSEvents, GatewayError>> + Send;

    /// Calls the gateway's own MCP server over JSON-RPC (`POST /mcp`), which
    /// aggregates every configured MCP server behind one endpoint. Requires
    /// `MCP_ENABLED=true` and `MCP_EXPOSE=true` server-side, otherwise the
    /// gateway answers [`GatewayError::Forbidden`].
    ///
    /// Build the request with [`McpjsonrpcRequest::server_discover`],
    /// [`McpjsonrpcRequest::tools_list`] or
    /// [`McpjsonrpcRequest::tools_call`]; the required `MCP-Protocol-Version`,
    /// `Mcp-Method` and `Mcp-Name` headers are derived from it so they cannot
    /// disagree with the body.
    ///
    /// JSON-RPC error envelopes sent with `200`, `400` or `404` are returned as
    /// a response with [`McpjsonrpcResponse::error`] set - a guardrail refusal
    /// (`-32001`, HTTP `403`) instead surfaces as [`GatewayError::Forbidden`]
    /// with the policy message. Only requests with an `id` are supported - the
    /// gateway answers a notification with `202` and no body, which surfaces as
    /// [`GatewayError::Other`].
    fn mcp_json_rpc(
        &self,
        request: McpjsonrpcRequest,
    ) -> impl Future<Output = Result<McpjsonrpcResponse, GatewayError>> + Send;

    /// Fetches the OAuth 2.0 Protected Resource Metadata (RFC 9728) for
    /// `POST /mcp`, which points at the authorization servers that mint tokens
    /// for it. Served without a token.
    ///
    /// Returns [`GatewayError::NotFound`] unless gateway auth is enabled and
    /// the MCP endpoint is exposed.
    fn mcp_protected_resource_metadata(
        &self,
    ) -> impl Future<Output = Result<OAuthProtectedResourceMetadata, GatewayError>> + Send;

    /// Generates images using a specified model via the OpenAI-compatible Images API.
    ///
    /// Providers without Images support return [`GatewayError::BadRequest`];
    /// use [`InferenceGatewayAPI::generate_content`] for those providers.
    fn generate_image(
        &self,
        provider: Provider,
        request: CreateImageRequest,
    ) -> impl Future<Output = Result<ImagesResponse, GatewayError>> + Send;

    /// Answers structured questions about shared evidence via the OpenAI
    /// Decisions API (`POST /decisions`), relayed unchanged.
    ///
    /// Providers without Decisions support return [`GatewayError::BadRequest`].
    fn create_decision(
        &self,
        provider: Provider,
        request: CreateDecisionRequest,
    ) -> impl Future<Output = Result<Decision, GatewayError>> + Send;

    /// Edits or extends an image via the OpenAI-compatible Images API
    /// (`POST /images/edits`, multipart/form-data).
    ///
    /// Providers without Images support return [`GatewayError::BadRequest`].
    fn create_image_edit(
        &self,
        provider: Option<Provider>,
        request: CreateImageEditRequest,
    ) -> impl Future<Output = Result<ImagesResponse, GatewayError>> + Send;

    /// Generates speech audio from text via the OpenAI-compatible Audio API
    /// (`POST /audio/speech`), returning the synthesized audio as raw bytes.
    ///
    /// The response format (and thus the bytes' encoding) is chosen via
    /// `request.response_format`; it defaults to `mp3`.
    ///
    /// Providers without Audio support return [`GatewayError::BadRequest`];
    /// use [`InferenceGatewayAPI::generate_content`] for those providers.
    fn create_speech(
        &self,
        provider: Option<Provider>,
        request: CreateSpeechRequest,
    ) -> impl Future<Output = Result<Vec<u8>, GatewayError>> + Send;

    /// Generates a sound effect from a text prompt, or scores a video when
    /// `request.video` is set to an https URL or a base64 data URI, via the
    /// Audio API (`POST /audio/sfx`), returning the audio as raw bytes.
    ///
    /// The response format (and thus the bytes' encoding) is chosen via
    /// `request.response_format` and defaults to `mp3`. `prompt` is required
    /// unless `video` is given.
    ///
    /// Providers without sound-effect support, or that cannot honor a field,
    /// return [`GatewayError::BadRequest`].
    fn create_sfx(
        &self,
        provider: Option<Provider>,
        request: CreateSFXRequest,
    ) -> impl Future<Output = Result<Vec<u8>, GatewayError>> + Send;

    /// Composes music from a text prompt via the Audio API
    /// (`POST /audio/music`), returning the audio as raw bytes.
    ///
    /// The response format (and thus the bytes' encoding) is chosen via
    /// `request.response_format`; it defaults to `mp3`.
    ///
    /// Providers without music support return [`GatewayError::BadRequest`].
    fn create_music(
        &self,
        provider: Option<Provider>,
        request: CreateMusicRequest,
    ) -> impl Future<Output = Result<Vec<u8>, GatewayError>> + Send;

    /// Transcribes `audio` via the OpenAI-compatible Audio API
    /// (`POST /audio/transcriptions`, multipart/form-data). The bytes are sent
    /// as `file_name`, so `request.file` is ignored - the generated type cannot
    /// carry the upload. Provider models return [`GatewayError::BadRequest`],
    /// and a still-downloading local engine answers `503`.
    fn create_transcription(
        &self,
        provider: Option<Provider>,
        file_name: &str,
        audio: Vec<u8>,
        request: CreateTranscriptionRequest,
    ) -> impl Future<Output = Result<Transcription, GatewayError>> + Send;

    /// Health probe - returns true on HTTP 200, false otherwise.
    fn health_check(&self) -> impl Future<Output = Result<bool, GatewayError>> + Send;
}

impl InferenceGatewayClient {
    /// Creates a new client targeting `base_url`.
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_string(),
            client: Client::new(),
            token: None,
            tools: None,
            max_tokens: None,
            temperature: None,
        }
    }

    /// Creates a client using `INFERENCE_GATEWAY_URL` (or `http://localhost:8080/v1`).
    pub fn new_default() -> Self {
        let base_url = std::env::var("INFERENCE_GATEWAY_URL")
            .unwrap_or_else(|_| "http://localhost:8080/v1".to_string());

        Self::new(&base_url)
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Sets the tools used for subsequent generations.
    pub fn with_tools(mut self, tools: Option<Vec<ChatCompletionTool>>) -> Self {
        self.tools = tools;
        self
    }

    /// Sets the bearer token used for authentication.
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Sets an upper bound for tokens generated per request.
    pub fn with_max_tokens(mut self, max_tokens: Option<i64>) -> Self {
        self.max_tokens = max_tokens;
        self
    }

    /// Sets the sampling temperature (0.0 - 2.0) sent with chat completions,
    /// streaming and non-streaming alike. `None` leaves the schema default (1.0).
    pub fn with_temperature(mut self, temperature: Option<f64>) -> Self {
        self.temperature = temperature;
        self
    }

    /// Sets a total timeout applied to every request made by this client.
    ///
    /// Without it `reqwest` waits indefinitely, so callers otherwise have to
    /// wrap each call in their own timeout. The bound covers reading the
    /// response body as well, so a streaming call is cut off once it elapses -
    /// don't set a short timeout on a client used for
    /// [`InferenceGatewayAPI::generate_content_stream`].
    pub fn with_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.client = Client::builder()
            .timeout(timeout)
            .build()
            .unwrap_or_else(|_| Client::new());
        self
    }

    /// Builds a URL for a route served from the root server rather than the
    /// versioned API prefix (`/health`, `/mcp`, the MCP OAuth metadata), by
    /// stripping a trailing `/v<digits>` segment from the configured base URL.
    fn root_url(&self, path: &str) -> String {
        let trimmed = self.base_url.trim_end_matches('/');
        let root = match trimmed.rsplit_once('/') {
            Some((prefix, last))
                if last.len() >= 2
                    && last.starts_with('v')
                    && last[1..].chars().all(|c| c.is_ascii_digit()) =>
            {
                prefix
            }
            _ => trimmed,
        };
        format!("{root}{path}")
    }

    fn health_url(&self) -> String {
        self.root_url("/health")
    }

    fn messages_url(&self, provider: Option<Provider>) -> String {
        match provider {
            Some(provider) => format!("{}/messages?provider={provider}", self.base_url),
            None => format!("{}/messages", self.base_url),
        }
    }

    /// Posts `request` as JSON to an audio endpoint and returns the raw audio
    /// bytes. Shared by `/audio/speech`, `/audio/sfx` and `/audio/music`, which
    /// are identical apart from the path and the request body.
    async fn post_audio(
        &self,
        path: &str,
        provider: Option<Provider>,
        request: &impl serde::Serialize,
    ) -> Result<Vec<u8>, GatewayError> {
        let mut url = format!("{}/audio/{path}", self.base_url);
        if let Some(provider) = provider {
            url = format!("{url}?provider={provider}");
        }
        let mut req = self.client.post(&url);
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }
        let response = req.json(request).send().await?;
        match response.status() {
            StatusCode::OK => Ok(response.bytes().await?.to_vec()),
            status => Err(map_error_status(status, response).await),
        }
    }

    fn build_chat_request(
        &self,
        model: &str,
        messages: Vec<Message>,
        stream: bool,
    ) -> CreateChatCompletionRequest {
        // `tools` and `max_tokens` are deliberately omitted from streaming
        // requests; every other field falls back to the schema defaults via
        // `Default`. See CLAUDE.md for the streaming asymmetry.
        let mut request = CreateChatCompletionRequest {
            model: model.to_string(),
            messages,
            stream,
            tools: if stream {
                Vec::new()
            } else {
                self.tools.clone().unwrap_or_default()
            },
            max_tokens: if stream { None } else { self.max_tokens },
            ..Default::default()
        };
        // `temperature` is not optional in the schema, so it is only overwritten
        // when configured - otherwise the schema default stands.
        if let Some(temperature) = self.temperature {
            request.temperature = temperature;
        }
        request
    }
}

async fn map_error_status(status: StatusCode, response: reqwest::Response) -> GatewayError {
    // Gateway errors are `{"error": "..."}`; Messages endpoints use the
    // Anthropic shape `{"type": "error", "error": {"type": ..., "message": ...}}`.
    let fallback = || status.canonical_reason().unwrap_or("unknown").to_string();
    let message = match response.json::<serde_json::Value>().await {
        Ok(body) => match body.get("error") {
            Some(serde_json::Value::String(error)) => error.clone(),
            Some(error) => error
                .get("message")
                .and_then(|m| m.as_str())
                .map(str::to_string)
                .unwrap_or_else(fallback),
            None => fallback(),
        },
        Err(_) => fallback(),
    };
    match status {
        StatusCode::UNAUTHORIZED => GatewayError::Unauthorized(message),
        StatusCode::FORBIDDEN => GatewayError::Forbidden(message),
        StatusCode::NOT_FOUND => GatewayError::NotFound(message),
        StatusCode::BAD_REQUEST => GatewayError::BadRequest(message),
        StatusCode::INTERNAL_SERVER_ERROR => GatewayError::InternalError(message),
        other => GatewayError::Other(Box::new(std::io::Error::other(format!(
            "Unexpected status code: {other}"
        )))),
    }
}

fn sse_stream<B>(
    client: Client,
    token: Option<String>,
    url: String,
    body: B,
) -> impl Stream<Item = Result<SSEvents, GatewayError>> + Send
where
    B: serde::Serialize + Send + 'static,
{
    async_stream::try_stream! {
        let mut request = client.post(&url);
        if let Some(token) = token {
            request = request.bearer_auth(token);
        }
        let response = request.json(&body).send().await?;
        let mut stream = response.bytes_stream();
        let mut parser = SseParser::default();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            for line in String::from_utf8_lossy(&chunk).lines() {
                if let Some(event) = parser.push_line(line) {
                    yield event;
                }
            }
        }
    }
}

/// Pure SSE frame parser that accumulates `event:` and `data:` lines into [`SSEvents`].
///
/// Kept free of I/O so the line rules can be unit-tested without an HTTP server.
#[derive(Default)]
struct SseParser {
    event: Option<String>,
    data: Option<String>,
}

impl SseParser {
    /// Feeds one line and returns a complete event when a blank line ends a frame with data.
    fn push_line(&mut self, line: &str) -> Option<SSEvents> {
        if line.is_empty()
            && let Some(data) = self.data.take()
        {
            return Some(SSEvents {
                data,
                event: self.event.take(),
                retry: None,
            });
        }
        if let Some(event) = line.strip_prefix("event:") {
            self.event = Some(event.trim().to_string());
        } else if let Some(data) = line.strip_prefix("data:") {
            self.data = Some(data.trim().to_string());
        }
        None
    }
}

impl InferenceGatewayClient {
    async fn fetch_models(&self, query: &str) -> Result<ListModelsResponse, GatewayError> {
        let url = if query.is_empty() {
            format!("{}/models", self.base_url)
        } else {
            format!("{}/models?{}", self.base_url, query)
        };
        let mut request = self.client.get(&url);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }

        let response = request.send().await?;
        match response.status() {
            StatusCode::OK => Ok(response.json().await?),
            status => Err(map_error_status(status, response).await),
        }
    }
}

impl InferenceGatewayAPI for InferenceGatewayClient {
    async fn list_models(&self) -> Result<ListModelsResponse, GatewayError> {
        self.fetch_models("").await
    }

    async fn list_models_by_provider(
        &self,
        provider: Provider,
    ) -> Result<ListModelsResponse, GatewayError> {
        self.fetch_models(&format!("provider={provider}")).await
    }

    async fn list_models_with_include(
        &self,
        provider: Option<Provider>,
        include: &[&str],
    ) -> Result<ListModelsResponse, GatewayError> {
        self.list_models_query(&ListModelsQuery {
            provider,
            include: include.iter().map(ToString::to_string).collect(),
            ..Default::default()
        })
        .await
    }

    async fn list_models_filtered(
        &self,
        provider: Option<Provider>,
        input_modalities: &[Modality],
        output_modalities: &[Modality],
    ) -> Result<ListModelsResponse, GatewayError> {
        self.list_models_query(&ListModelsQuery {
            provider,
            input_modalities: input_modalities.to_vec(),
            output_modalities: output_modalities.to_vec(),
            ..Default::default()
        })
        .await
    }

    async fn list_models_query(
        &self,
        query: &ListModelsQuery,
    ) -> Result<ListModelsResponse, GatewayError> {
        self.fetch_models(&query.to_query_string()).await
    }

    async fn generate_content(
        &self,
        provider: Provider,
        model: &str,
        messages: Vec<Message>,
    ) -> Result<CreateChatCompletionResponse, GatewayError> {
        let url = format!("{}/chat/completions?provider={}", self.base_url, provider);
        let mut request = self.client.post(&url);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }

        let payload = self.build_chat_request(model, messages, false);
        let response = request.json(&payload).send().await?;

        match response.status() {
            StatusCode::OK => Ok(response.json().await?),
            status => Err(map_error_status(status, response).await),
        }
    }

    fn generate_content_stream(
        &self,
        provider: Provider,
        model: &str,
        messages: Vec<Message>,
    ) -> impl Stream<Item = Result<SSEvents, GatewayError>> + Send {
        let url = format!("{}/chat/completions?provider={}", self.base_url, provider);
        let request_body = self.build_chat_request(model, messages, true);
        sse_stream(self.client.clone(), self.token.clone(), url, request_body)
    }

    async fn create_message(
        &self,
        provider: Option<Provider>,
        mut request: CreateMessagesRequest,
    ) -> Result<MessagesResponse, GatewayError> {
        request.stream = false;
        let mut req = self.client.post(self.messages_url(provider));
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }

        let response = req.json(&request).send().await?;
        match response.status() {
            StatusCode::OK => Ok(response.json().await?),
            status => Err(map_error_status(status, response).await),
        }
    }

    fn create_message_stream(
        &self,
        provider: Option<Provider>,
        mut request: CreateMessagesRequest,
    ) -> impl Stream<Item = Result<SSEvents, GatewayError>> + Send {
        request.stream = true;
        sse_stream(
            self.client.clone(),
            self.token.clone(),
            self.messages_url(provider),
            request,
        )
    }

    async fn mcp_json_rpc(
        &self,
        request: McpjsonrpcRequest,
    ) -> Result<McpjsonrpcResponse, GatewayError> {
        let mut req = self
            .client
            .post(self.root_url("/mcp"))
            .header("MCP-Protocol-Version", request.protocol_version())
            .header("Mcp-Method", request.method.to_string());
        // `Mcp-Name` is required for `tools/call` and must equal `params.name`.
        // Namespaced tool names are `^[a-z0-9_-]+$`, so no base64 encoding of
        // the header value is ever needed.
        if request.method == McpjsonrpcRequestMethod::ToolsCall
            && let Some(serde_json::Value::String(name)) = request.params.get("name")
        {
            req = req.header("Mcp-Name", name.clone());
        }
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }

        let response = req.json(&request).send().await?;
        match response.status() {
            // `400` (`-32020`, `-32022`) and `404` (`-32601`) carry JSON-RPC
            // error envelopes rather than the gateway's `{"error": ...}` shape,
            // so they are handed back as a response instead of a `GatewayError`.
            StatusCode::OK | StatusCode::BAD_REQUEST | StatusCode::NOT_FOUND => {
                Ok(response.json().await?)
            }
            status => Err(map_error_status(status, response).await),
        }
    }

    async fn mcp_protected_resource_metadata(
        &self,
    ) -> Result<OAuthProtectedResourceMetadata, GatewayError> {
        let url = self.root_url("/.well-known/oauth-protected-resource/mcp");
        let response = self.client.get(&url).send().await?;
        match response.status() {
            StatusCode::OK => Ok(response.json().await?),
            status => Err(map_error_status(status, response).await),
        }
    }

    async fn generate_image(
        &self,
        provider: Provider,
        request: CreateImageRequest,
    ) -> Result<ImagesResponse, GatewayError> {
        let url = format!("{}/images/generations?provider={}", self.base_url, provider);
        let mut req = self.client.post(&url);
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }
        let response = req.json(&request).send().await?;
        match response.status() {
            StatusCode::OK => Ok(response.json().await?),
            status => Err(map_error_status(status, response).await),
        }
    }

    async fn create_decision(
        &self,
        provider: Provider,
        request: CreateDecisionRequest,
    ) -> Result<Decision, GatewayError> {
        let url = format!("{}/decisions?provider={}", self.base_url, provider);
        let mut req = self.client.post(&url);
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }
        let response = req.json(&request).send().await?;
        match response.status() {
            StatusCode::OK => Ok(response.json().await?),
            status => Err(map_error_status(status, response).await),
        }
    }

    async fn create_image_edit(
        &self,
        provider: Option<Provider>,
        request: CreateImageEditRequest,
    ) -> Result<ImagesResponse, GatewayError> {
        let mut url = format!("{}/images/edits", self.base_url);
        if let Some(provider) = provider {
            url = format!("{url}?provider={provider}");
        }
        let mut form = Form::new()
            .part("image", Part::bytes(request.image).file_name("image"))
            .text("prompt", request.prompt);
        if let Some(mask) = request.mask {
            form = form.part("mask", Part::bytes(mask).file_name("mask"));
        }
        if let Some(model) = request.model {
            form = form.text("model", model);
        }
        if let Some(n) = request.n {
            form = form.text("n", n.to_string());
        }
        if let Some(size) = request.size {
            form = form.text("size", size.to_string());
        }
        if let Some(quality) = request.quality {
            form = form.text("quality", quality);
        }
        if let Some(response_format) = request.response_format {
            form = form.text("response_format", response_format);
        }
        let mut req = self.client.post(&url);
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }
        let response = req.multipart(form).send().await?;
        match response.status() {
            StatusCode::OK => Ok(response.json().await?),
            status => Err(map_error_status(status, response).await),
        }
    }

    async fn create_speech(
        &self,
        provider: Option<Provider>,
        request: CreateSpeechRequest,
    ) -> Result<Vec<u8>, GatewayError> {
        self.post_audio("speech", provider, &request).await
    }

    async fn create_sfx(
        &self,
        provider: Option<Provider>,
        request: CreateSFXRequest,
    ) -> Result<Vec<u8>, GatewayError> {
        self.post_audio("sfx", provider, &request).await
    }

    async fn create_music(
        &self,
        provider: Option<Provider>,
        request: CreateMusicRequest,
    ) -> Result<Vec<u8>, GatewayError> {
        self.post_audio("music", provider, &request).await
    }

    async fn create_transcription(
        &self,
        provider: Option<Provider>,
        file_name: &str,
        audio: Vec<u8>,
        request: CreateTranscriptionRequest,
    ) -> Result<Transcription, GatewayError> {
        let mut url = format!("{}/audio/transcriptions", self.base_url);
        if let Some(provider) = provider {
            url = format!("{url}?provider={provider}");
        }
        let mut form = Form::new()
            .part("file", Part::bytes(audio).file_name(file_name.to_string()))
            .text("model", request.model)
            .text("response_format", request.response_format.to_string())
            .text("temperature", request.temperature.to_string());
        if let Some(language) = request.language {
            form = form.text("language", language);
        }
        if let Some(prompt) = request.prompt {
            form = form.text("prompt", prompt);
        }
        for granularity in request.timestamp_granularities {
            form = form.text("timestamp_granularities", granularity.to_string());
        }
        let mut req = self.client.post(&url);
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }
        let response = req.multipart(form).send().await?;
        if response.status() != StatusCode::OK {
            return Err(map_error_status(response.status(), response).await);
        }
        match request.response_format {
            CreateTranscriptionRequestResponseFormat::VerboseJson => {
                let verbose: CreateTranscriptionResponseVerboseJson = response.json().await?;
                Ok(Transcription {
                    text: verbose.text.clone(),
                    verbose: Some(verbose),
                })
            }
            CreateTranscriptionRequestResponseFormat::Json => {
                let json: CreateTranscriptionResponseJson = response.json().await?;
                Ok(Transcription {
                    text: json.text,
                    verbose: None,
                })
            }
            _ => Ok(Transcription {
                text: response.text().await?,
                verbose: None,
            }),
        }
    }

    async fn health_check(&self) -> Result<bool, GatewayError> {
        let response = self.client.get(self.health_url()).send().await?;
        Ok(response.status() == StatusCode::OK)
    }
}

#[cfg(test)]
mod tests;
