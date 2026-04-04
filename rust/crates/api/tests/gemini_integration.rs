//! Integration tests for Gemini API with mock server
//!
//! This test suite validates end-to-end behavior of the Gemini API integration
//! using a custom mock HTTP server. Each test simulates realistic request/response
//! cycles to verify the complete integration works correctly.
//!
//! **Validates: All Requirements**

use std::collections::HashMap;
use std::sync::Arc;

use api::{
    ContentBlockDelta, ContentBlockDeltaEvent, ContentBlockStartEvent, ContentBlockStopEvent,
    InputContentBlock, InputMessage, MessageRequest, OpenAiCompatClient, OpenAiCompatConfig,
    OutputContentBlock, StreamEvent, ToolChoice, ToolDefinition,
};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

// ============================================================================
// Mock Server Infrastructure
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
struct CapturedRequest {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: String,
}

struct TestServer {
    base_url: String,
    join_handle: tokio::task::JoinHandle<()>,
}

impl TestServer {
    fn base_url(&self) -> String {
        self.base_url.clone()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.join_handle.abort();
    }
}

async fn spawn_mock_server(
    state: Arc<Mutex<Vec<CapturedRequest>>>,
    responses: Vec<String>,
) -> TestServer {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener should bind");
    let address = listener.local_addr().expect("listener addr");
    let join_handle = tokio::spawn(async move {
        for response in responses {
            let (mut socket, _) = listener.accept().await.expect("accept");
            let mut buffer = Vec::new();
            let mut header_end = None;
            loop {
                let mut chunk = [0_u8; 1024];
                let read = socket.read(&mut chunk).await.expect("read request");
                if read == 0 {
                    break;
                }
                buffer.extend_from_slice(&chunk[..read]);
                if let Some(position) = find_header_end(&buffer) {
                    header_end = Some(position);
                    break;
                }
            }

            let header_end = header_end.expect("headers should exist");
            let (header_bytes, remaining) = buffer.split_at(header_end);
            let header_text = String::from_utf8(header_bytes.to_vec()).expect("utf8 headers");
            let mut lines = header_text.split("\r\n");
            let request_line = lines.next().expect("request line");
            let mut parts = request_line.split_whitespace();
            let method = parts.next().expect("method").to_string();
            let path = parts.next().expect("path").to_string();
            let mut headers = HashMap::new();
            let mut content_length = 0_usize;
            for line in lines {
                if line.is_empty() {
                    continue;
                }
                let (name, value) = line.split_once(':').expect("header");
                let value = value.trim().to_string();
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = value.parse().expect("content length");
                }
                headers.insert(name.to_ascii_lowercase(), value);
            }

            let mut body = remaining[4..].to_vec();
            while body.len() < content_length {
                let mut chunk = vec![0_u8; content_length - body.len()];
                let read = socket.read(&mut chunk).await.expect("read body");
                if read == 0 {
                    break;
                }
                body.extend_from_slice(&chunk[..read]);
            }

            state.lock().await.push(CapturedRequest {
                method,
                path,
                headers,
                body: String::from_utf8(body).expect("utf8 body"),
            });

            socket
                .write_all(response.as_bytes())
                .await
                .expect("write response");
        }
    });

    TestServer {
        base_url: format!("http://{address}"),
        join_handle,
    }
}

fn find_header_end(bytes: &[u8]) -> Option<usize> {
    bytes.windows(4).position(|window| window == b"\r\n\r\n")
}

fn mock_http_response(status: &str, content_type: &str, body: &str) -> String {
    mock_http_response_with_headers(status, content_type, body, &[])
}

