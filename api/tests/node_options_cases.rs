//! Runs the node options cases through the Rust API.
use musicindex_api::{node_options, node_options_url};
use serde_json::{Value, json};
#[test]
fn cases() {
    let document: Value =
        serde_json::from_str(include_str!("../cases/node-options-cases.json")).expect("JSON");
    for case in document["cases"].as_array().expect("cases") {
        for step in case["steps"].as_array().expect("steps") {
            let event = &step["event"];
            let body = event.get("body").map_or_else(
                || {
                    event["body_text"]
                        .as_str()
                        .expect("body_text")
                        .as_bytes()
                        .to_vec()
                },
                |body| body.to_string().into_bytes(),
            );
            let value = node_options(
                u16::try_from(event["status"].as_u64().expect("status")).expect("status"),
                &body,
            );
            let actual = json!({"url":node_options_url(document["base_url"].as_str().expect("base_url")),
                "list": {"send_exclusions_only": value.list.plan.send_exclusions_only, "search_medium": value.list.plan.search_medium,
                    "search_role_filter": value.list.plan.search_role_filter, "search_agreed_role_other_than": value.list.search_agreed_role_other_than, "playlist_links": value.list.playlist_links}, "track_batch": value.track_batch, "link_facts": value.link_facts, "artist_newest": value.artist_newest, "recent_tracks": value.recent_tracks, "host_list": value.host_list, "browse_agreed_role_other_than": value.browse_agreed_role_other_than});
            let mut expected = step["view"].clone();
            if expected["list"]
                .get("search_agreed_role_other_than")
                .is_none()
            {
                expected["list"]["search_agreed_role_other_than"] = json!(false);
            }
            if expected.get("browse_agreed_role_other_than").is_none() {
                expected["browse_agreed_role_other_than"] = json!(false);
            }
            assert_eq!(actual, expected, "{}", case["name"]);
            assert_eq!(step["effects"], json!([]));
        }
    }
}
