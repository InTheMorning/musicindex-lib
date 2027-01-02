//! Shared boost cases from the Swift tests at Rainbrook 530cfdb.
#![expect(
    clippy::too_many_lines,
    reason = "each operation maps one case event to the public API"
)]
use musicindex_api::{
    boost::{
        bolt11,
        heart::{self, AutoBoostHeartMark},
        lightning_address,
        limit::{self, SpendingLimit},
        overrides::{
            self, AutoBoostAmount, BoostOverride, BoostOverrideChoice, BoostOverrideTarget,
        },
        pairing::BoostPairing,
        plan::{self, BoostDecision, BoostSkipReason, ManualBoostTarget},
        play_values::{PlayValue, PlayValues},
        record::{self, BoostContext, BoostSender},
        settings,
        song_record::{self, DailySongRecord},
        status_text::{self, BoostResult, CountUnit},
        trigger::BoostTrigger,
    },
    play_feed::PlayFeed,
    player::{PlayMoment, player_song_feed},
};
use musicindex_language::Language;
use musicindex_relay_client::{
    live_value::{self, DestinationKind, LiveValueDestination, LiveValuePayload},
    track_display::{self, TrackDisplay},
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
fn read<T: DeserializeOwned>(v: &Value) -> T {
    serde_json::from_value(v.clone()).unwrap()
}
fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap().into()
}
fn number(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap()
}
fn int(v: &Value, k: &str) -> i64 {
    v[k].as_i64().unwrap()
}
fn boolean(v: &Value, k: &str) -> bool {
    v[k].as_bool().unwrap()
}
fn track(v: &Value) -> Option<TrackDisplay> {
    if v.is_null() {
        None
    } else {
        track_display::decode_track_display(&serde_json::to_vec(&json!({"track":v})).unwrap())
            .unwrap()
    }
}
fn payload(v: &Value) -> Option<LiveValuePayload> {
    if v.is_null() {
        None
    } else {
        live_value::decode_live_value(&serde_json::to_vec(v).unwrap()).unwrap()
    }
}
fn track_json(v: Option<&TrackDisplay>) -> Value {
    v.map_or(Value::Null, |t| json!({"artist":t.artist,"title":t.title,"block":t.value.as_ref().map(|v| &v.block_guid),"song_line":t.song_line}))
}
fn destination_json(d: &LiveValueDestination) -> Value {
    let (kind, address) = match &d.kind {
        DestinationKind::Node { pubkey } => ("node", pubkey.clone()),
        DestinationKind::LightningAddress { name, host } => ("lnaddress", format!("{name}@{host}")),
    };
    json!({"type":kind,"address":address,"name":d.name,"split":d.split,"fee":d.fee,"customKey":d.custom_key,"customValue":d.custom_value})
}
fn payload_json(p: &LiveValuePayload) -> Value {
    json!({"title":p.title,"event_guid":p.event_guid,"block_guid":p.block_guid,
        "feed_guid":p.feed_guid,"item_guid":p.item_guid,"destinations":p.destinations.iter().map(destination_json).collect::<Vec<_>>(),
        "podcast_name":p.podcast_name,"image":p.image,"is_dead_block":p.is_dead_block,"is_payable":p.is_payable})
}
fn play_value_json(v: &PlayValue) -> Value {
    json!({"payload":v.payload.as_ref().map(|p| &p.block_guid),"release":v.release,"release_name":v.release_name})
}
fn decision_json(d: BoostDecision) -> Value {
    match d {
        BoostDecision::Skip(reason) => json!({"type":"skip","reason":reason}),
        BoostDecision::Pay { payload, parts } => {
            json!({"type":"pay","block":payload.block_guid,"payload":payload_json(&payload),"parts":parts.iter().map(|p| json!({"destination":destination_json(&p.destination),"msat":p.msat,"sats":p.sats()})).collect::<Vec<_>>()})
        }
    }
}
#[derive(Default)]
struct State {
    trigger: BoostTrigger,
    pairing: BoostPairing,
    mark: AutoBoostHeartMark,
    record: DailySongRecord,
    values: PlayValues,
}
impl State {
    fn apply(&mut self, e: &Value) -> Value {
        match e["op"].as_str().unwrap() {
            "receive_text" | "selected_track" | "end_session" | "scope" => {
                let completed = match e["op"].as_str().unwrap() {
                    "receive_text" => self.trigger.receive_text(
                        &text(e, "text"),
                        track(&e["track"]),
                        number(e, "time"),
                    ),
                    "selected_track" => self
                        .trigger
                        .selected_track(track(&e["track"]), number(e, "time")),
                    "scope" => {
                        self.trigger.stations_and_live_items = boolean(e, "enabled");
                        None
                    }
                    _ => {
                        self.trigger.end_session();
                        None
                    }
                };
                json!({"completed":completed.map(|c|json!({"icy_text":c.icy_text,"track":track_json(c.track.as_ref()),"played_seconds":c.played_seconds,"in_scope":c.in_scope})),"running":self.trigger.running().map(|r|json!({"id":r.id,"track":track_json(r.track.as_ref()),"start_time":r.start_time,"in_scope":r.in_scope}))})
            }
            "running_seconds" => json!(
                self.trigger
                    .running()
                    .unwrap()
                    .played_seconds(number(e, "time"))
            ),
            "receive" | "hear" | "position_jumped" | "position_lost" | "clear" | "pairing_read" => {
                match e["op"].as_str().unwrap() {
                    "receive" => self.pairing.receive(
                        payload(&e["payload"]).unwrap(),
                        e["audio_at"].as_f64(),
                        e["live_at"].as_f64(),
                    ),
                    "hear" => self.pairing.hear(number(e, "now")),
                    "position_jumped" => self.pairing.position_jumped(),
                    "position_lost" => self.pairing.position_lost(),
                    "clear" => self.pairing.clear(),
                    _ => (),
                }
                let t = track(&e["track"]);
                json!({"next_audio_time":self.pairing.next_audio_time(),"dead":self.pairing.dead_block_is_heard(),"payload":t.as_ref().and_then(|t| self.pairing.payload(t)).map(|p| p.block_guid),"manual":t.as_ref().and_then(|t| self.pairing.manual_payload(t,e["value_ended"].as_bool().unwrap_or(false))).map(|p| p.block_guid)})
            }
            "song_payload" => {
                let track = track(&e["track"]).unwrap();
                let payload = self
                    .pairing
                    .song_payload(&track, e["value_ended"].as_bool().unwrap_or(false));
                let song = player_song_feed(None, payload.as_ref());
                json!({
                    "block": payload.map(|payload| payload.block_guid),
                    "song_feed": song.map(|song| song.feed_guid)
                })
            }
            "heart" => {
                let amount: AutoBoostAmount = read(&e["amount"]);
                json!({"heart":heart::auto_boost_heart(boolean(e,"enabled"),&amount,e["has_value"].as_bool(),number(e,"played"),number(e,"threshold"),boolean(e,"reduce_motion"), Language::En),"line":heart::auto_boost_line_before(boolean(e,"enabled"),&amount,e["has_value"].as_bool(),number(e,"played"),number(e,"threshold"), Language::En)})
            }
            "heart_none" => json!(heart::AutoBoostHeart::NONE),
            "mark_record" => {
                self.mark.record(
                    boolean(e, "failed"),
                    read(&e["boosted"]),
                    read(&e["current"]),
                );
                json!(self.mark.is_shown())
            }
            "mark_play" => {
                self.mark.play_started(text(e, "id"));
                json!(self.mark.is_shown())
            }
            "mark_read" => json!(self.mark.is_shown()),
            "pv_start" => json!(self.values.start(&text(e, "play"))),
            "pv_read_feed" => {
                let feed = e["feed"].as_object().map(|f| PlayFeed {
                    title: f["title"].as_str().map(str::to_owned),
                    ..PlayFeed::default()
                });
                json!(self.values.read_feed(
                    &text(e, "play"),
                    &text(e, "feed_guid"),
                    &text(e, "item_title"),
                    feed.as_ref(),
                    payload(&e["payload"]),
                ))
            }
            "pv_read_library" => json!(self.values.read_library(
                &text(e, "play"),
                &text(e, "feed_guid"),
                &text(e, "item_title"),
                e["release_title"].as_str(),
                payload(&e["payload"]),
            )),
            "pv_read" => {
                let play = text(e, "play");
                let manual = self
                    .values
                    .manual_target(&play, &text(e, "title"), e["artist"].as_str())
                    .map(|t| match t {
                        ManualBoostTarget::OnDemand {
                            title,
                            artist,
                            payload,
                        } => json!({"title":title,"artist":artist,"payload":payload.block_guid}),
                        ManualBoostTarget::Station(_) => panic!("a play gives an on-demand target"),
                    });
                json!({"value":self.values.value(&play).map(play_value_json),"has_value":self.values.has_value(&play),"manual":manual})
            }
            "pv_moment" => json!(self.values.moment(&text(e, "play"))),
            "pv_end" => json!(
                self.values
                    .end(&text(e, "play"))
                    .as_ref()
                    .map(play_value_json)
            ),
            "result" => {
                let r: BoostResult = read(&e["result"]);
                json!({"text":status_text::boost_status_text(&r, Language::En),"retry":status_text::boost_retry_text(&r, Language::En),"failed":r.failed(),"paid_sats":r.paid_sats(),"unknown_sats":r.unknown_sats(),"after":heart::auto_boost_line_after(&text(e,"title"),int(e,"amount_sats"),&read::<Vec<String>>(&e["recipients"]),&r, Language::En)})
            }
            "spent_sats" => json!(read::<BoostResult>(&e["result"]).spent_sats()),
            "skip_text" => json!(status_text::boost_skip_text(
                &read(&e["reason"]),
                Language::En
            )),
            "skip_log_name" => json!(read::<BoostSkipReason>(&e["reason"]).log_name()),
            "no_wallet" => json!(status_text::boost_no_wallet_text(Language::En)),
            "keysend_url" => json!(lightning_address::keysend_url(
                &text(e, "name"),
                &text(e, "host")
            )),
            "pay_request_url" => json!(lightning_address::pay_request_url(
                &text(e, "name"),
                &text(e, "host")
            )),
            "bolt11_amount" => json!(bolt11::amount_msat(&text(e, "invoice"))),
            "comment" => json!(lightning_address::comment(&read(&e["sender"]))),
            "decode_keysend" | "decode_pay_request" | "callback_url" | "decode_invoice" => {
                let body = e
                    .get("body_bytes")
                    .map_or_else(|| text(e, "body").into_bytes(), read::<Vec<u8>>);
                let result = match text(e, "op").as_str() {
                    "decode_keysend" => lightning_address::decode_keysend(&body).map(|v| json!({"pubkey":v.pubkey,"records":v.records.into_iter().map(|r| json!({"tlv_type":r.tlv_type.to_string(),"value":r.value})).collect::<Vec<_>>()})),
                    "decode_pay_request" => lightning_address::decode_pay_request(&body).map(|v| json!(v)),
                    "decode_invoice" => lightning_address::decode_invoice(&body, int(e, "amount_msat")).map(|v| json!(v)),
                    _ => lightning_address::decode_pay_request(&body).and_then(|request| lightning_address::callback_url(&request, int(e, "amount_msat"), &text(e, "comment"), e["payer_name"].as_str())).map(|v| json!(v)),
                };
                result.unwrap_or_else(|error| json!(error))
            }
            "default_app_name" => json!(record::DEFAULT_APP_NAME),
            "payload_kind" => {
                let p = payload(&e["payload"]).unwrap();
                let kind = match p.kind() {
                    live_value::PayloadKind::Song => "song",
                    live_value::PayloadKind::Show => "show",
                    live_value::PayloadKind::Other => "other",
                };
                json!({"kind": kind, "kept": record::kept_show_title(e["kept"].as_str(), &p)})
            }
            "show" => json!(record::boost_show(
                e["live_item_title"].as_str(),
                e["show_payload_title"].as_str(),
                e["station_name"].as_str(),
            )),
            "record" => {
                let mut payload = payload(&e["payload"]).unwrap();
                payload.podcast_name = read(&e["payload"]["podcastName"]);
                let d = &e["part"]["destination"];
                let mut destination = payload.destinations[0].clone();
                destination.name = read(&d["name"]);
                destination.custom_key = read(&d["customKey"]);
                destination.custom_value = read(&d["customValue"]);
                let part = plan::BoostPart {
                    destination,
                    msat: int(&e["part"], "msat"),
                };
                let sender: BoostSender = read(&e["sender"]);
                let context: BoostContext = read(&e["context"]);
                let record_json = record::boost_record_json(
                    &part,
                    &payload,
                    int(e, "total_sats"),
                    &sender,
                    &context,
                );
                // musicindex ADR 0146 §Acceptance Criteria musicindex-lib item 10: no record has a remote key.
                assert!(
                    !record_json.contains("\"remote_"),
                    "ADR 0146 R-BOOSTSONG-3: a boost record has no remote key; remove it from boost_record_json"
                );
                let record: Value = serde_json::from_str(&record_json).unwrap();
                for key in ["sender_id", "boost_link"] {
                    assert!(record.get(key).is_none(), "Unexpected record key `{key}`");
                }
                if let Some(feed) = &context.feed
                    && musicindex_api::is_private_key(&feed.key)
                {
                    assert!(record.get("url").is_none());
                    assert!(!record_json.contains(&feed.url));
                }
                json!({"json": record_json, "tlv_records": record::boost_tlv_records(&part, &payload, int(e, "total_sats"), &sender, &context).into_iter().map(|r| json!({"tlv_type": r.tlv_type.to_string(), "value": r.value})).collect::<Vec<_>>()})
            }
            "split" => {
                let ds = payload(&e["payload"]).unwrap().destinations;
                for d in &ds {
                    assert_eq!(
                        musicindex_value::parse_share(&d.split.to_string()),
                        Some(d.split)
                    );
                }
                let shares = plan::boost_shares(int(e, "amount_sats"), &ds, None);
                json!({"shares":shares.iter().map(|p|json!({"destination":destination_json(&p.destination),"percent":p.percent,"msat":p.msat,"sats":p.sats()})).collect::<Vec<_>>(),"parts":plan::boost_parts(int(e,"amount_sats"),&ds,None).iter().map(|p|json!({"destination":destination_json(&p.destination),"msat":p.msat,"sats":p.sats()})).collect::<Vec<_>>()})
            }
            "decide" => decision_json(plan::decide(
                boolean(e, "enabled"),
                int(e, "amount_sats"),
                track(&e["track"]).as_ref(),
                &self.pairing,
                &read::<Vec<String>>(&e["paid_blocks"]),
                &read(&e["limit"]),
                &text(e, "day"),
                number(e, "played"),
                int(e, "minimum"),
                boolean(e, "in_scope"),
                boolean(e, "use_record").then_some(&self.record),
            )),
            "on_demand" => {
                let moment: PlayMoment = read(&e["moment"]);
                decision_json(plan::decide_on_demand(
                    boolean(e, "enabled"),
                    &read(&e["amount"]),
                    payload(&e["payload"]).as_ref(),
                    &read::<Vec<String>>(&e["paid_blocks"]),
                    &read(&e["limit"]),
                    &text(e, "day"),
                    &moment,
                    int(e, "minimum"),
                    boolean(e, "use_record").then_some(&self.record),
                ))
            }
            "manual" => {
                let target = match e["target"]["type"].as_str() {
                    Some("station") => Some(ManualBoostTarget::Station(
                        track(&e["target"]["track"]).unwrap(),
                    )),
                    Some("on_demand") => Some(ManualBoostTarget::OnDemand {
                        title: text(&e["target"], "title"),
                        artist: text(&e["target"], "artist"),
                        payload: payload(&e["target"]["payload"]).unwrap(),
                    }),
                    _ => None,
                };
                decision_json(plan::decide_manual(
                    int(e, "amount_sats"),
                    target.as_ref(),
                    &self.pairing,
                ))
            }
            "read_overrides" => {
                let bytes = e["body_hex"].as_str().map_or_else(
                    || text(e, "body").into_bytes(),
                    |hex| {
                        hex.split_whitespace()
                            .map(|byte| u8::from_str_radix(byte, 16).unwrap())
                            .collect()
                    },
                );
                json!(overrides::read_overrides(&bytes))
            }
            "write_overrides" => {
                let values: Vec<BoostOverride> = read(&e["overrides"]);
                overrides::write_overrides(&values).map_or(Value::Null, |bytes| {
                    let mut result = json!({"body": String::from_utf8(bytes.clone()).unwrap()});
                    if e["roundtrip"] == true {
                        result["read"] = json!(overrides::read_overrides(&bytes));
                    }
                    result
                })
            }
            "override_amount" => {
                let values: Vec<BoostOverride> = read(&e["overrides"]);
                let release: Option<BoostOverrideTarget> = read(&e["release"]);
                let station: Option<BoostOverrideTarget> = read(&e["station"]);
                json!(overrides::override_amount(
                    &values,
                    boolean(e, "permitted"),
                    release.as_ref(),
                    station.as_ref(),
                    int(e, "default")
                ))
            }
            "set_override" => {
                let values: Vec<BoostOverride> = read(&e["overrides"]);
                let choice: Option<BoostOverrideChoice> = read(&e["choice"]);
                json!(overrides::set_override(
                    &values,
                    choice,
                    read(&e["target"]),
                    text(e, "name")
                ))
            }
            "valid_overrides" => json!(overrides::valid_overrides(&read::<Vec<BoostOverride>>(
                &e["overrides"]
            ))),
            "on_demand_target" => json!(overrides::on_demand_target(text(e, "feed_guid"))),
            "pairing_capacity" => json!({"capacity": musicindex_api::boost::pairing::CAPACITY}),
            "constants" => {
                json!({"amount_range":[*overrides::AMOUNT_RANGE.start(),*overrides::AMOUNT_RANGE.end()],"custom_range":[*limit::CUSTOM_RANGE.start(),*limit::CUSTOM_RANGE.end()],"default":limit::DEFAULT_DAILY_LIMIT,"fallback":limit::FALLBACK_DAILY_SATS,"choices":limit::CHOICES,"capacity":musicindex_api::boost::pairing::CAPACITY})
            }
            "limit" => {
                let l: SpendingLimit = read(&e["limit"]);
                json!({"remaining":l.remaining(&text(e,"day")),"permits":l.permits(int(e,"amount"),&text(e,"day")),"recording":l.recording(int(e,"amount"),&text(e,"day"))})
            }
            "stored_limit" => {
                json!({"stored":limit::stored_daily_sats(read(&e["daily_sats"])),"limit":limit::spending_limit_from_stored(read(&e["daily_sats"]),boolean(e,"off"),read(&e["spent_sats"]),read(&e["spent_day"]),text(e,"today"))})
            }
            "day_key" => json!(limit::day_key(
                read(&e["year"]),
                read(&e["month"]),
                read(&e["day"])
            )),
            "song_identity" => json!(song_record::song_identity(&payload(&e["payload"]).unwrap())),
            "record_insert" | "record_read" | "record_roundtrip" | "record_contains" => {
                match e["op"].as_str().unwrap() {
                    "record_insert" => self.record.insert(text(e, "identity"), text(e, "day")),
                    "record_read" => {
                        self.record = DailySongRecord::read(text(e, "body").as_bytes());
                    }
                    "record_roundtrip" => self.record = DailySongRecord::read(&self.record.write()),
                    _ => (),
                }
                json!({"day":self.record.day(),"json":serde_json::from_slice::<Value>(&self.record.write()).unwrap(),"contains":self.record.contains(&text(e,"identity"),&text(e,"day"))})
            }
            op => panic!("unknown boost operation {op}"),
        }
    }
}
fn equal(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Number(a), Value::Number(b)) => {
            if a.is_f64() || b.is_f64() {
                (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() <= 1e-9
            } else {
                a == b
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, a)| b.get(k).is_some_and(|b| equal(a, b)))
        }
        _ => actual == expected,
    }
}

