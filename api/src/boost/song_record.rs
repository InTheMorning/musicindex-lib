//! Daily song identities and the Swift JSON form (Rainbrook ADR 0047).
use musicindex_relay_client::live_value::LiveValuePayload;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
/// The identities that received an auto-boost on one local day
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DailySongRecord {
    #[serde(skip_serializing_if = "Option::is_none")]
    day: Option<String>,
    identities: BTreeSet<String>,
}
impl DailySongRecord {
    /// Makes an empty record
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    /// Gives the recorded local day
    #[must_use]
    pub fn day(&self) -> Option<&str> {
        self.day.as_deref()
    }
    /// Tests the identity on the specified day
    #[must_use]
    pub fn contains(&self, identity: &str, day: &str) -> bool {
        self.day.as_deref() == Some(day) && self.identities.contains(identity)
    }
    /// Inserts an identity and clears earlier identities when the day changes
    pub fn insert(&mut self, identity: String, day: String) {
        if self.day.as_ref() != Some(&day) {
            self.day = Some(day);
            self.identities.clear();
        }
        self.identities.insert(identity);
    }
    /// Reads Swift JSON and gives an empty record for invalid bytes
    #[must_use]
    pub fn read(bytes: &[u8]) -> Self {
        serde_json::from_slice(bytes).unwrap_or_default()
    }
    /// Writes Swift JSON with identities in sorted sequence
    #[must_use]
    #[expect(
        clippy::missing_panics_doc,
        reason = "serialization of strings and string sets cannot fail"
    )]
    pub fn write(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("strings and string sets have a JSON form")
    }
}
/// Gives the song identity when both GUIDs are present and nonempty
#[must_use]
pub fn song_identity(payload: &LiveValuePayload) -> Option<String> {
    let feed = payload.feed_guid.as_deref().filter(|v| !v.is_empty())?;
    let item = payload.item_guid.as_deref().filter(|v| !v.is_empty())?;
    Some(format!("{feed} {item}"))
}
