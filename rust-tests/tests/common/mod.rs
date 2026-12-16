//! Helpers for the black-box API tests.
//!
//! Every test targets the live server (default `http://127.0.0.1:8080`, override with
//! `BASALT_BASE_URL`). When the server is unreachable the tests skip with a warning:
//! they verify the running service, not its absence.

use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(300);

pub fn base_url() -> String {
    std::env::var("BASALT_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string())
}

pub fn client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(TIMEOUT)
        .build()
        .expect("build http client")
}

pub fn server_up() -> bool {
    client()
        .get(format!("{}/health", base_url()))
        .send()
        .map(|r| r.status().is_success())
        .unwrap_or(false)
}

#[allow(dead_code)]
pub fn first_model() -> String {
    let body: serde_json::Value = client()
        .get(format!("{}/v1/models", base_url()))
        .send()
        .expect("GET /v1/models")
        .error_for_status()
        .expect("GET /v1/models status")
        .json()
        .expect("GET /v1/models json");
    body["data"][0]["id"]
        .as_str()
        .expect("first model id")
        .to_string()
}