fn edit_json<T: serde::Serialize>(edit: settings::FieldEdit<T>) -> Value {
    match edit {
        settings::FieldEdit::Valid(v) => json!({"valid":v}),
        settings::FieldEdit::Invalid(t) => json!({"invalid":t}),
    }
}
fn settings_step(e: &Value) -> Value {
    match e["op"].as_str().unwrap() {
        "constants" => {
            json!({"default_amount_sats":settings::DEFAULT_AMOUNT_SATS,"max_message_length":settings::MAX_MESSAGE_LENGTH,"max_name_length":settings::MAX_NAME_LENGTH,"default_app_name":record::DEFAULT_APP_NAME,"minimum_play_seconds_minimum":*settings::MINIMUM_PLAY_SECONDS_RANGE.start(),"minimum_play_seconds_maximum":*settings::MINIMUM_PLAY_SECONDS_RANGE.end(),"default_minimum_play_seconds":settings::DEFAULT_MINIMUM_PLAY_SECONDS,"default_enabled":settings::DEFAULT_ENABLED,"default_stations_and_live_items":settings::DEFAULT_STATIONS_AND_LIVE_ITEMS,"default_once_per_song_each_day":settings::DEFAULT_ONCE_PER_SONG_EACH_DAY,"default_episodes_without_songs":settings::DEFAULT_EPISODES_WITHOUT_SONGS})
        }
        "parse_amount" => json!(settings::parse_amount(&text(e, "text"))),
        "parse_minimum_play_seconds" => {
            json!(settings::parse_minimum_play_seconds(&text(e, "text")))
        }
        "edit_amount" => edit_json(settings::edit_amount(
            &text(e, "text"),
            int(e, "stored"),
            Language::En,
        )),
        "edit_minimum_play_seconds" => edit_json(settings::edit_minimum_play_seconds(
            &text(e, "text"),
            int(e, "stored"),
            Language::En,
        )),
        "edit_daily_limit" => edit_json(settings::edit_daily_limit(
            &text(e, "text"),
            int(e, "stored"),
            Language::En,
        )),
        "edit_message" => edit_json(settings::edit_message(&text(e, "text"), Language::En)),
        "edit_sender_name" => edit_json(settings::edit_sender_name(&text(e, "text"), Language::En)),
        "stored_amount_sats" => json!(settings::stored_amount_sats(read(&e["stored"]))),
        "stored_minimum_play_seconds" => {
            json!(settings::stored_minimum_play_seconds(read(&e["stored"])))
        }
        "cut_message" => json!(settings::cut_message(&text(e, "text"))),
        "cut_name" => json!(settings::cut_name(&text(e, "text"))),
        op => panic!("unknown settings operation {op}"),
    }
}

