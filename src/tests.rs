use crate::{
    ChatCompletionNamedToolChoice, ChatCompletionNamedToolChoiceFunction, ChatCompletionTool,
    ChatCompletionToolChoiceOption, ChatCompletionToolChoiceOptionString, ChatCompletionToolType,
    ContextWindowSource, CreateChatCompletionRequest, CreateChatCompletionRequestReasoningEffort,
    CreateChatCompletionRequestResponseFormat, CreateChatCompletionRequestStop,
    CreateChatCompletionResponse, CreateChatCompletionStreamResponse, CreateDecisionRequest,
    CreateDecisionRequestInput, CreateImageEditRequest, CreateImageRequest,
    CreateImageRequestQuality, CreateMessagesRequest, CreateMusicRequest,
    CreateMusicRequestResponseFormat, CreateSFXRequest, CreateSFXRequestOutput,
    CreateSFXRequestResponseFormat, CreateSpeechRequest, CreateTranscriptionRequest,
    CreateTranscriptionRequestResponseFormat, CreateTranscriptionRequestTimestampGranularitiesItem,
    DecisionQuestion, DecisionQuestionType, FinishReason, FunctionObject, FunctionParameters,
    GatewayError, ImageSize, InferenceGatewayAPI, InferenceGatewayClient, ListModelsQuery,
    MCP_PROTOCOL_VERSION, McpjsonrpcRequest, Message, MessageContent, MessageRole, MessagesMessage,
    MessagesMessageContent, MessagesMessageRole, MessagesResponseContentBlock,
    MessagesResponseStopReason, MessagesStreamEvent, MessagesStreamEventType, Modality,
    PricingSource, Provider, ResponseFormatJsonObject, ResponseFormatJsonObjectType,
    ResponseFormatJsonSchema, ResponseFormatJsonSchemaJsonSchema, ResponseFormatJsonSchemaType,
    ResponseFormatText, ResponseFormatTextType, SseParser,
};
use futures_util::{StreamExt, pin_mut};
use mockito::{Matcher, Server};
use serde_json::json;

fn user_message(text: &str) -> Message {
    Message {
        role: MessageRole::User,
        content: MessageContent::String(text.to_string()),
        reasoning: None,
        reasoning_content: None,
        tool_call_id: None,
        tool_calls: Vec::new(),
    }
}

fn system_message(text: &str) -> Message {
    Message {
        role: MessageRole::System,
        content: MessageContent::String(text.to_string()),
        reasoning: None,
        reasoning_content: None,
        tool_call_id: None,
        tool_calls: Vec::new(),
    }
}

fn function_params(value: serde_json::Value) -> FunctionParameters {
    let map = value
        .as_object()
        .expect("function_params requires a JSON object")
        .clone();
    FunctionParameters(map)
}

type ExpectedEvent<'a> = (Option<&'a str>, &'a str);

#[test]
fn test_sse_parser_push_line() {
    let cases: Vec<(&str, Vec<&str>, Vec<ExpectedEvent>)> = vec![
        ("data only", vec!["data: hello", ""], vec![(None, "hello")]),
        (
            "event plus data",
            vec!["event: message-start", "data: {\"a\":1}", ""],
            vec![(Some("message-start"), "{\"a\":1}")],
        ),
        ("blank line without pending data", vec!["", ""], vec![]),
        (
            "unhandled retry field is ignored",
            vec!["retry: 3000", "data: x", ""],
            vec![(None, "x")],
        ),
        (
            "event is reset between frames",
            vec!["event: a", "data: 1", "", "data: 2", ""],
            vec![(Some("a"), "1"), (None, "2")],
        ),
    ];

    for (name, lines, expected) in cases {
        let mut parser = SseParser::default();
        let events: Vec<_> = lines
            .into_iter()
            .filter_map(|line| parser.push_line(line))
            .collect();
        let actual: Vec<_> = events
            .iter()
            .map(|e| (e.event.as_deref(), e.data.as_str()))
            .collect();
        assert_eq!(actual, expected, "case: {name}");
        assert!(events.iter().all(|e| e.retry.is_none()), "case: {name}");
    }
}

#[test]
fn test_provider_serialization() {
    let providers = vec![
        (Provider::Ollama, "ollama"),
        (Provider::OllamaCloud, "ollama_cloud"),
        (Provider::Groq, "groq"),
        (Provider::Openai, "openai"),
        (Provider::Cloudflare, "cloudflare"),
        (Provider::Cohere, "cohere"),
        (Provider::Anthropic, "anthropic"),
        (Provider::Deepseek, "deepseek"),
        (Provider::Google, "google"),
        (Provider::Mistral, "mistral"),
        (Provider::Minimax, "minimax"),
        (Provider::Moonshot, "moonshot"),
        (Provider::Nvidia, "nvidia"),
    ];

    for (provider, expected) in providers {
        let json = serde_json::to_string(&provider).unwrap();
        assert_eq!(json, format!("\"{}\"", expected));
    }
}

#[test]
fn test_provider_deserialization() {
    let test_cases = vec![
        ("\"ollama\"", Provider::Ollama),
        ("\"ollama_cloud\"", Provider::OllamaCloud),
        ("\"groq\"", Provider::Groq),
        ("\"llamacpp\"", Provider::Llamacpp),
        ("\"openai\"", Provider::Openai),
        ("\"cloudflare\"", Provider::Cloudflare),
        ("\"cohere\"", Provider::Cohere),
        ("\"anthropic\"", Provider::Anthropic),
        ("\"deepseek\"", Provider::Deepseek),
        ("\"google\"", Provider::Google),
        ("\"mistral\"", Provider::Mistral),
        ("\"minimax\"", Provider::Minimax),
        ("\"moonshot\"", Provider::Moonshot),
        ("\"nvidia\"", Provider::Nvidia),
    ];

    for (json, expected) in test_cases {
        let provider: Provider = serde_json::from_str(json).unwrap();
        assert_eq!(provider, expected);
    }
}

#[test]
fn test_provider_moonshot_present() {
    let provider: Provider = serde_json::from_str("\"moonshot\"").unwrap();
    assert_eq!(provider, Provider::Moonshot);
    assert_eq!(provider.to_string(), "moonshot");
    assert_eq!(Provider::try_from("moonshot").unwrap(), Provider::Moonshot);
}

#[test]
fn test_provider_llamacpp_present() {
    let provider: Provider = serde_json::from_str("\"llamacpp\"").unwrap();
    assert_eq!(provider, Provider::Llamacpp);
    assert_eq!(provider.to_string(), "llamacpp");
    assert_eq!(Provider::try_from("llamacpp").unwrap(), Provider::Llamacpp);
}

