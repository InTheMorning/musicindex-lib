//! Gives the sequence of media candidates and selects the next source if one fails
//! (musicindex ADR 0150 R-SOURCEORDER-1 to R-SOURCEORDER-3).

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use stophammer_parser::{IngestTrackData, types::IngestAlternateEnclosure};

/// The URL and MIME type of an RSS enclosure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnclosureInput {
    pub url: String,
    pub mime_type: Option<String>,
}

/// One `podcast:alternateEnclosure` with its source URLs in feed sequence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlternateInput {
    pub mime_type: Option<String>,
    pub sources: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,
    pub default: bool,
}

/// The RSS enclosure and `podcast:alternateEnclosure` elements of an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemMedia {
    pub enclosure: Option<EnclosureInput>,
    pub alternates: Vec<AlternateInput>,
}

impl ItemMedia {
    /// Reads the media fields of a parsed track.
    #[must_use]
    pub fn from_track<R>(track: &IngestTrackData<R>) -> Self {
        Self::from_enclosures(
            track.enclosure_url.as_deref(),
            track.enclosure_type.as_deref(),
            &track.alternate_enclosures,
        )
    }

    /// Reads the media fields that the parser gives.
    #[must_use]
    pub fn from_enclosures(
        url: Option<&str>,
        mime_type: Option<&str>,
        alternates: &[IngestAlternateEnclosure],
    ) -> Self {
        let mut alternates: Vec<_> = alternates.iter().collect();
        alternates.sort_by_key(|alternate| alternate.position);
        Self {
            enclosure: url.map(|url| EnclosureInput {
                url: url.to_owned(),
                mime_type: mime_type.map(str::to_owned),
            }),
            alternates: alternates
                .into_iter()
                .map(|alternate| AlternateInput {
                    mime_type: alternate.mime_type.clone(),
                    sources: alternate_sources(
                        Some(&alternate.url),
                        alternate.sources.iter().map(|source| source.uri.as_str()),
                    ),
                    title: alternate.title.clone(),
                    bitrate: alternate.bitrate,
                    height: alternate.height,
                    lang: alternate.lang.clone(),
                    codecs: alternate.codecs.clone(),
                    rel: alternate.rel.clone(),
                    default: alternate.is_default,
                })
                .collect(),
        }
    }
}

/// Gives the source URLs of an alternate in their sequence.
///
/// An alternate with no source gives its `url` (musicindex ADR 0150 R-SOURCEORDER-3 item 1).
/// The function does not examine a URL, because [`media_candidates`] does that.
#[must_use]
pub fn alternate_sources<'a>(
    url: Option<&str>,
    sources: impl IntoIterator<Item = &'a str>,
) -> Vec<String> {
    let sources: Vec<_> = sources.into_iter().map(str::to_owned).collect();
    if sources.is_empty() {
        url.map(str::to_owned).into_iter().collect()
    } else {
        sources
    }
}

/// The MIME types that the caller can play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlayableTypes {
    Any,
    Only(Vec<String>),
}

/// The group of a media candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CandidateKind {
    DefaultAlternate,
    Enclosure,
    Alternate,
}

/// One media file and its source URLs in trial sequence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaCandidate {
    pub kind: CandidateKind,
    pub mime_type: Option<String>,
    pub sources: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rel: Option<String>,
}

/// The Audio or Video type of a candidate
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Audio,
    Video,
}

impl MediaCandidate {
    /// Gives an enclosure candidate for an HTTP or HTTPS URL
    #[must_use]
    pub fn from_url(url: &str) -> Option<Self> {
        let url = url.trim();
        is_web_source(url).then(|| Self::enclosure(None, vec![url.to_owned()]))
    }

    fn enclosure(mime_type: Option<String>, sources: Vec<String>) -> Self {
        Self {
            kind: CandidateKind::Enclosure,
            mime_type,
            sources,
            title: None,
            bitrate: None,
            height: None,
            lang: None,
            codecs: None,
            rel: None,
        }
    }

