//! Checks song metadata against the cases for Studio ADR 0389.

use musicindex_api::Song;
use musicindex_api::generated::{FeedResponse, SearchResponseItem};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Case<T> {
    name: String,
    input: T,
    expected: Value,
}

#[derive(Deserialize)]
struct SongCases {
    search_rows: Vec<Case<SearchResponseItem>>,
    feed_tracks: Vec<Case<FeedResponse>>,
}

#[test]
fn song_cases() {
    let cases: SongCases = serde_json::from_str(include_str!("../cases/song-cases.json")).unwrap();

    for case in cases.search_rows {
        let song = Song::from_search_row(&case.input);
        assert_eq!(
            serde_json::to_value(song).unwrap(),
            case.expected,
            "{}",
            case.name
        );
    }

    for case in cases.feed_tracks {
        let feed = &case.input;
        let [track] = feed.tracks.as_deref().unwrap_or_default() else {
            panic!("{}: Supply one track.", case.name);
        };
        let song = Song::from_feed_track(track, feed);
        assert_eq!(
            serde_json::to_value(song).unwrap(),
            case.expected,
            "{}",
            case.name
        );
    }
}
