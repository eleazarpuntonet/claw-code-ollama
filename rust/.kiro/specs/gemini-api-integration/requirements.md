# Requirements Document

## Introduction

This document specifies the requirements for completing the Google Gemini API integration in the Claw Code CLI agent harness. The project currently has basic infrastructure for Gemini support through an OpenAI-compatible adapter, but the integration is incomplete and non-functional. This feature will enable users with Google Gemini API subscriptions to use Gemini models (gemini-flash, gemini-pro, etc.) as the backend for the Claw Code agent.

## Glossary

- **Claw_Code**: The Rust-based CLI agent harness that provides an interactive coding assistant
- **Gemini_API**: Google's Generative AI API service that provides access to Gemini language models
- **OpenAI_Compat_Client**: The existing adapter in `crates/api/src/providers/openai_compat.rs` that translates between Claw's internal message format and OpenAI-compatible API formats
- **Provider_Client**: The enum in `crates/api/src/client.rs` that dispatches requests to different AI providers
- **Model_Registry**: The configuration in `crates/api/src/providers/mod.rs` that maps model names to provider metadata
- **SSE_Stream**: Server-Sent Events streaming protocol used for real-time response delivery
- **Tool_Call**: A request from the AI model to execute a specific function or command
- **Message_Request**: The internal Claw format for sending messages to AI providers
- **Message_Response**: The internal Claw format for receiving responses from AI providers

## Requirements

### Requirement 1: Gemini API Authentication

**User Story:** As a developer with a Google Gemini API subscription, I want to authenticate using my GOOGLE_API_KEY environment variable, so that I can use Gemini models in Claw Code.

#### Acceptance Criteria

1. WHEN GOOGLE_API_KEY environment variable is set, THE OpenAI_Compat_Client SHALL use it as the bearer token for authentication
2. WHEN GOOGLE_API_KEY is not set and a Gemini model is requested, THE Provider_Client SHALL return a descriptive error indicating the missing credential
3. THE OpenAI_Compat_Client SHALL include the API key in the Authorization header as "Bearer {api_key}"
4. WHEN GOOGLE_BASE_URL environment variable is set, THE OpenAI_Compat_Client SHALL use it instead of the default base URL

### Requirement 2: Gemini Model Registration

**User Story:** As a user, I want to use convenient model aliases like "gemini-flash" and "gemini-pro", so that I don't have to remember full model version strings.

#### Acceptance Criteria

1. WHEN a user specifies "gemini-flash", THE Model_Registry SHALL resolve it to "gemini-2.0-flash-exp"
2. WHEN a user specifies "gemini-pro", THE Model_Registry SHALL resolve it to "gemini-2.0-pro-exp"
3. WHEN a user specifies "gemini-exp", THE Model_Registry SHALL resolve it to "gemini-2.0-exp"
4. WHEN a model name starts with "gemini", THE Provider_Client SHALL route it to the Google provider
5. THE Model_Registry SHALL include metadata for each Gemini model specifying GOOGLE_API_KEY as the auth environment variable

### Requirement 3: Gemini API Endpoint Configuration

**User Story:** As a developer, I want the system to use the correct Gemini API endpoint, so that API requests succeed.

#### Acceptance Criteria

1. THE OpenAI_Compat_Client SHALL use "https://generativelanguage.googleapis.com/v1beta/openai" as the default base URL for Gemini
2. WHEN constructing the chat completions endpoint, THE OpenAI_Compat_Client SHALL append "/chat/completions" if not already present
3. THE OpenAI_Compat_Client SHALL send POST requests to the chat completions endpoint
4. THE OpenAI_Compat_Client SHALL set the "content-type" header to "application/json"

### Requirement 4: Request Format Compatibility

**User Story:** As a developer, I want Claw's internal message format to be correctly translated to Gemini's expected format, so that the API accepts my requests.

#### Acceptance Criteria

1. WHEN building a chat completion request, THE OpenAI_Compat_Client SHALL include the model name in the request payload
2. WHEN a system message is present, THE OpenAI_Compat_Client SHALL include it as a message with role "system"
3. WHEN user messages contain text content, THE OpenAI_Compat_Client SHALL format them with role "user" and the text content
4. WHEN tool results are present, THE OpenAI_Compat_Client SHALL format them with role "tool" and the appropriate tool_call_id
5. WHEN tools are defined, THE OpenAI_Compat_Client SHALL include them in the "tools" array with OpenAI-compatible function definitions
6. THE OpenAI_Compat_Client SHALL include the "max_tokens" parameter in the request payload
7. THE OpenAI_Compat_Client SHALL include the "stream" parameter set to true for streaming requests

### Requirement 5: Response Streaming Support

**User Story:** As a user, I want to see Gemini's responses stream in real-time, so that I get immediate feedback during long responses.

#### Acceptance Criteria

1. WHEN stream mode is enabled, THE OpenAI_Compat_Client SHALL parse Server-Sent Events from the response
2. WHEN a text delta arrives, THE Message_Stream SHALL emit a ContentBlockDelta event with the text
3. WHEN a tool call delta arrives, THE Message_Stream SHALL emit appropriate ContentBlockStart and ContentBlockDelta events
4. WHEN the stream completes, THE Message_Stream SHALL emit MessageDelta and MessageStop events
5. THE Message_Stream SHALL handle the "[DONE]" sentinel value to detect stream completion
6. THE Message_Stream SHALL accumulate partial tool call arguments across multiple chunks

