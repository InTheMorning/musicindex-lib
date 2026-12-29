use std::{collections::BTreeMap, fs, path::Path};

use musicindex_moodbar::{ColorPart, Moodbar, MoodbarError};
use serde_json::Value;

fn read_audio(name: &str) -> Vec<u8> {
    fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("cases/audio")
            .join(name),
    )
    .unwrap()
}

fn drain(bar: &mut Moodbar, audio: &[u8], short: usize, limit: usize) {
    drain_up_to(bar, audio, short, limit);
    assert!(bar.next_read().is_none(), "Read limit");
}

fn drain_up_to(bar: &mut Moodbar, audio: &[u8], short: usize, limit: usize) {
    for _ in 0..limit {
        let Some(read) = bar.next_read() else { return };
        assert_eq!(bar.next_read(), Some(read));
        assert!((1..=65_536).contains(&read.length));
        let start = usize::try_from(read.offset).unwrap();
        let bytes = &audio[start..start + (read.length as usize).min(short)];
        if bar.give(read.offset, bytes).is_err() {
            assert!(bar.next_read().is_none());
            return;
        }
        assert_ne!(bar.next_read(), Some(read));
    }
}

fn word(record: &[u8], index: usize) -> u32 {
    u32::from_be_bytes(record[index..index + 4].try_into().unwrap())
}

fn raw_levels(record: &[u8]) -> BTreeMap<u32, [u8; 3]> {
    let mut levels = BTreeMap::new();
    let restart = record[5] == 2;
    let mut offset = if restart { 54 } else { 18 };
    let groups = if restart && word(record, 50) != 0 {
        2
    } else {
        1
    };
    for _ in 0..groups {
        let ranges = word(record, offset);
        offset += 4;
        for _ in 0..ranges {
            let first = word(record, offset);
            let length = word(record, offset + 4);
            offset += 8;
            for step in first..first + length {
                assert!(
                    levels
                        .insert(step, record[offset..offset + 3].try_into().unwrap())
                        .is_none()
                );
                offset += 3;
            }
        }
    }
    assert_eq!(offset + 4, record.len());
    levels
}

fn check_bands(colors: &[ColorPart], bands: &[Value], name: &str) {
    assert_eq!(colors.len(), 1);
    assert_eq!(colors[0].first_step, 0);
    for band in bands {
        let first = usize::try_from(number(&band[0])).unwrap();
        let end = usize::try_from(number(&band[1])).unwrap();
        let color = usize::try_from(number(&band[2])).unwrap();
        for (step, bytes) in colors[0]
            .rgb
            .as_chunks::<3>()
            .0
            .iter()
            .enumerate()
            .take(end)
            .skip(first)
        {
            for (index, &byte) in bytes.iter().enumerate() {
                assert!(
                    if index == color {
                        byte >= 200
                    } else {
                        byte <= 40
                    },
                    "{name}, step {step}: {bytes:?}"
                );
            }
        }
    }
}

fn number(value: &Value) -> u64 {
    value.as_u64().unwrap()
}

fn run_operations(
    name: &str,
    operations: &[Value],
    mut bar: Moodbar,
    audio: &mut Vec<u8>,
) -> Moodbar {
    let mut saved = Vec::new();
    let mut restart = None;
    for op in operations {
        match op[0].as_str().unwrap() {
            "add" => {
                let start = if op[1] == "restart" {
                    restart.unwrap()
                } else {
                    number(&op[1])
                };
                bar.add_loaded(start, number(&op[2]));
            }
            "remove" => bar.remove_loaded(number(&op[1]), number(&op[2])),
            "read" => {
                let short = op[1]
                    .as_u64()
                    .map_or(usize::MAX, |n| usize::try_from(n).unwrap());
                drain(&mut bar, audio, short, audio.len() + 1);
            }
            "cut" => {
                audio.truncate(usize::try_from(number(&op[1])).unwrap());
                bar = Moodbar::new(audio.len() as u64, None);
            }
            "save" => saved = bar.colors(),
            "has_colors" => assert_ne!(bar.colors(), [], "{name}"),
            "check_saved" => assert_eq!(bar.colors(), saved, "{name}"),
            "restore" => {
                let record = bar.record();
                restart = (record[5] == 2)
                    .then(|| u64::from_be_bytes(record[18..26].try_into().unwrap()));
                if let Some(offset) = restart {
                    assert!(offset > 0);
                }
                bar = Moodbar::new(audio.len() as u64, Some(&record));
            }
            "needed" => {
                let expected: Vec<_> = op.as_array().unwrap()[1..]
                    .iter()
                    .map(|range| (number(&range[0]), number(&range[1])))
                    .collect();
                assert_eq!(bar.needed_ranges(), expected, "{name}");
            }
            "load_needed" => load_needed(&mut bar, audio, name),
            "incomplete" => assert!(!bar.is_complete(), "{name}"),
            "replace" => {
                let start = usize::try_from(number(&op[1])).unwrap();
                for (index, byte) in op[2].as_array().unwrap().iter().enumerate() {
                    audio[start + index] = u8::try_from(number(byte)).unwrap();
                }
            }
            "no_read" => assert!(bar.next_read().is_none(), "{name}"),
            op => panic!("Unknown operation {op}"),
        }
    }
    bar
}

