//! The letters of the letter rail (Rainbrook ADR 0050 items 21 to 29).
//!
//! The app keeps the touch position, the dimensions and the words for the screen
//! reader.
//! Set `reverse` for the direction from Z to `#`.

const LETTERS: &[u8; 27] = b"#ABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn index(letter: &str) -> Option<usize> {
    LETTERS
        .iter()
        .position(|value| letter.as_bytes() == std::slice::from_ref(value))
}

fn position(index: usize, reverse: bool) -> usize {
    if reverse {
        LETTERS.len() - 1 - index
    } else {
        index
    }
}

fn letter_at(index: usize, reverse: bool) -> char {
    char::from(LETTERS[position(index, reverse)])
}

/// Gives the letters that a rail with `positions` positions shows
///
/// The number of letters is a minimum of 2 and a maximum of 27, with equal steps
/// between them. 27 positions give each letter (Rainbrook ADR 0050 item 27).
///
/// # Examples
///
/// ```
/// assert_eq!(musicindex_api::rail_letters(3, false), ['#', 'M', 'Z']);
/// assert_eq!(musicindex_api::rail_letters(3, true), ['Z', 'M', '#']);
/// ```
#[must_use]
pub fn rail_letters(positions: u32, reverse: bool) -> Vec<char> {
    let n = positions.clamp(2, 27);
    (0..n)
        .map(|i| letter_at(((i * 52 + n - 1) / (2 * (n - 1))) as usize, reverse))
        .collect()
}

/// Gives the letter at `fraction` of the rail height, from 0 at the top to 1
///
/// Each of the 27 letters has an equal part of the height, also a letter that the
/// rail does not show (Rainbrook ADR 0050 item 27).
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "The fraction is between zero and one."
)]
pub fn rail_letter_at(fraction: f64, reverse: bool) -> char {
    let index = if fraction.is_nan() || fraction <= 0.0 {
        0
    } else if fraction >= 1.0 {
        26
    } else {
        (fraction * 27.0) as usize
    };
    letter_at(index, reverse)
}

/// Gives the letter that a rail with `positions` positions marks for `letter`
///
/// A letter that the rail does not show gives the shown letter before it (Rainbrook
/// ADR 0050 item 26). `None` is a text that is no rail letter.
#[must_use]
pub fn rail_marked_letter(letter: &str, positions: u32, reverse: bool) -> Option<char> {
    let wanted = char::from(LETTERS[index(letter)?]);
    rail_letters(positions, reverse)
        .into_iter()
        .rev()
        .find(|shown| {
            if reverse {
                *shown >= wanted
            } else {
                *shown <= wanted
            }
        })
}

/// Gives the letter at `offset` letters from `letter`, with a stop at each end
///
/// An unknown letter starts at the first position (Rainbrook ADR 0050 item 29).
#[must_use]
pub fn rail_letter_step(letter: &str, offset: i32, reverse: bool) -> char {
    let start = index(letter).map_or(0, |index| position(index, reverse));
    let start = i64::try_from(start).unwrap_or(0);
    let next = usize::try_from((start + i64::from(offset)).clamp(0, 26)).unwrap_or(0);
    letter_at(next, reverse)
}
