//! Playlist bindings (musicindex ADR 0117 R-CORE-1).
use crate::library::{LibraryBindingError, LibraryFollowRow, LibraryTrack, LibraryView, ListSort};
use musicindex_api::library as core;
use musicindex_language::Language;
use std::sync::{Arc, Mutex};
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PersonalPlaylistEntry {
    /// The identifier from the app.
    pub id: String,
    /// The track for this occurrence.
    pub track: LibraryTrack,
}
impl TryFrom<PersonalPlaylistEntry> for core::PersonalPlaylistEntry<i64> {
    type Error = LibraryBindingError;
    fn try_from(e: PersonalPlaylistEntry) -> Result<Self, Self::Error> {
        Ok(Self {
            id: e.id,
            track: e.track.try_into()?,
        })
    }
}
impl From<core::PersonalPlaylistEntry<i64>> for PersonalPlaylistEntry {
    fn from(e: core::PersonalPlaylistEntry<i64>) -> Self {
        Self {
            id: e.id,
            track: e.track.into(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PersonalPlaylist {
    /// The identifier from the app.
    pub id: String,
    /// The playlist name.
    pub name: String,
    /// The creation date, with the epoch of the type.
    pub created: i64,
    /// The track occurrences in playlist sequence.
    pub entries: Vec<PersonalPlaylistEntry>,
}
impl From<core::PersonalPlaylist<i64>> for PersonalPlaylist {
    fn from(p: core::PersonalPlaylist<i64>) -> Self {
        Self {
            id: p.id,
            name: p.name,
            created: p.created,
            entries: p.entries.into_iter().map(Into::into).collect(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PlaylistsView {
    /// The playlists in stored sequence.
    pub playlists: Vec<PersonalPlaylist>,
}
impl From<core::PlaylistsView> for PlaylistsView {
    fn from(v: core::PlaylistsView) -> Self {
        Self {
            playlists: v.playlists.into_iter().map(Into::into).collect(),
        }
    }
}
#[derive(Clone, Debug, uniffi::Enum)]
pub enum PlaylistsEvent {
    Load {
        json: Option<Vec<u8>>,
    },
    Create {
        id: String,
        name: String,
        entries: Vec<PersonalPlaylistEntry>,
        now_ms: u64,
    },
    Add {
        playlist_id: String,
        entries: Vec<PersonalPlaylistEntry>,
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
}
impl TryFrom<PlaylistsEvent> for core::PlaylistsEvent {
    type Error = LibraryBindingError;
    fn try_from(e: PlaylistsEvent) -> Result<Self, Self::Error> {
        Ok(match e {
            PlaylistsEvent::Load { json } => Self::Load { json },
            PlaylistsEvent::Create {
                id,
                name,
                entries,
                now_ms,
            } => Self::Create {
                id,
                name,
                entries: entries
                    .into_iter()
                    .map(TryInto::try_into)
                    .collect::<Result<_, _>>()?,
                now_ms,
            },
            PlaylistsEvent::Add {
                playlist_id,
                entries,
            } => Self::Add {
                playlist_id,
                entries: entries
                    .into_iter()
                    .map(TryInto::try_into)
                    .collect::<Result<_, _>>()?,
            },
            PlaylistsEvent::Move {
                playlist_id,
                from,
                to,
            } => Self::Move {
                playlist_id,
                from,
                to,
            },
            PlaylistsEvent::Remove {
                playlist_id,
                entry_ids,
            } => Self::Remove {
                playlist_id,
                entry_ids,
            },
            PlaylistsEvent::Delete { playlist_id } => Self::Delete { playlist_id },
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PlaylistsEffect {
    SavePlaylists { json: Vec<u8> },
}
impl From<core::PlaylistsEffect> for PlaylistsEffect {
    fn from(e: core::PlaylistsEffect) -> Self {
        match e {
            core::PlaylistsEffect::SavePlaylists { json } => Self::SavePlaylists { json },
        }
    }
}
#[derive(Debug, uniffi::Object)]
pub struct PlaylistsSnapshot {
    contents: core::PersonalPlaylists,
}
#[derive(Debug, Default, uniffi::Object)]
pub struct PlaylistsModel {
    model: Mutex<core::PlaylistsModel>,
}
#[uniffi::export]
impl PlaylistsModel {
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Applies one playlist event.
    ///
    /// # Errors
    /// Returns an error when an opaque track JSON field cannot be read.
    pub fn update(
        &self,
        event: PlaylistsEvent,
    ) -> Result<Vec<PlaylistsEffect>, LibraryBindingError> {
        let event = event.try_into()?;
        Ok(crate::lock(&self.model)
            .update(event)
            .into_iter()
            .map(Into::into)
            .collect())
    }
    pub fn view(&self) -> PlaylistsView {
        crate::lock(&self.model).view().into()
    }
    pub fn snapshot(&self) -> Arc<PlaylistsSnapshot> {
        Arc::new(PlaylistsSnapshot {
            contents: crate::lock(&self.model).contents().clone(),
        })
    }
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI takes an object through Arc."
    )]
    pub fn restore(&self, snapshot: Arc<PlaylistsSnapshot>) -> Vec<PlaylistsEffect> {
        crate::lock(&self.model)
            .update(core::PlaylistsEvent::Restore {
                before: snapshot.contents.clone(),
            })
            .into_iter()
            .map(Into::into)
            .collect()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PlaylistsSection {
    Yours,
    Curators,
    PublicList,
}
impl From<core::PlaylistsSection> for PlaylistsSection {
    fn from(s: core::PlaylistsSection) -> Self {
        match s {
            core::PlaylistsSection::Yours => Self::Yours,
            core::PlaylistsSection::Curators => Self::Curators,
            core::PlaylistsSection::PublicList => Self::PublicList,
        }
    }
}
#[uniffi::export]
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI passes the language by value."
)]
pub fn playlists_section_title(section: PlaylistsSection, language: String) -> String {
    match section {
        PlaylistsSection::Yours => core::PlaylistsSection::Yours,
        PlaylistsSection::Curators => core::PlaylistsSection::Curators,
        PlaylistsSection::PublicList => core::PlaylistsSection::PublicList,
    }
    .title(Language::from_tag(&language))
}
#[derive(Clone, Debug, uniffi::Record)]
pub struct PlaylistsSectionsView {
    /// The sorted personal playlists.
    pub personal: Vec<PersonalPlaylist>,
    /// The followed curator rows.
    pub curators: Vec<LibraryFollowRow>,
    /// The public playlist rows.
    pub public_rows: Vec<LibraryFollowRow>,
    /// The sections to show, in sequence.
    pub sections: Vec<PlaylistsSection>,
}
#[uniffi::export]
#[expect(
    clippy::needless_pass_by_value,
    reason = "UniFFI takes an object through Arc."
)]
pub fn playlists_sections(
    playlists: Arc<PlaylistsSnapshot>,
    library: LibraryView,
    sort: ListSort,
) -> PlaylistsSectionsView {
    let mut model = core::PlaylistsModel::new();
    model.update(core::PlaylistsEvent::Load {
        json: Some(playlists.contents.write()),
    });
    let library = core::LibraryView {
        public_filter: filter_state(library.public_filter),
        lists: core::LibraryListsView {
            public_rows: library
                .lists
                .public_rows
                .into_iter()
                .map(Into::into)
                .collect(),
            ..core::LibraryListsView::default()
        },
        ..core::LibraryView::default()
    };
    let v = core::playlists_sections(&model.view(), &library, sort.into());
    PlaylistsSectionsView {
        personal: v.personal.into_iter().map(Into::into).collect(),
        curators: v.curators.into_iter().map(Into::into).collect(),
        public_rows: v.public_rows.into_iter().map(Into::into).collect(),
        sections: v.sections.into_iter().map(Into::into).collect(),
    }
}

fn filter_state(v: crate::api::FilterState) -> musicindex_api::FilterState {
    use crate::api::FilterState as F;
    match v {
        F::Off => musicindex_api::FilterState::Off,
        F::Full => musicindex_api::FilterState::Full,
        F::NoRow => musicindex_api::FilterState::NoRow,
        F::Partial { missing, note } => musicindex_api::FilterState::Partial { missing, note },
        F::TooManyExclusions { note } => musicindex_api::FilterState::TooManyExclusions { note },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_track_json_is_atomic_and_poisoned_locks_recover() {
        let contents = core::LibraryContents::read(Some(include_bytes!(
            "../../api/cases/library/iphone-library-current.json"
        )));
        let mut track: LibraryTrack = contents.all_tracks()[0].clone().into();
        let model = PlaylistsModel::new();
        model
            .update(PlaylistsEvent::Create {
                id: "p".into(),
                name: "P".into(),
                entries: vec![PersonalPlaylistEntry {
                    id: "e".into(),
                    track: track.clone(),
                }],
                now_ms: u64::MAX,
            })
            .unwrap();
        let before = model.view();
        track.source = Some("{".into());
        assert!(
            model
                .update(PlaylistsEvent::Add {
                    playlist_id: "p".into(),
                    entries: vec![PersonalPlaylistEntry {
                        id: "invalid".into(),
                        track
                    }]
                })
                .is_err()
        );
        assert_eq!(model.view(), before);
        assert_eq!(
            model
                .update(PlaylistsEvent::Move {
                    playlist_id: "p".into(),
                    from: vec![u32::MAX],
                    to: u32::MAX
                })
                .unwrap()
                .len(),
            0
        );
        crate::test_support::poison(&model.model);
        let snapshot = model.snapshot();
        assert_eq!(model.view(), before);
        assert_eq!(model.restore(snapshot).len(), 0);
    }
}
