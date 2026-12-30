//! Actions for a track row or the player state icon
//!
//! See musicindex ADR 0152 for track row actions.

use super::LibraryItemState;
use musicindex_language::{Language, Message};
use serde::{Deserialize, Serialize};

/// The location of a track row or the player state icon
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackRowPlace {
    List,
    New,
    UpNext,
    Playlist,
    Player,
    Context,
    History,
}

/// The input for the actions of a track row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The app supplies each row fact separately"
)]
pub struct TrackRowInput {
    #[serde(default)]
    pub play_block: Option<crate::PlayBlock>,
    pub place: TrackRowPlace,
    pub state: LibraryItemState,
    pub selecting: bool,
    pub playable: bool,
    pub private_feed: bool,
    #[serde(default)]
    pub has_guids: bool,
}

/// An operation that the app can do for a track row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackRowAction {
    PlayNext,
    AddToQueue,
    AddToPlaylist,
    CopyRssUrl,
    AddToLibrary,
    RemoveFromLibrary,
    Download,
    RemoveDownload,
    RemoveFromPlaylist,
    RemoveFromUpNext,
    MarkHeard,
    Information,
    Report,
}

/// A menu or slide item with a label and a destructive role.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackRowItem {
    pub action: TrackRowAction,
    pub label: String,
    pub destructive: bool,
}

/// The menu and slide actions of a track row.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackRowActions {
    pub menu: Vec<TrackRowItem>,
    /// The first item is nearest to the leading edge.
    pub leading: Vec<TrackRowItem>,
    pub leading_full: Option<TrackRowAction>,
    /// The first item is nearest to the trailing edge.
    pub trailing: Vec<TrackRowItem>,
    pub trailing_full: Option<TrackRowAction>,
}

impl TrackRowAction {
    pub(crate) fn item(self, language: Language) -> TrackRowItem {
        let label = match self {
            Self::PlayNext => language.text(Message::ActionPlayNext, &[]),
            Self::AddToQueue => language.text(Message::ActionAddToQueue, &[]),
            Self::AddToPlaylist => language.text(Message::ActionAddToPlaylist, &[]),
            Self::CopyRssUrl => language.text(Message::ActionCopyRssUrl, &[]),
            Self::AddToLibrary => language.text(Message::ActionAddToLibrary, &[]),
            Self::RemoveFromLibrary => language.text(Message::ActionRemoveFromLibrary, &[]),
            Self::Download => language.text(Message::ActionDownload, &[]),
            Self::RemoveDownload => language.text(Message::ActionRemoveDownload, &[]),
            Self::RemoveFromPlaylist => language.text(Message::ActionRemoveFromPlaylist, &[]),
            Self::RemoveFromUpNext => language.text(Message::ActionRemoveFromUpNext, &[]),
            Self::MarkHeard => language.text(Message::ActionMarkHeard, &[]),
            Self::Information => language.text(Message::InformationTitle, &[]),
            Self::Report => crate::report_label(language),
        };
        TrackRowItem {
            action: self,
            label,
            destructive: matches!(self, Self::RemoveFromPlaylist | Self::RemoveFromUpNext),
        }
    }
}

impl LibraryItemState {
    pub(crate) fn can_add_to_library(&self) -> bool {
        *self == Self::NotInLibrary
    }

    pub(crate) fn can_download(&self) -> bool {
        match self {
            Self::Queued | Self::Downloading { .. } | Self::Downloaded => false,
            Self::NotInLibrary | Self::InLibrary | Self::Failed | Self::Partly { .. } => true,
        }
    }
}

/// Gives the menu and slide actions for a track
///
/// The player state icon has a menu only (musicindex ADR 0126 R-LIBRARY-6).
#[must_use]
pub fn track_row_actions(input: &TrackRowInput, language: Language) -> TrackRowActions {
    use TrackRowAction::{
        AddToLibrary, AddToPlaylist, AddToQueue, CopyRssUrl, Download, MarkHeard, PlayNext,
        RemoveDownload, RemoveFromLibrary, RemoveFromPlaylist, RemoveFromUpNext,
    };
    use TrackRowPlace::{Context, History, List, New, Player, Playlist, UpNext};

    if input.selecting {
        return TrackRowActions::default();
    }

    let download = if input.state.can_download() {
        Download
    } else {
        RemoveDownload
    };
    let show_download = input.play_block.is_none() || download == RemoveDownload;
    let library = if input.state.can_add_to_library() {
        AddToLibrary
    } else {
        RemoveFromLibrary
    };
    let trailing_first = match input.place {
        List | New | Context | History => library,
        UpNext => RemoveFromUpNext,
        Playlist => RemoveFromPlaylist,
        Player => {
            return TrackRowActions {
                menu: vec![library.item(language), AddToPlaylist.item(language)]
                    .into_iter()
                    .chain(show_download.then(|| download.item(language)))
                    .collect(),
                ..TrackRowActions::default()
            };
        }
    };
    let has_play_actions = input.place != UpNext && input.playable && input.play_block.is_none();
    let leading = if has_play_actions {
        vec![PlayNext.item(language), AddToQueue.item(language)]
    } else {
        Vec::new()
    };

    let mut menu = leading.clone();
    if input.place != UpNext && (input.playable || input.play_block.is_some()) {
        menu.push(AddToPlaylist.item(language));
    }
    if input.place != UpNext && input.private_feed {
        menu.push(CopyRssUrl.item(language));
    }
    menu.extend(show_download.then(|| download.item(language)));
    menu.push(trailing_first.item(language));
    let (trailing, trailing_full) = if input.place == New {
        menu.push(MarkHeard.item(language));
        (vec![MarkHeard.item(language)], Some(MarkHeard))
    } else {
        (
            std::iter::once(trailing_first.item(language))
                .chain(show_download.then(|| download.item(language)))
                .collect(),
            matches!(input.place, UpNext | Playlist).then_some(trailing_first),
        )
    };

    if !input.private_feed {
        if input.has_guids {
            menu.push(TrackRowAction::Information.item(language));
        }
        menu.push(TrackRowAction::Report.item(language));
    }

    TrackRowActions {
        menu,
        leading,
        leading_full: has_play_actions.then_some(PlayNext),
        trailing,
        trailing_full,
    }
}
