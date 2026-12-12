//! The Swift stored forms (Rainbrook ADR 0044 items 28 and 33).
use super::DownloadQueue;
use std::collections::BTreeSet;

impl DownloadQueue {
    /// Reads the Swift queue bytes, or gives an empty queue for invalid bytes
    #[must_use]
    pub fn read(bytes: &[u8]) -> Self {
        serde_json::from_slice(bytes).unwrap_or_default()
    }
    /// Writes the queue without the monotonic host stops
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }
}
/// Reads the pending GUIDs, or gives an empty set for invalid bytes
#[must_use]
pub fn read_pending_deletions(bytes: &[u8]) -> BTreeSet<String> {
    serde_json::from_slice(bytes).unwrap_or_default()
}
/// Writes the pending GUIDs in sorted sequence
#[must_use]
pub fn write_pending_deletions(guids: &BTreeSet<String>) -> Vec<u8> {
    serde_json::to_vec(guids).unwrap_or_default()
}

pub(super) mod state {
    use super::super::DownloadJobState;
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
    #[derive(Serialize)]
    #[serde(rename_all = "lowercase")]
    enum SwiftState {
        Queued {},
        Running {},
        Failed {},
    }
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "Serde requires a borrowed field serializer"
    )]
    pub fn serialize<S: Serializer>(
        state: &DownloadJobState,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match state {
            DownloadJobState::Queued => SwiftState::Queued {},
            DownloadJobState::Running => SwiftState::Running {},
            DownloadJobState::Failed => SwiftState::Failed {},
        }
        .serialize(serializer)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<DownloadJobState, D::Error> {
        // The Swift decoder needs one key, and an object as its payload.
        let map = serde_json::Map::<String, serde_json::Value>::deserialize(deserializer)?;
        let mut entries = map.into_iter();
        let (Some((key, serde_json::Value::Object(_))), None) = (entries.next(), entries.next())
        else {
            return Err(D::Error::custom(
                "a stored state needs one key with an object",
            ));
        };
        match key.as_str() {
            "queued" => Ok(DownloadJobState::Queued),
            "running" => Ok(DownloadJobState::Running),
            "failed" => Ok(DownloadJobState::Failed),
            _ => Err(D::Error::custom("unknown stored state")),
        }
    }
}