fn mock_http_response_with_headers(
    status: &str,
    content_type: &str,
    body: &str,
    headers: &[(&str, &str)],
) -> String {
    let mut extra_headers = String::new();
    for (name, value) in headers {
        use std::fmt::Write as _;
        write!(&mut extra_headers, "{name}: {value}\r\n").expect("header write");
    }
    format!(
        "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\n{extra_headers}content-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
}

// ============================================================================
// Integration Tests
// ============================================================================

/// Test 13.2: Integration test for text response
/// **Validates: Requirements 1.1, 3.1, 4.1, 6.1, 6.2, 9.1**
#[tokio::test]
async fn test_gemini_text_response() {
    let state = Arc::new(Mutex::new(Vec::<CapturedRequest>::new()));
    let body = json!({
        "id": "chatcmpl-gemini-text",
        "object": "chat.completion",
        "model": "gemini-3-flash-preview",
        "choices": [{
            "message": {
                "role": "assistant",
                "content": "Hello from Gemini!"
            },
            "finish_reason": "stop"
        }],
        "usage": {
            "prompt_tokens": 15,
            "completion_tokens": 8,
            "total_tokens": 23
        }
    });

    let server = spawn_mock_server(
        state.clone(),
        vec![mock_http_response(
            "200 OK",
            "application/json",
            &body.to_string(),
        )],
    )
    .await;

    let client = OpenAiCompatClient::new("test-gemini-key", OpenAiCompatConfig::google())
        .with_base_url(server.base_url());

    let request = MessageRequest {
        model: "gemini-3-flash-preview".to_string(),
        max_tokens: 1024,
        messages: vec![InputMessage {
            role: "user".to_string(),
            content: vec![InputContentBlock::Text {
                text: "Say hello".to_string(),
            }],
        }],
        system: Some("You are a helpful assistant".to_string()),
        tools: None,
        tool_choice: None,
        stream: false,
    };

    let response = client
        .send_message(&request)
        .await
        .expect("request should succeed");

    // Verify response parsing
    assert_eq!(response.id, "chatcmpl-gemini-text");
    assert_eq!(response.model, "gemini-3-flash-preview");
    assert_eq!(response.stop_reason, Some("end_turn".to_string())); // "stop" normalized to "end_turn"
    assert_eq!(
        response.content,
        vec![OutputContentBlock::Text {
            text: "Hello from Gemini!".to_string(),
        }]
    );

    // Verify usage statistics
    assert_eq!(response.usage.input_tokens, 15);
    assert_eq!(response.usage.output_tokens, 8);
    assert_eq!(response.total_tokens(), 23);

    // Verify request format
    let captured = state.lock().await;
    let captured_request = captured.first().expect("server should capture request");
    assert_eq!(captured_request.method, "POST");
    assert_eq!(captured_request.path, "/chat/completions");
    assert_eq!(
        captured_request.headers.get("authorization"),
        Some(&"Bearer test-gemini-key".to_string())
    );
    assert_eq!(
        captured_request.headers.get("content-type"),
        Some(&"application/json".to_string())
    );

    let body: serde_json::Value =
        serde_json::from_str(&captured_request.body).expect("body should be json");
    assert_eq!(body["model"], "gemini-3-flash-preview");
    assert_eq!(body["max_tokens"], 1024);
    assert_eq!(body["stream"], false);
    assert!(body["messages"].is_array());
}

/// Test 13.3: Integration test for streaming text
/// **Validates: Requirements 5.1, 5.2, 5.4**
#[tokio::test]
async fn test_gemini_streaming_text() {
    let state = Arc::new(Mutex::new(Vec::<CapturedRequest>::new()));
    let sse = concat!(
        "data: {\"id\":\"chatcmpl-stream\",\"object\":\"chat.completion.chunk\",\"model\":\"gemini-3-flash-preview\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"Hello\"}}]}\n\n",
        "data: {\"id\":\"chatcmpl-stream\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\" from\"}}]}\n\n",
        "data: {\"id\":\"chatcmpl-stream\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\" Gemini!\"}}]}\n\n",
        "data: {\"id\":\"chatcmpl-stream\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":5}}\n\n",
        "data: [DONE]\n\n"
    );

    let server = spawn_mock_server(
        state.clone(),
        vec![mock_http_response_with_headers(
            "200 OK",
            "text/event-stream",
            sse,
            &[("request-id", "req_gemini_stream_123")],
        )],
    )
    .await;

    let client = OpenAiCompatClient::new("test-gemini-key", OpenAiCompatConfig::google())
        .with_base_url(server.base_url());

    let request = MessageRequest {
        model: "gemini-3-flash-preview".to_string(),
        max_tokens: 1024,
        messages: vec![InputMessage {
            role: "user".to_string(),
            content: vec![InputContentBlock::Text {
                text: "Say hello".to_string(),
            }],
        }],
        system: None,
        tools: None,
        tool_choice: None,
        stream: true,
    };

    let mut stream = client
        .stream_message(&request)
        .await
        .expect("stream should start");

    // Verify request ID
    assert_eq!(stream.request_id(), Some("req_gemini_stream_123"));

    // Collect all events
    let mut events = Vec::new();
    while let Some(event) = stream.next_event().await.expect("event should parse") {
        events.push(event);
    }

    // Verify event sequence
    assert!(matches!(events[0], StreamEvent::MessageStart(_)));
    assert!(matches!(
        events[1],
        StreamEvent::ContentBlockStart(ContentBlockStartEvent {
            content_block: OutputContentBlock::Text { .. },
            ..
        })
    ));
    assert!(matches!(
        events[2],
        StreamEvent::ContentBlockDelta(ContentBlockDeltaEvent {
            delta: ContentBlockDelta::TextDelta { .. },
            ..
        })
    ));
    assert!(matches!(
        events[3],
        StreamEvent::ContentBlockDelta(ContentBlockDeltaEvent {
            delta: ContentBlockDelta::TextDelta { .. },
            ..
        })
    ));
    assert!(matches!(
        events[4],
        StreamEvent::ContentBlockDelta(ContentBlockDeltaEvent {
            delta: ContentBlockDelta::TextDelta { .. },
            ..
        })
    ));
    assert!(matches!(events[5], StreamEvent::ContentBlockStop(_)));
    assert!(matches!(events[6], StreamEvent::MessageDelta(_)));
    assert!(matches!(events[7], StreamEvent::MessageStop(_)));

    // Verify request format
    let captured = state.lock().await;
    let captured_request = captured.first().expect("server should capture request");
    let body: serde_json::Value =
        serde_json::from_str(&captured_request.body).expect("body should be json");
    assert_eq!(body["stream"], true);
}

