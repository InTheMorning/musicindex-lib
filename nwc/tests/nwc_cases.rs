//! The NWC cases (musicindex ADR 0123 R-NWC-2). The sources are the Rainbrook tests at d3523b9,
//! and for the wallet summary and the wallet texts the Rainbrook files at xcode 933c95b.
use musicindex_language::Language;
use musicindex_nwc::{
    Cipher, Connection, MessageError, Response, TestFailure, TlvRecord, UriError, WalletInfo,
    WalletRequest, connected_text, keysend_warning, request_event, response, wallet_info,
    wallet_summary,
};
use nostr::event::{Event, Tag};
use nostr::key::SecretKey;
use nostr::nips::nip47::Nip47Ciphers;
use serde_json::{Value, json};
use std::{fs, path::Path};

/// The secret of the wallet key in the cases: the number 3.
const WALLET_SECRET: &str = "0000000000000000000000000000000000000000000000000000000000000003";

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().expect("text field")
}

fn uri_error(e: UriError) -> &'static str {
    match e {
        UriError::Scheme => "scheme",
        UriError::PublicKey => "public_key",
        UriError::Relay => "relay",
        UriError::Secret => "secret",
    }
}

fn message_error(e: MessageError) -> &'static str {
    match e {
        MessageError::InvalidEvent => "invalid_event",
        MessageError::UnsupportedEncryption => "unsupported_encryption",
        MessageError::Unsupported => "unsupported",
        MessageError::Encrypt => "encrypt",
    }
}

fn cipher_name(c: Cipher) -> &'static str {
    match c {
        Cipher::Nip44V2 => "nip44_v2",
        Cipher::Nip04 => "nip04",
    }
}

fn info(v: &Value) -> WalletInfo {
    WalletInfo {
        methods: v["methods"]
            .as_array()
            .expect("methods")
            .iter()
            .map(|m| m.as_str().expect("method").to_owned())
            .collect(),
        cipher: match s(v, "cipher") {
            "nip44_v2" => Cipher::Nip44V2,
            _ => Cipher::Nip04,
        },
    }
}

fn request(v: &Value) -> WalletRequest {
    match s(v, "method") {
        "get_info" => WalletRequest::GetInfo,
        "pay_invoice" => WalletRequest::PayInvoice {
            invoice: s(v, "invoice").to_owned(),
        },
        _ => WalletRequest::PayKeysend {
            amount_msat: v["amount_msat"].as_u64().expect("amount"),
            pubkey: s(v, "pubkey").to_owned(),
            tlv_records: v["tlv_records"]
                .as_array()
                .expect("records")
                .iter()
                .map(|r| TlvRecord {
                    tlv_type: r["type"].as_u64().expect("type"),
                    value: s(r, "value").to_owned(),
                })
                .collect(),
        },
    }
}

fn connection(case: &Value) -> Result<Connection, Value> {
    Connection::parse(s(case, "uri")).map_err(|e| json!({ "error": uri_error(e) }))
}

fn uri_case(case: &Value) -> Value {
    match connection(case) {
        Err(error) => error,
        Ok(c) => {
            assert_eq!(
                Connection::parse(c.uri()).as_ref(),
                Ok(&c),
                "the canonical URI gives an equal value"
            );
            let secret = c.uri().split("secret=").nth(1).expect("secret");
            assert!(
                !format!("{c:?}").contains(&secret[..64]),
                "Debug hides the secret"
            );
            json!({
                "wallet_public_key": c.wallet_public_key(),
                "relays": c.relays(),
                "lud16": c.lud16(),
                "uri": c.uri(),
            })
        }
    }
}

fn wallet_info_case(case: &Value) -> Value {
    let c = match connection(case) {
        Ok(c) => c,
        Err(error) => return error,
    };
    match wallet_info(&c, s(case, "event")) {
        Ok(i) => json!({ "methods": i.methods, "cipher": cipher_name(i.cipher) }),
        Err(e) => json!({ "error": message_error(e) }),
    }
}

