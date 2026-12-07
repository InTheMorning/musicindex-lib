//! Buffered display timing (Rainbrook ADR 0008).
/// The maximum display delay in seconds (Rainbrook ADR 0008).
pub const MAXIMUM_DISPLAY_DELAY_SECONDS: u32 = 60;
/// Gives the rounded delay in milliseconds (Rainbrook ADR 0008).
#[must_use]
pub fn display_delay_milliseconds(buffered_ahead: f64) -> u64 {
    if !buffered_ahead.is_finite() || buffered_ahead <= 0.0 {
        return 0;
    }
    let milliseconds =
        (buffered_ahead.min(f64::from(MAXIMUM_DISPLAY_DELAY_SECONDS)) * 1000.0).round();
    // The value is a whole number from 0 to 60000. Thus the cast keeps the value.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value is a whole number from 0 to 60000"
    )]
    let whole = milliseconds as u64;
    whole
}
