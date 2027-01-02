//! The app facts for each song payment group.
//!
//! The sources are in `../musicindex-research`.
//! See `research_notes/music-feeds/host-out-of-song-share.md` and
//! `research_notes/podcast-apps/live-value-app-tests.md`.
//! The live fact for Boost Me Bitch comes from `lib/v4v/live-block.ts` at `a860021`.

use crate::song_options::{AppGroup, SongContext};
use serde::Serialize;

/// The source of an app fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FactSource {
    Test,
    Code,
    Operator,
}

impl FactSource {
    /// Gives the key for this source.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Test => "test",
            Self::Code => "code",
            Self::Operator => "operator",
        }
    }
}

/// The part of the boost that the app takes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct AppCut {
    pub percent: f64,
    /// Set when the listener pays the boost plus the app cut.
    pub on_top: bool,
}

impl AppCut {
    /// Gives the key for this app cut
    #[must_use]
    pub const fn key(&self) -> &'static str {
        if self.on_top { "added" } else { "kept" }
    }
}

/// A condition of an app fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppNote {
    /// The live item of the test had no value block of its own.
    NoOwnValueBlock,
    /// An auto-boost pays the show recipients (Rainbrook ADR 0047).
    AutoBoostPaysShow,
    /// A private episode pays the show recipients. This comes from the code and not from a test.
    PrivateEpisodePaysShow,
}

impl AppNote {
    /// Gives the key for this note.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::NoOwnValueBlock => "no-own-value-block",
            Self::AutoBoostPaysShow => "auto-boost-pays-show",
            Self::PrivateEpisodePaysShow => "private-episode-pays-show",
        }
    }
}

/// The payment group of an app and the source of that fact.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct AppFact {
    pub context: SongContext,
    pub group: AppGroup,
    pub app: &'static str,
    /// The type of source for this fact.
    pub source: FactSource,
    /// The date of the test, code or statement, as YYYY-MM-DD.
    pub date: &'static str,
    pub cut: Option<AppCut>,
    pub note: Option<AppNote>,
}

const PODCAST_GURU_CUT: Option<AppCut> = Some(AppCut {
    percent: 5.0,
    on_top: false,
});

const CASTAMATIC_CUT: Option<AppCut> = Some(AppCut {
    percent: 3.0,
    on_top: true,
});

/// The apps in the sequence shown for each group.
pub const APP_FACTS: &[AppFact] = &[
    AppFact {
        context: SongContext::Episode,
        group: AppGroup::FeesFirst,
        app: "Rainbrook",
        source: FactSource::Code,
        date: "2027-01-02",
        cut: None,
        note: None,
    },
    AppFact {
        context: SongContext::Episode,
        group: AppGroup::FeesFirst,
        app: "Podcast Guru",
        source: FactSource::Test,
        date: "2026-12-04",
        cut: PODCAST_GURU_CUT,
        note: None,
    },
    AppFact {
        context: SongContext::Episode,
        group: AppGroup::FeesFirst,
        app: "Castamatic",
        source: FactSource::Test,
        date: "2026-12-04",
        cut: CASTAMATIC_CUT,
        note: None,
    },
    AppFact {
        context: SongContext::Episode,
        group: AppGroup::FeesFirst,
        app: "podverse-rn",
        source: FactSource::Code,
        date: "2025-04-14",
        cut: None,
        note: None,
    },
    AppFact {
        context: SongContext::Episode,
        group: AppGroup::SongPartFirst,
        app: "Boost Me Bitch",
        source: FactSource::Code,
        date: "2026-11-03",
        cut: None,
        note: None,
    },
    AppFact {
        context: SongContext::Episode,
        group: AppGroup::SongPartFirst,
        app: "v4vmusic.com",
        source: FactSource::Operator,
        date: "2027-01-02",
        cut: None,
        note: None,
    },
    AppFact {
        context: SongContext::Episode,
        group: AppGroup::NoSongPayments,
        app: "Podverse v5",
        source: FactSource::Test,
        date: "2026-12-04",
        cut: None,
        note: None,
    },
    AppFact {
        context: SongContext::Live,
        group: AppGroup::FeesFirst,
        app: "Podcast Guru",
        source: FactSource::Test,
        date: "2026-12-04",
        cut: PODCAST_GURU_CUT,
        note: None,
    },
    AppFact {
        context: SongContext::Live,
        group: AppGroup::FeesFirst,
        app: "Rainbrook",
        source: FactSource::Code,
        date: "2026-12-03",
        cut: None,
        note: None,
    },
    AppFact {
        context: SongContext::Live,
        group: AppGroup::FeesFirst,
        app: "Boost Me Bitch",
        source: FactSource::Code,
        date: "2026-11-03",
        cut: None,
        note: None,
    },
    AppFact {
        context: SongContext::Live,
        group: AppGroup::NoSongPayments,
        app: "Castamatic",
        source: FactSource::Test,
        date: "2026-12-04",
        cut: None,
        note: Some(AppNote::NoOwnValueBlock),
    },
];

