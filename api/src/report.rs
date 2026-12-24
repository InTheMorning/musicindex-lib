//! Report text for indexed content (musicindex ADR 0164 R-EXPLICIT-6)

use crate::is_private_key;
use musicindex_language::{Language, Message, Value};

/// The type of item in a report
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportKind {
    Release,
    Podcast,
    Artist,
    Playlist,
    Track,
    Episode,
    LiveItem,
}

/// The item that the listener reports
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportSubject {
    pub kind: ReportKind,
    pub title: String,
    pub feed_guid: Option<String>,
    pub track_guid: Option<String>,
}

/// The subject and text of the email
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportMessage {
    pub subject: String,
    pub text: String,
}

/// Gives the label for the report menu item
///
/// # Examples
///
/// ```
/// use musicindex_api::report_label;
/// use musicindex_language::Language;
/// assert_eq!(report_label(Language::En), "Report This Content");
/// ```
#[must_use]
pub fn report_label(language: Language) -> String {
    language.text(Message::ActionReport, &[])
}

/// Gives the statement for live shows (musicindex ADR 0164 R-EXPLICIT-7)
#[must_use]
pub fn live_statement(language: Language) -> String {
    language.text(Message::LiveNotReviewed, &[])
}

/// Gives the label for the content concern action (musicindex ADR 0164 R-EXPLICIT-8)
#[must_use]
pub fn content_concern_label(language: Language) -> String {
    language.text(Message::ActionReportConcern, &[])
}

/// Gives the report message for an indexed item
///
/// A private feed key gives `None`. A typed station has a local ID and no feed GUID.
/// Use the station type to identify a typed station.
#[must_use]
pub fn report_message(
    subject: &ReportSubject,
    app_version: &str,
    language: Language,
) -> Option<ReportMessage> {
    if subject.feed_guid.as_deref().is_some_and(is_private_key) {
        return None;
    }

    let kind = language.text(
        match subject.kind {
            ReportKind::Release => Message::RowRelease,
            ReportKind::Podcast => Message::ReportPodcast,
            ReportKind::Artist => Message::PageArtist,
            ReportKind::Playlist => Message::RowPlaylist,
            ReportKind::Track => Message::RowTrack,
            ReportKind::Episode => Message::RowEpisode,
            ReportKind::LiveItem => Message::ReportLiveItem,
        },
        &[],
    );
    let title = single_line(&subject.title);
    let mut lines = Vec::new();
    if !title.is_empty() {
        lines.push(language.text(
            Message::ReportTitle,
            &[("kind", Value::Text(&kind)), ("title", Value::Text(&title))],
        ));
    }
    for (message, key, value) in [
        (
            Message::ReportFeedGuid,
            "guid",
            subject.feed_guid.as_deref(),
        ),
        (
            Message::ReportTrackGuid,
            "guid",
            subject.track_guid.as_deref(),
        ),
        (Message::ReportAppVersion, "version", Some(app_version)),
    ] {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            lines.push(language.text(message, &[(key, Value::Text(&single_line(value)))]));
        }
    }
    lines.extend([
        String::new(),
        language.text(Message::ReportReason, &[]),
        String::new(),
    ]);

    Some(ReportMessage {
        subject: language.text(Message::ReportSubject, &[("title", Value::Text(&title))]),
        text: lines.join("\n"),
    })
}

fn single_line(text: &str) -> String {
    text.replace(
        |ch: char| ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}'),
        " ",
    )
}
