//! The address vectors of stophammer `tests/adr0054_fetch_rule_tests.rs` and
//! `tests/ssrf_redirect_tests.rs` (stophammer commit 563725e), for
//! `is_public_ip` and `check_url` (stophammer ADR 0054 §1).

use std::net::IpAddr;

use musicindex_fetch_guard::{GuardError, check_url, is_public_ip};
use url::Url;

fn ip(text: &str) -> IpAddr {
    text.parse().expect("address")
}

fn url(text: &str) -> Url {
    Url::parse(text).expect("URL")
}

#[test]
fn is_public_ip_refuses_each_reserved_range() {
    for addr in [
        "127.0.0.1",
        "::1",
        "10.0.0.1",
        "172.16.0.1",
        "192.168.0.1",
        "169.254.169.254",
        "100.64.0.1",
        "fc00::1",
        "fe80::1",
        "::ffff:127.0.0.1",
        "64:ff9b::a00:1",
        "192.0.2.1",
        "198.51.100.1",
        "203.0.113.1",
        "198.18.0.1",
        "224.0.0.1",
        "255.255.255.255",
        "0.0.0.0",
        "::",
        "2001:db8::1",
        "::ffff:10.0.0.1",
        "::127.0.0.1",
        "64:ff9b::7f00:1",
    ] {
        assert!(!is_public_ip(ip(addr)), "{addr} must not be public");
    }
}

#[test]
fn is_public_ip_accepts_public_addresses() {
    for addr in [
        "93.184.216.34",
        "100.128.0.1",
        "198.20.0.1",
        "::ffff:1.1.1.1",
        "1.1.1.1",
    ] {
        assert!(is_public_ip(ip(addr)), "{addr} must be public");
    }
}

#[test]
fn check_url_refuses_private_addresses() {
    for text in [
        "http://127.0.0.1/feed.xml",
        "https://127.0.0.1/feed.xml",
        "http://10.0.0.1/feed.xml",
        "http://192.168.1.1/feed.xml",
        "http://169.254.169.254/latest/meta-data/",
        "http://172.16.0.1/feed.xml",
        "http://[::1]/feed.xml",
        "http://[::ffff:10.0.0.1]/feed.xml",
    ] {
        assert!(
            matches!(check_url(&url(text)), Err(GuardError::Address(_))),
            "{text}"
        );
    }
}

#[test]
fn check_url_refuses_localhost_by_name() {
    assert!(matches!(
        check_url(&url("http://localhost:1/")),
        Err(GuardError::Address(_))
    ));
}

#[test]
fn check_url_refuses_other_schemes() {
    for text in ["file:///etc/passwd", "ftp://example.com/feed.xml"] {
        assert!(
            matches!(check_url(&url(text)), Err(GuardError::Scheme(_))),
            "{text}"
        );
    }
}

/// stophammer ADR 0054 §1: the URL has no user name and no password.
#[test]
fn check_url_refuses_credentials() {
    for text in [
        "http://user:pass@93.184.216.34/",
        "http://user@93.184.216.34/",
    ] {
        assert_eq!(
            check_url(&url(text)),
            Err(GuardError::Credentials),
            "{text}"
        );
    }
}

#[test]
fn check_url_accepts_a_public_address() {
    let checked = check_url(&url("https://1.1.1.1/feed.xml")).expect("public");
    assert_eq!(checked.host, "1.1.1.1");
    assert_eq!(checked.addrs, vec!["1.1.1.1:443".parse().expect("addr")]);

    let checked = check_url(&url("https://93.184.216.34:8443/")).expect("public");
    assert_eq!(
        checked.addrs,
        vec!["93.184.216.34:8443".parse().expect("addr")]
    );
}

// The cases below come from the stophammer tests that stophammer removed with
// its own guard. They also cover the URL forms that the `url` crate changes
// before the guard examines the host.

#[test]
fn is_public_ip_refuses_the_edges_of_the_cgnat_range() {
    for addr in ["100.64.0.0", "100.127.255.254", "100.127.255.255"] {
        assert!(!is_public_ip(ip(addr)), "{addr} must not be public");
    }
    assert!(is_public_ip(ip("100.63.255.255")));
}

