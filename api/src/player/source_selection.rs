//! The source selection of the player (musicindex ADR 0165 R-SELECT-2).

use musicindex_feed::{CandidateKind, MediaCandidate, MediaKind, PlayableTypes, filter_candidates};
use musicindex_language::{Language, Message, Value};
use musicindex_stream::hls_master_playlist::HlsVariant;
use std::collections::{HashMap, HashSet};

use super::Quality;

/// The item that plays
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionItem {
    Track,
    LiveItem,
    TypedStation,
    FeedStation,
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

/// A quality entry in the player menu
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualityEntry {
    pub label: String,
    pub is_current: bool,
    pub variant: Option<HlsVariant>,
}

/// The source menu and source line of the player
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceSelection {
    pub entries: Vec<SourceEntry>,
    pub shows_control: bool,
    pub current_label: Option<String>,
    pub formats_title: String,
    pub versions_title: String,
    pub quality_title: String,
    pub quality_entries: Vec<QualityEntry>,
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
    quality: Option<(&Quality, &[HlsVariant])>,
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
        number_equal_labels(formats.iter_mut().map(|entry| &mut entry.label));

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
        number_equal_labels(versions.iter_mut().map(|entry| &mut entry.label));

        formats.extend(versions);
        formats
    };
    let quality_entries = quality
        .filter(|_| item != SelectionItem::Track)
        .map_or_else(Vec::new, |(quality, variants)| {
            quality_entries(quality, variants, language)
        });
    let shows_control = entries.len() >= 2 || !quality_entries.is_empty();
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
        quality_title: language.text(Message::PlayerSourceQuality, &[]),
        quality_entries,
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
        (SelectionItem::LiveItem | SelectionItem::TypedStation | SelectionItem::FeedStation, _) => {
            SelectionStart {
                start: None,
                kept_position: None,
            }
        }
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
        Some(height_label(height, language))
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
    Some(rate_label(
        rate.trim_end_matches('0').trim_end_matches('.'),
        language,
    ))
}

fn rate_label(rate: &str, language: Language) -> String {
    language.text(Message::PlayerSourceBitrate, &[("rate", Value::Text(rate))])
}

fn height_label(height: i64, language: Language) -> String {
    language.text(
        Message::PlayerSourceHeight,
        &[("height", Value::Text(&height.to_string()))],
    )
}

fn quality_entries(
    quality: &Quality,
    variants: &[HlsVariant],
    language: Language,
) -> Vec<QualityEntry> {
    let mut seen = HashSet::new();
    let mut distinct: Vec<_> = variants
        .iter()
        .filter(|variant| seen.insert(variant.quality_key()))
        .collect();
    if distinct.len() < 2 {
        return Vec::new();
    }
    distinct.sort_by_key(|variant| std::cmp::Reverse(variant.bandwidth));

    let selected = quality.selected_variant(variants);
    let mut entries: Vec<_> = distinct
        .iter()
        .map(|&variant| QualityEntry {
            label: quality_label(variant, &distinct, language),
            is_current: selected == Some(variant),
            variant: Some(variant.clone()),
        })
        .collect();
    number_equal_labels(entries.iter_mut().map(|entry| &mut entry.label));
    entries.insert(
        0,
        QualityEntry {
            label: language.text(Message::PlayerSourceUsualQuality, &[]),
            is_current: selected.is_none(),
            variant: None,
        },
    );
    entries
}

fn quality_label(variant: &HlsVariant, distinct: &[&HlsVariant], language: Language) -> String {
    let bitrate = || {
        let bandwidth = variant.average_bandwidth.unwrap_or(variant.bandwidth);
        let rate = bandwidth / 1000 + i64::from(bandwidth % 1000 >= 500);
        rate_label(&rate.to_string(), language)
    };
    let same_height = distinct
        .iter()
        .any(|other| other.height == variant.height && other.bandwidth != variant.bandwidth);
    let mut label = variant
        .height
        .map_or_else(bitrate, |height| height_label(height, language));
    if variant.height.is_some() && same_height {
        label.push_str(" · ");
        label.push_str(&bitrate());
    }
    if distinct
        .iter()
        .filter(|other| other.bandwidth == variant.bandwidth)
        .count()
        > 1
        && let Some(codec) = variant
            .codecs
            .as_deref()
            .and_then(|codecs| codec_name(codecs, variant.height.is_some()))
    {
        label.push_str(" · ");
        label.push_str(codec);
    }
    label
}

fn codec_name(codecs: &str, video: bool) -> Option<&str> {
    let mut unknown = None;
    for codec in codecs
        .split(',')
        .map(str::trim)
        .filter(|codec| !codec.is_empty())
    {
        let prefix = codec.split_once('.').map_or(codec, |(prefix, _)| prefix);
        let (name, is_video) = match prefix {
            "mp4a" => (
                match codec {
                    "mp4a.40.2" => "AAC",
                    "mp4a.40.5" | "mp4a.40.29" => "HE-AAC",
                    "mp4a.40.34" => "MP3",
                    _ => prefix,
                },
                false,
            ),
            "ac-3" => ("AC-3", false),
            "ec-3" => ("E-AC-3", false),
            "flac" | "fLaC" => ("FLAC", false),
            "opus" | "Opus" => ("Opus", false),
            "avc1" | "avc3" => ("H.264", true),
            "hvc1" | "hev1" => ("HEVC", true),
            "av01" => ("AV1", true),
            "vp09" => ("VP9", true),
            _ => {
                unknown.get_or_insert(prefix);
                continue;
            }
        };
        if video == is_video {
            return Some(name);
        }
    }
    unknown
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

fn number_equal_labels<'a>(labels: impl Iterator<Item = &'a mut String>) {
    let labels: Vec<_> = labels.collect();
    let mut reserved: HashSet<_> = labels.iter().map(|label| (**label).clone()).collect();
    let mut counts = HashMap::new();
    for label in labels {
        let count = counts.entry(label.clone()).or_insert(0);
        *count += 1;
        if *count == 1 {
            continue;
        }
        loop {
            let numbered = format!("{label} ({count})");
            if reserved.insert(numbered.clone()) {
                *label = numbered;
                break;
            }
            *count += 1;
        }
    }
}