#[test]
fn boost_cases() {
    for subject in [
        "trigger",
        "heart",
        "split",
        "plan",
        "override",
        "limit",
        "song-record",
        "pairing",
        "status-text",
        "record",
        "lightning-address",
        "settings",
        "payer",
        "history",
        "routes",
        "sheet",
        "track-value",
        "play-values",
    ] {
        let path = format!(
            "{}/cases/boost/{subject}-cases.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let cases = file["cases"].as_array().unwrap();
        for (prefix, count) in if subject == "routes" {
            vec![("BoostRoutesTests.", 9)]
        } else if subject == "track-value" {
            vec![("TrackValuePlayTests.", 3), ("MusicIndexAPITests.", 2)]
        } else if subject == "sheet" {
            vec![("BoostRoutingFeeTests.", 2), ("BoostSheetTextTests.", 6)]
        } else {
            vec![]
        } {
            let sources: std::collections::HashSet<_> = cases
                .iter()
                .filter_map(|c| c["source"].as_str())
                .filter(|s| s.starts_with(prefix))
                .collect();
            assert_eq!(sources.len(), count);
        }
        if subject == "lightning-address" {
            for (prefix, count) in [("LightningAddressTests.", 40), ("Bolt11Tests.", 13)] {
                let sources: std::collections::HashSet<_> = cases
                    .iter()
                    .filter_map(|c| c["source"].as_str())
                    .filter(|s| s.starts_with(prefix))
                    .collect();
                assert_eq!(sources.len(), count);
            }
        }
        if subject == "history" {
            let sources: std::collections::HashSet<_> = cases
                .iter()
                .filter_map(|c| c["source"].as_str())
                .filter(|s| s.starts_with("BoostHistoryTests."))
                .collect();
            assert_eq!(sources.len(), 24);
        }
        if subject == "override" {
            let sources: std::collections::HashSet<_> = cases
                .iter()
                .filter(|case| {
                    case["steps"].as_array().unwrap().iter().any(|step| {
                        matches!(
                            step["event"]["op"].as_str(),
                            Some("read_overrides" | "write_overrides")
                        )
                    })
                })
                .filter_map(|case| case["source"].as_str())
                .filter(|source| source.contains("BoostOverrideTests"))
                .collect();
            assert_eq!(sources.len(), 3);
        }
        if subject == "payer" {
            let sources: std::collections::HashSet<_> = cases
                .iter()
                .filter_map(|c| c["source"].as_str())
                .filter(|s| s.starts_with("BoostPayerTests."))
                .collect();
            assert_eq!(sources.len(), 30);
        }
        if subject == "settings" {
            let sources: std::collections::HashSet<_> = cases
                .iter()
                .filter_map(|c| c["source"].as_str())
                .filter(|s| s.starts_with("FieldEditTests."))
                .collect();
            // musicindex ADR 0145 R-ABOUT-6 removed the app name test of FieldEditTests.
            assert_eq!(sources.len(), 5);
        }
        for c in cases {
            assert!(c["owner"].as_str().is_some_and(|v| !v.is_empty()));
            assert!(c["source"].as_str().is_some_and(|v| !v.is_empty()));
            let mut state = State::default();
            for (i, step) in c["steps"].as_array().unwrap().iter().enumerate() {
                let actual = if subject == "track-value" {
                    track_value_step(&step["event"])
                } else if subject == "routes" {
                    routes_step(&step["event"])
                } else if subject == "sheet" {
                    sheet_step(&step["event"])
                } else if subject == "history" {
                    history_step(&step["event"])
                } else if subject == "payer" {
                    payer_step(&step["event"])
                } else if subject == "settings" {
                    settings_step(&step["event"])
                } else {
                    state.apply(&step["event"])
                };
                let expected = if subject == "routes" {
                    routes_expected(&step["event"], &step["expected"])
                } else {
                    step["expected"].clone()
                };
                assert!(
                    equal(&actual, &expected),
                    "{subject} {} step {i}: actual {actual}, expected {}",
                    c["name"],
                    step["expected"]
                );
            }
        }
        println!("Rust boost: {} cases of {subject} passed", cases.len());
    }
}

use musicindex_api::boost::payer::{
    self, BoostFailure, BoostPartKind, BoostPartResult, BoostPaymentPath, BoostPaymentResult,
    BoostRetryPayment, PayerEffect, PayerInput, WalletOutcome, WalletPayment,
};
fn payer_records(v: &Value) -> Vec<record::BoostTlvRecord> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| record::BoostTlvRecord {
            tlv_type: text(r, "tlv_type").parse().unwrap(),
            value: text(r, "value"),
        })
        .collect()
}
fn payer_records_json(v: &[record::BoostTlvRecord]) -> Value {
    json!(
        v.iter()
            .map(|r| json!({"tlv_type":r.tlv_type.to_string(),"value":r.value}))
            .collect::<Vec<_>>()
    )
}
fn payer_failure(v: &Value) -> Option<BoostFailure> {
    Some(match v["type"].as_str()? {
        "wallet_error" => BoostFailure::WalletError {
            code: text(v, "code"),
            message: text(v, "message"),
        },
        "unsupported" => BoostFailure::Unsupported,
        "invalid_response" => BoostFailure::InvalidResponse,
        "not_sent" => BoostFailure::NotSent,
        "lightning_address" => BoostFailure::LightningAddress,
        t => panic!("unknown failure {t}"),
    })
}
fn payer_failure_json(v: &BoostFailure) -> Value {
    match v {
        BoostFailure::WalletError { code, message } => {
            json!({"type":"wallet_error","code":code,"message":message})
        }
        BoostFailure::Unsupported => json!({"type":"unsupported"}),
        BoostFailure::InvalidResponse => json!({"type":"invalid_response"}),
        BoostFailure::NotSent => json!({"type":"not_sent"}),
        BoostFailure::LightningAddress => json!({"type":"lightning_address"}),
    }
}
fn payer_retry(v: &Value) -> Option<BoostRetryPayment> {
    Some(match v["type"].as_str()? {
        "keysend" => BoostRetryPayment::Keysend {
            pubkey: text(v, "pubkey"),
            amount_msat: int(v, "amount_msat"),
            tlv_records: payer_records(&v["tlv_records"]),
        },
        "lightning_address" => BoostRetryPayment::LightningAddress {
            name: text(v, "name"),
            host: text(v, "host"),
            amount_msat: int(v, "amount_msat"),
            comment: text(v, "comment"),
            tlv_records: (!v["tlv_records"].is_null()).then(|| payer_records(&v["tlv_records"])),
            payer_name: read(&v["payer_name"]),
        },
        t => panic!("unknown retry {t}"),
    })
}
fn payer_retry_json(v: &BoostRetryPayment) -> Value {
    match v {
        BoostRetryPayment::Keysend {
            pubkey,
            amount_msat,
            tlv_records,
        } => {
            json!({"type":"keysend","pubkey":pubkey,"amount_msat":amount_msat,"tlv_records":payer_records_json(tlv_records)})
        }
        BoostRetryPayment::LightningAddress {
            name,
            host,
            amount_msat,
            comment,
            tlv_records,
            payer_name,
        } => {
            json!({"type":"lightning_address","name":name,"host":host,"amount_msat":amount_msat,"comment":comment,"tlv_records":tlv_records.as_deref().map(payer_records_json),"payer_name":payer_name})
        }
    }
}
fn payer_part(v: &Value) -> BoostPartResult {
    BoostPartResult::new(
        read(&v["name"]),
        if v["kind"] == "keysend" {
            BoostPartKind::Keysend
        } else {
            BoostPartKind::LightningAddress
        },
        int(v, "msat"),
        match v["result"].as_str().unwrap() {
            "confirmed" => BoostPaymentResult::Confirmed,
            "unknown" => BoostPaymentResult::Unknown,
            _ => BoostPaymentResult::Failed,
        },
        payer_failure(&v["failure"]),
        payer_retry(&v["retry"]),
        int(v, "attempts"),
        v["path"].as_str().map(|p| {
            if p == "keysend" {
                BoostPaymentPath::Keysend
            } else {
                BoostPaymentPath::Invoice
            }
        }),
    )
}
fn payer_part_json(v: &BoostPartResult) -> Value {
    json!({"name":v.name,"kind":if v.kind==BoostPartKind::Keysend {"keysend"} else {"lightning_address"},"msat":v.msat,"result":match v.result { BoostPaymentResult::Confirmed => "confirmed", BoostPaymentResult::Failed => "failed", BoostPaymentResult::Unknown => "unknown" },"failure":v.failure.as_ref().map(payer_failure_json),"retry":v.retry.as_ref().map(payer_retry_json),"attempts":v.attempts,"path":v.path.map(|p| if p==BoostPaymentPath::Keysend {"keysend"} else {"invoice"})})
}
fn payer_outcome(v: &Value) -> WalletOutcome {
    match v["type"].as_str().unwrap() {
        "paid" => WalletOutcome::Paid,
        "timeout" => WalletOutcome::Timeout,
        "unsupported" => WalletOutcome::Unsupported,
        "invalid_response" => WalletOutcome::InvalidResponse,
        "not_sent" => WalletOutcome::NotSent,
        "wallet_error" => WalletOutcome::WalletError {
            code: text(v, "code"),
            message: text(v, "message"),
        },
        t => panic!("unknown outcome {t}"),
    }
}
fn payer_step(e: &Value) -> Value {
    let (mut payer, mut effect) = if e["op"] == "pay" {
        let parts = e["parts"].as_array().unwrap().iter().map(|p| {
            let d=&p["destination"];
            let mut destination = payload(&json!({"title":"T","eventGuid":"e","blockGuid":"b","value":{"destinations":[d]}})).unwrap().destinations.remove(0);
            destination.name=read(&d["name"]); destination.custom_key=read(&d["customKey"]); destination.custom_value=read(&d["customValue"]);
            plan::BoostPart { destination, msat:int(p,"msat") }
        }).collect::<Vec<_>>();
        payer::BoostPayer::pay(
            &parts,
            &payload(&e["payload"]).unwrap(),
            int(e, "total_sats"),
            &read(&e["sender"]),
            &read(&e["context"]),
        )
    } else {
        payer::BoostPayer::retry(
            e["parts"]
                .as_array()
                .unwrap()
                .iter()
                .map(payer_part)
                .collect(),
        )
    };
    let mut requests = Vec::new();
    let mut calls = Vec::new();
    for _ in 0..100 {
        effect = match effect {
            PayerEffect::Fetch { url } => {
                requests.push(url.clone());
                if e["interrupt_at"] == "fetch" {
                    payer.step(PayerInput::WalletFailed)
                } else if let Some(r) = e["responses"].get(&url) {
                    payer.step(PayerInput::Fetched {
                        status: u16::try_from(int(r, "status")).unwrap(),
                        body: text(r, "body").into_bytes(),
                    })
                } else {
                    payer.step(PayerInput::FetchFailed)
                }
            }
            PayerEffect::Pay { payments } => {
                // The case calls use the NWC amount, which has a minimum of zero.
                calls.push(payments.into_iter().map(|p| match p {
                    WalletPayment::Keysend { pubkey, amount_msat, tlv_records } => json!({"type":"keysend","pubkey":pubkey,"amount_msat":amount_msat.max(0),"tlv_records":payer_records_json(&tlv_records)}),
                    WalletPayment::Invoice { invoice } => json!({"type":"invoice","invoice":invoice}),
                }).collect::<Vec<_>>());
                if e["interrupt_at"] == "pay" {
                    payer.step(PayerInput::FetchFailed)
                } else {
                    let w = &e["wallet"][calls.len() - 1];
                    payer.step(if w == "fails" {
                        PayerInput::WalletFailed
                    } else {
                        PayerInput::WalletAnswered {
                            outcomes: w.as_array().unwrap().iter().map(payer_outcome).collect(),
                        }
                    })
                }
            }
            PayerEffect::Finished { parts } => {
                if e["after_finished"] == true {
                    assert_eq!(
                        payer.step(PayerInput::WalletFailed),
                        PayerEffect::Finished {
                            parts: parts.clone()
                        }
                    );
                }
                return json!({"requests":requests,"calls":calls,"parts":parts.iter().map(payer_part_json).collect::<Vec<_>>(),"summary":payer::summary(&parts)});
            }
        };
    }
    panic!("payer did not finish")
}

