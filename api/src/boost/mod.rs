//! Boost rules without a clock or store (Rainbrook ADR 0047).
//!
//! The app supplies audio times, play identifiers, settings, and stored values.
//! The relay, stream, value, and player modules own the shared input rules.
//!
//! # Examples
//! ```
//! use musicindex_api::boost::trigger::BoostTrigger;
//! let mut trigger = BoostTrigger::new();
//! assert!(trigger.receive_text("First", None, 0.0).is_none());
//! assert!(trigger.running().is_none());
//! ```
pub mod bolt11;
pub mod heart;
pub mod history;
pub mod lightning_address;
pub mod limit;
pub mod overrides;
pub mod pairing;
pub mod payer;
pub mod plan;
pub mod play_values;
pub mod record;
pub mod routes;
pub mod settings;
pub mod sheet;
pub mod song_record;
pub mod status_text;
pub(crate) mod stored;
pub mod track_value;
pub mod trigger;

pub use heart::{
    AutoBoostHeart, AutoBoostHeartMark, auto_boost_heart, auto_boost_line_after,
    auto_boost_line_before,
};
pub use limit::{DailyLimit, SpendingLimit};
pub use overrides::{AutoBoostAmount, BoostOverride, BoostOverrideChoice, BoostOverrideTarget};
pub use pairing::BoostPairing;
pub use plan::{BoostDecision, BoostPart, BoostShare, BoostSkipReason, ManualBoostTarget};
pub use play_values::{PlayValue, PlayValues};
pub use record::{
    BoostAction, BoostContext, BoostSender, BoostShow, BoostShowSource, BoostTlvRecord,
    DEFAULT_APP_NAME, RECORD_TYPE, boost_record_json, boost_show, boost_tlv_records,
    kept_show_title,
};
pub use song_record::DailySongRecord;
pub use status_text::BoostResult;

fn noun<'a>(count: i64, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 { singular } else { plural }
}
pub use trigger::{BoostCompleted, BoostRunning, BoostTrigger};

pub use routes::{BoostRoutes, RouteGroup, RouteRow, RouteSegment};
pub use sheet::{ManualBoostPreview, routing_fee_sats};
