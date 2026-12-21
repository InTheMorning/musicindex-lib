//! Menu and slide actions for a track row (musicindex ADR 0152).

use super::LibraryItemState;
use serde::{Deserialize, Serialize};

/// The location of a track row
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackRowPlace {
    List,
    New,
    UpNext,
    Playlist,
}

/// The input for the actions of a track row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackRowInput {
    pub place: TrackRowPlace,
    pub state: LibraryItemState,
    pub selecting: bool,
    pub playable: bool,
    pub private_feed: bool,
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
    pub(crate) fn item(self) -> TrackRowItem {
        let label = match self {
            Self::PlayNext => "Play Next",
            Self::AddToQueue => "Add to Queue",
            Self::AddToPlaylist => "Add to Playlist…",
            Self::CopyRssUrl => "Copy RSS URL",
            Self::AddToLibrary => "Add to Library",
            Self::RemoveFromLibrary => "Remove from Library",
            Self::Download => "Download",
            Self::RemoveDownload => "Remove Download",
            Self::RemoveFromPlaylist => "Remove from Playlist",
            Self::RemoveFromUpNext => "Remove",
            Self::MarkHeard => "Mark as Heard",
        };
        TrackRowItem {
            action: self,
            label: label.into(),
            destructive: matches!(self, Self::RemoveFromPlaylist | Self::RemoveFromUpNext),
        }
    }
}

/// Gives the menu and slide actions for one track row.
#[must_use]
pub fn track_row_actions(input: &TrackRowInput) -> TrackRowActions {
    use TrackRowAction::{
        AddToLibrary, AddToPlaylist, AddToQueue, CopyRssUrl, Download, MarkHeard, PlayNext,
        RemoveDownload, RemoveFromLibrary, RemoveFromPlaylist, RemoveFromUpNext,
    };
    use TrackRowPlace::{List, New, Playlist, UpNext};

    if input.selecting {
        return TrackRowActions::default();
    }

    let download = match input.state {
        LibraryItemState::Queued
        | LibraryItemState::Downloading { .. }
        | LibraryItemState::Downloaded => RemoveDownload,
        LibraryItemState::NotInLibrary
        | LibraryItemState::InLibrary
        | LibraryItemState::Failed
        | LibraryItemState::Partly { .. } => Download,
    };
    let trailing_first = match input.place {
        List | New if input.state == LibraryItemState::NotInLibrary => AddToLibrary,
        List | New => RemoveFromLibrary,
        UpNext => RemoveFromUpNext,
        Playlist => RemoveFromPlaylist,
    };
    let has_play_actions = input.place != UpNext && input.playable;
    let leading = if has_play_actions {
        vec![PlayNext.item(), AddToQueue.item()]
    } else {
        Vec::new()
    };

    let mut menu = leading.clone();
    if has_play_actions {
        menu.push(AddToPlaylist.item());
    }
    if input.place != UpNext && input.private_feed {
        menu.push(CopyRssUrl.item());
    }
    menu.extend([download.item(), trailing_first.item()]);
    let (trailing, trailing_full) = if input.place == New {
        menu.push(MarkHeard.item());
        (vec![MarkHeard.item()], Some(MarkHeard))
    } else {
        (
            vec![trailing_first.item(), download.item()],
            (input.place != List).then_some(trailing_first),
        )
    };

    TrackRowActions {
        menu,
        leading,
        leading_full: has_play_actions.then_some(PlayNext),
        trailing,
        trailing_full,
    }
}
