//! Shared stream cases from the Rainbrook Core tests at Rainbrook commit 88f07f2 (musicindex ADR
//! 0117 R-CORE-5). The Swift and the Kotlin binding tests run the same files.
use musicindex_language::Language;
use musicindex_relay_client::{
    live_value::decode_live_value,
    track_display::{Artwork, PublicationDay, TrackDisplay, decode_track_display},
};
use musicindex_stream::{
    hls_master_playlist::{self, HlsVariant},
    hls_media_playlist,
    hls_window::HlsWindow,
    icy_sync::{self, HeldValueEnd, IcySync},
    icy_title::{self, IcyText, IcyTrack, SegmentFrame},
    station_identity::StationIdentity,
    track_lines::{self, TrackLines},
};
use serde_json::{Value, json};
use std::{fs, path::Path};
use url::Url;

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
fn os(v: &Value) -> Option<&str> {
    v.as_str()
}
fn number(v: &Value) -> f64 {
    if v == "NaN" {
        f64::NAN
    } else {
        v.as_f64().expect("number field")
    }
}
#[expect(
    clippy::cast_possible_truncation,
    reason = "a whole number in the case range"
)]
fn write_number(n: f64) -> Value {
    if n.is_finite() && n.fract() == 0.0 {
        json!(n as i64)
    } else if n.is_nan() {
        json!("NaN")
    } else {
        json!(n)
    }
}
fn track(v: &Value) -> Option<TrackDisplay> {
    decode_track_display(json!({ "track": v }).to_string().as_bytes()).expect("track payload")
}
fn read_icy_track(v: &Value) -> Option<IcyTrack> {
    (!v.is_null()).then(|| IcyTrack {
        artist: os(&v["artist"]).map(str::to_owned),
        title: s(v, "title").into(),
    })
}
fn write_icy_track(t: Option<&IcyTrack>) -> Value {
    t.map_or(
        Value::Null,
        |t| json!({"artist": t.artist, "title": t.title}),
    )
}
fn write_artwork(a: Option<&Artwork>) -> Value {
    match a {
        None => Value::Null,
        Some(Artwork::Url { url }) => json!({ "url": url }),
        Some(Artwork::Relay { sha256, mime }) => {
            json!({"relay": {"sha256": sha256, "mime": mime}})
        }
    }
}
fn read_artwork(v: &Value) -> Option<Artwork> {
    if v.is_null() {
        None
    } else if let Some(url) = v["url"].as_str() {
        Some(Artwork::Url { url: url.into() })
    } else {
        Some(Artwork::Relay {
            sha256: s(&v["relay"], "sha256").into(),
            mime: s(&v["relay"], "mime").into(),
        })
    }
}
fn write_lines(l: &TrackLines) -> Value {
    json!({
        "title": l.title,
        "artist": l.artist,
        "artwork": write_artwork(l.artwork.as_ref()),
        "album": l.album,
        "date": l.date.as_ref().map(|d| json!({"year": d.year, "month": d.month, "day": d.day})),
    })
}
#[expect(
    clippy::cast_possible_truncation,
    reason = "a calendar field in the case range"
)]
fn read_lines(v: &Value) -> TrackLines {
    TrackLines {
        title: s(v, "title").into(),
        artist: os(&v["artist"]).map(str::to_owned),
        artwork: read_artwork(&v["artwork"]),
        album: os(&v["album"]).map(str::to_owned),
        date: (!v["date"].is_null()).then(|| PublicationDay {
            year: v["date"]["year"].as_u64().expect("year") as u32,
            month: v["date"]["month"].as_u64().expect("month") as u32,
            day: v["date"]["day"].as_u64().expect("day") as u32,
        }),
    }
}
fn read_station(v: &Value) -> Option<StationIdentity> {
    (!v.is_null()).then(|| StationIdentity {
        title: os(&v["title"]).map(str::to_owned),
        image: os(&v["image"]).map(str::to_owned),
    })
}
fn read_frame(v: &Value) -> Option<SegmentFrame> {
    (!v.is_null()).then(|| SegmentFrame {
        play_id: os(&v["play_id"]).map(str::to_owned),
    })
}
fn write_icy_text(t: Option<&IcyText>) -> Value {
    t.map_or(Value::Null, |t| {
        json!({
            "text": t.text,
            "title_alone": t.title_alone,
            "segment_frame": t.segment_frame.as_ref().map(|f| json!({"play_id": f.play_id})),
        })
    })
}
fn read_variant(v: &Value) -> HlsVariant {
    HlsVariant {
        bandwidth: v["bandwidth"].as_i64().expect("bandwidth"),
        url: s(v, "url").into(),
        average_bandwidth: v["average_bandwidth"].as_i64(),
        height: v["height"].as_i64(),
        codecs: os(&v["codecs"]).map(str::to_owned),
        separate_audio: v["separate_audio"].as_bool().unwrap_or(false),
    }
}
fn write_variant(v: &HlsVariant) -> Value {
    json!({"bandwidth": v.bandwidth, "url": v.url, "average_bandwidth": v.average_bandwidth,
        "height": v.height, "codecs": v.codecs, "separate_audio": v.separate_audio})
}

