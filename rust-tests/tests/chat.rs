mod common;

use common::{base_url, client, first_model, server_up};
use serde_json::json;

fn prompt() -> serde_json::Value {
    json!({"role": "user", "content": "Reply with exactly one word: hi"})
}

#[test]
fn chat_completion_non_stream() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let body = json!({"model": first_model(), "max_tokens": 512, "messages": [prompt()]});
    let v: serde_json::Value = client()
        .post(format!("{}/v1/chat/completions", base_url()))
        .json(&body)
        .send()
        .expect("POST /v1/chat/completions")
        .error_for_status()
        .expect("chat status")
        .json()
        .expect("chat json");
    let choice = &v["choices"][0];
    assert!(
        choice["finish_reason"].is_string(),
        "finish_reason is set: {v}"
    );
    assert!(
        choice["message"]["content"].as_str().is_some_and(|c| !c.trim().is_empty()),
        "content is non-empty (finish_reason={}): {v}",
        choice["finish_reason"]
    );
    assert!(v["usage"]["prompt_tokens"].as_u64().is_some(), "usage.prompt_tokens");
    assert!(v["usage"]["completion_tokens"].as_u64().is_some(), "usage.completion_tokens");
}

#[test]
fn chat_completion_stream() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let body = json!({"model": first_model(), "max_tokens": 512, "stream": true, "messages": [prompt()]});
    let text = client()
        .post(format!("{}/v1/chat/completions", base_url()))
        .json(&body)
        .send()
        .expect("POST /v1/chat/completions stream")
        .error_for_status()
        .expect("chat stream status")
        .text()
        .expect("chat stream body");
    let chunks = text.lines().filter(|l| l.starts_with("data:")).count();
    assert!(chunks >= 2, "expected SSE chunks, got {chunks}; head: {}", head(&text));
    assert!(text.contains("[DONE]"), "stream ends with [DONE]; head: {}", head(&text));
}

fn head(text: &str) -> String {
    text.chars().take(200).collect()
}
