//! The bindings for the parts of a row line

use musicindex_api as api;

use crate::publisher::RowDotColor;

/// The binding of a row line
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct RowLine {
    /// The optional dot before the first part.
    pub dot: Option<RowLineDot>,
    /// The parts in display sequence.
    pub parts: Vec<RowPart>,
}

impl From<api::RowLine> for RowLine {
    fn from(value: api::RowLine) -> Self {
        Self {
            dot: value.dot.map(|dot| RowLineDot {
                color: dot.color.into(),
                hollow: dot.hollow,
            }),
            parts: value.parts.into_iter().map(Into::into).collect(),
        }
    }
}

/// The binding of a row line dot
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Record)]
pub struct RowLineDot {
    /// The color of the dot.
    pub color: RowDotColor,
    /// The app draws a hollow dot when this value is `true`.
    pub hollow: bool,
}

/// The binding of a row line part
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RowPart {
    /// The type of the item.
    Type {
        /// The type word in the language of the labels.
        word: String,
    },
    /// A date that the app writes in the language of the labels and in the reader's time zone.
    Date {
        /// The date in Unix seconds.
        unix_secs: i64,
        /// The part of the date to show.
        part: RowDatePart,
    },
    /// The state of the link.
    State {
        /// The state word in the language of the labels.
        word: String,
    },
}

impl From<api::RowPart> for RowPart {
    fn from(value: api::RowPart) -> Self {
        match value {
            api::RowPart::Type { word } => Self::Type { word },
            api::RowPart::Date { unix_secs, part } => Self::Date {
                unix_secs,
                part: match part {
                    api::RowDatePart::Year => RowDatePart::Year,
                    api::RowDatePart::Day => RowDatePart::Day,
                },
            },
            api::RowPart::State { word } => Self::State { word },
        }
    }
}

/// The binding of the part of a date to show
#[derive(Clone, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum RowDatePart {
    /// The year only.
    Year,
    /// The day, short month name and year.
    Day,
}
