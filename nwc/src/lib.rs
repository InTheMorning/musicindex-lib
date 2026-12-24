//! The Nostr Wallet Connect (NIP-47) messages of the client apps (musicindex ADR 0117
//! R-CORE-1).
//!
//! The crate parses the NWC URI, reads the wallet information event, makes the signed request
//! event and reads the response event. It also gives the wallet summary and the texts of the
//! Wallet section of Settings. The keys, the ciphers, the event and the signature come
//! from `nostr`. The crate makes no network call and starts no timer (musicindex
//! ADR 0121 R-IO-1). The session gives relay operations and wake times.
//! The app keeps the socket and wake timer.

pub mod relay;
mod session;
mod text;
mod uri;
mod wallet;

pub use session::{
    PaymentOutcome, PaymentsResult, Session, SessionEffect, SessionInput, TestResult,
};

pub use text::{
    TestFailure, WalletSummary, connected_text, keysend_warning, not_a_wallet_connection_text,
    storage_failure_text, wallet_summary,
};
pub use uri::{Connection, UriError};
pub use wallet::{
    Cipher, MessageError, RequestEvent, Response, TlvRecord, WalletInfo, WalletRequest,
    request_event, response, wallet_info,
};
