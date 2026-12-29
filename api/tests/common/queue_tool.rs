use musicindex_api::player::QueueToolReason;
use serde_json::{Value, json};

pub fn check_reason(reason: QueueToolReason, expected: &Value, label: &str) {
    let key = match reason {
        QueueToolReason::LibraryNotRead => "library_not_read",
        QueueToolReason::NoAlbumInLibrary => "no_album_in_library",
        QueueToolReason::AllAlbumsInQueue => "all_albums_in_queue",
        QueueToolReason::NoCurrentItem => "no_current_item",
        QueueToolReason::Episode => "episode",
        QueueToolReason::ArtistReleasesInQueue => "artist_releases_in_queue",
        QueueToolReason::AlbumInQueue => "album_in_queue",
        QueueToolReason::NothingToAdd => "nothing_to_add",
        QueueToolReason::HistoryEmpty => "history_empty",
    };
    assert_eq!(expected.as_str(), Some(key), "{label}");
    assert_eq!(json!(reason), *expected, "{label}");
    assert_eq!(
        serde_json::from_value::<QueueToolReason>(expected.clone()).unwrap(),
        reason,
        "{label}"
    );
}
