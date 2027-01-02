//! Live and on-demand value payloads (Rainbrook ADR 0012 and ADR 0036).
use serde_json::Value;
use std::fmt;
use url::Url;

/// The default dead block title (Rainbrook ADR 0028).
pub const PLACEHOLDER_TITLE: &str = "No V4V track playing";
/// A payable destination kind (Rainbrook ADR 0012).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DestinationKind {
    /// A lowercase node public key (Rainbrook ADR 0012).
    Node {
        /// The lowercase node public key (Rainbrook ADR 0012).
        pubkey: String,
    },
    /// A lowercase lightning address (Rainbrook ADR 0012).
    LightningAddress {
        /// The event or recipient name (Rainbrook ADR 0012).
        name: String,
        /// The lowercase host (Rainbrook ADR 0012).
        host: String,
    },
}
/// One payable destination (Rainbrook ADR 0012 and ADR 0036).
#[derive(Clone, Debug, PartialEq)]
pub struct LiveValueDestination {
    /// The destination kind (Rainbrook ADR 0012).
    pub kind: DestinationKind,
    /// The recipient name (Rainbrook ADR 0012).
    pub name: Option<String>,
    /// The positive finite share (Rainbrook ADR 0012).
    pub split: f64,
    /// The fee flag (Rainbrook ADR 0012).
    pub fee: bool,
    /// The custom key (Rainbrook ADR 0012).
    pub custom_key: Option<String>,
    /// The custom value (Rainbrook ADR 0012).
    pub custom_value: Option<String>,
}
/// The episode recipients and the percentage of the song block.
#[derive(Clone, Debug, PartialEq)]
pub struct EpisodePart {
    pub song_percentage: f64,
    pub destinations: Vec<LiveValueDestination>,
}

/// A decoded value payload (Rainbrook ADR 0012).
#[derive(Clone, Debug, PartialEq)]
pub struct LiveValuePayload {
    /// The title (Rainbrook ADR 0012).
    pub title: String,
    /// The event GUID (Rainbrook ADR 0012).
    pub event_guid: String,
    /// The block GUID (Rainbrook ADR 0012).
    pub block_guid: String,
    /// The feed GUID (Rainbrook ADR 0012).
    pub feed_guid: Option<String>,
    /// The item GUID (Rainbrook ADR 0012).
    pub item_guid: Option<String>,
    /// The payable destinations in source sequence (Rainbrook ADR 0012).
    pub destinations: Vec<LiveValueDestination>,
    /// The episode part of a value time split.
    pub episode_part: Option<EpisodePart>,
    /// The nonempty podcast name (Rainbrook ADR 0023).
    pub podcast_name: Option<String>,
    /// The HTTP or HTTPS image URL (Rainbrook ADR 0028).
    pub image: Option<String>,
    /// Identifies a dead block (Rainbrook ADR 0028).
    pub is_dead_block: bool,
    /// Indicates that the payload can receive payment (Rainbrook ADR 0026).
    pub is_payable: bool,
    /// The `type` text of the payload, for example `music` (musicindex ADR 0146 R-BOOSTSONG-1).
    pub payload_type: Option<String>,
    /// The `group` text of the payload, for example `podcast` (musicindex ADR 0149 R-PODSEARCH-5 item 5).
    pub group: Option<String>,
}
/// The kind of a payload (musicindex ADR 0146 R-BOOSTSONG-1).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PayloadKind {
    /// A payload of one song.
    Song,
    /// A payload of the show that plays the songs.
    Show,
    /// Each other payload, for example `type` `chapter`.
    Other,
}
impl LiveValuePayload {
    /// Gives the kind of the payload (musicindex ADR 0146 R-BOOSTSONG-1).
    ///
    /// `type` `podcast` is a show and `type` `music` is a song. A payload with
    /// no `type` is a song when it has a feed GUID and an item GUID.
    #[must_use]
    pub fn kind(&self) -> PayloadKind {
        let has = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.is_empty());
        match self.payload_type.as_deref() {
            Some("podcast") => PayloadKind::Show,
            Some("music") => PayloadKind::Song,
            None if has(&self.feed_guid) && has(&self.item_guid) => PayloadKind::Song,
            _ => PayloadKind::Other,
        }
    }
}
/// An invalid payload (Rainbrook ADR 0012).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecodeError;
impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid")
    }
}
impl std::error::Error for DecodeError {}

