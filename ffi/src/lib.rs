//! The UniFFI binding of the musicindex-lib crates (musicindex ADR 0117
//! R-CORE-3 item 1). Rainbrook calls it through Swift, and the Android client
//! app calls it through Kotlin.
//!
//! Each module exposes one subject. A module only changes the types between
//! the binding and the crate of the subject. It has no rule of its own, so each
//! rule has one copy (R-CORE-1).
//!
//! The tests in `tests/` run the case file of each subject through the
//! generated Swift and Kotlin code (R-CORE-5 item 2).

pub mod publisher;
pub mod relay;
pub mod search;
pub mod stream;
pub mod value;

uniffi::setup_scaffolding!();
