# Design Document: Gemini API Integration

## Overview

This design document specifies the technical implementation for completing the Google Gemini API integration in Claw Code. The integration leverages the existing `OpenAiCompatClient` infrastructure to communicate with Gemini's OpenAI-compatible API endpoint, requiring minimal new code while providing full feature parity with other providers.

The Gemini API provides an OpenAI-compatible endpoint at `https://generativelanguage.googleapis.com/v1beta/openai`, which accepts the same request format as OpenAI's chat completions API. This allows us to reuse the existing `OpenAiCompatClient` implementation with provider-specific configuration for authentication, endpoint URLs, and model aliases.

### Key Design Principles

1. **Reuse Existing Infrastructure**: Leverage `OpenAiCompatClient` rather than creating a new provider implementation
2. **Configuration-Driven**: Use the `MODEL_REGISTRY` and `OpenAiCompatConfig` for provider-specific settings
3. **Consistent Behavior**: Ensure Gemini behaves identically to other providers from the user's perspective
4. **Minimal Changes**: Complete the integration by filling gaps in existing code rather than adding new abstractions

## Architecture

### Component Overview

The Gemini integration spans three main components in the `crates/api` module:

```
crates/api/src/
├── client.rs              # ProviderClient enum with Google variant
├── providers/
│   ├── mod.rs            # MODEL_REGISTRY with Gemini entries
│   └── openai_compat.rs  # OpenAiCompatClient (already supports Gemini)
└── types.rs              # Shared message types (no changes needed)
```

### Architecture Diagram

```mermaid
graph TD
    A[User Request] --> B[ProviderClient::from_model]
    B --> C{Model Detection}
    C -->|starts with 'gemini'| D[ProviderClient::Google]
    D --> E[OpenAiCompatClient]
    E --> F[OpenAiCompatConfig::google]
    F --> G[GOOGLE_API_KEY env]
    F --> H[DEFAULT_GOOGLE_BASE_URL]
    E --> I[HTTP POST to /chat/completions]
    I --> J[Gemini API]
    J --> K[Response Normalization]
    K --> L[MessageResponse/MessageStream]
```

### Provider Detection Flow

The system uses a multi-stage approach to determine which provider to use:

1. **Model Alias Resolution**: `resolve_model_alias()` maps short names to full model strings
   - `"gemini-flash"` → `"gemini-3-flash-preview"`
   - `"gemini-pro"` → `"gemini-2.0-pro-exp"`
   - `"gemini-exp"` → `"gemini-2.0-exp"`

2. **Provider Detection**: `detect_provider_kind()` identifies the provider
   - Checks `MODEL_REGISTRY` for exact matches
   - Falls back to prefix matching (`starts_with("gemini")` → `ProviderKind::Google`)
   - Uses environment variable heuristics as last resort

3. **Client Construction**: `ProviderClient::from_model()` creates the appropriate client
   - Constructs `OpenAiCompatClient` with `OpenAiCompatConfig::google()`
   - Reads `GOOGLE_API_KEY` from environment
   - Uses `GOOGLE_BASE_URL` if set, otherwise defaults to Gemini's endpoint

## Components and Interfaces

### Model Registry Configuration

The `MODEL_REGISTRY` in `crates/api/src/providers/mod.rs` contains metadata for each supported model alias:

```rust
const MODEL_REGISTRY: &[(&str, ProviderMetadata)] = &[
    // ... existing entries ...
    (
        "gemini-flash",
        ProviderMetadata {
            provider: ProviderKind::Google,
            auth_env: "GOOGLE_API_KEY",
            base_url_env: "GOOGLE_BASE_URL",
            default_base_url: openai_compat::DEFAULT_GOOGLE_BASE_URL,
        },
    ),
    (
        "gemini-pro",
        ProviderMetadata {
            provider: ProviderKind::Google,
            auth_env: "GOOGLE_API_KEY",
            base_url_env: "GOOGLE_BASE_URL",
            default_base_url: openai_compat::DEFAULT_GOOGLE_BASE_URL,
        },
    ),
    (
        "gemini-exp",
        ProviderMetadata {
            provider: ProviderKind::Google,
            auth_env: "GOOGLE_API_KEY",
            base_url_env: "GOOGLE_BASE_URL",
            default_base_url: openai_compat::DEFAULT_GOOGLE_BASE_URL,
        },
    ),
];
```