fn load_needed(bar: &mut Moodbar, audio: &[u8], name: &str) {
    for _ in 0..=audio.len() {
        let Some((start, end)) = bar.needed_ranges().first().copied() else {
            assert!(bar.is_complete() || bar.error().is_some(), "{name}");
            return;
        };
        assert!(start < end && end <= audio.len() as u64, "{name}");
        bar.add_loaded(start, end);
        drain(bar, audio, usize::MAX, audio.len() + 1);
    }
    panic!("Needed range limit: {name}");
}

#[test]
fn shared_cases() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../cases/moodbar-cases.json")).unwrap();
    let mut results = BTreeMap::new();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        assert!(
            case["owner"]
                .as_str()
                .unwrap()
                .starts_with("musicindex ADR 0176 ")
        );
        let mut audio = read_audio(case["audio"].as_str().unwrap());
        let bar = Moodbar::new(audio.len() as u64, None);
        let bar = run_operations(
            name,
            case["operations"].as_array().unwrap(),
            bar,
            &mut audio,
        );
        let expected = &case["expected"];
        if let Some(error) = expected["error"].as_str() {
            assert_eq!(format!("{:?}", bar.error().unwrap()), error, "{name}");
            assert!(bar.colors().is_empty(), "{name}");
            assert!(bar.next_read().is_none(), "{name}");
            assert!(bar.needed_ranges().is_empty(), "{name}");
            continue;
        }
        assert_eq!(bar.error(), None, "{name}");
        assert_eq!(
            bar.is_complete(),
            expected["complete"].as_bool().unwrap(),
            "{name}"
        );
        if bar.is_complete() {
            assert!(bar.needed_ranges().is_empty(), "{name}");
        }
        let colors = bar.colors();
        let record = bar.record();
        if let Some(bands) = expected["bands"].as_array() {
            check_bands(&colors, bands, name);
        }
        if let Some(original) = expected["equal"].as_str() {
            let (original_colors, original_record): &(Vec<_>, Vec<_>) = &results[original];
            assert_eq!(colors, *original_colors, "{name}");
            assert_eq!(raw_levels(&record), raw_levels(original_record), "{name}");
            assert_eq!(&record, original_record, "{name}");
        }
        if let Some(original) = expected["subset"].as_str() {
            let (_, original_record) = &results[original];
            let original_raw = raw_levels(original_record);
            let partial = raw_levels(&record);
            let first = u32::try_from(number(&expected["gap_steps"][0])).unwrap();
            let end = u32::try_from(number(&expected["gap_steps"][1])).unwrap();
            assert!(partial.range(first..end).next().is_none(), "{name}");
            assert!(partial.range(..first).next().is_some(), "{name}");
            assert_eq!(
                partial.range(end..).next().is_some(),
                expected["after_gap"].as_bool().unwrap(),
                "{name}"
            );
            for (step, level) in partial {
                assert_eq!(Some(&level), original_raw.get(&step), "{name}, step {step}");
            }
        }
        results.insert(name.to_owned(), (colors, record));
    }
}

fn random(seed: &mut u64, limit: usize) -> usize {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    usize::try_from((*seed >> 32) % limit as u64).unwrap()
}

#[test]
fn damaged_and_fragmented_inputs_stop() {
    let mut seed = 17;
    let mut files: Vec<_> = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/audio"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort_unstable();
    for file in files {
        let original = fs::read(file).unwrap();
        for trial in 0..8 {
            let mut audio = original.clone();
            for _ in 0..8 {
                let offset = random(&mut seed, audio.len());
                audio[offset] ^= u8::try_from(random(&mut seed, 255) + 1).unwrap();
            }
            if trial % 2 == 0 {
                audio.truncate(random(&mut seed, audio.len()));
            }
            let mut bar = Moodbar::new(audio.len() as u64, None);
            let mut loaded = vec![false; audio.len()];
            for _ in 0..6 {
                let a = random(&mut seed, audio.len() + 1);
                let b = random(&mut seed, audio.len() + 1);
                if a <= b {
                    bar.add_loaded(a as u64, b as u64);
                    loaded[a..b].fill(true);
                } else {
                    bar.remove_loaded(b as u64, a as u64);
                    loaded[b..a].fill(false);
                }
                for (start, end) in bar.needed_ranges() {
                    assert!(start < end && end <= audio.len() as u64);
                    assert!(
                        loaded[usize::try_from(start).unwrap()..usize::try_from(end).unwrap()]
                            .iter()
                            .all(|loaded| !loaded)
                    );
                }
                if let Some(read) = bar.next_read() {
                    let before = bar.record();
                    bar.give(read.offset + 1, &[0]).unwrap();
                    assert_eq!(bar.record(), before);
                }
                drain(
                    &mut bar,
                    &audio,
                    random(&mut seed, 1000) + 1,
                    audio.len() + 1,
                );
            }
            bar.add_loaded(0, audio.len() as u64);
            drain(&mut bar, &audio, usize::MAX, audio.len() + 1);
            assert!(bar.next_read().is_none());
            assert!(bar.is_complete() || bar.error().is_some(), "{bar:?}");
        }
    }
}

