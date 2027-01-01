//! Personal playlists (Rainbrook ADR 0044 items 38 to 43).
use super::stored::{APPLE_EPOCH_OFFSET, stored_date, unix_date};
use super::{FollowKind, LibraryFollowRow, LibraryList, LibraryTrack, LibraryView, ListSort};
use musicindex_language::{Language, Message};
use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::collections::BTreeSet;

/// One occurrence of a track
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "D: Deserialize<'de>"))]
pub struct PersonalPlaylistEntry<D = Number> {
    /// The identifier from the app.
    pub id: String,
    /// The track for this occurrence.
    pub track: LibraryTrack<D>,
}
/// A named sequence of track occurrences
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "D: Deserialize<'de>"))]
pub struct PersonalPlaylist<D = Number> {
    /// The identifier from the app.
    pub id: String,
    /// The playlist name.
    pub name: String,
    /// The creation date, with the epoch of the type.
    pub created: D,
    /// The track occurrences in playlist sequence.
    pub entries: Vec<PersonalPlaylistEntry<D>>,
}
/// The iPhone playlist file
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonalPlaylists {
    /// The playlists in stored sequence.
    pub playlists: Vec<PersonalPlaylist>,
}
impl PersonalPlaylists {
    #[must_use]
    pub fn read(json: Option<&[u8]>) -> Self {
        json.and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or_default()
    }
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        // All fields have JSON representations.
        serde_json::to_vec(self).unwrap_or_default()
    }
}
/// An input with Unix dates and identifiers from the app
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaylistsEvent {
    Load {
        json: Option<Vec<u8>>,
    },
    Create {
        id: String,
        name: String,
        entries: Vec<PersonalPlaylistEntry<i64>>,
        now_ms: u64,
    },
    Add {
        playlist_id: String,
        entries: Vec<PersonalPlaylistEntry<i64>>,
    },
    Move {
        playlist_id: String,
        from: Vec<u32>,
        to: u32,
    },
    Remove {
        playlist_id: String,
        entry_ids: Vec<String>,
    },
    Delete {
        playlist_id: String,
    },
    Restore {
        before: PersonalPlaylists,
    },
}
/// A file write for the app
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaylistsEffect {
    SavePlaylists { json: Vec<u8> },
}
/// Playlist rows with Unix dates
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlaylistsView {
    /// The playlists in stored sequence.
    pub playlists: Vec<PersonalPlaylist<i64>>,
}
/// The playlist step function, with no file access
#[derive(Clone, Debug, Default)]
pub struct PlaylistsModel {
    contents: PersonalPlaylists,
}
fn store_entries(entries: Vec<PersonalPlaylistEntry<i64>>) -> Vec<PersonalPlaylistEntry> {
    entries
        .into_iter()
        .map(|entry| PersonalPlaylistEntry {
            id: entry.id,
            track: entry.track.map_date(stored_date),
        })
        .collect()
}
impl PlaylistsModel {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    #[must_use]
    pub fn contents(&self) -> &PersonalPlaylists {
        &self.contents
    }
    #[must_use]
    pub fn view(&self) -> PlaylistsView {
        PlaylistsView {
            playlists: self
                .contents
                .playlists
                .iter()
                .map(|p| PersonalPlaylist {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    created: unix_date(&p.created),
                    entries: p
                        .entries
                        .iter()
                        .map(|e| PersonalPlaylistEntry {
                            id: e.id.clone(),
                            track: e.track.clone().map_date(|d| unix_date(&d)),
                        })
                        .collect(),
                })
                .collect(),
        }
    }
    fn restore(&mut self, before: PersonalPlaylists) {
        for (index, playlist) in before.playlists.into_iter().enumerate() {
            if let Some(current) = self
                .contents
                .playlists
                .iter_mut()
                .find(|p| p.id == playlist.id)
            {
                let mut ids: BTreeSet<_> = current.entries.iter().map(|e| e.id.clone()).collect();
                for (index, entry) in playlist.entries.into_iter().enumerate() {
                    if ids.insert(entry.id.clone()) {
                        current
                            .entries
                            .insert(index.min(current.entries.len()), entry);
                    }
                }
            } else {
                self.contents
                    .playlists
                    .insert(index.min(self.contents.playlists.len()), playlist);
            }
        }
    }
    pub fn update(&mut self, event: PlaylistsEvent) -> Vec<PlaylistsEffect> {
        if let PlaylistsEvent::Load { json } = event {
            self.contents = PersonalPlaylists::read(json.as_deref());
            return vec![];
        }
        let before = self.contents.clone();
        match event {
            PlaylistsEvent::Create {
                id,
                name,
                entries,
                now_ms,
            } => {
                let name = name.trim();
                if !name.is_empty() {
                    #[expect(clippy::cast_precision_loss)]
                    let seconds = now_ms as f64 / 1000.0 - APPLE_EPOCH_OFFSET as f64;
                    if let Some(created) = Number::from_f64(seconds) {
                        self.contents.playlists.push(PersonalPlaylist {
                            id,
                            name: name.into(),
                            created,
                            entries: store_entries(entries),
                        });
                    }
                }
            }
            PlaylistsEvent::Delete { playlist_id } => {
                self.contents.playlists.retain(|p| p.id != playlist_id);
            }
            PlaylistsEvent::Restore { before } => {
                self.restore(before);
            }
            PlaylistsEvent::Add {
                playlist_id,
                entries,
            } => {
                if let Some(p) = self
                    .contents
                    .playlists
                    .iter_mut()
                    .find(|p| p.id == playlist_id)
                {
                    p.entries.extend(store_entries(entries));
                }
            }
            PlaylistsEvent::Remove {
                playlist_id,
                entry_ids,
            } => {
                if let Some(p) = self
                    .contents
                    .playlists
                    .iter_mut()
                    .find(|p| p.id == playlist_id)
                {
                    p.entries.retain(|e| !entry_ids.contains(&e.id));
                }
            }
            PlaylistsEvent::Move {
                playlist_id,
                from,
                to,
            } => {
                if let Some(p) = self
                    .contents
                    .playlists
                    .iter_mut()
                    .find(|p| p.id == playlist_id)
                {
                    let from: BTreeSet<usize> = from.into_iter().map(|i| i as usize).collect();
                    let selected: Vec<_> = from
                        .iter()
                        .filter_map(|i| p.entries.get(*i).cloned())
                        .collect();
                    if !selected.is_empty() {
                        let removed_before = from.iter().filter(|i| **i < to as usize).count();
                        let mut index = 0;
                        p.entries.retain(|_| {
                            let keep = !from.contains(&index);
                            index += 1;
                            keep
                        });
                        let insertion = (to as usize)
                            .saturating_sub(removed_before)
                            .min(p.entries.len());
                        p.entries.splice(insertion..insertion, selected);
                    }
                }
            }
            PlaylistsEvent::Load { .. } => {}
        }
        if before == self.contents {
            vec![]
        } else {
            vec![PlaylistsEffect::SavePlaylists {
                json: self.contents.write(),
            }]
        }
    }
}
/// One playlist section
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum PlaylistsSection {
    Yours,
    Curators,
    PublicList,
}
impl PlaylistsSection {
    #[must_use]
    pub fn title(self, language: Language) -> String {
        let message = match self {
            Self::Yours => Message::LibraryPlaylistSectionYours,
            Self::Curators => Message::LibraryPlaylistSectionCurators,
            Self::PublicList => Message::LibraryPlaylistSectionPublicList,
        };
        language.text(message, &[])
    }
}
/// The three playlist sections
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaylistsSectionsView {
    /// The sorted personal playlists.
    pub personal: Vec<PersonalPlaylist<i64>>,
    /// The followed curator rows.
    pub curators: Vec<LibraryFollowRow>,
    /// The public playlist rows.
    pub public_rows: Vec<LibraryFollowRow>,
    /// The sections to show, in sequence.
    pub sections: Vec<PlaylistsSection>,
}
#[must_use]
pub fn playlists_sections(
    playlists: &PlaylistsView,
    library: &LibraryView,
    sort: ListSort,
) -> PlaylistsSectionsView {
    let sort = if sort == ListSort::Relevance {
        LibraryList::Playlists.sorts()[0]
    } else {
        sort
    };
    let personal = sort.sorted(
        playlists.playlists.clone(),
        |p| &p.name,
        |p| Some(p.created),
    );
    let curators: Vec<_> = library
        .lists
        .public_rows
        .iter()
        .filter(|r| r.follow.kind == FollowKind::Curator)
        .cloned()
        .collect();
    let public_rows: Vec<_> = library
        .lists
        .public_rows
        .iter()
        .filter(|r| r.follow.kind == FollowKind::Playlist)
        .cloned()
        .collect();
    let note = |state: &crate::FilterState| {
        matches!(
            state,
            crate::FilterState::Partial { .. }
                | crate::FilterState::NoRow
                | crate::FilterState::TooManyExclusions
        )
    };
    let mut sections = vec![PlaylistsSection::Yours];
    if !curators.is_empty() {
        sections.push(PlaylistsSection::Curators);
    }
    if !public_rows.is_empty() || note(&library.public_filter) {
        sections.push(PlaylistsSection::PublicList);
    }
    PlaylistsSectionsView {
        personal,
        curators,
        public_rows,
        sections,
    }
}
