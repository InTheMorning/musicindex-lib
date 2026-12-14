//! Shared reads of stored Swift values.
/// Reads a Swift `UUID` text and gives it in upper case.
pub(super) fn uuid_text(id: &str) -> Option<String> {
    (id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        }))
    .then(|| id.to_ascii_uppercase())
}

/// Reads a JSON number as `JSONDecoder` reads an `Int64`: an integer, or a
/// fraction or exponent form with a whole value in the range of `i64`.
pub(super) fn stored_integer(value: &serde_json::Value) -> Option<i64> {
    const LIMIT: f64 = 9_223_372_036_854_775_808.0;
    value.as_i64().or_else(|| {
        let number = value.as_f64()?;
        (number.fract() == 0.0 && (-LIMIT..LIMIT).contains(&number)).then(|| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "the value is whole and in the range of i64"
            )]
            let whole = number as i64;
            whole
        })
    })
}

/// Reads a whole JSON number in the range of `u64`.
pub(super) fn stored_unsigned(value: &serde_json::Value) -> Option<u64> {
    value.as_u64().or_else(|| {
        let number = value.as_f64()?;
        if number.fract() != 0.0 || !(0.0..18_446_744_073_709_551_616.0).contains(&number) {
            return None;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the value is whole and in the range of u64"
        )]
        Some(number as u64)
    })
}

pub(super) fn text<'a>(
    v: &'a serde_json::Map<String, serde_json::Value>,
    key: &str,
) -> Option<&'a str> {
    v.get(key)?.as_str()
}
#[expect(
    clippy::option_option,
    reason = "the outer option distinguishes invalid data from an absent value"
)]
pub(super) fn optional<'a, T>(
    v: &'a serde_json::Map<String, serde_json::Value>,
    key: &str,
    read: impl FnOnce(&'a serde_json::Value) -> Option<T>,
) -> Option<Option<T>> {
    match v.get(key) {
        None | Some(serde_json::Value::Null) => Some(None),
        Some(value) => read(value).map(Some),
    }
}
