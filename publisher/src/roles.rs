//! The agreed roles of a feed and the role label.
//!
//! musicindex ADR 0081 R-CURATOR-1 gives the sequence of the known roles.
//! ADR 0158 R-AGREED-2 gives the label and dot for agreed roles.

use musicindex_language::{Language, Message};
use std::collections::HashSet;

use crate::row_text::RowDot;

/// One known role, in the sequence of musicindex ADR 0081 R-CURATOR-1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KnownRole {
    /// `artist`.
    Artist,
    /// `label`.
    Label,
    /// `hosting`. Its screen word is "Publisher".
    Hosting,
    /// `curator`.
    Curator,
    /// `producer`.
    Producer,
    /// `host`.
    Host,
    /// `author`.
    Author,
    /// `network`.
    Network,
    /// `sponsor`.
    Sponsor,
}

impl KnownRole {
    /// Each known role, in the sequence of musicindex ADR 0081 R-CURATOR-1.
    pub const ALL: [Self; 9] = [
        Self::Artist,
        Self::Label,
        Self::Hosting,
        Self::Curator,
        Self::Producer,
        Self::Host,
        Self::Author,
        Self::Network,
        Self::Sponsor,
    ];

    /// The role word of the feed, in lowercase.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Artist => "artist",
            Self::Label => "label",
            Self::Hosting => "hosting",
            Self::Curator => "curator",
            Self::Producer => "producer",
            Self::Host => "host",
            Self::Author => "author",
            Self::Network => "network",
            Self::Sponsor => "sponsor",
        }
    }

    /// The screen word of the role (musicindex ADR 0102 R-WORD-4 item 2). The
    /// role `hosting` has the word "Publisher".
    #[must_use]
    pub fn screen_word(self, language: Language) -> String {
        let message = match self {
            Self::Artist => Message::RoleArtist,
            Self::Label => Message::RoleLabel,
            Self::Hosting => Message::RoleHosting,
            Self::Curator => Message::RoleCurator,
            Self::Producer => Message::RoleProducer,
            Self::Host => Message::RoleHost,
            Self::Author => Message::RoleAuthor,
            Self::Network => Message::RoleNetwork,
            Self::Sponsor => Message::RoleSponsor,
        };
        language.text(message, &[])
    }

    /// The known role of one word. The match ignores capitals. A different word
    /// gives `None`.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        let word = word.to_lowercase();
        Self::ALL.into_iter().find(|role| role.word() == word)
    }
}

/// Gives the known roles in the sequence of [`KnownRole::ALL`], without duplicates.
/// Each agreed value is one role token (musicindex ADR 0158 R-AGREED-1).
#[must_use]
pub fn known_roles<S: AsRef<str>>(values: &[S]) -> Vec<KnownRole> {
    let given: Vec<KnownRole> = values
        .iter()
        .filter_map(|value| agreed_role_token(value.as_ref()))
        .filter_map(|word| KnownRole::from_word(&word))
        .collect();
    KnownRole::ALL
        .into_iter()
        .filter(|role| given.contains(role))
        .collect()
}

/// Gives the roles of a raw `rel` value (Stophammer ADR 0049 §6).
///
/// A comma divides a comma list into roles. White space divides a value without commas into roles.
/// Each role has one space between words. The list keeps the letter case and the sequence of the feed.
/// The list omits empty roles. It keeps the first of two or more roles with the same spelling and letter case.
#[must_use]
pub fn rel_roles(value: &str) -> Vec<String> {
    let mut roles: Vec<String> = if value.contains(',') {
        value
            .split(',')
            .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect()
    } else {
        value.split_whitespace().map(str::to_owned).collect()
    };
    let mut seen = HashSet::new();
    roles.retain(|role| !role.is_empty() && seen.insert(role.clone()));
    roles
}

/// Gives the sorted roles of a raw `rel` value in lowercase and without duplicates.
#[must_use]
pub fn rel_set(value: &str) -> Vec<String> {
    let mut words: Vec<String> = rel_roles(value)
        .into_iter()
        .map(|role| role.to_lowercase())
        .collect();
    words.sort();
    words.dedup();
    words
}

/// Splits a normalized role value at commas.
/// The node normalizes the input (Stophammer ADR 0049 §6).
/// Use [`rel_set`] for a raw `rel` value from a feed.
#[must_use]
pub fn normalized_role_values(value: &str) -> Vec<String> {
    value.split(',').filter_map(agreed_role_token).collect()
}

