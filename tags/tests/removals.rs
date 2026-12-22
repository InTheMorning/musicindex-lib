use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use id3::frame::Comment;
use id3::{Content, Frame, TagLike, Version};
use lofty::config::WriteOptions;
use lofty::prelude::{Accessor, TagExt};
use lofty::tag::TagType;
use musicindex_tags::{
    AudioTags, Id3v24Edit, NoReferences, ReferenceSource, TagWriteResult, frames, read_audio_tags,
    write_id3v24_changes, write_id3v24_edits,
};
use tempfile::TempDir;

const FIXTURES: [&str; 4] = [
    "old-frames.mp3",
    "untagged.flac",
    "silence.ogg",
    "silence.m4a",
];
const ROUTES: &str = r#"[{"split":100}]"#;

fn copy_fixture(dir: &TempDir, name: &str) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    let path = dir.path().join(name);
    fs::copy(source, &path).unwrap();
    path
}

fn edit(label: &str, value: &str) -> Id3v24Edit {
    Id3v24Edit {
        frame_label: label.into(),
        value: value.into(),
    }
}

fn values<'a>(tags: &'a AudioTags, label: &str) -> Vec<&'a str> {
    tags.fields
        .iter()
        .filter(|field| field.frame_id.eq_ignore_ascii_case(label))
        .map(|field| field.value.as_str())
        .collect()
}

#[test]
fn removes_only_value_routes_and_leaves_a_second_call_without_changes() {
    let dir = TempDir::new().unwrap();
    for name in FIXTURES {
        let path = copy_fixture(&dir, name);
        write_id3v24_edits(
            &path,
            &[
                edit("TIT2", "Song"),
                edit(frames::FEED_GUID, "feed-guid"),
                edit(frames::VALUE_ROUTES, ROUTES),
            ],
            &NoReferences,
        )
        .unwrap();
        let mut expected = read_audio_tags(&path).unwrap();
        assert_eq!(values(&expected, frames::VALUE_ROUTES), [ROUTES], "{name}");
        assert_eq!(
            values(&expected, frames::FEED_GUID),
            ["feed-guid"],
            "{name}"
        );
        assert_eq!(expected.title.as_deref(), Some("Song"), "{name}");

        let removal = "txxx:Podcast Value Routes";
        let result = write_id3v24_changes(&path, &[], &[removal, removal], &NoReferences).unwrap();
        assert_eq!(result.removed_labels, [removal], "{name}");
        expected
            .fields
            .retain(|field| !field.frame_id.eq_ignore_ascii_case(frames::VALUE_ROUTES));
        expected.custom.retain(|key, _| {
            !key.rsplit(':')
                .next()
                .unwrap()
                .eq_ignore_ascii_case("Podcast Value Routes")
        });
        assert_eq!(read_audio_tags(&path).unwrap(), expected, "{name}");

        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(UNIX_EPOCH + Duration::from_secs(1_000_000_000))
            .unwrap();
        let modified = file.metadata().unwrap().modified().unwrap();
        let bytes = fs::read(&path).unwrap();
        let result = write_id3v24_changes(&path, &[], &[removal], &NoReferences).unwrap();
        assert_eq!(result, TagWriteResult::default(), "{name}");
        assert_eq!(fs::read(&path).unwrap(), bytes, "{name}");
        assert_eq!(
            fs::metadata(&path).unwrap().modified().unwrap(),
            modified,
            "{name}"
        );
    }
}

#[test]
fn removes_before_edits_and_reports_the_input_order() {
    let dir = TempDir::new().unwrap();
    for name in FIXTURES {
        let path = copy_fixture(&dir, name);
        write_id3v24_edits(
            &path,
            &[edit("TIT2", "Old Song"), edit(frames::VALUE_ROUTES, ROUTES)],
            &NoReferences,
        )
        .unwrap();
        let result = write_id3v24_changes(
            &path,
            &[edit("TIT2", "New Song")],
            &[frames::VALUE_ROUTES, "TIT2", "TIT2", frames::ITEM_GUID],
            &NoReferences,
        )
        .unwrap();
        assert_eq!(result.applied, 1, "{name}");
        assert_eq!(
            result.removed_labels,
            [frames::VALUE_ROUTES, "TIT2"],
            "{name}"
        );
        let tags = read_audio_tags(&path).unwrap();
        assert_eq!(values(&tags, "TIT2"), ["New Song"], "{name}");
        assert!(values(&tags, frames::VALUE_ROUTES).is_empty(), "{name}");
    }
}

#[test]
fn removing_the_only_tag_item_leaves_a_readable_file() {
    let dir = TempDir::new().unwrap();
    for name in FIXTURES {
        let path = copy_fixture(&dir, name);
        let extension = path.extension().unwrap();
        if extension.eq_ignore_ascii_case("mp3") {
            let mut tag = id3::Tag::new();
            tag.set_title("Song");
            tag.write_to_path(&path, Version::Id3v24).unwrap();
        } else {
            let tag_type = if extension.eq_ignore_ascii_case("m4a") {
                TagType::Mp4Ilst
            } else {
                TagType::VorbisComments
            };
            let mut tag = lofty::tag::Tag::new(tag_type);
            tag.set_title("Song".into());
            tag.save_to_path(&path, WriteOptions::default()).unwrap();
        }
        let tags = read_audio_tags(&path).unwrap();
        assert_eq!(values(&tags, "TIT2"), ["Song"], "{name}");
        assert!(
            tags.fields
                .iter()
                .all(|field| matches!(field.frame_id.as_str(), "TIT2" | "TSSE")),
            "{name}: {:?}",
            tags.fields
        );
        let result = write_id3v24_changes(&path, &[], &["TIT2"], &NoReferences).unwrap();
        assert_eq!(result.removed_labels, ["TIT2"], "{name}");
        let tags = read_audio_tags(&path).unwrap();
        assert!(tags.title.is_none(), "{name}");
        assert!(
            tags.fields
                .iter()
                .all(|field| matches!(field.frame_id.as_str(), "TLEN" | "TSSE")),
            "{name}"
        );
    }
}

