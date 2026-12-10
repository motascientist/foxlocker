//! GitHub sync for the window: connect a private repository once, then every
//! change is committed and pushed in the background.

use std::path::PathBuf;

use foxlocker_core::seal::{self, SealKey};
use foxlocker_core::{config, sync, Vault};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::{lock, Inner, Shared};

#[derive(Clone, Default, Serialize)]
pub struct SyncView {
    pub enabled: bool,
    /// idle | syncing | ok | error
    pub state: String,
    pub error: String,
    /// owner/name
    pub repo: String,
}

pub fn refresh_enabled(inner: &mut Inner) {
    let path = inner.path();
    let enabled = path.as_deref().map(sync::enabled).unwrap_or(false);
    if enabled != inner.sync.enabled {
        inner.sync = SyncView {
            enabled,
            state: "idle".into(),
            error: String::new(),
            repo: path.as_deref().and_then(sync::remote_label).unwrap_or_default(),
        };
    }
}

fn background(app: &AppHandle, shared: &Shared, work: impl FnOnce(&PathBuf, Option<SealKey>) -> Result<(), String> + Send + 'static) {
    let (app, shared) = (app.clone(), shared.clone());
    // Everything, including the first lock, happens off the caller's thread:
    // callers may still be holding the state lock.
    std::thread::spawn(move || {
        let (path, seal) = {
            let mut inner = lock(&shared);
            if !inner.sync.enabled {
                return;
            }
            inner.sync.state = "syncing".into();
            (inner.path(), inner.key.as_ref().and_then(|key| key.seal_key().ok()))
        };
        let Some(path) = path else { return };
        let _ = app.emit("sync", ());
        let outcome = work(&path, seal);
        {
            let mut inner = lock(&shared);
            inner.sync.state = if outcome.is_ok() { "ok" } else { "error" }.into();
            inner.sync.error = outcome.err().unwrap_or_default();
            let _ = inner.reload();
        }
        let _ = app.emit("sync", ());
    });
}

/// Commit, pull and push. Unlocked, two copies that changed apart are
/// joined here, entry by entry; locked, Git's own merge is all there is.
fn sync(path: &PathBuf, seal: Option<SealKey>, message: &str) -> Result<(), String> {
    match seal {
        Some(seal) => sync::sync_joining(path, message, &|base, ours, theirs| join(&seal, base, ours, theirs)),
        None => sync::sync(path, message),
    }
}

/// Two copies of the vault that changed on two devices, as one.
fn join(seal: &SealKey, base: Option<&str>, ours: &str, theirs: &str) -> Result<String, String> {
    let read = |text: &str| Vault::parse(text).map_err(|e| e.to_string());
    let (ours, theirs) = (read(ours)?, read(theirs)?);
    let base = base.and_then(|text| Vault::parse(text).ok());
    let mut joined = seal::merge(base.as_ref(), &ours, &theirs).map_err(|e| e.to_string())?;
    if ours.trusted(seal) && theirs.trusted(seal) {
        // Both were left by a device that holds the key: so is their union.
        joined.seal_list(seal, joined.seal_version + 1);
    } else {
        // Something in the other copy was not sealed by the owner. The list
        // keeps the seal of this device's copy, which no longer fits, and
        // the window shows what came in for the person to decide.
        joined.seal_version = ours.seal_version;
        joined.seal_mac = ours.seal_mac.clone();
    }
    Ok(joined.serialize())
}

/// Commit, pull and push after a change made in the window.
pub fn after_change(app: &AppHandle, shared: &Shared, message: String) {
    background(app, shared, move |path, seal| sync(path, seal, &message));
}

/// Fetch what other machines pushed.
pub fn pull_then(app: &AppHandle, shared: &Shared) {
    background(app, shared, |path, seal| sync(path, seal, "sync"));
}

#[tauri::command]
pub fn sync_status(state: State<Shared>) -> SyncView {
    lock(&state).sync.clone()
}

#[tauri::command]
pub fn sync_now(app: AppHandle, state: State<Shared>) {
    pull_then(&app, state.inner());
}

#[derive(Serialize)]
pub struct Connected {
    /// moved: the open vault now lives in the repository
    /// found: the repository already had a vault; it is now the open one
    /// empty: nothing anywhere yet; create the vault at `path`
    outcome: &'static str,
    path: String,
}

#[tauri::command]
pub async fn github_connect(app: AppHandle, state: State<'_, Shared>, repo: String, token: String) -> Result<Connected, String> {
    let (owner, name) = sync::parse_repo(&repo).ok_or("bad_repo")?;
    let token = token.trim().to_string();
    let dest = config::dir().join("vault-repo");
    let current = {
        let inner = lock(&state);
        if inner.sync.enabled {
            return Err("already".into());
        }
        inner.path().filter(|p| p.exists())
    };
    if dest.exists() {
        // A leftover from an earlier attempt is set aside, never deleted.
        let stamp = foxlocker_core::now().replace(':', "-");
        std::fs::rename(&dest, config::dir().join(format!("vault-repo.{stamp}"))).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(config::dir()).map_err(|e| e.to_string())?;
    let vault_file = sync::connect(&owner, &name, &token, &dest)?;
    let shown = vault_file.display().to_string();

    let outcome = match (vault_file.exists(), current) {
        (true, Some(_)) => {
            let _ = std::fs::remove_dir_all(&dest);
            return Err("remote_has_vault".into());
        }
        (true, None) => {
            let vault = Vault::load(&vault_file).map_err(|e| e.to_string())?;
            let mut inner = lock(&state);
            inner.config.vault_path = Some(vault_file.clone());
            inner.config.pinned_recipient = None;
            inner.config.save().map_err(|e| e.to_string())?;
            inner.vault = Some(vault);
            inner.key = None;
            inner.mtime = None;
            refresh_enabled(&mut inner);
            "found"
        }
        (false, Some(current)) => {
            std::fs::copy(&current, &vault_file).map_err(|e| e.to_string())?;
            let mut inner = lock(&state);
            inner.config.vault_path = Some(vault_file.clone());
            inner.config.save().map_err(|e| e.to_string())?;
            inner.mtime = std::fs::metadata(&vault_file).and_then(|m| m.modified()).ok();
            refresh_enabled(&mut inner);
            drop(inner);
            after_change(&app, state.inner(), "add vault".into());
            "moved"
        }
        (false, None) => "empty",
    };
    Ok(Connected { outcome, path: shown })
}