fn request_case(case: &Value) -> Value {
    let c = connection(case).expect("the URI of a request case is valid");
    let made = match request_event(
        &c,
        &info(&case["info"]),
        &request(&case["request"]),
        case["created_at"].as_u64().expect("created_at"),
    ) {
        Ok(made) => made,
        Err(e) => return json!({ "error": message_error(e) }),
    };
    let event = Event::from_json(&made.event_json).expect("event JSON");
    assert!(event.verify().is_ok(), "the id and the signature are valid");
    assert_eq!(event.id.to_hex(), made.event_id);
    let wallet = SecretKey::from_hex(WALLET_SECRET).expect("secret");
    let ciphers = match s(&case["info"], "cipher") {
        "nip44_v2" => Nip47Ciphers::NIP44V2,
        _ => Nip47Ciphers::NIP04,
    };
    let content = ciphers
        .decrypt(&wallet, &event.pubkey, &event.content)
        .expect("the wallet decrypts the content");
    let tags: Vec<&[String]> = event.tags.iter().map(Tag::as_slice).collect();
    json!({
        "kind": event.kind.as_u16(),
        "pubkey": event.pubkey.to_hex(),
        "tags": tags,
        "created_at": event.created_at.as_secs(),
        "content": content,
    })
}

fn response_case(case: &Value) -> Value {
    let c = connection(case).expect("the URI of a response case is valid");
    match response(
        &c,
        &info(&case["info"]),
        s(case, "request_event_id"),
        s(case, "event"),
    ) {
        Response::NotForRequest => json!({ "outcome": "not_for_request" }),
        Response::Success { alias, methods } => {
            json!({ "outcome": "success", "alias": alias, "methods": methods })
        }
        Response::WalletError { code, message } => {
            json!({ "outcome": "wallet_error", "code": code, "message": message })
        }
        Response::InvalidResponse => json!({ "outcome": "invalid_response" }),
    }
}

fn summary_case(case: &Value) -> Value {
    match Connection::parse(s(case, "uri")) {
        Ok(c) => {
            let summary = wallet_summary(&c);
            json!({
                "relay_host": summary.relay_host,
                "wallet_key_prefix": summary.wallet_key_prefix,
                "lud16": summary.lud16,
            })
        }
        Err(e) => json!({ "error": uri_error(e) }),
    }
}

fn error_text_case(case: &Value) -> Value {
    let text = match s(case, "error") {
        "scheme" => UriError::Scheme.text(Language::En),
        "public_key" => UriError::PublicKey.text(Language::En),
        "relay" => UriError::Relay.text(Language::En),
        "secret" => UriError::Secret.text(Language::En),
        "invalid_event" => MessageError::InvalidEvent.text(Language::En),
        "unsupported_encryption" => MessageError::UnsupportedEncryption.text(Language::En),
        "unsupported" => MessageError::Unsupported.text(Language::En),
        "encrypt" => MessageError::Encrypt.text(Language::En),
        other => panic!("unknown error {other}"),
    };
    json!(text)
}

fn test_failure(case: &Value) -> TestFailure {
    match s(case, "failure") {
        "no_info_event" => TestFailure::NoInfoEvent,
        "unsupported_encryption" => TestFailure::UnsupportedEncryption,
        "relay_rejected" => TestFailure::RelayRejected,
        "wallet_error" => TestFailure::WalletError {
            code: s(case, "code").to_owned(),
        },
        "invalid_response" => TestFailure::InvalidResponse,
        "timeout" => TestFailure::Timeout,
        "relay_connection" => TestFailure::RelayConnection,
        other => panic!("unknown failure {other}"),
    }
}

