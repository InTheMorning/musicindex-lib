//! Runs `cases/private-feed-cases.json` (musicindex ADR 0124 R-PRIVATE-1 item 4).

use musicindex_feed::{
    AudioEnclosure, PrivateFeed, PrivateFeedError, PrivateItem, Recipient, ValueBlock,
    parse_private_feed,
};
use serde_json::{Value, json};

fn feed_json(feed: &PrivateFeed) -> Value {
    let mut value = json!({
        "url": feed.url,
        "feed_guid": feed.feed_guid,
        "title": feed.title,
        "medium": feed.medium,
        "author": feed.author,
        "description": feed.description,
        "image_url": feed.image_url,
        "value_blocks": blocks_json(&feed.value_blocks),
        "items": feed.items.iter().map(item_json).collect::<Vec<_>>(),
    });
    if feed.is_explicit {
        value["is_explicit"] = json!(true);
    }
    value
}

fn item_json(item: &PrivateItem) -> Value {
    let AudioEnclosure {
        url,
        mime_type,
        bytes,
        candidates,
        ..
    } = &item.enclosure;
    let mut value = json!({
        "guid": item.guid,
        "title": item.title,
        "author": item.author,
        "description": item.description,
        "pub_date": item.pub_date,
        "duration_secs": item.duration_secs,
        "track_number": item.track_number,
        "season": item.season,
        "has_songs": item.has_songs,
        "enclosure": { "url": url, "mime_type": mime_type, "bytes": bytes, "candidates": candidates },
        "image_url": item.image_url,
        "value_blocks": blocks_json(&item.value_blocks),
    });
    if item.is_explicit {
        value["is_explicit"] = json!(true);
    }
    value
}

fn blocks_json(blocks: &[ValueBlock]) -> Value {
    blocks
        .iter()
        .map(|block| {
            json!({
                "value_type": block.value_type,
                "method": block.method,
                "recipients": block.recipients.iter().map(recipient_json).collect::<Vec<_>>(),
            })
        })
        .collect()
}

fn recipient_json(recipient: &Recipient) -> Value {
    json!({
        "name": recipient.name,
        "route_type": recipient.route_type,
        "address": recipient.address,
        "custom_key": recipient.custom_key,
        "custom_value": recipient.custom_value,
        "split": recipient.split,
        "fee": recipient.fee,
    })
}

fn error_word(error: &PrivateFeedError) -> &'static str {
    match error {
        PrivateFeedError::Unreadable { .. } => "unreadable",
        PrivateFeedError::NoMedium => "no_medium",
        PrivateFeedError::NoAudioEnclosure => "no_audio_enclosure",
    }
}

#[test]
fn private_feed_cases_give_the_expected_values() {
    let file: Value = serde_json::from_str(include_str!("../cases/private-feed-cases.json"))
        .expect("the case file is JSON");
    let cases = file["cases"].as_array().expect("cases is a list");
    assert_ne!(cases.len(), 0);
    for case in cases {
        let name = case["name"].as_str().expect("a case has a name");
        assert!(case["owner"].is_string(), "{name}: owner");
        assert!(case["source"].is_string(), "{name}: source");
        let found = match parse_private_feed(
            case["feed"].as_str().expect("feed"),
            case["url"].as_str().expect("url"),
        ) {
            Ok(feed) => json!({ "feed": feed_json(&feed) }),
            Err(error) => json!({ "error": error_word(&error) }),
        };
        assert_eq!(found, case["expected"], "{name}");
    }
}

#[test]
fn unreadable_error_keeps_the_parser_message() {
    let Err(PrivateFeedError::Unreadable { message }) = parse_private_feed("<rss>", "u") else {
        panic!("a broken text is unreadable");
    };
    assert_ne!(message.len(), 0);
}

/// Each prefix of a case feed is an input that a stopped download can give. No
/// prefix makes the function panic (musicindex ADR 0121 R-IO-3).
#[test]
fn no_prefix_of_a_case_feed_panics() {
    let file: Value = serde_json::from_str(include_str!("../cases/private-feed-cases.json"))
        .expect("the case file is JSON");
    for case in file["cases"].as_array().expect("cases") {
        let text = case["feed"].as_str().expect("feed");
        for (end, _) in text.char_indices() {
            let _ = parse_private_feed(&text[..end], "https://example.com/feed.xml");
        }
    }
}

/// A duration that overflows gives no duration, no error and no panic
/// (musicindex ADR 0121 R-IO-3).
#[test]
fn a_duration_that_overflows_gives_no_duration() {
    let text = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"><channel><title>T</title><podcast:medium>music</podcast:medium><item><title>S</title><enclosure url="https://example.com/s.mp3" type="audio/mpeg"/><itunes:duration>9223372036854775807:00</itunes:duration></item></channel></rss>"#;
    let feed = parse_private_feed(text, "https://example.com/feed.xml").expect("the feed is good");
    assert_eq!(feed.items.len(), 1);
    assert_eq!(feed.items[0].duration_secs, None);
}

/// The function gives the recipient texts with no change, because a payment
/// uses them.
#[test]
fn recipient_texts_keep_their_white_space() {
    let text = r#"<rss xmlns:podcast="https://podcastindex.org/namespace/1.0"><channel><title>T</title><podcast:medium>music</podcast:medium><podcast:value type="lightning" method="keysend"><podcast:valueRecipient name="A" type="node" address="02aa" customKey="696969" customValue=" token " split=" 50 "/></podcast:value><item><title>S</title><enclosure url="https://example.com/s.mp3" type="audio/mpeg"/></item></channel></rss>"#;
    let feed = parse_private_feed(text, "u").expect("the feed is good");
    let recipient = &feed.value_blocks[0].recipients[0];
    assert_eq!(recipient.custom_value.as_deref(), Some(" token "));
    assert_eq!(recipient.split.as_deref(), Some(" 50 "));
}
