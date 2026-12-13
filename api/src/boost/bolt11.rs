//! The BOLT11 amount without signature or checksum checks (Rainbrook ADR 0023).

/// Gives the invoice amount in millisats, or `None` for a missing or invalid amount.
#[must_use]
pub fn amount_msat(invoice: &str) -> Option<i64> {
    let text = invoice.to_ascii_lowercase();
    let prefix = text.strip_prefix("ln")?.rsplit_once('1')?.0;
    let network = ["bcrt", "bc", "tbs", "tb", "sb"]
        .into_iter()
        .find(|network| prefix.starts_with(network))?;
    let amount = prefix.strip_prefix(network)?;
    let (digits, multiplier) = match amount.as_bytes().last()? {
        b'm' => (&amount[..amount.len() - 1], 100_000_000),
        b'u' => (&amount[..amount.len() - 1], 100_000),
        b'n' => (&amount[..amount.len() - 1], 100),
        b'p' => (&amount[..amount.len() - 1], 0),
        _ => (amount, 100_000_000_000),
    };
    if digits.is_empty() || digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value: i64 = digits.parse().ok()?;
    if multiplier == 0 {
        (value % 10 == 0).then_some(value / 10)
    } else {
        value.checked_mul(multiplier)
    }
}