The `resolve_model_alias()` function maps these aliases to their canonical model names:

```rust
pub fn resolve_model_alias(model: &str) -> String {
    // ... existing logic ...
    ProviderKind::Google => match *alias {
        "gemini-flash" => "gemini-3-flash-preview",
        "gemini-pro" => "gemini-2.0-pro-exp",
        "gemini-exp" => "gemini-2.0-exp",
        _ => trimmed,
    },
}
```

### OpenAiCompatConfig for Gemini

The `OpenAiCompatConfig::google()` constructor provides Gemini-specific configuration:

```rust
impl OpenAiCompatConfig {
    pub const fn google() -> Self {
        Self {
            provider_name: "Google",
            api_key_env: "GOOGLE_API_KEY",
            base_url_env: "GOOGLE_BASE_URL",
            default_base_url: DEFAULT_GOOGLE_BASE_URL,
        }
    }
}
```

This configuration is used throughout the `OpenAiCompatClient` to:
- Read the correct environment variable for authentication
- Construct the correct API endpoint URL
- Generate appropriate error messages

### ProviderClient Integration

The `ProviderClient` enum in `crates/api/src/client.rs` includes a `Google` variant:

```rust
pub enum ProviderClient {
    ClawApi(ClawApiClient),
    Xai(OpenAiCompatClient),
    OpenAi(OpenAiCompatClient),
    Google(OpenAiCompatClient),  // Uses OpenAiCompatClient
}
```

The `from_model()` constructor creates the appropriate client:

```rust
impl ProviderClient {
    pub fn from_model(model: &str) -> Result<Self, ApiError> {
        let resolved_model = providers::resolve_model_alias(model);
        match providers::detect_provider_kind(&resolved_model) {
            // ... existing cases ...
            ProviderKind::Google => Ok(Self::Google(
                OpenAiCompatClient::from_env(OpenAiCompatConfig::google())?
            )),
        }
    }
}
```

### Request Translation

The `OpenAiCompatClient` already implements the complete request translation logic in `build_chat_completion_request()`. This function converts Claw's internal `MessageRequest` format to the OpenAI-compatible JSON structure that Gemini expects:

**Input Format (Claw Internal)**:
```rust
MessageRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<InputMessage>,
    system: Option<String>,
    tools: Option<Vec<ToolDefinition>>,
    tool_choice: Option<ToolChoice>,
    stream: bool,
}
```

**Output Format (OpenAI-Compatible JSON)**:
```json
{
  "model": "gemini-3-flash-preview",
  "max_tokens": 64000,
  "messages": [
    {"role": "system", "content": "..."},
    {"role": "user", "content": "..."},
    {"role": "assistant", "content": "...", "tool_calls": [...]},
    {"role": "tool", "tool_call_id": "...", "content": "..."}
  ],
  "tools": [...],
  "tool_choice": "auto",
  "stream": true
}
```

The translation handles:
- System messages as separate message objects with role "system"
- User text content as messages with role "user"
- Assistant responses with both text and tool calls
- Tool results with role "tool" and appropriate tool_call_id
- Tool definitions in OpenAI's function calling format
- Tool choice translation (Auto → "auto", Any → "required", Tool{name} → function object)

### Response Normalization

The `OpenAiCompatClient` normalizes responses from Gemini's OpenAI-compatible format back to Claw's internal format:

**Gemini Response Format**:
```json
{
  "id": "chatcmpl-...",
  "model": "gemini-3-flash-preview",
  "choices": [{
    "message": {
      "role": "assistant",
      "content": "...",
      "tool_calls": [...]
    },
    "finish_reason": "stop"
  }],
  "usage": {
    "prompt_tokens": 100,
    "completion_tokens": 50
  }
}
```

**Normalized Format (Claw Internal)**:
```rust
MessageResponse {
    id: String,
    kind: "message",
    role: "assistant",
    content: Vec<OutputContentBlock>,  // Text and ToolUse blocks
    model: String,
    stop_reason: Option<String>,       // "stop" → "end_turn", "tool_calls" → "tool_use"
    stop_sequence: None,
    usage: Usage {
        input_tokens: u32,             // from prompt_tokens
        cache_creation_input_tokens: 0,
        cache_read_input_tokens: 0,
        output_tokens: u32,            // from completion_tokens
    },
    request_id: Option<String>,
}
```