#[test]
fn rejects_a_missing_descriptor_before_reading_or_writing() {
    let dir = TempDir::new().unwrap();
    let path = copy_fixture(&dir, FIXTURES[0]);
    let bytes = fs::read(&path).unwrap();
    let error = write_id3v24_changes(&path, &[], &["TXXX"], &NoReferences).unwrap_err();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let missing = write_id3v24_changes(
        &dir.path().join("missing.mp3"),
        &[],
        &["TXXX"],
        &NoReferences,
    )
    .unwrap_err();
    assert_eq!(error.to_string(), missing.to_string());
    assert!(error.to_string().contains("TXXX"));
}

#[test]
fn skips_a_length_removal() {
    let dir = TempDir::new().unwrap();
    let path = copy_fixture(&dir, FIXTURES[0]);
    let mut tag = id3::Tag::new();
    tag.add_frame(Frame::text("TLEN", "1234"));
    tag.write_to_path(&path, Version::Id3v24).unwrap();
    let bytes = fs::read(&path).unwrap();
    let result = write_id3v24_changes(&path, &[], &["TLEN"], &NoReferences).unwrap();
    assert_eq!(result.skipped.len(), 1);
    assert!(result.skipped[0].contains("TLEN"));
    assert_eq!(result.removed_labels, Vec::<String>::new());
    assert_eq!(values(&read_audio_tags(&path).unwrap(), "TLEN"), ["1234"]);
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

struct PictureSource;

impl ReferenceSource for PictureSource {
    fn text(&self, reference: &str) -> anyhow::Result<String> {
        NoReferences.text(reference)
    }

    fn picture(&self, _: &str) -> anyhow::Result<(String, Vec<u8>)> {
        Ok(("image/jpeg".into(), vec![0xFF, 0xD8, 0xFF, 0xD9]))
    }
}

#[test]
fn removes_titles_dates_and_all_pictures() {
    let dir = TempDir::new().unwrap();
    for name in FIXTURES {
        let path = copy_fixture(&dir, name);
        write_id3v24_edits(
            &path,
            &[
                edit("TIT2", "Song"),
                edit("TDRC", "2026"),
                edit("APIC", "cover.jpg"),
                edit("APIC", "other.jpg"),
            ],
            &PictureSource,
        )
        .unwrap();
        let tags = read_audio_tags(&path).unwrap();
        assert_eq!(values(&tags, "TDRC"), ["2026"], "{name}");
        assert!(tags.artwork.is_some(), "{name}");
        let result =
            write_id3v24_changes(&path, &[], &["APIC", "TYER", "TIT2"], &NoReferences).unwrap();
        assert_eq!(result.removed_labels, ["APIC", "TYER", "TIT2"], "{name}");
        let tags = read_audio_tags(&path).unwrap();
        assert!(tags.title.is_none(), "{name}");
        assert!(tags.date.is_none(), "{name}");
        assert!(values(&tags, "TDRC").is_empty(), "{name}");
        assert!(tags.artwork.is_none(), "{name}");
    }
}

#[test]
fn removes_mp3_frames_in_all_languages() {
    let dir = TempDir::new().unwrap();
    let path = copy_fixture(&dir, FIXTURES[0]);
    let mut tag = id3::Tag::new();
    for lang in ["eng", "fra"] {
        tag.add_frame(Frame::with_content(
            "COMM",
            Content::Comment(Comment {
                lang: lang.into(),
                description: "Note".into(),
                text: lang.into(),
            }),
        ));
    }
    tag.write_to_path(&path, Version::Id3v24).unwrap();
    assert_eq!(
        values(&read_audio_tags(&path).unwrap(), "COMM:Note").len(),
        2
    );
    let result = write_id3v24_changes(&path, &[], &["COMM:Note"], &NoReferences).unwrap();
    assert_eq!(result.removed_labels, ["COMM:Note"]);
    assert_eq!(
        values(&read_audio_tags(&path).unwrap(), "COMM:Note"),
        Vec::<&str>::new()
    );
}

#[test]
fn a_missing_frame_still_allows_repairs() {
    let dir = TempDir::new().unwrap();
    let path = copy_fixture(&dir, FIXTURES[0]);
    let result = write_id3v24_changes(&path, &[], &["TXXX:Absent"], &NoReferences).unwrap();
    assert_eq!(result.removed_labels, Vec::<String>::new());
    assert!(
        result
            .removed_old_frames
            .contains(&"TXXX:MusicIndex Feed Guid".to_owned())
    );
}

#[test]
fn a_removal_on_raw_wav_returns_the_default_result() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("empty.wav");
    let bytes = b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x40\x1f\x00\x00\x80\x3e\x00\x00\x02\x00\x10\x00data\x00\x00\x00\x00";
    fs::write(&path, bytes).unwrap();
    let result = write_id3v24_changes(&path, &[], &[frames::VALUE_ROUTES], &NoReferences).unwrap();
    assert_eq!(result, TagWriteResult::default());
    assert_eq!(fs::read(&path).unwrap(), bytes);
}
