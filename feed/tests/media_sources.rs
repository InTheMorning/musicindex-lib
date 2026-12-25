//! Runs the media source cases of musicindex ADR 0150.

use musicindex_feed::{
    AlternateInput, CandidateKind, EnclosureInput, ItemMedia, MediaCandidate, MediaKind,
    NO_AUDIO_SECONDS, PlayableTypes, SourceAction, SourceFailure, SourceInput, SourceTrial,
    alternate_sources, filter_candidates, media_candidates, media_versions, read_values,
    selected_candidates,
};
use serde_json::{Value, json};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap()
}

fn strings(value: &Value) -> Vec<String> {
    list(value)
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect()
}

fn optional_text(value: &Value, key: &str) -> Option<String> {
    (!value[key].is_null()).then(|| text(value, key).to_owned())
}

fn list(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn item(value: &Value) -> ItemMedia {
    let enclosure = &value["enclosure"];
    ItemMedia {
        enclosure: (!enclosure.is_null()).then(|| EnclosureInput {
            url: text(enclosure, "url").to_owned(),
            mime_type: optional_text(enclosure, "mime_type"),
        }),
        alternates: list(&value["alternates"])
            .iter()
            .map(|alternate| AlternateInput {
                mime_type: optional_text(alternate, "mime_type"),
                sources: strings(&alternate["sources"]),
                rel: optional_text(alternate, "rel"),
                title: optional_text(alternate, "title"),
                bitrate: alternate["bitrate"].as_i64(),
                height: alternate["height"].as_i64(),
                lang: optional_text(alternate, "lang"),
                codecs: optional_text(alternate, "codecs"),
                default: alternate["default"].as_bool().unwrap(),
            })
            .collect(),
    }
}

fn candidate(value: &Value) -> MediaCandidate {
    MediaCandidate {
        kind: match text(value, "kind") {
            "default_alternate" => CandidateKind::DefaultAlternate,
            "enclosure" => CandidateKind::Enclosure,
            "alternate" => CandidateKind::Alternate,
            value => panic!("Unknown media candidate type {value}."),
        },
        mime_type: optional_text(value, "mime_type"),
        sources: strings(&value["sources"]),
        title: optional_text(value, "title"),
        bitrate: value["bitrate"].as_i64(),
        height: value["height"].as_i64(),
        lang: optional_text(value, "lang"),
        codecs: optional_text(value, "codecs"),
        rel: optional_text(value, "rel"),
    }
}

fn candidates(value: &Value) -> Vec<MediaCandidate> {
    list(value).iter().map(candidate).collect()
}

fn failure(value: &Value) -> SourceFailure {
    match text(value, "kind") {
        "http" => SourceFailure::Http {
            status: u16::try_from(value["status"].as_u64().unwrap()).unwrap(),
        },
        "transport" => SourceFailure::Transport,
        "refused" => SourceFailure::Refused,
        "undecodable" => SourceFailure::Undecodable,
        "no_audio" => SourceFailure::NoAudio,
        value => panic!("Unknown `SourceFailure` type {value}."),
    }
}

fn failure_json(failure: &SourceFailure) -> Value {
    match failure {
        SourceFailure::Http { status } => json!({"kind": "http", "status": status}),
        SourceFailure::Transport => json!({"kind": "transport"}),
        SourceFailure::Refused => json!({"kind": "refused"}),
        SourceFailure::Undecodable => json!({"kind": "undecodable"}),
        SourceFailure::NoAudio => json!({"kind": "no_audio"}),
    }
}

fn input(value: &Value) -> SourceInput {
    match text(value, "kind") {
        "start" => SourceInput::Start,
        "failed" => SourceInput::Failed(failure(&value["failure"])),
        "audio_started" => SourceInput::AudioStarted,
        "try_same_source" => SourceInput::TrySameSource,
        "recovery_ended" => SourceInput::RecoveryEnded,
        value => panic!("Unknown `SourceInput` type {value}."),
    }
}

fn action_json(action: SourceAction) -> Value {
    match action {
        SourceAction::Try {
            candidate,
            source,
            url,
            mime_type,
            no_audio_seconds,
            media_kind,
        } => {
            assert_eq!(no_audio_seconds, NO_AUDIO_SECONDS);
            json!({"kind": "try", "candidate": candidate, "source": source, "url": url,
                   "mime_type": mime_type, "no_audio_seconds": no_audio_seconds,
                   "media_kind": if media_kind == MediaKind::Video { "video" } else { "audio" }})
        }
        SourceAction::LoadError { last } => {
            json!({"kind": "load_error", "last": last.as_ref().map(failure_json)})
        }
        SourceAction::Keep => json!({"kind": "keep"}),
    }
}

fn label(case: &Value) -> String {
    let [name, owner, source] = ["name", "owner", "source"].map(|key| text(case, key));
    assert!(!name.is_empty() && !owner.is_empty() && !source.is_empty());
    format!("{name} ({owner}, {source})")
}

#[test]
fn media_source_cases() {
    let file: Value =
        serde_json::from_str(include_str!("../cases/media-source-cases.json")).unwrap();
    for key in ["owner", "source", "format"] {
        assert_ne!(text(&file, key), "");
    }
    let candidate_cases = list(&file["candidates"]);
    let trial_cases = list(&file["trials"]);
    assert!(!candidate_cases.is_empty() && !trial_cases.is_empty());
    for case in candidate_cases {
        let label = label(case);
        let playable = if case["playable_types"].is_null() {
            PlayableTypes::Any
        } else {
            PlayableTypes::Only(strings(&case["playable_types"]))
        };
        assert_eq!(
            media_candidates(&item(&case["item"]), &playable),
            candidates(&case["expected"]),
            "{label}"
        );
    }
    for case in list(&file["versions"]) {
        let item = item(&case["item"]);
        let playable = PlayableTypes::Only(strings(&case["playable_types"]));
        assert_eq!(
            media_candidates(&item, &playable),
            candidates(&case["candidates"]),
            "{}",
            label(case)
        );
        assert_eq!(
            media_versions(&item, &playable),
            candidates(&case["expected"]),
            "{}",
            label(case)
        );
    }
    let filter_cases = list(&file["filters"]);
    assert_ne!(filter_cases.len(), 0);
    for case in filter_cases {
        let label = label(case);
        let types = strings(&case["playable_types"]);
        let playable = if types.is_empty() {
            PlayableTypes::Any
        } else {
            PlayableTypes::Only(types)
        };
        assert_eq!(
            filter_candidates(candidates(&case["candidates"]), &playable),
            candidates(&case["expected"]),
            "{label}"
        );
    }
    for case in trial_cases {
        let label = label(case);
        let candidates = candidates(&case["candidates"]);
        let candidates = case.get("selected").map_or_else(
            || candidates.clone(),
            |selected| selected_candidates(&candidates, &candidate(selected)),
        );
        let mut trial = SourceTrial::new(candidates);
        for (index, step) in list(&case["steps"]).iter().enumerate() {
            assert_eq!(
                action_json(trial.step(input(&step["input"]))),
                step["expected"],
                "{label} Step {}.",
                index + 1
            );
        }
    }
}

#[test]
fn parsed_track_media() {
    let feed = read_values(
        r#"<rss version="2.0" xmlns:podcast="https://podcastindex.org/namespace/1.0">
        <channel><item>
          <enclosure url="https://media.example/main" type="audio/mpeg" length="1"/>
          <podcast:alternateEnclosure type="audio/ogg" default="true">
            <podcast:source uri="https://media.example/first"/>
            <podcast:source uri="https://media.example/mirror"/>
          </podcast:alternateEnclosure>
          <podcast:alternateEnclosure type="audio/flac" url="https://media.example/legacy"/>
        </item></channel></rss>"#,
    )
    .unwrap();
    let mut track = feed.tracks.into_iter().next().unwrap();
    track.alternate_enclosures.reverse();

    let media = ItemMedia::from_track(&track);
    assert_eq!(
        media.enclosure.as_ref().unwrap().url,
        "https://media.example/main"
    );
    assert_eq!(media.alternates.len(), 2);
    assert!(media.alternates[0].default);
    assert_eq!(
        media.alternates[0].sources,
        [
            "https://media.example/first",
            "https://media.example/mirror"
        ]
    );
    assert!(!media.alternates[1].default);
    assert_eq!(
        media.alternates[1].sources,
        ["https://media.example/legacy"]
    );
    assert_eq!(
        media_candidates(&media, &PlayableTypes::Any)
            .iter()
            .map(|candidate| candidate.kind)
            .collect::<Vec<_>>(),
        [
            CandidateKind::DefaultAlternate,
            CandidateKind::Enclosure,
            CandidateKind::Alternate
        ]
    );
}

#[test]
fn alternate_source_inputs() {
    assert_eq!(
        alternate_sources(
            Some("https://media.example/fallback"),
            [
                "https://media.example/first",
                "https://media.example/second"
            ],
        ),
        [
            "https://media.example/first",
            "https://media.example/second"
        ]
    );
    assert_eq!(
        alternate_sources(Some("https://media.example/fallback"), []),
        ["https://media.example/fallback"]
    );
    assert_eq!(alternate_sources(None, []), Vec::<String>::new());
}