#[test]
fn test_message_serialization_with_tool_call_id() {
    let mut message_with_tool = system_message("ignored");
    message_with_tool.role = MessageRole::Tool;
    message_with_tool.content = MessageContent::String("The weather is sunny".to_string());
    message_with_tool.tool_call_id = Some("call_123".to_string());

    let serialized = serde_json::to_string(&message_with_tool).unwrap();
    let actual: serde_json::Value = serde_json::from_str(&serialized).unwrap();
    let expected: serde_json::Value = serde_json::from_str(
        r#"{"role":"tool","content":"The weather is sunny","tool_call_id":"call_123"}"#,
    )
    .unwrap();
    assert_eq!(actual, expected);

    let message_without_tool = user_message("What's the weather?");
    let serialized = serde_json::to_string(&message_without_tool).unwrap();
    let actual: serde_json::Value = serde_json::from_str(&serialized).unwrap();
    let expected: serde_json::Value =
        serde_json::from_str(r#"{"role":"user","content":"What's the weather?"}"#).unwrap();
    assert_eq!(actual, expected);

    let deserialized: Message = serde_json::from_str(
        r#"{"role":"tool","content":"The weather is sunny","tool_call_id":"call_123"}"#,
    )
    .unwrap();
    assert_eq!(deserialized.role, MessageRole::Tool);
    match deserialized.content {
        MessageContent::String(ref s) => assert_eq!(s, "The weather is sunny"),
        _ => panic!("expected string content"),
    }
    assert_eq!(deserialized.tool_call_id, Some("call_123".to_string()));
}

#[test]
fn test_provider_display() {
    let providers = vec![
        (Provider::Ollama, "ollama"),
        (Provider::OllamaCloud, "ollama_cloud"),
        (Provider::Groq, "groq"),
        (Provider::Openai, "openai"),
        (Provider::Cloudflare, "cloudflare"),
        (Provider::Cohere, "cohere"),
        (Provider::Anthropic, "anthropic"),
        (Provider::Deepseek, "deepseek"),
        (Provider::Google, "google"),
        (Provider::Mistral, "mistral"),
        (Provider::Minimax, "minimax"),
        (Provider::Moonshot, "moonshot"),
        (Provider::Nvidia, "nvidia"),
    ];

    for (provider, expected) in providers {
        assert_eq!(provider.to_string(), expected);
    }
}

#[test]
fn test_provider_try_from_lowercase() {
    let test_cases = vec![
        "ollama",
        "openai",
        "google",
        "moonshot",
        "ollama_cloud",
        "nvidia",
    ];
    for case in test_cases {
        let provider: Provider = case.try_into().unwrap_or_else(|_| panic!("parse {case}"));
        assert_eq!(provider.to_string(), case);
    }
    assert!(Provider::try_from("Google").is_err());
}

#[test]
fn test_generate_request_serialization() {
    let payload = CreateChatCompletionRequest {
        model: "deepseek-v4-flash".to_string(),
        messages: vec![
            system_message("You are a helpful assistant."),
            user_message("What is the current weather in Toronto?"),
        ],
        stream: false,
        stream_options: None,
        tools: vec![ChatCompletionTool {
            type_: ChatCompletionToolType::Function,
            function: FunctionObject {
                name: "get_current_weather".to_string(),
                description: Some("Get the current weather of a city".to_string()),
                parameters: Some(function_params(json!({
                    "type": "object",
                    "properties": {
                        "city": {
                            "type": "string",
                            "description": "The name of the city"
                        }
                    },
                    "required": ["city"]
                }))),
                strict: false,
            },
        }],
        ..Default::default()
    };

    let serialized: serde_json::Value =
        serde_json::from_str(&serde_json::to_string(&payload).unwrap()).unwrap();

    assert_eq!(serialized["model"], "deepseek-v4-flash");
    assert_eq!(serialized["stream"], false);
    assert_eq!(serialized["messages"][0]["role"], "system");
    assert_eq!(serialized["messages"][1]["role"], "user");
    assert_eq!(serialized["tools"][0]["type"], "function");
    assert_eq!(
        serialized["tools"][0]["function"]["name"],
        "get_current_weather"
    );
    // Fields with a schema `default:` are non-`Option` and always serialize.
    assert_eq!(serialized["temperature"], 1.0);
    assert_eq!(serialized["top_p"], 1.0);
    assert_eq!(serialized["n"], 1);
    assert_eq!(serialized["frequency_penalty"], 0.0);
    assert_eq!(serialized["presence_penalty"], 0.0);
    assert_eq!(serialized["logprobs"], false);
    assert_eq!(serialized["parallel_tool_calls"], true);
}

// The `stop`, `tool_choice`, and `response_format` request fields are `oneOf`
// unions in openapi.yaml. typify emits them as `#[serde(untagged)]` enums, so
// every variant must serialize to its bare wire shape and deserialize back to
// the same variant (the untagged discriminator relies on the `type` enums).

#[test]
fn test_stop_oneof_round_trip() {
    let string = CreateChatCompletionRequestStop::String("STOP".to_string());
    let value = serde_json::to_value(&string).unwrap();
    assert_eq!(value, json!("STOP"));
    match serde_json::from_value(value).unwrap() {
        CreateChatCompletionRequestStop::String(s) => assert_eq!(s, "STOP"),
        other => panic!("expected String, got {other:?}"),
    }

    let array = CreateChatCompletionRequestStop::Array(vec!["\n\n".to_string(), "END".to_string()]);
    let value = serde_json::to_value(&array).unwrap();
    assert_eq!(value, json!(["\n\n", "END"]));
    match serde_json::from_value(value).unwrap() {
        CreateChatCompletionRequestStop::Array(v) => assert_eq!(v, ["\n\n", "END"]),
        other => panic!("expected Array, got {other:?}"),
    }
}

#[test]
fn test_tool_choice_oneof_round_trip() {
    let auto = ChatCompletionToolChoiceOption::String(ChatCompletionToolChoiceOptionString::Auto);
    let value = serde_json::to_value(&auto).unwrap();
    assert_eq!(value, json!("auto"));
    match serde_json::from_value(value).unwrap() {
        ChatCompletionToolChoiceOption::String(s) => {
            assert_eq!(s, ChatCompletionToolChoiceOptionString::Auto)
        }
        other => panic!("expected String, got {other:?}"),
    }

    let named = ChatCompletionToolChoiceOption::ChatCompletionNamedToolChoice(
        ChatCompletionNamedToolChoice {
            type_: ChatCompletionToolType::Function,
            function: ChatCompletionNamedToolChoiceFunction {
                name: "get_current_weather".to_string(),
            },
        },
    );
    let value = serde_json::to_value(&named).unwrap();
    assert_eq!(
        value,
        json!({"type": "function", "function": {"name": "get_current_weather"}})
    );
    match serde_json::from_value(value).unwrap() {
        ChatCompletionToolChoiceOption::ChatCompletionNamedToolChoice(c) => {
            assert_eq!(c.function.name, "get_current_weather")
        }
        other => panic!("expected named tool choice, got {other:?}"),
    }
}

#[test]
fn test_response_format_oneof_round_trip() {
    let text = CreateChatCompletionRequestResponseFormat::Text(ResponseFormatText {
        type_: ResponseFormatTextType::Text,
    });
    let value = serde_json::to_value(&text).unwrap();
    assert_eq!(value, json!({"type": "text"}));
    assert!(matches!(
        serde_json::from_value(value).unwrap(),
        CreateChatCompletionRequestResponseFormat::Text(_)
    ));

    let json_object =
        CreateChatCompletionRequestResponseFormat::JsonObject(ResponseFormatJsonObject {
            type_: ResponseFormatJsonObjectType::JsonObject,
        });
    let value = serde_json::to_value(&json_object).unwrap();
    assert_eq!(value, json!({"type": "json_object"}));
    // The `type` enum is what keeps `json_object` from matching the `Text`
    // variant first under `#[serde(untagged)]`.
    assert!(matches!(
        serde_json::from_value(value).unwrap(),
        CreateChatCompletionRequestResponseFormat::JsonObject(_)
    ));

    let json_schema =
        CreateChatCompletionRequestResponseFormat::JsonSchema(ResponseFormatJsonSchema {
            type_: ResponseFormatJsonSchemaType::JsonSchema,
            json_schema: ResponseFormatJsonSchemaJsonSchema {
                name: "weather".to_string(),
                description: None,
                schema: None,
                strict: false,
            },
        });
    let value = serde_json::to_value(&json_schema).unwrap();
    assert_eq!(value["type"], "json_schema");
    assert_eq!(value["json_schema"]["name"], "weather");
    assert!(matches!(
        serde_json::from_value(value).unwrap(),
        CreateChatCompletionRequestResponseFormat::JsonSchema(_)
    ));
}

#[test]
fn test_reasoning_effort_round_trip() {
    let cases = [
        (
            CreateChatCompletionRequestReasoningEffort::Minimal,
            "minimal",
        ),
        (CreateChatCompletionRequestReasoningEffort::Low, "low"),
        (CreateChatCompletionRequestReasoningEffort::Medium, "medium"),
        (CreateChatCompletionRequestReasoningEffort::High, "high"),
    ];
    for (variant, wire) in cases {
        let value = serde_json::to_value(variant).unwrap();
        assert_eq!(value, json!(wire));
        let back: CreateChatCompletionRequestReasoningEffort =
            serde_json::from_value(value).unwrap();
        assert_eq!(back, variant);
    }
}

#[test]
fn test_request_with_new_optional_fields_round_trips() {
    let request = CreateChatCompletionRequest {
        model: "gpt-test".to_string(),
        messages: vec![user_message("hi")],
        stop: Some(CreateChatCompletionRequestStop::Array(vec![
            "STOP".to_string(),
        ])),
        tool_choice: Some(ChatCompletionToolChoiceOption::String(
            ChatCompletionToolChoiceOptionString::Required,
        )),
        response_format: Some(CreateChatCompletionRequestResponseFormat::JsonObject(
            ResponseFormatJsonObject {
                type_: ResponseFormatJsonObjectType::JsonObject,
            },
        )),
        reasoning_effort: Some(CreateChatCompletionRequestReasoningEffort::Low),
        seed: Some(42),
        top_logprobs: Some(5),
        user: Some("user-123".to_string()),
        ..Default::default()
    };

    let json = serde_json::to_string(&request).unwrap();
    let back: CreateChatCompletionRequest = serde_json::from_str(&json).unwrap();

    assert!(matches!(
        back.stop,
        Some(CreateChatCompletionRequestStop::Array(ref v)) if *v == ["STOP"]
    ));
    assert!(matches!(
        back.tool_choice,
        Some(ChatCompletionToolChoiceOption::String(
            ChatCompletionToolChoiceOptionString::Required
        ))
    ));
    assert!(matches!(
        back.response_format,
        Some(CreateChatCompletionRequestResponseFormat::JsonObject(_))
    ));
    assert_eq!(
        back.reasoning_effort,
        Some(CreateChatCompletionRequestReasoningEffort::Low)
    );
    assert_eq!(back.seed, Some(42));
    assert_eq!(back.top_logprobs, Some(5));
    assert_eq!(back.user.as_deref(), Some("user-123"));
}

#[tokio::test]
async fn test_authentication_header() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock_response = r#"{ "object": "list", "data": [] }"#;

    let mock_with_auth = server
        .mock("GET", "/v1/models")
        .match_header("authorization", "Bearer test-token")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(mock_response)
        .expect(1)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url).with_token("test-token");
    client.list_models().await?;
    mock_with_auth.assert();

    let mock_without_auth = server
        .mock("GET", "/v1/models")
        .match_header("authorization", Matcher::Missing)
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(mock_response)
        .expect(1)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    client.list_models().await?;
    mock_without_auth.assert();

    Ok(())
}