#[test]
fn incorrect_records_start_from_zero() {
    let audio = read_audio("tones-cbr.mp3");
    let length = audio.len() as u64;
    let mut bar = Moodbar::new(length, None);
    bar.add_loaded(0, length);
    drain(&mut bar, &audio, usize::MAX, audio.len());
    let record = bar.record();
    assert!(bar.is_complete());
    for offset in [0, 4, 6, 18, 26, record.len() - 1] {
        let mut changed = record.clone();
        changed[offset] ^= 1;
        let mut bar = Moodbar::new(length, Some(&changed));
        assert_eq!(bar.colors(), []);
        assert_eq!(bar.error(), None);
        bar.add_loaded(0, length);
        assert_eq!(bar.next_read().unwrap().offset, 0);
    }
    assert!(!Moodbar::new(length + 1, Some(&record)).is_complete());
}

#[test]
fn bitrate_change_removes_colors_after_the_gap() {
    let mut audio = read_audio("tones-cbr.mp3");
    let info = audio.windows(4).position(|bytes| bytes == b"Info").unwrap();
    let first_frame = info - 21;
    let changed_frame = first_frame + 60 * 384;
    audio[changed_frame + 2] = (audio[changed_frame + 2] & 0x0f) | 0x70;

    let mut bar = Moodbar::new(audio.len() as u64, None);
    bar.add_loaded(0, 19_000);
    bar.add_loaded(30_000, audio.len() as u64);
    drain(&mut bar, &audio, 7_000, audio.len());
    assert!(bar.colors().iter().any(|part| part.first_step >= 35));

    bar.add_loaded(19_000, 27_000);
    drain(&mut bar, &audio, 7_000, audio.len());
    assert_eq!(bar.colors().len(), 1);
    assert_eq!(bar.colors()[0].first_step, 0);
    assert!(!bar.is_complete());

    bar.add_loaded(27_000, 30_000);
    drain(&mut bar, &audio, 7_000, audio.len());
    assert!(bar.is_complete());
}

#[test]
fn a_sample_table_cannot_point_past_the_file() {
    let mut audio = read_audio("tones-moov-last.m4a");
    let stco = audio
        .windows(4)
        .rposition(|bytes| bytes == b"stco")
        .unwrap();
    audio[stco + 12..stco + 16].copy_from_slice(&u32::MAX.to_be_bytes());

    let mut bar = Moodbar::new(audio.len() as u64, None);
    bar.add_loaded(0, audio.len() as u64);
    drain(&mut bar, &audio, 7_000, audio.len());
    assert_eq!(bar.error(), Some(musicindex_moodbar::MoodbarError::Damaged));
    assert_eq!(bar.colors(), []);
}

#[test]
fn aac_with_a_signaled_sbr_extension_is_unsupported() {
    let mut audio = read_audio("tones-moov-last.m4a");
    let extension = audio
        .windows(3)
        .rposition(|bytes| bytes == [0x56, 0xe5, 0])
        .unwrap();
    audio[extension + 2] |= 0x80;

    let mut bar = Moodbar::new(audio.len() as u64, None);
    bar.add_loaded(0, audio.len() as u64);
    drain(&mut bar, &audio, 7_000, audio.len());
    assert_eq!(
        bar.error(),
        Some(musicindex_moodbar::MoodbarError::Unsupported)
    );
    assert_eq!(bar.colors(), []);
}

#[test]
fn fragment_times_keep_empty_steps_and_reject_overflow() {
    let mut audio = read_audio("tones-fragmented.m4a");
    for offset in [11_043, 23_464, 34_766] {
        let time = u64::from_be_bytes(audio[offset..offset + 8].try_into().unwrap());
        audio[offset..offset + 8].copy_from_slice(&(time + 48_000).to_be_bytes());
    }
    let length = audio.len() as u64;
    let mut bar = Moodbar::new(length, None);
    load_needed(&mut bar, &audio, "Fragment time gap");
    assert!(bar.is_complete());
    let parts = bar.colors();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].first_step, 0);
    assert_eq!(parts[1].first_step, 40);
    let restored = Moodbar::new(length, Some(&bar.record()));
    assert!(restored.is_complete());
    assert_eq!(restored.colors(), parts);

    audio[11_043..11_051].fill(255);
    let mut bar = Moodbar::new(length, None);
    load_needed(&mut bar, &audio, "Fragment time overflow");
    assert_eq!(bar.error(), Some(musicindex_moodbar::MoodbarError::Damaged));
}

#[test]
fn fragment_with_missing_run_is_damaged() {
    let mut audio = read_audio("tones-fragmented.m4a");
    audio[793..797].copy_from_slice(b"free");
    let mut bar = Moodbar::new(audio.len() as u64, None);
    load_needed(&mut bar, &audio, "Fragment with a missing run");
    assert_eq!(bar.error(), Some(musicindex_moodbar::MoodbarError::Damaged));
}

fn fully_loaded(audio: &[u8]) -> Moodbar {
    let mut bar = Moodbar::new(audio.len() as u64, None);
    bar.add_loaded(0, audio.len() as u64);
    drain(&mut bar, audio, usize::MAX, audio.len() + 1);
    bar
}

fn analyze(audio: &[u8]) -> Moodbar {
    let bar = fully_loaded(audio);
    assert!(bar.is_complete(), "{:?}", bar.error());
    bar
}