fn wallet_text_case(case: &Value) -> Value {
    match s(case, "text") {
        "connected" => json!(connected_text(
            case["alias"].as_str(),
            usize::try_from(case["method_count"].as_u64().expect("method_count"))
                .expect("a small count"),
            Language::En,
        )),
        "keysend_warning" => {
            let methods: Vec<&str> = case["methods"]
                .as_array()
                .expect("methods")
                .iter()
                .map(|m| m.as_str().expect("method"))
                .collect();
            json!(keysend_warning(&methods, Language::En))
        }
        "storage_failure" => json!(musicindex_nwc::storage_failure_text(Language::En)),
        "not_a_wallet_connection" => {
            json!(musicindex_nwc::not_a_wallet_connection_text(Language::En))
        }
        "test_failure" => json!(test_failure(case).text(Language::En)),
        other => panic!("unknown text {other}"),
    }
}

#[test]
fn nwc_cases() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/nwc-cases.json");
    let file: Value =
        serde_json::from_str(&fs::read_to_string(path).expect("case file reads")).expect("JSON");
    let sections = file.as_object().expect("sections");
    assert_eq!(sections.len(), 9, "the file has nine sections");
    let mut differences = Vec::new();
    let mut count = 0;
    for (section, cases) in sections {
        let cases = cases.as_array().expect("a section is a list");
        assert!(!cases.is_empty(), "{section} is empty");
        for case in cases {
            count += 1;
            for key in ["name", "owner", "source"] {
                assert!(!s(case, key).is_empty(), "{key} is empty");
            }
            if section == "sessions" {
                session_case(case);
                continue;
            }
            let actual = match section.as_str() {
                "relay_messages" => relay_case(case),
                "uris" => uri_case(case),
                "wallet_infos" => wallet_info_case(case),
                "requests" => request_case(case),
                "responses" => response_case(case),
                "wallet_summaries" => summary_case(case),
                "error_texts" => error_text_case(case),
                "wallet_texts" => wallet_text_case(case),
                other => panic!("unknown section {other}"),
            };
            if actual != case["expected"] {
                differences.push(format!(
                    "{section} {}: expected {}, got {}",
                    case["name"], case["expected"], actual
                ));
            }
        }
    }
    println!("Rust: {count} cases of nwc-cases.json");
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

fn session_input(v: &Value) -> musicindex_nwc::SessionInput {
    use musicindex_nwc::{RequestEvent, SessionInput as I};
    let now_ms = v["now_ms"].as_u64().expect("now_ms");
    match s(v, "type") {
        "start" => I::Start { now_ms },
        "opened" => I::Opened { now_ms },
        "received" => I::Received {
            text: s(v, "text").to_owned(),
            now_ms,
        },
        "connection_failed" => I::ConnectionFailed { now_ms },
        "wake" => I::Wake { now_ms },
        "request_made" => I::RequestMade {
            number: v["number"].as_u64().expect("number"),
            now_ms,
            result: if let Some(error) = v["result"]["error"].as_str() {
                Err(match error {
                    "unsupported" => MessageError::Unsupported,
                    "unsupported_encryption" => MessageError::UnsupportedEncryption,
                    "invalid_event" => MessageError::InvalidEvent,
                    "encrypt" => MessageError::Encrypt,
                    _ => panic!("unknown error"),
                })
            } else {
                let event = &v["result"]["event"];
                Ok(RequestEvent {
                    event_id: s(event, "event_id").to_owned(),
                    event_json: s(event, "event_json").to_owned(),
                })
            },
        },
        _ => panic!("unknown input"),
    }
}

fn failure_json(failure: TestFailure) -> Value {
    match failure {
        TestFailure::NoInfoEvent => json!({"failure":"no_info_event"}),
        TestFailure::UnsupportedEncryption => json!({"failure":"unsupported_encryption"}),
        TestFailure::RelayRejected => json!({"failure":"relay_rejected"}),
        TestFailure::WalletError { code } => json!({"failure":"wallet_error", "code":code}),
        TestFailure::InvalidResponse => json!({"failure":"invalid_response"}),
        TestFailure::Timeout => json!({"failure":"timeout"}),
        TestFailure::RelayConnection => json!({"failure":"relay_connection"}),
    }
}

