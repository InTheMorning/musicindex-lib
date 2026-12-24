//! The third-party notices of the musicindex-ffi library (api task 043).
//!
//! The test makes the notices from `cargo tree` and `cargo metadata`, and compares them with
//! `ffi/notices/THIRD-PARTY-NOTICES.txt`. Set `UPDATE_NOTICES=1` to write the file.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// The targets of the two phone apps.
const TARGETS: [&str; 4] = [
    "aarch64-apple-ios",
    "aarch64-apple-ios-sim",
    "aarch64-linux-android",
    "x86_64-linux-android",
];

/// License files that a crate package keeps outside its root folder.
/// secp256k1-sys compiles the C library libsecp256k1, which has its own license.
const EXTRA_FILES: [(&str, &str); 1] = [("secp256k1-sys", "depend/secp256k1/COPYING")];

/// The texts for a crate package that has no license file.
const FALLBACK_TEXTS: [(&str, &str); 2] = [("CC0-1.0", "CC0-1.0.txt"), ("MPL-2.0", "MPL-2.0.txt")];

const NOTICES: &str = "notices/THIRD-PARTY-NOTICES.txt";

struct Crate {
    name: String,
    version: String,
    license: String,
    source: String,
    mpl: bool,
    texts: Vec<(String, String)>,
}

fn cargo() -> Command {
    let mut command = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    command.current_dir(workspace());
    command
}

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn run(command: &mut Command) -> String {
    let output = command.output().expect("cargo starts");
    assert!(
        output.status.success(),
        "cargo failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8 output")
}

/// The name and the version of each crate in the binary for one of the targets.
fn tree() -> BTreeSet<(String, String)> {
    let mut crates = BTreeSet::new();
    for target in TARGETS {
        let text = run(cargo().args([
            "tree",
            "-p",
            "musicindex-ffi",
            "-e",
            "normal,no-proc-macro",
            "--target",
            target,
            "--locked",
            "--prefix",
            "none",
            "-f",
            "{p}",
        ]));
        for line in text.lines().filter(|l| !l.is_empty()) {
            let mut words = line.split(' ');
            let name = words.next().expect("name");
            let version = words.next().expect("version").trim_start_matches('v');
            crates.insert((name.to_owned(), version.to_owned()));
        }
    }
    crates
}

fn source_url(package: &Value) -> String {
    let name = package["name"].as_str().expect("name");
    let version = package["version"].as_str().expect("version");
    match package["source"].as_str() {
        Some(source) if source.starts_with("registry+") => {
            format!("https://crates.io/crates/{name}/{version}")
        }
        Some(source) if source.starts_with("git+") => {
            let (url, commit) = source["git+".len()..]
                .split_once('#')
                .expect("git source with a commit");
            let url = url.split('?').next().expect("git URL");
            format!("{url} (commit {commit})")
        }
        other => panic!("{name} {version}: unknown source {other:?}"),
    }
}

fn read_text(path: &Path) -> String {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    lines.join("\n").trim().to_owned()
}

fn license_files(folder: &Path, prefix: &str, files: &mut Vec<(String, PathBuf)>) {
    let mut entries: Vec<_> = fs::read_dir(folder)
        .expect("crate folder")
        .map(|e| e.expect("folder entry").path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path
            .file_name()
            .expect("file name")
            .to_string_lossy()
            .into_owned();
        let upper = name.to_uppercase();
        let wanted = !prefix.is_empty()
            || ["LICEN", "COPYING", "NOTICE", "UNLICENSE"]
                .iter()
                .any(|start| upper.starts_with(start));
        if !wanted {
            continue;
        }
        let shown = format!("{prefix}{name}");
        if path.is_dir() {
            license_files(&path, &format!("{shown}/"), files);
        } else {
            files.push((shown, path));
        }
    }
}

