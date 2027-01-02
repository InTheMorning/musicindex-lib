const ENTITIES: &[&str] = &[
    "&hellip;", "&mldr;", "&#8230;", "&#x2026;", "&nbsp;", "&#160;", "&#xa0;", "&#x00a0;",
];
const MARKUP: &[&str] = &[
    "<p>", "</p>", "<br>", "<br/>", "<br />", "<div>", "</div>", "<span>", "</span>",
];

/// Tests if a text is a placeholder
///
/// Empty text and text that contains only whitespace are placeholders.
/// For other text, the scan skips whitespace and selected Unicode format characters.
/// It accepts only periods, ellipses, and selected HTML entities and tags.
/// It requires three periods or more, or one ellipsis, entity, or tag.
/// The scan treats ASCII uppercase and lowercase letters as equal in entities and tags.
///
/// # Examples
///
/// ```
/// use musicindex_publisher::names::is_placeholder_text;
///
/// assert!(is_placeholder_text("<p>…</p>"));
/// assert!(!is_placeholder_text("A..."));
/// ```
#[must_use]
pub fn is_placeholder_text(text: &str) -> bool {
    let mut rest = text.trim();
    if rest.is_empty() {
        return true;
    }

    let mut periods = 0_usize;
    let mut saw_placeholder = false;
    while let Some(ch) = rest.chars().next() {
        match ch {
            '.' => periods += 1,
            '…' => saw_placeholder = true,
            '&' | '<' => {
                let tokens = if ch == '&' { ENTITIES } else { MARKUP };
                let Some(token) = tokens.iter().find(|token| {
                    rest.as_bytes()
                        .get(..token.len())
                        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(token.as_bytes()))
                }) else {
                    return false;
                };
                saw_placeholder = true;
                rest = &rest[token.len()..];
                continue;
            }
            '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}' => {}
            ch if ch.is_whitespace() => {}
            _ => return false,
        }
        rest = &rest[ch.len_utf8()..];
    }
    saw_placeholder || periods >= 3
}
