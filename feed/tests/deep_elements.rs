//! A feed with very deep elements must not overflow the stack. An overflow aborts the
//! test process. `roxmltree` before 0.21.2 has this defect.

use musicindex_feed::{PrivateFeedError, parse_private_feed, read_values};

const LEVELS: usize = 200_000;

fn deep_feed(levels: usize) -> String {
    format!(
        "<rss xmlns:podcast=\"https://podcastindex.org/namespace/1.0\"><channel><title>T</title>\
         <podcast:medium>music</podcast:medium>{}{}</channel></rss>",
        "<a>".repeat(levels),
        "</a>".repeat(levels)
    )
}

#[test]
fn read_values_does_not_overflow_the_stack() {
    assert!(read_values(&deep_feed(LEVELS)).is_ok());
}

#[test]
fn parse_private_feed_does_not_overflow_the_stack() {
    let result = parse_private_feed(&deep_feed(LEVELS), "https://example.com/feed.xml");
    assert!(matches!(result, Err(PrivateFeedError::NoAudioEnclosure)));
}
