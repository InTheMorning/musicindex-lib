use musicindex_language::{
    Language, Message, Value, date::short_date, number::cut_percent, song_option::values_text,
};
use musicindex_value::amount::{AmountError, Entry};
use musicindex_value::song_apps::{
    APP_FACTS, AppNote, FactSource, OWN_RECIPIENTS_FACTS, group_apps,
};
use musicindex_value::song_options::{
    AppGroup, OptionId, SongContext, SongOption, SongSettings, song_option, song_options,
};
use serde_json::{json, to_value};

use AppGroup::{FeesFirst, NoSongPayments, SongPartFirst};
use OptionId::{InUse, Other, Song95, Song95Fee, Song99, Song99Fee, Song100Fee};
use SongContext::{Episode, Live};

fn entries<const N: usize>(shares: [f64; N]) -> [Entry; N] {
    shares.map(|share| Entry {
        share: Some(share),
        fee: false,
    })
}

fn ids(rows: &[SongOption]) -> Vec<OptionId> {
    rows.iter().map(|row| row.id).collect()
}

#[test]
fn empty_and_single_recipient_lists_have_no_fee_presets() {
    for recipients in [&[][..], &entries([1.0])] {
        let rows = song_options(recipients, 75.0, &[], Episode).unwrap();
        assert_eq!(ids(&rows), [InUse, Song99, Song95]);
        for row in rows {
            assert_eq!(row.fees, vec![false; recipients.len()]);
            assert_eq!(row.tracks, vec![true; recipients.len()]);
            assert!(!row.fees_take_all);
            for group in row.groups {
                assert_eq!(group.result.recipients.len(), recipients.len());
                assert_eq!(group.largest_tracker, (!recipients.is_empty()).then_some(0));
            }
        }
    }
}

#[test]
fn presets_use_the_smallest_positive_tracker_share_and_reset_fee_flags() {
    let mut recipients = entries([50.0, 49.0, 1.0]);
    recipients[0].fee = true;
    for trackers in [&[0, 1, 2][..], &[], &[99], &[2, 2, 99]] {
        let rows = song_options(&recipients, 75.0, trackers, Episode).unwrap();
        assert_eq!(
            ids(&rows),
            [InUse, Song99, Song99Fee, Song100Fee, Song95, Song95Fee]
        );
        assert_eq!(rows[0].fees, [true, false, false]);
        assert_eq!(rows[1].fees, [false, false, false]);
        for index in [2, 3, 5] {
            assert_eq!(rows[index].fees, [false, false, true]);
        }
    }

    let rows = song_options(&recipients, 75.0, &[0, 1, 99], Episode).unwrap();
    assert_eq!(ids(&rows), [InUse, Song99, Song95]);
    assert_eq!(rows[0].tracks, [true, true, false]);

    let rows = song_options(&entries([0.0, 50.0, 1.0]), 75.0, &[], Episode).unwrap();
    assert_eq!(rows[2].fees, [false, false, true]);
    let rows = song_options(&entries([0.0, 50.0, 1.0]), 75.0, &[0], Episode).unwrap();
    assert_eq!(ids(&rows), [InUse, Song99, Song95]);
}

#[test]
fn preset_limit_uses_unrounded_percent_and_excludes_ties() {
    for (shares, has_fee_presets) in [
        ([500.0, 490.0, 10.0], true),
        ([1.0, 1.0, 1.0], false),
        ([1.0, 1.0, 98.0], false),
        ([50.0, 45.0, 5.0], true),
        ([50.0, 44.999, 5.001], false),
    ] {
        let rows = song_options(&entries(shares), 75.0, &[], Live).unwrap();
        assert_eq!(
            rows.len(),
            if has_fee_presets { 6 } else { 3 },
            "{shares:?}"
        );
    }
}

#[test]
fn matching_presets_become_the_first_row() {
    let mut recipients = entries([50.0, 49.0, 1.0]);
    let rows = song_options(&recipients, 99.0, &[], Episode).unwrap();
    assert_eq!(
        ids(&rows),
        [Song99, Song99Fee, Song100Fee, Song95, Song95Fee]
    );
    recipients[2].fee = true;
    let rows = song_options(&recipients, 99.0, &[], Episode).unwrap();
    assert_eq!(
        ids(&rows),
        [Song99Fee, Song99, Song100Fee, Song95, Song95Fee]
    );
    assert!(rows[0].in_use);
    assert!(rows[1..].iter().all(|row| !row.in_use));

    recipients[1].fee = true;
    let rows = song_options(&recipients, 99.0, &[], Episode).unwrap();
    assert_eq!(
        ids(&rows),
        [InUse, Song99, Song99Fee, Song100Fee, Song95, Song95Fee]
    );
    let manual = song_option(&recipients, 99.0, &[2], Episode).unwrap();
    assert_eq!(manual.id, Other);
    assert!(!manual.in_use);
    assert_eq!(manual.tracks, [false, false, true]);
    assert_eq!(
        manual.settings(),
        SongSettings {
            song_part: 99.0,
            fees: vec![false, true, true],
        }
    );
}