fn put_word(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
}

fn repeated_mp3(repeats: u32) -> Vec<u8> {
    let original = read_audio("tones-cbr.mp3");
    let info = original
        .windows(4)
        .position(|bytes| bytes == b"Info")
        .unwrap();
    let first_audio = info - 21 + 384;
    let mut long = original[..first_audio].to_vec();
    long.extend(original[first_audio..].repeat(repeats as usize));
    put_word(&mut long, info + 8, word(&original, info + 8) * repeats);
    let audio_bytes = u32::try_from(long.len() - first_audio + 384).unwrap();
    put_word(&mut long, info + 12, audio_bytes);
    long
}

fn box_offset(audio: &[u8], kind: [u8; 4]) -> usize {
    audio.windows(4).position(|bytes| bytes == kind).unwrap() - 4
}

fn replace_box(audio: &mut Vec<u8>, kind: [u8; 4], parents: &[[u8; 4]], body: &[u8]) {
    let offset = box_offset(audio, kind);
    let old = word(audio, offset);
    let size = u32::try_from(body.len() + 8).unwrap();
    for parent in parents {
        let offset = box_offset(audio, *parent);
        let parent_size = word(audio, offset);
        put_word(audio, offset, parent_size - old + size);
    }
    put_word(audio, offset, size);
    audio.splice(offset + 8..offset + old as usize, body.iter().copied());
}

fn repeated_mp4(repeats: u32) -> Vec<u8> {
    let mut audio = read_audio("tones-moov-first.m4a");
    let mdat = box_offset(&audio, *b"mdat");
    let original = audio.split_off(mdat);
    let parents = [*b"stbl", *b"minf", *b"mdia", *b"trak", *b"moov"];
    let sizes = box_offset(&audio, *b"stsz");
    let count = word(&audio, sizes + 16) * repeats;
    let end = sizes + word(&audio, sizes) as usize;
    let mut body = audio[sizes + 8..sizes + 20].to_vec();
    put_word(&mut body, 8, count);
    body.extend(audio[sizes + 20..end].repeat(repeats as usize));
    replace_box(&mut audio, *b"stsz", &parents, &body);
    let stts = box_offset(&audio, *b"stts");
    let stsc = box_offset(&audio, *b"stsc");
    let stco = box_offset(&audio, *b"stco");
    let data_offset = u32::try_from(audio.len() + 8).unwrap();
    put_word(&mut audio, stts + 16, count);
    put_word(&mut audio, stsc + 20, count);
    put_word(&mut audio, stco + 16, data_offset);
    let payload = &original[8..];
    let size = u32::try_from(payload.len()).unwrap() * repeats + 8;
    audio.extend(size.to_be_bytes());
    audio.extend(b"mdat");
    audio.extend(payload.repeat(repeats as usize));
    audio
}

fn append_box(audio: &mut Vec<u8>, kind: [u8; 4], body: &[u8]) {
    let size = u32::try_from(body.len() + 8).unwrap();
    audio.extend(size.to_be_bytes());
    audio.extend(kind);
    audio.extend(body);
}

fn fragmented_mp4(packets_per_fragment: usize, gap: u32) -> Vec<u8> {
    let regular = repeated_mp4(2);
    let original = read_audio("tones-fragmented.m4a");
    let mut audio = original[..box_offset(&original, *b"moof")].to_vec();
    let mut position = box_offset(&regular, *b"mdat") + 8;
    let stsz = box_offset(&regular, *b"stsz");
    let count = word(&regular, stsz + 16) as usize;
    let sizes = &regular[stsz + 20..stsz + 20 + count * 4];
    for (index, sizes) in sizes.chunks(packets_per_fragment * 4).enumerate() {
        let first = index * packets_per_fragment;
        let mut moof = Vec::new();
        let mut traf = Vec::new();
        let words = |values: &[u32]| {
            values
                .iter()
                .flat_map(|word| word.to_be_bytes())
                .collect::<Vec<_>>()
        };
        append_box(
            &mut moof,
            *b"mfhd",
            &words(&[0, u32::try_from(index + 1).unwrap()]),
        );
        append_box(&mut traf, *b"tfhd", &words(&[0x0002_0008, 1, 1024]));
        let time = u32::try_from(first).unwrap() * 1024 + if index >= 4 { gap } else { 0 };
        append_box(&mut traf, *b"tfdt", &words(&[0, time]));
        let data_offset =
            u32::try_from(8 + moof.len() + 8 + traf.len() + 20 + sizes.len() + 8).unwrap();
        let mut trun = words(&[0x201, u32::try_from(sizes.len() / 4).unwrap(), data_offset]);
        trun.extend(sizes);
        append_box(&mut traf, *b"trun", &trun);
        append_box(&mut moof, *b"traf", &traf);
        append_box(&mut audio, *b"moof", &moof);

        let end = position
            + (0..sizes.len())
                .step_by(4)
                .map(|i| word(sizes, i) as usize)
                .sum::<usize>();
        append_box(&mut audio, *b"mdat", &regular[position..end]);
        position = end;
    }
    let mut mfra = Vec::new();
    append_box(&mut mfra, *b"mfro", &[0, 0, 0, 0, 0, 0, 0, 24]);
    append_box(&mut audio, *b"mfra", &mfra);
    audio
}

