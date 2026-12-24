//! Shared client messages and number text (musicindex ADR 0162).

pub mod number;

pub use number::Rounding;

use fixed_decimal::Decimal;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue, concurrent::FluentBundle};
use icu_locale_core::{Locale, locale};
use std::sync::LazyLock;
use unic_langid::LanguageIdentifier;

type Bundle = FluentBundle<FluentResource>;

static EN: LazyLock<Bundle> =
    LazyLock::new(|| bundle(Language::En, include_str!("../texts/en.ftl")));
static FR: LazyLock<Bundle> =
    LazyLock::new(|| bundle(Language::Fr, include_str!("../texts/fr.ftl")));

/// The language of a client message
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// English.
    En,
    /// French.
    Fr,
}

impl Language {
    /// Gets the base language from a BCP 47 tag
    ///
    /// The function also accepts Android tags with underscores.
    /// It gives English if the tag is invalid or its language has no messages.
    #[must_use]
    pub fn from_tag(tag: &str) -> Self {
        match base_language(tag) {
            Self::Fr
                if Message::ALL
                    .iter()
                    .any(|message| FR.has_message(message.key())) =>
            {
                Self::Fr
            }
            _ => Self::En,
        }
    }

    /// Gives the base language tag
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
        }
    }

    fn locale(self) -> Locale {
        match self {
            Self::En => locale!("en"),
            Self::Fr => locale!("fr"),
        }
    }

    /// Formats a message with named values in this language
    ///
    /// If the selected language has no message, English supplies the text and number format.
    ///
    /// # Examples
    /// ```
    /// use musicindex_language::{Language, Message, Value};
    /// assert_eq!(
    ///     Language::En.text(Message::CountSat, &[("count", Value::Count(5000))]),
    ///     "5,000 sats"
    /// );
    /// ```
    #[must_use]
    pub fn text(self, message: Message, values: &[(&'static str, Value<'_>)]) -> String {
        let selected = match self {
            Self::En => &*EN,
            Self::Fr => &*FR,
        };
        text(selected, message, values)
    }
}

fn base_language(tag: &str) -> Language {
    match tag.replace('_', "-").parse::<Locale>() {
        Ok(locale) if locale.id.language.as_str() == "fr" => Language::Fr,
        _ => Language::En,
    }
}

macro_rules! messages {
    ($($variant:ident => $key:literal),+ $(,)?) => {
        /// A key in the shared client messages
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Message {
            $($variant),+
        }

        impl Message {
            /// All keys in the English file.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// Gives the Fluent key
            #[must_use]
            pub const fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => $key),+
                }
            }
        }
    };
}

messages! {
    CountSat => "count-sat",
    CountTrack => "count-track",
    CountRelease => "count-release",
    CountArtist => "count-artist",
    Sentences => "sentences",
    BoostFailed => "boost-failed",
    BoostNoPayment => "boost-no-payment",
    BoostPaid => "boost-paid",
    BoostPaymentsFailed => "boost-payments-failed",
    BoostPaymentsUnknown => "boost-payments-unknown",
    BoostRetry => "boost-retry",
    BoostNoBoost => "boost-no-boost",
    BoostConnectWallet => "boost-connect-wallet",
    BoostLimit => "boost-limit",
    BoostNoRecipient => "boost-no-recipient",
    BoostTooShort => "boost-too-short",
    BoostNeverRelease => "boost-never-release",
    BoostNeverStation => "boost-never-station",
    BoostSongPaidToday => "boost-song-paid-today",
}

/// A named value in a client message
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value<'a> {
    /// Text from the client.
    Text(&'a str),
    /// An exact integer count.
    Count(i64),
    /// A number with limits on its fraction digits.
    Decimal {
        value: f64,
        minimum: usize,
        maximum: usize,
        rounding: Rounding,
    },
}

fn bundle(language: Language, source: &str) -> Bundle {
    let id: LanguageIdentifier = language.tag().parse().unwrap_or_default();
    let mut bundle = Bundle::new_concurrent(vec![id]);
    bundle.set_use_isolating(false);
    if let Ok(resource) = FluentResource::try_new(source.to_owned()) {
        let _ = bundle.add_resource(resource);
    }
    // Numeric values carry their decimal digits through Fluent as text.
    let _ = bundle.add_function("NUMBER", move |args, _| match args {
        [FluentValue::String(value)] => Decimal::try_from_str(value).map_or_else(
            |_| FluentValue::from(value.to_string()),
            |value| number::format(&value, language).into(),
        ),
        _ => FluentValue::Error,
    });
    let _ = bundle.add_function("PLURAL", move |args, _| {
        let category = match args {
            [FluentValue::String(value)] => Decimal::try_from_str(value)
                .map_or("other", |value| number::plural(&value, language)),
            _ => "other",
        };
        category.into()
    });
    bundle
}

