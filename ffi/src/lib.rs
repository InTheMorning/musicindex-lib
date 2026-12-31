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

pub mod api;
pub mod download;
pub mod feed;
pub mod language;
pub mod library;
pub mod moodbar;
pub mod node;
pub mod nwc;
pub mod phone_list;
pub mod playlists;
pub mod publisher;
pub mod relay;
pub mod report;
pub mod row_lines;
pub mod search;
pub mod stream;
pub mod value;

uniffi::setup_scaffolding!();

use std::sync::{Mutex, MutexGuard, PoisonError};

/// Locks the state of a binding object, and gives the value of a poisoned lock
///
/// A lock is poisoned when a different call panicked while it held the lock. A panic here would
/// go to the app, and musicindex ADR 0121 R-IO-3 does not permit that. Thus the call continues
/// with the value of the lock.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Mutex;

    /// Poisons the mutex: a closure panics while it holds the lock.
    pub(crate) fn poison<T>(mutex: &Mutex<T>) {
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _guard = mutex.lock();
            std::panic::resume_unwind(Box::new("poison the lock"));
        }));
        assert!(result.is_err());
        assert!(mutex.is_poisoned());
    }
}

pub mod player;

pub mod push;
pub mod station;

pub mod boost;
