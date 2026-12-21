//! Tests for index responses and file publication.

use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use musicindex_fetch_guard::GuardError;
use musicindex_runner_common::{files::write_atomic, index::IndexReader};
use serde_json::{Value, json};
use url::Url;

fn reader<F: FnMut(&Url) -> Result<Vec<u8>, GuardError>>(fetch: F) -> IndexReader<F> {
    let base = Url::parse("https://index.example/api/?old=query#fragment").unwrap();
    IndexReader::new(base, fetch, Duration::ZERO).with_pauses(Duration::ZERO, Duration::ZERO)
}

#[test]
fn get_sets_query_pairs_and_clears_the_fragment() {
    let mut index = reader(|url| {
        assert_eq!(
            url.as_str(),
            "https://index.example/api/v1/feeds/a%2Fb?tag=music+%26+more&tag=live"
        );
        Ok(br#"{"data":42}"#.to_vec())
    });

    let result = index
        .get::<u32>(
            &["v1", "feeds", "a/b"],
            &[("tag", "music & more"), ("tag", "live")],
        )
        .unwrap();
    assert_eq!(result, Some(42));
}

#[test]
fn get_returns_none_for_404() {
    let mut calls = 0;
    let mut index = reader(|url| {
        calls += 1;
        assert_eq!(url.as_str(), "https://index.example/api/v1/feeds/missing");
        Err(GuardError::Status(404))
    });

    assert_eq!(
        index
            .get::<Value>(&["v1", "feeds", "missing"], &[])
            .unwrap(),
        None
    );
    assert_eq!(calls, 1);
}

#[test]
fn get_retries_once_after_a_503_or_timeout() {
    for failure in [GuardError::Status(503), GuardError::Timeout] {
        let mut calls = 0;
        let mut index = reader(|_| {
            calls += 1;
            if calls == 1 {
                Err(failure.clone())
            } else {
                Ok(br#"{"data":42}"#.to_vec())
            }
        });

        assert_eq!(index.get::<u32>(&["v1", "feeds"], &[]).unwrap(), Some(42));
        assert_eq!(calls, 2);
    }
}

#[test]
fn get_returns_the_second_failure() {
    let mut calls = 0;
    let mut index = reader(|_| {
        calls += 1;
        Err(GuardError::Status(503))
    });

    let error = index.get::<Value>(&["v1", "feeds"], &[]).unwrap_err();
    assert!(!error.is_throttled());
    assert_eq!(
        error.to_string(),
        "The index request failed: HTTP status 503"
    );
    assert_eq!(calls, 2);
}

#[test]
fn get_returns_a_throttle_error_without_a_retry_for_429() {
    let mut calls = 0;
    let mut index = reader(|_| {
        calls += 1;
        Err(GuardError::Status(429))
    });

    let error = index.get::<Value>(&["v1", "feeds"], &[]).unwrap_err();
    assert!(error.is_throttled());
    assert_eq!(
        error.to_string(),
        "The index request failed: HTTP status 429"
    );
    assert_eq!(calls, 1);
}

#[test]
fn get_raw_keeps_data_and_pagination() {
    let mut index = reader(|_| Ok(br#"{"data":[42],"pagination":{"next":2}}"#.to_vec()));

    assert_eq!(
        index.get_raw::<Value>(&["v1", "feeds"], &[]).unwrap(),
        Some(json!({"data": [42], "pagination": {"next": 2}}))
    );
}

struct TestFolder(PathBuf);

impl TestFolder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "runner-common-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn write_atomic_publishes_the_complete_file() {
    let folder = TestFolder::new();
    let name = "data.json";
    write_atomic(&folder.0, name, |file| file.write_all(b"data\n")).unwrap();

    assert_eq!(fs::read(folder.0.join(name)).unwrap(), b"data\n");
    assert!(!folder.0.join("data.json.tmp").exists());
}

#[test]
fn write_atomic_keeps_the_previous_file_after_a_write_error() {
    let folder = TestFolder::new();
    let name = "data.json";
    let path = folder.0.join(name);
    fs::write(&path, b"old data\n").unwrap();

    let error = write_atomic(&folder.0, name, |file| {
        file.write_all(b"partial data")?;
        Err(io::Error::other("Test write error."))
    })
    .unwrap_err();

    assert_eq!(error.to_string(), "Test write error.");
    assert_eq!(fs::read(path).unwrap(), b"old data\n");
    assert!(!folder.0.join("data.json.tmp").exists());
}
