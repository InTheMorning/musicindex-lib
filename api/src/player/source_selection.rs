//! The source selection of the player (musicindex ADR 0165 R-SELECT-2).

use musicindex_feed::{CandidateKind, MediaCandidate, MediaKind, PlayableTypes, filter_candidates};
use musicindex_language::{Language, Message, Value};
use std::collections::{HashMap, HashSet};

/// The item that plays
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionItem {
    Track,
    LiveItem,
    TypedStation,
}

/// The group of a source entry
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceGroup {
    Format,
    Version,
}

/// A source entry in the player menu
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceEntry {
    pub group: SourceGroup,
    pub kind: MediaKind,
    pub label: String,
    pub is_current: bool,
    pub candidate: MediaCandidate,
}

/// The source menu and source line of the player
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceSelection {
    pub entries: Vec<SourceEntry>,
    pub shows_control: bool,
    pub current_label: Option<String>,
    pub formats_title: String,
    pub versions_title: String,
}

/// The start and kept positions for a selected source.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectionStart {
    /// The source starts at this position. `None` means the live position.
    pub start: Option<f64>,
    /// The app keeps this position for the next source selection.
    pub kept_position: Option<f64>,
}

/// Gives the source menu for a track, a live item or a typed station
#[must_use]
pub fn source_selection(
    item: SelectionItem,
    candidates: &[MediaCandidate],
    versions: &[MediaCandidate],
    playable: &PlayableTypes,
    current_url: Option<&str>,
    language: Language,
) -> SourceSelection {
    let entries = if item == SelectionItem::TypedStation {
        typed_entries(candidates, playable, current_url, language)
    } else {
        let mut formats = group_entries(
            SourceGroup::Format,
            candidates.to_vec(),
            playable,
            current_url,
            |candidate, kind| format_label(candidate, kind, language),
        );
        append_to_equal_labels(&mut formats, |entry| {
            bitrate_label(&entry.candidate, language)
        });
        append_to_equal_labels(&mut formats, |entry| {
            title(&entry.candidate).map(str::to_owned)
        });
        number_equal_labels(&mut formats);

        let mut versions = group_entries(
            SourceGroup::Version,
            versions.to_vec(),
            playable,
            current_url,
            |candidate, _| version_label(candidate),
        );
        append_to_equal_labels(&mut versions, |entry| {
            Some(format_label(&entry.candidate, entry.kind, language))
        });
        append_to_equal_labels(&mut versions, |entry| {
            bitrate_label(&entry.candidate, language)
        });
        number_equal_labels(&mut versions);

        formats.extend(versions);
        formats
    };
    let shows_control = entries.len() >= 2;
    let current_label = entries
        .iter()
        .find(|entry| shows_control && entry.is_current)
        .map(|entry| entry.label.clone());
    SourceSelection {
        entries,
        shows_control,
        current_label,
        formats_title: language.text(Message::PlayerSourceFormats, &[]),
        versions_title: language.text(Message::PlayerSourceVersions, &[]),
    }
}

/// Gives the start and kept positions for the selected source.
/// `position` is the play position of the source that plays.
/// `kept_position` is the value from the last selection. It is `None` when no version plays.
///
/// A track format starts at the kept position or at `position`. It clears the kept position.
/// A track version starts at zero. It keeps the track position.
/// A live item or typed station gives no start or kept position.
#[must_use]
pub fn selection_start(
    item: SelectionItem,
    group: SourceGroup,
    position: f64,
    kept_position: Option<f64>,
) -> SelectionStart {
    let main = kept_position.unwrap_or(position);
    match (item, group) {
        (SelectionItem::Track, SourceGroup::Format) => SelectionStart {
            start: Some(main),
            kept_position: None,
        },
        (SelectionItem::Track, SourceGroup::Version) => SelectionStart {
            start: Some(0.0),
            kept_position: Some(main),
        },
        (SelectionItem::LiveItem | SelectionItem::TypedStation, _) => SelectionStart {
            start: None,
            kept_position: None,
        },
    }
}

fn typed_entries(
    candidates: &[MediaCandidate],
    playable: &PlayableTypes,
    current_url: Option<&str>,
    language: Language,
) -> Vec<SourceEntry> {
    let has_alternate = candidates
        .iter()
        .any(|c| c.kind == CandidateKind::Alternate);
    let (alternate, primary): (Vec<_>, Vec<_>) =
        candidates
            .iter()
            .enumerate()
            .partition(|(index, candidate)| {
                candidate.kind == CandidateKind::Alternate || (!has_alternate && *index == 1)
            });
    [
        (primary, Message::PlayerSourceStream),
        (alternate, Message::PlayerSourceAlternateStream),
    ]
    .into_iter()
    .flat_map(|(group, message)| {
        group_entries(
            SourceGroup::Format,
            group
                .into_iter()
                .map(|(_, candidate)| candidate.clone())
                .collect(),
            playable,
            current_url,
            |_, _| language.text(message, &[]),
        )
    })
    .collect()
}

