//! One writer at a time, and nothing half-written.
//!
//! The app and the `fox` command both read the vault file, change it and
//! write it back. Two of them doing so at once would each write what it
//! read plus its own change, and the last one would undo the other's.
//! Whoever is about to do that holds the vault first.
//!
//! The lock is a file in this device's profile, not beside the vault: it
//! only matters between programs on this computer, and a cloud folder or a
//! Git work tree should not see it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

/// How long to wait for another program to finish with the vault.
const WAIT: Duration = Duration::from_secs(10);

/// The vault is held until this is dropped.
pub struct Held(std::fs::File);

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

fn lock_file(vault: &Path) -> PathBuf {
    // One name for the file however its path was written.
    let full = vault.canonicalize().or_else(|_| std::path::absolute(vault)).unwrap_or_else(|_| vault.to_path_buf());
    let digest = Sha256::digest(full.to_string_lossy().to_lowercase().as_bytes());
    let id: String = digest.iter().take(8).map(|byte| format!("{byte:02x}")).collect();
    crate::config::dir().join("locks").join(format!("{id}.lock"))
}

/// Waits for the vault at `vault` to be free and holds it. Hold it from
/// before the file is read until after it is written.
pub fn hold(vault: &Path) -> std::io::Result<Held> {
    hold_for(vault, WAIT)
}

pub fn hold_for(vault: &Path, wait: Duration) -> std::io::Result<Held> {
    let path = lock_file(vault);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path)?;
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Held(file)),
            Err(std::fs::TryLockError::Error(e)) => return Err(e),
            Err(std::fs::TryLockError::WouldBlock) if started.elapsed() >= wait => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "the vault file is in use by another FoxLocker program",
                ));
            }
            Err(std::fs::TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(15)),
        }
    }
}

/// Writes `bytes` beside `path` and moves them into place, after they reached
/// the disk: a crash or a power cut leaves the old file or the new one, never
/// half of either.
pub fn write_whole(path: &Path, beside: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::File::create(beside)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(beside, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_vault_makes_the_next_one_wait() {
        let dir = tempfile::tempdir().unwrap();
        let vault = dir.path().join("vault.fox.env");
        std::fs::write(&vault, "x").unwrap();
        let first = hold(&vault).unwrap();
        // The same file under another spelling of its path is the same vault.
        let spelled = dir.path().join(".").join("VAULT.fox.env");
        let other = if cfg!(windows) { spelled } else { dir.path().join(".").join("vault.fox.env") };
        let refused = hold_for(&other, Duration::from_millis(120));
        assert_eq!(refused.err().map(|e| e.kind()), Some(std::io::ErrorKind::TimedOut));

        let waiting = std::thread::spawn(move || {
            let started = Instant::now();
            let held = hold(&other);
            (held.is_ok(), started.elapsed())
        });
        std::thread::sleep(Duration::from_millis(250));
        drop(first);
        let (got_it, waited) = waiting.join().unwrap();
        assert!(got_it && waited >= Duration::from_millis(200), "{waited:?}");
        // Another vault is not held by this one.
        let elsewhere = dir.path().join("other.fox.env");
        let _one = hold(&vault).unwrap();
        assert!(hold_for(&elsewhere, Duration::from_millis(120)).is_ok());
    }

    #[test]
    fn a_file_is_replaced_whole() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file");
        std::fs::write(&path, "old").unwrap();
        write_whole(&path, &dir.path().join("file.new"), b"new content").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new content");
        assert!(!dir.path().join("file.new").exists());
    }
}
