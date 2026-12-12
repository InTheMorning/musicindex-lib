//! Download file names (Rainbrook ADR 0044 item 28).
use base64::{
    Engine,
    engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig, URL_SAFE},
};
use percent_encoding::percent_decode_str;

/// Gives the safe file stem, with Base64 padding
#[must_use]
pub fn download_file_stem(track_guid: &str) -> String {
    format!("track-{}", URL_SAFE.encode(track_guid.as_bytes()))
}

/// Gives the file name with the source path extension, or mp3
#[must_use]
pub fn download_file_name(track_guid: &str, audio_url: &str) -> String {
    // Foundation keeps dot segments, so use the original path before URL normalization.
    let source = audio_url.split(['?', '#']).next().unwrap_or("");
    let path = source
        .split_once(':')
        .filter(|(scheme, _)| {
            scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
        })
        .map_or(source, |(_, path)| path);
    let path = path.strip_prefix("//").map_or(path, |authority| {
        authority.find('/').map_or("", |start| &authority[start..])
    });
    let path = percent_decode_str(path).decode_utf8_lossy();
    let component = path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    let extension = component
        .rsplit_once('.')
        .filter(|(stem, ext)| !stem.is_empty() && !ext.is_empty())
        .map_or("mp3", |(_, ext)| ext);
    format!("{}.{extension}", download_file_stem(track_guid))
}

/// Reads the GUID from a download file name
#[must_use]
pub fn download_track_guid(file_name: &str) -> Option<String> {
    let component = file_name.trim_end_matches('/').rsplit('/').next()?;
    let stem = component
        .rsplit_once('.')
        .filter(|(stem, _)| !stem.is_empty())
        .map_or(component, |(stem, _)| stem);
    let encoded = stem.strip_prefix("track-")?;
    let raw = encoded.trim_end_matches('=');
    if raw.is_empty() {
        // Foundation reads four or more padding characters as one zero byte.
        return match encoded.len() {
            0 => Some(String::new()),
            1..=3 => None,
            _ => Some("\0".to_owned()),
        };
    }
    let padding = (4 - raw.len() % 4) % 4;
    if raw.len() % 4 == 1 || encoded.len() - raw.len() < padding {
        return None;
    }
    // Swift changes `-` and `_` and then reads the standard alphabet.
    let encoded = format!(
        "{}{}",
        raw.replace('-', "+").replace('_', "/"),
        "=".repeat(padding)
    );
    let engine = GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        GeneralPurposeConfig::new().with_decode_allow_trailing_bits(true),
    );
    String::from_utf8(engine.decode(&encoded).ok()?).ok()
}
