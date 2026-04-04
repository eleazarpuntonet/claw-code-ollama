# Implementation Plan: Gemini API Integration

## Overview

This plan implements the Google Gemini API integration for Claw Code by completing the existing OpenAI-compatible infrastructure. The implementation focuses on adding Gemini model entries to the MODEL_REGISTRY, updating model alias resolution, verifying the OpenAiCompatConfig::google() configuration, and adding comprehensive test coverage including property-based tests for all 34 correctness properties.

## Tasks

- [x] 1. Add Gemini model entries to MODEL_REGISTRY
  - Add "gemini-pro" and "gemini-exp" entries to MODEL_REGISTRY in `crates/api/src/providers/mod.rs`
  - Each entry should specify ProviderKind::Google, GOOGLE_API_KEY as auth_env, and DEFAULT_GOOGLE_BASE_URL
  - _Requirements: 2.1, 2.2, 2.3, 2.5_

- [x] 2. Update resolve_model_alias() for Gemini models
  - Modify resolve_model_alias() in `crates/api/src/providers/mod.rs` to handle "gemini-pro" → "gemini-2.0-pro-exp" and "gemini-exp" → "gemini-2.0-exp"
  - Ensure "gemini-flash" continues to resolve to "gemini-3-flash-preview"
  - _Requirements: 2.1, 2.2, 2.3_

- [x] 3. Verify OpenAiCompatConfig::google() implementation
  - Review OpenAiCompatConfig::google() in `crates/api/src/providers/openai_compat.rs`
  - Confirm it returns correct provider_name ("Google"), api_key_env ("GOOGLE_API_KEY"), base_url_env ("GOOGLE_BASE_URL"), and default_base_url (DEFAULT_GOOGLE_BASE_URL)
  - _Requirements: 1.1, 1.3, 3.1_

- [x] 4. Add unit tests for model alias resolution
  - [x] 4.1 Create test file `crates/api/tests/gemini_unit.rs`
    - Write unit tests for "gemini-flash" → "gemini-3-flash-preview"
    - Write unit tests for "gemini-pro" → "gemini-2.0-pro-exp"
    - Write unit tests for "gemini-exp" → "gemini-2.0-exp"
    - _Requirements: 2.1, 2.2, 2.3_

- [x] 5. Add unit tests for stop reason normalization
  - [x] 5.1 Add tests to `crates/api/tests/gemini_unit.rs`
    - Test "stop" → "end_turn" normalization
    - Test "tool_calls" → "tool_use" normalization
    - Test passthrough for other finish_reason values
    - _Requirements: 10.1, 10.2, 10.3_

- [x] 6. Add unit tests for edge cases
  - [x] 6.1 Add edge case tests to `crates/api/tests/gemini_unit.rs`
    - Test empty model field in response (should use requested model)
    - Test missing usage data (should return zeros)
    - Test missing request ID headers (should return None)
    - Test invalid tool call arguments (should wrap in JSON with "raw" key)
    - Test [DONE] sentinel in SSE stream
    - Test missing finish_reason (should default to "end_turn")
    - _Requirements: 5.5, 6.5, 9.5, 10.4, 11.4, 12.2, 12.4_

- [x] 7. Add property-based tests for authentication and configuration
  - [x] 7.1 Create test file `crates/api/tests/gemini_properties.rs`
    - Set up proptest configuration with 100 cases minimum
    - Add test data generators for MessageRequest, ChatCompletionChunk, and HTTP status codes
    - _Requirements: All_

  - [x]  7.2 Write property test for authentication header format
    - **Property 1: Authentication Header Format**
    - **Validates: Requirements 1.1, 1.3**
    - Test that any request with GOOGLE_API_KEY set includes "Bearer {api_key}" in Authorization header
    - _Requirements: 1.1, 1.3_

  - [x] 7.3 Write property test for missing credentials error
    - **Property 2: Missing Credentials Error**
    - **Validates: Requirements 1.2**
    - Test that any Gemini model name without GOOGLE_API_KEY returns MissingCredentials error
    - _Requirements: 1.2_

  - [x] 7.4 Write property test for base URL override
    - **Property 3: Base URL Override**
    - **Validates: Requirements 1.4**
    - Test that any base URL value in GOOGLE_BASE_URL is used instead of default
    - _Requirements: 1.4_

  - [x] 7.5 Write property test for Gemini prefix routing
    - **Property 4: Gemini Prefix Routing**
    - **Validates: Requirements 2.4**
    - Test that any model name starting with "gemini" returns ProviderKind::Google
    - _Requirements: 2.4_

  - [x] 7.6 Write property test for model registry metadata
    - **Property 5: Model Registry Metadata**
    - **Validates: Requirements 2.5**
    - Test that all Gemini entries specify GOOGLE_API_KEY and DEFAULT_GOOGLE_BASE_URL
    - _Requirements: 2.5_

  - [x] 7.7 Write property test for endpoint URL construction
    - **Property 6: Endpoint URL Construction**
    - **Validates: Requirements 3.2**
    - Test that any base URL results in URL ending with "/chat/completions" exactly once
    - _Requirements: 3.2_

