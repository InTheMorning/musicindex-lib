//! Writes `api/src/generated.rs` from `api/openapi/openapi.json` (musicindex ADR
//! 0125 R-API-3). Run it from any folder of the workspace with
//! `cargo run -p musicindex-api-codegen`.

use std::path::Path;
use std::process::ExitCode;

use musicindex_api_codegen::{DOCUMENT_PATH, GENERATED_PATH, generate};

fn main() -> ExitCode {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let document = match std::fs::read_to_string(workspace.join(DOCUMENT_PATH)) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("cannot read {DOCUMENT_PATH}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let text = match generate(&document) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("cannot generate the types: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = std::fs::write(workspace.join(GENERATED_PATH), text) {
        eprintln!("cannot write {GENERATED_PATH}: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
