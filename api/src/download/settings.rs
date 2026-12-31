//! Download settings and their texts (musicindex ADR 0177).
use crate::MediumGroup;
use musicindex_language::{Language, Message};
use serde::{Deserialize, Serialize};

/// The download settings for one type
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadTypeSettings {
    /// Download items added to the Library.
    pub auto_download: bool,
    /// Use only a network that is not metered.
    pub wifi_only: bool,
}

impl Default for DownloadTypeSettings {
    fn default() -> Self {
        Self {
            auto_download: false,
            wifi_only: true,
        }
    }
}

/// The settings for music and for podcasts
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadSettings {
    /// The music settings.
    pub music: DownloadTypeSettings,
    /// The podcast settings.
    pub podcasts: DownloadTypeSettings,
}

impl DownloadSettings {
    /// Gives the settings of a group
    #[must_use]
    pub fn for_group(self, group: MediumGroup) -> DownloadTypeSettings {
        match group {
            MediumGroup::Music => self.music,
            MediumGroup::Podcast => self.podcasts,
        }
    }
}

/// The network kind reported by the app
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadNetwork {
    /// There is no network.
    None,
    /// The system reports a metered network.
    Metered,
    /// The system reports a network that is not metered.
    NotMetered,
}

impl DownloadTypeSettings {
    pub(super) fn permits(self, network: Option<DownloadNetwork>) -> bool {
        if self.wifi_only {
            network == Some(DownloadNetwork::NotMetered)
        } else {
            network != Some(DownloadNetwork::None)
        }
    }
}

/// The texts and switch values for a download settings group
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DownloadSettingsGroupView {
    /// The group heading.
    pub heading: String,
    /// The label of the Auto-download switch.
    pub auto_download_label: String,
    /// The help text of the Auto-download switch.
    pub auto_download_help: String,
    /// The value of the Auto-download switch.
    pub auto_download: bool,
    /// The label of the Wi-Fi only switch.
    pub wifi_only_label: String,
    /// The value of the Wi-Fi only switch.
    pub wifi_only: bool,
}

/// The Library row value and its download settings groups
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DownloadSettingsView {
    /// The value of the Library row in Settings.
    pub library_value: String,
    /// The first group.
    pub music: DownloadSettingsGroupView,
    /// The second group.
    pub podcasts: DownloadSettingsGroupView,
}

/// Gives the Library row value and the two settings groups
#[must_use]
pub fn download_settings_view(
    settings: DownloadSettings,
    language: Language,
) -> DownloadSettingsView {
    let value = match (
        settings.music.auto_download,
        settings.podcasts.auto_download,
    ) {
        (false, false) => Message::DownloadAutoOff,
        (true, false) => Message::DownloadAutoMusic,
        (false, true) => Message::DownloadAutoPodcasts,
        (true, true) => Message::DownloadAutoOn,
    };
    let group = |heading, help, values: DownloadTypeSettings| DownloadSettingsGroupView {
        heading: language.text(heading, &[]),
        auto_download_label: language.text(Message::DownloadAutoLabel, &[]),
        auto_download_help: language.text(help, &[]),
        auto_download: values.auto_download,
        wifi_only_label: language.text(Message::DownloadWifiOnly, &[]),
        wifi_only: values.wifi_only,
    };
    DownloadSettingsView {
        library_value: language.text(value, &[]),
        music: group(
            Message::DownloadMusic,
            Message::DownloadAutoMusicHelp,
            settings.music,
        ),
        podcasts: group(
            Message::ScopePodcasts,
            Message::DownloadAutoPodcastsHelp,
            settings.podcasts,
        ),
    }
}
