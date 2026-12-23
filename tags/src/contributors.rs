//! The text of `TXXX:Podcast Contributors`.

use crate::{BadInvolvedPerson, InvolvedPersonCause};

/// Gives the contributors frame value from (role, name) pairs
///
/// The function trims each role and name and escapes separator characters.
///
/// # Examples
///
/// ```
/// use musicindex_tags::contributors_value;
/// assert_eq!(contributors_value([("vocals", "AC / DC")]).unwrap(), r"vocals: AC \/ DC");
/// ```
///
/// # Errors
///
/// Gives [`BadInvolvedPerson`] if a role or name is empty after the trim.
/// Also gives an error if the value does not read back as the same pairs.
pub fn contributors_value<'a, I>(pairs: I) -> Result<String, BadInvolvedPerson>
where
    I: IntoIterator<Item = (&'a str, &'a str)>,
{
    let pairs: Vec<_> = pairs
        .into_iter()
        .map(|(role, name)| (role.trim(), name.trim()))
        .collect();
    let bad = |index, cause| {
        let (role, name): (&str, &str) = pairs[index];
        BadInvolvedPerson {
            index,
            role: role.to_owned(),
            name: name.to_owned(),
            cause,
        }
    };
    for (index, (role, name)) in pairs.iter().enumerate() {
        if role.is_empty() {
            return Err(bad(index, InvolvedPersonCause::EmptyRole));
        }
        if name.is_empty() {
            return Err(bad(index, InvolvedPersonCause::EmptyName));
        }
    }
    let value = pairs
        .iter()
        .map(|(role, name)| format!("{}: {}", escape(role, true), escape(name, false)))
        .collect::<Vec<_>>()
        .join(" / ");
    let read_back = parse_contributors(&value);
    if let Some(index) = pairs.iter().enumerate().find_map(|(index, &(role, name))| {
        (read_back.get(index).map(|(r, n)| (r.as_str(), n.as_str())) != Some((role, name)))
            .then_some(index)
    }) {
        return Err(bad(index, InvolvedPersonCause::NoSameReadBack));
    }
    if read_back.len() != pairs.len() {
        return Err(bad(pairs.len() - 1, InvolvedPersonCause::NoSameReadBack));
    }
    Ok(value)
}

fn escape(value: &str, role: bool) -> String {
    let mut result = String::new();
    let mut previous = None;
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        let next = chars.peek().copied();
        if ch == '\\'
            || (ch == '/' && previous.is_none_or(|c| c == ' ') && next.is_none_or(|c| c == ' '))
            || (role && ch == ':' && next == Some(' '))
        {
            result.push('\\');
        }
        result.push(ch);
        previous = Some(ch);
    }
    result
}

/// Reads (role, name) pairs from a contributors frame value
///
/// A part with no role continues the preceding name. A part before the first pair is ignored.
///
/// # Examples
///
/// ```
/// use musicindex_tags::parse_contributors;
/// assert_eq!(parse_contributors("vocals: AC / DC"), [("vocals".into(), "AC / DC".into())]);
/// ```
#[must_use]
pub fn parse_contributors(value: &str) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for part in value.split(" / ") {
        let separator = part.match_indices(": ").find_map(|(index, _)| {
            let backslashes = part[..index]
                .bytes()
                .rev()
                .take_while(|&b| b == b'\\')
                .count();
            (backslashes % 2 == 0).then_some(index)
        });
        if let Some(index) = separator {
            pairs.push((unescape(part[..index].trim()), unescape(&part[index + 2..])));
        } else if let Some((_, name)) = pairs.last_mut() {
            name.push_str(" / ");
            name.push_str(&unescape(part));
        }
    }
    // The trim comes last, so a continued name keeps its inner spaces.
    for (_, name) in &mut pairs {
        *name = name.trim().to_owned();
    }
    pairs
}

fn unescape(value: &str) -> String {
    let mut result = String::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\'
            && chars
                .peek()
                .is_some_and(|next| matches!(next, '\\' | '/' | ':'))
        {
            result.push(chars.next().unwrap_or_default());
        } else {
            result.push(ch);
        }
    }
    result
}