/// Test 13.4: Integration test for tool calls
/// **Validates: Requirements 4.5, 6.3, 8.1, 8.2**
#[tokio::test]
async fn test_gemini_tool_calls() {
    let state = Arc::new(Mutex::new(Vec::<CapturedRequest>::new()));
    let body = json!({
        "id": "chatcmpl-gemini-tools",
        "object": "chat.completion",
        "model": "gemini-3-flash-preview",
        "choices": [{
            "message": {
                "role": "assistant",
                "content": "",
                "tool_calls": [{
                    "id": "call_abc123",
                    "type": "function",
                    "function": {
                        "name": "get_weather",
                        "arguments": "{\"city\":\"Paris\",\"units\":\"celsius\"}"
                    }
                }]
            },
            "finish_reason": "tool_calls"
        }],
        "usage": {
            "prompt_tokens": 50,
            "completion_tokens": 20
        }
    });

    let server = spawn_mock_server(
        state.clone(),
        vec![mock_http_response(
            "200 OK",
            "application/json",
            &body.to_string(),
        )],
    )
    .await;

    let client = OpenAiCompatClient::new("test-gemini-key", OpenAiCompatConfig::google())
        .with_base_url(server.base_url());

    let request = MessageRequest {
        model: "gemini-3-flash-preview".to_string(),
        max_tokens: 1024,
        messages: vec![InputMessage {
            role: "user".to_string(),
            content: vec![InputContentBlock::Text {
                text: "What's the weather in Paris?".to_string(),
            }],
        }],
        system: None,
        tools: Some(vec![ToolDefinition {
            name: "get_weather".to_string(),
            description: Some("Get the current weather for a city".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "city": {"type": "string"},
                    "units": {"type": "string", "enum": ["celsius", "fahrenheit"]}
                },
                "required": ["city"]
            }),
        }]),
        tool_choice: Some(ToolChoice::Auto),
        stream: false,
    };

    let response = client
        .send_message(&request)
        .await
        .expect("request should succeed");

    // Verify response parsing
    assert_eq!(response.stop_reason, Some("tool_use".to_string())); // "tool_calls" normalized to "tool_use"
    assert_eq!(response.content.len(), 1);

    match &response.content[0] {
        OutputContentBlock::ToolUse { id, name, input } => {
            assert_eq!(id, "call_abc123");
            assert_eq!(name, "get_weather");
            assert_eq!(input["city"], "Paris");
            assert_eq!(input["units"], "celsius");
        }
        _ => panic!("Expected ToolUse content block"),
    }

    // Verify request format
    let captured = state.lock().await;
    let captured_request = captured.first().expect("server should capture request");
    let body: serde_json::Value =
        serde_json::from_str(&captured_request.body).expect("body should be json");

    // Verify tools are included
    assert!(body["tools"].is_array());
    assert_eq!(body["tools"][0]["type"], "function");
    assert_eq!(body["tools"][0]["function"]["name"], "get_weather");

    // Verify tool_choice
    assert_eq!(body["tool_choice"], "auto");
}

