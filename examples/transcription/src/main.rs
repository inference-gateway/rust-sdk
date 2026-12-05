use std::env;

use inference_gateway_sdk::{
    CreateTranscriptionRequest, CreateTranscriptionRequestResponseFormat, GatewayError,
    InferenceGatewayAPI, InferenceGatewayClient,
};

const MODEL: &str = "local/whisper-tiny";

#[tokio::main]
async fn main() -> Result<(), GatewayError> {
    let path = env::args()
        .nth(1)
        .expect("usage: transcription-example <audio.wav>");
    let audio = std::fs::read(&path).map_err(|e| GatewayError::Other(Box::new(e)))?;
    let base_url = env::var("INFERENCE_GATEWAY_URL")
        .unwrap_or_else(|_| "http://localhost:8080/v1".to_string());
    let client = InferenceGatewayClient::new(&base_url);

    let transcription = client
        .create_transcription(
            None,
            &path,
            audio,
            CreateTranscriptionRequest {
                file: String::new(),
                language: None,
                model: MODEL.to_string(),
                prompt: None,
                response_format: CreateTranscriptionRequestResponseFormat::Json,
                temperature: 0.0,
                timestamp_granularities: vec![],
            },
        )
        .await?;
    println!("{}", transcription.text);
    Ok(())
}
