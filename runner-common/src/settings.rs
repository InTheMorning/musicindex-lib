//! Settings from environment variables.

/// Reads a value from the environment
///
/// The function uses the default for a missing value or invalid Unicode.
pub fn setting(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.into())
}