#[test]
fn icy_title_cases() {
    run("icy-title-cases.json", |section, c| match section {
        "parse" => write_icy_track(icy_title::parse(s(c, "text")).as_ref()),
        "text" => json!(icy_title::text(
            os(&c["stream_title"]),
            os(&c["artist"]),
            os(&c["title"])
        )),
        "icy_text" => write_icy_text(
            icy_title::icy_text(os(&c["stream_title"]), os(&c["artist"]), os(&c["title"])).as_ref(),
        ),
        "segment_frames" => SegmentFrame::parse(s(c, "value"))
            .map_or(Value::Null, |f| json!({"play_id": f.play_id})),
        other => panic!("unknown section {other}"),
    });
}

#[test]
fn track_lines_cases() {
    run("track-lines-cases.json", |section, c| match section {
        "select" => TrackLines::select(
            track(&c["relay"]).as_ref(),
            read_icy_track(&c["icy"]).as_ref(),
            s(c, "fallback_title"),
        )
        .as_ref()
        .map_or(Value::Null, write_lines),
        "now_playing_artist" => json!(read_lines(&c["lines"]).now_playing_artist(Language::En)),
        "with_station" => write_lines(&TrackLines::with_station(
            (!c["lines"].is_null()).then(|| read_lines(&c["lines"])),
            read_station(&c["station"]).as_ref(),
            c["value_ended"].as_bool().expect("value_ended"),
            s(c, "fallback_title"),
        )),
        "defaults" => json!({
            "now_playing_artist": track_lines::default_now_playing_artist(Language::En),
        }),
        other => panic!("unknown section {other}"),
    });
}

#[test]
fn station_identity_cases() {
    run("station-identity-cases.json", |section, c| match section {
        "identities" => {
            let payload = decode_live_value(s(c, "body").as_bytes())
                .expect("live value")
                .expect("payload");
            StationIdentity::from_payload(&payload).map_or(Value::Null, |i| {
                json!({
                    "title": i.title,
                    "image": i.image,
                    "artwork": write_artwork(i.artwork().as_ref()),
                })
            })
        }
        other => panic!("unknown section {other}"),
    });
}