/// Test 13.5: Integration test for streaming tool calls
/// **Validates: Requirements 5.3, 5.6, 8.3, 8.4, 8.5**
#[tokio::test]
async fn test_gemini_streaming_tool_calls() {
    let state = Arc::new(Mutex::new(Vec::<CapturedRequest>::new()));
    let sse = concat!(
        "data: {\"id\":\"chatcmpl-stream-tool\",\"object\":\"chat.completion.chunk\",\"model\":\"gemini-3-flash-preview\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"tool_calls\":[{\"index\":0,\"id\":\"call_xyz789\",\"type\":\"function\",\"function\":{\"name\":\"bash\",\"arguments\":\"\"}}]}}]}\n\n",
        "data: {\"id\":\"chatcmpl-stream-tool\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"{\\\"command\\\":\"}}]}}]}\n\n",
        "data: {\"id\":\"chatcmpl-stream-tool\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"ls -la\\\"\"}}]}}]}\n\n",
        "data: {\"id\":\"chatcmpl-stream-tool\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"}\"}}]}}]}\n\n",
        "data: {\"id\":\"chatcmpl-stream-tool\",\"object\":\"chat.completion.chunk\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"tool_calls\"}],\"usage\":{\"prompt_tokens\":25,\"completion_tokens\":15}}\n\n",
        "data: [DONE]\n\n"
    );

    let server = spawn_mock_server(
        state.clone(),
        vec![mock_http_response(
            "200 OK",
            "text/event-stream",
            sse,
        )],
    )
    .await;

    let client = OpenAiCompatClient::new("test-gemini-key", OpenAiCompatConfig::google())
        .with_base_url(server.base_url());

    let request = MessageRequest {
        model: "gemini-3-flash-preview".to_string(),
        max_tokens: 1024,
        messages: vec![InputMessage {
            role: "user".to_string(),
            content: vec![InputContentBlock::Text {
                text: "List files".to_string(),
            }],
        }],
        system: None,
        tools: Some(vec![ToolDefinition {
            name: "bash".to_string(),
            description: Some("Execute bash command".to_string()),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "command": {"type": "string"}
                },
                "required": ["command"]
            }),
        }]),
        tool_choice: Some(ToolChoice::Auto),
        stream: true,
    };

    let mut stream = client
        .stream_message(&request)
        .await
        .expect("stream should start");

    // Collect all events
    let mut events = Vec::new();
    while let Some(event) = stream.next_event().await.expect("event should parse") {
        events.push(event);
    }

    // Verify event sequence for tool calls
    assert!(matches!(events[0], StreamEvent::MessageStart(_)));
    
    // ContentBlockStart for tool call
    assert!(matches!(
        events[1],
        StreamEvent::ContentBlockStart(ContentBlockStartEvent {
            content_block: OutputContentBlock::ToolUse { .. },
            ..
        })
    ));

    // Verify tool name and ID in ContentBlockStart
    if let StreamEvent::ContentBlockStart(ContentBlockStartEvent {
        content_block: OutputContentBlock::ToolUse { id, name, .. },
        ..
    }) = &events[1]
    {
        assert_eq!(id, "call_xyz789");
        assert_eq!(name, "bash");
    }

    // ContentBlockDelta events with InputJsonDelta
    assert!(matches!(
        events[2],
        StreamEvent::ContentBlockDelta(ContentBlockDeltaEvent {
            delta: ContentBlockDelta::InputJsonDelta { .. },
            ..
        })
    ));

    // ContentBlockStop for tool call
    let stop_event_index = events.iter().position(|e| matches!(e, StreamEvent::ContentBlockStop(_)));
    assert!(stop_event_index.is_some());

    // MessageDelta with stop_reason
    let delta_event = events.iter().find(|e| matches!(e, StreamEvent::MessageDelta(_)));
    assert!(delta_event.is_some());

    // MessageStop
    assert!(matches!(events.last(), Some(StreamEvent::MessageStop(_))));
}