fn top_level_boxes<'a>(
    audio: &'a [u8],
    kind: &'a [u8; 4],
) -> impl Iterator<Item = (u64, u64)> + 'a {
    let mut offset = 0;
    std::iter::from_fn(move || {
        if offset == audio.len() {
            return None;
        }
        let start = offset;
        offset += word(audio, start) as usize;
        Some((start, offset))
    })
    .filter_map(move |(start, end)| {
        (&audio[start + 4..start + 8] == kind).then_some((start as u64, end as u64))
    })
}

fn drain_count(bar: &mut Moodbar, audio: &[u8], short: usize) -> (usize, u32) {
    let mut count = 0;
    let mut largest = 0;
    while let Some(read) = bar.next_read() {
        let start = usize::try_from(read.offset).unwrap();
        let length = (read.length as usize).min(short);
        largest = largest.max(read.length);
        count += length;
        assert!(
            count <= 2 * audio.len(),
            "Read {count} bytes of {}",
            audio.len()
        );
        bar.give(read.offset, &audio[start..start + length])
            .unwrap();
    }
    (count, largest)
}

#[test]
fn seek_reads_at_most_twice_the_file() {
    for audio in [repeated_mp3(21), repeated_mp4(21)] {
        let mut bar = Moodbar::new(audio.len() as u64, None);
        let front = audio.len() / 5;
        let seek = audio.len() / 2;
        bar.add_loaded(0, front as u64);
        let mut read = drain_count(&mut bar, &audio, usize::MAX).0;
        for (start, end) in [(seek, audio.len()), (front, seek)] {
            for start in (start..end).step_by(4096) {
                bar.add_loaded(start as u64, (start + 4096).min(end) as u64);
                read += drain_count(&mut bar, &audio, usize::MAX).0;
            }
            if start == seek {
                assert!(bar.colors().len() > 1);
            }
        }
        assert!(
            read <= 2 * audio.len(),
            "Read {read} bytes of {}",
            audio.len()
        );
        let expected = analyze(&audio);
        let actual = raw_levels(&bar.record());
        assert!(
            bar.is_complete(),
            "{:?}, {:?}, {} bytes, missing {:?}",
            bar.error(),
            bar.needed_ranges(),
            audio.len(),
            raw_levels(&expected.record())
                .keys()
                .filter(|step| !actual.contains_key(step))
                .collect::<Vec<_>>()
        );
        assert!(bar.colors()[0].rgb.len() >= 60 * 20 * 3);
        assert_eq!(bar.record(), expected.record());
    }
}

#[test]
fn a_range_that_touches_a_later_mp3_range_adds_its_colors() {
    let mut audio = repeated_mp3(2);
    audio.truncate(81_083);
    let info = audio.windows(4).position(|bytes| bytes == b"Info").unwrap();
    put_word(&mut audio, info + 8, 210);
    put_word(&mut audio, info + 12, 211 * 384);
    let mut bar = Moodbar::new(audio.len() as u64, None);
    bar.add_loaded(0, 30_000);
    drain(&mut bar, &audio, 4096, audio.len());
    bar.add_loaded(55_000, 75_000);
    drain(&mut bar, &audio, 4096, audio.len());
    let before = raw_levels(&bar.record());
    bar.add_loaded(40_000, 55_000);
    drain(&mut bar, &audio, 4096, audio.len());
    let after = raw_levels(&bar.record());
    assert!(before.range(56..66).next().is_none());
    assert_eq!(after.range(56..66).count(), 10);
    assert!(
        before
            .iter()
            .all(|(step, level)| after.get(step) == Some(level))
    );
}

#[test]
fn mp3_join_covers_all_pending_ranges() {
    let mut audio = repeated_mp3(4);
    audio.truncate(161_000);
    let info = audio.windows(4).position(|bytes| bytes == b"Info").unwrap();
    put_word(&mut audio, info + 8, 418);
    put_word(&mut audio, info + 12, 419 * 384);
    let mut bar = Moodbar::new(audio.len() as u64, None);
    for (start, end) in [
        (0, 30_000),
        (80_000, 110_000),
        (60_000, 70_000),
        (70_000, 80_000),
    ] {
        bar.add_loaded(start, end);
        if start != 60_000 {
            drain(&mut bar, &audio, usize::MAX, audio.len());
        }
    }
    let levels = raw_levels(&bar.record());
    let expected = raw_levels(&analyze(&audio).record());
    for step in 80..135 {
        assert_eq!(levels.get(&step), expected.get(&step), "Step {step}");
    }
}

#[test]
fn info_requires_a_valid_byte_count_for_a_seek() {
    let original = read_audio("tones-cbr.mp3");
    let info = original
        .windows(4)
        .position(|bytes| bytes == b"Info")
        .unwrap();
    let expected = analyze(&original).record();
    for missing in [true, false] {
        let mut audio = original.clone();
        if missing {
            audio[info + 7] &= !2;
            audio.copy_within(info + 16..info + 160, info + 12);
        } else {
            put_word(&mut audio, info + 12, 12_000);
        }
        let length = audio.len() as u64;
        let mut bar = Moodbar::new(length, None);
        bar.add_loaded(0, 18_000);
        bar.add_loaded(27_000, length);
        drain(&mut bar, &audio, 511, audio.len());
        assert_eq!(bar.colors().len(), 1);
        assert_eq!(bar.needed_ranges(), [(18_000, 27_000)]);
        bar.add_loaded(18_000, 27_000);
        drain(&mut bar, &audio, 511, audio.len());
        assert_eq!(bar.record(), expected);
    }
}

