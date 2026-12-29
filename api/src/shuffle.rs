//! Seeded shuffle for pages and Up Next.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// The artist and release of one item
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShuffleKey {
    /// The artist name. Use `None` if the item has no artist name.
    pub artist: Option<String>,
    /// The release identifier.
    pub release: String,
}

/// Gives a seeded shuffle sequence that spreads artists and releases apart
///
/// # Examples
///
/// ```
/// use musicindex_api::{ShuffleKey, shuffle_order};
/// let key = ShuffleKey { artist: None, release: "release".into() };
/// assert_eq!(shuffle_order(&[key], 42), vec![0]);
/// ```
///
/// # Panics
///
/// Panics if the number of keys is larger than `u32::MAX`.
#[must_use]
pub fn shuffle_order(keys: &[ShuffleKey], seed: u64) -> Vec<u32> {
    shuffle_after(keys, seed, None)
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum ArtistGroup<'a> {
    Named(String),
    Release(&'a str),
}

impl<'a> From<&'a ShuffleKey> for ArtistGroup<'a> {
    fn from(key: &'a ShuffleKey) -> Self {
        match key.artist.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => Self::Named(name.to_lowercase()),
            _ => Self::Release(&key.release),
        }
    }
}

pub(crate) fn shuffle_after(
    keys: &[ShuffleKey],
    mut seed: u64,
    previous: Option<&ShuffleKey>,
) -> Vec<u32> {
    let count = u32::try_from(keys.len()).expect("Too many shuffle keys");
    let (artists, last_artist) = group_items(
        plain_order(count, &mut seed),
        |index| ArtistGroup::from(&keys[index as usize]),
        previous.map(ArtistGroup::from),
    );
    // With more than one artist, a different artist comes first.
    // The release of the item before the list then has no effect.
    let one_artist = artists.len() == 1;
    let artists: Vec<_> = artists
        .into_iter()
        .enumerate()
        .map(|(group, items)| {
            let previous_release = previous
                .filter(|_| one_artist && last_artist == Some(group))
                .map(|key| key.release.as_str());
            let (releases, last_release) = group_items(
                items,
                |index| keys[index as usize].release.as_str(),
                previous_release,
            );
            spread(releases, last_release, &mut seed)
        })
        .collect();
    spread(artists, last_artist, &mut seed)
}

fn group_items<K: Ord>(
    items: Vec<u32>,
    key: impl Fn(u32) -> K,
    previous: Option<K>,
) -> (Vec<Vec<u32>>, Option<usize>) {
    let mut indices = BTreeMap::new();
    let mut groups = Vec::<Vec<u32>>::new();
    for item in items {
        let group = *indices.entry(key(item)).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[group].push(item);
    }
    (groups, previous.and_then(|key| indices.get(&key).copied()))
}

fn spread(groups: Vec<Vec<u32>>, previous: Option<usize>, seed: &mut u64) -> Vec<u32> {
    const SCALE: u64 = 1 << 32;
    let total = groups.iter().map(Vec::len).sum();
    let mut positions = BTreeSet::new();
    let mut counts = BTreeSet::new();
    let mut groups: Vec<_> = groups
        .into_iter()
        .enumerate()
        .map(|(group, items)| {
            let count = items.len();
            let items: Vec<_> = items
                .into_iter()
                .enumerate()
                .map(|(index, item)| {
                    let random = shuffle_index(SCALE, seed) as u64;
                    ((index as u64 * SCALE + random) / count as u64, item)
                })
                .collect();
            positions.insert((items[0].0, group));
            counts.insert((Reverse(count), group));
            items.into_iter()
        })
        .collect();

    let mut order = Vec::with_capacity(total);
    let mut last = previous;
    while let Some(&(Reverse(largest_count), largest)) = counts.first() {
        let has_majority = largest_count > total - order.len() - largest_count;
        // Keep the first item apart from the item before the shuffle if possible.
        let keep_boundary = order.is_empty() && previous.is_some() && counts.len() > 1;
        let group = if has_majority && Some(largest) != last {
            largest
        } else {
            positions
                .iter()
                .find(|&&(_, group)| (has_majority && !keep_boundary) || Some(group) != last)
                .expect("A group has items")
                .1
        };
        let items = &mut groups[group];
        counts.remove(&(Reverse(items.len()), group));
        let (position, item) = items.next().expect("The group has an item");
        order.push(item);
        positions.remove(&(position, group));
        if let Some(&(next_position, _)) = items.as_slice().first() {
            positions.insert((next_position, group));
            counts.insert((Reverse(items.len()), group));
        }
        last = Some(group);
    }
    order
}