fn sync_steps(c: &Value) -> Value {
    let tracks = &c["tracks"];
    let named = |v: &Value| {
        if v.is_null() {
            None
        } else {
            track(&tracks[s_value(v)])
        }
    };
    let mut sync = IcySync::new();
    let mut holds: Vec<HeldValueEnd> = Vec::new();
    let mut results = Vec::new();
    for step in c["steps"].as_array().expect("steps") {
        let result = match s(step, "type") {
            "receive" => {
                let hold = step["hold_value_end"].as_bool().expect("hold_value_end");
                match sync.receive(named(&step["track"]), hold) {
                    Some(h) => {
                        let value = json!({ "held": h.key });
                        holds.push(h);
                        value
                    }
                    None => Value::Null,
                }
            }
            "release" => {
                let index = usize::try_from(step["hold"].as_u64().expect("hold")).expect("index");
                json!(sync.release_value_end(&holds[index]))
            }
            "icy" => {
                sync.receive_icy_text(IcyText {
                    text: s(step, "text").into(),
                    title_alone: os(&step["title_alone"]).map(str::to_owned),
                    segment_frame: read_frame(&step["segment_frame"]),
                });
                Value::Null
            }
            "clear" => {
                sync.clear_states();
                Value::Null
            }
            "reset" => {
                sync.reset_icy();
                Value::Null
            }
            "relay_track" => sync
                .relay_track()
                .map_or(Value::Null, |t| json!(track_name(tracks, t))),
            "icy_track" => write_icy_track(sync.icy_track()),
            "has_icy" => json!(sync.has_icy()),
            "lines" => sync
                .lines(s(step, "fallback_title"))
                .as_ref()
                .map_or(Value::Null, write_lines),
            "value_ended" => {
                let name = s(step, "track");
                let t = if name == "relay_track" {
                    sync.relay_track().cloned()
                } else {
                    track(&tracks[name])
                };
                json!(sync.value_ended(t.as_ref()))
            }
            "station_lines" => {
                let fallback_title = s(step, "fallback_title");
                write_lines(&TrackLines::with_station(
                    sync.lines(fallback_title),
                    read_station(&step["station"]).as_ref(),
                    step["value_ended"].as_bool().expect("value_ended"),
                    fallback_title,
                ))
            }
            other => panic!("unknown step {other}"),
        };
        results.push(result);
    }
    Value::Array(results)
}
fn s_value(v: &Value) -> &str {
    v.as_str().expect("track name")
}
// The result of a step names the case track. Thus each track of a case decodes to a different
// track.
fn track_name(tracks: &Value, selected: &TrackDisplay) -> String {
    let names: Vec<&String> = tracks
        .as_object()
        .expect("tracks")
        .iter()
        .filter(|(_, v)| track(v).as_ref() == Some(selected))
        .map(|(name, _)| name)
        .collect();
    assert!(names.len() <= 1, "two case tracks decode to one track");
    names
        .first()
        .map_or_else(|| "unknown".into(), |name| (*name).clone())
}

#[test]
fn icy_sync_cases() {
    run("icy-sync-cases.json", |section, c| match section {
        "syncs" => sync_steps(c),
        "keys" => {
            let t = track(&c["track"]).expect("track");
            json!({"key": icy_sync::key(&t), "identity": icy_sync::identity(&t)})
        }
        "normalize" => json!(icy_sync::normalize(s(c, "text"))),
        "capacity" => json!(icy_sync::CAPACITY),
        other => panic!("unknown section {other}"),
    });
}

#[test]
fn hls_cases() {
    run("hls-cases.json", |section, c| match section {
        "variants" => {
            let base = Url::parse(s(c, "base_url")).expect("base URL");
            Value::Array(
                hls_master_playlist::variants(s(c, "text"), &base)
                    .iter()
                    .map(write_variant)
                    .collect(),
            )
        }
        "select" => {
            let variants: Vec<HlsVariant> = c["variants"]
                .as_array()
                .expect("variants")
                .iter()
                .map(read_variant)
                .collect();
            hls_master_playlist::select(c["maximum_bandwidth"].as_i64(), &variants).map_or(
                Value::Null,
                |variant| {
                    let playback =
                        hls_master_playlist::playback("https://media.example/master.m3u8", variant);
                    assert_eq!(playback.url, variant.url);
                    assert_eq!(playback.variant, *variant);
                    assert_eq!(playback.maximum_bitrate, None);
                    json!(variant.bandwidth)
                },
            )
        }
        "target_durations" => json!(hls_media_playlist::target_duration(s(c, "text"))),
        "windows" => {
            let Some(window) = HlsWindow::new(
                number(&c["start"]),
                number(&c["live_edge"]),
                number(&c["target_duration"]),
                number(&c["buffer_setting"]),
            ) else {
                return Value::Null;
            };
            let checks = c["checks"].as_array().expect("checks");
            Value::Array(
                checks
                    .iter()
                    .map(|check| {
                        let position = || number(&check["position"]);
                        match s(check, "type") {
                            "length" => write_number(window.length()),
                            "effective_offset" => write_number(window.effective_offset()),
                            "latest_position" => write_number(window.latest_position()),
                            "go_live_position" => write_number(window.go_live_position()),
                            "back_position" => write_number(window.back_position(position())),
                            "clamp" => write_number(window.clamp(position())),
                            "distance_behind" => write_number(window.distance_behind(position())),
                            "shows_go_live" => json!(window.shows_go_live(position())),
                            "contains" => json!(window.contains(position())),
                            other => panic!("unknown check {other}"),
                        }
                    })
                    .collect(),
            )
        }
        other => panic!("unknown section {other}"),
    });
}

