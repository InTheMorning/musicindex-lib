//! Private feed rules (Rainbrook ADR 0045, musicindex ADR 0124).
use super::stored::{same_key, stored_date, unix_date};
use super::{APPLE_EPOCH_OFFSET, LibraryRelease, LibraryTrack};
use crate::MediumGroup;
use musicindex_feed::{PrivateFeed, PrivateFeedError, ValueBlock};
use musicindex_language::{Language, Message};
use musicindex_publisher::row_text::{release_credit_line, track_credit_line, uses_music_words};
use musicindex_relay_client::live_value::{
    LiveValueDestination, LiveValuePayload, on_demand_payload, payable_destination,
};
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value, json};

const UNTITLED_FEED: &str = "Untitled feed";

#[must_use]
pub fn private_feed_row_mark(language: Language) -> String {
    language.text(Message::PrivateFeedMark, &[])
}
#[must_use]
pub fn private_feed_alert_title(language: Language) -> String {
    language.text(Message::PrivateFeedAlert, &[])
}
/// The stored result of the latest attempt
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PrivateFeedFetchResult {
    Added,
    Changed,
    NotModified,
    Failed,
}
/// The source uses the Swift date epoch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivateFeedSource {
    /// The private feed URL.
    pub url: String,
    /// The last response `ETag`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// The last response modification date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    /// The attempt time, in seconds after 2001-01-01.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_fetch: Option<f64>,
    /// The result of the last attempt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_result: Option<PrivateFeedFetchResult>,
}
impl PrivateFeedSource {
    #[must_use]
    pub fn read(value: &Value) -> Option<Self> {
        serde_json::from_value(value.get("privateFeed")?.get("_0")?.clone()).ok()
    }
    #[must_use]
    pub fn write(&self) -> Value {
        json!({"privateFeed": {"_0": self}})
    }