/// Gives the apps for the context and payment group in table sequence.
pub fn group_apps(context: SongContext, group: AppGroup) -> impl Iterator<Item = &'static AppFact> {
    APP_FACTS
        .iter()
        .filter(move |fact| fact.context == context && fact.group == group)
}

/// How an app selects the recipients of a time split.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OwnRecipientsGroup {
    PlaybackTime,
    ListenerSelects,
    ShowRecipients,
}

impl OwnRecipientsGroup {
    /// Gives the key for this group.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::PlaybackTime => "playback-time",
            Self::ListenerSelects => "listener-selects",
            Self::ShowRecipients => "show-recipients",
        }
    }
}

/// The recipient group of an app and the source of that fact.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct OwnRecipientsFact {
    pub group: OwnRecipientsGroup,
    pub app: &'static str,
    pub source: FactSource,
    /// The date of the source, as YYYY-MM-DD.
    pub date: &'static str,
    pub cut: Option<AppCut>,
    /// The cases where the app does not pay the recipients of the time split.
    pub notes: &'static [AppNote],
}

const RAINBROOK_NOTES: &[AppNote] = &[AppNote::AutoBoostPaysShow, AppNote::PrivateEpisodePaysShow];

/// The app facts for time splits with their own recipients.
///
/// See tests V4, C4, C6 and P3 in `research_notes/podcast-apps/live-value-app-tests.md`.
/// The two Rainbrook apps had temporary tests of their bindings at `c4f0d1b`, with no payment.
/// The cases for a chapter with its own recipients in `api/cases/boost/episode-songs-cases.json` replace them.
pub const OWN_RECIPIENTS_FACTS: &[OwnRecipientsFact] = &[
    OwnRecipientsFact {
        group: OwnRecipientsGroup::PlaybackTime,
        app: "Rainbrook",
        source: FactSource::Test,
        date: "2027-01-02",
        cut: None,
        notes: RAINBROOK_NOTES,
    },
    OwnRecipientsFact {
        group: OwnRecipientsGroup::PlaybackTime,
        app: "Rainbrook for Android",
        source: FactSource::Test,
        date: "2027-01-02",
        cut: None,
        notes: RAINBROOK_NOTES,
    },
    OwnRecipientsFact {
        group: OwnRecipientsGroup::PlaybackTime,
        app: "Podcast Guru",
        source: FactSource::Test,
        date: "2026-12-04",
        cut: PODCAST_GURU_CUT,
        notes: &[],
    },
    OwnRecipientsFact {
        group: OwnRecipientsGroup::ListenerSelects,
        app: "Castamatic",
        source: FactSource::Test,
        date: "2026-12-04",
        cut: CASTAMATIC_CUT,
        notes: &[],
    },
    OwnRecipientsFact {
        group: OwnRecipientsGroup::ShowRecipients,
        app: "Podverse v5",
        source: FactSource::Test,
        date: "2026-12-04",
        cut: None,
        notes: &[],
    },
];