### Requirement 6: Non-Streaming Response Support

**User Story:** As a developer, I want to receive complete responses in non-streaming mode, so that I can process entire messages at once when needed.

#### Acceptance Criteria

1. WHEN stream mode is disabled, THE OpenAI_Compat_Client SHALL parse the complete JSON response
2. WHEN the response contains text content, THE OpenAI_Compat_Client SHALL extract it into an OutputContentBlock::Text
3. WHEN the response contains tool calls, THE OpenAI_Compat_Client SHALL extract each into an OutputContentBlock::ToolUse
4. THE OpenAI_Compat_Client SHALL parse tool call arguments as JSON
5. WHEN tool arguments fail to parse, THE OpenAI_Compat_Client SHALL wrap the raw string in a JSON object with key "raw"
6. THE OpenAI_Compat_Client SHALL extract usage statistics (prompt_tokens and completion_tokens) from the response

### Requirement 7: Error Handling and Retries

**User Story:** As a user, I want the system to handle transient API errors gracefully, so that temporary network issues don't cause my session to fail.

#### Acceptance Criteria

1. WHEN a retryable HTTP status code is received (408, 409, 429, 500, 502, 503, 504), THE OpenAI_Compat_Client SHALL retry the request
2. THE OpenAI_Compat_Client SHALL retry up to 2 times (3 total attempts) before failing
3. THE OpenAI_Compat_Client SHALL use exponential backoff starting at 200ms with a maximum of 2 seconds
4. WHEN all retries are exhausted, THE OpenAI_Compat_Client SHALL return a RetriesExhausted error with the last error details
5. WHEN a non-retryable error occurs, THE OpenAI_Compat_Client SHALL return the error immediately without retrying
6. WHEN the API returns an error response, THE OpenAI_Compat_Client SHALL parse the error body and extract the error type and message

### Requirement 8: Tool Use Support

**User Story:** As a user, I want Gemini to be able to call tools (bash commands, file operations, etc.), so that it can perform actions in my development environment.

#### Acceptance Criteria

1. WHEN tools are provided in the request, THE OpenAI_Compat_Client SHALL format them as OpenAI-compatible function definitions
2. WHEN a tool_choice is specified, THE OpenAI_Compat_Client SHALL translate it to the appropriate OpenAI format ("auto", "required", or specific function)
3. WHEN Gemini returns a tool call in streaming mode, THE Message_Stream SHALL emit ContentBlockStart with the tool name and id
4. WHEN tool call arguments arrive in chunks, THE Message_Stream SHALL emit InputJsonDelta events with the partial JSON
5. WHEN a tool call completes, THE Message_Stream SHALL emit a ContentBlockStop event
6. THE Message_Stream SHALL handle multiple concurrent tool calls with different indices

### Requirement 9: Usage Tracking

**User Story:** As a user, I want to see accurate token usage statistics for Gemini API calls, so that I can monitor my API costs.

#### Acceptance Criteria

1. WHEN a response includes usage data, THE OpenAI_Compat_Client SHALL extract prompt_tokens as input_tokens
2. WHEN a response includes usage data, THE OpenAI_Compat_Client SHALL extract completion_tokens as output_tokens
3. WHEN streaming, THE Message_Stream SHALL update usage statistics when they arrive in the stream
4. THE OpenAI_Compat_Client SHALL set cache_creation_input_tokens and cache_read_input_tokens to 0 (Gemini API doesn't provide these)
5. WHEN no usage data is available, THE OpenAI_Compat_Client SHALL return zeros for all token counts

### Requirement 10: Stop Reason Normalization

**User Story:** As a developer, I want consistent stop reason values across different providers, so that Claw's internal logic works uniformly.

#### Acceptance Criteria

1. WHEN Gemini returns finish_reason "stop", THE OpenAI_Compat_Client SHALL normalize it to "end_turn"
2. WHEN Gemini returns finish_reason "tool_calls", THE OpenAI_Compat_Client SHALL normalize it to "tool_use"
3. WHEN Gemini returns other finish_reason values, THE OpenAI_Compat_Client SHALL pass them through unchanged
4. WHEN no finish_reason is provided, THE OpenAI_Compat_Client SHALL default to "end_turn"

### Requirement 11: Request ID Tracking

**User Story:** As a developer, I want to track request IDs for debugging and support purposes, so that I can correlate client requests with server logs.

#### Acceptance Criteria

1. WHEN the response includes a "request-id" header, THE OpenAI_Compat_Client SHALL extract and store it
2. WHEN the response includes an "x-request-id" header and no "request-id" header, THE OpenAI_Compat_Client SHALL use the "x-request-id" value
3. THE Message_Stream SHALL expose the request_id through its request_id() method
4. WHEN no request ID header is present, THE OpenAI_Compat_Client SHALL handle it gracefully with None

### Requirement 12: Model Name Handling

**User Story:** As a user, I want the system to correctly handle model names in requests and responses, so that I can identify which model generated each response.

#### Acceptance Criteria

1. WHEN the API response includes a model field, THE OpenAI_Compat_Client SHALL use it in the normalized response
2. WHEN the API response has an empty model field, THE OpenAI_Compat_Client SHALL use the requested model name instead
3. WHEN streaming, THE Message_Stream SHALL use the model from the first chunk if available
4. WHEN streaming and no model is in the chunks, THE Message_Stream SHALL use the requested model name