    fn fetch_unix_time(&self) -> Option<i64> {
        self.last_fetch
            .and_then(Number::from_f64)
            .as_ref()
            .map(unix_date)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrivateFeedFetchError {
    Unreadable,
    NoMedium,
    NoAudioEnclosure,
    /// The app got no answer.
    Network,
    /// The server gave a status with no feed, for example 404.
    Status,
}
impl PrivateFeedFetchError {
    #[must_use]
    pub fn text(self, language: Language) -> String {
        let message = match self {
            Self::Unreadable => Message::PrivateFeedErrorUnreadable,
            Self::NoMedium => Message::PrivateFeedErrorNoMedium,
            Self::NoAudioEnclosure => Message::PrivateFeedErrorNoAudioEnclosure,
            Self::Network => Message::PrivateFeedErrorNetwork,
            Self::Status => Message::PrivateFeedErrorStatus,
        };
        language.text(message, &[])
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PrivateFeedOutcome {
    /// The private source after this step.
    pub source: PrivateFeedSource,
    /// The parsed feed, when the read succeeds.
    pub feed: Option<PrivateFeed>,
    /// The cause of a failed read.
    pub error: Option<PrivateFeedFetchError>,
    /// The hourly limit prevented a read.
    pub skipped: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PrivateFeedRequest {
    /// The private feed URL.
    pub url: String,
    /// The conditional request headers.
    pub headers: Vec<(String, String)>,
    /// The request adds a new feed.
    pub adding: bool,
    /// The private source after this step.
    pub source: PrivateFeedSource,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PrivateFeedStep {
    Done(PrivateFeedOutcome),
    Request(PrivateFeedRequest),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrivateFeedResponse {
    Http {
        status: u16,
        etag: Option<String>,
        last_modified: Option<String>,
        body: Vec<u8>,
    },
    NetworkFailed,
}
/// Fetch decisions with no network call or internal clock
pub struct PrivateFeedFetch;
impl PrivateFeedFetch {
    #[must_use]
    /// Starts an add at the supplied Unix time, in milliseconds.
    pub fn add(url: String, now_ms: u64) -> PrivateFeedStep {
        Self::start(
            PrivateFeedSource {
                url,
                etag: None,
                last_modified: None,
                last_fetch: None,
                last_result: None,
            },
            now_ms,
            true,
        )
    }
    #[must_use]
    /// Starts a due refresh at the supplied Unix time, in milliseconds.
    pub fn refresh(source: PrivateFeedSource, now_ms: u64) -> PrivateFeedStep {
        Self::start(source, now_ms, false)
    }
    fn start(mut source: PrivateFeedSource, now_ms: u64, adding: bool) -> PrivateFeedStep {
        #[expect(clippy::cast_precision_loss)]
        let now = now_ms as f64 / 1000.0 - APPLE_EPOCH_OFFSET as f64;
        if !adding && source.last_fetch.is_some_and(|last| now - last < 3600.0) {
            return PrivateFeedStep::Done(PrivateFeedOutcome {
                source,
                feed: None,
                error: None,
                skipped: true,
            });
        }
        source.last_fetch = Some(now);
        source.last_result = Some(PrivateFeedFetchResult::Failed);
        let valid = source.url.split_once("://").is_some_and(|(scheme, rest)| {
            scheme.eq_ignore_ascii_case("https")
                && !rest.starts_with(['/', '?', '#', '\\'])
                && !rest.is_empty()
        }) && url::Url::parse(&source.url)
            .is_ok_and(|url| url.scheme() == "https" && url.host_str().is_some());
        if !valid {
            return PrivateFeedStep::Done(PrivateFeedOutcome {
                source,
                feed: None,
                error: Some(PrivateFeedFetchError::Unreadable),
                skipped: false,
            });
        }
        let mut headers = vec![];
        if !adding {
            if let Some(value) = &source.etag {
                headers.push(("If-None-Match".into(), value.clone()));
            }
            if let Some(value) = &source.last_modified {
                headers.push(("If-Modified-Since".into(), value.clone()));
            }
        }
        PrivateFeedStep::Request(PrivateFeedRequest {
            url: source.url.clone(),
            headers,
            adding,
            source,
        })
    }
    #[must_use]
    pub fn finish(
        request: PrivateFeedRequest,
        response: PrivateFeedResponse,
    ) -> PrivateFeedOutcome {
        let mut outcome = PrivateFeedOutcome {
            source: request.source,
            feed: None,
            error: None,
            skipped: false,
        };
        outcome.source.last_result = Some(PrivateFeedFetchResult::Failed);
        let PrivateFeedResponse::Http {
            status,
            etag,
            last_modified,
            body,
        } = response
        else {
            outcome.error = Some(PrivateFeedFetchError::Network);
            return outcome;
        };
        if status == 304 && !request.adding {
            outcome.source.last_result = Some(PrivateFeedFetchResult::NotModified);
            return outcome;
        }
        if status != 200 {
            outcome.error = Some(PrivateFeedFetchError::Status);
            return outcome;
        }
        outcome.source.etag = etag;
        outcome.source.last_modified = last_modified;
        let parsed = std::str::from_utf8(&body)
            .map_err(|_| PrivateFeedFetchError::Unreadable)
            .and_then(|text| {
                musicindex_feed::parse_private_feed(text, &outcome.source.url).map_err(
                    |e| match e {
                        PrivateFeedError::NoMedium => PrivateFeedFetchError::NoMedium,
                        PrivateFeedError::NoAudioEnclosure => {
                            PrivateFeedFetchError::NoAudioEnclosure
                        }
                        PrivateFeedError::Unreadable { .. } => PrivateFeedFetchError::Unreadable,
                    },
                )
            });
        match parsed {
            Ok(feed) => {
                outcome.feed = Some(feed);
                outcome.source.last_result = Some(if request.adding {
                    PrivateFeedFetchResult::Added
                } else {
                    PrivateFeedFetchResult::Changed
                });
            }
            Err(error) => outcome.error = Some(error),
        }
        outcome
    }
}
fn blocks(blocks: &[ValueBlock]) -> Value {
    Value::Array(blocks.iter().map(|block| {
        let mut value = json!({"valueType": block.value_type, "recipients": block.recipients.iter().map(|r| {
            let mut v = json!({"routeType": r.route_type, "address": r.address, "fee": r.fee});
            for (key, field) in [("name", &r.name), ("customKey", &r.custom_key), ("customValue", &r.custom_value), ("split", &r.split)] {
                if let Some(field) = field { v[key] = json!(field); }
            }
            v
        }).collect::<Vec<_>>()});
        if let Some(method) = &block.method { value["method"] = json!(method); }
        value
    }).collect())
}
fn valid_url(url: Option<&str>) -> Option<String> {
    url.filter(|u| url::Url::parse(u).is_ok())
        .map(str::to_owned)
}

fn private_type_words(medium: &str, count: i64) -> (&'static str, &'static str) {
    let group = if uses_music_words(Some(medium)) {
        MediumGroup::Music
    } else {
        MediumGroup::Podcast
    };
    let release = super::stored_release_type_word(group, None, Some(count));
    let track = match medium {
        "music" | "musicL" => release,
        _ if group == MediumGroup::Music => "Track",
        _ => super::STORED_EPISODE_WORD,
    };
    (release, track)
}

/// Builds a release only when the app supplied all item identifiers.
#[must_use]
pub fn private_feed_release(
    feed: &PrivateFeed,
    source: &PrivateFeedSource,
    key: String,
    previous: &[LibraryTrack],
    downloaded: &[String],
    track_ids: &[String],
) -> Option<LibraryRelease> {
    build_private_release(feed, source, key, previous, downloaded, track_ids, &[])
}

fn build_private_release(
    feed: &PrivateFeed,
    source: &PrivateFeedSource,
    key: String,
    previous: &[LibraryTrack],
    downloaded: &[String],
    track_ids: &[String],
    removed_episodes: &[String],
) -> Option<LibraryRelease> {
    if track_ids.len() < feed.items.len() {
        return None;
    }
    let title = feed.title.as_deref().unwrap_or(UNTITLED_FEED).to_owned();
    let count = i64::try_from(feed.items.len()).unwrap_or(i64::MAX);
    let (word, track_word) = private_type_words(&feed.medium, count);
    let channel = blocks(&feed.value_blocks);
    let mut remaining = previous.to_vec();
    let mut tracks = vec![];
    for ((item, identity), id) in feed.items.iter().zip(feed_identities(feed)).zip(track_ids) {
        let Some(audio_url) = item
            .enclosure
            .candidates
            .first()
            .and_then(|candidate| candidate.sources.first())
            .cloned()
        else {
            continue;
        };
        if removed_episodes
            .iter()
            .any(|removed| same_key(removed, identity))
        {
            continue;
        }
        let old = remaining
            .iter()
            .position(|t| same_key(t.episode_identity(), identity))
            .map(|i| remaining.remove(i));
        tracks.push(LibraryTrack {
            is_explicit: item.is_explicit,
            group: MediumGroup::Music,
            feed_guid: key.clone(),
            track_guid: old.map_or_else(|| format!("private:{id}"), |t| t.track_guid),
            title: item.title.clone().unwrap_or_default(),
            artist: item
                .author
                .clone()
                .or_else(|| feed.author.clone())
                .unwrap_or_default(),
            artist_inputs: None,
            release_title: title.clone(),
            type_word: track_word.into(),
            release_kind: None,
            track_count: Some(count),
            source: Some(source.write()),
            medium: Some(feed.medium.clone()),
            podcast_guid: feed.feed_guid.clone(),
            value_blocks: Some(blocks(&item.value_blocks)),
            release_date: item.pub_date,
            pub_date: item.pub_date,
            artwork_url: valid_url(item.image_url.as_deref()),
            duration_seconds: item.duration_secs,
            audio_url,
            candidates: item.enclosure.candidates.clone(),
            versions: item.enclosure.versions.clone(),
            r#match: Some(identity.to_owned()),
            item_guid: item.guid.clone(),
            channel_value_blocks: Some(channel.clone()),
            has_songs: Some(item.has_songs),
        });
    }
    tracks.extend(
        remaining
            .into_iter()
            .filter(|t| downloaded.contains(&t.track_guid))
            .map(|mut t| {
                t.source = Some(source.write());
                t.is_explicit |= feed.is_explicit;
                t.channel_value_blocks = Some(channel.clone());
                t
            }),
    );
    Some(LibraryRelease {
        is_explicit: feed.is_explicit,
        group: MediumGroup::Music,
        feed_guid: key,
        title,
        artist: feed.author.clone().unwrap_or_default(),
        artist_inputs: None,
        type_word: word.into(),
        release_kind: None,
        track_count: Some(count),
        source: Some(source.write()),
        medium: Some(feed.medium.clone()),
        podcast_guid: feed.feed_guid.clone(),
        value_blocks: Some(channel),
        release_date: None,
        artwork_url: valid_url(feed.image_url.as_deref()),
        tracks,
        removed_episodes: removed_episodes.to_vec(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PrivateFeedRow {
    /// The item has the explicit mark.
    pub is_explicit: bool,
    /// The row or play title.
    pub title: String,
    /// The second line of the row.
    pub second_line: String,
    /// The row comes from a private feed.
    pub is_private: bool,
    /// The private row mark, when applicable.
    pub mark: Option<String>,
}
/// Gives the title to show. The Library file keeps the English text of a feed
/// with no title.
fn shown_title(title: &str, language: Language) -> String {
    if title == UNTITLED_FEED {
        language.text(Message::PrivateFeedUntitled, &[])
    } else {
        title.to_owned()
    }
}
fn nonempty(text: &str) -> Option<&str> {
    (!text.is_empty()).then_some(text)
}
fn row(
    title: &str,
    parts: &[&str],
    private: bool,
    is_explicit: bool,
    language: Language,
) -> PrivateFeedRow {
    PrivateFeedRow {
        is_explicit,
        title: title.into(),
        second_line: parts
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" · "),
        is_private: private,
        mark: private.then(|| private_feed_row_mark(language)),
    }
}
#[must_use]
pub fn private_release_row(release: &LibraryRelease, language: Language) -> PrivateFeedRow {
    let medium = match release.group {
        MediumGroup::Podcast => Some("podcast"),
        MediumGroup::Music => release.medium.as_deref(),
    };
    let credit = release_credit_line(medium, nonempty(&release.artist), None, language)
        .map(|c| c.text)
        .unwrap_or_default();
    // The app shows the type word from its own field with the dot, so the
    // second line does not give it again.
    let title = shown_title(&release.title, language);
    row(
        &title,
        &[&credit],
        release.is_private(),
        release.is_explicit,
        language,
    )
}
#[must_use]
pub fn private_track_row(track: &LibraryTrack, language: Language) -> PrivateFeedRow {
    // An episode with no author has no credit text. A track shows "Unknown artist"
    // (musicindex ADR 0180 R-CLIENT-3 item 1).
    let medium = match track.group {
        MediumGroup::Podcast => Some("podcast"),
        MediumGroup::Music => track.medium.as_deref(),
    };
    let credit = track_credit_line(medium, nonempty(&track.artist), language)
        .map(|c| c.text)
        .unwrap_or_default();
    row(
        &track.title,
        &[&credit, &shown_title(&track.release_title, language)],
        track.is_private(),
        track.is_explicit,
        language,
    )
}
#[derive(Clone, Debug, PartialEq)]
pub struct PrivateValuePlay {
    /// The row or play title.
    pub title: String,
    /// The published feed GUID, or an empty string.
    pub feed_guid: String,
    /// The published item GUID, or an empty string.
    pub item_guid: String,
    /// The feed title.
    pub feed_title: String,
    /// The play identifier from the app.
    pub play_id: String,
    /// The payable destinations in source sequence.
    pub destinations: Vec<LiveValueDestination>,
}
#[must_use]
pub fn private_value_play(track: &LibraryTrack, play_id: &str) -> Option<PrivateValuePlay> {
    if !track.is_private() {
        return None;
    }
    let items = track.value_blocks.as_ref().and_then(Value::as_array);
    let selected = items.filter(|a| !a.is_empty()).or_else(|| {
        track
            .channel_value_blocks
            .as_ref()
            .and_then(Value::as_array)
    });
    let destinations = selected
        .into_iter()
        .flatten()
        .filter(|b| b.get("valueType").and_then(Value::as_str) == Some("lightning"))
        .flat_map(|b| {
            b.get("recipients")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .filter_map(|r| {
            let text = |key| r.get(key).and_then(Value::as_str);
            payable_destination(
                text("routeType")?,
                text("address")?,
                text("name"),
                text("split").and_then(|s| s.parse().ok()),
                r.get("fee").and_then(Value::as_bool).unwrap_or(false),
                text("customKey"),
                text("customValue"),
            )
        })
        .collect();
    Some(PrivateValuePlay {
        title: track.title.clone(),
        feed_guid: track.podcast_guid.clone().unwrap_or_default(),
        item_guid: track.item_guid.clone().unwrap_or_default(),
        feed_title: track.release_title.clone(),
        play_id: play_id.into(),
        destinations,
    })
}
#[must_use]
pub fn private_value_payload(track: &LibraryTrack, play_id: &str) -> Option<LiveValuePayload> {
    let p = private_value_play(track, play_id)?;
    let mut payload = on_demand_payload(
        &p.title,
        &p.feed_guid,
        &p.item_guid,
        Some(&p.feed_title),
        &p.play_id,
        p.destinations,
    )?;
    payload.feed_guid = payload.feed_guid.filter(|s| !s.is_empty());
    payload.item_guid = payload.item_guid.filter(|s| !s.is_empty());
    Some(payload)
}

impl super::LibraryModel {
    pub(super) fn add_private_feed(
        &mut self,
        feed: &PrivateFeed,
        source: &PrivateFeedSource,
        release_id: &str,
        track_ids: &[String],
    ) -> bool {
        let feed_guid = format!("private:{release_id}");
        let old = self
            .contents
            .releases
            .iter()
            .find(|release| release.feed_guid == feed_guid);
        let previous = old
            .cloned()
            .map(|release| release.map_date(|date| unix_date(&date)));
        let Some(release) = build_private_release(
            feed,
            source,
            feed_guid,
            previous.as_ref().map_or(&[], |release| &release.tracks),
            &[],
            track_ids,
            old.map_or(&[], |release| release.removed_episodes.as_slice()),
        ) else {
            return false;
        };
        let (changed, _) = self.show_reads.record_private_read(
            &mut self.follows,
            &release,
            old,
            feed_identities(feed),
            source.fetch_unix_time(),
        );
        self.contents.add_release(release.map_date(stored_date));
        changed
    }

    pub(super) fn apply_private_feed(
        &mut self,
        feed_guid: &str,
        outcome: PrivateFeedOutcome,
        downloaded: &[String],
        track_ids: &[String],
    ) -> (bool, Vec<LibraryTrack>) {
        if outcome.skipped {
            return (false, Vec::new());
        }
        let Some(index) = self
            .contents
            .releases
            .iter()
            .position(|r| r.feed_guid == feed_guid && r.is_private())
        else {
            return (false, Vec::new());
        };
        let old = &self.contents.releases[index];
        let mut downloads = (false, Vec::new());
        let next = if let Some(feed) = outcome.feed {
            let previous = old.clone().map_date(|d| unix_date(&d));
            let Some(release) = build_private_release(
                &feed,
                &outcome.source,
                feed_guid.into(),
                &previous.tracks,
                downloaded,
                track_ids,
                &old.removed_episodes,
            ) else {
                return downloads;
            };
            if outcome.error.is_none()
                && outcome.source.last_result != Some(PrivateFeedFetchResult::Failed)
            {
                downloads = self.show_reads.record_private_read(
                    &mut self.follows,
                    &release,
                    Some(old),
                    feed_identities(&feed),
                    outcome.source.fetch_unix_time(),
                );
            }
            release.map_date(stored_date)
        } else {
            if outcome.error.is_none()
                && outcome.source.last_result == Some(PrivateFeedFetchResult::NotModified)
            {
                let release = old.clone().map_date(|d| unix_date(&d));
                downloads = self.show_reads.record_private_read(
                    &mut self.follows,
                    &release,
                    Some(old),
                    release
                        .tracks
                        .iter()
                        .map(LibraryTrack::episode_identity)
                        .chain(release.removed_episodes.iter().map(String::as_str)),
                    outcome.source.fetch_unix_time(),
                );
            }
            let mut kept = old.clone();
            kept.source = Some(outcome.source.write());
            for track in &mut kept.tracks {
                track.source.clone_from(&kept.source);
            }
            kept
        };
        if &next != old {
            let removed: std::collections::HashSet<_> = old
                .tracks
                .iter()
                .filter(|t| !next.tracks.iter().any(|n| n.track_guid == t.track_guid))
                .map(|t| &t.track_guid)
                .collect();
            self.contents
                .single_tracks
                .retain(|t| !removed.contains(&t.track_guid));
            self.contents.add_release(next);
        }
        downloads
    }
}

fn feed_identities(feed: &PrivateFeed) -> impl Iterator<Item = &str> {
    feed.items
        .iter()
        .map(|item| item.guid.as_deref().unwrap_or(&item.enclosure.url))
}
