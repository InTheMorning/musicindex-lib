//! Number text in the selected language.

use crate::Language;
use fixed_decimal::{Decimal, SignedRoundingMode, UnsignedRoundingMode};
use icu_decimal::{DecimalFormatter, options::DecimalFormatterOptions};

use icu_plurals::{PluralCategory, PluralRules};

/// The rule for a value halfway between two results
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    /// Round away from zero.
    HalfUp,
    /// Round to the result with an even last digit.
    HalfEven,
}

/// Formats an integer with the group signs of the language
#[must_use]
pub fn grouped(value: i64, language: Language) -> String {
    format(&Decimal::from(value), language)
}

/// Rounds the shortest decimal text and formats it for the language
///
/// The maximum takes precedence when the minimum exceeds it.
#[must_use]
pub fn decimal(
    value: f64,
    minimum: usize,
    maximum: usize,
    rounding: Rounding,
    language: Language,
) -> String {
    rounded(value, minimum, maximum, rounding)
        .map_or_else(|| special(value).into(), |value| format(&value, language))
}

/// Formats a percentage with one digit after the decimal sign
///
/// A nonbreaking space comes before the percent sign.
///
/// # Examples
/// ```
/// use musicindex_language::{Language, number::percent};
/// assert_eq!(percent(1.15, Language::En), "1.2\u{a0}%");
/// assert_eq!(percent(1.15, Language::Fr), "1,2\u{a0}%");
/// ```
#[must_use]
pub fn percent(value: f64, language: Language) -> String {
    format!(
        "{}\u{a0}%",
        decimal(value, 1, 1, Rounding::HalfUp, language)
    )
}

pub(crate) fn rounded(
    value: f64,
    minimum: usize,
    maximum: usize,
    rounding: Rounding,
) -> Option<Decimal> {
    let mut value = Decimal::try_from_str(&value.to_string()).ok()?;
    let maximum = i16::try_from(maximum).unwrap_or(i16::MAX);
    let minimum = i16::try_from(minimum).unwrap_or(i16::MAX).min(maximum);
    let mode = match rounding {
        Rounding::HalfUp => UnsignedRoundingMode::HalfExpand,
        Rounding::HalfEven => UnsignedRoundingMode::HalfEven,
    };
    value.round_with_mode(-maximum, SignedRoundingMode::Unsigned(mode));
    value.trim_end();
    value.pad_end(-minimum);
    Some(value)
}

pub(crate) fn format(value: &Decimal, language: Language) -> String {
    DecimalFormatter::try_new(language.locale().into(), DecimalFormatterOptions::default())
        .map_or_else(
            |_| value.to_string(),
            |formatter| formatter.format(value).to_string(),
        )
}

pub(crate) fn special(value: f64) -> &'static str {
    if value.is_nan() {
        "NaN"
    } else if value.is_sign_negative() {
        "-∞"
    } else {
        "∞"
    }
}

pub(crate) fn plural(value: &Decimal, language: Language) -> &'static str {
    // The existing English count texts use the singular for positive one only.
    if language == Language::En && value.sign == fixed_decimal::Sign::Negative {
        return "other";
    }
    let category = PluralRules::try_new_cardinal(language.locale().into())
        .map_or(PluralCategory::Other, |rules| rules.category_for(value));
    match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}