- [x] 8. Add property-based tests for request translation
  - [x] 8.1 Write property test for HTTP method and headers
    - **Property 7: HTTP Method and Headers**
    - **Validates: Requirements 3.3, 3.4**
    - Test that any MessageRequest sends POST with "application/json" content-type
    - _Requirements: 3.3, 3.4_

  - [x] 8.2 Write property test for request payload completeness
    - **Property 8: Request Payload Completeness**
    - **Validates: Requirements 4.1, 4.6, 4.7**
    - Test that any MessageRequest includes model, max_tokens, messages, and stream fields
    - _Requirements: 4.1, 4.6, 4.7_

  - [x] 8.3 Write property test for system message translation
    - **Property 9: System Message Translation**
    - **Validates: Requirements 4.2**
    - Test that any MessageRequest with system field includes message with role "system"
    - _Requirements: 4.2_

  - [x] 8.4 Write property test for user message translation
    - **Property 10: User Message Translation**
    - **Validates: Requirements 4.3**
    - Test that any user InputMessage with text is translated to role "user"
    - _Requirements: 4.3_

  - [x] 8.5 Write property test for tool result translation
    - **Property 11: Tool Result Translation**
    - **Validates: Requirements 4.4**
    - Test that any ToolResult blocks are translated to role "tool" with correct tool_call_id
    - _Requirements: 4.4_

  - [x] 8.6 Write property test for tool definition translation
    - **Property 12: Tool Definition Translation**
    - **Validates: Requirements 4.5**
    - Test that any ToolDefinitions are formatted as OpenAI-compatible function definitions
    - _Requirements: 4.5_

  - [x] 8.7 Write property test for tool choice translation
    - **Property 27: Tool Choice Translation**
    - **Validates: Requirements 8.2**
    - Test that any ToolChoice variant translates to correct OpenAI format
    - _Requirements: 8.2_

- [x] 9. Add property-based tests for streaming behavior
  - [x] 9.1 Write property test for SSE frame parsing
    - **Property 13: SSE Frame Parsing**
    - **Validates: Requirements 5.1, 5.5**
    - Test that any sequence of SSE frames is correctly parsed, ignoring comments and handling [DONE]
    - _Requirements: 5.1, 5.5_

  - [x] 9.2 Write property test for text delta event emission
    - **Property 14: Text Delta Event Emission**
    - **Validates: Requirements 5.2**
    - Test that any ChatCompletionChunk with content delta emits ContentBlockStart and ContentBlockDelta
    - _Requirements: 5.2_

  - [x] 9.3 Write property test for tool call event sequence
    - **Property 15: Tool Call Event Sequence**
    - **Validates: Requirements 5.3, 8.3, 8.4, 8.5**
    - Test that any tool_calls delta emits correct event sequence (Start, Delta, Stop)
    - _Requirements: 5.3, 8.3, 8.4, 8.5_

  - [x] 9.4 Write property test for stream completion events
    - **Property 16: Stream Completion Events**
    - **Validates: Requirements 5.4**
    - Test that any completed stream emits ContentBlockStop, MessageDelta, and MessageStop
    - _Requirements: 5.4_

  - [x] 9.5 Write property test for tool call argument accumulation
    - **Property 17: Tool Call Argument Accumulation**
    - **Validates: Requirements 5.6**
    - Test that any sequence of tool call argument chunks accumulates correctly
    - _Requirements: 5.6_

  - [x] 9.6 Write property test for multiple tool call handling
    - **Property 28: Multiple Tool Call Handling**
    - **Validates: Requirements 8.6**
    - Test that any stream with multiple tool calls maintains separate state per index
    - _Requirements: 8.6_

  - [x] 9.7 Write property test for streaming usage update
    - **Property 29: Streaming Usage Update**
    - **Validates: Requirements 9.3**
    - Test that any ChatCompletionChunk with usage updates the usage field
    - _Requirements: 9.3_

  - [x] 9.8 Write property test for streaming model extraction
    - **Property 34: Streaming Model Extraction**
    - **Validates: Requirements 12.3, 12.4**
    - Test that MessageStart uses model from first chunk or requested model
    - _Requirements: 12.3, 12.4_

- [x] 10. Add property-based tests for response parsing
  - [x] 10.1 Write property test for non-streaming response parsing
    - **Property 18: Non-Streaming Response Parsing**
    - **Validates: Requirements 6.1**
    - Test that any ChatCompletionResponse is parsed into MessageResponse correctly
    - _Requirements: 6.1_

  - [x] 10.2 Write property test for text content extraction
    - **Property 19: Text Content Extraction**
    - **Validates: Requirements 6.2**
    - Test that any response with content includes OutputContentBlock::Text
    - _Requirements: 6.2_

  - [x] 10.3 Write property test for tool call extraction
    - **Property 20: Tool Call Extraction**
    - **Validates: Requirements 6.3, 6.4**
    - Test that any response with tool_calls includes OutputContentBlock::ToolUse
    - _Requirements: 6.3, 6.4_

  - [x] 10.4 Write property test for usage statistics extraction
    - **Property 21: Usage Statistics Extraction**
    - **Validates: Requirements 6.6, 9.1, 9.2, 9.4**
    - Test that any response with usage maps prompt_tokens and completion_tokens correctly
    - _Requirements: 6.6, 9.1, 9.2, 9.4_

  - [x] 10.5 Write property test for model field handling
    - **Property 33: Model Field Handling**
    - **Validates: Requirements 12.1, 12.2**
    - Test that response uses model field if present, otherwise requested model
    - _Requirements: 12.1, 12.2_

