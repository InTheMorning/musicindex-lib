//! The wallet summary and the texts of the Wallet section of Settings (Rainbrook ADR 0007
//! §Settings and §Connection test).
//!
//! The words are the words of the iPhone app at xcode `933c95b`, so that Rainbrook and
//! Rainbrook for Android show the same texts (musicindex ADR 0117 R-CORE-1). The storage text
//! has no platform word (orchestrator choice of 2026-12-12, nwc task 002).

use musicindex_language::{Language, Message, Value};
use url::Url;

use crate::uri::{Connection, UriError};
use crate::wallet::MessageError;

/// The text of a scanned text that is not a wallet connection.
#[must_use]
pub fn not_a_wallet_connection_text(language: Language) -> String {
    language.text(Message::WalletNotConnection, &[])
}

/// The text when the app cannot read, save or remove the stored connection.
#[must_use]
pub fn storage_failure_text(language: Language) -> String {
    language.text(Message::WalletStorageFailure, &[])
}

/// The method of a keysend payment.
const PAY_KEYSEND: &str = "pay_keysend";

/// The values that the Wallet section shows for a connected wallet. The summary does not hold
/// the secret or the URI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletSummary {
    /// The host of the first relay. An IPv6 host keeps its brackets, for example `[::1]`.
    pub relay_host: String,
    /// The first 8 characters of the wallet key.
    pub wallet_key_prefix: String,
    /// The Lightning address of the URI, if it has one.
    pub lud16: Option<String>,
}

/// Gives the summary of a parsed connection.
#[must_use]
pub fn wallet_summary(connection: &Connection) -> WalletSummary {
    let relay_host = connection
        .relays()
        .first()
        .and_then(|relay| Url::parse(relay).ok())
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_default();
    WalletSummary {
        relay_host,
        wallet_key_prefix: connection.wallet_public_key().chars().take(8).collect(),
        lud16: connection.lud16().map(str::to_owned),
    }
}

/// Gives the text of a correct connection test: the alias of the wallet, or "the wallet" when
/// the wallet gives no alias, and the count of methods. One method has the singular word
/// "method" (orchestrator correction of 2026-12-12, nwc task 002).
#[must_use]
pub fn connected_text(alias: Option<&str>, method_count: usize, language: Language) -> String {
    let count = Value::WideCount(i128::try_from(method_count).unwrap_or(i128::MAX));
    if let Some(alias) = alias {
        language.text(
            Message::WalletConnectedAlias,
            &[("alias", Value::Text(alias)), ("count", count)],
        )
    } else {
        language.text(Message::WalletConnected, &[("count", count)])
    }
}

/// Gives the keysend warning, or `None` when the methods contain `pay_keysend`.
#[must_use]
pub fn keysend_warning<S: AsRef<str>>(methods: &[S], language: Language) -> Option<String> {
    (!methods.iter().any(|method| method.as_ref() == PAY_KEYSEND))
        .then(|| language.text(Message::WalletNeedsKeysend, &[]))
}

/// A failure of the connection test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestFailure {
    /// The relay sent no wallet information event.
    NoInfoEvent,
    /// The wallet lists no cipher that the client can use.
    UnsupportedEncryption,
    /// The relay did not accept the request event.
    RelayRejected,
    /// The wallet sent an `error` object.
    WalletError {
        /// The `code` of the error.
        code: String,
    },
    /// The response is not a valid NIP-47 response.
    InvalidResponse,
    /// The wallet did not answer in the time limit.
    Timeout,
    /// Each other error, for example no connection to the relay.
    RelayConnection,
}

impl TestFailure {
    /// The text of the failure.
    #[must_use]
    pub fn text(&self, language: Language) -> String {
        match self {
            Self::NoInfoEvent => language.text(Message::WalletNoInfo, &[]),
            Self::UnsupportedEncryption => language.text(Message::WalletUnsupportedEncryption, &[]),
            Self::RelayRejected => language.text(Message::WalletRelayRejected, &[]),
            Self::WalletError { code } => {
                language.text(Message::WalletError, &[("code", Value::Text(code))])
            }
            Self::InvalidResponse => language.text(Message::WalletInvalidResponse, &[]),
            Self::Timeout => {
                language.text(Message::WalletTimeout, &[("seconds", Value::Count(10))])
            }
            Self::RelayConnection => language.text(Message::WalletRelayConnection, &[]),
        }
    }
}

impl UriError {
    /// The text of the error for the user.
    #[must_use]
    pub fn text(self, language: Language) -> String {
        match self {
            Self::Scheme => language.text(Message::WalletInvalidScheme, &[]),
            Self::PublicKey => language.text(Message::WalletInvalidKey, &[]),
            Self::Relay => language.text(Message::WalletInvalidRelay, &[]),
            Self::Secret => language.text(Message::WalletInvalidSecret, &[]),
        }
    }
}

impl MessageError {
    /// The text of the error for the user. A wallet that does not list the method of a payment
    /// gives the payment text. An event or a content that is not correct gives the text of each
    /// other error.
    #[must_use]
    pub fn text(self, language: Language) -> String {
        match self {
            Self::UnsupportedEncryption => TestFailure::UnsupportedEncryption.text(language),
            Self::Unsupported => language.text(Message::WalletUnsupportedPayment, &[]),
            Self::InvalidEvent | Self::Encrypt => {
                language.text(Message::WalletRelayConnection, &[])
            }
        }
    }
}