#[tokio::test]
async fn test_unauthorized_error() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("GET", "/v1/models")
        .with_status(401)
        .with_header("content-type", "application/json")
        .with_body(r#"{ "error": "Invalid token" }"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let error = client.list_models().await.unwrap_err();

    assert!(matches!(error, GatewayError::Unauthorized(_)));
    if let GatewayError::Unauthorized(msg) = error {
        assert_eq!(msg, "Invalid token");
    }
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_list_models() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_response_json = r#"{
        "object": "list",
        "data": [
            {
                "id": "llama2",
                "object": "model",
                "created": 1630000001,
                "owned_by": "ollama",
                "served_by": "ollama"
            }
        ]
    }"#;

    let mock = server
        .mock("GET", "/v1/models")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_response_json)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let response = client.list_models().await?;

    assert!(response.provider.is_none());
    assert_eq!(response.object, "list");
    assert_eq!(response.data.len(), 1);
    assert_eq!(response.data[0].id, "llama2");
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_list_models_by_provider() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "provider":"ollama",
        "object":"list",
        "data": [
            {
                "id": "llama2",
                "object": "model",
                "created": 1630000001,
                "owned_by": "ollama",
                "served_by": "ollama"
            }
        ]
    }"#;

    let mock = server
        .mock("GET", "/v1/models?provider=ollama")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let response = client.list_models_by_provider(Provider::Ollama).await?;

    assert_eq!(response.provider, Some(Provider::Ollama));
    assert_eq!(response.data[0].id, "llama2");
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_list_models_filtered_by_modalities() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "provider":"local",
        "object":"list",
        "data": [
            {
                "id": "local/whisper-tiny",
                "object": "model",
                "created": 1686935002,
                "owned_by": "local",
                "served_by": "local"
            }
        ]
    }"#;

    let mock = server
        .mock(
            "GET",
            "/v1/models?provider=local&input_modalities=audio&output_modalities=text",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let response = client
        .list_models_filtered(Some(Provider::Local), &[Modality::Audio], &[Modality::Text])
        .await?;

    assert_eq!(response.data[0].id, "local/whisper-tiny");
    mock.assert();

    Ok(())
}

