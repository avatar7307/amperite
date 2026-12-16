mod common;

use common::{base_url, client, server_up};

#[test]
fn health_reports_ok() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let body: serde_json::Value = client()
        .get(format!("{}/health", base_url()))
        .send()
        .expect("GET /health")
        .error_for_status()
        .expect("GET /health status")
        .json()
        .expect("health json");
    assert_eq!(body["status"], "ok");
    assert_eq!(body["service"], "basalt");
    assert_eq!(body["loaded"], true);
    assert!(
        body["model"].as_str().is_some_and(|m| !m.is_empty()),
        "health names the served model: {body}"
    );
    assert!(body["max_context"].as_u64().is_some(), "health carries max_context");
}

#[test]
fn v1_status_lists_models() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let body: serde_json::Value = client()
        .get(format!("{}/v1/status", base_url()))
        .send()
        .expect("GET /v1/status")
        .error_for_status()
        .expect("GET /v1/status status")
        .json()
        .expect("status json");
    assert!(body.is_object());
    assert!(body["models"].is_array(), "v1/status carries the model list: {body}");
}
