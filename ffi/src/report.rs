//! The binding for report text (musicindex ADR 0164 R-EXPLICIT-6)

use musicindex_api as api;
use musicindex_language::Language;

/// The type of item in a report
#[derive(Clone, Copy, Debug, uniffi::Enum)]
pub enum ReportKind {
    Release,
    Podcast,
    Artist,
    Playlist,
    Track,
    Episode,
    LiveItem,
}

impl From<ReportKind> for api::ReportKind {
    fn from(value: ReportKind) -> Self {
        match value {
            ReportKind::Release => Self::Release,
            ReportKind::Podcast => Self::Podcast,
            ReportKind::Artist => Self::Artist,
            ReportKind::Playlist => Self::Playlist,
            ReportKind::Track => Self::Track,
            ReportKind::Episode => Self::Episode,
            ReportKind::LiveItem => Self::LiveItem,
        }
    }
}

/// The item that the listener reports
#[derive(Clone, Debug, uniffi::Record)]
pub struct ReportSubject {
    pub kind: ReportKind,
    pub title: String,
    pub feed_guid: Option<String>,
    pub track_guid: Option<String>,
}

impl From<ReportSubject> for api::ReportSubject {
    fn from(value: ReportSubject) -> Self {
        Self {
            kind: value.kind.into(),
            title: value.title,
            feed_guid: value.feed_guid,
            track_guid: value.track_guid,
        }
    }
}

/// The subject and text of the email
#[derive(Clone, Debug, uniffi::Record)]
pub struct ReportMessage {
    pub subject: String,
    pub text: String,
}

impl From<api::ReportMessage> for ReportMessage {
    fn from(value: api::ReportMessage) -> Self {
        Self {
            subject: value.subject,
            text: value.text,
        }
    }
}

/// Gives the label for the report menu item
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn report_label(language: String) -> String {
    api::report_label(Language::from_tag(&language))
}

/// Gives the statement for live shows
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn live_statement(language: String) -> String {
    api::live_statement(Language::from_tag(&language))
}

/// Gives the label for the content concern action
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn content_concern_label(language: String) -> String {
    api::content_concern_label(Language::from_tag(&language))
}

/// Gives the report message for an indexed item
///
/// Use the station type to identify a typed station.
#[uniffi::export]
#[must_use]
#[expect(clippy::needless_pass_by_value, reason = "UniFFI takes owned values")]
pub fn report_message(
    subject: ReportSubject,
    app_version: String,
    language: String,
) -> Option<ReportMessage> {
    api::report_message(&subject.into(), &app_version, Language::from_tag(&language))
        .map(Into::into)
}