Key normalization steps:
1. Extract text content into `OutputContentBlock::Text`
2. Convert tool calls to `OutputContentBlock::ToolUse` with parsed JSON input
3. Normalize finish reasons ("stop" → "end_turn", "tool_calls" → "tool_use")
4. Map usage statistics (prompt_tokens → input_tokens, completion_tokens → output_tokens)
5. Set cache tokens to 0 (Gemini doesn't provide these)
6. Extract request ID from response headers

### Streaming Implementation

The `MessageStream` struct handles Server-Sent Events (SSE) streaming for real-time responses:

**Stream Processing Pipeline**:
```
HTTP Response Chunks
    ↓
OpenAiSseParser::push()
    ↓ (parses SSE frames)
ChatCompletionChunk
    ↓
StreamState::ingest_chunk()
    ↓ (converts to Claw events)
Vec<StreamEvent>
    ↓
MessageStream::next_event()
    ↓
StreamEvent (to caller)
```

**Stream State Management**:
The `StreamState` struct tracks the current state of the stream:
- `message_started`: Whether MessageStart event has been emitted
- `text_started`: Whether text content block has started
- `text_finished`: Whether text content block has finished
- `tool_calls`: Map of tool call index to `ToolCallState`
- `usage`: Accumulated usage statistics
- `stop_reason`: Final stop reason from finish_reason

**Tool Call Streaming**:
Tool calls are streamed incrementally:
1. First chunk with tool call: Emit `ContentBlockStart` with tool name and ID
2. Subsequent chunks: Emit `ContentBlockDelta` with partial JSON arguments
3. Finish reason "tool_calls": Emit `ContentBlockStop` for each tool call
4. Stream end: Emit `MessageDelta` with usage and `MessageStop`

**Event Sequence Example**:
```
MessageStart { message: MessageResponse { ... } }
ContentBlockStart { index: 0, content_block: Text { text: "" } }
ContentBlockDelta { index: 0, delta: TextDelta { text: "Hello" } }
ContentBlockDelta { index: 0, delta: TextDelta { text: " world" } }
ContentBlockStop { index: 0 }
ContentBlockStart { index: 1, content_block: ToolUse { id: "...", name: "bash", input: {} } }
ContentBlockDelta { index: 1, delta: InputJsonDelta { partial_json: "{\"command\":" } }
ContentBlockDelta { index: 1, delta: InputJsonDelta { partial_json: "\"ls\"}" } }
ContentBlockStop { index: 1 }
MessageDelta { delta: MessageDelta { stop_reason: Some("tool_use") }, usage: Usage { ... } }
MessageStop {}
```

## Data Models

### Environment Variables

The integration uses the following environment variables:

| Variable | Required | Default | Purpose |
|----------|----------|---------|---------|
| `GOOGLE_API_KEY` | Yes | None | API key for authentication |
| `GOOGLE_BASE_URL` | No | `https://generativelanguage.googleapis.com/v1beta/openai` | Base URL for API endpoint |

### Model Aliases

| Alias | Canonical Model | Description |
|-------|----------------|-------------|
| `gemini-flash` | `gemini-3-flash-preview` | Fast, efficient model for most tasks |
| `gemini-pro` | `gemini-2.0-pro-exp` | Advanced model with enhanced capabilities |
| `gemini-exp` | `gemini-2.0-exp` | Experimental model with latest features |

### API Endpoint Structure

The complete endpoint URL is constructed as:
```
{base_url}/chat/completions
```

Where `base_url` is:
- `GOOGLE_BASE_URL` environment variable if set
- Otherwise: `https://generativelanguage.googleapis.com/v1beta/openai`

The `chat_completions_endpoint()` function ensures the path ends with `/chat/completions`:
```rust
fn chat_completions_endpoint(base_url: &str) -> String {
    let trimmed = base_url.trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/chat/completions")
    }
}
```

### Error Handling

The integration uses the existing `ApiError` enum with appropriate error types:

**Missing Credentials**:
```rust
ApiError::MissingCredentials {
    provider: "Google",
    env_vars: &["GOOGLE_API_KEY"],
}
```

**API Errors**:
```rust
ApiError::Api {
    status: StatusCode,
    error_type: Option<String>,
    message: Option<String>,
    body: String,
    retryable: bool,
    url: Some(String),
    model: Some(String),
}
```

**Retry Exhaustion**:
```rust
ApiError::RetriesExhausted {
    attempts: u32,
    last_error: Box<ApiError>,
}
```

### Retry Policy

The `OpenAiCompatClient` implements exponential backoff with the following parameters:

| Parameter | Value | Description |
|-----------|-------|-------------|
| `max_retries` | 2 | Maximum number of retry attempts (3 total attempts) |
| `initial_backoff` | 200ms | Initial delay before first retry |
| `max_backoff` | 2s | Maximum delay between retries |
| Backoff formula | `initial_backoff * 2^(attempt-1)` | Exponential backoff calculation |

**Retryable Status Codes**: 408, 409, 429, 500, 502, 503, 504

**Retry Sequence Example**:
- Attempt 1: Immediate
- Attempt 2: Wait 200ms
- Attempt 3: Wait 400ms
- If all fail: Return `RetriesExhausted` error


## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property Reflection

After analyzing all acceptance criteria, I identified several areas where properties can be consolidated:

**Authentication Properties (1.1, 1.3)**: These both test that the API key is included in the Authorization header with the correct format. They can be combined into a single property about header format.

**Model Alias Resolution (2.1, 2.2, 2.3)**: These are specific examples that should be tested as unit tests, not properties. The general property is that the registry correctly maps aliases.

**Request Structure Properties (4.1, 4.6, 4.7)**: These all test that specific fields are present in the request payload. They can be combined into a property about request completeness.

**Usage Mapping Properties (9.1, 9.2)**: These both test usage field mapping and can be combined into a single property about usage translation.

**Stop Reason Normalization (10.1, 10.2)**: These are specific examples that should be tested as unit tests. The general property is about normalization behavior.

**Streaming Event Properties (5.2, 5.3, 8.3, 8.4, 8.5)**: These all test event emission in streaming mode and can be consolidated into properties about event sequences.

### Property 1: Authentication Header Format

*For any* request with GOOGLE_API_KEY set, the Authorization header should be formatted as "Bearer {api_key}" where {api_key} is the value from the environment variable.

**Validates: Requirements 1.1, 1.3**

### Property 2: Missing Credentials Error

*For any* Gemini model name, when GOOGLE_API_KEY is not set, attempting to create a ProviderClient should return an ApiError::MissingCredentials with provider "Google" and env_vars ["GOOGLE_API_KEY"].

**Validates: Requirements 1.2**

### Property 3: Base URL Override

*For any* base URL value, when GOOGLE_BASE_URL is set to that value, the OpenAiCompatClient should construct request URLs using that base URL instead of the default.

**Validates: Requirements 1.4**

### Property 4: Gemini Prefix Routing

*For any* model name starting with "gemini", the detect_provider_kind function should return ProviderKind::Google.

**Validates: Requirements 2.4**

### Property 5: Model Registry Metadata

*For all* Gemini model entries in MODEL_REGISTRY, the metadata should specify auth_env as "GOOGLE_API_KEY" and default_base_url as DEFAULT_GOOGLE_BASE_URL.

**Validates: Requirements 2.5**

### Property 6: Endpoint URL Construction

*For any* base URL (with or without trailing "/chat/completions"), the chat_completions_endpoint function should return a URL ending with "/chat/completions" exactly once.

**Validates: Requirements 3.2**

### Property 7: HTTP Method and Headers

*For any* MessageRequest, the OpenAiCompatClient should send a POST request with "content-type" header set to "application/json".

**Validates: Requirements 3.3, 3.4**

### Property 8: Request Payload Completeness

*For any* MessageRequest, the built chat completion request should include fields for "model", "max_tokens", "messages", and "stream".

**Validates: Requirements 4.1, 4.6, 4.7**

### Property 9: System Message Translation

*For any* MessageRequest with a non-empty system field, the translated messages array should include a message with role "system" and content matching the system field.

**Validates: Requirements 4.2**

### Property 10: User Message Translation

*For any* InputMessage with role "user" containing text content, the translated message should have role "user" and content matching the text.

**Validates: Requirements 4.3**

### Property 11: Tool Result Translation

*For any* InputMessage containing ToolResult blocks, each should be translated to a message with role "tool", the correct tool_call_id, and flattened content.

**Validates: Requirements 4.4**

### Property 12: Tool Definition Translation

*For any* set of ToolDefinitions, the request payload should include a "tools" array where each tool is formatted as an OpenAI-compatible function definition with "type": "function" and a "function" object containing name, description, and parameters.

**Validates: Requirements 4.5**

### Property 13: SSE Frame Parsing

*For any* sequence of SSE frames in the response, the OpenAiSseParser should correctly extract all data lines and parse them as ChatCompletionChunk objects, ignoring comment lines and handling the "[DONE]" sentinel.

**Validates: Requirements 5.1, 5.5 (edge case)**

### Property 14: Text Delta Event Emission

*For any* ChatCompletionChunk with non-empty content delta, the StreamState should emit a ContentBlockStart event (if not already started) followed by a ContentBlockDelta event with TextDelta containing the content.

**Validates: Requirements 5.2**

### Property 15: Tool Call Event Sequence

*For any* ChatCompletionChunk with tool_calls delta, the StreamState should emit ContentBlockStart (with tool name and id), followed by ContentBlockDelta events (with InputJsonDelta for arguments), and finally ContentBlockStop when the tool call completes.

**Validates: Requirements 5.3, 8.3, 8.4, 8.5**

### Property 16: Stream Completion Events

*For any* completed stream, the StreamState::finish method should emit ContentBlockStop events for any unfinished blocks, followed by MessageDelta (with stop_reason and usage) and MessageStop.

**Validates: Requirements 5.4**

### Property 17: Tool Call Argument Accumulation

*For any* sequence of ChatCompletionChunks with tool call arguments, the ToolCallState should accumulate all argument strings and emit deltas containing only the new portion since the last emission.

**Validates: Requirements 5.6**

### Property 18: Non-Streaming Response Parsing

*For any* ChatCompletionResponse, the normalize_response function should parse it into a MessageResponse with correctly extracted id, role, content blocks, model, stop_reason, and usage.

**Validates: Requirements 6.1**

### Property 19: Text Content Extraction

*For any* ChatCompletionResponse with non-empty message content, the normalized response should include an OutputContentBlock::Text with the content string.

**Validates: Requirements 6.2**

### Property 20: Tool Call Extraction

*For any* ChatCompletionResponse with tool_calls, the normalized response should include an OutputContentBlock::ToolUse for each tool call with the correct id, name, and parsed input JSON.

**Validates: Requirements 6.3, 6.4**

### Property 21: Usage Statistics Extraction

*For any* ChatCompletionResponse with usage data, the normalized response should have usage.input_tokens equal to prompt_tokens and usage.output_tokens equal to completion_tokens, with cache tokens set to 0.

**Validates: Requirements 6.6, 9.1, 9.2, 9.4**

### Property 22: Retryable Status Code Handling

*For any* HTTP response with status code in [408, 409, 429, 500, 502, 503, 504], the OpenAiCompatClient should retry the request up to 2 additional times (3 total attempts) before returning RetriesExhausted.

**Validates: Requirements 7.1, 7.2**

### Property 23: Exponential Backoff Timing

*For any* retry sequence, the delays between attempts should follow exponential backoff: 200ms for attempt 2, 400ms for attempt 3, capped at 2 seconds maximum.

**Validates: Requirements 7.3**

### Property 24: Retry Exhaustion Error

*For any* request that fails after all retries, the returned error should be ApiError::RetriesExhausted containing the number of attempts and the last error encountered.

**Validates: Requirements 7.4**

### Property 25: Non-Retryable Error Immediate Return

*For any* HTTP response with a non-retryable status code (not in the retryable set), the OpenAiCompatClient should return the error immediately without any retry attempts.

**Validates: Requirements 7.5**

### Property 26: Error Response Parsing

*For any* API error response with an error envelope, the ApiError should include the extracted error_type and message fields from the response body.

**Validates: Requirements 7.6**

### Property 27: Tool Choice Translation

*For any* ToolChoice variant (Auto, Any, or Tool{name}), the openai_tool_choice function should translate it to the correct OpenAI format: "auto", "required", or a function object with the tool name.

**Validates: Requirements 8.2**

### Property 28: Multiple Tool Call Handling

*For any* stream with multiple tool calls at different indices, the StreamState should maintain separate ToolCallState for each index and emit events with the correct index values.

**Validates: Requirements 8.6**

### Property 29: Streaming Usage Update

*For any* ChatCompletionChunk with usage data, the StreamState should update its usage field and include it in the final MessageDelta event.

**Validates: Requirements 9.3**

### Property 30: Finish Reason Passthrough

*For any* finish_reason value other than "stop" or "tool_calls", the normalize_finish_reason function should return the value unchanged.

**Validates: Requirements 10.3**

### Property 31: Request ID Header Extraction

*For any* response with a "request-id" header, the OpenAiCompatClient should extract and store it; if only "x-request-id" is present, it should use that instead; if neither is present, request_id should be None.

**Validates: Requirements 11.1, 11.2, 11.4 (edge case)**

### Property 32: Request ID Stream Exposure

*For any* MessageStream, the request_id() method should return the request ID extracted from the response headers.

**Validates: Requirements 11.3**

### Property 33: Model Field Handling

*For any* ChatCompletionResponse with a non-empty model field, the normalized response should use that model; if the model field is empty, it should use the requested model name instead.

**Validates: Requirements 12.1, 12.2 (edge case)**

### Property 34: Streaming Model Extraction

*For any* stream, the MessageStart event should include the model from the first ChatCompletionChunk if present, otherwise the requested model name.

**Validates: Requirements 12.3, 12.4 (edge case)**


## Error Handling

### Error Categories

The Gemini integration handles errors at multiple levels:

**1. Configuration Errors (Non-Retryable)**
- Missing `GOOGLE_API_KEY` environment variable
- Invalid environment variable format
- Malformed base URL configuration

These errors are detected early during client construction and return immediately with descriptive error messages.

**2. Network Errors (Retryable)**
- Connection timeouts
- DNS resolution failures
- Network interruptions

These errors trigger the retry mechanism with exponential backoff.

**3. API Errors (Conditionally Retryable)**
- 4xx errors (client errors): Non-retryable, return immediately
- 5xx errors (server errors): Retryable with backoff
- Rate limiting (429): Retryable with backoff
- Specific retryable codes: 408, 409, 429, 500, 502, 503, 504

**4. Response Parsing Errors (Non-Retryable)**
- Invalid JSON in response body
- Missing required fields in response
- Malformed SSE frames in streaming mode
- Invalid tool call arguments

These errors indicate a protocol mismatch and are not retried.

### Error Flow Diagram

```mermaid
graph TD
    A[API Request] --> B{Client Construction}
    B -->|Missing API Key| C[MissingCredentials Error]
    B -->|Success| D[Send Request]
    D --> E{Network Success?}
    E -->|Network Error| F{Retryable?}
    F -->|Yes| G{Attempts < 3?}
    G -->|Yes| H[Exponential Backoff]
    H --> D
    G -->|No| I[RetriesExhausted Error]
    F -->|No| J[Return Error]
    E -->|Success| K{HTTP Status}
    K -->|2xx| L[Parse Response]
    K -->|4xx| J
    K -->|5xx| F
    L -->|Parse Error| M[Json/InvalidSseFrame Error]
    L -->|Success| N[Return Response]
```

### Error Message Examples

**Missing Credentials**:
```
missing Google credentials; export GOOGLE_API_KEY before calling the Google API
```

**API Error with Details**:
```
api returned 429 (rate_limit_exceeded): Request rate limit exceeded [URL: https://generativelanguage.googleapis.com/v1beta/openai/chat/completions, Model: gemini-3-flash-preview]
```

**Retries Exhausted**:
```
api failed after 3 attempts: api returned 503 (service_unavailable): Service temporarily unavailable
```

**Invalid SSE Frame**:
```
invalid sse frame: chat completion response missing choices
```

### Error Recovery Strategies

**For Users**:
1. Check `GOOGLE_API_KEY` is set correctly
2. Verify API key has necessary permissions
3. Check network connectivity
4. Review Gemini API status page for outages
5. Reduce request rate if hitting rate limits

**For Developers**:
1. Log full error details including URL and model
2. Preserve error context through retry chain
3. Include request ID in error messages when available
4. Provide actionable error messages with next steps

### Graceful Degradation

The integration handles edge cases gracefully:

**Empty Model Field**: Falls back to requested model name
**Missing Usage Data**: Returns zeros for all token counts
**Missing Request ID**: Returns None without failing
**Invalid Tool Arguments**: Wraps raw string in JSON object with "raw" key
**Missing Finish Reason**: Defaults to "end_turn"
**[DONE] Sentinel**: Treated as stream completion, not an error

## Testing Strategy

### Dual Testing Approach

The Gemini integration requires both unit tests and property-based tests for comprehensive coverage:

**Unit Tests** focus on:
- Specific examples (model alias resolution: "gemini-flash" → "gemini-3-flash-preview")
- Edge cases (empty model field, missing usage data, [DONE] sentinel)
- Integration points (ProviderClient construction, error message formatting)
- Concrete scenarios (specific error responses, specific SSE sequences)

**Property-Based Tests** focus on:
- Universal properties across all inputs (authentication header format, URL construction)
- Request/response translation correctness (message format, tool definitions)
- Streaming behavior (event sequences, state management)
- Error handling (retry logic, backoff timing)

### Property-Based Testing Configuration

**Framework**: Use `proptest` crate for Rust property-based testing

**Test Configuration**:
```rust
#[cfg(test)]
mod properties {
    use proptest::prelude::*;
    
    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 100,  // Minimum 100 iterations per property
            ..ProptestConfig::default()
        })]
        
        // Property tests here
    }
}
```

**Property Test Tagging**:
Each property test must include a comment referencing the design document property:

```rust
// Feature: gemini-api-integration, Property 1: Authentication Header Format
#[test]
fn prop_authentication_header_format() {
    // Test implementation
}
```

### Test Organization

```
crates/api/tests/
├── gemini_integration.rs          # Integration tests for Gemini-specific behavior
├── openai_compat_properties.rs    # Property-based tests for OpenAiCompatClient
└── openai_compat_unit.rs          # Unit tests for specific examples and edge cases
```

### Unit Test Coverage

**Model Alias Resolution** (Examples):
- `"gemini-flash"` → `"gemini-3-flash-preview"`
- `"gemini-pro"` → `"gemini-2.0-pro-exp"`
- `"gemini-exp"` → `"gemini-2.0-exp"`

**Stop Reason Normalization** (Examples):
- `"stop"` → `"end_turn"`
- `"tool_calls"` → `"tool_use"`
- `"length"` → `"length"` (passthrough)

**Edge Cases**:
- Empty model field in response
- Missing usage data in response
- Missing request ID headers
- Invalid tool call arguments (malformed JSON)
- [DONE] sentinel in SSE stream
- Missing finish_reason in response

**Error Scenarios**:
- Missing GOOGLE_API_KEY environment variable
- 401 Unauthorized response
- 429 Rate Limit response
- 500 Internal Server Error response
- Network timeout
- Malformed JSON response

### Property-Based Test Coverage

**Authentication Properties**:
- Property 1: Authentication header format
- Property 2: Missing credentials error

**Configuration Properties**:
- Property 3: Base URL override
- Property 4: Gemini prefix routing
- Property 5: Model registry metadata
- Property 6: Endpoint URL construction

**Request Translation Properties**:
- Property 7: HTTP method and headers
- Property 8: Request payload completeness
- Property 9: System message translation
- Property 10: User message translation
- Property 11: Tool result translation
- Property 12: Tool definition translation
- Property 27: Tool choice translation

**Streaming Properties**:
- Property 13: SSE frame parsing
- Property 14: Text delta event emission
- Property 15: Tool call event sequence
- Property 16: Stream completion events
- Property 17: Tool call argument accumulation
- Property 28: Multiple tool call handling
- Property 29: Streaming usage update
- Property 34: Streaming model extraction

**Response Parsing Properties**:
- Property 18: Non-streaming response parsing
- Property 19: Text content extraction
- Property 20: Tool call extraction
- Property 21: Usage statistics extraction
- Property 33: Model field handling

**Error Handling Properties**:
- Property 22: Retryable status code handling
- Property 23: Exponential backoff timing
- Property 24: Retry exhaustion error
- Property 25: Non-retryable error immediate return
- Property 26: Error response parsing

**Request ID Properties**:
- Property 31: Request ID header extraction
- Property 32: Request ID stream exposure

**Normalization Properties**:
- Property 30: Finish reason passthrough

### Test Data Generators

Property-based tests require generators for various data types:

**MessageRequest Generator**:
```rust
fn arb_message_request() -> impl Strategy<Value = MessageRequest> {
    (
        any::<String>(),                    // model
        1u32..100_000u32,                   // max_tokens
        prop::collection::vec(arb_input_message(), 1..10),  // messages
        prop::option::of(any::<String>()),  // system
        prop::option::of(prop::collection::vec(arb_tool_definition(), 0..5)),  // tools
        prop::option::of(arb_tool_choice()), // tool_choice
        any::<bool>(),                      // stream
    ).prop_map(|(model, max_tokens, messages, system, tools, tool_choice, stream)| {
        MessageRequest { model, max_tokens, messages, system, tools, tool_choice, stream }
    })
}
```

**ChatCompletionChunk Generator**:
```rust
fn arb_chat_completion_chunk() -> impl Strategy<Value = ChatCompletionChunk> {
    // Generate realistic SSE chunks with various delta types
}
```

**HTTP Status Code Generator**:
```rust
fn arb_retryable_status() -> impl Strategy<Value = StatusCode> {
    prop::sample::select(vec![
        StatusCode::REQUEST_TIMEOUT,      // 408
        StatusCode::CONFLICT,             // 409
        StatusCode::TOO_MANY_REQUESTS,    // 429
        StatusCode::INTERNAL_SERVER_ERROR, // 500
        StatusCode::BAD_GATEWAY,          // 502
        StatusCode::SERVICE_UNAVAILABLE,  // 503
        StatusCode::GATEWAY_TIMEOUT,      // 504
    ])
}
```

### Integration Testing

**End-to-End Tests** (with mock server):
1. Complete request/response cycle with text response
2. Complete streaming cycle with text deltas
3. Tool call request and response
4. Multi-turn conversation with tool use
5. Error response handling
6. Retry behavior with transient failures

**Mock Server Setup**:
```rust
use wiremock::{MockServer, Mock, ResponseTemplate};

#[tokio::test]
async fn test_gemini_text_response() {
    let mock_server = MockServer::start().await;
    
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200)
            .set_body_json(json!({
                "id": "chatcmpl-123",
                "model": "gemini-3-flash-preview",
                "choices": [{
                    "message": {
                        "role": "assistant",
                        "content": "Hello, world!"
                    },
                    "finish_reason": "stop"
                }],
                "usage": {
                    "prompt_tokens": 10,
                    "completion_tokens": 5
                }
            })))
        .mount(&mock_server)
        .await;
    
    // Test implementation
}
```

### Test Execution

**Running Tests**:
```bash
# All tests
cargo test --package api

# Unit tests only
cargo test --package api --lib

# Integration tests only
cargo test --package api --test '*'

# Property tests with more iterations
PROPTEST_CASES=1000 cargo test --package api

# Specific test
cargo test --package api test_gemini_authentication
```

### Coverage Goals

- **Line Coverage**: >90% for all modified files
- **Branch Coverage**: >85% for error handling paths
- **Property Coverage**: 100% of correctness properties implemented
- **Edge Case Coverage**: 100% of identified edge cases tested

### Continuous Integration

Tests should run on:
- Every pull request
- Every commit to main branch
- Nightly builds with extended property test iterations (1000+ cases)

**CI Configuration**:
```yaml
test:
  script:
    - cargo test --package api --all-features
    - PROPTEST_CASES=1000 cargo test --package api --test openai_compat_properties
  coverage:
    min: 90%
```