#[test]
fn display_session_cases() {
    use musicindex_relay_client::{
        event::parse_relay_event,
        event_stream::{
            EventStreamStatus as S, EventStreamStopReason as R, EventStreamUpdate as U,
        },
        sse::ServerSentEvent,
    };
    use musicindex_stream::display_session::{DisplayEvent as E, DisplaySession};
    let file: Value =
        serde_json::from_str(include_str!("../cases/display-session-cases.json")).unwrap();
    for c in file["sessions"].as_array().unwrap() {
        let relay_event = |value: &Value| value.as_str().map(|url| parse_relay_event(url).unwrap());
        let mut session = DisplaySession::new(relay_event(&c["event_url"]));
        let mut closed = false;
        for (index, step) in c["steps"].as_array().unwrap().iter().enumerate() {
            let e = &step["event"];
            let kind = s(e, "type");
            if kind == "close" {
                closed = true;
            }
            let result = if closed {
                musicindex_stream::display_session::DisplayResult {
                    waits: vec![],
                    changed: false,
                }
            } else {
                let event = match kind {
                    "alternate_stream" => E::AlternateStream,
                    "event_changed" => E::EventChanged {
                        event: relay_event(&e["event_url"]),
                    },
                    "fire" => E::Fire {
                        id: e["id"].as_u64().unwrap(),
                    },
                    "icy" => E::IcyText(IcyText {
                        text: s(e, "text").into(),
                        title_alone: e["title_alone"].as_str().map(str::to_owned),
                        segment_frame: e["play_id"].as_str().map(|p| SegmentFrame {
                            play_id: Some(p.into()),
                        }),
                    }),
                    _ => {
                        let body=e["body_text"].as_str().map_or_else(|| json!({"track":e["track"].as_str().map(|name| c["tracks"][name].clone())}).to_string(), str::to_owned);
                        let streamed = ServerSentEvent {
                            event: "display".into(),
                            id: None,
                            data: body.clone(),
                        };
                        let update = match kind {
                            "snapshot" => U::Snapshot(body.into_bytes()),
                            "event" => U::Event(streamed),
                            "replay" => U::Replay(streamed),
                            "status" => U::Status(match s(e, "status") {
                                "waiting" => S::Waiting { seconds: 3 },
                                "not_found" => S::Stopped(R::NotFound),
                                "not_reserved" => S::Stopped(R::NotReserved),
                                "requested" => S::Stopped(R::Requested),
                                "connecting" => S::Connecting,
                                "live" => S::Live,
                                other => panic!("{other}"),
                            }),
                            other => panic!("{other}"),
                        };
                        let n = &e["buffered_ahead_seconds"];
                        E::Relay {
                            update,
                            buffered_ahead_seconds: if n.is_null() {
                                2.5
                            } else if n == "Infinity" {
                                f64::INFINITY
                            } else {
                                number(n)
                            },
                        }
                    }
                };
                session.update(event)
            };
            let v = session.view(s(c, "fallback_title"));
            let actual = json!({"shown":v.shown.map(|v|json!({"artist":v.artist,"title":v.title,"artwork_url":v.artwork_url})),"has_icy":v.has_icy,"relay_track":v.relay_track.as_ref().map(|t|track_name(&c["tracks"],t)),"lines":v.lines.as_ref().map(write_lines),"value_ended":v.value_ended});
            assert_eq!(actual, step["view"], "{} step {index} view", c["name"]);
            assert_eq!(
                json!({"changed":result.changed,"waits":result.waits.iter().map(|w|json!({"id":w.id,"milliseconds":w.milliseconds})).collect::<Vec<_>>()}),
                step["result"],
                "{} step {index} result",
                c["name"]
            );
        }
    }
}