fn payable_host(host: &str) -> bool {
    host.contains('.')
        && !["example.com", "example.net", "example.org"].contains(&host)
        && ![".invalid", ".example", ".test", ".localhost"]
            .iter()
            .any(|suffix| host.ends_with(suffix))
}
fn address_parts(address: &str) -> Option<(&str, &str)> {
    let (name, host) = address.split_once('@')?;
    (!name.is_empty() && !host.contains('@')).then_some((name, host))
}
/// Validates one destination from plain fields (Rainbrook ADR 0036).
#[must_use]
pub fn payable_destination(
    kind: &str,
    address: &str,
    name: Option<&str>,
    split: Option<f64>,
    fee: bool,
    custom_key: Option<&str>,
    custom_value: Option<&str>,
) -> Option<LiveValueDestination> {
    let address = address.to_lowercase();
    let kind = match kind {
        "node" if address.len() == 66 && address.bytes().all(|c| c.is_ascii_hexdigit()) => {
            DestinationKind::Node { pubkey: address }
        }
        "lnaddress" => {
            let (name, host) = address_parts(&address)?;
            if !payable_host(host) {
                return None;
            }
            DestinationKind::LightningAddress {
                name: name.into(),
                host: host.into(),
            }
        }
        _ => return None,
    };
    let split = split.filter(|n| n.is_finite() && *n > 0.0)?;
    Some(LiveValueDestination {
        kind,
        name: name.map(str::to_owned),
        split,
        fee,
        custom_key: custom_key.map(str::to_owned),
        custom_value: custom_value.map(str::to_owned),
    })
}
fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)?.as_str()
}
/// The text of `key`, or `None` for an empty text. A boost record leaves out a
/// key with an empty text (musicindex ADR 0146 R-BOOSTSONG-3).
fn nonblank_text(v: &Value, key: &str) -> Option<String> {
    text(v, key)
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
}
// Swift Double accepts hexadecimal text and decimal text.
fn split(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| {
        let text = v.as_str()?;
        text.parse().ok().or_else(|| hex_double(text))
    })
}

