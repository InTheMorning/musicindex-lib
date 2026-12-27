//! Checks the shared registration and message cases for musicindex ADR 0172.

use musicindex_api::{
    DeviceAddress, PushMessage, PushMethod, PushPlatform, PushRegistration, PushRegistrationEffect,
    PushRegistrationEvent, PushRegistrationState, PushTarget, push_message,
};
use serde_json::{Value, json};

fn address(v: &Value) -> Option<DeviceAddress> {
    match v["type"].as_str() {
        Some("apns") => Some(DeviceAddress::Apns {
            token: string(v, "token"),
            sandbox: v["environment"] == "sandbox",
        }),
        Some("webpush") => Some(DeviceAddress::WebPush {
            endpoint: string(v, "endpoint"),
            p256dh: string(v, "p256dh"),
            auth: string(v, "auth"),
        }),
        None if v.is_null() => None,
        _ => panic!("Invalid case address."),
    }
}

fn string(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap().to_owned()
}

fn target(v: &Value) -> PushTarget {
    PushTarget {
        base: v["base"].as_str().map(str::to_owned),
        address: address(&v["address"]),
        feed_guids: serde_json::from_value(v["feed_guids"].clone()).unwrap(),
        feeds_known: v["feeds_known"].as_bool().unwrap(),
    }
}

fn event(v: &Value) -> PushRegistrationEvent {
    use PushRegistrationEvent as Event;
    let now_ms = v["now_ms"].as_u64().unwrap();
    let unix_secs = v["unix_secs"].as_i64().unwrap();
    let request = || v["request"].as_u64().unwrap();
    match v["type"].as_str().unwrap() {
        "start" => Event::Start {
            target: v.get("target").filter(|v| !v.is_null()).map(target),
            now_ms,
            unix_secs,
        },
        "clock" => Event::Clock { now_ms, unix_secs },
        "target" => Event::Target {
            target: target(&v["target"]),
            now_ms,
            unix_secs,
        },
        "code" => Event::Code {
            id: string(v, "id"),
            code: string(v, "code"),
            now_ms,
            unix_secs,
        },
        "response" => Event::Response {
            request: request(),
            status: u16::try_from(v["status"].as_u64().unwrap()).unwrap(),
            retry_after: v["retry_after"].as_str().map(str::to_owned),
            body: match &v["body"] {
                Value::Null => Vec::new(),
                Value::String(s) => s.as_bytes().to_vec(),
                body => serde_json::to_vec(body).unwrap(),
            },
            now_ms,
            unix_secs,
        },
        "network_failed" => Event::NetworkFailed {
            request: request(),
            now_ms,
            unix_secs,
        },
        _ => panic!("Invalid case event."),
    }
}

fn text_json(text: Option<String>) -> Value {
    text.map_or(Value::Null, |s| serde_json::from_str(&s).unwrap())
}

fn effect(value: PushRegistrationEffect) -> Value {
    match value {
        PushRegistrationEffect::Send {
            request,
            method,
            url,
            body,
            bearer,
        } => {
            let method = match method {
                PushMethod::Get => "GET",
                PushMethod::Post => "POST",
                PushMethod::Put => "PUT",
                PushMethod::Delete => "DELETE",
            };
            json!({"type":"send", "request":request, "method":method, "url":url, "body":text_json(body), "bearer":bearer})
        }
        PushRegistrationEffect::WakeAt { at_ms } => json!({"type":"wake_at", "at_ms":at_ms}),
        PushRegistrationEffect::Save { json } => json!({"type":"save", "json":text_json(json)}),
    }
}

fn view(model: &PushRegistration) -> Value {
    let v = model.view();
    let state = match v.state {
        PushRegistrationState::Off => "off",
        PushRegistrationState::NeedsAddress => "needs_address",
        PushRegistrationState::Waiting => "waiting",
        PushRegistrationState::On => "on",
        PushRegistrationState::Failed => "failed",
    };
    json!({"state":state, "node_has_push":v.node_has_push, "vapid_key":v.vapid_key, "max_feeds":v.max_feeds, "left_out":v.left_out})
}

fn message(value: Option<PushMessage>) -> Value {
    match value {
        None => Value::Null,
        Some(PushMessage::Code { id, code }) => json!({"type":"code", "id":id, "code":code}),
        Some(PushMessage::Live {
            feed_guid,
            live_item_guid,
            feed_title,
            live_item_title,
        }) => {
            json!({"type":"live", "feed_guid":feed_guid, "live_item_guid":live_item_guid, "feed_title":feed_title, "live_item_title":live_item_title})
        }
    }
}

fn cases() -> Value {
    serde_json::from_str(include_str!("../cases/push-registration-cases.json")).unwrap()
}

#[test]
fn registration_cases() {
    for item in cases()["cases"].as_array().unwrap() {
        let name = string(item, "name");
        let platform = match item["platform"]["type"].as_str().unwrap() {
            "apple" => PushPlatform::Apple {
                bundle_id: string(&item["platform"], "bundle_id"),
            },
            "android" => PushPlatform::Android,
            _ => panic!("Invalid case platform."),
        };
        let mut model = if item["stored"].is_null() {
            PushRegistration::new(platform)
        } else {
            let text = item["stored"]
                .as_str()
                .map_or_else(|| item["stored"].to_string(), str::to_owned);
            let read = PushRegistration::read(platform, &text);
            if item["read_error"] == true {
                assert!(read.is_err(), "{name}");
                continue;
            }
            read.unwrap()
        };
        for (index, step) in item["steps"].as_array().unwrap().iter().enumerate() {
            let effects: Vec<_> = model
                .update(event(&step["event"]))
                .into_iter()
                .map(effect)
                .collect();
            assert_eq!(json!(effects), step["effects"], "{name}, step {index}");
            if let Some(expected) = step.get("view") {
                assert_eq!(view(&model), *expected, "{name}, step {index}");
            }
        }
    }
}

#[test]
fn message_cases() {
    for item in cases()["messages"].as_array().unwrap() {
        assert_eq!(
            message(push_message(string(item, "text").as_bytes())),
            item["message"],
            "{}",
            string(item, "name"),
        );
    }
}

#[test]
fn debug_hides_private_registration_values() {
    let file = cases();
    let item = &file["cases"][0];
    let mut model = PushRegistration::new(PushPlatform::Android);
    let values = item["steps"].as_array().unwrap().iter().flat_map(|step| {
        let input = event(&step["event"]);
        let event_debug = format!("{input:?}");
        let effects = model.update(input);
        [event_debug, format!("{effects:?}"), format!("{model:?}")]
    });
    for output in values {
        for private in [
            "secret-1",
            "code-new",
            "push.example",
            "feed-1",
            "p256dh-demo",
            "auth-demo",
        ] {
            assert!(!output.contains(private), "Private value in Debug.");
        }
    }
    let apns = DeviceAddress::Apns {
        token: "token-private".to_owned(),
        sandbox: true,
    };
    let saved = PushRegistrationEffect::Save {
        json: Some("stored-private".to_owned()),
    };
    let msg = push_message(br#"{"type":"code","id":"id","code":"code-private"}"#);
    let output = format!("{apns:?} {saved:?} {msg:?}");
    assert!(!output.contains("-private"));
}
