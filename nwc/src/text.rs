//! The wallet summary and the texts of the Wallet section of Settings (Rainbrook ADR 0007
//! §Settings and §Connection test).
//!
//! The words are the words of the iPhone app at xcode `933c95b`, so that Rainbrook and
//! Rainbrook for Android show the same texts (musicindex ADR 0117 R-CORE-1). The storage text
//! has no platform word (orchestrator choice of 2026-12-12, nwc task 002).

use url::Url;

use crate::uri::{Connection, UriError};
use crate::wallet::MessageError;

/// The text of a scanned text that is not a wallet connection.
pub const NOT_A_WALLET_CONNECTION: &str = "This QR code is not a wallet connection.";

/// The text when the app cannot read, save or remove the stored connection.
pub const STORAGE_FAILURE: &str = "Rainbrook cannot access the saved wallet connection.";

/// The text of an error that has no other text.
const RELAY_CONNECTION: &str = "Rainbrook cannot connect to the relay.";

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
pub fn connected_text(alias: Option<&str>, method_count: usize) -> String {
    let greeting = alias.map_or_else(
        || "Connected to the wallet.".to_owned(),
        |alias| format!("Connected to {alias}."),
    );
    let methods = if method_count == 1 {
        "method"
    } else {
        "methods"
    };
    format!("{greeting} {method_count} {methods} available.")
}

/// Gives the keysend warning, or `None` when the methods contain `pay_keysend`.
#[must_use]
pub fn keysend_warning<S: AsRef<str>>(methods: &[S]) -> Option<&'static str> {
    (!methods.iter().any(|method| method.as_ref() == PAY_KEYSEND))
        .then_some("This wallet does not support keysend. Streaming payments need keysend.")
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
    pub fn text(&self) -> String {
        match self {
            Self::NoInfoEvent => {
                "The wallet did not publish its information. Examine the connection in your wallet."
                    .to_owned()
            }
            Self::UnsupportedEncryption => {
                "The wallet uses an encryption that Rainbrook does not support.".to_owned()
            }
            Self::RelayRejected => "The relay did not accept the request.".to_owned(),
            Self::WalletError { code } => format!("The wallet returned the error {code}."),
            Self::InvalidResponse => "Rainbrook cannot read the response of the wallet.".to_owned(),
            Self::Timeout => "The wallet did not answer in 10 seconds.".to_owned(),
            Self::RelayConnection => RELAY_CONNECTION.to_owned(),
        }
    }
}

impl UriError {
    /// The text of the error for the user.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Scheme => "This is not a Nostr Wallet Connect link.",
            Self::PublicKey => "The wallet key in the link is not correct.",
            Self::Relay => "The link must contain a secure relay address (wss).",
            Self::Secret => "The secret in the link is not correct.",
        }
    }
}

impl MessageError {
    /// The text of the error for the user. A wallet that does not list the method of a payment
    /// gives the payment text. An event or a content that is not correct gives the text of each
    /// other error.
    #[must_use]
    pub fn text(self) -> String {
        match self {
            Self::UnsupportedEncryption => TestFailure::UnsupportedEncryption.text(),
            Self::Unsupported => "The wallet does not support this payment.".to_owned(),
            Self::InvalidEvent | Self::Encrypt => RELAY_CONNECTION.to_owned(),
        }
    }
}
