//! Text helpers that give the results of the Swift text functions of the Rainbrook source.

use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

/// True for a character that Swift `Character.isNewline` accepts.
fn is_newline(c: char) -> bool {
    matches!(
        c,
        '\n' | '\u{B}' | '\u{C}' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// True for a character of the Foundation set `.whitespacesAndNewlines`.
///
/// That set is the Unicode `White_Space` set and U+200B ZERO WIDTH SPACE.
pub(crate) fn is_whitespace(c: char) -> bool {
    c.is_whitespace() || c == '\u{200B}'
}

/// Swift `trimmingCharacters(in: .whitespacesAndNewlines)`.
pub(crate) fn trim(text: &str) -> &str {
    text.trim_matches(is_whitespace)
}

/// True when Swift `==` gives true: the two texts are canonically equivalent.
pub(crate) fn canonical_eq(a: &str, b: &str) -> bool {
    a.nfc().eq(b.nfc())
}

/// The lines of a playlist with no white space at the two ends, and with no empty line.
///
/// Swift reads CR LF as one newline, and this function gives the same lines. `trim` removes
/// the same characters as `.whitespaces` here, because the split removes each newline character.
pub(crate) fn playlist_lines(text: &str) -> Vec<&str> {
    text.split(is_newline)
        .map(trim)
        .filter(|line| !line.is_empty())
        .collect()
}

/// Trims, changes each run of white space to one space, applies Unicode NFC and lowercases.
///
/// Swift `lowercased()` maps each scalar alone, so this function maps each character alone. The
/// lowercase text can be outside NFC, so the function applies NFC again. Then two results are
/// equal bytes when Swift `==` gives true for them.
pub(crate) fn normalize(text: &str) -> String {
    let collapsed = text
        .split(is_whitespace)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    collapsed.nfc().flat_map(char::to_lowercase).nfc().collect()
}

/// The count of Swift characters (extended grapheme clusters).
pub(crate) fn character_count(text: &str) -> usize {
    text.graphemes(true).count()
}

/// Swift `hasPrefix`: true when the first characters of `text` are the characters of `prefix`.
pub(crate) fn has_character_prefix(text: &str, prefix: &str) -> bool {
    let mut characters = text.graphemes(true);
    prefix
        .graphemes(true)
        .all(|character| characters.next() == Some(character))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_compares_whole_characters() {
        assert!(has_character_prefix("abc", "ab"));
        assert!(has_character_prefix("abc", ""));
        assert!(!has_character_prefix("e\u{301}x", "e"));
        assert!(!has_character_prefix("ab", "abc"));
    }

    #[test]
    fn white_space_includes_zero_width_space() {
        assert_eq!(trim("\u{200B} a \u{200B}"), "a");
        assert_eq!(normalize("A\u{200B}B"), "a b");
    }

    #[test]
    fn normalize_gives_equal_bytes_for_equivalent_texts() {
        assert_eq!(normalize("H\u{331} - X"), normalize("\u{1E96} - X"));
        assert!(canonical_eq("\u{E9}", "e\u{301}"));
    }

    #[test]
    fn playlist_lines_remove_cr_and_empty_lines() {
        assert_eq!(playlist_lines("#EXTM3U\r\n\r\n a \n"), ["#EXTM3U", "a"]);
    }
}
