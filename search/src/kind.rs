//! The kind of a release (musicindex ADR 0020 R-WORD-1, ADR 0049 R-QUERY-6).
//!
//! The source is `src/view_models/release_kind.rs` of HitIt. A release is an
//! Album, an EP or a Single. The stated value from the feed wins when it names
//! one of the three. Without a stated value, the track count decides.
//!
//! [`ReleaseKind::track_counts`] is the one place of the count rule. The label
//! and the Index request both read it, so a change there changes both. A test
//! in this file fails when the label and the request do not agree.

use crate::query::KindValue;
use musicindex_language::{Language, Message};

/// The value of `kind` that finds a feed with no stated kind (Stophammer ADR 0085
/// section 6).
const UNSTATED_KIND: &str = "unknown";

/// The track counts of an inferred kind. Each limit is inclusive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TrackCounts {
    /// The lowest track count.
    min: usize,
    /// The highest track count. `None` gives no limit.
    max: Option<usize>,
}

impl TrackCounts {
    /// `true` when `count` is in the range.
    fn contains(self, count: usize) -> bool {
        count >= self.min && self.max.is_none_or(|max| count <= max)
    }

    /// The range from the lowest limit of the two ranges to their highest limit.
    fn joined(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.zip(other.max).map(|(a, b)| a.max(b)),
        }
    }
}

/// The kind of a release (HitIt ADR 0084 Decision 5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseKind {
    Album,
    Ep,
    Single,
}

impl ReleaseKind {
    /// Resolves the kind of a release (HitIt ADR 0084 Decision 5).
    ///
    /// `stated` is the free-text value that the feed states for its
    /// release kind, after trim, read without case. It wins when it names
    /// "album", "ep" or "single". Each other value, for example
    /// "unknown", counts as not stated.
    ///
    /// Without a stated value, [`ReleaseKind::track_counts`] decides. A count
    /// that no kind holds, such as zero, gives an Album.
    #[must_use]
    pub fn resolve(stated: Option<&str>, track_count: usize) -> Self {
        if let Some(kind) = stated.map(str::trim).and_then(Self::from_stated_value) {
            return kind;
        }
        [Self::Single, Self::Ep, Self::Album]
            .into_iter()
            .find(|kind| {
                kind.track_counts()
                    .is_some_and(|counts| counts.contains(track_count))
            })
            .unwrap_or(Self::Album)
    }

    /// The count rule: the track counts that give this kind when the feed
    /// states no kind (musicindex ADR 0049 R-QUERY-6). `None` means that no count
    /// gives this kind, so `kind:` sends no Index request for it. A test of EP
    /// settings changes this function only.
    const fn track_counts(self) -> Option<TrackCounts> {
        match self {
            Self::Album => Some(TrackCounts { min: 2, max: None }),
            Self::Ep => None,
            Self::Single => Some(TrackCounts {
                min: 1,
                max: Some(1),
            }),
        }
    }

    /// Reads a stated release-kind value, read without case. Returns
    /// `None` for a value that names none of the three kinds.
    fn from_stated_value(value: &str) -> Option<Self> {
        if value.eq_ignore_ascii_case("album") {
            Some(Self::Album)
        } else if value.eq_ignore_ascii_case("ep") {
            Some(Self::Ep)
        } else if value.eq_ignore_ascii_case("single") {
            Some(Self::Single)
        } else {
            None
        }
    }

    /// The release kind of one `kind:` value of the search query (HitIt ADR 0087
    /// Decision 2). The map is in this file, because the kind rule stays in one
    /// place (musicindex ADR 0049 R-QUERY-6). `None` for `playlist`, because a
    /// playlist feed is not a release kind (musicindex ADR 0118 R-QUERY-22).
    #[must_use]
    pub const fn from_query_kind(kind: KindValue) -> Option<Self> {
        match kind {
            KindValue::Album => Some(Self::Album),
            KindValue::Ep => Some(Self::Ep),
            KindValue::Single => Some(Self::Single),
            KindValue::Playlist => None,
        }
    }

    /// Gets the release type from the stated value or the track count
    #[must_use]
    pub fn resolve_with_count(stated: Option<&str>, track_count: Option<i64>) -> Option<Self> {
        stated
            .map(str::trim)
            .and_then(Self::from_stated_value)
            .or_else(|| {
                track_count.map(|count| Self::resolve(None, usize::try_from(count).unwrap_or(0)))
            })
    }

    /// The visible label: "Album", "EP" or "Single".
    #[must_use]
    pub fn label(self, language: Language) -> String {
        let message = match self {
            Self::Album => Message::KindAlbum,
            Self::Ep => Message::KindEp,
            Self::Single => Message::KindSingle,
        };
        language.text(message, &[])
    }

    /// The noun for an action label: "album", "EP" or "single".
    #[must_use]
    pub const fn noun(self) -> &'static str {
        match self {
            Self::Album => "album",
            Self::Ep => "EP",
            Self::Single => "single",
        }
    }

    /// `true` for a Single (HitIt ADR 0085 Decision 3).
    #[must_use]
    pub const fn is_single(self) -> bool {
        matches!(self, Self::Single)
    }
}

