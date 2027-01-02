//! The name match of a release artist and a publisher feed.
//!
//! musicindex ADR 0067 items 79 and 80 own the rule. A confirmed release artist
//! has the name of the feed when it is the title of the feed or its own
//! `itunes:author`. The match ignores capitals, diacritics and punctuation.
//! The match treats "&" as "and".
//! A credit that holds the name as full words also matches.

use std::sync::LazyLock;

use musicindex_search::name_order::fold_marks;
use regex::Regex;

#[doc(inline)]
pub use crate::placeholder::is_placeholder_text;

/// A run of characters that are not a letter or a number. It is the same class
/// as `[^\p{L}\p{N}]+` of the website.
static NOT_LETTER_OR_NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[^\p{L}\p{N}]+").expect("the pattern of a name separator is valid")
});

/// Normalizes a name for a match
///
/// The function applies [`fold_marks`] and changes each "&" to " and ".
/// It changes each group of characters other than letters or numbers to one space.
/// It removes spaces at the start and end.
#[must_use]
pub fn norm_name(name: &str) -> String {
    let folded = fold_marks(name).replace('&', " and ");
    NOT_LETTER_OR_NUMBER
        .replace_all(&folded, " ")
        .trim()
        .to_owned()
}

/// The source word of a release artist that the feed did not give. Such a name
/// is not a name of the feed.
pub const PLACEHOLDER_SOURCE: &str = "placeholder";

/// Gives the names of a publisher feed in match form: its title, and its own
/// `itunes:author` when its source is not [`PLACEHOLDER_SOURCE`]. The list has
/// no empty name.
#[must_use]
pub fn publisher_names(
    title: &str,
    release_artist: Option<&str>,
    release_artist_source: Option<&str>,
) -> Vec<String> {
    let mut names = vec![norm_name(title)];
    if let Some(artist) = release_artist.filter(|artist| !artist.is_empty())
        && release_artist_source != Some(PLACEHOLDER_SOURCE)
    {
        names.push(norm_name(artist));
    }
    names.retain(|name| !name.is_empty());
    names
}

/// How a credit matches the names of a feed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreditMatch {
    /// The credit is one of the names.
    Same,
    /// The credit holds one of the names as full words, for example
    /// "Shinobi Kush & Kiza G" for the name "Kiza G".
    With,
}

/// Gives how a credit matches the names that [`publisher_names`] gives. `None`
/// is no match. An empty credit does not match.
#[must_use]
pub fn credit_match(credit: &str, names: &[String]) -> Option<CreditMatch> {
    let credit = norm_name(credit);
    if credit.is_empty() {
        return None;
    }
    if names.contains(&credit) {
        return Some(CreditMatch::Same);
    }
    let padded = format!(" {credit} ");
    names
        .iter()
        .any(|name| padded.contains(&format!(" {name} ")))
        .then_some(CreditMatch::With)
}