fn text(bundle: &Bundle, message: Message, values: &[(&'static str, Value<'_>)]) -> String {
    let mut args = FluentArgs::with_capacity(values.len());
    for (name, value) in values {
        let value = match value {
            Value::Text(value) => FluentValue::from(*value),
            Value::Count(value) => value.to_string().into(),
            Value::Decimal {
                value,
                minimum,
                maximum,
                rounding,
            } => number::rounded(*value, *minimum, *maximum, *rounding).map_or_else(
                || number::special(*value).into(),
                |value| value.to_string().into(),
            ),
        };
        args.set(*name, value);
    }
    render(bundle, message, &args)
        .or_else(|| render(&EN, message, &args))
        .unwrap_or_default()
}

fn render(bundle: &Bundle, message: Message, args: &FluentArgs<'_>) -> Option<String> {
    let pattern = bundle.get_message(message.key())?.value()?;
    let mut errors = Vec::new();
    let result = bundle.format_pattern(pattern, Some(args), &mut errors);
    (errors.is_empty() && !result.is_empty()).then(|| result.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_forms_and_english_fallback() {
        let french = bundle(
            Language::Fr,
            r"
count-sat = { PLURAL($count) ->
    [one] { NUMBER($count) } sat
   *[other] { NUMBER($count) } sats
    }
",
        );
        for (value, expected) in [(0, "0 sat"), (1, "1 sat"), (2, "2 sats")] {
            assert_eq!(
                text(
                    &french,
                    Message::CountSat,
                    &[("count", Value::Count(value))]
                ),
                expected
            );
        }
        for (value, expected) in [
            (1.5, "1,5 sat"),
            (1_234_567.5, "1\u{202f}234\u{202f}567,5 sats"),
        ] {
            let value = Value::Decimal {
                value,
                minimum: 0,
                maximum: 1,
                rounding: Rounding::HalfEven,
            };
            let args = [("count", value)];
            assert_eq!(text(&french, Message::CountSat, &args), expected);
        }
        assert_eq!(
            text(
                &french,
                Message::CountTrack,
                &[("count", Value::Count(5000))]
            ),
            "5,000 tracks"
        );
    }

    #[test]
    fn tags_use_the_base_language() {
        for tag in ["fr", "fr-CA", "fr_CA", "FR-latn-CA", "fr-CA-u-nu-latn"] {
            assert_eq!(base_language(tag), Language::Fr, "{tag}");
        }
        for tag in ["en-Latn-CA", "de-DE", "fr!", "fr--CA", "fr-CA-u", ""] {
            assert_eq!(base_language(tag), Language::En, "{tag}");
        }
    }

    #[test]
    fn unsupported_tags_use_english() {
        for tag in ["en-Latn-CA", "de-DE", "fr!", "", "fr-CA", "fr_CA"] {
            assert_eq!(Language::from_tag(tag), Language::En, "{tag}");
        }
        assert_eq!(Language::Fr.tag(), "fr");
        assert_eq!(
            Language::from_tag("de").text(Message::CountSat, &[("count", Value::Count(1))]),
            "1 sat"
        );
    }

    #[test]
    fn exact_counts_and_decimal_limits() {
        let args = [("count", Value::Count(9_007_199_254_740_993))];
        assert_eq!(
            Language::En.text(Message::CountSat, &args),
            "9,007,199,254,740,993 sats"
        );
        let args = [("count", Value::Count(i64::MIN))];
        assert_eq!(
            Language::Fr.text(Message::CountSat, &args),
            "-9,223,372,036,854,775,808 sats"
        );
        for (value, expected) in [
            (f64::NAN, "NaN sats"),
            (f64::INFINITY, "∞ sats"),
            (f64::NEG_INFINITY, "-∞ sats"),
        ] {
            let value = Value::Decimal {
                value,
                minimum: 0,
                maximum: usize::MAX,
                rounding: Rounding::HalfEven,
            };
            assert_eq!(
                Language::En.text(Message::CountSat, &[("count", value)]),
                expected
            );
        }
        let value = Value::Decimal {
            value: 1.0,
            minimum: 0,
            maximum: 0,
            rounding: Rounding::HalfEven,
        };
        assert_eq!(
            Language::En.text(Message::CountSat, &[("count", value)]),
            "1 sat"
        );
        assert_eq!(
            number::decimal(2.675, 2, 2, Rounding::HalfEven, Language::En),
            "2.68"
        );
        assert_eq!(
            number::decimal(-2.625, 2, 2, Rounding::HalfUp, Language::En),
            "-2.63"
        );
        assert_eq!(
            number::decimal(-2.625, 2, 2, Rounding::HalfEven, Language::En),
            "-2.62"
        );
        assert_eq!(
            number::decimal(-0.0, 0, usize::MAX, Rounding::HalfEven, Language::En),
            "-0"
        );
    }
}