    /// Gives Audio or Video from the first applicable fact in ADR 0165 R-SELECT-2
    #[must_use]
    pub fn media_kind(&self) -> MediaKind {
        if let Some((group, subtype)) = self
            .mime_type
            .as_deref()
            .map(mime_essence)
            .and_then(|mime| mime.split_once('/'))
            && !subtype.is_empty()
        {
            if group.eq_ignore_ascii_case("audio") {
                return MediaKind::Audio;
            }
            if group.eq_ignore_ascii_case("video") {
                return MediaKind::Video;
            }
        }
        if self.height.is_some_and(|height| height > 0)
            || self.codecs.as_deref().is_some_and(|codecs| {
                codecs.split(',').any(|codec| {
                    let codec = codec.trim().split('.').next().unwrap_or_default();
                    matches!(
                        codec.to_ascii_lowercase().as_str(),
                        "avc1"
                            | "avc3"
                            | "hvc1"
                            | "hev1"
                            | "dvh1"
                            | "dvhe"
                            | "vp8"
                            | "vp08"
                            | "vp9"
                            | "vp09"
                            | "av01"
                            | "mp4v"
                    )
                })
            })
            || self.source_extension().is_some_and(|extension| {
                matches!(
                    extension.to_ascii_lowercase().as_str(),
                    "mp4" | "m4v" | "mov" | "webm" | "mkv"
                )
            })
        {
            MediaKind::Video
        } else {
            MediaKind::Audio
        }
    }

    /// Gives the extension of the first source path
    #[must_use]
    pub fn source_extension(&self) -> Option<&str> {
        let url = self.sources.first()?.split(['?', '#']).next()?;
        let (_, authority_and_path) = url.split_once("://")?;
        let (_, path) = authority_and_path.split_once('/')?;
        let (_, extension) = path.rsplit('/').next()?.rsplit_once('.')?;
        Some(extension)
    }
}

/// Gives playable candidates in the sequence of musicindex ADR 0150 R-SOURCEORDER-1
///
/// Each HTTP or HTTPS URL occurs a maximum of one time. A candidate keeps the MIME type text from the feed.
#[must_use]
pub fn media_candidates(item: &ItemMedia, playable: &PlayableTypes) -> Vec<MediaCandidate> {
    let mut seen = HashSet::new();
    let mut candidates = Vec::new();
    for alternate in item.alternates.iter().filter(|a| a.default && media_rel(a)) {
        candidates.extend(alternate_candidate(
            alternate,
            CandidateKind::DefaultAlternate,
            playable,
            &mut seen,
        ));
    }
    if let Some(enclosure) = &item.enclosure
        && can_play(enclosure.mime_type.as_deref(), playable)
    {
        let sources = web_sources(std::slice::from_ref(&enclosure.url), &mut seen);
        if !sources.is_empty() {
            candidates.push(MediaCandidate::enclosure(
                enclosure.mime_type.clone(),
                sources,
            ));
        }
    }
    for alternate in item
        .alternates
        .iter()
        .filter(|a| !a.default && media_rel(a))
    {
        candidates.extend(alternate_candidate(
            alternate,
            CandidateKind::Alternate,
            playable,
            &mut seen,
        ));
    }
    candidates
}

/// Gives playable versions in feed sequence (musicindex ADR 0165 R-SELECT-1)
///
/// Each URL occurs at most one time across the candidates and versions.
#[must_use]
pub fn media_versions(item: &ItemMedia, playable: &PlayableTypes) -> Vec<MediaCandidate> {
    let mut seen = media_candidates(item, playable)
        .into_iter()
        .flat_map(|candidate| candidate.sources)
        .collect();
    item.alternates
        .iter()
        .filter(|alternate| !media_rel(alternate))
        .filter_map(|alternate| {
            alternate_candidate(alternate, CandidateKind::Alternate, playable, &mut seen)
        })
        .collect()
}