fn plain_order(count: u32, seed: &mut u64) -> Vec<u32> {
    let mut order: Vec<_> = (0..count).collect();
    for index in (1..count).rev() {
        order.swap(index as usize, shuffle_index(u64::from(index) + 1, seed));
    }
    order
}

pub(crate) fn shuffle_index(bound: u64, seed: &mut u64) -> usize {
    // Reject the lowest values to prevent bias in the bounded random number.
    let threshold = bound.wrapping_neg() % bound;
    loop {
        *seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = *seed;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^= value >> 31;
        if value >= threshold {
            return usize::try_from(value % bound).expect("index fits usize");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(artist: Option<&str>, release: &str) -> ShuffleKey {
        ShuffleKey {
            artist: artist.map(str::to_owned),
            release: release.into(),
        }
    }

    fn check_spread<K: Ord>(groups: &[K]) {
        let mut counts = BTreeMap::new();
        for group in groups {
            *counts.entry(group).or_insert(0_usize) += 1;
        }
        let largest = counts.into_values().max().unwrap_or(0);
        let others = groups.len() - largest;
        let repeats = groups.windows(2).filter(|pair| pair[0] == pair[1]).count();
        assert_eq!(repeats, largest.saturating_sub(others + 1));
    }

    fn check_order(keys: &[ShuffleKey], seed: u64) {
        let order = shuffle_order(keys, seed);
        assert_eq!(order, shuffle_order(keys, seed));
        let mut indices = order.clone();
        indices.sort_unstable();
        let count = u32::try_from(keys.len()).unwrap();
        assert_eq!(indices, (0..count).collect::<Vec<_>>());

        let mut artists = Vec::new();
        let mut releases = BTreeMap::<_, Vec<_>>::new();
        for index in order {
            let key = &keys[index as usize];
            artists.push(ArtistGroup::from(key));
            releases
                .entry(ArtistGroup::from(key))
                .or_default()
                .push(&key.release);
        }
        check_spread(&artists);
        for sequence in releases.values() {
            check_spread(sequence);
        }
    }

    #[test]
    fn shuffle_minimizes_artist_and_release_repeats() {
        for (a, b, c) in [
            (0, 0, 0),
            (0, 0, 1),
            (1, 1, 1),
            (5, 5, 0),
            (2, 4, 6),
            (20, 2, 1),
        ] {
            let mut artist_keys = Vec::new();
            let mut release_keys = Vec::new();
            let mut unknown_keys = Vec::new();
            for (name, release, count) in [("A", "a", a), ("B", "b", b), ("C", "c", c)] {
                artist_keys.extend(std::iter::repeat_n(key(Some(name), release), count));
                release_keys.extend(std::iter::repeat_n(key(Some("Artist"), release), count));
                unknown_keys.extend(std::iter::repeat_n(key(None, release), count));
            }
            for seed in 0..128 {
                check_order(&artist_keys, seed);
                check_order(&release_keys, seed);
                check_order(&unknown_keys, seed);
            }
        }
    }

    #[test]
    fn one_artist_and_release_keep_the_plain_order() {
        for count in [0, 1, 2, 10, 23] {
            let keys = vec![key(Some("Artist"), "release"); count as usize];
            for mut seed in 0..128 {
                assert_eq!(shuffle_order(&keys, seed), plain_order(count, &mut seed));
            }
        }
    }

    #[test]
    fn different_artists_at_scale() {
        let keys: Vec<_> = (0..10_000)
            .map(|index| key(Some(&index.to_string()), "release"))
            .collect();
        check_order(&keys, 42);
    }

    #[test]
    fn a_different_first_artist_keeps_the_releases_apart() {
        let keys = [
            key(Some("A"), "a"),
            key(Some("A"), "a"),
            key(Some("A"), "b"),
            key(Some("B"), "c"),
        ];
        for seed in 0..128 {
            let order = shuffle_after(&keys, seed, Some(&keys[0]));
            assert_eq!((order[0], order[2]), (3, 2));
        }
    }

    #[test]
    fn first_release_differs_from_the_previous_release_when_possible() {
        let mut keys = vec![key(Some("Artist"), "a"); 20];
        keys.push(key(Some("Artist"), "b"));
        let previous = key(Some(" artist "), "a");
        for seed in 0..128 {
            assert_eq!(shuffle_after(&keys, seed, Some(&previous))[0], 20);
        }
    }
}