#[test]
fn random_loads_and_restores_keep_the_levels() {
    let mut seed = 170;
    let mut paused = false;
    let mut cases: Vec<_> = [
        "tones-channels.mp3",
        "tones-moov-first.m4a",
        "tones-fragmented.m4a",
    ]
    .into_iter()
    .map(|name| (name, read_audio(name)))
    .collect();
    cases.extend([
        ("32 packets per fragment", fragmented_mp4(32, 1800)),
        ("43 packets per fragment", fragmented_mp4(43, 0)),
    ]);
    for (file, audio) in cases {
        let expected = analyze(&audio);
        let expected_levels = raw_levels(&expected.record());
        if file == "tones-channels.mp3" {
            for (step, band) in [(8, 0), (28, 1), (48, 2)] {
                let level = expected_levels[&step];
                assert!(level[band] > 0 && level[band] == *level.iter().max().unwrap());
            }
        }
        for trial in 0..6 {
            let part_size = if trial < 3 {
                1800
            } else {
                2000 + random(&mut seed, 2097)
            };
            let mut parts: Vec<_> = (0..audio.len()).step_by(part_size).collect();
            for index in (1..parts.len()).rev() {
                let other = random(&mut seed, index + 1);
                parts.swap(index, other);
            }
            let length = audio.len() as u64;
            let mut bar = Moodbar::new(length, None);
            for (index, &start) in parts.iter().enumerate() {
                bar.add_loaded(start as u64, (start + part_size).min(audio.len()) as u64);
                let short = random(&mut seed, 250) + 1;
                if trial >= 3 && index % 3 == 1 {
                    drain_up_to(&mut bar, &audio, short, 1);
                    paused |= bar.next_read().is_some();
                } else {
                    drain(&mut bar, &audio, short, audio.len());
                }
                for (step, level) in raw_levels(&bar.record()) {
                    assert_eq!(
                        Some(&level),
                        expected_levels.get(&step),
                        "{file}, step {step}"
                    );
                }
                if index % 7 == 4 {
                    let colors = bar.colors();
                    bar = Moodbar::new(length, Some(&bar.record()));
                    assert_eq!(bar.colors(), colors, "{file}");
                    for &start in &parts[..=index] {
                        bar.add_loaded(start as u64, (start + part_size).min(audio.len()) as u64);
                    }
                    drain(&mut bar, &audio, 71, audio.len());
                }
            }
            drain(&mut bar, &audio, 71, audio.len());
            assert!(bar.is_complete(), "{file}, {:?}", bar.needed_ranges());
            assert_eq!(bar.colors(), expected.colors(), "{file}");
            assert_eq!(bar.record(), expected.record(), "{file}");
        }
    }
    assert!(paused);
}

#[test]
fn aac_packet_group_requires_its_prefix_and_batches_reads() {
    let audio = read_audio("tones-moov-first.m4a");
    let sizes = box_offset(&audio, *b"stsz") + 20;
    let start = box_offset(&audio, *b"mdat") + 8;
    let packet = |index| {
        (0..index).fold(start, |offset, n| {
            offset + word(&audio, sizes + n * 4) as usize
        })
    };
    let mut bar = Moodbar::new(audio.len() as u64, None);
    bar.add_loaded(0, start as u64);
    bar.add_loaded(packet(32) as u64, packet(62) as u64);
    drain(&mut bar, &audio, usize::MAX, audio.len());
    assert_eq!(bar.colors(), []);
    assert!(bar.next_read().is_none());
    assert_eq!(bar.needed_ranges()[0].1, packet(32) as u64);

    bar.add_loaded(packet(30) as u64, packet(32) as u64);
    let read = bar.next_read().unwrap();
    assert_eq!(read.offset, packet(30) as u64);
    assert_eq!(read.length as usize, packet(62) - packet(30));
    drain(&mut bar, &audio, 13, audio.len());
    let expected = raw_levels(&analyze(&audio).record());
    for (step, level) in raw_levels(&bar.record()) {
        assert_eq!(Some(&level), expected.get(&step), "Step {step}");
    }
    assert_ne!(bar.colors(), []);

    bar.remove_loaded(packet(30) as u64, packet(62) as u64);
    bar.add_loaded(packet(30) as u64, packet(55) as u64);
    assert!(bar.next_read().is_none());

    let long = repeated_mp4(3);
    let mut bar = Moodbar::new(long.len() as u64, None);
    bar.add_loaded(0, long.len() as u64);
    let (_, largest) = drain_count(&mut bar, &long, 37);
    assert!(largest > 65_000 && largest <= 65_536);
    assert_eq!(bar.record(), analyze(&long).record());
}

