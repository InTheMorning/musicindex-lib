//! The moodbar binding for musicindex ADR 0176.

use std::sync::Mutex;

use musicindex_moodbar as moodbar;

/// A half-open range of file bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Record)]
pub struct MoodbarRange {
    /// The first byte.
    pub start: u64,
    /// The byte after the last byte.
    pub end: u64,
}

impl From<(u64, u64)> for MoodbarRange {
    fn from((start, end): (u64, u64)) -> Self {
        Self { start, end }
    }
}

/// A continuous part of the moodbar.
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct MoodbarPart {
    /// The index of the first step.
    pub first_step: u32,
    /// The red, green and blue bytes of each step.
    pub rgb: Vec<u8>,
}

/// A file error that stops the moodbar.
#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Error)]
pub enum MoodbarError {
    /// The file format is unknown.
    UnknownFormat,
    /// The file uses an unsupported feature.
    Unsupported,
    /// The file has missing or incorrect data.
    Damaged,
}

impl From<moodbar::MoodbarError> for MoodbarError {
    fn from(error: moodbar::MoodbarError) -> Self {
        match error {
            moodbar::MoodbarError::UnknownFormat => Self::UnknownFormat,
            moodbar::MoodbarError::Unsupported => Self::Unsupported,
            moodbar::MoodbarError::Damaged => Self::Damaged,
        }
    }
}

impl std::fmt::Display for MoodbarError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownFormat => moodbar::MoodbarError::UnknownFormat,
            Self::Unsupported => moodbar::MoodbarError::Unsupported,
            Self::Damaged => moodbar::MoodbarError::Damaged,
        }
        .fmt(f)
    }
}

impl std::error::Error for MoodbarError {}

/// Calculates the colors of a track from the bytes that the app supplies.
///
/// Make the object with the file length and an optional record.
/// Call `add_loaded` when bytes become available.
/// Call `next_read` for a range.
/// Give its bytes to `give`.
/// Repeat until `next_read` gives no range.
///
/// Use `needed_ranges` to find the next bytes to make available.
/// Call `remove_loaded` when bytes are no longer available.
/// Read `parts` to show the current colors.
/// Keep the result of `record` to continue at the next play.
#[derive(Debug, uniffi::Object)]
pub struct Moodbar {
    inner: Mutex<moodbar::Moodbar>,
}

#[uniffi::export]
impl Moodbar {
    /// Starts the moodbar for a file.
    #[uniffi::constructor]
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "The binding passes the record by value."
    )]
    pub fn new(file_length: u64, record: Option<Vec<u8>>) -> Self {
        Self {
            inner: Mutex::new(moodbar::Moodbar::new(file_length, record.as_deref())),
        }
    }

    /// Adds a half-open range of available bytes.
    pub fn add_loaded(&self, start: u64, end: u64) {
        crate::lock(&self.inner).add_loaded(start, end);
    }

    /// Removes a half-open range of available bytes.
    pub fn remove_loaded(&self, start: u64, end: u64) {
        crate::lock(&self.inner).remove_loaded(start, end);
    }

    /// Gives the next range to read from the available bytes.
    pub fn next_read(&self) -> Option<MoodbarRange> {
        crate::lock(&self.inner)
            .next_read()
            .map(|read| (read.offset, read.offset + u64::from(read.length)).into())
    }

    /// Supplies bytes for the current read at its requested offset.
    ///
    /// In Kotlin, use a direct `ByteBuffer`.
    ///
    /// # Errors
    ///
    /// Returns the first file error.
    pub fn give(&self, offset: u64, bytes: &[u8]) -> Result<(), MoodbarError> {
        crate::lock(&self.inner)
            .give(offset, bytes)
            .map_err(Into::into)
    }

    /// Gives the most important missing range first.
    pub fn needed_ranges(&self) -> Vec<MoodbarRange> {
        crate::lock(&self.inner)
            .needed_ranges()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Gives the known colors in time sequence.
    pub fn parts(&self) -> Vec<MoodbarPart> {
        crate::lock(&self.inner)
            .colors()
            .into_iter()
            .map(|part| MoodbarPart {
                first_step: part.first_step,
                rgb: part.rgb,
            })
            .collect()
    }

    /// Tells if the moodbar is complete.
    pub fn is_complete(&self) -> bool {
        crate::lock(&self.inner).is_complete()
    }

    /// Gives the first file error, if one occurred.
    pub fn error(&self) -> Option<MoodbarError> {
        crate::lock(&self.inner).error().map(Into::into)
    }

    /// Gives a record of the current levels.
    pub fn record(&self) -> Vec<u8> {
        crate::lock(&self.inner).record()
    }
}

/// Gives the number of color steps in one second.
#[uniffi::export]
#[must_use]
pub fn moodbar_steps_per_second() -> u32 {
    moodbar::STEPS_PER_SECOND
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::poison;

    #[test]
    fn a_poisoned_moodbar_does_not_panic() {
        let bar = Moodbar::new(1024, None);
        poison(&bar.inner);
        bar.add_loaded(0, 256);
        assert_eq!(bar.next_read(), Some(MoodbarRange { start: 0, end: 8 }));
    }
}