#[tokio::test]
async fn test_list_models_query_combines_all_parameters() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "provider":"local",
        "object":"list",
        "data": [
            {
                "id": "local/whisper-tiny",
                "object": "model",
                "created": 1686935002,
                "owned_by": "local",
                "served_by": "local",
                "modalities": { "input": ["audio"], "output": ["text"] }
            }
        ]
    }"#;

    let mock = server
        .mock(
            "GET",
            "/v1/models?provider=local&include=modalities,pricing&input_modalities=audio&output_modalities=text",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let response = client
        .list_models_query(&ListModelsQuery {
            provider: Some(Provider::Local),
            include: vec!["modalities".into(), "pricing".into()],
            input_modalities: vec![Modality::Audio],
            output_modalities: vec![Modality::Text],
        })
        .await?;

    assert_eq!(response.data[0].id, "local/whisper-tiny");
    assert!(response.data[0].modalities.is_some());
    mock.assert();

    Ok(())
}

#[tokio::test]
async fn test_list_models_with_include() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "provider":"openai",
        "object":"list",
        "data": [
            {
                "id": "openai/gpt-4o",
                "object": "model",
                "created": 1686935002,
                "owned_by": "openai",
                "served_by": "openai",
                "pricing": {
                    "currency": "USD",
                    "input_per_token": "0.0000025",
                    "output_per_token": "0.00001",
                    "source": "provider",
                    "updated_at": "2025-01-01T00:00:00Z"
                },
                "context_window": {
                    "tokens": 128000,
                    "source": "provider"
                }
            }
        ]
    }"#;

    let mock = server
        .mock(
            "GET",
            "/v1/models?provider=openai&include=pricing,context_window",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let response = client
        .list_models_with_include(Some(Provider::Openai), &["pricing", "context_window"])
        .await?;

    let model = &response.data[0];
    let pricing = model.pricing.as_ref().unwrap();
    assert_eq!(pricing.currency, "USD");
    assert_eq!(pricing.source, PricingSource::Provider);
    let context_window = model.context_window.as_ref().unwrap();
    assert_eq!(context_window.tokens, 128000);
    assert_eq!(context_window.source, ContextWindowSource::Provider);
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_content() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "id": "chatcmpl-456",
        "object": "chat.completion",
        "created": 1630000001,
        "model": "deepseek-v4-flash",
        "choices": [
            {
                "index": 0,
                "finish_reason": "stop",
                "logprobs": null,
                "message": {
                    "role": "assistant",
                    "content": "Hellloooo"
                }
            }
        ]
    }"#;

    let mock = server
        .mock("POST", "/v1/chat/completions?provider=deepseek")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let messages = vec![user_message("Hello")];
    let response = client
        .generate_content(Provider::Deepseek, "deepseek-v4-flash", messages)
        .await?;

    assert_eq!(response.choices[0].message.role, MessageRole::Assistant);
    assert!(matches!(
        response.choices[0].message.content,
        MessageContent::String(ref s) if s == "Hellloooo"
    ));
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_content_serialization() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json = r#"{
        "id": "chatcmpl-456",
        "object": "chat.completion",
        "created": 1630000001,
        "model": "deepseek-v4-flash",
        "choices": [
            {
                "index": 0,
                "finish_reason": "stop",
                "logprobs": null,
                "message": {
                    "role": "assistant",
                    "content": "Hello"
                }
            }
        ]
    }"#;

    let mock = server
        .mock("POST", "/v1/chat/completions?provider=deepseek")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let direct_parse: Result<CreateChatCompletionResponse, _> = serde_json::from_str(raw_json);
    assert!(
        direct_parse.is_ok(),
        "direct parse: {:?}",
        direct_parse.err()
    );

    let messages = vec![user_message("Hello")];
    let response = client
        .generate_content(Provider::Deepseek, "deepseek-v4-flash", messages)
        .await?;

    assert_eq!(response.choices[0].message.role, MessageRole::Assistant);
    assert!(matches!(
        response.choices[0].message.content,
        MessageContent::String(ref s) if s == "Hello"
    ));
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_content_error_response() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/chat/completions?provider=deepseek")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(r#"{ "error": "Invalid request" }"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let messages = vec![user_message("Hello")];
    let error = client
        .generate_content(Provider::Deepseek, "deepseek-v4-flash", messages)
        .await
        .unwrap_err();

    assert!(matches!(error, GatewayError::BadRequest(_)));
    if let GatewayError::BadRequest(msg) = error {
        assert_eq!(msg, "Invalid request");
    }
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_gateway_errors() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let unauthorized_mock = server
        .mock("GET", "/v1/models")
        .with_status(401)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":"Invalid token"}"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    match client.list_models().await {
        Err(GatewayError::Unauthorized(msg)) => assert_eq!(msg, "Invalid token"),
        _ => panic!("Expected Unauthorized error"),
    }
    unauthorized_mock.assert();

    let bad_request_mock = server
        .mock("GET", "/v1/models")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":"Invalid provider"}"#)
        .create();

    match client.list_models().await {
        Err(GatewayError::BadRequest(msg)) => assert_eq!(msg, "Invalid provider"),
        _ => panic!("Expected BadRequest error"),
    }
    bad_request_mock.assert();

    let internal_error_mock = server
        .mock("GET", "/v1/models")
        .with_status(500)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":"Internal server error occurred"}"#)
        .create();

    match client.list_models().await {
        Err(GatewayError::InternalError(msg)) => {
            assert_eq!(msg, "Internal server error occurred")
        }
        _ => panic!("Expected InternalError error"),
    }
    internal_error_mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_content_stream() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/chat/completions?provider=deepseek")
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_chunked_body(move |writer| -> std::io::Result<()> {
            let events = vec![
                format!("data: {}\n\n", r#"{"id":"chatcmpl-123","object":"chat.completion.chunk","created":1694268190,"model":"deepseek-v4-flash","system_fingerprint":"fp_","choices":[{"index":0,"delta":{"role":"assistant","content":"Hello"},"finish_reason":null}]}"#),
                format!("data: {}\n\n", r#"{"id":"chatcmpl-123","object":"chat.completion.chunk","created":1694268191,"model":"deepseek-v4-flash","system_fingerprint":"fp_","choices":[{"index":0,"delta":{"role":"assistant","content":" World"},"finish_reason":null}]}"#),
                format!("data: {}\n\n", r#"{"id":"chatcmpl-123","object":"chat.completion.chunk","created":1694268192,"model":"deepseek-v4-flash","system_fingerprint":"fp_","choices":[{"index":0,"delta":{},"finish_reason":"stop"}],"usage":{"prompt_tokens":17,"completion_tokens":40,"total_tokens":57}}"#),
                "data: [DONE]\n\n".to_string()
            ];
            for event in events {
                writer.write_all(event.as_bytes())?;
            }
            Ok(())
        })
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let messages = vec![user_message("Test message")];

    let stream = client.generate_content_stream(Provider::Deepseek, "deepseek-v4-flash", messages);
    pin_mut!(stream);
    while let Some(result) = stream.next().await {
        let result = result?;
        if result.data == "[DONE]" {
            break;
        }
        let generate_response: CreateChatCompletionStreamResponse =
            serde_json::from_str(&result.data).expect("parse stream chunk");

        if let Some(reason) = &generate_response.choices[0].finish_reason {
            assert_eq!(reason, &FinishReason::Stop);
            break;
        }

        let content = &generate_response.choices[0].delta.content;
        if let Some(content) = content {
            assert!(matches!(content.as_str(), "Hello" | " World"));
        }
        if let Some(role) = &generate_response.choices[0].delta.role {
            assert_eq!(role, &MessageRole::Assistant);
        }
    }

    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_content_stream_error() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/chat/completions?provider=deepseek")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_chunked_body(move |writer| -> std::io::Result<()> {
            let event = "event: error\ndata: {\"error\":\"Invalid request\"}\nretry: 1000\n\n";
            writer.write_all(event.as_bytes())?;
            Ok(())
        })
        .expect_at_least(1)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let messages = vec![user_message("Test message")];
    let stream = client.generate_content_stream(Provider::Deepseek, "deepseek-v4-flash", messages);

    pin_mut!(stream);
    while let Some(result) = stream.next().await {
        let result = result?;
        assert_eq!(result.event.as_deref(), Some("error"));
        assert!(result.data.contains("Invalid request"));
        assert!(result.retry.is_none());
    }

    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_content_with_tools() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "id": "chatcmpl-123",
        "object": "chat.completion",
        "created": 1630000000,
        "model": "deepseek-v4-flash",
        "choices": [
            {
                "index": 0,
                "finish_reason": "tool_calls",
                "logprobs": null,
                "message": {
                    "role": "assistant",
                    "content": "Let me check the weather for you.",
                    "tool_calls": [
                        {
                            "id": "1234",
                            "type": "function",
                            "function": {
                                "name": "get_weather",
                                "arguments": "{\"location\": \"London\"}"
                            }
                        }
                    ]
                }
            }
        ]
    }"#;

    let mock = server
        .mock("POST", "/v1/chat/completions?provider=deepseek")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let tools = vec![ChatCompletionTool {
        type_: ChatCompletionToolType::Function,
        function: FunctionObject {
            name: "get_weather".to_string(),
            description: Some("Get the weather for a location".to_string()),
            parameters: Some(function_params(json!({
                "type": "object",
                "properties": {
                    "location": {
                        "type": "string",
                        "description": "The city name"
                    }
                },
                "required": ["location"]
            }))),
            strict: false,
        },
    }];

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url).with_tools(Some(tools));

    let messages = vec![user_message("What's the weather in London?")];

    let response = client
        .generate_content(Provider::Deepseek, "deepseek-v4-flash", messages)
        .await?;

    assert_eq!(response.choices[0].message.role, MessageRole::Assistant);
    assert!(matches!(
        response.choices[0].message.content,
        MessageContent::String(ref s) if s == "Let me check the weather for you."
    ));

    let tool_calls = &response.choices[0].message.tool_calls;
    assert_eq!(tool_calls.len(), 1);
    assert_eq!(tool_calls[0].function.name, "get_weather");

    let params: serde_json::Value = tool_calls[0]
        .function
        .parse_arguments()
        .expect("parse function arguments");
    assert_eq!(params["location"].as_str().unwrap(), "London");

    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_content_without_tools() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "id": "chatcmpl-123",
        "object": "chat.completion",
        "created": 1630000000,
        "model": "deepseek-v4-flash",
        "choices": [
            {
                "index": 0,
                "finish_reason": "stop",
                "logprobs": null,
                "message": {
                    "role": "assistant",
                    "content": "Hello!"
                }
            }
        ]
    }"#;

    let mock = server
        .mock("POST", "/v1/chat/completions?provider=deepseek")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let messages = vec![user_message("Hi")];

    let response = client
        .generate_content(Provider::Deepseek, "deepseek-v4-flash", messages)
        .await?;

    assert_eq!(response.model, "deepseek-v4-flash");
    assert!(matches!(
        response.choices[0].message.content,
        MessageContent::String(ref s) if s == "Hello!"
    ));
    assert_eq!(response.choices[0].message.role, MessageRole::Assistant);
    assert!(response.choices[0].message.tool_calls.is_empty());

    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_health_check() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;
    let mock = server.mock("GET", "/health").with_status(200).create();

    let client = InferenceGatewayClient::new(&server.url());
    let is_healthy = client.health_check().await?;

    assert!(is_healthy);
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_health_check_strips_versioned_prefix() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;
    let mock = server.mock("GET", "/health").with_status(200).create();
    let v1_unmatched = server
        .mock("GET", "/v1/health")
        .with_status(404)
        .expect(0)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let is_healthy = client.health_check().await?;

    assert!(is_healthy);
    mock.assert();
    v1_unmatched.assert();
    Ok(())
}

