use musicindex_chapters::{EndCause, SongIds, SongTimeError, TimedEntry, TimedSong, song_times};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Case {
    name: String,
    episode_length: Option<f64>,
    entries: Vec<TimedEntry>,
    expected: Value,
}

#[test]
fn song_times_match_the_json_cases() {
    let cases: Vec<Case> = serde_json::from_str(include_str!("../cases/song-times.json")).unwrap();
    for case in cases {
        let result = song_times(&case.entries, case.episode_length);
        let json = serde_json::from_slice::<Value>(&serde_json::to_vec(&result).unwrap()).unwrap();
        assert_eq!(json, case.expected, "{}", case.name);
    }
}

fn song(start_time: f64, length: Option<f64>, typed_end: Option<f64>) -> TimedEntry {
    TimedEntry {
        start_time,
        title: String::new(),
        song: Some(TimedSong {
            ids: SongIds {
                feed_guid: "feed".into(),
                item_guid: None,
            },
            feed_url: None,
            length,
            typed_end,
        }),
    }
}

#[test]
fn nonfinite_lengths_are_unknown_and_nonfinite_times_are_errors() {
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let entries = [
            song(1.0, Some(invalid), None),
            song(invalid, None, None),
            song(4.0, None, Some(invalid)),
            song(5.0, Some(invalid), None),
        ];
        let result = song_times(&entries, Some(invalid));
        assert_eq!(
            result.errors,
            [
                SongTimeError::StartTime { entry: 1 },
                SongTimeError::TypedEnd { entry: 2 },
            ]
        );
        assert_eq!(result.songs.len(), 2);
        assert_eq!(result.songs[0].duration, Some(3.0));
        assert_eq!(result.songs[0].cause, EndCause::NextSong);
        assert_eq!(result.songs[1].duration, None);
        assert_eq!(result.songs[1].cause, EndCause::NotKnown);
    }
}

#[test]
fn half_milliseconds_round_up_and_times_outside_the_range_do_not_saturate() {
    let entries = [
        song(-0.0, Some(0.1_f64 + 0.2), None),
        song(0.3005, Some(f64::MAX), None),
        song(f64::MAX, None, None),
    ];
    let result = song_times(&entries, Some(f64::MAX));
    assert_eq!(result.errors, [SongTimeError::StartTime { entry: 2 }]);
    assert_eq!(result.songs.len(), 2);
    assert_eq!(result.songs[0].duration, Some(0.3));
    assert_eq!(result.songs[0].start_time.to_bits(), 0.0_f64.to_bits());
    assert_eq!(result.songs[1].start_time.to_bits(), 0.301_f64.to_bits());
    assert_eq!(result.songs[1].duration, None);
}