- [x] 11. Add property-based tests for error handling
  - [x] 11.1 Write property test for retryable status code handling
    - **Property 22: Retryable Status Code Handling**
    - **Validates: Requirements 7.1, 7.2**
    - Test that any retryable status code triggers retry up to 3 total attempts
    - _Requirements: 7.1, 7.2_

  - [x] 11.2 Write property test for exponential backoff timing
    - **Property 23: Exponential Backoff Timing**
    - **Validates: Requirements 7.3**
    - Test that retry delays follow exponential backoff (200ms, 400ms, capped at 2s)
    - _Requirements: 7.3_

  - [x] 11.3 Write property test for retry exhaustion error
    - **Property 24: Retry Exhaustion Error**
    - **Validates: Requirements 7.4**
    - Test that any request failing after all retries returns RetriesExhausted
    - _Requirements: 7.4_

  - [x] 11.4 Write property test for non-retryable error immediate return
    - **Property 25: Non-Retryable Error Immediate Return**
    - **Validates: Requirements 7.5**
    - Test that any non-retryable status code returns immediately without retry
    - _Requirements: 7.5_

  - [x] 11.5 Write property test for error response parsing
    - **Property 26: Error Response Parsing**
    - **Validates: Requirements 7.6**
    - Test that any API error response extracts error_type and message
    - _Requirements: 7.6_

- [x] 12. Add property-based tests for request ID and normalization
  - [x] 12.1 Write property test for request ID header extraction
    - **Property 31: Request ID Header Extraction**
    - **Validates: Requirements 11.1, 11.2, 11.4**
    - Test that request-id or x-request-id headers are extracted correctly
    - _Requirements: 11.1, 11.2, 11.4_

  - [x] 12.2 Write property test for request ID stream exposure
    - **Property 32: Request ID Stream Exposure**
    - **Validates: Requirements 11.3**
    - Test that MessageStream.request_id() returns extracted request ID
    - _Requirements: 11.3_

  - [x] 12.3 Write property test for finish reason passthrough
    - **Property 30: Finish Reason Passthrough**
    - **Validates: Requirements 10.3**
    - Test that any finish_reason other than "stop" or "tool_calls" passes through unchanged
    - _Requirements: 10.3_

- [x] 13. Add integration tests with mock server
  - [x] 13.1 Create test file `crates/api/tests/gemini_integration.rs`
    - Set up wiremock MockServer for integration tests
    - _Requirements: All_

  - [x] 13.2 Write integration test for text response
    - Test complete request/response cycle with text content
    - Verify request format, response parsing, and usage statistics
    - _Requirements: 1.1, 3.1, 4.1, 6.1, 6.2, 9.1_

  - [x] 13.3 Write integration test for streaming text
    - Test streaming cycle with text deltas
    - Verify SSE parsing and event emission
    - _Requirements: 5.1, 5.2, 5.4_

  - [x] 13.4 Write integration test for tool calls
    - Test tool call request and response
    - Verify tool definition translation and tool call extraction
    - _Requirements: 4.5, 6.3, 8.1, 8.2_

  - [x] 13.5 Write integration test for streaming tool calls
    - Test streaming tool calls with argument accumulation
    - Verify tool call event sequence
    - _Requirements: 5.3, 5.6, 8.3, 8.4, 8.5_

  - [x] 13.6 Write integration test for error handling
    - Test 401 Unauthorized response
    - Test 429 Rate Limit with retry
    - Test 500 Internal Server Error with retry
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.6_

  - [x] 13.7 Write integration test for missing credentials
    - Test that missing GOOGLE_API_KEY returns descriptive error
    - _Requirements: 1.2_

- [x] 14. Update documentation
  - [x] 14.1 Update README.md
    - Add Gemini models to supported providers section
    - Add GOOGLE_API_KEY to configuration section
    - Add gemini-flash, gemini-pro, gemini-exp to model aliases table
    - _Requirements: 2.1, 2.2, 2.3_

- [x] 15. Final checkpoint - Ensure all tests pass
  - Run `cargo test --package api` to verify all tests pass
  - Run `PROPTEST_CASES=1000 cargo test --package api --test gemini_properties` for extended property testing
  - Ensure all tests pass, ask the user if questions arise

## Notes

- Tasks marked with `*` are optional and can be skipped for faster MVP
- Each task references specific requirements for traceability
- Property-based tests validate universal correctness properties
- Unit tests validate specific examples and edge cases
- Integration tests validate end-to-end behavior with mock server
- The implementation leverages existing OpenAiCompatClient infrastructure
- Minimal code changes required - primarily MODEL_REGISTRY updates and comprehensive testing