#[test]
fn mp4_packet_durations_can_be_short_or_long() {
    for duration in [1, 4096, 48_000] {
        let mut regular = read_audio("tones-moov-first.m4a");
        let stts = box_offset(&regular, *b"stts");
        put_word(&mut regular, stts + 20, duration);
        let elst = box_offset(&regular, *b"elst");
        put_word(&mut regular, elst + 20, 0);
        let colors = analyze(&regular).colors();
        if duration == 48_000 {
            assert!(colors[0].rgb[3..60].iter().all(|&byte| byte == 0));
        }

        let mut fragmented = read_audio("tones-fragmented.m4a");
        let tfhd = fragmented
            .windows(4)
            .rposition(|bytes| bytes == b"tfhd")
            .unwrap();
        let tfdt = fragmented
            .windows(4)
            .rposition(|bytes| bytes == b"tfdt")
            .unwrap();
        let trun = fragmented
            .windows(4)
            .rposition(|bytes| bytes == b"trun")
            .unwrap()
            - 4;
        let moof = fragmented
            .windows(4)
            .rposition(|bytes| bytes == b"moof")
            .unwrap()
            - 4;
        let old_size = word(&fragmented, moof);
        let old_traf = word(&fragmented, moof + 24);
        put_word(&mut fragmented, moof, old_size + 4);
        put_word(&mut fragmented, moof + 24, old_traf + 4);
        put_word(&mut fragmented, trun, 24);
        put_word(&mut fragmented, trun + 8, 0x101);
        put_word(&mut fragmented, trun + 16, 112);
        fragmented.splice(trun + 20..trun + 20, duration.to_be_bytes());
        assert_eq!(word(&fragmented, tfhd + 12), 640);
        assert_eq!(word(&fragmented, tfdt + 12), 144_384);
        analyze(&fragmented);
    }
}

#[test]
fn mp4_rejects_a_tfdt_overlap_of_one_packet() {
    let mut audio = read_audio("tones-fragmented.m4a");
    put_word(&mut audio, 11_047, 48_128 - 1024);
    let mut bar = Moodbar::new(audio.len() as u64, None);
    load_needed(&mut bar, &audio, "Fragment time overlap");
    assert_eq!(bar.error(), Some(musicindex_moodbar::MoodbarError::Damaged));
}

#[test]
fn mp4_edit_list_uses_movie_time_and_rejects_a_second_media_edit() {
    let original = read_audio("tones-moov-last.m4a");
    let expected = analyze(&original).colors();
    for wide in [false, true] {
        let mut audio = original.clone();
        let mvhd = box_offset(&audio, *b"mvhd");
        put_word(&mut audio, mvhd + 20, 1000);
        let mut edits = vec![u8::from(wide), 0, 0, 0];
        edits.extend(3u32.to_be_bytes());
        for (duration, time) in [(200u32, -1i32), (300, -1), (3000, 1024)] {
            if wide {
                edits.extend(u64::from(duration).to_be_bytes());
                edits.extend(i64::from(time).to_be_bytes());
            } else {
                edits.extend(duration.to_be_bytes());
                edits.extend(time.to_be_bytes());
            }
            edits.extend(65_536u32.to_be_bytes());
        }
        replace_box(
            &mut audio,
            *b"elst",
            &[*b"edts", *b"trak", *b"moov"],
            &edits,
        );
        let colors = analyze(&audio).colors();
        assert_eq!(colors.len(), 1);
        assert_eq!(colors[0].first_step, 10);
        assert_eq!(colors[0].rgb, expected[0].rgb);

        let time = box_offset(&audio, *b"elst") + if wide { 24 } else { 20 };
        audio[time..time + if wide { 8 } else { 4 }].fill(0);
        let mut bar = Moodbar::new(audio.len() as u64, None);
        load_needed(&mut bar, &audio, "Second media edit");
        assert_eq!(
            bar.error(),
            Some(musicindex_moodbar::MoodbarError::Unsupported)
        );
    }
}

#[test]
fn moodbar_levels_match_the_method_version() {
    let bar = analyze(&read_audio("tones-moov-first.m4a"));
    let checksum = raw_levels(&bar.record())
        .into_values()
        .flatten()
        .fold(2_166_136_261u32, |sum, byte| {
            (sum ^ u32::from(byte)).wrapping_mul(16_777_619)
        });
    assert_eq!(
        checksum, 4_095_050_329,
        "ADR 0176 R-MOODCRATE-1 item 4: the levels changed. Increase `VERSION` in `moodbar/src/record.rs`, then change this checksum."
    );
    let mut old = bar.record();
    old[4] = 1;
    let end = old.len() - 4;
    let checksum = old[..end].iter().fold(2_166_136_261u32, |sum, &byte| {
        (sum ^ u32::from(byte)).wrapping_mul(16_777_619)
    });
    put_word(&mut old, end, checksum);
    let old_bar = Moodbar::new(read_audio("tones-moov-first.m4a").len() as u64, Some(&old));
    assert_eq!(old_bar.colors(), []);
    assert!(!old_bar.is_complete());
}

#[test]
fn mp4_rejects_more_than_48_hours() {
    let mut audio = read_audio("tones-moov-first.m4a");
    let mdhd = box_offset(&audio, *b"mdhd");
    let stts = box_offset(&audio, *b"stts");
    put_word(&mut audio, mdhd + 20, 1);
    put_word(&mut audio, stts + 20, 200_000);
    let bar = fully_loaded(&audio);
    assert_eq!(bar.error(), Some(MoodbarError::Damaged));
    assert_eq!(bar.colors(), []);
}

