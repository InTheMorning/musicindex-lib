//! The NWC URI (Rainbrook ADR 0007).

use std::fmt;

use nostr::key::{PublicKey, SecretKey};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use url::Url;

/// The scheme of an NWC URI. It is read with no case.
const SCHEME: &str = "nostr+walletconnect";

/// The characters that the canonical URI does not encode: the unreserved set of RFC 3986.
const ENCODED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// The part of an NWC URI that is not correct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UriError {
    /// The text is not a URI with the scheme `nostr+walletconnect`.
    Scheme,
    /// The wallet key is not 64 hexadecimal characters.
    PublicKey,
    /// The URI has no relay, or a relay is not a `wss` URL with a host.
    Relay,
    /// The secret is not 64 hexadecimal characters, is all zero, or is not a key.
    Secret,
}

impl fmt::Display for UriError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let part = match self {
            Self::Scheme => "the scheme",
            Self::PublicKey => "the wallet key",
            Self::Relay => "a relay",
            Self::Secret => "the secret",
        };
        write!(f, "{part} of the NWC URI is not correct")
    }
}

impl std::error::Error for UriError {}

/// A parsed and validated NWC URI.
///
/// The `Debug` text does not show the secret or the canonical URI, because the URI holds the
/// secret.
#[derive(Clone, PartialEq, Eq)]
pub struct Connection {
    wallet_key: PublicKey,
    wallet_public_key: String,
    relays: Vec<String>,
    secret: SecretKey,
    lud16: Option<String>,
    uri: String,
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection")
            .field("wallet_public_key", &self.wallet_public_key)
            .field("relays", &self.relays)
            .field("lud16", &self.lud16)
            .finish_non_exhaustive()
    }
}

/// Gives the lowercase form of `text` when it is 64 hexadecimal characters.
fn hex64(text: &str) -> Option<String> {
    (text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| text.to_ascii_lowercase())
}

/// Splits the query into its items. Each name and value is percent-decoded. An item with no
/// `=` has no value. A `+` stays a `+`, as in the query items of Foundation.
fn query_items(query: &str) -> Vec<(String, Option<String>)> {
    let decode = |text: &str| percent_decode_str(text).decode_utf8_lossy().into_owned();
    query
        .split('&')
        .filter(|item| !item.is_empty())
        .map(|item| match item.split_once('=') {
            Some((name, value)) => (decode(name), Some(decode(value))),
            None => (decode(item), None),
        })
        .collect()
}

fn is_relay(value: &str) -> bool {
    Url::parse(value)
        .is_ok_and(|url| url.scheme() == "wss" && url.host_str().is_some_and(|h| !h.is_empty()))
}

impl Connection {
    /// Parses an NWC URI (Rainbrook ADR 0007)
    ///
    /// The text is trimmed. Each relay must be a `wss` URL with a host. The function keeps the
    /// text of each relay. An empty `lud16` is no address.
    ///
    /// # Errors
    ///
    /// Returns the [`UriError`] of the first part that is not correct, in this sequence: the
    /// scheme, the wallet key, the relays and the secret.
    pub fn parse(uri: &str) -> Result<Self, UriError> {
        let url = Url::parse(uri.trim()).map_err(|_| UriError::Scheme)?;
        if url.scheme() != SCHEME {
            return Err(UriError::Scheme);
        }
        let wallet_public_key = url.host_str().and_then(hex64).ok_or(UriError::PublicKey)?;
        // nostr reads the key with no check of the curve, as Rainbrook ADR 0007 asks. A key that
        // is not a point gives an error when the crate encrypts with it.
        let wallet_key =
            PublicKey::from_hex(&wallet_public_key).map_err(|_| UriError::PublicKey)?;
        let items = query_items(url.query().unwrap_or_default());
        let first = |name: &str| {
            items
                .iter()
                .find(|(item, _)| item == name)
                .and_then(|(_, value)| value.clone())
        };
        let relays = items
            .iter()
            .filter(|(name, _)| name == "relay")
            .map(|(_, value)| value.clone().filter(|v| is_relay(v)).ok_or(UriError::Relay))
            .collect::<Result<Vec<_>, _>>()?;
        if relays.is_empty() {
            return Err(UriError::Relay);
        }
        let secret_hex = first("secret")
            .as_deref()
            .and_then(hex64)
            .filter(|s| s.bytes().any(|b| b != b'0'))
            .ok_or(UriError::Secret)?;
        let secret = SecretKey::from_hex(&secret_hex).map_err(|_| UriError::Secret)?;
        let lud16 = first("lud16").filter(|value| !value.is_empty());
        let mut items: Vec<(&str, &str)> = relays.iter().map(|r| ("relay", r.as_str())).collect();
        items.push(("secret", &secret_hex));
        if let Some(address) = &lud16 {
            items.push(("lud16", address));
        }
        let query = items
            .iter()
            .map(|(name, value)| format!("{name}={}", utf8_percent_encode(value, ENCODED)))
            .collect::<Vec<_>>()
            .join("&");
        let uri = format!("{SCHEME}://{wallet_public_key}?{query}");
        Ok(Self {
            wallet_key,
            wallet_public_key,
            relays,
            secret,
            lud16,
            uri,
        })
    }

    /// The wallet key: 64 lowercase hexadecimal characters.
    #[must_use]
    pub fn wallet_public_key(&self) -> &str {
        &self.wallet_public_key
    }

    /// The relays, in the sequence of the URI.
    #[must_use]
    pub fn relays(&self) -> &[String] {
        &self.relays
    }

    /// The Lightning address of the URI, if it has one.
    #[must_use]
    pub fn lud16(&self) -> Option<&str> {
        self.lud16.as_deref()
    }

    /// The canonical URI for storage. It holds the secret. A parse of it gives an equal value.
    #[must_use]
    pub fn uri(&self) -> &str {
        &self.uri
    }

    pub(crate) fn wallet_key(&self) -> &PublicKey {
        &self.wallet_key
    }

    pub(crate) fn secret(&self) -> &SecretKey {
        &self.secret
    }
}