fn alternate_candidate(
    alternate: &AlternateInput,
    kind: CandidateKind,
    playable: &PlayableTypes,
    seen: &mut HashSet<String>,
) -> Option<MediaCandidate> {
    if !can_play(alternate.mime_type.as_deref(), playable) {
        return None;
    }
    let sources = web_sources(&alternate.sources, seen);
    (!sources.is_empty()).then(|| MediaCandidate {
        kind,
        mime_type: alternate.mime_type.clone(),
        sources,
        title: alternate.title.clone(),
        bitrate: alternate.bitrate,
        height: alternate.height,
        lang: alternate.lang.clone(),
        codecs: alternate.codecs.clone(),
        rel: alternate.rel.clone(),
    })
}

fn web_sources(urls: &[String], seen: &mut HashSet<String>) -> Vec<String> {
    urls.iter()
        .map(|url| url.trim())
        .filter(|url| is_web_source(url))
        .filter(|url| seen.insert((*url).to_owned()))
        .map(str::to_owned)
        .collect()
}

/// Gives the selected candidate first, then the other candidates in sequence
///
/// A source of the selected candidate does not occur again, also when the other list has different
/// facts for it. An example is a stored record with no title.
#[must_use]
pub fn selected_candidates(
    candidates: &[MediaCandidate],
    selected: &MediaCandidate,
) -> Vec<MediaCandidate> {
    let others = candidates.iter().cloned().filter_map(|mut candidate| {
        candidate
            .sources
            .retain(|source| !selected.sources.contains(source));
        (!candidate.sources.is_empty()).then_some(candidate)
    });
    std::iter::once(selected.clone()).chain(others).collect()
}

fn media_rel(alternate: &AlternateInput) -> bool {
    let rel = alternate.rel.as_deref().unwrap_or_default().trim();
    rel.is_empty() || rel.eq_ignore_ascii_case("default")
}

fn mime_essence(mime_type: &str) -> &str {
    mime_type
        .split_once(';')
        .map_or(mime_type, |(essence, _)| essence)
        .trim()
}

/// Keeps the candidates that the app can play, in the same sequence.
///
/// The MP3 type names also match `audio/mpeg`.
///
/// A candidate with no MIME type stays (musicindex ADR 0150 R-SOURCEORDER-1 item 3 and
/// R-SOURCEORDER-3 item 5).
#[must_use]
pub fn filter_candidates(
    candidates: Vec<MediaCandidate>,
    playable: &PlayableTypes,
) -> Vec<MediaCandidate> {
    candidates
        .into_iter()
        .filter(|candidate| can_play(candidate.mime_type.as_deref(), playable))
        .collect()
}

/// The MP3 type names also match `audio/mpeg`.
fn can_play(mime_type: Option<&str>, playable: &PlayableTypes) -> bool {
    match playable {
        PlayableTypes::Any => true,
        PlayableTypes::Only(types) => {
            let essence = mime_type.map(canonical_type).unwrap_or_default();
            essence.is_empty()
                || types.iter().any(|allowed| {
                    let allowed = canonical_type(allowed);
                    if let Some(group) = allowed.strip_suffix("/*") {
                        essence.split_once('/').is_some_and(|(actual, subtype)| {
                            !subtype.is_empty() && actual.eq_ignore_ascii_case(group)
                        })
                    } else {
                        essence.eq_ignore_ascii_case(allowed)
                    }
                })
        }
    }
}

/// Gives the type with no parameters, and `audio/mpeg` for each common name of MP3
///
/// Some feeds give an incorrect name, for example `mp3` (musicindex ADR 0150 R-SOURCEORDER-1 item 3).
#[must_use]
pub fn canonical_type(mime_type: &str) -> &str {
    let essence = mime_essence(mime_type);
    if [
        "mp3",
        "audio/mp3",
        "audio/x-mp3",
        "audio/mpeg3",
        "audio/x-mpeg-3",
        "audio/x-mpeg",
        "audio/mpg",
    ]
    .iter()
    .any(|alias| essence.eq_ignore_ascii_case(alias))
    {
        "audio/mpeg"
    } else {
        essence
    }
}

