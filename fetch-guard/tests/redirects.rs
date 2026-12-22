//! The redirect vectors of stophammer `tests/ssrf_redirect_tests.rs`
//! (stophammer commit 563725e), for `GuardedFetch::fetch`.
//!
//! The test server is on the loopback address, so each fetch accepts that
//! one socket address with `accept_address_for_tests`. Each other loopback
//! address and port stays refused. That method exists only in a build with
//! debug assertions.

#![cfg(debug_assertions)]

use std::{net::SocketAddr, time::Duration};

use musicindex_fetch_guard::{GuardError, GuardedFetch, HopRequest};
use url::Url;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn server_addr(server: &MockServer) -> SocketAddr {
    *server.address()
}

fn guarded(server: &MockServer) -> GuardedFetch {
    GuardedFetch::new("musicindex-fetch-guard-test").accept_address_for_tests(server_addr(server))
}

fn server_url(server: &MockServer) -> Url {
    Url::parse(&server.uri()).expect("server URL")
}

async fn redirect_server(location: &str) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(302).insert_header("Location", location))
        .mount(&server)
        .await;
    server
}

async fn fetch_redirect(location: &str) -> Result<Vec<u8>, GuardError> {
    let server = redirect_server(location).await;
    guarded(&server).fetch(&server_url(&server)).await
}

#[tokio::test]
async fn redirect_to_a_private_address_is_blocked() {
    for (location, refused) in [
        ("http://127.0.0.1:9999/secret", "127.0.0.1"),
        ("http://127.0.0.2/secret", "127.0.0.2"),
        (
            "http://169.254.169.254/latest/meta-data/",
            "169.254.169.254",
        ),
        ("http://10.0.0.1:8080/internal", "10.0.0.1"),
        ("http://192.168.1.1/admin", "192.168.1.1"),
        ("http://172.16.0.1/internal", "172.16.0.1"),
    ] {
        assert_eq!(
            fetch_redirect(location).await,
            Err(GuardError::Address(refused.parse().expect("addr"))),
            "{location}"
        );
    }
}

#[tokio::test]
async fn redirect_to_a_file_url_is_blocked() {
    assert_eq!(
        fetch_redirect("file:///etc/passwd").await,
        Err(GuardError::Scheme("file".to_owned()))
    );
}

#[tokio::test]
async fn redirect_with_credentials_is_blocked() {
    let server = MockServer::start().await;
    let location = format!("http://user:pass@{}/next", server_addr(&server));
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(302).insert_header("Location", location.as_str()))
        .mount(&server)
        .await;
    assert_eq!(
        guarded(&server).fetch(&server_url(&server)).await,
        Err(GuardError::Credentials)
    );
}

#[tokio::test]
async fn direct_fetch_gives_the_body_bytes() {
    let server = MockServer::start().await;
    let body = b"\xEF\xBB\xBF1\n00:00:01,000 --> 00:00:02,000\nHello\n".to_vec();
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(body.clone()))
        .mount(&server)
        .await;
    assert_eq!(guarded(&server).fetch(&server_url(&server)).await, Ok(body));
}

#[tokio::test]
async fn relative_redirect_on_the_same_server_is_followed() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/start"))
        .respond_with(ResponseTemplate::new(301).insert_header("Location", "/end"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/end"))
        .respond_with(ResponseTemplate::new(200).set_body_string("done"))
        .mount(&server)
        .await;
    let start = server_url(&server).join("/start").expect("URL");
    assert_eq!(guarded(&server).fetch(&start).await, Ok(b"done".to_vec()));
}

#[tokio::test]
async fn the_redirect_limit_is_enforced() {
    let server = MockServer::start().await;
    let location = format!("{}/other", server.uri());
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(302).insert_header("Location", location.as_str()))
        .mount(&server)
        .await;
    for max_redirects in [0, 3] {
        assert_eq!(
            guarded(&server)
                .with_max_redirects(max_redirects)
                .fetch(&server_url(&server))
                .await,
            Err(GuardError::TooManyRedirects(max_redirects))
        );
    }
}

#[tokio::test]
async fn an_oversized_body_is_refused() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("x".repeat(1024)))
        .mount(&server)
        .await;
    assert_eq!(
        guarded(&server)
            .with_max_body_bytes(100)
            .fetch(&server_url(&server))
            .await,
        Err(GuardError::TooLarge(100))
    );
}

#[tokio::test]
async fn an_error_status_is_refused() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    assert_eq!(
        guarded(&server).fetch(&server_url(&server)).await,
        Err(GuardError::Status(404))
    );
}

/// With the default rule, the test server on the loopback address is refused
/// before a request.
#[tokio::test]
async fn the_default_rule_refuses_the_test_server() {
    let server = MockServer::start().await;
    assert_eq!(
        GuardedFetch::new("musicindex-fetch-guard-test")
            .fetch(&server_url(&server))
            .await,
        Err(GuardError::Address(server_addr(&server).ip()))
    );
}

