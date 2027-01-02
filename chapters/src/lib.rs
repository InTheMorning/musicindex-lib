//! Reads and writes Podcast Namespace JSON chapter files
//!
//! The caller supplies the bytes and does all file and network operations.
//! Use [`ChapterFile::from_entries`] to make chapters from an editor entry list.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::{error, fmt};

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use serde_json::{Map, Number, Value};

mod song_times;

#[doc(inline)]
pub use song_times::{EndCause, SongTime, SongTimeError, SongTimes, song_times};

const DEFAULT_VERSION: &str = "1.2.0";

/// A Podcast Namespace JSON chapter file
#[derive(Clone, Debug, PartialEq)]
pub struct ChapterFile {
    /// The format version, when the file gives a string.
    pub version: Option<String>,
    /// The chapters in file sequence.
    pub chapters: Vec<Chapter>,
    /// The fields that have no typed value.
    pub other: Map<String, Value>,
}

/// One chapter in the file
#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    /// Seconds from the start of the episode.
    pub start_time: f64,
    /// The chapter title.
    pub title: Option<String>,
    /// The address of the chapter image.
    pub img: Option<String>,
    /// The address of a related page.
    pub url: Option<String>,
    /// The value `false` hides the chapter from the table of contents.
    pub toc: Option<bool>,
    /// The end in seconds from the start of the episode.
    pub end_time: Option<f64>,
    /// The fields that have no typed value.
    pub other: Map<String, Value>,
}

/// The GUIDs of a song
///
/// A `podcast:remoteItem` can have only a `feedGuid`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongIds {
    /// The GUID of the feed.
    pub feed_guid: String,
    /// The GUID of the item.
    pub item_guid: Option<String>,
}

/// A timed entry from an editor
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimedEntry {
    /// Seconds from the start of the episode.
    pub start_time: f64,
    /// The entry title.
    pub title: String,
    /// The song data, if the entry has a song.
    pub song: Option<TimedSong>,
}

/// The song data of a timed entry
///
/// [`ChapterFile::from_entries`] uses the entry start time and title.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimedSong {
    /// The GUIDs of the song.
    pub ids: SongIds,
    /// The address of the feed.
    pub feed_url: Option<String>,
    /// The length of the song in seconds.
    pub length: Option<f64>,
    /// The end that the editor gives in seconds from the start of the episode.
    pub typed_end: Option<f64>,
}

/// An error in a chapter file or timed entry list
#[derive(Debug)]
pub enum ChapterError {
    /// A JSON read or write error.
    Json(serde_json::Error),
    /// The root is not an object.
    RootObject,
    /// The root has no chapter array.
    ChaptersArray,
    /// The chapter at this position is not an object.
    ChapterObject { index: usize },
    /// A JSON field name or value in the chapter at this position cannot be read.
    ChapterJson {
        index: usize,
        error: serde_json::Error,
    },
    /// The start time at this position is missing or incorrect.
    StartTime { index: usize },
    /// The chapter at this position has an invalid end time.
    EndTime { index: usize },
}

impl fmt::Display for ChapterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(formatter, "Chapter JSON error: {error}"),
            Self::RootObject => formatter.write_str("The chapter file must contain a JSON object."),
            Self::ChaptersArray => formatter.write_str("The chapters field must contain an array."),
            Self::ChapterObject { index } => {
                write!(formatter, "Chapter {index} must be an object.")
            }
            Self::ChapterJson { index, error } => {
                write!(formatter, "JSON error in chapter {index}: {error}")
            }
            Self::StartTime { index } => {
                write!(formatter, "Invalid start time at position {index}.")
            }
            Self::EndTime { index } => write!(formatter, "Invalid end time at position {index}."),
        }
    }
}

impl error::Error for ChapterError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Json(error) | Self::ChapterJson { error, .. } => Some(error),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for ChapterError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl ChapterFile {
    /// Reads chapter JSON with an optional UTF-8 BOM at the start
    ///
    /// # Errors
    ///
    /// Returns an error for invalid JSON, a missing chapter array, or an invalid chapter.
    /// The root and each chapter must have unique field names.
    /// Chapter positions start at 0.
    pub fn read(bytes: &[u8]) -> Result<Self, ChapterError> {
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let root: &RawValue = serde_json::from_slice(bytes)?;
        let mut fields = read_object(root, None)?;
        let chapters = fields
            .remove("chapters")
            .filter(|value| value.get().starts_with('['))
            .ok_or(ChapterError::ChaptersArray)?;
        let chapters: Vec<&RawValue> = serde_json::from_str(chapters.get())?;
        let chapters = chapters
            .into_iter()
            .enumerate()
            .map(|(index, value)| Chapter::read(value, index))
            .collect::<Result<_, _>>()?;
        let mut other = read_fields(fields)?;
        let version = take_typed(&mut other, "version", read_string);
        Ok(Self {
            version,
            chapters,
            other,
        })
    }

    /// Writes indented chapter JSON in the current chapter sequence
    ///
    /// # Errors
    ///
    /// Returns an error if a chapter time is negative or nonfinite, or JSON serialization fails.
    pub fn write(&self) -> Result<Vec<u8>, ChapterError> {
        let chapters = self
            .chapters
            .iter()
            .enumerate()
            .map(|(index, chapter)| chapter.write(index))
            .collect::<Result<_, _>>()?;
        let mut root = self.other.clone();
        if let Some(version) = &self.version {
            root.insert("version".into(), Value::from(version.as_str()));
        } else {
            root.entry("version")
                .or_insert_with(|| Value::from(DEFAULT_VERSION));
        }
        root.insert("chapters".into(), Value::Array(chapters));
        Ok(serde_json::to_vec_pretty(&root)?)
    }