use musicindex_api::boost::history::{
    self, BoostEntryKind, BoostEntryResult, BoostHistory, BoostHistoryEntry,
};
fn history_entry(v: &Value) -> BoostHistoryEntry {
    BoostHistoryEntry {
        id: text(v, "id"),
        date_seconds: int(v, "date_seconds"),
        kind: if v["kind"] == "auto" {
            BoostEntryKind::Auto
        } else {
            BoostEntryKind::Manual
        },
        title: text(v, "title"),
        artist: read(&v["artist"]),
        amount_sats: int(v, "amount_sats"),
        message: read(&v["message"]),
        parts: v["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(payer_part)
            .collect(),
    }
}
fn history_entry_json(e: &BoostHistoryEntry) -> Value {
    json!({"id":e.id,"date_seconds":e.date_seconds,"kind":if e.kind==BoostEntryKind::Auto {"auto"} else {"manual"},"title":e.title,"artist":e.artist,"amount_sats":e.amount_sats,"message":e.message,"parts":e.parts.iter().map(payer_part_json).collect::<Vec<_>>()})
}
fn history_entries(e: &Value) -> BoostHistory {
    BoostHistory::new(
        e["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(history_entry)
            .collect(),
    )
}
fn history_read_json(bytes: &[u8]) -> Value {
    let h = history::read_history(bytes);
    json!({"entries":h.history.entries().iter().map(history_entry_json).collect::<Vec<_>>(),"rewrite":h.rewrite})
}
fn history_step(e: &Value) -> Value {
    match e["op"].as_str().unwrap() {
        "read_history" => {
            let bytes = e["body_hex"].as_str().map_or_else(
                || text(e, "body").into_bytes(),
                |s| {
                    s.split_whitespace()
                        .map(|b| u8::from_str_radix(b, 16).unwrap())
                        .collect()
                },
            );
            history_read_json(&bytes)
        }
        "write_history" => {
            history::write_history(&history_entries(e)).map_or(Value::Null, |bytes| {
                let mut v = json!({"body":String::from_utf8(bytes.clone()).unwrap()});
                if e["roundtrip"] == true {
                    v["read"] = history_read_json(&bytes);
                }
                v
            })
        }
        "add" | "update" => {
            let mut h = history_entries(e);
            let entry = history_entry(&e["entry"]);
            if e["op"] == "add" {
                h.add(entry);
            } else {
                let before = h.entries().to_vec();
                let expected = before
                    .iter()
                    .map(|old| {
                        if old.id == entry.id {
                            entry.clone()
                        } else {
                            old.clone()
                        }
                    })
                    .collect::<Vec<_>>();
                h.update(entry);
                assert_eq!(h.entries(), expected);
            }
            json!(h.entries().iter().map(|e| &e.id).collect::<Vec<_>>())
        }
        "entry" => {
            let original = history_entry(&e["entry"]);
            let entry = original.replacing_parts(original.parts.clone());
            assert_eq!(entry, original);
            json!({"result":match entry.result() {BoostEntryResult::Confirmed=>"confirmed",BoostEntryResult::PartlyFailed=>"partly_failed",BoostEntryResult::Failed=>"failed",BoostEntryResult::NotKnownYet=>"not_known_yet"},"confirmed_sats":entry.confirmed_sats(),"has_retryable_parts":entry.has_retryable_parts(),"retryable_sats":entry.retryable_sats(),"result_words":history::result_words(&entry, Language::En),"result_line":history::result_line(&entry, Language::En)})
        }
        "merge" => {
            let list = |key: &str| {
                e[key]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(history_entry)
                    .collect()
            };
            let h = BoostHistory::merge(list("session"), list("loaded"));
            json!(h.entries().iter().map(|x| x.id.clone()).collect::<Vec<_>>())
        }
        "retryable" => {
            let entry = history_entry(&e["entry"]);
            json!({"parts":entry.parts.iter().map(BoostPartResult::is_retryable).collect::<Vec<_>>(),"count":entry.retryable_count()})
        }
        "retry_spent" => {
            let parts = |key: &str| -> Vec<BoostPartResult> {
                e[key].as_array().unwrap().iter().map(payer_part).collect()
            };
            json!(history::retry_spent_sats(&parts("old"), &parts("new")))
        }
        "part_texts" => {
            let p = payer_part(&e["part"]);
            json!({"mark":history::part_mark(p.result),"label":history::part_label(p.result, Language::En),"path":history::path_text(&p, Language::En),"reason":history::reason_text(&p, Language::En)})
        }
        "marks" => {
            assert_eq!(history::CAPACITY, 200);
            json!({"confirmed":history::entry_mark(BoostEntryResult::Confirmed),"partly_failed":history::entry_mark(BoostEntryResult::PartlyFailed),"failed":history::entry_mark(BoostEntryResult::Failed),"not_known_yet":history::entry_mark(BoostEntryResult::NotKnownYet)})
        }
        op => panic!("unknown history operation {op}"),
    }
}

#[test]
fn history_replacing_parts_keeps_fields() {
    let original = history_entry(
        &json!({"id":"11111111-1111-1111-1111-111111111111","date_seconds":1_700_000_000,"kind":"manual","title":"Track","artist":"Artist","amount_sats":100,"message":"Hello","parts":[{"name":"A","kind":"keysend","msat":100_000,"result":"failed","failure":null,"retry":null,"attempts":1,"path":null}]}),
    );
    let mut expected = original.clone();
    expected.parts[0].result = BoostPaymentResult::Confirmed;
    expected.parts[0].attempts = 2;
    assert_eq!(original.replacing_parts(expected.parts.clone()), expected);
    assert_eq!(original.parts[0].result, BoostPaymentResult::Failed);
}

fn special_number(v: &Value) -> f64 {
    match v.as_str() {
        Some("NaN") => f64::NAN,
        Some("∞") => f64::INFINITY,
        Some("-∞") => f64::NEG_INFINITY,
        _ => v.as_f64().unwrap(),
    }
}
fn float_json(v: f64) -> Value {
    if v.is_nan() {
        json!("NaN")
    } else if v == f64::INFINITY {
        json!("∞")
    } else if v == f64::NEG_INFINITY {
        json!("-∞")
    } else {
        json!(v)
    }
}
fn route_destination(v: &Value) -> LiveValueDestination {
    let address = text(v, "address");
    let kind = if v["type"] == "node" {
        DestinationKind::Node { pubkey: address }
    } else {
        let (name, host) = address.split_once('@').unwrap();
        DestinationKind::LightningAddress {
            name: name.into(),
            host: host.into(),
        }
    };
    LiveValueDestination {
        kind,
        name: v["name"].as_str().map(Into::into),
        split: special_number(&v["split"]),
        fee: boolean(v, "fee"),
        custom_key: v["customKey"].as_str().map(Into::into),
        custom_value: v["customValue"].as_str().map(Into::into),
    }
}
fn route_share(v: &Value) -> plan::BoostShare {
    plan::BoostShare {
        destination: route_destination(&v["destination"]),
        percent: special_number(&v["percent"]),
        msat: int(v, "msat"),
    }
}
fn share_json(s: &plan::BoostShare) -> Value {
    json!({"destination":destination_json(&s.destination),"percent":float_json(s.percent),"msat":s.msat})
}
fn row_json(r: &musicindex_api::boost::RouteRow) -> Value {
    json!({"share":share_json(&r.share),"name":r.name,"full_address":r.full_address,"short_address":r.short_address,"type_text":r.type_text,"shares_text":r.shares_text,"fee":r.fee,"fraction":float_json(r.fraction),"percentage_text":r.percentage_text,"sats_text":r.sats_text,"fee_text":r.fee_text})
}
fn routes_step(e: &Value) -> Value {
    let shares: Vec<_> = e["shares"]
        .as_array()
        .unwrap()
        .iter()
        .map(route_share)
        .collect();
    let r = musicindex_api::boost::BoostRoutes::new(&shares, Language::En);
    json!({"groups":r.groups.iter().map(|g| json!({"title":g.title,"empty_text":g.empty_text,"rows":g.rows.iter().map(row_json).collect::<Vec<_>>()})).collect::<Vec<_>>(),
    "segments":r.segments.iter().map(|s| json!({"name":s.name,"rows":s.rows.iter().map(row_json).collect::<Vec<_>>(),"is_other":s.is_other,"fraction":float_json(s.fraction),"fee":s.fee})).collect::<Vec<_>>(),"names_line":r.names_line,"accessibility_name":r.accessibility_name})
}
// The table stores each expected row in one location. Each list compares each row field.
fn routes_expected(e: &Value, expected: &Value) -> Value {
    let rows: Vec<_> = expected["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let mut row = r.clone();
            row["share"] =
                e["shares"][usize::try_from(r["share"].as_u64().unwrap()).unwrap()].clone();
            row
        })
        .collect();
    let mut result = expected.clone();
    result.as_object_mut().unwrap().remove("rows");
    for list in ["groups", "segments"] {
        for item in result[list].as_array_mut().unwrap() {
            item["rows"] = item["rows"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| rows[usize::try_from(i.as_u64().unwrap()).unwrap()].clone())
                .collect();
        }
    }
    result
}
fn sheet_step(e: &Value) -> Value {
    use musicindex_api::boost::sheet::{self, ManualBoostPreview};
    match e["op"].as_str().unwrap() {
        "routing_fee" => {
            let parts: Vec<_> = e["msats"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| plan::BoostPart {
                    destination: route_destination(&e["destination"]),
                    msat: v.as_i64().unwrap(),
                })
                .collect();
            json!(sheet::routing_fee_sats(&parts))
        }
        "preview" | "estimate" => {
            let ds: Vec<_> = e["destinations"]
                .as_array()
                .unwrap()
                .iter()
                .map(route_destination)
                .collect();
            let p = ManualBoostPreview::new(int(e, "amount_sats"), &ds, None);
            if e["op"] == "estimate" {
                json!(sheet::routing_fee_estimate(&p, Language::En))
            } else {
                json!({"shares":p.shares.iter().map(share_json).collect::<Vec<_>>(),"routing_fee_sats":p.routing_fee_sats})
            }
        }
        "send_button" => json!(sheet::send_button(
            &ManualBoostPreview::new(int(e, "amount_sats"), &[], None),
            Language::En
        )),
        "payments_footer" => {
            let target = if e["track"].is_object() {
                ManualBoostTarget::Station(track(&e["track"]).unwrap())
            } else {
                ManualBoostTarget::OnDemand {
                    title: text(e, "title"),
                    artist: String::new(),
                    payload: payload(&e["payload"]).unwrap(),
                }
            };
            json!(sheet::payments_footer(
                &target,
                &ManualBoostPreview::new(int(e, "amount_sats"), &[], None),
                Language::En
            ))
        }
        "auto_boost_settings_value" => json!(sheet::auto_boost_settings_value(
            boolean(e, "enabled"),
            int(e, "amount_sats"),
            Language::En
        )),
        "override_title" => json!(sheet::override_title(&read(&e["target"]), Language::En)),
        "override_value" => json!(sheet::override_value(
            read::<Option<BoostOverrideChoice>>(&e["choice"]).as_ref(),
            Language::En
        )),
        "auto_boost_footer" => json!(sheet::auto_boost_footer(Language::En)),
        "history_footer" => json!(sheet::history_footer(Language::En)),
        "amount_range_text" => json!(sheet::amount_range_text(Language::En)),
        "sats_label" => json!(sheet::sats_label(int(e, "msat"), Language::En)),
        "count_text" => {
            let unit = match text(e, "unit").as_str() {
                "sat" => CountUnit::Sat,
                "track" => CountUnit::Track,
                "release" => CountUnit::Release,
                "artist" => CountUnit::Artist,
                unit => panic!("unknown count unit {unit}"),
            };
            json!(status_text::count_text(int(e, "count"), unit, Language::En))
        }
        op => panic!("unknown sheet operation {op}"),
    }
}

fn track_value_step(e: &Value) -> Value {
    use musicindex_api::boost::track_value::{read_track_value, track_value_url};
    if text(e, "op") == "permitted" {
        return json!(musicindex_api::boost::overrides::on_demand_permitted(
            &text(e, "feed_guid"),
            serde_json::from_value(e["group"].clone()).unwrap_or_default(),
            e["private_medium"].as_str(),
            e["has_songs"].as_bool(),
            e["episodes_without_songs"].as_bool().unwrap(),
            e["is_known_song"].as_bool().unwrap_or_default()
        ));
    }
    if text(e, "op") == "url" {
        return json!(track_value_url(
            &text(e, "base"),
            &text(e, "feed_guid"),
            &text(e, "track_guid"),
            serde_json::from_value(e["group"].clone()).unwrap_or_default()
        ));
    }
    read_track_value(text(e, "bytes").as_bytes(), &text(e, "play_id")).map_or(Value::Null, |v| {
        json!({"play":{"title":v.title,"feed_guid":v.feed_guid,"item_guid":v.item_guid,
            "feed_title":v.feed_title,"play_id":v.play_id,"destinations":v.destinations.iter().map(destination_json).collect::<Vec<_>>()},
            "payload":v.payload.as_ref().map(payload_json),"has_value":v.has_value(),"has_songs":v.has_songs})
    })
}

#[test]
fn episode_song_cases() {
    use musicindex_api::boost::{episode_songs::EpisodeSongs, track_value::read_track_value};

    let file: Value =
        serde_json::from_str(include_str!("../cases/boost/episode-songs-cases.json")).unwrap();
    for case in file["cases"].as_array().unwrap() {
        assert!(
            case["owner"]
                .as_str()
                .is_some_and(|owner| !owner.is_empty())
        );
        let episode = json!({"data": case["episode"]});
        let mut value = read_track_value(&serde_json::to_vec(&episode).unwrap(), "play").unwrap();
        if let Some(count) = case["extra_songs"].as_u64() {
            value
                .splits
                .extend((0..u32::try_from(count).unwrap()).map(|i| {
                    use musicindex_api::boost::track_value::{EpisodeSplit, EpisodeSplitTarget};
                    EpisodeSplit {
                        start: f64::from(i),
                        duration: None,
                        percentage: 100.0,
                        target: EpisodeSplitTarget::Remote {
                            feed_guid: "album".into(),
                            item_guid: format!("song-{i}"),
                        },
                    }
                }));
        }
        let mut songs = EpisodeSongs::new("https://node.example", value);
        for (i, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let event = &step["event"];
            let actual = match &mut songs {
                Some(songs) => episode_song_step(songs, event),
                None => Value::Null,
            };
            assert_eq!(actual, step["expected"], "{} step {i}", case["name"]);
        }
    }
}

fn episode_song_step(
    songs: &mut musicindex_api::boost::episode_songs::EpisodeSongs,
    event: &Value,
) -> Value {
    use musicindex_api::{
        ListEffect, NodeOptions, boost::episode_songs::EpisodeSongsEvent as Event,
    };

    let position = || number(event, "position");
    let language = || Language::from_tag(event["language"].as_str().unwrap_or("en"));
    let request = || event["request"].as_u64().unwrap();
    let now_ms = || event["now_ms"].as_u64().unwrap_or_default();
    let input = match event["op"].as_str().unwrap() {
        "options" => Event::NodeOptions {
            options: NodeOptions {
                track_batch: boolean(event, "track_batch"),
                ..NodeOptions::default()
            },
        },
        "open" => Event::Open,
        "position" => Event::Position {
            position: position(),
        },
        "sheet" => Event::SheetOpened {
            position: position(),
        },
        "response" => Event::Response {
            request: request(),
            status: u16::try_from(int(event, "status")).unwrap(),
            retry_after: event["retry_after"].as_str().map(str::to_owned),
            body: if let Some(raw) = event["raw"].as_str() {
                raw.as_bytes().to_vec()
            } else {
                serde_json::to_vec(&episode_song_response(event)).unwrap()
            },
            now_ms: now_ms(),
        },
        "network_failed" => Event::NetworkFailed { request: request() },
        "clock" => Event::Clock { now_ms: now_ms() },
        "resume" => Event::AppResumed { now_ms: now_ms() },
        "pause" => Event::AppPaused,
        "songs" => {
            return json!(
                songs
                    .songs(language())
                    .into_iter()
                    .map(|song| {
                        json!([
                            song.split,
                            song.start,
                            song.state,
                            song.title,
                            song.artist,
                            song.image_url,
                            song.is_title_unknown
                        ])
                    })
                    .collect::<Vec<_>>()
            );
        }
        "ranges" => return json!(songs.ranges()),
        "transport" => {
            return json!([
                songs.previous(position()),
                songs.next(position(), event["duration"].as_f64())
            ]);
        }
        "current" => {
            return json!([
                songs.current_index(position()),
                songs.button_text(position(), language())
            ]);
        }
        "marks" => return json!(songs.marks(event["duration"].as_f64())),
        "shown" => {
            return songs.shown_song(position()).map_or(Value::Null, |song| {
                json!([song.title, song.artist, song.image_url])
            });
        }
        "boost" | "boost_preview" => return episode_boost_case(songs, event),
        "song_payment" => {
            use musicindex_api::boost::episode_songs::EpisodeSongPayment;
            return match songs.song_payment(
                event["split"].as_u64().unwrap().try_into().unwrap(),
                "visit",
            ) {
                EpisodeSongPayment::Reading => json!("reading"),
                EpisodeSongPayment::Unknown => json!("unknown"),
                EpisodeSongPayment::Failed => json!("failed"),
                EpisodeSongPayment::Known { payload, show } => json!({
                    "state": "known", "title": payload.title, "event_guid": payload.event_guid,
                    "block_guid": payload.block_guid, "show": show,
                    "song_percentage": payload.episode_part.unwrap().song_percentage
                }),
            };
        }
        op => panic!("Unexpected operation {op}"),
    };
    let effects: Vec<_> = songs
        .update(input)
        .into_iter()
        .map(|effect| match effect {
            ListEffect::Send { request, url, body } => {
                let mut body = body.map(|body| serde_json::from_str::<Value>(&body).unwrap());
                if event["batch_summary"].as_bool() == Some(true) {
                    let tracks = body.as_ref().unwrap()["tracks"].as_array().unwrap();
                    body = Some(json!([tracks.len(), tracks.first(), tracks.last()]));
                }
                json!({"request": request, "url": url, "body": body})
            }
            ListEffect::WakeAt { at_ms } => json!({"wake_at": at_ms}),
        })
        .collect();
    json!(effects)
}

fn episode_song_response(event: &Value) -> Value {
    let track = |input: &Value| {
        let mut output = input.clone();
        if let Some(fields) = output.as_object_mut() {
            for (key, value) in [
                ("explicit", json!(false)),
                ("created_at", json!(0)),
                ("updated_at", json!(0)),
            ] {
                fields.entry(key).or_insert(value);
            }
        }
        output
    };
    if let Some(batch) = event["batch"].as_array() {
        let rows: Vec<_> = batch.iter().map(|row| {
            json!({"feed_guid": row[0], "track_guid": row[1], "track": track(&row[2]), "superseded_by": row[3]})
        }).collect();
        json!({"data": rows, "pagination": {"has_more": false}, "meta": {"api_version": "v1", "node_pubkey": "node"}})
    } else if let Some(body) = event.get("body") {
        body.clone()
    } else {
        json!({"data": track(&event["track"]), "superseded_by": event["superseded_by"]})
    }
}

fn episode_boost_case(
    songs: &musicindex_api::boost::episode_songs::EpisodeSongs,
    event: &Value,
) -> Value {
    use musicindex_api::boost::{ManualBoostPreview, episode_songs::EpisodeBoost, sheet};

    let language = Language::from_tag(event["language"].as_str().unwrap_or("en"));
    let (target, show, note) = match songs.boost(number(event, "position"), "play", language) {
        EpisodeBoost::Ready { target, show, note } => (target, show, note),
        EpisodeBoost::Reading => return json!("reading"),
        EpisodeBoost::Failed => return json!("failed"),
    };
    let Some(ManualBoostTarget::OnDemand { payload, .. }) = &target else {
        return json!({"title": null, "note": note});
    };
    let amount = event["amount_sats"].as_i64().unwrap_or(1_000);
    let preview =
        ManualBoostPreview::new(amount, &payload.destinations, payload.episode_part.as_ref());
    if event["op"] == "boost_preview" {
        assert_eq!(preview.unpaid_sats + preview.sent_sats, preview.amount_sats);
        return json!({
            "amount_sats": preview.amount_sats,
            "unpaid_sats": preview.unpaid_sats,
            "sent_sats": preview.sent_sats,
            "unpaid_part": sheet::unpaid_part(&preview, language),
            "send_button": sheet::send_button(&preview, language),
            "payments_footer": sheet::payments_footer(target.as_ref().unwrap(), &preview, language),
        });
    }
    let shares: Vec<_> = preview
        .shares
        .iter()
        .map(|share| json!([share.destination.name, share.percent, share.msat]))
        .collect();
    let BoostDecision::Pay { parts, .. } =
        plan::decide_manual(amount, target.as_ref(), &BoostPairing::default())
    else {
        panic!("The boost has no payable parts");
    };
    let moment = PlayMoment {
        play_id: payload.event_guid.clone(),
        item_id: "episode".into(),
        played_seconds: 10.0,
        duration_seconds: Some(10.0),
    };
    let BoostDecision::Pay {
        parts: automatic, ..
    } = plan::decide_on_demand(
        true,
        &AutoBoostAmount::Amount { sats: amount },
        Some(payload),
        &[],
        &SpendingLimit {
            daily: limit::DEFAULT_DAILY_LIMIT,
            spent_sats: 0,
            day: "day".into(),
        },
        "day",
        &moment,
        0,
        None,
    )
    else {
        panic!("The automatic boost has no payable parts");
    };
    assert_eq!(parts, automatic);
    let context = BoostContext {
        action: record::BoostAction::Boost,
        uuid: "uuid".into(),
        show,
        song_feed_title: None,
        feed: None,
        position_seconds: None,
    };
    let sender = BoostSender {
        message: None,
        sender_name: None,
        app_name: "Rainbrook".into(),
        app_version: None,
    };
    let record: Value = serde_json::from_str(&record::boost_record_json(
        &parts[0], payload, amount, &sender, &context,
    ))
    .unwrap();
    json!({
        "title": payload.title, "note": note, "shares": shares,
        "parts": parts.iter().map(|part| part.msat).collect::<Vec<_>>(),
        "fee": preview.routing_fee_sats,
        "record": [record["episode"], record["podcast"], record["guid"], record["episode_guid"]],
    })
}
