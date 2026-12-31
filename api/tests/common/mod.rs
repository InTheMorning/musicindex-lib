use musicindex_api::{ListEffect, ListState};
use serde_json::{Value, json};
pub fn effect(value: &ListEffect) -> Value {
    match value {
        ListEffect::Send { request, url, body } => {
            let mut value = json!({"type":"send","request":request,"url":url});
            if let Some(body) = body {
                value["body"] = serde_json::from_str(body).expect("JSON body");
            }
            value
        }
        ListEffect::WakeAt { at_ms } => json!({"type":"wake_at","at_ms":at_ms}),
    }
}
pub fn state(value: &ListState) -> Value {
    match value {
        ListState::Idle => "idle".into(),
        ListState::Loading => "loading".into(),
        ListState::Paused { until_ms } => json!(format!("paused:{until_ms}")),
        ListState::Failed { text, failure } => {
            json!({"type":"failed","text":text,"failure":failure_name(*failure)})
        }
    }
}
pub fn failure_name(failure: musicindex_api::ReadFailure) -> &'static str {
    match failure {
        musicindex_api::ReadFailure::Transport => "transport",
        musicindex_api::ReadFailure::Answer => "answer",
    }
}
pub fn body(value: &Value) -> Vec<u8> {
    value.get("body").map_or_else(
        || {
            value["body_text"]
                .as_str()
                .unwrap_or_default()
                .as_bytes()
                .to_vec()
        },
        |body| body.to_string().into_bytes(),
    )
}
pub fn document(name: &str) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(format!(
            "{}/cases/{name}-cases.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("case file"),
    )
    .expect("JSON")
}
