# Examples

This directory contains examples that demonstrate how to use the Rust SDK.

## Pre-requisites

You should have Docker installed (to run the Inference Gateway). The
workspace pins its Rust toolchain in `rust-toolchain.toml` and rustup
honors it automatically (the SDK uses `edition = "2024"`).

## Quick Start

1. Copy the `.env.example` file to `.env` and fill in your API key(s).

2. Start the Inference Gateway locally. The Images and Decisions endpoints
   are off by default (`IMAGES_ENABLED=false` / `DECISIONS_ENABLED=false`
   both answer `404`), so enable them to run those examples:

   ```bash
   docker run --rm -p 8080:8080 \
     -e IMAGES_ENABLED=true -e DECISIONS_ENABLED=true \
     --env-file .env \
     ghcr.io/inference-gateway/inference-gateway:latest
   ```

3. On another terminal, export the provider and the LLM you intend to use:

   ```bash
   export PROVIDER=deepseek
   export LLM=deepseek-v4-flash
   ```

4. Review the different examples in the specific directories:

   - [List](./list): Demonstrates listing models, model metadata, deprecated
     models, MCP tools, and health checks.
   - [Chat](./chat): Shows chat completions, streaming responses, multi-turn
     conversations, and function calling.
   - [Messages](./messages): Shows the Anthropic-compatible Messages API,
     non-streaming and streaming.
   - [Images](./images): Shows the OpenAI-compatible Images API - generation
     and edits.
   - [Audio](./audio): Shows the audio generation endpoints - text to
     speech, sound effects, video scoring and music.
   - [Transcription](./transcription): Transcribes a local wav file with the
     gateway's built-in `local/whisper-tiny` engine.
   - [Decisions](./decisions): Shows the OpenAI Decisions API - structured
     answers about shared evidence.

## Examples Overview

### [List Example](./list)

**Purpose**: Explore available models and MCP tools across providers

**Features**:

- List all available models across providers
- Filter models by specific provider
- Fetch pricing, context window and modality metadata with
  `list_models_with_include`
- Show deprecated models hidden by the default listing with
  `include=deprecated`
- Discover MCP tools and their schemas
- Health check validation

**Best for**: Understanding what's available in your Inference Gateway setup

### [Chat Example](./chat)

**Purpose**: Demonstrate various chat completion patterns

**Features**:

- Simple request/response chat completions
- Real-time streaming responses
- Multi-turn conversation handling
- Function/tool calling with AI models

**Best for**: Building chat applications and understanding different
interaction patterns

### [Messages Example](./messages)

**Purpose**: Use the Anthropic-compatible Messages API

**Features**:

- Simple message creation with content blocks and usage metrics
- Real-time streaming of `MessagesStreamEvent`s

**Best for**: Anthropic-style integrations and providers with Messages
support

### [Images Example](./images)

**Purpose**: Use the OpenAI-compatible Images API

**Features**:

- Image generation from a text prompt
- Image edits from a local source image (multipart upload)

**Best for**: Image generation workflows with providers that support the
Images API

**Note**: the gateway disables the Images API by default
(`IMAGES_ENABLED=false`), so `cargo run -p images-example` fails with
`Not found: ...` against it - start the gateway with
`-e IMAGES_ENABLED=true` (see [Quick Start](#quick-start)); spec support is
currently limited to OpenAI.

### [Audio Example](./audio)

**Purpose**: Use the audio generation endpoints

**Features**:

- Text to speech written to an `.mp3` file
- Sound effects from a text prompt, written to an `.mp3` file
- Video scoring from a `VIDEO_URL` (skipped when unset)
- Music composed from a text prompt, written to an `.mp3` file

**Best for**: Audio generation with ElevenLabs. Start the gateway with
`AUDIO_ENABLED=true` - the audio endpoints answer 404 otherwise.

### [Decisions Example](./decisions)

**Purpose**: Use the OpenAI Decisions API

**Features**:

- A predicate question answered from a single text input

**Best for**: Classification and moderation checks with providers that
support the Decisions API

**Note**: the gateway disables the Decisions API by default
(`DECISIONS_ENABLED=false`), so `cargo run -p decisions-example` fails with
`Not found: ...` against it - start the gateway with
`-e DECISIONS_ENABLED=true` (see [Quick Start](#quick-start)).

## Running Examples

Each example is a standalone binary crate in this workspace. From the SDK
root:

```bash
# List example
cargo run -p list-example

# Chat example (defaults to PROVIDER=deepseek LLM=deepseek-v4-flash)
PROVIDER=deepseek LLM=deepseek-v4-flash cargo run -p chat-example

# Messages example (defaults to PROVIDER=anthropic LLM=claude-sonnet-5)
PROVIDER=anthropic LLM=claude-sonnet-5 cargo run -p messages-example

# Images example (defaults to PROVIDER=openai LLM=dall-e-2; set IMAGE_PATH
# to a local png/webp/jpg to also run the edit example)
PROVIDER=openai LLM=dall-e-2 IMAGE_PATH=./photo.png cargo run -p images-example

# Decisions example (defaults to PROVIDER=openai LLM=gpt-6-luna)
PROVIDER=openai LLM=gpt-6-luna cargo run -p decisions-example

# Audio example (defaults to PROVIDER=elevenlabs
# LLM=elevenlabs/eleven_multilingual_v2). The gateway must run with
# AUDIO_ENABLED=true, and setting VIDEO_URL to an https video also runs the
# video-scoring example.
PROVIDER=elevenlabs LLM=elevenlabs/eleven_multilingual_v2 cargo run -p audio-example

# Transcription example (gateway must run with AUDIO_ENABLED=true)
cargo run -p transcription-example -- ./speech.wav
```

Run them against the gateway started in [Quick Start](#quick-start) - the
images example needs `IMAGES_ENABLED=true` and the decisions example
`DECISIONS_ENABLED=true`, otherwise the gateway answers `404`.

Or, from inside an example directory:

```bash
cd list
cargo run
```

## Environment Variables

- `INFERENCE_GATEWAY_URL` - Override the gateway base URL (defaults to
  `http://localhost:8080/v1`). Read by every example.
- `PROVIDER` - AI provider to use (`groq`, `openai`, `anthropic`, `deepseek`,
  `google`, `cohere`, `cloudflare`, `ollama`, `ollama_cloud`, `llamacpp`,
  `webwright`, `mistral`, `minimax`, `moonshot`, `nvidia`, `zai`; every `Provider`
  value parses, but `elevenlabs` and `mirelo` serve no chat completions - they
  power the audio endpoints, which the [audio example](./audio) calls, and
  `mirelo` only answers `create_sfx`). Read by every example; optional
  everywhere.
- `LLM` - Specific model to use (e.g. `meta-llama/llama-3.3-70b-versatile`).
  Read by the chat, messages, images, audio and decisions examples, each with
  its own default; the list example ignores it.

Provider-specific API keys should be set in the gateway's `.env` file (see
`.env.example`).

## Example Combinations

You can combine concepts from different examples:

1. **List + Chat**: Discover available models, then use them for chat
2. **Chat + MCP**: Use function calling with MCP tools for enhanced
   capabilities
3. **List + MCP**: Explore MCP tools, then integrate them into conversations