#[tokio::test]
async fn test_client_base_url_configuration() -> Result<(), GatewayError> {
    let mut custom_url_server = Server::new_async().await;

    let custom_url_mock = custom_url_server
        .mock("GET", "/health")
        .with_status(200)
        .create();

    let custom_client = InferenceGatewayClient::new(&custom_url_server.url());
    let is_healthy = custom_client.health_check().await?;
    assert!(is_healthy);
    custom_url_mock.assert();

    let default_client = InferenceGatewayClient::new_default();
    assert_eq!(default_client.base_url(), "http://localhost:8080/v1");

    Ok(())
}

#[tokio::test]
async fn test_mcp_json_rpc_tools_call() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/mcp")
        .match_header("MCP-Protocol-Version", MCP_PROTOCOL_VERSION)
        .match_header("Mcp-Method", "tools/call")
        .match_header("Mcp-Name", "mcp_deepwiki_ask_question")
        .match_header("authorization", "Bearer test-token")
        .match_body(Matcher::PartialJson(json!({
            "jsonrpc": "2.0",
            "method": "tools/call",
            "params": {
                "name": "mcp_deepwiki_ask_question",
                "arguments": {"repoName": "inference-gateway/inference-gateway"},
                "_meta": {"io.modelcontextprotocol/protocolVersion": MCP_PROTOCOL_VERSION},
            },
        })))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"jsonrpc":"2.0","id":1,"result":{"resultType":"complete"}}"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url).with_token("test-token");
    let request = McpjsonrpcRequest::tools_call(
        "mcp_deepwiki_ask_question",
        json!({"repoName": "inference-gateway/inference-gateway"}),
    );
    assert!(request.id.is_some());

    let response = client.mcp_json_rpc(request).await?;
    assert_eq!(response.jsonrpc.to_string(), "2.0");
    assert!(response.error.is_none());
    assert_eq!(response.result["resultType"], "complete");

    mock.assert();
    Ok(())
}

