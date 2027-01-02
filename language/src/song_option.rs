//! Text for the song part and payment recipients (musicindex ADR 0114 and ADR 0162).

use crate::{Language, Message, Rounding, Value, number::decimal};

/// Formats the song part and fee recipients in the selected language.
///
/// Give the fee recipient names in recipient sequence.
/// The text has the names for one or two fees and the count for three or more fees.
#[must_use]
pub fn values_text(song_part: f64, fee_names: &[&str], language: Language) -> String {
    // This limit keeps all digits of the shortest decimal text of an f64.
    let percent = decimal(song_part, 0, usize::MAX, Rounding::HalfUp, language);
    let count = i64::try_from(fee_names.len()).unwrap_or(i64::MAX);
    language.text(
        Message::SongOptionValues,
        &[
            ("percent", Value::Text(&percent)),
            ("count", Value::Count(count)),
            (
                "first",
                Value::Text(fee_names.first().copied().unwrap_or("")),
            ),
            (
                "second",
                Value::Text(fee_names.get(1).copied().unwrap_or("")),
            ),
        ],
    )
}

/// Give the text for the recipients of a spoken chapter.
///
/// Give the names in recipient sequence. An empty list gives empty text.
/// For four or more recipients, the text gives two names and the count of the other recipients.
#[must_use]
pub fn pays_text(names: &[&str], language: Language) -> String {
    let Some(first) = names.first() else {
        return String::new();
    };
    let count = i64::try_from(names.len()).unwrap_or(i64::MAX);
    language.text(
        Message::SongResultPays,
        &[
            ("count", Value::Count(count)),
            ("first", Value::Text(first)),
            ("second", Value::Text(names.get(1).copied().unwrap_or(""))),
            ("third", Value::Text(names.get(2).copied().unwrap_or(""))),
            ("more", Value::Count((count - 2).max(0))),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_the_text_by_exact_fee_count() {
        let names = ["Host", "Producer", "Editor"];
        for (fees, english, french) in [
            (
                &names[..0],
                "Song part 90\u{a0}%, no fee",
                "Part du morceau : 90\u{a0}%, sans frais",
            ),
            (
                &names[..1],
                "Song part 90\u{a0}%, Host is a fee",
                "Part du morceau : 90\u{a0}%, Host en frais",
            ),
            (
                &names[..2],
                "Song part 90\u{a0}%, Host and Producer are fees",
                "Part du morceau : 90\u{a0}%, Host et Producer en frais",
            ),
            (
                &names[..],
                "Song part 90\u{a0}%, 3 recipients are fees",
                "Part du morceau : 90\u{a0}%, 3 destinataires en frais",
            ),
            (
                &["Host"; 21][..],
                "Song part 90\u{a0}%, 21 recipients are fees",
                "Part du morceau : 90\u{a0}%, 21 destinataires en frais",
            ),
        ] {
            assert_eq!(values_text(90.0, fees, Language::En), english);
            assert_eq!(values_text(90.0, fees, Language::Fr), french);
            assert_eq!(values_text(90.0, fees, Language::FrCa), french);
        }
    }

    #[test]
    fn keeps_the_fraction_digits() {
        for (song_part, english, french) in [
            (33.33, "33.33", "33,33"),
            (100.0, "100", "100"),
            (0.5, "0.5", "0,5"),
            (0.0, "0", "0"),
            (
                0.000_012_345_678_901_234,
                "0.000012345678901234",
                "0,000012345678901234",
            ),
        ] {
            assert_eq!(
                values_text(song_part, &[], Language::En),
                format!("Song part {english}\u{a0}%, no fee")
            );
            for language in [Language::Fr, Language::FrCa] {
                assert_eq!(
                    values_text(song_part, &[], language),
                    format!("Part du morceau : {french}\u{a0}%, sans frais")
                );
            }
        }
    }

    #[test]
    fn keeps_the_fee_name_verbatim() {
        let fees = ["Host { $x }"];
        assert_eq!(
            values_text(90.0, &fees, Language::En),
            "Song part 90\u{a0}%, Host { $x } is a fee"
        );
        for language in [Language::Fr, Language::FrCa] {
            assert_eq!(
                values_text(90.0, &fees, language),
                "Part du morceau : 90\u{a0}%, Host { $x } en frais"
            );
        }
    }

    #[test]
    fn selects_the_text_by_exact_recipient_count() {
        let names = ["A", "B", "C", "D"];
        let mut many = ["C"; 23];
        many[..2].copy_from_slice(&names[..2]);
        for (recipients, english, french) in [
            (&names[..0], "", ""),
            (&names[..1], "Pays A", "Paie A"),
            (&names[..2], "Pays A and B", "Paie A et B"),
            (&names[..3], "Pays A, B and C", "Paie A, B et C"),
            (&names[..], "Pays A, B and 2 more", "Paie A, B et 2 autres"),
            (&many[..], "Pays A, B and 21 more", "Paie A, B et 21 autres"),
            (&["{ $x }"][..], "Pays { $x }", "Paie { $x }"),
        ] {
            assert_eq!(pays_text(recipients, Language::En), english);
            assert_eq!(pays_text(recipients, Language::Fr), french);
            assert_eq!(pays_text(recipients, Language::FrCa), french);
        }
    }
}
