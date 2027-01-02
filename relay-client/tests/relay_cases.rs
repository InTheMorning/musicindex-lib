//! Shared relay cases from Rainbrook commit b92c9bb (Rainbrook ADR 0008 and ADR 0032).
use musicindex_relay_client::{
    change::relay_event_change,
    engine_io::{self, EngineIoPacket, SocketIoPacket},
    event::{self, Form},
    event_stream::*,
    live_item,
    live_value::{self, DestinationKind, LiveValuePayload},
    socket_io::*,
    song_keys::{Action, SocketIoSongKeys},
    sse::{EventStreamParser, ServerSentEvent},
};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn run(file: &str, mut apply: impl FnMut(&str, &Value) -> Value) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cases")
        .join(file);
    let file_name = file;
    let file: Value =
        serde_json::from_str(&fs::read_to_string(path).expect("case file reads")).expect("JSON");
    let sections = file.as_object().expect("sections");
    assert!(!sections.is_empty(), "the file has no sections");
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
            let actual = apply(section, case);
            if actual != case["expected"] {
                differences.push(format!(
                    "{} {}: expected {}, got {}",
                    case["owner"], case["name"], case["expected"], actual
                ));
            }
        }
    }
    println!("Rust: {count} cases of {file_name}");
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}
fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().expect("text field")
}
fn n(v: &Value, key: &str) -> u64 {
    v[key].as_u64().expect("whole number field")
}
fn b(v: &Value, key: &str) -> bool {
    v[key].as_bool().expect("boolean field")
}
fn event(e: &ServerSentEvent) -> Value {
    json!({"event":e.event,"id":e.id,"data":e.data})
}
fn status(s: &EventStreamStatus) -> Value {
    match s {
        EventStreamStatus::Connecting => json!("connecting"),
        EventStreamStatus::Live => json!("live"),
        EventStreamStatus::Waiting { seconds } => json!({"waiting":seconds}),
        EventStreamStatus::Stopped(reason) => {
            json!({"stopped": match reason { EventStreamStopReason::Requested=>"requested", EventStreamStopReason::NotFound=>"not_found", EventStreamStopReason::NotReserved=>"not_reserved" }})
        }
    }
}
fn read_status(v: &Value) -> EventStreamStatus {
    if v == "live" {
        EventStreamStatus::Live
    } else if v == "connecting" {
        EventStreamStatus::Connecting
    } else if let Some(seconds) = v["waiting"].as_u64() {
        EventStreamStatus::Waiting {
            seconds: u32::try_from(seconds).unwrap(),
        }
    } else {
        EventStreamStatus::Stopped(EventStreamStopReason::Requested)
    }
}
fn update(u: &EventStreamUpdate) -> Value {
    match u {
        EventStreamUpdate::Snapshot(body) => json!({"snapshot":String::from_utf8_lossy(body)}),
        EventStreamUpdate::Event(e) => json!({"event":event(e)}),
        EventStreamUpdate::Replay(e) => json!({"replay":event(e)}),
        EventStreamUpdate::Status(s) => json!({"status":status(s)}),
    }
}
// The key `group` is in the result only when the payload has it, so the earlier cases stay the same.
fn payload(p: Option<LiveValuePayload>) -> Value {
    p.map_or(Value::Null, |p| {
        let mut value = payload_fields(&p);
        let group = p.group;
        if let Some(group) = group {
            value["group"] = json!(group);
        }
        value
    })
}
fn payload_fields(p: &LiveValuePayload) -> Value {
    json!({"title":p.title,"event_guid":p.event_guid,"block_guid":p.block_guid,"feed_guid":p.feed_guid,"item_guid":p.item_guid,"podcast_name":p.podcast_name,"image":p.image,"is_dead_block":p.is_dead_block,"is_payable":p.is_payable,
        "destinations":p.destinations.iter().map(|d| json!({"kind":match &d.kind { DestinationKind::Node { pubkey } => json!({"node":pubkey}), DestinationKind::LightningAddress {name,host} => json!({"lnaddress":{"name":name,"host":host}})},"name":d.name,"split":d.split,"fee":d.fee,"custom_key":d.custom_key,"custom_value":d.custom_value})).collect::<Vec<_>>() })
}
#[test]
fn relay_event_cases() {
    run("relay-event-cases.json", |section, c| {
        if section == "artwork" {
            let mut e =
                event::parse_relay_event(s(c, "uri")).expect("the artwork case address parses");
            e.origin = s(c, "origin").into();
            return json!(event::artwork_url(&e, s(c, "sha256")));
        }
        assert_eq!(section, "addresses");
        match event::parse_relay_event(s(c, "uri")) {
            Err(error) => json!({"error":format!("{error:?}")}),
            Ok(e) => {
                json!({"origin":e.origin,"event_id":e.event_id,"form":form_name(e.form),"display_url":e.display_url,"display_events_url":e.display_events_url,"metadata_url":e.metadata_url,"value_events_url":e.value_events_url,"socket_io_polling_url":e.socket_io_polling_url,"artwork_url":event::artwork_url(&e,s(c,"sha256"))})
            }
        }
    });
}
#[test]
fn relay_event_change_cases() {
    run("relay-event-change-cases.json", |section, c| {
        assert_eq!(section, "changes");
        let current = c["current"]
            .as_str()
            .map(|uri| event::parse_relay_event(uri).unwrap());
        let new = c["new"]
            .as_str()
            .map(|uri| event::parse_relay_event(uri).unwrap());
        let result = relay_event_change(
            current.as_ref(),
            new.as_ref(),
            b(c, "playback_active"),
            b(c, "client_exists"),
        );
        json!({"clears_relay":result.clears_relay,"starts_client":result.starts_client})
    });
}
#[test]
fn live_value_cases() {
    run("live-value-cases.json", |section, c| {
        let result = match section {
            "live" => live_value::decode_live_value(s(c, "body").as_bytes()),
            "metadata" => live_value::decode_metadata_snapshot(s(c, "body").as_bytes()),
            "on_demand" => {
                let destinations = c["routes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|r| {
                        live_value::payable_destination(
                            s(r, "type"),
                            s(r, "address"),
                            r["name"].as_str(),
                            r["split"].as_f64(),
                            r["fee"].as_bool() == Some(true),
                            r["custom_key"].as_str(),
                            r["custom_value"].as_str(),
                        )
                    })
                    .collect();
                Ok(live_value::on_demand_payload(
                    s(c, "title"),
                    s(c, "feed_guid"),
                    s(c, "item_guid"),
                    c["feed_title"].as_str(),
                    s(c, "play_id"),
                    destinations,
                ))
            }
            _ => panic!("unknown section {section}"),
        };
        result.map_or_else(|_| json!({"error":"invalid"}), payload)
    });
}
#[test]
fn sse_cases() {
    run("sse-cases.json", |section, c| {
        assert_eq!(section, "lines");
        let mut parser = EventStreamParser::default();
        Value::Array(
            c["lines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|line| {
                    let e = parser.feed(line.as_str().unwrap());
                    json!({"event":e.as_ref().map(event),"last_event_id":parser.last_event_id()})
                })
                .collect(),
        )
    });
}
#[test]
fn engine_io_cases() {
    run("engine-io-cases.json", |section, c| {
        match section {
            "engine" => json!(engine_io::decode_payload(s(c,"body")).iter().map(|p| match p {
                EngineIoPacket::Open(o)=>json!({"open":{"sid":o.sid,"ping_interval":o.ping_interval,"ping_timeout":o.ping_timeout}}),
                EngineIoPacket::Close=>json!("close"), EngineIoPacket::Ping=>json!("ping"),EngineIoPacket::Pong=>json!("pong"),EngineIoPacket::Noop=>json!("noop"),EngineIoPacket::Message(m)=>json!({"message":m}),EngineIoPacket::Unknown(m)=>json!({"unknown":m}),
            }).collect::<Vec<_>>()),
            "socket" => match engine_io::parse_socket_packet(s(c,"body"),s(c,"namespace")) {
                SocketIoPacket::Connected=>json!("connected"),SocketIoPacket::Disconnected=>json!("disconnected"),SocketIoPacket::ConnectError=>json!("connect_error"),SocketIoPacket::Other=>json!("other"),SocketIoPacket::Event{name,data}=>json!({"name":name,"data":data}),
            },
            _=>panic!("unknown section {section}"),
        }
    });
}
#[test]
fn song_key_cases() {
    run("song-key-cases.json", |section, c| {
        assert_eq!(section, "keys");
        let mut keys = SocketIoSongKeys::default();
        json!(
            c["steps"]
                .as_array()
                .unwrap()
                .iter()
                .map(|step| {
                    match s(step, "type") {
                        "status" => {
                            keys.status(&read_status(&step["status"]));
                            Value::Null
                        }
                        "repeated_state" => {
                            keys.repeated_state();
                            Value::Null
                        }
                        "new_session" => {
                            keys.new_session();
                            Value::Null
                        }
                        "reset" => {
                            keys.reset();
                            Value::Null
                        }
                        "key" => match keys.key(s(step, "key")) {
                            Action::None => json!("none"),
                            Action::Give(key) => json!({"give":key}),
                            Action::Restart(key) => json!({"restart":key}),
                        },
                        other => panic!("unknown input {other}"),
                    }
                })
                .collect::<Vec<_>>()
        )
    });
}
fn sse_input(v: &Value) -> EventStreamInput {
    match s(v, "type") {
        "start" => EventStreamInput::Start,
        "stop" => EventStreamInput::Stop,
        "network_changed" => EventStreamInput::NetworkChanged,
        "snapshot_response" => EventStreamInput::SnapshotResponse {
            token: n(v, "token"),
            status: u16::try_from(n(v, "status")).unwrap(),
            body: s(v, "body").as_bytes().to_vec(),
        },
        "snapshot_failed" => EventStreamInput::SnapshotFailed {
            token: n(v, "token"),
        },
        "stream_response" => EventStreamInput::StreamResponse {
            token: n(v, "token"),
            status: u16::try_from(n(v, "status")).unwrap(),
        },
        "stream_failed" => EventStreamInput::StreamFailed {
            token: n(v, "token"),
        },
        "stream_ended" => EventStreamInput::StreamEnded {
            token: n(v, "token"),
        },
        "line" => EventStreamInput::Line {
            token: n(v, "token"),
            line: s(v, "line").into(),
        },
        "timer_fired" => EventStreamInput::TimerFired {
            token: n(v, "token"),
        },
        other => panic!("unknown input {other}"),
    }
}
#[test]
fn event_stream_client_cases() {
    run("event-stream-client-cases.json", |section, c| {
        assert_eq!(section, "clients");
        let config = &c["configuration"];
        let mut client = EventStreamClient::new(EventStreamConfig {
            snapshot_url: s(config, "snapshot_url").into(),
            stream_url: s(config, "stream_url").into(),
            event_name: s(config, "event_name").into(),
            replay_count: n(config, "replay_count"),
            continue_codes: config["continue_codes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().into())
                .collect(),
            watchdog_seconds: u32::try_from(n(config, "watchdog_seconds")).unwrap(),
        });
        assert_ne!(c["steps"].as_array().unwrap().len(), 0);
        let mut differences = Vec::new();
        for step in c["steps"].as_array().unwrap() {
            let actual=json!(client.step(sse_input(&step["input"])).iter().map(|cmd| match cmd {
                EventStreamCommand::FetchSnapshot{token,url}=>json!({"fetch_snapshot":{"token":token,"url":url}}),
                EventStreamCommand::OpenStream{token,url,last_event_id}=>json!({"open_stream":{"token":token,"url":url,"last_event_id":last_event_id}}),
                EventStreamCommand::StartTimer{token,seconds}=>json!({"start_timer":{"token":token,"seconds":seconds}}),
                EventStreamCommand::Cancel{token}=>json!({"cancel":token}),EventStreamCommand::Update(u)=>json!({"update":update(u)}),
            }).collect::<Vec<_>>());
            if actual != step["commands"] {
                differences.push(
                    json!({"input":step["input"],"expected":step["commands"],"actual":actual}),
                );
            }
        }
        json!(differences)
    });
}
#[test]
fn socket_io_client_cases() {
    run("socket-io-client-cases.json", |section, c| {
        assert_eq!(section, "clients");
        let config = &c["configuration"];
        let mut client = SocketIoEventClient::new(SocketIoConfig {
            polling_url: s(config, "polling_url").parse().unwrap(),
            namespace: s(config, "namespace").into(),
            event_name: s(config, "event_name").into(),
        });
        assert_ne!(c["steps"].as_array().unwrap().len(), 0);
        let mut differences = Vec::new();
        for step in c["steps"].as_array().unwrap() {
            let input = &step["input"];
            let input = match s(input, "type") {
                "start" => SocketIoInput::Start,
                "stop" => SocketIoInput::Stop,
                "network_changed" => SocketIoInput::NetworkChanged,
                "http_response" => SocketIoInput::HttpResponse {
                    token: n(input, "token"),
                    status: u16::try_from(n(input, "status")).unwrap(),
                    body: s(input, "body").as_bytes().to_vec(),
                },
                "http_failed" => SocketIoInput::HttpFailed {
                    token: n(input, "token"),
                },
                "timer_fired" => SocketIoInput::TimerFired {
                    token: n(input, "token"),
                },
                other => panic!("unknown input {other}"),
            };
            let actual=json!(client.step(input).iter().map(|cmd| match cmd {
                SocketIoCommand::Get{token,url,timeout_seconds}=>json!({"get":{"token":token,"url":url,"timeout_seconds":timeout_seconds}}),
                SocketIoCommand::Post{token,url,body,timeout_seconds}=>json!({"post":{"token":token,"url":url,"body":String::from_utf8_lossy(body),"timeout_seconds":timeout_seconds}}),
                SocketIoCommand::StartTimer{token,seconds}=>json!({"start_timer":{"token":token,"seconds":seconds}}),SocketIoCommand::Cancel{token}=>json!({"cancel":token}),SocketIoCommand::Update(u)=>json!({"update":update(u)}),
            }).collect::<Vec<_>>());
            if actual != step["commands"] {
                differences.push(
                    json!({"input":step["input"],"expected":step["commands"],"actual":actual}),
                );
            }
        }
        json!(differences)
    });
}

fn display(track: Option<musicindex_relay_client::track_display::TrackDisplay>) -> Value {
    use musicindex_relay_client::track_display::Artwork;
    track.map_or(Value::Null, |t| json!({"artist":t.artist,"title":t.title,
        "artwork":t.artwork.map(|a| match a { Artwork::Relay {sha256,mime} => json!({"relay":{"sha256":sha256,"mime":mime}}), Artwork::Url {url} => json!({"url":url}) }),
        "value":t.value.map(|v| json!({"event_guid":v.event_guid,"block_guid":v.block_guid})),
        "album":t.album,"song_line":t.song_line,"play_id":t.play_id,
        "funding":t.funding.iter().map(|f| json!({"url":f.url,"label":f.label,"shown_text":f.shown_text})).collect::<Vec<_>>(),
        "pub_date":t.pub_date.map(|d| json!({"year":d.year,"month":d.month,"day":d.day})) }))
}
fn display_case(section: &str, c: &Value) -> Value {
    use musicindex_relay_client::{
        display_timing::display_delay_milliseconds,
        remote_value_display::*,
        track_display::{SpokenPartKind, decode_track_display, support_link},
    };
    match section {
        "support_links" => support_link(s(c, "url"), c["label"].as_str()).map_or(
            Value::Null,
            |f| json!({"url":f.url,"label":f.label,"shown_text":f.shown_text}),
        ),
        "tracks" => decode_track_display(s(c, "body").as_bytes()).map_or(json!("invalid"), display),
        "kinds" => json!(
            decode_track_display(s(c, "body").as_bytes())
                .unwrap()
                .unwrap()
                .kind
                .map(|kind| match kind {
                    SpokenPartKind::Talk => "talk",
                    SpokenPartKind::LiveSet => "live_set",
                })
        ),
        "remote_tracks" => display(remote_value_track(s(c, "body").as_bytes())),
        "block_types" => block_type(s(c, "body").as_bytes())
            .map_or(Value::Null, |t| json!(format!("{t:?}").to_lowercase())),
        "selected_keys" => {
            let track = decode_track_display(c["track"].to_string().as_bytes())
                .unwrap()
                .unwrap();
            let kind = block_type(json!({"type":c["block_type"]}).to_string().as_bytes()).unwrap();
            let selection = &c["selection"];
            json!(song_key(
                &track,
                kind,
                &LiveBlockSelection {
                    music: b(selection, "music"),
                    chapter: b(selection, "chapter"),
                    podcast: b(selection, "podcast"),
                    other: b(selection, "other")
                }
            ))
        }
        "default_selection" => {
            let d = LiveBlockSelection::default();
            json!({"music":d.music,"chapter":d.chapter,"podcast":d.podcast,"other":d.other})
        }
        "delays" => {
            let value = c["buffered_ahead"].as_f64().unwrap_or_else(|| {
                match c["buffered_ahead"].as_str() {
                    Some("NaN") => f64::NAN,
                    Some("Infinity") => f64::INFINITY,
                    _ => panic!("invalid delay"),
                }
            });
            json!(display_delay_milliseconds(value))
        }
        _ => panic!("unknown display section"),
    }
}
#[test]
fn track_display_cases() {
    run("track-display-cases.json", display_case);
}
#[test]
fn remote_value_display_cases() {
    run("remote-value-display-cases.json", display_case);
}
#[test]
fn display_timing_cases() {
    run("display-timing-cases.json", display_case);
}
fn selected(found: Option<live_item::SelectedLiveValue>) -> Value {
    found.map_or(Value::Null, |v| {
        let protocol = match v.protocol {
            live_item::LiveValueProtocol::MusicIndex => "musicindex",
            live_item::LiveValueProtocol::SocketIo => "socket.io",
        };
        json!({"uri": v.uri, "protocol": protocol})
    })
}
fn document(result: Result<live_item::LiveItemDocument, live_item::DocumentError>) -> Value {
    use live_item::DocumentError as E;
    match result {
        Ok(d) => json!({
            "event_id": d.event_id, "metadata_url": d.metadata_url,
            "remote_value_url": d.remote_value_url, "events_url": d.events_url,
            "socket_io_url": d.socket_io_url, "display_url": d.display_url,
            "display_events_url": d.display_events_url,
        }),
        Err(E::DocumentUrl) => json!({"error": "document_url", "field": null}),
        Err(E::Json) => json!({"error": "json", "field": null}),
        Err(E::Protocol) => json!({"error": "protocol", "field": null}),
        Err(E::Version) => json!({"error": "version", "field": null}),
        Err(E::Field(name)) => json!({"error": "field", "field": name}),
    }
}
fn live_document_from_case(v: &Value) -> live_item::LiveItemDocument {
    live_item::LiveItemDocument {
        event_id: s(v, "event_id").into(),
        metadata_url: s(v, "metadata_url").into(),
        remote_value_url: s(v, "remote_value_url").into(),
        events_url: s(v, "events_url").into(),
        socket_io_url: s(v, "socket_io_url").into(),
        display_url: v["display_url"].as_str().map(str::to_owned),
        display_events_url: v["display_events_url"].as_str().map(str::to_owned),
    }
}
fn live_source(source: live_item::LiveSource) -> Value {
    json!(match source {
        live_item::LiveSource::Relay => "relay",
        live_item::LiveSource::SocketIo => "socket_io",
    })
}
fn live_event(value: Option<live_item::LiveItemEvent>) -> Value {
    value.map_or(Value::Null, |v| {
        let e = v.event;
        json!({"source": v.source.map(live_source), "event": {
            "origin": e.origin, "event_id": e.event_id,
            "form": form_name(e.form),
            "display_url": e.display_url, "display_events_url": e.display_events_url,
            "metadata_url": e.metadata_url, "value_events_url": e.value_events_url,
            "socket_io_polling_url": e.socket_io_polling_url,
        }})
    })
}
fn read_live_event(v: &Value) -> Option<live_item::LiveItemEvent> {
    if v.is_null() {
        return None;
    }
    let e = &v["event"];
    Some(live_item::LiveItemEvent {
        event: event::RelayEvent {
            origin: s(e, "origin").into(),
            event_id: s(e, "event_id").into(),
            form: match s(e, "form") {
                "live_items" => Form::LiveItems,
                "server" => Form::Server,
                "event_query" => Form::EventQuery,
                other => panic!("unknown form {other}"),
            },
            display_url: s(e, "display_url").into(),
            display_events_url: s(e, "display_events_url").into(),
            metadata_url: s(e, "metadata_url").into(),
            value_events_url: s(e, "value_events_url").into(),
            socket_io_polling_url: s(e, "socket_io_polling_url").into(),
        },
        source: v["source"].as_str().map(|s| {
            if s == "relay" {
                live_item::LiveSource::Relay
            } else {
                live_item::LiveSource::SocketIo
            }
        }),
    })
}
fn live_body(v: &Value) -> Option<Vec<u8>> {
    if let Some(body) = v["body"].as_str() {
        return Some(body.as_bytes().to_vec());
    }
    v["body_bytes"].as_array().map(|bytes| {
        bytes
            .iter()
            .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
            .collect()
    })
}
fn rotation_steps(c: &Value) -> Value {
    let count = u32::try_from(n(c, "value_count")).unwrap();
    let mut rotation = live_item::LiveValueRotation::new(count);
    assert_eq!(rotation.current(), (count > 0).then_some(0));
    json!(
        c["steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|step| {
                let input = match s(step, "input") {
                    "connected" => live_item::LiveValueInput::Connected,
                    "connection_failed" => live_item::LiveValueInput::ConnectionFailed,
                    "ended" => live_item::LiveValueInput::Ended,
                    other => panic!("unknown input {other}"),
                };
                let change = rotation.step(input);
                assert_eq!(rotation.current(), change.current);
                json!({
                    "current": change.current, "changed": change.changed,
                    "waitSeconds": change.wait_seconds,
                })
            })
            .collect::<Vec<_>>()
    )
}
#[test]
fn live_item_cases() {
    run("live-item-cases.json", |section, c| match section {
        "selections" | "plans" | "value_plans" => {
            let values: Vec<_> = c["values"]
                .as_array()
                .expect("values")
                .iter()
                .map(|v| live_item::LiveValueTag {
                    uri: s(v, "uri").to_owned(),
                    protocol: s(v, "protocol").to_owned(),
                })
                .collect();
            if section == "value_plans" {
                json!(
                    live_item::plan_live_values(&values)
                        .into_iter()
                        .map(|plan| match plan {
                            live_item::LiveValuePlan::Document { url } => json!({"url": url}),
                            live_item::LiveValuePlan::Event(event) =>
                                json!({"event": live_event(Some(event))}),
                        })
                        .collect::<Vec<_>>()
                )
            } else if section == "selections" {
                selected(live_item::select_live_value(&values))
            } else {
                match live_item::plan_live_item(&values) {
                    live_item::LiveItemPlan::None => Value::Null,
                    live_item::LiveItemPlan::Event(value) => {
                        json!({"event": live_event(Some(value))})
                    }
                    live_item::LiveItemPlan::Document { url, fallback } => {
                        json!({"url": url, "fallback": live_event(fallback)})
                    }
                }
            }
        }
        "rotations" => rotation_steps(c),
        "events" => live_event(live_item::live_item_event(&live_document_from_case(
            &c["document"],
        ))),
        "resolves" => live_event(live_item::resolve_live_item_document(
            u16::try_from(n(c, "status")).unwrap(),
            &live_body(c).unwrap(),
            s(c, "document_url"),
            read_live_event(&c["fallback"]),
        )),
        "reads" => match live_item::read_live_document(
            u16::try_from(n(c, "status")).unwrap(),
            &live_body(c).unwrap(),
            s(c, "document_url"),
        ) {
            live_item::LiveDocumentResult::Event(event) => {
                json!({"event": live_event(Some(event))})
            }
            live_item::LiveDocumentResult::NoEvent => json!("noEvent"),
            live_item::LiveDocumentResult::Failed => json!("failed"),
        },
        "backoffs" => json!(backoff_seconds(u32::try_from(n(c, "attempt")).unwrap())),
        "stops" => {
            let reason = match s(c, "reason") {
                "notFound" => EventStreamStopReason::NotFound,
                "notReserved" => EventStreamStopReason::NotReserved,
                "requested" => EventStreamStopReason::Requested,
                other => panic!("Unknown stop reason {other}"),
            };
            match live_item::live_value_input_for_stop(reason) {
                Some(live_item::LiveValueInput::Ended) => json!("ended"),
                None => Value::Null,
                other => panic!("Unexpected stop input {other:?}"),
            }
        }
        "decisions" => live_source(live_item::decide_live_source(
            c["status"].as_u64().map(|s| u16::try_from(s).unwrap()),
            live_body(c).as_deref(),
        )),
        "documents" => document(live_item::parse_live_item_document(
            s(c, "body"),
            s(c, "document_url"),
        )),
        other => panic!("unknown section {other}"),
    });
}

