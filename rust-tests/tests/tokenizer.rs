mod common;

use common::{base_url, client, server_up};
use serde_json::json;

#[test]
fn tokenize_detokenize_roundtrip() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let text = "hello world";
    let tok: serde_json::Value = client()
        .post(format!("{}/tokenize", base_url()))
        .json(&json!({"content": text}))
        .send()
        .expect("POST /tokenize")
        .error_for_status()
        .expect("tokenize status")
        .json()
        .expect("tokenize json");
    let tokens = tok["tokens"].as_array().expect("tokens array");
    assert!(!tokens.is_empty(), "tokenize returns ids: {tok}");
    let detok: serde_json::Value = client()
        .post(format!("{}/detokenize", base_url()))
        .json(&json!({"tokens": tokens}))
        .send()
        .expect("POST /detokenize")
        .error_for_status()
        .expect("detokenize status")
        .json()
        .expect("detokenize json");
    let back = detok["content"].as_str().expect("detokenized content");
    assert!(
        back.contains("hello") && back.contains("world"),
        "roundtrip keeps the words: {text:?} -> {back:?}"
    );
}

#[test]
fn apply_template_renders() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let v: serde_json::Value = client()
        .post(format!("{}/apply-template", base_url()))
        .json(&json!({"messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .expect("POST /apply-template")
        .error_for_status()
        .expect("apply-template status")
        .json()
        .expect("apply-template json");
    assert!(
        v["prompt"].as_str().is_some_and(|p| !p.is_empty()),
        "the template renders a prompt: {v}"
    );
}