/// A `404` on `POST /mcp` is a JSON-RPC `method not found` envelope, not the
/// gateway's `{"error": ...}` shape, so it must not become a `GatewayError`.
#[tokio::test]
async fn test_mcp_json_rpc_error_envelope() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/mcp")
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"method not found"}}"#,
        )
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let response = client
        .mcp_json_rpc(McpjsonrpcRequest::tools_list(None))
        .await?;

    let error = response.error.expect("expected a JSON-RPC error envelope");
    assert_eq!(error.code, -32601);
    assert_eq!(error.message, "method not found");

    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_mcp_protected_resource_metadata() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("GET", "/.well-known/oauth-protected-resource/mcp")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
                "resource": "https://gateway.example.com/mcp",
                "authorization_servers": ["https://keycloak.example.com/realms/ig"],
                "bearer_methods_supported": ["header"]
            }"#,
        )
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);
    let metadata = client.mcp_protected_resource_metadata().await?;

    assert_eq!(metadata.resource, "https://gateway.example.com/mcp");
    assert_eq!(
        metadata.authorization_servers,
        vec!["https://keycloak.example.com/realms/ig"]
    );
    assert_eq!(metadata.bearer_methods_supported, vec!["header"]);

    mock.assert();
    Ok(())
}

fn messages_request(model: &str, text: &str) -> CreateMessagesRequest {
    CreateMessagesRequest {
        max_tokens: 1024,
        messages: vec![MessagesMessage {
            role: MessagesMessageRole::User,
            content: MessagesMessageContent::String(text.to_string()),
        }],
        metadata: None,
        model: model.to_string(),
        output_config: None,
        stop_sequences: Vec::new(),
        stream: false,
        system: None,
        temperature: None,
        thinking: None,
        tool_choice: None,
        tools: Vec::new(),
        top_k: None,
        top_p: None,
    }
}