/// A chain limit too large for the clock gives no panic.
#[tokio::test]
async fn a_very_large_chain_limit_gives_no_panic() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
        .mount(&server)
        .await;
    assert_eq!(
        guarded(&server)
            .with_timeouts(std::time::Duration::from_secs(10), std::time::Duration::MAX)
            .fetch(&server_url(&server))
            .await,
        Ok(b"ok".to_vec())
    );
}

/// A `Location` with another form of a reserved address is refused. The
/// `url` crate changes each form to the usual form before the check.
#[tokio::test]
async fn redirect_to_another_form_of_a_reserved_address_is_blocked() {
    for (location, refused) in [
        ("http://2130706433:9999/secret", "127.0.0.1"),
        ("http://0x7f.1:9999/secret", "127.0.0.1"),
        ("HTTP://10.0.0.1./internal", "10.0.0.1"),
        (
            "http://[::ffff:169.254.169.254]/latest/",
            "::ffff:169.254.169.254",
        ),
        ("http://[64:ff9b::a00:1]/internal", "64:ff9b::a00:1"),
    ] {
        assert_eq!(
            fetch_redirect(location).await,
            Err(GuardError::Address(refused.parse().expect("addr"))),
            "{location}"
        );
    }
}

#[tokio::test]
async fn redirect_to_another_scheme_is_blocked() {
    for (location, scheme) in [
        ("gopher://example.com/", "gopher"),
        ("data:text/xml,<rss/>", "data"),
    ] {
        assert_eq!(
            fetch_redirect(location).await,
            Err(GuardError::Scheme(scheme.to_owned())),
            "{location}"
        );
    }
}

/// A failed DNS lookup fails closed, for the first hop and for a redirect.
#[tokio::test]
async fn a_host_with_no_dns_answer_is_refused() {
    let url = Url::parse("https://nonexistent.invalid/events").expect("URL");
    assert!(matches!(
        GuardedFetch::new("musicindex-fetch-guard-test")
            .fetch(&url)
            .await,
        Err(GuardError::Dns(_) | GuardError::NoAddress(_))
    ));
    assert!(matches!(
        fetch_redirect("https://nonexistent.invalid/events").await,
        Err(GuardError::Dns(_) | GuardError::NoAddress(_))
    ));
}

#[tokio::test]
async fn hop_returns_the_body_and_validators() {
    let server = MockServer::start().await;
    let last_modified = "Mon, 21 Dec 2026 12:00:00 GMT";
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("image")
                .insert_header("ETag", "\"cover\"")
                .insert_header("Last-Modified", last_modified)
                .insert_header("Retry-After", b"\xFF".as_slice()),
        )
        .mount(&server)
        .await;

    let url = server_url(&server);
    let hop = guarded(&server)
        .hop(&url, &HopRequest::default())
        .await
        .expect("hop response");
    assert_eq!(hop.url, url);
    assert_eq!(hop.status, 200);
    assert_eq!(hop.body, b"image");
    assert_eq!(hop.etag.as_deref(), Some("\"cover\""));
    assert_eq!(hop.last_modified.as_deref(), Some(last_modified));
    assert_eq!(hop.retry_after, None);
    assert_eq!(hop.location, None);
}

#[tokio::test]
async fn hop_returns_the_relative_location_without_following_it() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/covers/start"))
        .respond_with(
            ResponseTemplate::new(301)
                .insert_header("Location", "end")
                .set_body_string("redirect"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let base = server_url(&server);
    let hop = guarded(&server)
        .with_max_redirects(0)
        .with_max_body_bytes(0)
        .hop(
            &base.join("covers/start").expect("request URL"),
            &HopRequest::default(),
        )
        .await
        .expect("hop response");
    assert_eq!(hop.status, 301);
    assert_eq!(hop.body, b"");
    assert_eq!(
        hop.location,
        Some(base.join("covers/end").expect("target URL"))
    );
    assert_eq!(
        server.received_requests().await.expect("request log").len(),
        1
    );
}

#[tokio::test]
async fn hop_sends_both_conditions_and_returns_304() {
    let server = MockServer::start().await;
    let etag = "\"cover\"";
    let last_modified = "Mon, 21 Dec 2026 12:00:00 GMT";
    Mock::given(method("GET"))
        .and(header("If-None-Match", etag))
        .respond_with(ResponseTemplate::new(304))
        .expect(1)
        .mount(&server)
        .await;

    let request = HopRequest {
        if_none_match: Some(etag.to_owned()),
        if_modified_since: Some(last_modified.to_owned()),
        ..HopRequest::default()
    };
    let hop = guarded(&server)
        .hop(&server_url(&server), &request)
        .await
        .expect("hop response");
    assert_eq!(hop.status, 304);
    assert_eq!(hop.body, b"");
    assert_eq!(hop.location, None);
    let requests = server.received_requests().await.expect("request log");
    assert_eq!(requests[0].headers["If-Modified-Since"], last_modified);
}

#[tokio::test]
async fn hop_returns_the_retry_after_and_body_of_a_429() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "120")
                .set_body_string("rate limit"),
        )
        .mount(&server)
        .await;

    let url = server_url(&server);
    let fetch = guarded(&server);
    let hop = fetch
        .hop(&url, &HopRequest::default())
        .await
        .expect("hop response");
    assert_eq!(hop.status, 429);
    assert_eq!(hop.body, b"rate limit");
    assert_eq!(hop.retry_after.as_deref(), Some("120"));

    let fetch = fetch.with_max_body_bytes(0);
    let hop = fetch
        .hop(&url, &HopRequest::default())
        .await
        .expect("an error status with a large body keeps its status");
    assert_eq!((hop.status, hop.body.len()), (429, 0));
    assert_eq!(hop.retry_after.as_deref(), Some("120"));
    assert_eq!(fetch.fetch(&url).await, Err(GuardError::Status(429)));
}

