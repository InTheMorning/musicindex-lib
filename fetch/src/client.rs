//! The shared address checks for the blocking HTTP clients.

use std::error::Error;
use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;

use musicindex_fetch_guard::{GuardError, check_url_without_dns, is_public_ip};
use reqwest::blocking::{Client, ClientBuilder};
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::redirect::{Action, Attempt, Policy};

/// An address refusal in the source chain of a `reqwest::Error`
///
/// The default clients refuse credentials and nonpublic addresses at each redirect hop.
#[derive(Clone, Debug)]
pub struct AddressError {
    /// The cause from the shared address guard.
    pub reason: GuardError,
}

impl fmt::Display for AddressError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.reason.fmt(formatter)
    }
}

impl Error for AddressError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.reason)
    }
}

impl From<GuardError> for AddressError {
    fn from(reason: GuardError) -> Self {
        Self { reason }
    }
}

#[derive(Debug)]
struct PublicResolver;

fn checked_addresses(host: &str, addrs: Vec<SocketAddr>) -> Result<Addrs, AddressError> {
    if addrs.is_empty() {
        return Err(GuardError::NoAddress(host.to_owned()).into());
    }
    if let Some(addr) = addrs.iter().find(|addr| !is_public_ip(addr.ip())) {
        return Err(GuardError::Address(addr.ip()).into());
    }
    Ok(Box::new(addrs.into_iter()))
}

impl Resolve for PublicResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let addrs = tokio::net::lookup_host((name.as_str(), 0)).await?.collect();
            checked_addresses(name.as_str(), addrs)
                .map_err(|error| Box::new(error) as Box<dyn Error + Send + Sync>)
        })
    }
}

pub(crate) fn check_url(url: &reqwest::Url, internal_addresses: bool) -> Result<(), GuardError> {
    if internal_addresses {
        Ok(())
    } else {
        check_url_without_dns(url)
    }
}

fn redirect(attempt: Attempt<'_>, internal_addresses: bool) -> Action {
    if let Err(reason) = check_url(attempt.url(), internal_addresses) {
        return attempt.error(AddressError { reason });
    }
    if attempt.previous().len() >= 10 {
        attempt.error("too many redirects")
    } else if matches!(attempt.url().scheme(), "http" | "https") {
        attempt.follow()
    } else {
        attempt.stop()
    }
}

pub(crate) fn client_builder(internal_addresses: bool) -> ClientBuilder {
    let builder = Client::builder().redirect(Policy::custom(move |attempt| {
        redirect(attempt, internal_addresses)
    }));
    if internal_addresses {
        builder
    } else {
        builder.no_proxy().dns_resolver(Arc::new(PublicResolver))
    }
}

pub(crate) fn blocked_reason(error: &reqwest::Error) -> Option<String> {
    let mut current: &(dyn Error + 'static) = error;
    loop {
        if let Some(blocked) = current.downcast_ref::<AddressError>() {
            return Some(blocked.reason.to_string());
        }
        current = current.source()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirect_policy_checks_each_url_without_dns() {
        for url in [
            "http://169.254.169.254/latest/meta-data/",
            "http://10.0.0.1/",
            "http://[::1]/",
            "https://user@example.com/",
            "http://127.0.0.1/",
        ] {
            let url = reqwest::Url::parse(url).unwrap();
            assert!(
                check_url(&url, false).is_err(),
                "ADR 0136 R-PUBLIC-1: the redirect check must refuse {url}. Keep check_url_without_dns in the redirect policy."
            );
        }
        let url = reqwest::Url::parse("https://example.com/").unwrap();
        assert!(
            check_url(&url, false).is_ok(),
            "ADR 0136 R-PUBLIC-1: the redirect check must permit a public URL."
        );
    }

    #[test]
    fn dns_refusal_is_in_the_reqwest_error_source_chain() {
        let client = client_builder(false).build().unwrap();
        let error = client.get("http://localhost/").send().unwrap_err();
        let mut source: &(dyn Error + 'static) = &error;
        loop {
            if let Some(refused) = source.downcast_ref::<AddressError>() {
                assert!(matches!(refused.reason, GuardError::Address(_)));
                break;
            }
            source = source.source().expect(
                "ADR 0136 R-PUBLIC-1: the source chain must keep the AddressError of the resolver",
            );
        }
    }

    #[test]
    fn redirect_policy_refuses_a_loopback_location() {
        use std::io::{BufRead, BufReader, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
            }
            stream.write_all(b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
        });
        // The test pins its first hop to a local server. The redirect keeps the public address rule.
        let client = client_builder(false)
            .resolve("example.com", addr)
            .build()
            .unwrap();
        let error = client
            .get(format!("http://example.com:{}/", addr.port()))
            .send()
            .unwrap_err();
        assert!(
            error.is_redirect(),
            "ADR 0136 R-PUBLIC-1: the redirect policy must refuse a loopback hop"
        );
        assert!(blocked_reason(&error).unwrap().contains("127.0.0.1"));
        server.join().unwrap();
    }

    #[test]
    fn one_nonpublic_address_refuses_the_full_dns_answer() {
        let public = "8.8.8.8:0".parse().unwrap();
        let private = "127.0.0.1:0".parse().unwrap();
        assert!(
            checked_addresses("test", vec![public, private]).is_err(),
            "ADR 0136 R-PUBLIC-1: one nonpublic DNS address refuses the answer"
        );
        assert!(
            checked_addresses("test", vec![private, public]).is_err(),
            "ADR 0136 R-PUBLIC-1: one nonpublic DNS address refuses the answer"
        );
        assert!(checked_addresses("test", vec![]).is_err());
        assert_eq!(
            checked_addresses("test", vec![public])
                .unwrap()
                .collect::<Vec<_>>(),
            vec![public]
        );
    }
}
