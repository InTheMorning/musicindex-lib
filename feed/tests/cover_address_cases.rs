//! Runs the shared cover address cases (musicindex ADR 0161 R-COVER-1).

use musicindex_feed::{CoverAddressError, CoverSide, DEFAULT_COVER_BASE, cover_address, cover_key};
use serde::Deserialize;

#[derive(Deserialize)]
struct Cases {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    base: String,
    cover_url: String,
    side: u16,
    address: Option<String>,
    error: Option<String>,
}

#[test]
fn cover_address_cases() {
    let Cases { cases } =
        serde_json::from_str(include_str!("../cases/cover-address-cases.json")).unwrap();
    assert_eq!(DEFAULT_COVER_BASE, "https://musicindex.org/art");
    assert!(!cases.is_empty());
    for case in cases {
        let side = match case.side {
            192 => CoverSide::Px192,
            512 => CoverSide::Px512,
            side => panic!("Invalid case side {side}."),
        };
        assert_eq!(side.pixels(), case.side);
        let actual = cover_address(&case.base, &case.cover_url, side);
        match (case.address, case.error.as_deref()) {
            (Some(address), None) => {
                let (_, key_and_file) = address.rsplit_once("/v1/").unwrap();
                let (key, _) = key_and_file.split_once('/').unwrap();
                assert_eq!(cover_key(&case.cover_url), key, "{}", case.name);
                assert_eq!(actual, Ok(address), "{}", case.name);
            }
            (None, Some("base")) => {
                assert_eq!(actual, Err(CoverAddressError::Base), "{}", case.name);
            }
            _ => panic!("Invalid expected result for {}.", case.name),
        }
    }
}
