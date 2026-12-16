mod common;

use common::{base_url, client, first_model, server_up};
use serde_json::json;

#[test]
fn messages_non_stream() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let body = json!({"model": first_model(), "max_tokens": 512,
                      "messages": [{"role": "user", "content": "Reply with exactly one word: hi"}]});
    let v: serde_json::Value = client()
        .post(format!("{}/v1/messages", base_url()))
        .json(&body)
        .send()
        .expect("POST /v1/messages")
        .error_for_status()
        .expect("messages status")
        .json()
        .expect("messages json");
    assert_eq!(v["type"], "message");
    let content = v["content"].as_array().expect("content array");
    let text: String = content
        .iter()
        .filter_map(|b| b["text"].as_str())
        .collect();
    assert!(!text.trim().is_empty(), "text block is non-empty: {v}");
    assert!(v["usage"]["input_tokens"].as_u64().is_some(), "usage.input_tokens");
    assert!(v["usage"]["output_tokens"].as_u64().is_some(), "usage.output_tokens");
}

#[test]
fn count_tokens() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let body = json!({"model": first_model(),
                      "messages": [{"role": "user", "content": "hello world"}]});
    let v: serde_json::Value = client()
        .post(format!("{}/v1/messages/count_tokens", base_url()))
        .json(&body)
        .send()
        .expect("POST /v1/messages/count_tokens")
        .error_for_status()
        .expect("count_tokens status")
        .json()
        .expect("count_tokens json");
    assert!(
        v["input_tokens"].as_u64().is_some_and(|n| n > 0),
        "input_tokens is a positive count: {v}"
    );
}