#[test]
fn groups_compare_percents_with_the_first_group() {
    let episode = song_options(&entries([50.0, 49.0, 1.0]), 75.0, &[], Episode).unwrap();
    let live = song_options(&entries([50.0, 49.0, 1.0]), 75.0, &[], Live).unwrap();
    assert_eq!(ids(&episode), ids(&live));
    for (episode, live) in episode.iter().zip(&live) {
        assert_eq!(
            episode
                .groups
                .iter()
                .map(|group| group.group)
                .collect::<Vec<_>>(),
            [FeesFirst, SongPartFirst, NoSongPayments]
        );
        assert_eq!(
            live.groups,
            [episode.groups[0].clone(), episode.groups[2].clone()]
        );
        assert_eq!(episode.settings(), live.settings());
    }

    let groups = &episode[2].groups;
    assert!(!groups[0].song_differs);
    assert_eq!(groups[0].recipients_differ, [false, false, false]);
    assert!((groups[0].result.song_percent - 98.01).abs() <= 1e-9);
    assert!(groups[1].song_differs);
    assert_eq!(groups[1].recipients_differ, [false, false, true]);
    assert!(groups[2].song_differs);
    assert_eq!(groups[2].recipients_differ, [true, true, false]);
}

#[test]
fn fees_take_all_depends_on_fees_and_shares() {
    let fee = Entry {
        share: Some(1.0),
        fee: true,
    };
    for (recipients, expected) in [
        (&[fee, fee][..], true),
        (&[fee][..], true),
        (&[fee, entries([0.0])[0]][..], true),
        (&[fee, entries([1.0])[0]][..], false),
        (&[][..], false),
    ] {
        for song_part in [0.0, 99.0, 100.0] {
            let row = song_option(recipients, song_part, &[], Episode).unwrap();
            assert_eq!(row.fees_take_all, expected);
        }
    }

    let all_fees = [
        Entry {
            share: Some(99.0),
            ..fee
        },
        fee,
    ];
    let rows = song_options(&all_fees, 99.0, &[], Episode).unwrap();
    assert_eq!(
        ids(&rows),
        [InUse, Song99, Song99Fee, Song100Fee, Song95, Song95Fee]
    );
    assert!(rows[0].fees_take_all);
    assert!(rows[1..].iter().all(|row| !row.fees_take_all));
}

#[test]
fn largest_tracker_uses_missing_boosts_and_input_order() {
    let recipients = entries([1.0, 1.0, 0.0, 0.0]);
    let row = song_option(&recipients, 99.0, &[3, 2, 1, 0], Episode).unwrap();
    assert_eq!(row.groups[0].result.recipients[2].smallest_boost_sats, None);
    assert_eq!(row.groups[0].largest_tracker, Some(2));
    let row = song_option(&recipients, 99.0, &[1, 0], Episode).unwrap();
    assert_eq!(row.groups[0].largest_tracker, Some(0));
    let row = song_option(&entries([2.0, 1.0]), 99.0, &[], Episode).unwrap();
    assert_eq!(row.groups[0].largest_tracker, Some(1));
    let row = song_option(&[], 99.0, &[0], Episode).unwrap();
    assert_eq!(row.groups[0].largest_tracker, None);
}

#[test]
fn invalid_song_parts_give_the_amount_error() {
    for part in [-1.0, 100.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            song_option(&[], part, &[], Live),
            Err(AmountError::RemotePercentage)
        );
        assert_eq!(
            song_options(&[], part, &[], Episode),
            Err(AmountError::RemotePercentage)
        );
    }
}

#[test]
fn row_json_uses_the_keys_and_field_names() {
    let row = song_option(&entries([1.0]), 99.0, &[], Live).unwrap();
    assert_eq!(
        to_value(&row).unwrap(),
        json!({
            "id": row.id.key(),
            "song_part": 99.0,
            "fees": [false],
            "tracks": [true],
            "in_use": false,
            "fees_take_all": false,
            "groups": [
                {
                    "group": FeesFirst.key(),
                    "result": {
                        "song_percent": 99.0,
                        "song_smallest_boost_sats": 2,
                        "show_percent": 1.0,
                        "recipients": [{"percent": 1.0, "smallest_boost_sats": 100}]
                    },
                    "song_differs": false,
                    "recipients_differ": [false],
                    "largest_tracker": 0
                },
                {
                    "group": NoSongPayments.key(),
                    "result": {
                        "song_percent": 0.0,
                        "song_smallest_boost_sats": null,
                        "show_percent": 100.0,
                        "recipients": [{"percent": 100.0, "smallest_boost_sats": 1}]
                    },
                    "song_differs": true,
                    "recipients_differ": [true],
                    "largest_tracker": 0
                }
            ]
        })
    );
    for id in [
        InUse, Song99, Song99Fee, Song100Fee, Song95, Song95Fee, Other,
    ] {
        assert_eq!(to_value(id).unwrap(), id.key());
    }
    for group in [FeesFirst, SongPartFirst, NoSongPayments] {
        assert_eq!(to_value(group).unwrap(), group.key());
    }
}