fn group_entries(
    group: SourceGroup,
    candidates: Vec<MediaCandidate>,
    playable: &PlayableTypes,
    current_url: Option<&str>,
    label: impl Fn(&MediaCandidate, MediaKind) -> String,
) -> Vec<SourceEntry> {
    filter_candidates(candidates, playable)
        .into_iter()
        .map(|candidate| {
            let kind = candidate.media_kind();
            let label = label(&candidate, kind);
            let is_current =
                current_url.is_some_and(|url| candidate.sources.iter().any(|source| source == url));
            SourceEntry {
                group,
                kind,
                label,
                is_current,
                candidate,
            }
        })
        .collect()
}

fn title(candidate: &MediaCandidate) -> Option<&str> {
    candidate
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
}

fn version_label(candidate: &MediaCandidate) -> String {
    if let Some(title) = title(candidate) {
        return title.to_owned();
    }
    let rel = candidate.rel.as_deref().unwrap_or_default().trim();
    let mut chars = rel.chars();
    chars
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(chars)
        .collect()
}

fn format_label(candidate: &MediaCandidate, kind: MediaKind, language: Language) -> String {
    let message = match kind {
        MediaKind::Audio => Message::PlayerSourceAudio,
        MediaKind::Video => Message::PlayerSourceVideo,
    };
    let mut label = language.text(message, &[]);
    let part = if let Some(height) = candidate
        .height
        .filter(|height| kind == MediaKind::Video && *height > 0)
    {
        Some(language.text(
            Message::PlayerSourceHeight,
            &[("height", Value::Text(&height.to_string()))],
        ))
    } else {
        format_name(candidate).map(str::to_owned)
    };
    if let Some(part) = part {
        label.push_str(" · ");
        label.push_str(&part);
    }
    label
}

fn format_name(candidate: &MediaCandidate) -> Option<&'static str> {
    let mime = candidate.mime_type.as_deref().unwrap_or_default();
    let mime = mime
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let name = match mime.as_str() {
        "audio/mpeg" | "audio/mp3" | "audio/x-mp3" => "MP3",
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => "M4A",
        "audio/aac" | "audio/aacp" | "audio/x-aac" => "AAC",
        "audio/opus" => "Opus",
        "audio/ogg" | "video/ogg" | "application/ogg" => "Ogg",
        "audio/flac" | "audio/x-flac" => "FLAC",
        "audio/wav" | "audio/wave" | "audio/x-wav" | "audio/vnd.wave" => "WAV",
        "audio/webm" | "video/webm" => "WebM",
        "video/mp4" | "application/mp4" => "MP4",
        "video/m4v" | "video/x-m4v" => "M4V",
        "video/quicktime" => "MOV",
        "application/vnd.apple.mpegurl"
        | "application/x-mpegurl"
        | "audio/mpegurl"
        | "audio/x-mpegurl" => "HLS",
        _ => match candidate.source_extension()?.to_ascii_lowercase().as_str() {
            "mp3" => "MP3",
            "m4a" => "M4A",
            "aac" => "AAC",
            "opus" => "Opus",
            "ogg" | "oga" | "ogv" => "Ogg",
            "flac" => "FLAC",
            "wav" => "WAV",
            "webm" => "WebM",
            "mp4" => "MP4",
            "m4v" => "M4V",
            "mov" => "MOV",
            "m3u8" => "HLS",
            _ => return None,
        },
    };
    Some(name)
}

fn bitrate_label(candidate: &MediaCandidate, language: Language) -> Option<String> {
    let rate = candidate.bitrate.filter(|rate| *rate > 0)?;
    let rate = format!("{}.{:03}", rate / 1000, rate % 1000);
    Some(language.text(
        Message::PlayerSourceBitrate,
        &[(
            "rate",
            Value::Text(rate.trim_end_matches('0').trim_end_matches('.')),
        )],
    ))
}

fn append_to_equal_labels(
    entries: &mut [SourceEntry],
    part: impl Fn(&SourceEntry) -> Option<String>,
) {
    let mut counts = HashMap::new();
    for entry in &*entries {
        *counts.entry(entry.label.clone()).or_insert(0) += 1;
    }
    for entry in entries {
        if counts[&entry.label] > 1
            && let Some(part) = part(entry)
        {
            entry.label.push_str(" · ");
            entry.label.push_str(&part);
        }
    }
}

fn number_equal_labels(entries: &mut [SourceEntry]) {
    let mut reserved: HashSet<_> = entries.iter().map(|entry| entry.label.clone()).collect();
    let mut counts = HashMap::new();
    for entry in entries {
        let count = counts.entry(entry.label.clone()).or_insert(0);
        *count += 1;
        if *count == 1 {
            continue;
        }
        loop {
            let label = format!("{} ({count})", entry.label);
            if reserved.insert(label.clone()) {
                entry.label = label;
                break;
            }
            *count += 1;
        }
    }
}
