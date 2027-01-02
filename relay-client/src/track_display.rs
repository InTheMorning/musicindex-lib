//! Display payloads (Rainbrook ADR 0008, ADR 0012 and ADR 0031).
use crate::live_value::{DecodeError, web_url};
use serde_json::Value;

/// The artwork source (Rainbrook ADR 0008).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Artwork {
    /// Artwork in the relay cache (Rainbrook ADR 0008).
    Relay {
        /// The lowercase SHA-256 hash (Rainbrook ADR 0008).
        sha256: String,
        /// The JPEG or PNG MIME type (Rainbrook ADR 0008).
        mime: String,
    },
    /// Artwork at a web URL (Rainbrook ADR 0008).
    Url {
        /// The payload URL text (Rainbrook ADR 0008).
        url: String,
    },
}
/// The paired value identifiers (Rainbrook ADR 0012).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValueIdentity {
    /// The event GUID (Rainbrook ADR 0012).
    pub event_guid: String,
    /// The block GUID (Rainbrook ADR 0012).
    pub block_guid: String,
}
/// One funding link (Rainbrook ADR 0031).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupportLink {
    /// The payload URL text (Rainbrook ADR 0031).
    pub url: String,
    /// The nonempty label (Rainbrook ADR 0031).
    pub label: Option<String>,
    /// The label or host name (Rainbrook ADR 0031 rule 15).
    pub shown_text: String,
}
/// A Gregorian calendar day (Rainbrook ADR 0031).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublicationDay {
    /// The year (Rainbrook ADR 0031).
    pub year: u32,
    /// The month (Rainbrook ADR 0031).
    pub month: u32,
    /// The day (Rainbrook ADR 0031).
    pub day: u32,
}
impl PublicationDay {
    fn parse(text: &str) -> Option<Self> {
        if text.len() != 10 {
            return None;
        }
        let mut parts = text.split('-');
        let mut number = |length| {
            let part = parts.next()?;
            (part.len() == length && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse::<u32>().ok())
                .flatten()
        };
        let year = number(4)?;
        let month = number(2)?;
        let day = number(2)?;
        let maximum = match month {
            2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => return None,
        };
        (parts.next().is_none() && (1..=9999).contains(&year) && (1..=maximum).contains(&day))
            .then_some(Self { year, month, day })
    }
}
/// The type of spoken part (publisher ADR 0057 R-PART-11)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpokenPartKind {
    /// A talk break
    Talk,
    /// A live set
    LiveSet,
}

/// A decoded display state (Rainbrook ADR 0008).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrackDisplay {
    /// The artist (Rainbrook ADR 0008).
    pub artist: String,
    /// The title (Rainbrook ADR 0008).
    pub title: String,
    /// The artwork (Rainbrook ADR 0008).
    pub artwork: Option<Artwork>,
    /// The value identity (Rainbrook ADR 0012).
    pub value: Option<ValueIdentity>,
    /// The nonempty album (Rainbrook ADR 0019).
    pub album: Option<String>,
    /// The ICY title (Rainbrook ADR 0024).
    pub song_line: Option<String>,
    /// The segment identity (Rainbrook ADR 0030).
    pub play_id: Option<String>,
    /// The correct links in the first three entries (Rainbrook ADR 0031).
    pub funding: Vec<SupportLink>,
    /// The publication day (Rainbrook ADR 0031).
    pub pub_date: Option<PublicationDay>,
    /// The type of spoken part
    pub kind: Option<SpokenPartKind>,
}
// Swift `URL.host` keeps the letter case of the payload. The url crate gives a lowercase host. Thus this
// function gives the host text of the payload when it is the same host. Each other host is the url crate text.
fn shown_host(text: &str, parsed: &url::Url) -> String {
    let host = parsed.host_str().unwrap_or(text);
    let written = text
        .split_once("://")
        .map(|(_, rest)| rest)
        .and_then(|rest| rest.split(['/', '?', '#', '\\']).next())
        .map(|authority| authority.rsplit_once('@').map_or(authority, |(_, h)| h))
        .map(|authority| match authority.strip_prefix('[') {
            Some(inner) => inner.split(']').next().unwrap_or(inner),
            None => authority.split(':').next().unwrap_or(authority),
        });
    match written {
        Some(written)
            if written.eq_ignore_ascii_case(host.trim_start_matches('[').trim_end_matches(']')) =>
        {
            written.to_owned()
        }
        _ => host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_owned(),
    }
}
/// Gives one funding link, or no link for a URL that is not `http` or `https` with a host
/// (Rainbrook ADR 0031 rule 2). An empty label gives no label.
#[must_use]
pub fn support_link(url: &str, label: Option<&str>) -> Option<SupportLink> {
    let parsed = web_url(url)?;
    let label = label.filter(|s| !s.is_empty()).map(str::to_owned);
    Some(SupportLink {
        url: url.into(),
        shown_text: label.clone().unwrap_or_else(|| shown_host(url, &parsed)),
        label,
    })
}
pub(crate) fn nonempty(value: &Value) -> Option<String> {
    value.as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}
/// Decodes a relay display state (Rainbrook ADR 0008).
///
/// # Errors
/// Returns `DecodeError` for an invalid object, track or artwork.
pub fn decode_track_display(body: &[u8]) -> Result<Option<TrackDisplay>, DecodeError> {
    let root: Value = serde_json::from_slice(body).map_err(|_| DecodeError)?;
    let track = root
        .as_object()
        .and_then(|o| o.get("track"))
        .ok_or(DecodeError)?;
    if track.is_null() {
        return Ok(None);
    }
    let object = track.as_object().ok_or(DecodeError)?;
    let artwork = match object.get("artwork") {
        None | Some(Value::Null) => None,
        Some(v) => {
            if let (Some(sha256), Some(mime)) = (v["sha256"].as_str(), v["mime"].as_str()) {
                if sha256.len() != 64
                    || !sha256
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    || !matches!(mime, "image/jpeg" | "image/png")
                {
                    return Err(DecodeError);
                }
                Some(Artwork::Relay {
                    sha256: sha256.into(),
                    mime: mime.into(),
                })
            } else {
                let url = v["url"].as_str().ok_or(DecodeError)?;
                if url.chars().count() > 2048 || web_url(url).is_none() {
                    return Err(DecodeError);
                }
                Some(Artwork::Url { url: url.into() })
            }
        }
    };
    let value = nonempty(&track["value"]["eventGuid"])
        .zip(nonempty(&track["value"]["blockGuid"]))
        .map(|(event_guid, block_guid)| ValueIdentity {
            event_guid,
            block_guid,
        });
    let funding = track["funding"]
        .as_array()
        .into_iter()
        .flatten()
        .take(3)
        .filter_map(|entry| support_link(entry["url"].as_str()?, entry["label"].as_str()))
        .collect();
    Ok(Some(TrackDisplay {
        artist: track["artist"].as_str().unwrap_or_default().into(),
        title: track["title"].as_str().unwrap_or_default().into(),
        artwork,
        value,
        album: nonempty(&track["album"]),
        song_line: nonempty(&track["songLine"]),
        play_id: nonempty(&track["playId"]),
        funding,
        pub_date: track["pubDate"].as_str().and_then(PublicationDay::parse),
        kind: match track["kind"].as_str() {
            Some("talk") => Some(SpokenPartKind::Talk),
            Some("live_set") => Some(SpokenPartKind::LiveSet),
            _ => None,
        },
    }))
}
