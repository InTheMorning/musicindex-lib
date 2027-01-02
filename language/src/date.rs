//! Short dates in the selected language (musicindex ADR 0163).

use crate::{Language, Message, Value};

const MONTHS: [(&str, u8); 12] = [
    ("jan", 31),
    ("feb", 28),
    ("mar", 31),
    ("apr", 30),
    ("may", 31),
    ("jun", 30),
    ("jul", 31),
    ("aug", 31),
    ("sep", 30),
    ("oct", 31),
    ("nov", 30),
    ("dec", 31),
];

/// Formats a short date from an ASCII `YYYY-MM-DD` date
///
/// The function gives `None` if the format or the Gregorian date is invalid.
///
/// # Examples
/// ```
/// use musicindex_language::{Language, date::short_date};
/// assert_eq!(
///     short_date("2026-12-04", Language::En).as_deref(),
///     Some("Dec\u{a0}4,\u{a0}2026")
/// );
/// ```
#[must_use]
pub fn short_date(date: &str, language: Language) -> Option<String> {
    let (year, rest) = date.split_once('-')?;
    let (month, day) = rest.split_once('-')?;
    for (part, width) in [(year, 4), (month, 2), (day, 2)] {
        if part.len() != width || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
    }

    let year: u16 = year.parse().ok()?;
    let month: usize = month.parse().ok()?;
    let day: u8 = day.parse().ok()?;
    let &(month_key, mut last_day) = MONTHS.get(month.checked_sub(1)?)?;
    if month == 2
        && year.is_multiple_of(4)
        && (!year.is_multiple_of(100) || year.is_multiple_of(400))
    {
        last_day = 29;
    }
    if !(1..=last_day).contains(&day) {
        return None;
    }

    Some(language.text(
        Message::DateShort,
        &[
            ("day", Value::Text(&day.to_string())),
            ("month", Value::Text(month_key)),
            ("year", Value::Text(&year.to_string())),
        ],
    ))
}

#[cfg(test)]
mod tests {
    use super::short_date;
    use crate::Language;

    #[test]
    fn formats_each_month() {
        for (index, (english, french)) in [
            ("Jan", "janv."),
            ("Feb", "févr."),
            ("Mar", "mars"),
            ("Apr", "avr."),
            ("May", "mai"),
            ("Jun", "juin"),
            ("Jul", "juil."),
            ("Aug", "août"),
            ("Sep", "sept."),
            ("Oct", "oct."),
            ("Nov", "nov."),
            ("Dec", "déc."),
        ]
        .into_iter()
        .enumerate()
        {
            let date = format!("2026-{:02}-04", index + 1);
            assert_eq!(
                short_date(&date, Language::En),
                Some(format!("{english}\u{a0}4,\u{a0}2026"))
            );
            for language in [Language::Fr, Language::FrCa] {
                assert_eq!(
                    short_date(&date, language),
                    Some(format!("4\u{a0}{french}\u{a0}2026"))
                );
            }
        }
    }

    #[test]
    fn accepts_leap_days_and_removes_leading_zeros() {
        for (date, expected) in [
            ("2028-02-29", "Feb\u{a0}29,\u{a0}2028"),
            ("2000-02-29", "Feb\u{a0}29,\u{a0}2000"),
            ("0001-01-01", "Jan\u{a0}1,\u{a0}1"),
        ] {
            assert_eq!(short_date(date, Language::En).as_deref(), Some(expected));
        }
    }

    #[test]
    fn rejects_invalid_dates() {
        for date in [
            "2026-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-13-01",
            "2026-00-01",
            "2026-01-00",
            "2026-4-1",
            "",
            "2026-０4-01",
            "2026-あ-01",
            "+026-04-01",
        ] {
            assert_eq!(short_date(date, Language::En), None, "{date:?}");
        }
    }
}
