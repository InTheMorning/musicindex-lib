//! File publication with a temporary file in the same folder.

use std::{
    fs::{self, File},
    io,
    path::Path,
};

/// Writes and publishes a complete file
///
/// Use only one writer for each file name in the folder.
///
/// # Errors
/// Returns an error if the write, synchronization, or rename fails.
/// If folder synchronization fails after the rename, the new file can stay at the destination.
pub fn write_atomic(
    folder: &Path,
    name: &str,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let temporary = folder.join(format!("{name}.tmp"));
    let result = (|| {
        let mut file = File::create(&temporary)?;
        write(&mut file)?;
        file.sync_all()?;
        fs::rename(&temporary, folder.join(name))?;
        File::open(folder)?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