#[test]
fn app_facts_match_the_table() {
    let expected: serde_json::Value = serde_json::from_str(
        r#"[
    ["episode", "fees-first", "Rainbrook", "code", "2027-01-02", null, null],
    ["episode", "fees-first", "Podcast Guru", "test", "2026-12-04", {"percent": 5.0, "on_top": false}, null],
    ["episode", "fees-first", "Castamatic", "test", "2026-12-04", {"percent": 3.0, "on_top": true}, null],
    ["episode", "fees-first", "podverse-rn", "code", "2025-04-14", null, null],
    ["episode", "song-part-first", "Boost Me Bitch", "code", "2026-11-03", null, null],
    ["episode", "song-part-first", "v4vmusic.com", "operator", "2027-01-02", null, null],
    ["episode", "no-song-payments", "Podverse v5", "test", "2026-12-04", null, null],
    ["live", "fees-first", "Podcast Guru", "test", "2026-12-04", {"percent": 5.0, "on_top": false}, null],
    ["live", "fees-first", "Rainbrook", "code", "2026-12-03", null, null],
    ["live", "fees-first", "Boost Me Bitch", "code", "2026-11-03", null, null],
    ["live", "no-song-payments", "Castamatic", "test", "2026-12-04", null, "no-own-value-block"]
]"#,
    )
    .unwrap();
    let expected = expected.as_array().unwrap();
    assert_eq!(APP_FACTS.len(), expected.len());
    for (fact, expected) in APP_FACTS.iter().zip(expected) {
        let fields = json!([
            fact.context.key(),
            fact.group.key(),
            fact.app,
            fact.source.key(),
            fact.date,
            fact.cut,
            fact.note.map(AppNote::key),
        ]);
        assert_eq!(&fields, expected);
        assert_eq!(
            to_value(fact).unwrap(),
            json!({
                "context": expected[0],
                "group": expected[1],
                "app": expected[2],
                "source": expected[3],
                "date": expected[4],
                "cut": expected[5],
                "note": expected[6],
            })
        );
    }
    for source in [FactSource::Test, FactSource::Code, FactSource::Operator] {
        assert_eq!(to_value(source).unwrap(), source.key());
    }
    assert_eq!(group_apps(Live, SongPartFirst).count(), 0);
    assert_eq!(
        group_apps(Episode, FeesFirst)
            .map(|fact| fact.app)
            .collect::<Vec<_>>(),
        ["Rainbrook", "Podcast Guru", "Castamatic", "podverse-rn"]
    );
}

#[test]
fn own_recipients_facts_match_the_table() {
    let rainbrook = json!(["auto-boost-pays-show", "private-episode-pays-show"]);
    let none = serde_json::Value::Null;
    let expected = [
        (
            "playback-time",
            "Rainbrook",
            "2027-01-02",
            none.clone(),
            rainbrook.clone(),
        ),
        (
            "playback-time",
            "Rainbrook for Android",
            "2027-01-02",
            none.clone(),
            rainbrook,
        ),
        (
            "playback-time",
            "Podcast Guru",
            "2026-12-04",
            json!({"percent": 5.0, "on_top": false}),
            json!([]),
        ),
        (
            "listener-selects",
            "Castamatic",
            "2026-12-04",
            json!({"percent": 3.0, "on_top": true}),
            json!([]),
        ),
        (
            "show-recipients",
            "Podverse v5",
            "2026-12-04",
            none,
            json!([]),
        ),
    ];
    assert_eq!(OWN_RECIPIENTS_FACTS.len(), expected.len());
    for (fact, (group, app, date, cut, notes)) in OWN_RECIPIENTS_FACTS.iter().zip(expected) {
        assert_eq!(fact.group.key(), group);
        let key = format!("own-recipients-apps-{group}");
        assert!(
            Message::from_key(&key).is_some(),
            "missing message for {key}"
        );
        assert_eq!(
            to_value(fact).unwrap(),
            json!({
                "group": group,
                "app": app,
                "source": "test",
                "date": date,
                "cut": cut,
                "notes": notes,
            })
        );
    }
}