fn texts(package: &Value, name: &str, license: &str) -> Vec<(String, String)> {
    let folder = Path::new(package["manifest_path"].as_str().expect("manifest path"))
        .parent()
        .expect("crate folder")
        .to_path_buf();
    let mut files = Vec::new();
    license_files(&folder, "", &mut files);
    if let Some(file) = package["license_file"].as_str() {
        files.push((file.to_owned(), folder.join(file)));
    }
    for (crate_name, file) in EXTRA_FILES {
        if crate_name == name {
            files.push((file.to_owned(), folder.join(file)));
        }
    }
    files.dedup_by(|a, b| a.0 == b.0);
    if files.is_empty() {
        // These releases omit the MIT text from their package.
        let source_mit = match (name, license) {
            ("fluent-langneg", "Apache-2.0 OR MIT") => Some("fluent-langneg-LICENSE-MIT"),
            ("intl_pluralrules", "Apache-2.0/MIT") => Some("intl_pluralrules-LICENSE-MIT"),
            _ => None,
        };
        let (label, text) = if let Some(text) = source_mit {
            ("LICENSE-MIT from the source repository".into(), text)
        } else {
            let (_, text) = FALLBACK_TEXTS
                .iter()
                .find(|(id, _)| *id == license)
                .unwrap_or_else(|| {
                    panic!(
                        "api task 043: the crate {name} has no license file and no fallback text for \
                         {license}. Add the text to ffi/notices/texts/ and to FALLBACK_TEXTS."
                    )
                });
            (format!("standard {license} text"), *text)
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("notices/texts")
            .join(text);
        return vec![(label, read_text(&path))];
    }
    files
        .into_iter()
        .map(|(shown, path)| (shown, read_text(&path)))
        .collect()
}

fn crates() -> Vec<Crate> {
    let metadata: Value = serde_json::from_str(&run(cargo().args([
        "metadata",
        "--format-version",
        "1",
        "--locked",
    ])))
    .expect("cargo metadata JSON");
    let members: BTreeSet<&str> = metadata["workspace_members"]
        .as_array()
        .expect("workspace members")
        .iter()
        .map(|m| m.as_str().expect("member id"))
        .collect();
    let packages: BTreeMap<(String, String), &Value> = metadata["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .filter(|p| !members.contains(p["id"].as_str().expect("package id")))
        .map(|p| {
            let key = (
                p["name"].as_str().expect("name").to_owned(),
                p["version"].as_str().expect("version").to_owned(),
            );
            (key, p)
        })
        .collect();
    tree()
        .into_iter()
        .filter_map(|key| packages.get(&key).map(|p| (key, *p)))
        .map(|((name, version), package)| {
            let license = package["license"].as_str().map_or_else(
                || {
                    assert!(
                        package["license_file"].is_string(),
                        "api task 043: the crate {name} {version} has no license field and no \
                         license file. Examine the crate before it goes into the apps."
                    );
                    "see the license text".to_owned()
                },
                str::to_owned,
            );
            Crate {
                source: source_url(package),
                mpl: license.contains("MPL-2.0"),
                texts: texts(package, &name, &license),
                name,
                version,
                license,
            }
        })
        .collect()
}

fn notices() -> String {
    let crates = crates();
    let mut out = String::new();
    out.push_str(
        "Third-party notices of the musicindex-ffi library\n\
         =================================================\n\n\
         The Rainbrook apps for iPhone and Android contain the musicindex-ffi library.\n\
         This file gives the license of each third-party Rust crate in that library,\n\
         and the text of each license.\n\n\
         The crates of musicindex-lib are under AGPL-3.0-only with the app store\n\
         permission in LICENSE-EXCEPTION. Their source is at\n\
         https://github.com/InTheMorning/musicindex-lib.\n\n",
    );
    let _ = writeln!(out, "Targets: {}.", TARGETS.join(", "));
    out.push_str(
        "Made by ffi/tests/third_party_notices.rs. Do not edit this file.\n\n\
         Crates\n------\n\n",
    );
    for c in &crates {
        let _ = writeln!(
            out,
            "{} {}\n  License: {}\n  Source: {}\n",
            c.name, c.version, c.license, c.source
        );
    }
    out.push_str(
        "Source of the MPL-2.0 crates\n----------------------------\n\n\
         These crates are under the Mozilla Public License 2.0. Their source code is at\n\
         these addresses:\n\n",
    );
    for c in crates.iter().filter(|c| c.mpl) {
        let _ = writeln!(out, "{} {}: {}", c.name, c.version, c.source);
    }
    out.push_str("\nLicense texts\n-------------\n");
    let mut groups: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for c in &crates {
        for (file, text) in &c.texts {
            groups
                .entry(text.as_str())
                .or_default()
                .push(format!("{} {} ({file})", c.name, c.version));
        }
    }
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by(|a, b| a.1.cmp(&b.1));
    for (text, users) in groups {
        let _ = write!(out, "\nThis text applies to:\n");
        for user in users {
            let _ = writeln!(out, "  {user}");
        }
        let _ = write!(out, "\n{text}\n\n{}\n", "-".repeat(72));
    }
    out.push_str(&standard_library());
    out
}

/// The notices of the Rust standard library, which the binary links statically.
/// The `rustc` component of the toolchain installs `COPYRIGHT-library.html`, so the text follows the toolchain of
/// `rust-toolchain.toml`.
fn standard_library() -> String {
    let rustc = || {
        let mut command = Command::new("rustc");
        command.current_dir(workspace());
        command
    };
    let version = run(rustc().arg("--version"));
    let sysroot = run(rustc().args(["--print", "sysroot"]));
    let path = Path::new(sysroot.trim()).join("share/doc/rust/COPYRIGHT-library.html");
    let html = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    format!(
        "\nRust standard library\n---------------------\n\n\
         The binary contains the Rust standard library of {}. This is the text of\n\
         share/doc/rust/COPYRIGHT-library.html of that toolchain.\n\n{}\n",
        version.trim(),
        html_text(&html)
    )
}

/// Gives the text of the notice HTML: the text of `pre` stays as it is, the other text loses its tags and indents.
fn html_text(html: &str) -> String {
    let body = html.split_once("<body>").map_or(html, |(_, b)| b);
    let mut lines: Vec<String> = Vec::new();
    let mut rest = body;
    while !rest.is_empty() {
        let (outside, pre, after) = match rest.split_once("<pre>") {
            Some((outside, tail)) => {
                let (pre, after) = tail.split_once("</pre>").expect("closed pre");
                (outside, Some(pre), after)
            }
            None => (rest, None, ""),
        };
        for line in strip_tags(outside).lines() {
            let line = decode(line.trim());
            if !line.is_empty() || lines.last().is_some_and(|l| !l.is_empty()) {
                lines.push(line);
            }
        }
        if let Some(pre) = pre {
            lines.extend(decode(pre).lines().map(|l| l.trim_end().to_owned()));
            lines.push(String::new());
        }
        rest = after;
    }
    lines.join("\n").trim().to_owned()
}

fn strip_tags(text: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in text.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn decode(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let entity = tail.find(';').map(|end| &tail[1..end]);
        let decoded = match entity {
            Some("amp") => Some('&'),
            Some("lt") => Some('<'),
            Some("gt") => Some('>'),
            Some("quot") => Some('"'),
            Some("apos") => Some('\''),
            Some(e) if e.starts_with('#') => e[1..].parse::<u32>().ok().and_then(char::from_u32),
            _ => None,
        };
        if let (Some(c), Some(e)) = (decoded, entity) {
            out.push(c);
            rest = &tail[e.len() + 2..];
        } else {
            out.push('&');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    out
}

#[test]
fn third_party_notices_are_current() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(NOTICES);
    let made = notices();
    if std::env::var_os("UPDATE_NOTICES").is_some() {
        fs::write(&path, &made).expect("write the notices");
        return;
    }
    let stored = fs::read_to_string(&path).unwrap_or_default();
    assert!(
        stored == made,
        "api task 043: ffi/{NOTICES} is old. The crates of musicindex-ffi or their licenses \
         changed. Run `UPDATE_NOTICES=1 cargo test -p musicindex-ffi --test third_party_notices`, \
         read the diff, and commit the file."
    );
}