#[test]
fn complete_mp4_record_accepts_long_packets() {
    let mut audio = read_audio("tones-moov-first.m4a");
    let stts = box_offset(&audio, *b"stts");
    put_word(&mut audio, stts + 20, 4_800_000);
    let bar = analyze(&audio);
    let record = bar.record();
    let restored = Moodbar::new(audio.len() as u64, Some(&record));
    assert!(restored.is_complete());
    assert_eq!(restored.record(), record);
}

#[test]
fn sequential_mp4_loads_keep_reads_within_the_limit() {
    let audio = repeated_mp4(21);
    let expected = analyze(&audio).record();
    for (size, numerator, denominator) in [(512, 2, 1), (8192, 11, 10)] {
        let mut bar = Moodbar::new(audio.len() as u64, None);
        let mut read = 0;
        for start in (0..audio.len()).step_by(size) {
            bar.add_loaded(start as u64, (start + size).min(audio.len()) as u64);
            read += drain_count(&mut bar, &audio, usize::MAX).0;
        }
        let length = audio.len();
        let ratio = read * 10_000 / length;
        eprintln!(
            "{size} bytes per part, {read}/{length} bytes read ({}.{:04}x)",
            ratio / 10_000,
            ratio % 10_000
        );
        assert!(bar.is_complete(), "{bar:?}");
        assert_eq!(bar.record(), expected);
        assert!(
            read * denominator <= audio.len() * numerator,
            "{size} bytes per part, {read}/{} bytes read",
            audio.len()
        );
    }
}

#[test]
fn mp4_finishes_the_last_step_after_the_box_scan() {
    let audio = fragmented_mp4(43, 0);
    let (mdat, end) = top_level_boxes(&audio, b"mdat").nth(1).unwrap();
    let (mfra, file_end) = top_level_boxes(&audio, b"mfra").next().unwrap();
    let mut bar = Moodbar::new(file_end, None);
    bar.add_loaded(0, mdat + 8);
    bar.add_loaded(end, mfra);
    drain(&mut bar, &audio, usize::MAX, audio.len());
    for (start, end) in [(mdat + 8, end), (mfra, file_end)] {
        bar.add_loaded(start, end);
        drain(&mut bar, &audio, usize::MAX, audio.len());
    }
    assert!(bar.is_complete(), "{bar:?}");
    assert_eq!(bar.record(), analyze(&audio).record());
}

#[test]
fn mp4_finishes_the_step_before_a_fragment_time_gap() {
    let audio = fragmented_mp4(32, 1800);
    let (mdat, end) = top_level_boxes(&audio, b"mdat").next().unwrap();
    let (moof, moof_end) = top_level_boxes(&audio, b"moof").nth(4).unwrap();
    let expected = analyze(&audio).record();
    for limit in [moof + 8, moof_end] {
        let mut bar = Moodbar::new(audio.len() as u64, None);
        for (start, end) in [
            (0, mdat),
            (end, limit),
            (mdat, end),
            (limit, audio.len() as u64),
        ] {
            bar.add_loaded(start, end);
            drain(&mut bar, &audio, usize::MAX, audio.len());
        }
        assert!(bar.is_complete(), "{bar:?}");
        assert_eq!(bar.record(), expected);
    }
}

#[test]
fn mp4_finishes_when_the_final_packets_round_to_zero_samples() {
    let mut audio = read_audio("tones-moov-first.m4a");
    let mdhd = box_offset(&audio, *b"mdhd");
    let elst = box_offset(&audio, *b"elst");
    let esds = box_offset(&audio, *b"esds");
    let config = audio[esds..]
        .windows(5)
        .position(|bytes| bytes == [0x11, 0x88, 0x56, 0xe5, 0])
        .unwrap()
        + esds;
    audio[config] = 0x13;
    audio[config + 1] = 0x88;
    put_word(&mut audio, mdhd + 20, 973_100_578);
    put_word(&mut audio, elst + 20, 2112);
    let bar = analyze(&audio);
    assert_eq!(bar.colors()[0].rgb.len(), 3);
}

#[test]
fn fully_loaded_mp4_with_changed_movie_bytes_completes_or_reports_an_error() {
    let original = read_audio("tones-moov-first.m4a");
    let moov = box_offset(&original, *b"moov");
    let mdhd = box_offset(&original, *b"mdhd");
    let end = moov + word(&original, moov) as usize;
    let mut seed = 1704;
    for trial in 0..128 {
        let mut audio = original.clone();
        for _ in 0..=trial % 4 {
            let offset = moov + random(&mut seed, end - moov);
            audio[offset] ^= u8::try_from(random(&mut seed, 255) + 1).unwrap();
        }
        if trial % 2 == 1 {
            let scale = u32::try_from(1_000_000 + random(&mut seed, 2_000_000_000)).unwrap();
            put_word(&mut audio, mdhd + 20, scale);
        }
        let bar = fully_loaded(&audio);
        assert!(
            bar.is_complete() || bar.error().is_some(),
            "Trial {trial}, {bar:?}"
        );
    }
}
