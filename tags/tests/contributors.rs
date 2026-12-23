use std::path::Path;

use anyhow::Result;
use musicindex_tags::{
    Id3v24Edit, InvolvedPersonCause, NoReferences, contributors_value, frames, parse_contributors,
    read_podcast_tags, write_id3v24_edits,
};

fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(role, name)| ((*role).into(), (*name).into()))
        .collect()
}

#[test]
fn writes_and_reads_contributors() -> Result<()> {
    let pairs = [("vocals", "AC / DC"), ("bass", "Josh")];
    let value = contributors_value(pairs)?;
    assert_eq!(value, r"vocals: AC \/ DC / bass: Josh");
    assert_eq!(parse_contributors(&value), owned(&pairs));
    assert_eq!(
        contributors_value([
            ("guitarist", "Alice"),
            ("musician", "Alice"),
            ("audio engineer", "Bob")
        ])?,
        "guitarist: Alice / musician: Alice / audio engineer: Bob"
    );
    assert_eq!(contributors_value([])?, "");
    // Only the necessary characters get an escape, and each value is trimmed.
    assert_eq!(
        contributors_value([(" lead: vocals ", " AC/DC: Jr ")])?,
        r"lead\: vocals: AC/DC: Jr"
    );
    Ok(())
}

#[test]
fn special_values_read_back_in_each_position() -> Result<()> {
    for name in [
        "AC/DC", "/ x", "x /", "/", "a / / b", "\\", "x\\", "\\/", "AC\\DC", r"a \/ b", "Josh: Jr",
    ] {
        for position in 0..3 {
            let mut pairs = [("first", "one"), ("middle", "two"), ("last", "three")];
            pairs[position].1 = name;
            assert_eq!(
                parse_contributors(&contributors_value(pairs)?),
                owned(&pairs),
                "{name:?} at {position}"
            );
        }
    }
    for role in ["lead: vocals", "lead:", "x\\", "a / b"] {
        for position in 0..3 {
            let mut pairs = [("first", "one"), ("middle", "two"), ("last", "three")];
            pairs[position].0 = role;
            assert_eq!(
                parse_contributors(&contributors_value(pairs)?),
                owned(&pairs),
                "{role:?} at {position}"
            );
        }
    }
    Ok(())
}

#[test]
fn reads_old_text_and_escape_sequences() {
    assert_eq!(
        parse_contributors("vocals: AC / DC / bass: Josh"),
        owned(&[("vocals", "AC / DC"), ("bass", "Josh")])
    );
    assert_eq!(parse_contributors("Alice and Bob"), owned(&[]));
    assert_eq!(parse_contributors(""), owned(&[]));
    assert_eq!(
        parse_contributors("vocals: AC  / DC / bass: Josh"),
        owned(&[("vocals", "AC  / DC"), ("bass", "Josh")])
    );
    assert_eq!(
        parse_contributors(r"orphan / lead\: vocals: AC\DC / bass: x\"),
        owned(&[("lead: vocals", r"AC\DC"), ("bass", "x\\")])
    );
    assert_eq!(
        parse_contributors(r"lead\\: name"),
        owned(&[("lead\\", "name")])
    );
}

#[test]
fn reports_the_bad_pair_after_trim() {
    let error = contributors_value([("bass", "Josh"), (" ", " Alice ")]).unwrap_err();
    assert_eq!(
        (
            error.index,
            error.role.as_str(),
            error.name.as_str(),
            error.cause
        ),
        (1, "", "Alice", InvolvedPersonCause::EmptyRole)
    );
    let error = contributors_value([("bass", "Josh"), (" drums ", " ")]).unwrap_err();
    assert_eq!(
        (
            error.index,
            error.role.as_str(),
            error.name.as_str(),
            error.cause
        ),
        (1, "drums", "", InvolvedPersonCause::EmptyName)
    );
}

#[test]
fn contributors_frame_reads_back_from_mp3_and_flac() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let pairs = [("vocals", "AC / DC"), ("bass", "Josh")];
    for file in ["old-frames.mp3", "old-frames.flac"] {
        let path = dir.path().join(file);
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(file),
            &path,
        )?;
        let edits = [Id3v24Edit {
            frame_label: frames::CONTRIBUTORS.into(),
            value: contributors_value(pairs)?,
        }];
        write_id3v24_edits(&path, &edits, &NoReferences)?;
        let tags = read_podcast_tags(&path)?;
        assert_eq!(
            parse_contributors(tags.contributors.as_deref().expect("contributors frame")),
            owned(&pairs),
            "{file}"
        );
    }
    Ok(())
}
