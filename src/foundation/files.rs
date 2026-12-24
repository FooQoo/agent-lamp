//! The app's own files, readable only by the user.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

fn owner_only(options: &mut OpenOptions) -> &mut OpenOptions {
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(options, 0o600);
    options
}

pub fn append(path: &Path) -> io::Result<File> {
    create_parent(path)?;
    owner_only(OpenOptions::new().create(true).append(true)).open(path)
}

/// Write a file in one step: a reader never sees half of it.
pub fn write(path: &Path, content: &[u8]) -> io::Result<()> {
    create_parent(path)?;
    let temporary = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut file =
        owner_only(OpenOptions::new().create(true).write(true).truncate(true)).open(&temporary)?;
    file.write_all(content)?;
    drop(file);
    std::fs::rename(&temporary, path)
}

/// Take the lock at `path` if nobody holds it. Dropping the file releases it.
pub fn try_lock(path: &Path) -> Option<File> {
    let file = append(path).ok()?;
    file.try_lock().ok()?;
    Some(file)
}

fn create_parent(path: &Path) -> io::Result<()> {
    match path.parent() {
        Some(parent) => std::fs::create_dir_all(parent),
        None => Ok(()),
    }
}
