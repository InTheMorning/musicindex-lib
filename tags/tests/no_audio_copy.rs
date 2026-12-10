//! The guard of musicindex ADR 0136 R-SIZE-2 item 2: the tag read and the tag
//! write keep no copy of the audio body in memory.

/// Gives the text of a source file before its first test module.
fn code_before_tests(source: &str) -> &str {
    source
        .find("#[cfg(test)]")
        .map_or(source, |start| &source[..start])
}

#[test]
fn the_tag_read_and_write_do_not_load_the_full_file() {
    for (name, source) in [
        ("src/track.rs", include_str!("../src/track.rs")),
        ("src/audio.rs", include_str!("../src/audio.rs")),
    ] {
        assert!(
            !code_before_tests(source).contains("fs::read("),
            "ADR 0136 R-SIZE-2: {name} calls fs::read( outside its tests. \
             A tag read or write must not load the audio body into memory. \
             Read the audio region of the open file as a stream."
        );
    }
}
