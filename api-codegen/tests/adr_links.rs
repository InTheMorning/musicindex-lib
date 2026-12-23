//! The document guard runs in the gate.
//!
//! Owner: the project-baseline skill, section "A Binding Rule Lives In A
//! Decision Record". The skill script examines the status rule of `AGENTS.md`
//! and each relative Markdown link of `AGENTS.md` and `docs/`. This test starts
//! the script with no `--skip`, so `cargo test` runs the guard at each gate. The
//! repository has no ADR, so there is no `--bar-from`.

use std::{path::PathBuf, process::Command};

#[test]
fn documents_pass_the_project_baseline_guard() {
    let home = std::env::var_os("HOME").expect("HOME must be set to find the skill script");
    let script =
        PathBuf::from(home).join(".agents/skills/project-baseline/scripts/check_adr_links.py");
    if !script.is_file() {
        // A GitHub runner sets `CI` and does not have the shared skills. On each
        // other host a missing script is an error.
        assert!(
            std::env::var_os("CI").is_some(),
            "project-baseline §A Binding Rule Lives In A Decision Record: the guard script {} is \
             missing. Install the shared skills in ~/.agents/skills.",
            script.display()
        );
        eprintln!(
            "CI: {} is missing. The document guard did not run.",
            script.display()
        );
        return;
    }

    let output = Command::new("python3")
        .arg(&script)
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .output()
        .expect("python3 must start");

    assert!(
        output.status.success(),
        "project-baseline §A Binding Rule Lives In A Decision Record: check_adr_links.py failed \
         with {}. Correct the link or the AGENTS.md status text that it names.\n{}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