#[tokio::test]
async fn test_create_message() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "id": "msg_123",
        "type": "message",
        "role": "assistant",
        "model": "claude-sonnet-5",
        "content": [{"type": "text", "text": "Hello!"}],
        "stop_reason": "end_turn",
        "usage": {"input_tokens": 10, "output_tokens": 5}
    }"#;

    let mock = server
        .mock("POST", "/v1/messages?provider=anthropic")
        .match_body(Matcher::PartialJson(json!({
            "model": "claude-sonnet-5",
            "max_tokens": 1024,
            "messages": [{"role": "user", "content": "Hello"}]
        })))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let response = client
        .create_message(
            Some(Provider::Anthropic),
            messages_request("claude-sonnet-5", "Hello"),
        )
        .await?;

    assert_eq!(
        response.stop_reason,
        Some(MessagesResponseStopReason::EndTurn)
    );
    assert!(matches!(
        response.content[0],
        MessagesResponseContentBlock::TextBlock(ref block) if block.text == "Hello!"
    ));
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_message_not_supported_error() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/messages")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{"type":"error","error":{"type":"not_supported_error","message":"The Messages API is not supported by this provider yet."}}"#,
        )
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let result = client
        .create_message(None, messages_request("some-model", "Hello"))
        .await;

    assert!(matches!(
        result,
        Err(GatewayError::BadRequest(ref msg))
            if msg == "The Messages API is not supported by this provider yet."
    ));
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_message_stream() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/messages?provider=anthropic")
        .match_body(Matcher::PartialJson(json!({"stream": true})))
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_chunked_body(move |writer| -> std::io::Result<()> {
            let events = [
                format!(
                    "event: message_start\ndata: {}\n\n",
                    r#"{"type":"message_start","message":{"id":"msg_123","type":"message","role":"assistant","model":"claude-sonnet-5","content":[],"stop_reason":null,"usage":{"input_tokens":10,"output_tokens":0}}}"#
                ),
                format!(
                    "event: content_block_delta\ndata: {}\n\n",
                    r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hello"}}"#
                ),
                format!("event: message_stop\ndata: {}\n\n", r#"{"type":"message_stop"}"#),
            ];
            for event in events {
                writer.write_all(event.as_bytes())?;
            }
            Ok(())
        })
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let stream = client.create_message_stream(
        Some(Provider::Anthropic),
        messages_request("claude-sonnet-5", "Hello"),
    );
    pin_mut!(stream);

    let mut event_types = Vec::new();
    while let Some(result) = stream.next().await {
        let result = result?;
        let event: MessagesStreamEvent =
            serde_json::from_str(&result.data).expect("parse stream event");
        assert_eq!(
            result.event.as_deref(),
            Some(event.type_.to_string().as_str())
        );
        if let Some(message) = &event.message {
            assert_eq!(message.stop_reason, None);
        }
        event_types.push(event.type_);
    }

    assert_eq!(
        event_types,
        vec![
            MessagesStreamEventType::MessageStart,
            MessagesStreamEventType::ContentBlockDelta,
            MessagesStreamEventType::MessageStop,
        ]
    );
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_image() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "created": 1686935002,
        "data": [
            {
                "url": "https://example.com/image.png",
                "revised_prompt": "A cute cat"
            }
        ]
    }"#;

    let mock = server
        .mock("POST", "/v1/images/generations?provider=openai")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateImageRequest {
        prompt: "A cute cat".to_string(),
        model: Some("gpt-image-2".to_string()),
        quality: Some(CreateImageRequestQuality::Hd),
        size: Some(ImageSize::X1024x1024),
        ..Default::default()
    };

    let response = client.generate_image(Provider::Openai, request).await?;

    assert_eq!(response.created, 1686935002);
    assert_eq!(response.data.len(), 1);
    assert_eq!(
        response.data[0].url.as_deref(),
        Some("https://example.com/image.png")
    );
    assert_eq!(
        response.data[0].revised_prompt.as_deref(),
        Some("A cute cat")
    );
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_image_error_response() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/images/generations?provider=openai")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":"The Images API is not supported by this provider yet."}"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateImageRequest {
        prompt: "A cat".to_string(),
        ..Default::default()
    };

    let error = client
        .generate_image(Provider::Openai, request)
        .await
        .unwrap_err();

    assert!(matches!(error, GatewayError::BadRequest(_)));
    if let GatewayError::BadRequest(msg) = error {
        assert_eq!(msg, "The Images API is not supported by this provider yet.");
    }
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_decision() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "answers": [
            {"name": "is_spam", "type": "predicate", "value": true}
        ],
        "usage": {
            "input_tokens": 42,
            "input_tokens_details": {"cached_tokens": 0, "cache_write_tokens": 0}
        }
    }"#;

    let mock = server
        .mock("POST", "/v1/decisions?provider=openai")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateDecisionRequest {
        model: "gpt-6-luna".to_string(),
        input: CreateDecisionRequestInput::String("Buy now!!!".to_string()),
        questions: vec![DecisionQuestion {
            name: "is_spam".to_string(),
            type_: DecisionQuestionType::Predicate,
            instructions: "Is this message spam?".to_string(),
            choices: vec![],
            levels: vec![],
        }],
        prompt_cache_breakpoint: None,
        prompt_cache_key: None,
        prompt_cache_options: None,
    };

    let response = client.create_decision(Provider::Openai, request).await?;

    assert_eq!(response.answers.len(), 1);
    assert_eq!(response.answers[0]["name"], "is_spam");
    assert_eq!(response.answers[0]["value"], true);
    assert_eq!(response.usage.unwrap().input_tokens, Some(42));
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_decision_error_response() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/decisions?provider=openai")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":"The Decisions API is not supported by this provider yet."}"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateDecisionRequest {
        model: "gpt-6-luna".to_string(),
        input: CreateDecisionRequestInput::String("Buy now!!!".to_string()),
        questions: vec![],
        prompt_cache_breakpoint: None,
        prompt_cache_key: None,
        prompt_cache_options: None,
    };

    let error = client
        .create_decision(Provider::Openai, request)
        .await
        .unwrap_err();

    assert!(matches!(error, GatewayError::BadRequest(_)));
    if let GatewayError::BadRequest(msg) = error {
        assert_eq!(
            msg,
            "The Decisions API is not supported by this provider yet."
        );
    }
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_image_edit() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let raw_json_response = r#"{
        "created": 1686935002,
        "data": [{"url": "https://example.com/edited.png"}]
    }"#;

    let mock = server
        .mock("POST", "/v1/images/edits?provider=openai")
        .match_header(
            "content-type",
            Matcher::Regex("multipart/form-data.*".to_string()),
        )
        .match_body(Matcher::Regex("A cute cat".to_string()))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(raw_json_response)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateImageEditRequest {
        image: vec![1, 2, 3],
        prompt: "A cute cat".to_string(),
        model: Some("gpt-image-2".to_string()),
        size: Some(ImageSize::X1024x1024),
        ..Default::default()
    };

    let response = client
        .create_image_edit(Some(Provider::Openai), request)
        .await?;

    assert_eq!(response.created, 1686935002);
    assert_eq!(
        response.data[0].url.as_deref(),
        Some("https://example.com/edited.png")
    );
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_speech() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let audio_bytes: Vec<u8> = vec![0xFF, 0xFB, 0x90, 0x00, 0x01, 0x02, 0x03, 0x77];

    let mock = server
        .mock("POST", "/v1/audio/speech?provider=openai")
        .match_body(Matcher::JsonString(
                r#"{"input":"Hello world","language":"en","model":"tts-1","voice":"alloy","response_format":"mp3","speed":1.0}"#
                    .to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "audio/mpeg")
        .with_body(audio_bytes.clone())
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateSpeechRequest {
        model: "tts-1".to_string(),
        input: "Hello world".parse().expect("valid text"),
        voice: "alloy".to_string(),
        ..Default::default()
    };

    let response = client
        .create_speech(Some(Provider::Openai), request)
        .await?;

    assert_eq!(response, audio_bytes);
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_transcription() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/audio/transcriptions")
        .match_header(
            "content-type",
            Matcher::Regex("multipart/form-data.*".to_string()),
        )
        .match_body(Matcher::AllOf(vec![
            Matcher::Regex("name=\"file\"; filename=\"hello.wav\"".to_string()),
            Matcher::Regex("local/whisper-tiny".to_string()),
            Matcher::Regex("verbose_json".to_string()),
            Matcher::Regex("name=\"timestamp_granularities\"\r\n\r\nword".to_string()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"text":"Hello world","language":"en","duration":1.5,"words":[{"word":"Hello","start":0.0,"end":0.5}]}"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateTranscriptionRequest {
        file: String::new(),
        language: None,
        model: "local/whisper-tiny".to_string(),
        prompt: None,
        response_format: CreateTranscriptionRequestResponseFormat::VerboseJson,
        temperature: 0.0,
        timestamp_granularities: vec![CreateTranscriptionRequestTimestampGranularitiesItem::Word],
    };

    let transcription = client
        .create_transcription(None, "hello.wav", vec![1, 2, 3], request)
        .await?;

    assert_eq!(transcription.text, "Hello world");
    let verbose = transcription.verbose.expect("verbose_json answer");
    assert_eq!(verbose.language, "en");
    assert_eq!(verbose.words[0].word, "Hello");
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_transcription_text() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/audio/transcriptions")
        .with_status(200)
        .with_header("content-type", "text/plain")
        .with_body("Hello world\n")
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateTranscriptionRequest {
        file: String::new(),
        language: None,
        model: "local/whisper-tiny".to_string(),
        prompt: None,
        response_format: CreateTranscriptionRequestResponseFormat::Text,
        temperature: 0.0,
        timestamp_granularities: vec![],
    };

    let transcription = client
        .create_transcription(None, "hello.wav", vec![1, 2, 3], request)
        .await?;

    assert_eq!(transcription.text, "Hello world\n");
    assert!(transcription.verbose.is_none());
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_speech_error_response() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/audio/speech?provider=openai")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":"The Audio API is not supported by this provider yet."}"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateSpeechRequest {
        model: "tts-1".to_string(),
        input: "Hello".parse().expect("valid text"),
        voice: "alloy".to_string(),
        ..Default::default()
    };

    let error = client
        .create_speech(Some(Provider::Openai), request)
        .await
        .unwrap_err();

    assert!(matches!(error, GatewayError::BadRequest(_)));
    if let GatewayError::BadRequest(msg) = error {
        assert_eq!(msg, "The Audio API is not supported by this provider yet.");
    }
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_sfx() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let audio_bytes: Vec<u8> = vec![0xFF, 0xFB, 0x90, 0x00, 0x0A, 0x0B];

    let mock = server
        .mock("POST", "/v1/audio/sfx?provider=elevenlabs")
        .match_body(Matcher::JsonString(
            r#"{"duration_seconds":3.0,"loop":true,"model":"elevenlabs/eleven_text_to_sound_v2","output":"mix","prompt":"distant thunder","response_format":"mp3","start_offset_seconds":0.0}"#
                .to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "audio/mpeg")
        .with_body(audio_bytes.clone())
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateSFXRequest {
        model: "elevenlabs/eleven_text_to_sound_v2".to_string(),
        prompt: Some("distant thunder".to_string()),
        video: None,
        duration_seconds: Some(3.0),
        start_offset_seconds: 0.0,
        preserve_speech: None,
        output: CreateSFXRequestOutput::Mix,
        loop_: Some(true),
        prompt_influence: None,
        response_format: CreateSFXRequestResponseFormat::Mp3,
    };

    let response = client
        .create_sfx(Some(Provider::Elevenlabs), request)
        .await?;

    assert_eq!(response, audio_bytes);
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_sfx_scores_a_video() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let audio_bytes: Vec<u8> = vec![0xFF, 0xFB, 0x90, 0x00];

    let mock = server
        .mock("POST", "/v1/audio/sfx?provider=mirelo")
        .match_body(Matcher::JsonString(
            r#"{"model":"mirelo/sfx-2.0","output":"speech","preserve_speech":true,"response_format":"mp3","start_offset_seconds":2.5,"video":"https://cdn.example.com/scene.mov"}"#
                .to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "audio/mpeg")
        .with_body(audio_bytes.clone())
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateSFXRequest {
        model: "mirelo/sfx-2.0".to_string(),
        prompt: None,
        video: Some("https://cdn.example.com/scene.mov".to_string()),
        duration_seconds: None,
        start_offset_seconds: 2.5,
        preserve_speech: Some(true),
        output: CreateSFXRequestOutput::Speech,
        loop_: None,
        prompt_influence: None,
        response_format: CreateSFXRequestResponseFormat::Mp3,
    };

    let response = client.create_sfx(Some(Provider::Mirelo), request).await?;

    assert_eq!(response, audio_bytes);
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_sfx_error_response() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/audio/sfx?provider=openai")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":"Sound effect generation is not supported by this provider yet."}"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateSFXRequest {
        model: "elevenlabs/eleven_text_to_sound_v2".to_string(),
        prompt: Some("distant thunder".to_string()),
        video: None,
        duration_seconds: None,
        start_offset_seconds: 0.0,
        preserve_speech: None,
        output: CreateSFXRequestOutput::Mix,
        loop_: None,
        prompt_influence: None,
        response_format: CreateSFXRequestResponseFormat::Mp3,
    };

    let error = client
        .create_sfx(Some(Provider::Openai), request)
        .await
        .unwrap_err();

    assert!(matches!(error, GatewayError::BadRequest(_)));
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_music() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let audio_bytes: Vec<u8> = vec![0xFF, 0xFB, 0x90, 0x00, 0x1A, 0x2B];

    let mock = server
        .mock("POST", "/v1/audio/music?provider=elevenlabs")
        .match_body(Matcher::JsonString(
            r#"{"instrumental":true,"model":"elevenlabs/music_v2_5","prompt":"lofi hip hop, rainy night","response_format":"mp3"}"#
                .to_string(),
        ))
        .with_status(200)
        .with_header("content-type", "audio/mpeg")
        .with_body(audio_bytes.clone())
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateMusicRequest {
        model: "elevenlabs/music_v2_5".to_string(),
        prompt: "lofi hip hop, rainy night".to_string(),
        duration_seconds: None,
        instrumental: true,
        response_format: CreateMusicRequestResponseFormat::Mp3,
    };

    let response = client
        .create_music(Some(Provider::Elevenlabs), request)
        .await?;

    assert_eq!(response, audio_bytes);
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_create_music_error_response() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/audio/music?provider=openai")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(r#"{"error":"Music generation is not supported by this provider yet."}"#)
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url);

    let request = CreateMusicRequest {
        model: "elevenlabs/music_v2_5".to_string(),
        prompt: "lofi hip hop".to_string(),
        duration_seconds: None,
        instrumental: false,
        response_format: CreateMusicRequestResponseFormat::Mp3,
    };

    let error = client
        .create_music(Some(Provider::Openai), request)
        .await
        .unwrap_err();

    assert!(matches!(error, GatewayError::BadRequest(_)));
    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_content_with_temperature() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("POST", "/v1/chat/completions?provider=deepseek")
        .match_body(Matcher::PartialJson(json!({
            "model": "deepseek-v4-flash",
            "temperature": 0.25,
            "max_tokens": 64,
            "stream": false
        })))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
                "id": "chatcmpl-456",
                "object": "chat.completion",
                "created": 1630000001,
                "model": "deepseek-v4-flash",
                "choices": [
                    {
                        "index": 0,
                        "finish_reason": "stop",
                        "logprobs": null,
                        "message": {"role": "assistant", "content": "Hi"}
                    }
                ]
            }"#,
        )
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url)
        .with_temperature(Some(0.25))
        .with_max_tokens(Some(64));

    client
        .generate_content(
            Provider::Deepseek,
            "deepseek-v4-flash",
            vec![user_message("Hello")],
        )
        .await?;

    mock.assert();
    Ok(())
}

