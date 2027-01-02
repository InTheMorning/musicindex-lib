//! Checks recipient addresses (Rainbrook ADR 0047 §Payable destinations).

/// A payable address in lowercase.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PayableAddress {
    /// A node public key.
    Node {
        /// The hexadecimal node public key.
        pubkey: String,
    },
    /// A Lightning address.
    LightningAddress {
        /// The name before the at sign.
        name: String,
        /// The host after the at sign.
        host: String,
    },
}

/// Gives the lowercase address for a supported type.
///
/// Use this check before you calculate the percents.
///
/// # Examples
///
/// ```
/// use musicindex_value::address::{PayableAddress, payable_address};
///
/// assert_eq!(
///     payable_address("lnaddress", "Artist@Merchant.IO"),
///     Some(PayableAddress::LightningAddress {
///         name: "artist".into(),
///         host: "merchant.io".into(),
///     }),
/// );
/// ```
#[must_use]
pub fn payable_address(kind: &str, address: &str) -> Option<PayableAddress> {
    let address = address.to_lowercase();
    match kind {
        "node" if address.len() == 66 && address.bytes().all(|c| c.is_ascii_hexdigit()) => {
            Some(PayableAddress::Node { pubkey: address })
        }
        "lnaddress" => {
            let (name, host) = address_parts(&address)?;
            if !payable_host(host) {
                return None;
            }
            Some(PayableAddress::LightningAddress {
                name: name.into(),
                host: host.into(),
            })
        }
        _ => None,
    }
}

/// Gives `true` when a Lightning address has a reserved host.
///
/// A reserved address has one at sign and a name. Its host contains a dot.
#[must_use]
pub fn is_reserved_address(address: &str) -> bool {
    address_parts(&address.to_lowercase())
        .is_some_and(|(_, host)| host.contains('.') && reserved_host(host))
}

fn payable_host(host: &str) -> bool {
    host.contains('.') && !reserved_host(host)
}

fn reserved_host(host: &str) -> bool {
    ["example.com", "example.net", "example.org"].contains(&host)
        || [".invalid", ".example", ".test", ".localhost"]
            .iter()
            .any(|suffix| host.ends_with(suffix))
}

fn address_parts(address: &str) -> Option<(&str, &str)> {
    let (name, host) = address.split_once('@')?;
    (!name.is_empty() && !host.contains('@')).then_some((name, host))
}