fn payment_json(outcome: musicindex_nwc::PaymentOutcome) -> Value {
    use musicindex_nwc::PaymentOutcome as O;
    match outcome {
        O::Paid => json!({"type":"paid"}),
        O::Unsupported => json!({"type":"unsupported"}),
        O::WalletError { code, message } => {
            json!({"type":"wallet_error","code":code,"message":message})
        }
        O::Timeout => json!({"type":"timeout"}),
        O::InvalidResponse => json!({"type":"invalid_response"}),
        O::NotSent => json!({"type":"not_sent"}),
    }
}

fn effect_json(effect: musicindex_nwc::SessionEffect) -> Value {
    use musicindex_nwc::{PaymentsResult, SessionEffect as E, TestResult};
    match effect {
        E::Open { relay } => json!({"type":"open","relay":relay}),
        E::Send { text } => json!({"type":"send","text":text}),
        E::MakeRequest {
            number,
            request,
            info,
        } => {
            let request: Value = serde_json::from_str(&request.content()).expect("request");
            let request = match request["method"].as_str().expect("method") {
                "get_info" => json!({"method":"get_info"}),
                "pay_invoice" => {
                    json!({"method":"pay_invoice","invoice":request["params"]["invoice"]})
                }
                _ => panic!("unexpected request"),
            };
            json!({"type":"make_request","number":number,"request":request,"info":{"methods":info.methods,"cipher":cipher_name(info.cipher)}})
        }
        E::WakeAt { at_ms } => json!({"type":"wake_at","at_ms":at_ms}),
        E::Close => json!({"type":"close"}),
        E::TestFinished { result } => json!({"type":"test_finished","result": match result {
            TestResult::Success { alias, methods, cipher } => json!({"type":"success","alias":alias,"methods":methods,"cipher":cipher_name(cipher)}),
            TestResult::Failure { failure } => json!({"type":"failure","failure":failure_json(failure)}),
        }}),
        E::PaymentsFinished { result } => {
            json!({"type":"payments_finished","result": match result {
                PaymentsResult::Success { outcomes } => json!({"type":"success","outcomes":outcomes.into_iter().map(payment_json).collect::<Vec<_>>()}),
                PaymentsResult::Failure { failure } => json!({"type":"failure","failure":failure_json(failure)}),
            }})
        }
    }
}

fn session_case(case: &Value) {
    use musicindex_nwc::Session;
    let mut session = if s(case, "kind") == "test" {
        Session::test(s(case, "uri"))
    } else {
        Session::pay(
            s(case, "uri"),
            case["payments"]
                .as_array()
                .expect("payments")
                .iter()
                .map(request)
                .collect(),
        )
    }
    .expect("session URI");
    for (index, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
        let actual = json!(
            session
                .step(session_input(&step["input"]))
                .into_iter()
                .map(effect_json)
                .collect::<Vec<_>>()
        );
        assert_eq!(actual, step["effects"], "{} step {index}", case["name"]);
    }
}

fn relay_case(case: &Value) -> Value {
    use musicindex_nwc::relay::{RelayError, RelayMessage as M};
    match M::parse(s(case, "text")) {
        Ok(M::Event {
            subscription_id,
            event_json,
        }) => json!({"type":"event","subscription_id":subscription_id,"event_json":event_json}),
        Ok(M::Ok {
            event_id,
            accepted,
            message,
        }) => json!({"type":"ok","event_id":event_id,"accepted":accepted,"message":message}),
        Ok(M::Eose { subscription_id }) => json!({"type":"eose","subscription_id":subscription_id}),
        Ok(M::Notice { message }) => json!({"type":"notice","message":message}),
        Ok(M::Closed {
            subscription_id,
            message,
        }) => json!({"type":"closed","subscription_id":subscription_id,"message":message}),
        Err(RelayError::Malformed) => json!({"error":"malformed"}),
        Err(RelayError::UnknownType(label)) => json!({"error":"unknown_type","label":label}),
    }
}