#[tokio::test]
async fn test_generate_content_stream_with_temperature() -> Result<(), GatewayError> {
    let mut server = Server::new_async().await;

    // Streaming still drops `tools`/`max_tokens` but must carry `temperature`.
    let mock = server
        .mock("POST", "/v1/chat/completions?provider=deepseek")
        .match_body(Matcher::PartialJson(json!({
            "model": "deepseek-v4-flash",
            "temperature": 0.25,
            "stream": true
        })))
        .with_status(200)
        .with_header("content-type", "text/event-stream")
        .with_body("data: [DONE]\n\n")
        .create();

    let base_url = format!("{}/v1", server.url());
    let client = InferenceGatewayClient::new(&base_url)
        .with_temperature(Some(0.25))
        .with_max_tokens(Some(64));

    let stream = client.generate_content_stream(
        Provider::Deepseek,
        "deepseek-v4-flash",
        vec![user_message("Hello")],
    );
    pin_mut!(stream);
    while stream.next().await.is_some() {}

    mock.assert();
    Ok(())
}

#[test]
fn test_build_chat_request_temperature() {
    let client = InferenceGatewayClient::new("http://localhost:8080/v1");
    let default = CreateChatCompletionRequest::default();

    let request = client.build_chat_request("m", vec![user_message("Hello")], false);
    assert_eq!(request.temperature, default.temperature);

    let request = client.with_temperature(Some(1.75)).build_chat_request(
        "m",
        vec![user_message("Hello")],
        true,
    );
    assert_eq!(request.temperature, 1.75);
}

#[tokio::test]
async fn test_with_timeout_applies_to_requests() {
    let mut server = Server::new_async().await;

    let mock = server
        .mock("GET", "/v1/models")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body_from_request(|_| {
            std::thread::sleep(std::time::Duration::from_millis(300));
            r#"{"object":"list","data":[]}"#.into()
        })
        .create();

    let base_url = format!("{}/v1", server.url());
    let client =
        InferenceGatewayClient::new(&base_url).with_timeout(std::time::Duration::from_millis(50));

    let error = client.list_models().await.unwrap_err();
    assert!(
        matches!(&error, GatewayError::RequestError(err) if err.is_timeout()),
        "expected a timeout, got {error:?}"
    );
    mock.assert();
}