fn is_web_source(url: &str) -> bool {
    url.split_once("://").is_some_and(|(scheme, rest)| {
        !rest.is_empty()
            && (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
    })
}

/// The time limit in seconds for the first audio from each source.
pub const NO_AUDIO_SECONDS: u32 = 15;

/// The cause of a `SourceInput::Failed` input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceFailure {
    Http { status: u16 },
    Transport,
    Refused,
    Undecodable,
    NoAudio,
}

/// An input from the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceInput {
    Start,
    Failed(SourceFailure),
    AudioStarted,
    /// The recovery of the player ended with no playback after the first audio.
    RecoveryEnded,
    /// Starts the current source again and waits for audio.
    TrySameSource,
}

/// The result for the app after one input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceAction {
    Try {
        candidate: u32,
        source: u32,
        url: String,
        mime_type: Option<String>,
        no_audio_seconds: u32,
        media_kind: MediaKind,
    },
    /// No source is left. `last` is `None` after `RecoveryEnded` or with no source.
    LoadError {
        last: Option<SourceFailure>,
    },
    Keep,
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    Initial,
    Waiting { candidate: usize, source: usize },
    Playing { candidate: usize, source: usize },
    Exhausted,
}

/// Tries the sources in sequence until audio starts or all sources fail.
#[derive(Debug)]
pub struct SourceTrial {
    candidates: Vec<MediaCandidate>,
    phase: Phase,
}

impl SourceTrial {
    /// Creates a trial with the given candidate sequence.
    #[must_use]
    pub fn new(candidates: Vec<MediaCandidate>) -> Self {
        Self {
            candidates,
            phase: Phase::Initial,
        }
    }

    /// Applies one input from the app and gives one result.
    ///
    /// Start a timer for each `Try`. Send `Failed(NoAudio)` if the timer ends before audio starts.
    /// For a download, send `AudioStarted` when the first bytes arrive.
    /// Send `RecoveryEnded` when the recovery of the player ends with no playback after the first
    /// audio. The trial then gives the next source.
    pub fn step(&mut self, input: SourceInput) -> SourceAction {
        match (self.phase, input) {
            (Phase::Initial, SourceInput::Start) => self.try_source(0, 0, None),
            (
                Phase::Waiting { candidate, source } | Phase::Playing { candidate, source },
                SourceInput::TrySameSource,
            ) => self.try_source(candidate, source, None),
            (Phase::Waiting { candidate, source }, SourceInput::Failed(failure)) => {
                self.try_source(candidate, source + 1, Some(failure))
            }
            (Phase::Waiting { candidate, source }, SourceInput::AudioStarted) => {
                self.phase = Phase::Playing { candidate, source };
                SourceAction::Keep
            }
            (Phase::Playing { candidate, source }, SourceInput::RecoveryEnded) => {
                self.try_source(candidate, source + 1, None)
            }
            _ => SourceAction::Keep,
        }
    }

    fn try_source(
        &mut self,
        candidate: usize,
        mut source: usize,
        last: Option<SourceFailure>,
    ) -> SourceAction {
        for (candidate, media) in self.candidates.iter().enumerate().skip(candidate) {
            if let Some(url) = media.sources.get(source) {
                self.phase = Phase::Waiting { candidate, source };
                return SourceAction::Try {
                    candidate: u32::try_from(candidate).unwrap_or(u32::MAX),
                    source: u32::try_from(source).unwrap_or(u32::MAX),
                    url: url.clone(),
                    mime_type: media.mime_type.clone(),
                    no_audio_seconds: NO_AUDIO_SECONDS,
                    media_kind: media.media_kind(),
                };
            }
            source = 0;
        }
        self.phase = Phase::Exhausted;
        SourceAction::LoadError { last }
    }
}