    /// Makes a chapter file from the start times and titles of timed entries
    ///
    /// The chapters follow the sequence of the start times.
    /// Chapters with equal start times keep their input sequence.
    ///
    /// # Errors
    ///
    /// Returns an error at the input position of a negative or nonfinite start time.
    pub fn from_entries(entries: &[TimedEntry]) -> Result<Self, ChapterError> {
        let mut chapters = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let start_time =
                    valid_time(entry.start_time).ok_or(ChapterError::StartTime { index })?;
                Ok::<_, ChapterError>(Chapter {
                    start_time,
                    title: Some(entry.title.clone()).filter(|title| !title.is_empty()),
                    img: None,
                    url: None,
                    toc: None,
                    end_time: None,
                    other: Map::new(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        chapters.sort_by(|left, right| left.start_time.total_cmp(&right.start_time));
        Ok(Self {
            version: Some(DEFAULT_VERSION.into()),
            chapters,
            other: Map::new(),
        })
    }
}

impl Chapter {
    fn read(value: &RawValue, index: usize) -> Result<Self, ChapterError> {
        let mut fields = read_object(value, Some(index))?;
        let start_time = fields
            .remove("startTime")
            .and_then(read_start_time)
            .and_then(valid_time)
            .ok_or(ChapterError::StartTime { index })?;
        let mut other =
            read_fields(fields).map_err(|error| ChapterError::ChapterJson { index, error })?;
        Ok(Self {
            start_time,
            title: take_typed(&mut other, "title", read_string),
            img: take_typed(&mut other, "img", read_string),
            url: take_typed(&mut other, "url", read_string),
            toc: take_typed(&mut other, "toc", Value::as_bool),
            end_time: take_typed(&mut other, "endTime", Value::as_f64),
            other,
        })
    }

    fn write(&self, index: usize) -> Result<Value, ChapterError> {
        let start_time = time_number(self.start_time).ok_or(ChapterError::StartTime { index })?;
        let mut fields = self.other.clone();
        fields.insert("startTime".into(), Value::Number(start_time));
        for (key, value) in [
            ("title", self.title.as_deref()),
            ("img", self.img.as_deref()),
            ("url", self.url.as_deref()),
        ] {
            if let Some(value) = value {
                fields.insert(key.into(), Value::from(value));
            }
        }
        if let Some(toc) = self.toc {
            fields.insert("toc".into(), Value::Bool(toc));
        }
        let end_time = self
            .end_time
            .or_else(|| fields.get("endTime").and_then(Value::as_f64));
        if let Some(end_time) = end_time {
            let end_time = time_number(end_time).ok_or(ChapterError::EndTime { index })?;
            fields.insert("endTime".into(), Value::Number(end_time));
        }
        Ok(Value::Object(fields))
    }
}

fn read_object(
    value: &RawValue,
    index: Option<usize>,
) -> Result<BTreeMap<String, &RawValue>, ChapterError> {
    let json = value.get();
    if !json.starts_with('{') {
        return Err(match index {
            Some(index) => ChapterError::ChapterObject { index },
            None => ChapterError::RootObject,
        });
    }
    serde_json::Deserializer::from_str(json)
        .deserialize_map(ObjectFields)
        .map_err(|error| match index {
            Some(index) => ChapterError::ChapterJson { index, error },
            None => ChapterError::Json(error),
        })
}

struct ObjectFields;

impl<'de> Visitor<'de> for ObjectFields {
    type Value = BTreeMap<String, &'de RawValue>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object with unique field names")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut fields = BTreeMap::new();
        while let Some(key) = map.next_key()? {
            match fields.entry(key) {
                Entry::Vacant(entry) => entry.insert(map.next_value()?),
                Entry::Occupied(entry) => {
                    return Err(de::Error::custom(format_args!(
                        "The field name {:?} must be unique.",
                        entry.key()
                    )));
                }
            };
        }
        Ok(fields)
    }
}

fn read_fields(fields: BTreeMap<String, &RawValue>) -> serde_json::Result<Map<String, Value>> {
    fields
        .into_iter()
        .map(|(key, value)| Ok((key, serde_json::from_str(value.get())?)))
        .collect()
}

fn take_typed<T>(
    fields: &mut Map<String, Value>,
    key: &str,
    convert: impl FnOnce(&Value) -> Option<T>,
) -> Option<T> {
    let typed = fields.get(key).and_then(convert)?;
    fields.remove(key);
    Some(typed)
}

fn read_string(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn read_start_time(value: &RawValue) -> Option<f64> {
    let json = value.get();
    if json.starts_with('"') {
        return serde_json::from_str::<String>(json).ok()?.parse().ok();
    }
    serde_json::from_str(json).ok()
}

fn valid_time(time: f64) -> Option<f64> {
    // Change negative zero to positive zero.
    (time.is_finite() && time >= 0.0).then_some(time + 0.0)
}

fn time_number(time: f64) -> Option<Number> {
    let time = valid_time(time)?;
    // Use an integer below 2^64. JSON uses exponent notation above that limit.
    if time.fract() == 0.0 && time < 18_446_744_073_709_551_616.0 {
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let integer = time as u64;
        return Some(Number::from(integer));
    }
    Number::from_f64(time)
}