#[test]
fn check_url_refuses_each_reserved_literal_address() {
    for text in [
        "http://0.0.0.0/feed.xml",
        "http://[::]/feed.xml",
        "http://[fc00::1]/feed.xml",
        "http://[fe80::1]/feed.xml",
        "http://169.254.0.1/feed.xml",
        "http://100.64.0.1/feed.xml",
        "http://100.127.255.254/feed.xml",
        "http://255.255.255.255/feed.xml",
        "http://192.0.2.1/feed.xml",
        "http://[2001:db8::1]/feed.xml",
        "http://[::ffff:127.0.0.1]/feed.xml",
        "http://[::127.0.0.1]/feed.xml",
        "http://[64:ff9b::a00:1]/feed.xml",
    ] {
        assert!(
            matches!(check_url(&url(text)), Err(GuardError::Address(_))),
            "{text}"
        );
    }
}

/// A port does not change the result of the address check.
#[test]
fn check_url_refuses_a_reserved_address_with_a_port() {
    for text in [
        "http://127.0.0.1:8080/events",
        "http://10.0.0.1:8080/events",
        "http://172.16.0.1:8080/events",
        "http://192.168.1.1:8080/events",
        "http://169.254.1.1:8080/events",
        "http://0.0.0.0:8080/events",
        "http://[::1]:8080/events",
    ] {
        assert!(
            matches!(check_url(&url(text)), Err(GuardError::Address(_))),
            "{text}"
        );
    }
}

/// The `url` crate changes an octal, a hexadecimal, a short or a decimal IPv4
/// host, and a host with a dot at the end, to the usual IPv4 form. The guard
/// examines that form.
#[test]
fn check_url_refuses_other_forms_of_a_reserved_ipv4_host() {
    for text in [
        "http://0177.0.0.1/",
        "http://0x7f.0.0.1/",
        "http://0x7f000001/",
        "http://2130706433/",
        "http://127.1/",
        "http://127.0.0.1./",
        "http://0x0a.0.0.1/",
        "http://3232235777/",
    ] {
        assert!(
            matches!(check_url(&url(text)), Err(GuardError::Address(_))),
            "{text}"
        );
    }
}

/// The `url` crate changes a scheme to lowercase before the guard examines it.
#[test]
fn check_url_examines_an_uppercase_scheme() {
    assert!(matches!(
        check_url(&url("HTTP://127.0.0.1/")),
        Err(GuardError::Address(_))
    ));
    assert!(matches!(
        check_url(&url("FILE:///etc/passwd")),
        Err(GuardError::Scheme(_))
    ));
    assert!(check_url(&url("HTTPS://1.1.1.1/")).is_ok());
}

#[test]
fn check_url_refuses_more_schemes() {
    for text in [
        "gopher://example.com/feed.xml",
        "data:text/xml,<rss/>",
        "ws://1.1.1.1/",
    ] {
        assert!(
            matches!(check_url(&url(text)), Err(GuardError::Scheme(_))),
            "{text}"
        );
    }
}

/// An `@` with no user name and no password gives no credentials, so the
/// guard accepts it. A password with no user name is a credential.
#[test]
fn check_url_examines_empty_user_info() {
    assert!(check_url(&url("http://@93.184.216.34/")).is_ok());
    assert!(check_url(&url("http://:@93.184.216.34/")).is_ok());
    assert_eq!(
        check_url(&url("http://:pass@93.184.216.34/")),
        Err(GuardError::Credentials)
    );
}

/// A failed DNS lookup fails closed.
#[test]
fn check_url_refuses_a_host_with_no_dns_answer() {
    assert!(matches!(
        check_url(&url("https://nonexistent.invalid/events")),
        Err(GuardError::Dns(_) | GuardError::NoAddress(_))
    ));
}

#[test]
fn check_url_accepts_plain_http_to_a_public_address() {
    for text in [
        "http://93.184.216.34/podcast.xml",
        "https://93.184.216.34/podcast.xml",
        "https://8.8.8.8/feed.xml",
        "http://93.184.216.34:8080/events",
    ] {
        assert!(check_url(&url(text)).is_ok(), "{text}");
    }
}