/// Answers one request with `answer` and closes the connection.
fn raw_server(answer: &'static str) -> SocketAddr {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("address");
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut request = Vec::new();
        let mut buffer = [0; 1024];
        while !request.windows(4).any(|end| end == b"\r\n\r\n") {
            let read = stream.read(&mut buffer).expect("read the request");
            assert!(read > 0, "the request ends before its headers");
            request.extend_from_slice(&buffer[..read]);
        }
        stream.write_all(answer.as_bytes()).expect("write");
    });
    addr
}

async fn raw_hop(answer: &'static str) -> Result<musicindex_fetch_guard::Hop, GuardError> {
    let addr = raw_server(answer);
    let url = Url::parse(&format!("http://{addr}/")).expect("URL");
    GuardedFetch::new("musicindex-fetch-guard-test")
        .accept_address_for_tests(addr)
        .hop(&url, &HopRequest::default())
        .await
}

/// The server closes the connection before the end of the body. An error status
/// stays, and a success status gives an error.
#[tokio::test]
async fn hop_keeps_an_error_status_with_an_incomplete_body() {
    let hop = raw_hop(
        "HTTP/1.1 503 Service Unavailable\r\nRetry-After: 60\r\nContent-Length: 100\r\n\r\npart",
    )
    .await
    .expect("the hop keeps the status");
    assert_eq!((hop.status, hop.body.len()), (503, 0));
    assert_eq!(hop.retry_after.as_deref(), Some("60"));

    let result = raw_hop("HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\npart").await;
    assert!(matches!(result, Err(GuardError::Request(_))), "{result:?}");
}

#[tokio::test]
async fn hop_reads_a_location_with_raw_utf_8() {
    let hop =
        raw_hop("HTTP/1.1 302 Found\r\nLocation: /caf\u{e9}.jpg\r\nContent-Length: 0\r\n\r\n")
            .await
            .expect("the hop reads the location");
    assert_eq!(hop.location.expect("location").path(), "/caf%C3%A9.jpg");
}

#[tokio::test]
async fn hop_ignores_the_location_of_a_200() {
    let hop = raw_hop("HTTP/1.1 200 OK\r\nLocation: http://[\r\nContent-Length: 2\r\n\r\nok")
        .await
        .expect("a 200 has no redirect");
    assert_eq!(hop.location, None);
    assert_eq!(hop.body, b"ok");
}

#[tokio::test]
async fn hop_refuses_a_nonpublic_address_before_sending_a_request() {
    let server = MockServer::start().await;
    let result = GuardedFetch::new("musicindex-fetch-guard-test")
        .hop(&server_url(&server), &HopRequest::default())
        .await;
    assert!(matches!(result, Err(GuardError::Address(ip)) if ip == server_addr(&server).ip()));
    assert!(
        server
            .received_requests()
            .await
            .expect("request log")
            .is_empty()
    );
}

#[tokio::test]
async fn hop_refuses_an_invalid_location() {
    let server = redirect_server("http://[").await;
    let url = server_url(&server);
    let fetch = guarded(&server).with_max_redirects(0);
    assert!(matches!(
        fetch.hop(&url, &HopRequest::default()).await,
        Err(GuardError::BadLocation(_))
    ));
    assert_eq!(
        fetch.fetch(&url).await,
        Err(GuardError::TooManyRedirects(0))
    );
}

#[tokio::test]
async fn hop_uses_the_shorter_timeout() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_millis(300)))
        .mount(&server)
        .await;

    let url = server_url(&server);
    let short = Duration::from_millis(50);
    let long = Duration::from_secs(2);
    for (hop_timeout, request_timeout) in [(long, short), (short, long)] {
        let fetch = guarded(&server).with_timeouts(hop_timeout, long);
        let request = HopRequest {
            timeout: Some(request_timeout),
            ..HopRequest::default()
        };
        assert!(matches!(
            fetch.hop(&url, &request).await,
            Err(GuardError::Timeout)
        ));
    }
}
