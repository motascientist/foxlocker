//! Per-machine settings. Nothing here is secret.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Where the vault file lives (any folder: local, Drive, a Git checkout).
    pub vault_path: Option<PathBuf>,
    /// Public key seen when this machine first opened the vault. A different
    /// key in the file later means someone replaced the header.
    pub pinned_recipient: Option<String>,
    /// The vault that syncs with GitHub, wherever its folder is: the way back after opening another file.
    pub synced_path: Option<PathBuf>,
    /// "pt" or "en"; empty = follow the system.
    pub lang: String,
    /// "light", "dark" or "system".
    pub theme: String,
    pub autolock_minutes: u32,
    pub clipboard_seconds: u32,
    /// What plays when the vault opens: "full" (chains and sound), "silent" or "off".
    pub unlock_fx: String,
    /// Older setting, kept so existing files still load.
    pub agent_access: bool,
    /// File names of the vaults whose values `fox run` may receive.
    pub agent_vaults: Vec<String>,
    /// Requests the owner chose to always allow: vault, command and entries.
    pub agent_allowed: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            vault_path: None,
            pinned_recipient: None,
            synced_path: None,
            lang: String::new(),
            theme: "system".into(),
            autolock_minutes: 5,
            clipboard_seconds: 30,
            unlock_fx: "full".into(),
            agent_access: false,
            agent_vaults: Vec::new(),
            agent_allowed: Vec::new(),
        }
    }
}

const HOME: &str = "foxlocker";
/// The folder's name while the app was called Local Password.
const LEGACY_HOME: &str = "localpassword";

