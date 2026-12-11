//! The letters of the letter rail (Rainbrook ADR 0050 items 21 to 29).
//!
//! The app keeps the touch position, the dimensions and the words for the screen
//! reader.

const LETTERS: &[u8; 27] = b"#ABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn index(letter: &str) -> Option<usize> {
    LETTERS
        .iter()
        .position(|value| letter.as_bytes() == std::slice::from_ref(value))
}

/// Gives the letters that a rail with `positions` positions shows
///
/// The number of letters is a minimum of 2 and a maximum of 27, with equal steps
/// between them. 27 positions give each letter (Rainbrook ADR 0050 item 27).
///
/// # Examples
///
/// ```
/// assert_eq!(musicindex_api::rail_letters(3), ['#', 'M', 'Z']);
/// ```
#[must_use]
pub fn rail_letters(positions: u32) -> Vec<char> {
    let n = positions.clamp(2, 27);
    (0..n)
        .map(|i| char::from(LETTERS[((i * 52 + n - 1) / (2 * (n - 1))) as usize]))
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
pub fn rail_letter_at(fraction: f64) -> char {
    if fraction.is_nan() || fraction <= 0.0 {
        '#'
    } else if fraction >= 1.0 {
        'Z'
    } else {
        char::from(LETTERS[(fraction * 27.0) as usize])
    }
}

/// Gives the letter that a rail with `positions` positions marks for `letter`
///
/// A letter that the rail does not show gives the shown letter before it (Rainbrook
/// ADR 0050 item 26). `None` is a text that is no rail letter.
#[must_use]
pub fn rail_marked_letter(letter: &str, positions: u32) -> Option<char> {
    let wanted = char::from(LETTERS[index(letter)?]);
    rail_letters(positions)
        .into_iter()
        .rev()
        .find(|shown| *shown <= wanted)
}

/// Gives the letter at `offset` letters from `letter`, with a stop at each end
///
/// A text that is no rail letter starts at `#` (Rainbrook ADR 0050 item 29).
#[must_use]
pub fn rail_letter_step(letter: &str, offset: i32) -> char {
    let start = i64::try_from(index(letter).unwrap_or(0)).unwrap_or(0);
    let next = usize::try_from((start + i64::from(offset)).clamp(0, 26)).unwrap_or(0);
    char::from(LETTERS[next])
}
