//! Checks the results for recipient addresses.

use musicindex_value::address::{PayableAddress, is_reserved_address, payable_address};
use serde::Deserialize;

#[derive(Deserialize)]
struct CaseFile {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    kind: String,
    address: String,
    expected: Option<CaseAddress>,
    reserved: bool,
}

#[derive(Deserialize)]
#[serde(tag = "kind")]
enum CaseAddress {
    #[serde(rename = "node")]
    Node { pubkey: String },
    #[serde(rename = "lnaddress")]
    LightningAddress { name: String, host: String },
}

impl From<CaseAddress> for PayableAddress {
    fn from(address: CaseAddress) -> Self {
        match address {
            CaseAddress::Node { pubkey } => Self::Node { pubkey },
            CaseAddress::LightningAddress { name, host } => Self::LightningAddress { name, host },
        }
    }
}

#[test]
fn payable_address_cases() {
    let file: CaseFile = serde_json::from_str(include_str!("../cases/payable-addresses.json"))
        .expect("valid case file");
    assert!(!file.cases.is_empty());
    for case in file.cases {
        assert_eq!(
            payable_address(&case.kind, &case.address),
            case.expected.map(PayableAddress::from),
            "{}",
            case.name
        );
        assert_eq!(
            is_reserved_address(&case.address),
            case.reserved,
            "{}",
            case.name
        );
    }
}
