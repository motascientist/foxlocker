//! GitHub sync for the window: connect a private repository once, then every
//! change is committed and pushed in the background.

use std::path::PathBuf;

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

fn background(app: &AppHandle, shared: &Shared, work: impl FnOnce(&PathBuf) -> Result<(), String> + Send + 'static) {
    let (app, shared) = (app.clone(), shared.clone());
    // Everything, including the first lock, happens off the caller's thread:
    // callers may still be holding the state lock.
    std::thread::spawn(move || {
        let path = {
            let mut inner = lock(&shared);
            if !inner.sync.enabled {
                return;
            }
            inner.sync.state = "syncing".into();
            inner.path()
        };
        let Some(path) = path else { return };
        let _ = app.emit("sync", ());
        let outcome = work(&path);
        {
            let mut inner = lock(&shared);
            inner.sync.state = if outcome.is_ok() { "ok" } else { "error" }.into();
            inner.sync.error = outcome.err().unwrap_or_default();
            let _ = inner.reload();
        }
        let _ = app.emit("sync", ());
    });
}

/// Commit, pull and push after a change made in the window.
pub fn after_change(app: &AppHandle, shared: &Shared, message: String) {
    background(app, shared, move |path| sync::sync(path, &message));
}

/// Fetch what other machines pushed.
pub fn pull_then(app: &AppHandle, shared: &Shared) {
    background(app, shared, |path| sync::sync(path, "sync"));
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