pub fn dir() -> PathBuf {
    if let Ok(custom) = std::env::var("FOX_HOME") {
        return PathBuf::from(custom);
    }
    // This crate's own tests never touch the profile of whoever runs them.
    #[cfg(test)]
    return std::env::temp_dir().join("foxlocker-core-tests");
    #[cfg(not(test))]
    home_under(&dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")))
}

/// The folder in use under `base`: the new name, or the old one while it has
/// not been moved. Only looks.
fn home_under(base: &Path) -> PathBuf {
    let (new, old) = (base.join(HOME), base.join(LEGACY_HOME));
    if !new.exists() && old.exists() { old } else { new }
}

/// Called once when the app or the command starts: a folder left under the
/// app's first name is moved to the new one, with everything in it (settings,
/// this computer's key, the synced vault).
pub fn adopt_legacy_home() {
    if std::env::var_os("FOX_HOME").is_none() {
        move_legacy_home(&dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")));
    }
}

/// Returns whether a folder was moved. If it cannot be moved now it stays
/// where it is and keeps being used from there.
pub fn move_legacy_home(base: &Path) -> bool {
    let (new, old) = (base.join(HOME), base.join(LEGACY_HOME));
    if new.exists() || !old.exists() || std::fs::rename(&old, &new).is_err() {
        return false;
    }
    // The saved vault path may point inside the folder that just moved.
    let file = new.join("config.json");
    let saved = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<Config>(&t).ok());
    if let Some(mut config) = saved {
        let inside = config.vault_path.as_ref().and_then(|p| {
            let (path, prefix) = (p.to_string_lossy().to_string(), old.to_string_lossy().to_string());
            let matches = path.len() > prefix.len()
                && path[..prefix.len()].eq_ignore_ascii_case(&prefix)
                && path[prefix.len()..].starts_with(['\\', '/']);
            matches.then(|| path[prefix.len() + 1..].to_string())
        });
        if let Some(inside) = inside {
            config.vault_path = Some(new.join(inside));
            let _ = std::fs::write(&file, serde_json::to_string_pretty(&config).expect("config serializes"));
        }
    }
    true
}

fn file() -> PathBuf {
    dir().join("config.json")
}

/// Where this device keeps the vault key, wrapped with the passphrase.
/// One file per vault key; it never leaves the machine.
pub fn device_key_file(recipient: &str) -> PathBuf {
    let id: String = recipient.chars().filter(|c| c.is_ascii_alphanumeric()).skip(6).take(32).collect();
    dir().join("keys").join(format!("{id}.key"))
}

pub fn load_device_key(recipient: &str) -> Option<String> {
    let text = std::fs::read_to_string(device_key_file(recipient)).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

pub fn save_device_key(recipient: &str, wrapped: &str) -> std::io::Result<()> {
    let file = device_key_file(recipient);
    if let Some(parent) = file.parent() {
        crate::lock::private_dir(parent)?;
    }
    // Written beside and moved into place: a crash never leaves half a key.
    let beside = file.with_extension("key.new");
    crate::lock::write_whole(&file, &beside, wrapped.as_bytes())
}

/// Where this device keeps the last copy of a vault file it trusted: what
/// the seals are compared with when a file comes back changed. One per key
/// and file name. It holds what the vault file holds, nothing more.
pub fn trusted_copy_file(recipient: &str, vault_file: &str) -> PathBuf {
    let key = device_key_file(recipient);
    let id = key.file_stem().and_then(|s| s.to_str()).unwrap_or("vault").to_string();
    let name: String = vault_file.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
    dir().join("keys").join(format!("{id}.{name}.trusted"))
}

pub fn load_trusted_copy(recipient: &str, vault_file: &str) -> Option<String> {
    std::fs::read_to_string(trusted_copy_file(recipient, vault_file)).ok()
}

pub fn save_trusted_copy(recipient: &str, vault_file: &str, text: &str) -> std::io::Result<()> {
    let file = trusted_copy_file(recipient, vault_file);
    if let Some(parent) = file.parent() {
        crate::lock::private_dir(parent)?;
    }
    let beside = file.with_extension("trusted.new");
    crate::lock::write_whole(&file, &beside, text.as_bytes())
}

pub fn activity_file() -> PathBuf {
    dir().join("activity.jsonl")
}

impl Config {
    pub fn load() -> Config {
        std::fs::read_to_string(file())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        crate::lock::private_dir(&dir())?;
        // The settings name the vault and what the agent may run: the owner's business only.
        let beside = file().with_extension("json.new");
        crate::lock::write_whole(&file(), &beside, serde_json::to_string_pretty(self).expect("config serializes").as_bytes())
    }

    /// `FOX_VAULT` wins over the saved path.
    pub fn vault_path(&self) -> Option<PathBuf> {
        std::env::var("FOX_VAULT").ok().map(PathBuf::from).or_else(|| self.vault_path.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_of_the_first_name_moves_once_with_the_vault_path() {
        let base = tempfile::tempdir().unwrap();
        let old = base.path().join(LEGACY_HOME);
        std::fs::create_dir_all(old.join("vault-repo")).unwrap();
        std::fs::create_dir_all(old.join("keys")).unwrap();
        std::fs::write(old.join("keys").join("abc.key"), "wrapped").unwrap();
        std::fs::write(old.join("vault-repo").join("vault.lpw.env"), "#!localpassword 1").unwrap();
        let config = Config { vault_path: Some(old.join("vault-repo").join("vault.lpw.env")), lang: "pt".into(), ..Config::default() };
        std::fs::write(old.join("config.json"), serde_json::to_string(&config).unwrap()).unwrap();
        assert_eq!(home_under(base.path()), old);

        assert!(move_legacy_home(base.path()));
        let new = base.path().join(HOME);
        assert!(!old.exists());
        assert_eq!(home_under(base.path()), new);
        assert_eq!(std::fs::read_to_string(new.join("keys").join("abc.key")).unwrap(), "wrapped");
        let moved: Config = serde_json::from_str(&std::fs::read_to_string(new.join("config.json")).unwrap()).unwrap();
        assert_eq!(moved.vault_path, Some(new.join("vault-repo").join("vault.lpw.env")));
        assert!(moved.vault_path.unwrap().exists());
        assert_eq!(moved.lang, "pt");
        // A second call, or a vault kept somewhere else, changes nothing.
        assert!(!move_legacy_home(base.path()));

        let other = tempfile::tempdir().unwrap();
        let old = other.path().join(LEGACY_HOME);
        std::fs::create_dir_all(&old).unwrap();
        let config = Config { vault_path: Some(PathBuf::from("D:/Drive/vault.lpw.env")), ..Config::default() };
        std::fs::write(old.join("config.json"), serde_json::to_string(&config).unwrap()).unwrap();
        assert!(move_legacy_home(other.path()));
        let kept: Config = serde_json::from_str(&std::fs::read_to_string(other.path().join(HOME).join("config.json")).unwrap()).unwrap();
        assert_eq!(kept.vault_path, Some(PathBuf::from("D:/Drive/vault.lpw.env")));
    }
}