fn form_name(form: Form) -> &'static str {
    match form {
        Form::LiveItems => "live_items",
        Form::EventQuery => "event_query",
        Form::Server => "server",
    }
}

#[test]
fn server_socket_io_client_reads_remote_value() {
    let event = event::parse_relay_event("https://vts.lightningthrashes.com").unwrap();
    let change = relay_event_change(None, Some(&event), true, false);
    assert!(change.clears_relay);
    assert!(change.starts_client);
    let mut client = SocketIoEventClient::new(SocketIoConfig {
        polling_url: event.socket_io_polling_url.parse().unwrap(),
        namespace: "/event".into(),
        event_name: "remoteValue".into(),
    });
    let commands = client.step(SocketIoInput::Start);
    assert!(
        matches!(&commands[1], SocketIoCommand::Get { token: 1, url, .. }
        if url == "https://vts.lightningthrashes.com/socket.io/?EIO=4&transport=polling&t=1")
    );
    let commands = client.step(SocketIoInput::HttpResponse {
        token: 1,
        status: 200,
        body: br#"0{"sid":"session","pingInterval":25000,"pingTimeout":20000}"#.to_vec(),
    });
    assert!(
        matches!(&commands[0], SocketIoCommand::Post { token: 2, url, body, .. }
        if !url.contains("event_id") && body == b"40/event,")
    );
    let commands = client.step(SocketIoInput::HttpResponse {
        token: 2,
        status: 200,
        body: b"ok".to_vec(),
    });
    assert!(
        matches!(&commands[0], SocketIoCommand::Get { token: 3, url, .. }
        if !url.contains("event_id"))
    );
    let commands = client.step(SocketIoInput::HttpResponse {
        token: 3,
        status: 200,
        body: b"40/event,{}\x1e42/event,[\"remoteValue\",{\"title\":\"Song\"}]".to_vec(),
    });
    assert!(matches!(
        &commands[0],
        SocketIoCommand::Update(EventStreamUpdate::Status(EventStreamStatus::Live))
    ));
    assert!(
        matches!(&commands[1], SocketIoCommand::Update(EventStreamUpdate::Event(event))
        if event.event == "remoteValue" && event.data == r#"{"title":"Song"}"#)
    );
}