#[test]
fn each_row_and_group_has_a_message() {
    for id in [InUse, Other] {
        let key = format!("song-option-{}", id.key());
        assert!(
            Message::from_key(&key).is_some(),
            "ADR 0162: add `{key}` to `messages!` in language/src/lib.rs."
        );
    }
    for context in [Episode, Live] {
        for group in song_option(&entries([1.0]), 95.0, &[], context)
            .unwrap()
            .groups
        {
            let key = format!("song-apps-{}-{}", context.key(), group.group.key());
            assert!(
                Message::from_key(&key).is_some(),
                "ADR 0162: add `{key}` to `messages!` in language/src/lib.rs."
            );
        }
    }
    let facts = APP_FACTS
        .iter()
        .map(|fact| (fact.source, fact.cut, fact.note.as_slice()))
        .chain(
            OWN_RECIPIENTS_FACTS
                .iter()
                .map(|fact| (fact.source, fact.cut, fact.notes)),
        );
    for (source, cut, notes) in facts {
        let keys = [
            Some(format!("song-fact-source-{}", source.key())),
            cut.map(|cut| format!("song-fact-cut-{}", cut.key())),
        ];
        let notes = notes
            .iter()
            .map(|note| format!("song-fact-note-{}", note.key()));
        for key in keys.into_iter().flatten().chain(notes) {
            assert!(
                Message::from_key(&key).is_some(),
                "ADR 0162: add `{key}` to `messages!` in language/src/lib.rs."
            );
        }
    }
}

#[test]
fn each_song_option_has_values_text() {
    let mut recipients = entries([50.0, 49.0, 1.0]);
    recipients[0].fee = true;
    recipients[2].fee = true;
    let names = ["Host", "Producer", "Editor"];
    let rows = song_options(&recipients, 33.33, &[], Episode).unwrap();
    let expected = [
        (
            InUse,
            "Song part 33.33\u{a0}%, Host and Editor are fees",
            "Part du morceau : 33,33\u{a0}%, Host et Editor en frais",
        ),
        (
            Song99,
            "Song part 99\u{a0}%, no fee",
            "Part du morceau : 99\u{a0}%, sans frais",
        ),
        (
            Song99Fee,
            "Song part 99\u{a0}%, Editor is a fee",
            "Part du morceau : 99\u{a0}%, Editor en frais",
        ),
        (
            Song100Fee,
            "Song part 100\u{a0}%, Editor is a fee",
            "Part du morceau : 100\u{a0}%, Editor en frais",
        ),
        (
            Song95,
            "Song part 95\u{a0}%, no fee",
            "Part du morceau : 95\u{a0}%, sans frais",
        ),
        (
            Song95Fee,
            "Song part 95\u{a0}%, Editor is a fee",
            "Part du morceau : 95\u{a0}%, Editor en frais",
        ),
    ];
    assert_eq!(rows.len(), expected.len());
    for (row, (id, english, french)) in rows.iter().zip(expected) {
        assert_eq!(row.id, id);
        let fees: Vec<_> = names
            .into_iter()
            .zip(&row.fees)
            .filter_map(|(name, &fee)| fee.then_some(name))
            .collect();
        assert_eq!(values_text(row.song_part, &fees, Language::En), english);
        assert_eq!(values_text(row.song_part, &fees, Language::Fr), french);
        assert_eq!(values_text(row.song_part, &fees, Language::FrCa), french);
    }
}

#[test]
fn app_facts_have_localized_source_and_cut_text() {
    for (language, expected_source, expected_kept, expected_added) in [
        (
            Language::En,
            "Tested on Dec\u{a0}4,\u{a0}2026",
            "The app keeps 5\u{a0}% of the boost.",
            "The app adds 3\u{a0}% for itself on top of the boost.",
        ),
        (
            Language::Fr,
            "Testé le 4\u{a0}déc.\u{a0}2026",
            "L’application garde 5\u{a0}% du boost.",
            "L’application ajoute 3\u{a0}% pour elle-même en plus du boost.",
        ),
    ] {
        for (app, expected_cut) in [
            ("Podcast Guru", expected_kept),
            ("Castamatic", expected_added),
        ] {
            let fact = group_apps(Episode, FeesFirst)
                .find(|fact| fact.app == app)
                .unwrap();
            let source =
                Message::from_key(&format!("song-fact-source-{}", fact.source.key())).unwrap();
            let cut = fact.cut.unwrap();
            let cut_message = Message::from_key(&format!("song-fact-cut-{}", cut.key())).unwrap();
            let date = short_date(fact.date, language).unwrap();
            let percent = cut_percent(cut.percent, language);
            let source_text = language.text(source, &[("date", Value::Text(&date))]);
            let cut_text = language.text(cut_message, &[("percent", Value::Text(&percent))]);
            assert_eq!(
                format!("{}\n{source_text}\n{cut_text}", fact.app),
                format!("{app}\n{expected_source}\n{expected_cut}")
            );
        }
    }
}
