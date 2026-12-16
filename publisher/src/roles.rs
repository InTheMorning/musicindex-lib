//! The known roles of a feed and the role label.
//!
//! musicindex ADR 0081 R-CURATOR-1 gives the sequence of the known roles. ADR 0097
//! R-ROLE-3 and R-ROLE-4 say that a word that is not a known role is not a role.
//! ADR 0102 R-WORD-3, R-WORD-4 and R-WORD-7 give the words of the label.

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
    pub const fn screen_word(self) -> &'static str {
        match self {
            Self::Artist => "Artist",
            Self::Label => "Label",
            Self::Hosting => "Publisher",
            Self::Curator => "Curator",
            Self::Producer => "Producer",
            Self::Host => "Host",
            Self::Author => "Author",
            Self::Network => "Network",
            Self::Sponsor => "Sponsor",
        }
    }

    /// The known role of one word. The match ignores capitals. A different word
    /// gives `None`.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        let word = word.to_lowercase();
        Self::ALL.into_iter().find(|role| role.word() == word)
    }
}

/// The known roles of a list of role values, in the sequence of
/// [`KnownRole::ALL`], with no role two times. The function reads each value
/// with [`rel_set`], so a value can hold more than one word. It ignores each
/// word that is not a known role (musicindex ADR 0097 R-ROLE-3 and R-ROLE-6).
#[must_use]
pub fn known_roles<S: AsRef<str>>(values: &[S]) -> Vec<KnownRole> {
    let given: Vec<KnownRole> = values
        .iter()
        .flat_map(|value| rel_set(value.as_ref()))
        .filter_map(|word| KnownRole::from_word(&word))
        .collect();
    KnownRole::ALL
        .into_iter()
        .filter(|role| given.contains(role))
        .collect()
}

/// The set of words of one `rel` value (Stophammer ADR 0049 §6).
///
/// A value with a comma is a list separated by commas, and each part keeps one
/// space between its words. Each other value is a list separated by white space.
/// The words are in lowercase, sorted, and each word comes one time.
#[must_use]
pub fn rel_set(value: &str) -> Vec<String> {
    let parts: Vec<String> = if value.contains(',') {
        value
            .split(',')
            .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect()
    } else {
        value.split_whitespace().map(str::to_owned).collect()
    };
    let mut words: Vec<String> = parts
        .into_iter()
        .map(|part| part.to_lowercase())
        .filter(|part| !part.is_empty())
        .collect();
    words.sort();
    words.dedup();
    words
}

/// The role label of a feed and the role of its dot (musicindex ADR 0102
/// R-WORD-3 and R-WORD-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleLabel {
    /// The screen words of the known roles, joined with " · ", for example
    /// "Artist · Label". A feed with no known role has the word "Feed".
    pub text: String,
    /// The first known role, which gives the color of the dot. `None` is a feed
    /// with no known role. Its dot is a ring (ADR 0102 R-WORD-3 item 4).
    pub role: Option<KnownRole>,
}

/// The word of a feed with no known role (musicindex ADR 0102 R-WORD-3 item 4).
pub const FEED_WORD: &str = "Feed";

/// Gives the role label of a set of known roles. The label lists each role in
/// the sequence of [`KnownRole::ALL`].
#[must_use]
pub fn role_label(roles: &[KnownRole]) -> RoleLabel {
    let ordered: Vec<KnownRole> = KnownRole::ALL
        .into_iter()
        .filter(|role| roles.contains(role))
        .collect();
    match ordered.first() {
        Some(&first) => RoleLabel {
            text: ordered
                .iter()
                .map(|role| role.screen_word())
                .collect::<Vec<_>>()
                .join(" · "),
            role: Some(first),
        },
        None => RoleLabel {
            text: FEED_WORD.to_owned(),
            role: None,
        },
    }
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
    fn known_roles_ignore_capitals_and_other_words() {
        assert_eq!(
            known_roles(&["Label", "band", "artist", "label"]),
            [KnownRole::Artist, KnownRole::Label]
        );
        assert_eq!(
            known_roles(&[" curator ", "artist,label"]),
            [KnownRole::Artist, KnownRole::Label, KnownRole::Curator]
        );
    }
}