/// The role label of a feed and the color of its dot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleLabel {
    /// The screen words of the roles, joined with " · ".
    /// A feed with no role has the word "Feed".
    pub text: String,
    /// The first known role, if the label has one.
    pub role: Option<KnownRole>,
    /// The color of the dot.
    pub dot: RowDot,
}

/// The word of a feed with no role (musicindex ADR 0102 R-WORD-3 item 4).
#[must_use]
pub fn feed_word(language: Language) -> String {
    language.text(Message::RowFeed, &[])
}

/// Gives the role label of a set of known roles. The label lists each role in
/// the sequence of [`KnownRole::ALL`].
#[must_use]
pub fn role_label(roles: &[KnownRole], language: Language) -> RoleLabel {
    agreed_role_label(roles, &[], language)
}

/// Gives the known and other roles from agreed role tokens.
pub(crate) fn agreed_roles<S: AsRef<str>>(values: &[S]) -> (Vec<KnownRole>, Vec<String>) {
    split_words(
        values
            .iter()
            .filter_map(|value| agreed_role_token(value.as_ref())),
    )
}

/// Removes leading and trailing white space and changes the role token to lowercase.
/// An empty role token gives `None`.
pub(crate) fn agreed_role_token(value: &str) -> Option<String> {
    let token = value.trim();
    (!token.is_empty()).then(|| token.to_lowercase())
}

/// Divides agreed words into the known roles and the other roles.
fn split_words(words: impl Iterator<Item = String>) -> (Vec<KnownRole>, Vec<String>) {
    let mut known = Vec::new();
    let mut other = Vec::new();
    for word in words {
        if let Some(role) = KnownRole::from_word(&word) {
            known.push(role);
        } else {
            other.push(word);
        }
    }
    known.sort_unstable();
    known.dedup();
    other.sort_unstable();
    other.dedup();
    (known, other)
}

/// Gives the label and dot from a list of agreed role tokens
/// (musicindex ADR 0158 R-AGREED-1 and R-AGREED-2).
#[must_use]
pub fn agreed_values_label<S: AsRef<str>>(values: &[S], language: Language) -> RoleLabel {
    let (known, other) = agreed_roles(values);
    agreed_role_label(&known, &other, language)
}

/// Gives the label from known roles and the sorted other roles.
pub(crate) fn agreed_role_label(
    roles: &[KnownRole],
    other_roles: &[String],
    language: Language,
) -> RoleLabel {
    let ordered = KnownRole::ALL
        .into_iter()
        .filter(|role| roles.contains(role));
    let role = ordered.clone().next();
    let words: Vec<_> = ordered
        .map(|role| role.screen_word(language))
        .chain(other_roles.iter().map(|word| {
            let mut chars = word.chars();
            let first = chars
                .next()
                .expect("An agreed word has at least one character.");
            format!("{}{}", first.to_uppercase(), chars.as_str())
        }))
        .collect();
    let (text, dot) = if words.is_empty() {
        (feed_word(language), RowDot::Feed)
    } else {
        (
            words.join(" · "),
            role.map_or(RowDot::Neutral, RowDot::Role),
        )
    };
    RoleLabel { text, role, dot }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rel_set_reads_a_comma_list_and_a_space_list() {
        assert_eq!(rel_set("Label  artist"), ["artist", "label"]);
        assert_eq!(
            rel_set("record  label, artist,"),
            ["artist", "record label"]
        );
        assert_eq!(rel_set("  "), [] as [std::string::String; 0]);
    }

    #[test]
    fn normalized_role_values_split_only_at_commas() {
        assert_eq!(normalized_role_values("record label"), ["record label"]);
        assert_eq!(
            normalized_role_values("label, record label"),
            ["label", "record label"]
        );
        assert_eq!(normalized_role_values(""), [] as [String; 0]);
    }

    #[test]
    fn agreed_words_are_not_divided_again() {
        let label = agreed_values_label(&[" Record label ", "Zine", "", "  "], Language::En);
        assert_eq!(label.text, "Record label · Zine");
        assert_eq!(label.role, None);
        assert_eq!(label.dot, RowDot::Neutral);
    }

    #[test]
    fn known_roles_ignore_capitals_and_other_words() {
        assert_eq!(
            known_roles(&["Label", "band", "artist", "label"]),
            [KnownRole::Artist, KnownRole::Label]
        );
        assert_eq!(
            known_roles(&[" curator ", "Artist label", " "]),
            [KnownRole::Curator]
        );
    }
}