fn hex_double(text: &str) -> Option<f64> {
    let (negative, text) = text.strip_prefix('-').map_or((false, text), |s| (true, s));
    let text = text.strip_prefix('+').unwrap_or(text).strip_prefix("0x")?;
    let (digits, exponent) = text
        .split_once(['p', 'P'])
        .map_or((text, "0"), |(d, e)| (d, e));
    let exponent: i64 = exponent.parse().ok()?;
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let bits: Vec<bool> = whole
        .chars()
        .chain(fraction.chars())
        .map(|c| {
            c.to_digit(16).map(|digit| {
                (0..4)
                    .rev()
                    .map(|bit| digit & (1 << bit) != 0)
                    .collect::<Vec<_>>()
            })
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    let sign = u64::from(negative) << 63;
    let Some(first) = bits.iter().position(|bit| *bit) else {
        return Some(f64::from_bits(sign));
    };
    let scale =
        i64::try_from(bits.len() - first - 1).ok()? - 4 * i64::try_from(fraction.len()).ok()?;
    let power = scale.saturating_add(exponent);
    if power > 1023 {
        return Some(f64::from_bits(sign | (0x7ff << 52)));
    }
    if power < -1075 {
        return Some(f64::from_bits(sign));
    }
    // IEEE 754 keeps 53 significant bits, with fewer bits for subnormal values.
    let precision = usize::try_from(if power >= -1022 { 53 } else { power + 1075 }).ok()?;
    let significant = &bits[first..];
    let mut mantissa = (0..precision).fold(0_u64, |n, i| {
        (n << 1) | u64::from(significant.get(i) == Some(&true))
    });
    let round = significant.get(precision) == Some(&true);
    let sticky = significant.iter().skip(precision + 1).any(|bit| *bit);
    if round && (sticky || mantissa & 1 != 0) {
        mantissa += 1;
    }
    if power < -1022 {
        return Some(f64::from_bits(sign | mantissa));
    }
    let mut biased = u64::try_from(power + 1023).ok()?;
    if mantissa == 1 << 53 {
        mantissa >>= 1;
        biased += 1;
    }
    Some(f64::from_bits(
        sign | (biased << 52) | (mantissa & ((1 << 52) - 1)),
    ))
}

fn destination(v: &Value) -> Option<LiveValueDestination> {
    payable_destination(
        text(v, "type")?,
        text(v, "address")?,
        text(v, "name"),
        v.get("split").and_then(split),
        v.get("fee").and_then(Value::as_bool) == Some(true),
        text(v, "customKey"),
        text(v, "customValue"),
    )
}
fn decode_object(v: &Value) -> Result<Option<LiveValuePayload>, DecodeError> {
    let object = v.as_object().ok_or(DecodeError)?;
    if object.is_empty() {
        return Ok(None);
    }
    let required = |key| {
        text(v, key)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .ok_or(DecodeError)
    };
    let title = required("title")?;
    let event_guid = required("eventGuid")?;
    let block_guid = required("blockGuid")?;
    let raw = v
        .get("value")
        .and_then(|v| v.get("destinations"))
        .and_then(Value::as_array)
        .filter(|a| a.iter().all(Value::is_object));
    let destinations: Vec<_> = raw.into_iter().flatten().filter_map(destination).collect();
    let dead_destinations = raw.is_some_and(|a| {
        a.is_empty()
            || a.iter().any(|v| {
                if text(v, "type") != Some("lnaddress") {
                    return false;
                }
                text(v, "address").is_some_and(|address| {
                    address_parts(&address.to_lowercase())
                        .is_some_and(|(_, host)| host.contains('.') && !payable_host(host))
                })
            })
    });
    let image = text(v, "image").and_then(|s| {
        let trimmed = s.trim();
        web_url(trimmed).map(|_| trimmed.to_owned())
    });
    let is_dead_block =
        title == PLACEHOLDER_TITLE || (destinations.is_empty() && dead_destinations);
    let is_payable = title != PLACEHOLDER_TITLE && !destinations.is_empty();
    Ok(Some(LiveValuePayload {
        title,
        event_guid,
        block_guid,
        feed_guid: nonblank_text(v, "feedGuid"),
        item_guid: nonblank_text(v, "itemGuid"),
        destinations,
        episode_part: None,
        podcast_name: text(v, "podcastName")
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        image,
        is_dead_block,
        is_payable,
        payload_type: text(v, "type").map(str::to_owned),
        group: text(v, "group").map(str::to_owned),
    }))
}
/// Decodes a live value body, with no payload for `{}` (Rainbrook ADR 0012).
///
/// # Errors
/// Returns an error for an invalid JSON object or missing required text.
pub fn decode_live_value(body: &[u8]) -> Result<Option<LiveValuePayload>, DecodeError> {
    decode_object(&serde_json::from_slice::<Value>(body).map_err(|_| DecodeError)?)
}
/// Decodes the metadata object of a snapshot (Rainbrook ADR 0018).
///
/// # Errors
/// Returns an error for a missing metadata object or an invalid payload.
pub fn decode_metadata_snapshot(body: &[u8]) -> Result<Option<LiveValuePayload>, DecodeError> {
    let body: Value = serde_json::from_slice(body).map_err(|_| DecodeError)?;
    decode_object(body.get("metadata").ok_or(DecodeError)?)
}
/// Makes a payload from validated track routes and a play identifier (Rainbrook ADR 0036).
#[must_use]
pub fn on_demand_payload(
    title: &str,
    feed_guid: &str,
    item_guid: &str,
    feed_title: Option<&str>,
    play_id: &str,
    destinations: Vec<LiveValueDestination>,
) -> Option<LiveValuePayload> {
    on_demand_payload_with_episode_part(
        title,
        feed_guid,
        item_guid,
        feed_title,
        play_id,
        destinations,
        None,
    )
}

/// Makes a payload that can also pay the show part of an episode.
#[must_use]
pub fn on_demand_payload_with_episode_part(
    title: &str,
    feed_guid: &str,
    item_guid: &str,
    feed_title: Option<&str>,
    play_id: &str,
    destinations: Vec<LiveValueDestination>,
    episode_part: Option<EpisodePart>,
) -> Option<LiveValuePayload> {
    if destinations.is_empty()
        && !episode_part.as_ref().is_some_and(|part| {
            part.destinations
                .iter()
                .any(|destination| destination.fee || part.song_percentage < 100.0)
        })
    {
        return None;
    }
    Some(LiveValuePayload {
        title: title.into(),
        event_guid: play_id.into(),
        block_guid: format!("play:{play_id}"),
        feed_guid: Some(feed_guid.into()),
        item_guid: Some(item_guid.into()),
        podcast_name: feed_title.filter(|s| !s.is_empty()).map(str::to_owned),
        image: None,
        is_dead_block: title == PLACEHOLDER_TITLE,
        is_payable: title != PLACEHOLDER_TITLE,
        destinations,
        episode_part,
        payload_type: None,
        group: None,
    })
}

// Swift requires an authority host. The url crate repairs `https:///support` into a host.
pub(crate) fn web_url(text: &str) -> Option<Url> {
    let (scheme, rest) = text.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    if rest.starts_with(['/', '?', '#', '\\']) || rest.is_empty() {
        return None;
    }
    Url::parse(text).ok().filter(|url| url.host_str().is_some())
}