/// The Index parameters of the `kind:` values `kinds` (musicindex ADR 0049
/// R-QUERY-6). `None` means that the values send no Index request. `playlist`
/// gives no parameter here, because the plan gives it `medium` (musicindex ADR
/// 0118 R-QUERY-22). The result
/// holds each track count from the lowest limit to the highest limit, so the
/// count rule must give a range with no gap for each set of values.
#[must_use]
pub fn index_kind_pairs(kinds: &[KindValue]) -> Option<Vec<(&'static str, String)>> {
    let counts = kinds
        .iter()
        .filter_map(|kind| ReleaseKind::from_query_kind(*kind)?.track_counts())
        .reduce(TrackCounts::joined)?;
    let mut pairs = vec![("kind", UNSTATED_KIND.to_owned())];
    if counts.max == Some(counts.min) {
        pairs.push(("tracks", counts.min.to_string()));
    } else {
        pairs.push(("min_tracks", counts.min.to_string()));
        if let Some(max) = counts.max {
            pairs.push(("max_tracks", max.to_string()));
        }
    }
    Some(pairs)
}

/// Gives the Index parameters for releases that are not singles (musicindex ADR
/// 0169 R-SINGLES-4 item 10). Use them only when the node lists `not_tracks`. An
/// older node ignores that parameter and answers 200. The search field `kind:`
/// uses [`index_kind_pairs`].
///
/// # Examples
///
/// ```
/// use musicindex_search::kind::not_single_pairs;
/// assert_eq!(not_single_pairs()[1], ("not_tracks", "1".to_owned()));
/// ```
///
/// # Panics
///
/// Panics if the Single count rule has no range.
#[must_use]
pub fn not_single_pairs() -> Vec<(&'static str, String)> {
    let count = ReleaseKind::Single
        .track_counts()
        .expect("Single has a count")
        .min;
    vec![
        ("kind", "unknown,album,ep".to_owned()),
        ("not_tracks", count.to_string()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_single_request_pairs() {
        assert_eq!(
            not_single_pairs(),
            vec![
                ("kind", "unknown,album,ep".to_owned()),
                ("not_tracks", "1".to_owned())
            ]
        );
    }

    #[test]
    fn not_single_request_agrees_with_inferred_kind() {
        let pairs = not_single_pairs();
        let excluded: usize = pairs
            .iter()
            .find(|(name, _)| *name == "not_tracks")
            .unwrap()
            .1
            .parse()
            .unwrap();
        for count in 0..=200 {
            assert_eq!(
                count != excluded,
                ReleaseKind::resolve(None, count) != ReleaseKind::Single
            );
        }
    }

    /// R87-2-06: each `kind:` value gives its release kind.
    #[test]
    fn adr_0087_library_fields_r87_2_06_query_kind_gives_the_release_kind() {
        assert_eq!(
            ReleaseKind::from_query_kind(KindValue::Album),
            Some(ReleaseKind::Album)
        );
        assert_eq!(
            ReleaseKind::from_query_kind(KindValue::Ep),
            Some(ReleaseKind::Ep)
        );
        assert_eq!(
            ReleaseKind::from_query_kind(KindValue::Single),
            Some(ReleaseKind::Single)
        );
        assert_eq!(ReleaseKind::from_query_kind(KindValue::Playlist), None);
    }

    /// The case file holds the visible label. Only the crate has the action noun.
    #[test]
    fn adr_0084_release_kind_noun() {
        assert_eq!(ReleaseKind::Album.noun(), "album");
        assert_eq!(ReleaseKind::Ep.noun(), "EP");
        assert_eq!(ReleaseKind::Single.noun(), "single");
    }

    /// The requests of musicindex ADR 0049 R-QUERY-6.
    #[test]
    fn adr_0049_r_query_6_each_set_of_kinds_gives_its_request() {
        let pairs = |name: &'static str, value: &str| {
            Some(vec![
                ("kind", "unknown".to_owned()),
                (name, value.to_owned()),
            ])
        };
        let (album, ep, single) = (KindValue::Album, KindValue::Ep, KindValue::Single);
        assert_eq!(index_kind_pairs(&[]), None);
        assert_eq!(index_kind_pairs(&[ep]), None);
        assert_eq!(index_kind_pairs(&[single]), pairs("tracks", "1"));
        assert_eq!(index_kind_pairs(&[album]), pairs("min_tracks", "2"));
        assert_eq!(index_kind_pairs(&[album, single]), pairs("min_tracks", "1"));
        assert_eq!(
            index_kind_pairs(&[album, ep, single]),
            pairs("min_tracks", "1")
        );
        assert_eq!(index_kind_pairs(&[ep, single]), pairs("tracks", "1"));
        assert_eq!(index_kind_pairs(&[ep, album]), pairs("min_tracks", "2"));
    }

    /// The label and the request stay equal (musicindex ADR 0049 R-QUERY-6 item 2).
    /// A count from 1 is in the range of a request when the label of that count
    /// is one of its kinds. A count of zero is the known difference of item 1.
    #[test]
    fn adr_0049_r_query_6_the_label_and_the_request_agree() {
        let all = [KindValue::Album, KindValue::Ep, KindValue::Single];
        for mask in 1..8_usize {
            let kinds: Vec<KindValue> = all
                .iter()
                .enumerate()
                .filter(|(bit, _)| mask & (1 << bit) != 0)
                .map(|(_, kind)| *kind)
                .collect();
            let counts = kinds
                .iter()
                .filter_map(|kind| ReleaseKind::from_query_kind(*kind)?.track_counts())
                .reduce(TrackCounts::joined);
            for count in 1..=200 {
                let label = ReleaseKind::resolve(None, count);
                let labeled = kinds
                    .iter()
                    .any(|kind| ReleaseKind::from_query_kind(*kind) == Some(label));
                let requested = counts.is_some_and(|range| range.contains(count));
                assert_eq!(
                    labeled, requested,
                    "musicindex ADR 0049 R-QUERY-6: {kinds:?} and {count} tracks give the label \
                     {label:?}. Change ReleaseKind::track_counts so each set of kinds gives one \
                     range with no gap, or change the request of index_kind_pairs."
                );
            }
        }
    }
}