/// Test 13.6: Integration test for error handling
/// **Validates: Requirements 7.1, 7.2, 7.3, 7.4, 7.6**
#[tokio::test]
async fn test_gemini_error_handling() {
    // Test 401 Unauthorized
    {
        let state = Arc::new(Mutex::new(Vec::<CapturedRequest>::new()));
        let error_body = json!({
            "error": {
                "type": "invalid_request_error",
                "message": "Invalid API key"
            }
        });

        let server = spawn_mock_server(
            state.clone(),
            vec![mock_http_response(
                "401 Unauthorized",
                "application/json",
                &error_body.to_string(),
            )],
        )
        .await;

        let client = OpenAiCompatClient::new("invalid-key", OpenAiCompatConfig::google())
            .with_base_url(server.base_url());

        let request = MessageRequest {
            model: "gemini-3-flash-preview".to_string(),
            max_tokens: 100,
            messages: vec![InputMessage {
                role: "user".to_string(),
                content: vec![InputContentBlock::Text {
                    text: "test".to_string(),
                }],
            }],
            system: None,
            tools: None,
            tool_choice: None,
            stream: false,
        };

        let result = client.send_message(&request).await;
        assert!(result.is_err());
        
        if let Err(api::ApiError::Api { status, .. }) = result {
            assert_eq!(status, reqwest::StatusCode::UNAUTHORIZED);
        } else {
            panic!("Expected Api error");
        }
    }

    // Test 429 Rate Limit with retry
    {
        let state = Arc::new(Mutex::new(Vec::<CapturedRequest>::new()));
        let error_body = json!({
            "error": {
                "type": "rate_limit_error",
                "message": "Rate limit exceeded"
            }
        });
        let success_body = json!({
            "id": "chatcmpl-retry",
            "object": "chat.completion",
            "model": "gemini-3-flash-preview",
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": "Success after retry"
                },
                "finish_reason": "stop"
            }],
            "usage": {
                "prompt_tokens": 5,
                "completion_tokens": 3
            }
        });

        let server = spawn_mock_server(
            state.clone(),
            vec![
                mock_http_response(
                    "429 Too Many Requests",
                    "application/json",
                    &error_body.to_string(),
                ),
                mock_http_response(
                    "200 OK",
                    "application/json",
                    &success_body.to_string(),
                ),
            ],
        )
        .await;

        let client = OpenAiCompatClient::new("test-key", OpenAiCompatConfig::google())
            .with_base_url(server.base_url());

        let request = MessageRequest {
            model: "gemini-3-flash-preview".to_string(),
            max_tokens: 100,
            messages: vec![InputMessage {
                role: "user".to_string(),
                content: vec![InputContentBlock::Text {
                    text: "test".to_string(),
                }],
            }],
            system: None,
            tools: None,
            tool_choice: None,
            stream: false,
        };

        let result = client.send_message(&request).await;
        assert!(result.is_ok());

        // Verify that 2 requests were made (initial + 1 retry)
        let captured = state.lock().await;
        assert_eq!(captured.len(), 2);
    }

    // Test 500 Internal Server Error with retry exhaustion
    {
        let state = Arc::new(Mutex::new(Vec::<CapturedRequest>::new()));
        let error_body = json!({
            "error": {
                "type": "server_error",
                "message": "Internal server error"
            }
        });

        let server = spawn_mock_server(
            state.clone(),
            vec![
                mock_http_response(
                    "500 Internal Server Error",
                    "application/json",
                    &error_body.to_string(),
                ),
                mock_http_response(
                    "500 Internal Server Error",
                    "application/json",
                    &error_body.to_string(),
                ),
                mock_http_response(
                    "500 Internal Server Error",
                    "application/json",
                    &error_body.to_string(),
                ),
            ],
        )
        .await;

        let client = OpenAiCompatClient::new("test-key", OpenAiCompatConfig::google())
            .with_base_url(server.base_url());

        let request = MessageRequest {
            model: "gemini-3-flash-preview".to_string(),
            max_tokens: 100,
            messages: vec![InputMessage {
                role: "user".to_string(),
                content: vec![InputContentBlock::Text {
                    text: "test".to_string(),
                }],
            }],
            system: None,
            tools: None,
            tool_choice: None,
            stream: false,
        };

        let result = client.send_message(&request).await;
        assert!(result.is_err());

        if let Err(api::ApiError::RetriesExhausted { attempts, .. }) = result {
            assert_eq!(attempts, 3); // Initial + 2 retries
        } else {
            panic!("Expected RetriesExhausted error");
        }

        // Verify that 3 requests were made
        let captured = state.lock().await;
        assert_eq!(captured.len(), 3);
    }
}

/// Test 13.7: Integration test for missing credentials
/// **Validates: Requirements 1.2**
#[test]
fn test_gemini_missing_credentials() {
    // Ensure GOOGLE_API_KEY is not set
    temp_env::with_var_unset("GOOGLE_API_KEY", || {
        // Attempt to create a ProviderClient with a Gemini model
        let result = api::ProviderClient::from_model("gemini-flash");

        // Verify that it returns a MissingCredentials error
        match result {
            Err(api::ApiError::MissingCredentials { provider, env_vars }) => {
                assert_eq!(provider, "Google");
                assert!(env_vars.contains(&"GOOGLE_API_KEY"));
            }
            Err(other) => panic!("Expected MissingCredentials error, got: {:?}", other),
            Ok(_) => panic!("Expected error but client creation succeeded"),
        }
    });
}
