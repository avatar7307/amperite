mod common;

use common::{base_url, client, first_model, server_up};

#[test]
fn models_list_shape() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let body: serde_json::Value = client()
        .get(format!("{}/v1/models", base_url()))
        .send()
        .expect("GET /v1/models")
        .error_for_status()
        .expect("GET /v1/models status")
        .json()
        .expect("models json");
    assert_eq!(body["object"], "list");
    let data = body["data"].as_array().expect("data array");
    assert!(!data.is_empty(), "at least one served model");
    for m in data {
        assert!(
            m["id"].as_str().is_some_and(|s| !s.is_empty()),
            "every entry names its id: {m}"
        );
    }
    assert_eq!(
        body["models"].as_array().map(|a| a.len()),
        Some(data.len()),
        "\"models\" mirrors \"data\" for newer clients"
    );
}

#[test]
fn one_model_by_id() {
    if !server_up() {
        eprintln!("skip: no live server at {}", base_url());
        return;
    }
    let id = first_model();
    let status = client()
        .get(format!("{}/v1/models/{id}", base_url()))
        .send()
        .expect("GET /v1/models/{id}")
        .status();
    assert!(status.is_success(), "GET /v1/models/{id} -> {status}");
}
