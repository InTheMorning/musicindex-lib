//! Number texts in the `en_US` form (Rainbrook ADR 0048).

fn group_digits(digits: &str) -> String {
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

pub(crate) fn grouped(value: i64) -> String {
    format!(
        "{}{}",
        if value < 0 { "-" } else { "" },
        group_digits(&value.unsigned_abs().to_string())
    )
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Rounding {
    HalfUp,
    HalfEven,
}

/// Rounds the shortest decimal text.
pub(crate) fn decimal(value: f64, minimum: usize, maximum: usize, rounding: Rounding) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    if value.is_infinite() {
        return format!("{sign}∞");
    }
    let raw = value.abs().to_string();
    let (whole, fraction) = raw.split_once('.').unwrap_or((&raw, ""));
    let mut digits = format!("{whole}{fraction}").into_bytes();
    let length = whole.len() + maximum;
    digits.resize(digits.len().max(length), b'0');
    if digits.len() > length {
        let next = digits[length];
        let round = next > b'5'
            || (next == b'5'
                && (matches!(rounding, Rounding::HalfUp)
                    || digits[length + 1..].iter().any(|d| *d != b'0')
                    || (digits[length - 1] - b'0') % 2 == 1));
        digits.truncate(length);
        if round {
            let mut carry = true;
            for digit in digits.iter_mut().rev() {
                if *digit == b'9' {
                    *digit = b'0';
                } else {
                    *digit += 1;
                    carry = false;
                    break;
                }
            }
            if carry {
                digits.insert(0, b'1');
            }
        }
    }
    let point = digits.len() - maximum;
    while digits.len() > point + minimum && digits.last() == Some(&b'0') {
        digits.pop();
    }
    let whole: String = digits[..point].iter().map(|d| char::from(*d)).collect();
    let fraction: String = digits[point..].iter().map(|d| char::from(*d)).collect();
    format!(
        "{sign}{}{}{}",
        group_digits(&whole),
        if fraction.is_empty() { "" } else { "." },
        fraction
    )
}
