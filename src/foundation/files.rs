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
    // Windows cannot lock a file that is open only for appending.
    owner_only(OpenOptions::new().create(true).read(true).append(true)).open(path)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("agent-lamp-{name}-{}", std::process::id()))
    }

    #[test]
    fn a_written_file_is_whole_and_leaves_nothing_else() {
        let dir = folder("files");
        let path = dir.join("deep/token");
        write(&path, b"one").unwrap();
        write(&path, b"two").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"two");
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap()).unwrap().count(),
            1
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_lock_is_held_until_it_is_dropped() {
        let dir = folder("lock");
        let path = dir.join("start.lock");
        let held = try_lock(&path).unwrap();
        assert!(try_lock(&path).is_none());
        drop(held);
        assert!(try_lock(&path).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
