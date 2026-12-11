//! FoxLocker desktop app. The Rust side owns the unlocked key; the window gets
//! a value only when the person asks to see it, and copying goes straight
//! from here to the clipboard.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod github;
mod importer;
mod pipe;
mod verify;

use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::SystemTime;

use foxlocker_core::config::{self, Config};
use foxlocker_core::seal::{Check, SealKey};
use foxlocker_core::{blank_item, ItemInfo, Key, Recipe, Value, Vault, Zeroizing};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

#[derive(Clone, Serialize, Deserialize)]
pub struct Activity {
    pub time: String,
    /// run | check | ask
    pub kind: String,
    pub command: String,
    pub names: Vec<String>,
    pub allowed: bool,
}

#[derive(Clone, Serialize)]
pub struct AskForm {
    pub name: String,
    pub title: String,
    pub group: String,
    pub user: String,
    pub url: String,
}

#[derive(Default)]
pub struct Inner {
    pub config: Config,
    pub vault: Option<Vault>,
    pub mtime: Option<SystemTime>,
    pub key: Option<Key>,
    pub activity: Vec<Activity>,
    pub ask: Option<AskForm>,
    /// The file on disk now carries another public key than the one unlocked.
    pub header_changed: bool,
    /// The file is not as its seals say: differences the person has to
    /// accept or undo before the vault is used or changed again.
    pub review: Option<Check>,
    /// The open vault had no seal at all and was just given its first. Said once.
    pub first_seal: bool,
    pub sync: github::SyncView,
    /// Requests from `fox run` waiting for the person at the screen.
    pub approvals: std::collections::HashMap<u64, Approval>,
    /// A password export that was read and waits for the person's decision.
    pub import: Option<importer::Pending>,
    /// What the last import added, while it can still be taken back.
    pub import_undo: Option<importer::Undo>,
    pub approval_seq: u64,
}

pub struct Approval {
    /// run | create | replace | remove
    pub kind: String,
    /// The command line, for display.
    pub command: String,
    /// The file that will be started.
    pub program: String,
    pub cwd: String,
    pub names: Vec<String>,
    /// Variables the caller set that change what the program loads.
    pub env: Vec<String>,
    /// What "always" would allow from now on.
    pub key: String,
    pub reply: Option<tokio::sync::oneshot::Sender<String>>,
}

pub type Shared = Arc<Mutex<Inner>>;

pub fn lock(shared: &Shared) -> MutexGuard<'_, Inner> {
    shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Inner {
    pub fn path(&self) -> Option<PathBuf> {
        self.config.vault_path()
    }

    /// Picks up changes made outside the app (the `fox` command, a sync client).
    pub fn reload(&mut self) -> Result<(), String> {
        let Some(path) = self.path() else { return Ok(()) };
        let Ok(meta) = std::fs::metadata(&path) else {
            self.vault = None;
            self.key = None;
            self.review = None;
            return Ok(());
        };
        let mtime = meta.modified().ok();
        if self.vault.is_some() && mtime == self.mtime {
            return Ok(());
        }
        let fresh = Vault::load(&path).map_err(|e| e.to_string())?;
        if let Some(current) = &self.vault {
            if self.key.is_some() && current.recipient != fresh.recipient {
                // Someone replaced the header. Values sealed from now on
                // would go to a key we do not hold: stop and say so.
                self.key = None;
                self.header_changed = true;
            }
        }
        self.vault = Some(fresh);
        self.mtime = mtime;
        // Whatever changed the file, the seals say whether it was the owner.
        self.verify()
    }

    /// The copy of the open vault this device last trusted, if its own seals hold.
    fn trusted_copy(&self, seal: &SealKey) -> Option<Vault> {
        let vault = self.vault.as_ref()?;
        let text = config::load_trusted_copy(&vault.recipient, &self.file_name()?)?;
        let copy = Vault::parse(&text).ok()?;
        (copy.recipient == vault.recipient && copy.trusted(seal)).then_some(copy)
    }

    /// Checks the open vault against its seals and against the copy this
    /// device trusted. Differences nobody with the key signed wait in
    /// `review`. Does nothing while locked: the seals need the key.
    pub fn verify(&mut self) -> Result<(), String> {
        let (Some(key), Some(vault)) = (&self.key, &self.vault) else {
            self.review = None;
            return Ok(());
        };
        let seal = key.seal_key().map_err(|e| e.to_string())?;
        let check = vault.check(&seal, self.trusted_copy(&seal).as_ref());
        if !check.clean() {
            self.review = Some(check);
            return Ok(());
        }
        self.review = None;
        // An empty vault has nothing a seal could have been stripped from.
        self.first_seal |= check.first_seal && !vault.items.is_empty();
        if check.stale {
            self.save()
        } else {
            self.remember();
            Ok(())
        }
    }

    /// Keeps the open vault as the copy this device trusts.
    fn remember(&self) {
        if let (Some(vault), Some(file)) = (&self.vault, self.file_name()) {
            let _ = config::save_trusted_copy(&vault.recipient, &file, &vault.serialize());
        }
    }

    /// Changes wait until the person settled what the seals found.
    pub fn editable(&self) -> Result<(), String> {
        if self.review.is_some() { Err("review".into()) } else { Ok(()) }
    }

    /// Writes the vault. Unlocked and with nothing to review, the content is
    /// the owner's: every entry and the list are sealed. Otherwise the file
    /// is written as it is, and no seal is made.
    fn save(&mut self) -> Result<(), String> {
        let seal = match (&self.key, &self.review) {
            (Some(key), None) => Some(key.seal_key().map_err(|e| e.to_string())?),
            _ => None,
        };
        if let Some(seal) = &seal {
            let seen = self.trusted_copy(seal).map(|t| t.seal_version).unwrap_or(0);
            let vault = self.vault.as_mut().ok_or("no vault")?;
            vault.seal_all(seal, vault.seal_version.max(seen) + 1);
        }
        self.write()?;
        if seal.is_some() {
            self.remember();
        }
        Ok(())
    }

    fn write(&mut self) -> Result<(), String> {
        let path = self.path().ok_or("no vault")?;
        let vault = self.vault.as_ref().ok_or("no vault")?;
        let _held = foxlocker_core::lock::hold(&path).map_err(|e| e.to_string())?;
        // What is in memory was read at `mtime`. If the file was written since
        // (the fox command, a sync client), saving now would undo that change:
        // refuse, and let the next read bring it in.
        let on_disk = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        if self.mtime.is_some() && on_disk.is_some() && on_disk != self.mtime {
            return Err("changed_outside".into());
        }
        vault.save(&path).map_err(|e| e.to_string())?;
        self.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        Ok(())
    }

    pub fn unlocked(&self) -> Result<(&Vault, &Key), String> {
        match (&self.vault, &self.key) {
            (Some(v), Some(k)) => Ok((v, k)),
            _ => Err("locked".into()),
        }
    }

    pub fn file_name(&self) -> Option<String> {
        self.path()?.file_name()?.to_str().map(String::from)
    }

    /// Agent access is granted vault by vault.
    pub fn agent_on(&self) -> bool {
        self.file_name().is_some_and(|f| self.config.agent_vaults.contains(&f))
    }

    /// The vaults next to the open one that share its key, the open one included.
    fn siblings(&self) -> Vec<(PathBuf, Vault)> {
        let (Some(path), Some(current)) = (self.path(), self.vault.as_ref()) else { return vec![] };
        let Some(dir) = path.parent() else { return vec![] };
        let mut found: Vec<(PathBuf, Vault)> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|p| p == &path || p.file_name().and_then(|f| f.to_str()).is_some_and(foxlocker_core::sync::is_vault_name))
            .filter_map(|p| Vault::load(&p).ok().map(|v| (p, v)))
            .filter(|(_, v)| v.recipient == current.recipient)
            .collect();
        found.sort_by(|a, b| a.0.cmp(&b.0));
        found
    }

    /// After a passphrase change, every sibling gets the new wrapped key.
    fn spread_header(&self) -> Result<(), String> {
        let (Some(path), Some(current)) = (self.path(), self.vault.as_ref()) else { return Ok(()) };
        let Some(dir) = path.parent() else { return Ok(()) };
        for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
            let p = entry.path();
            if p == path || !p.file_name().and_then(|f| f.to_str()).is_some_and(foxlocker_core::sync::is_vault_name) {
                continue;
            }
            let _held = foxlocker_core::lock::hold(&p).map_err(|e| e.to_string())?;
            if let Ok(mut other) = Vault::load(&p) {
                if other.recipient == current.recipient {
                    other.adopt_header(current);
                    other.save(&p).map_err(|e| e.to_string())?;
                }
            }
        }
        Ok(())
    }

    pub fn record(&mut self, entry: Activity) {
        let _ = foxlocker_core::lock::private_dir(&config::dir());
        let mut options = std::fs::OpenOptions::new();
        options.create(true).append(true);
        // The list of what was run and with which entries is the owner's only.
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        if let Ok(mut f) = options.open(config::activity_file()) {
            let _ = writeln!(f, "{}", serde_json::to_string(&entry).unwrap());
        }
        self.activity.push(entry);
        let extra = self.activity.len().saturating_sub(300);
        self.activity.drain(..extra);
    }
}

#[derive(Serialize)]
struct Boot {
    /// welcome | missing | replaced | new_device | locked | unlocked
    stage: &'static str,
    vault_path: String,
    vault_name: String,
    header_changed: bool,
    /// Differences from the sealed vault wait for the person.
    review: bool,
    first_seal: bool,
    /// This device still holds the copy it trusted of the vault that was at this path.
    can_restore: bool,
    /// A synced vault exists in this profile, but another file is open.
    synced_elsewhere: bool,
    config: Config,
    version: &'static str,
    sync: github::SyncView,
}

fn stage(inner: &Inner) -> &'static str {
    match (inner.path(), &inner.vault, &inner.key) {
        (None, _, _) => "welcome",
        (Some(_), None, _) => "missing",
        // The file at this path carries another key than the one this device
        // unlocked there. Asking for the recovery words or the passphrase now
        // would be asking for them on someone else's file.
        (_, Some(v), None) if inner.config.pinned_recipient.as_ref().is_some_and(|pinned| pinned != &v.recipient) => "replaced",
        (_, Some(v), None) if !v.has_key() => "new_device",
        (_, Some(_), None) => "locked",
        (_, Some(_), Some(_)) => "unlocked",
    }
}

/// The copy this device trusted of the vault it last unlocked at this path.
fn trusted_text(inner: &Inner) -> Option<String> {
    config::load_trusted_copy(inner.config.pinned_recipient.as_ref()?, &inner.file_name()?)
}

/// The synced vault this computer last used. Before 0.2.1 it always lived in the app's own folder.
fn synced_vault_path(config: &Config) -> PathBuf {
    config.synced_path.clone().unwrap_or_else(|| foxlocker_core::sync::vault_in(&config::dir().join("vault-repo")))
}

fn boot_of(inner: &Inner) -> Boot {
    Boot {
        stage: stage(inner),
        vault_path: inner.path().map(|p| p.display().to_string()).unwrap_or_default(),
        vault_name: inner.vault.as_ref().map(|v| v.name.clone()).unwrap_or_default(),
        header_changed: inner.header_changed,
        review: inner.review.is_some(),
        first_seal: inner.first_seal,
        can_restore: trusted_text(inner).is_some(),
        synced_elsewhere: {
            let synced = synced_vault_path(&inner.config);
            !inner.sync.enabled && synced.exists() && inner.path().is_some_and(|p| p != synced)
        },
        config: {
            let mut config = inner.config.clone();
            config.agent_access = inner.agent_on();
            // The hidden test window never makes a sound.
            if cfg!(debug_assertions) && std::env::var_os("FOX_DEV_HIDDEN").is_some() && config.unlock_fx == "full" {
                config.unlock_fx = "silent".into();
            }
            config
        },
        version: env!("CARGO_PKG_VERSION"),
        sync: inner.sync.clone(),
    }
}

#[tauri::command]
fn boot(state: State<Shared>) -> Result<Boot, String> {
    let mut inner = lock(&state);
    inner.reload()?;
    github::refresh_enabled(&mut inner);
    let boot = boot_of(&inner);
    inner.first_seal = false;
    Ok(boot)
}

#[tauri::command]
async fn pick_new_vault(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog()
        .file()
        .add_filter("FoxLocker vault", &["env"])
        .set_file_name("vault.fox.env")
        .blocking_save_file()
        .and_then(|f| f.into_path().ok())
        .map(|p| p.display().to_string())
}

#[tauri::command]
async fn pick_existing_vault(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog()
        .file()
        .add_filter("FoxLocker vault", &["env"])
        .blocking_pick_file()
        .and_then(|f| f.into_path().ok())
        .map(|p| p.display().to_string())
}

/// Creates the vault and returns the recovery key, shown once.
#[tauri::command]
async fn create_vault(app: AppHandle, state: State<'_, Shared>, path: String, passphrase: String, lang: String) -> Result<String, String> {
    let passphrase = Zeroizing::new(passphrase);
    let path = PathBuf::from(path);
    if path.exists() {
        return Err("exists".into());
    }
    let (mut vault, key) = Vault::create(&passphrase).map_err(|e| e.to_string())?;
    // The file will travel; the key stays on this device.
    vault.bind_to_device();
    vault.save(&path).map_err(|e| e.to_string())?;
    let recovery = key.recovery_words(&lang).map_err(|e| e.to_string())?;
    let mut inner = lock(&state);
    inner.config.vault_path = Some(path.clone());
    inner.config.pinned_recipient = Some(vault.recipient.clone());
    inner.config.save().map_err(|e| e.to_string())?;
    inner.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    inner.vault = Some(vault);
    inner.key = Some(key);
    inner.header_changed = false;
    // A new vault is sealed from the start.
    inner.verify()?;
    github::refresh_enabled(&mut inner);
    drop(inner);
    github::after_change(&app, state.inner(), "create vault".into());
    Ok(recovery)
}

#[tauri::command]
fn open_vault(state: State<Shared>, path: String) -> Result<Boot, String> {
    let path = PathBuf::from(path);
    let vault = Vault::load(&path).map_err(|e| e.to_string())?;
    let mut inner = lock(&state);
    inner.config.vault_path = Some(path.clone());
    inner.config.pinned_recipient = None;
    inner.config.save().map_err(|e| e.to_string())?;
    inner.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    inner.vault = Some(vault);
    inner.key = None;
    inner.review = None;
    inner.header_changed = false;
    Ok(boot_of(&inner))
}

#[tauri::command]
async fn unlock(app: AppHandle, state: State<'_, Shared>, passphrase: String) -> Result<(), String> {
    // Wiped when this is done with it, here or in the thread that rewraps the key.
    let passphrase = Zeroizing::new(passphrase);
    // scrypt takes about a second: work on a copy, outside the lock.
    let mut vault = {
        let mut inner = lock(&state);
        inner.reload()?;
        if stage(&inner) == "replaced" {
            return Err("replaced".into());
        }
        inner.vault.clone().ok_or("no vault")?
    };
    let key = vault.unlock(&passphrase).map_err(|e| match e {
        foxlocker_core::Error::WrongPassphrase => "wrong".to_string(),
        other => other.to_string(),
    })?;
    // A key wrapped at a heavier cost than the standard one takes seconds to open.
    let heavy = vault.work_factor().is_some_and(|cost| cost > foxlocker_core::WORK_FACTOR);
    let spare = if heavy { key.twin().ok() } else { None };
    let mut inner = lock(&state);
    // A successful unlock proves the header belongs to the passphrase owner.
    inner.config.pinned_recipient = Some(vault.recipient.clone());
    let _ = inner.config.save();
    // Vaults made before device binding carried the key in the file: move it here.
    let moving_key = vault.embed_key;
    vault.bind_to_device();
    inner.vault = Some(vault);
    inner.key = Some(key);
    inner.header_changed = false;
    // With the key in hand, the seals say whether the file is as the owner left it.
    inner.verify()?;
    // Notes written in clear by the first version go inside the sealed values,
    // once there is nothing left to review.
    let sealed_notes = {
        let open = &mut *inner;
        match (&open.review, &open.key, open.vault.as_mut()) {
            (None, Some(key), Some(vault)) => vault.seal_clear_notes(key).unwrap_or(0),
            _ => 0,
        }
    };
    if moving_key || sealed_notes > 0 {
        inner.save()?;
    }
    github::refresh_enabled(&mut inner);
    let unlocked = inner.vault.clone();
    drop(inner);
    if let (Some(vault), Some(key)) = (unlocked, spare) {
        lighten(state.inner().clone(), vault, key, passphrase);
    }
    github::pull_then(&app, state.inner());
    Ok(())
}

/// Wraps this computer's copy of the key again at the standard cost, beside
/// the open vault. The file on disk is replaced only after the new wrap has
/// opened with the same passphrase, and only if nothing changed meanwhile.
fn lighten(shared: Shared, vault: Vault, key: Key, passphrase: Zeroizing<String>) {
    std::thread::spawn(move || {
        let Ok(wrapped) = vault.rewrapped(&key, &passphrase) else { return };
        let mut inner = lock(&shared);
        if let Some(current) = inner.vault.as_mut() {
            let _ = current.adopt_wrap(&vault, wrapped);
        }
    });
}

#[tauri::command]
fn lock_vault(state: State<Shared>) {
    let mut inner = lock(&state);
    inner.key = None;
    inner.review = None;
    // An export waiting in memory holds passwords: it goes with the key.
    importer::cancel(&mut inner, "the vault was locked");
    inner.import_undo = None;
}

#[tauri::command]
fn list(state: State<Shared>) -> Result<Vec<ItemInfo>, String> {
    let mut inner = lock(&state);
    inner.reload()?;
    if inner.key.is_none() {
        return Err("locked".into());
    }
    Ok(inner.vault.as_ref().map(|v| v.infos()).unwrap_or_default())
}

#[tauri::command]
fn reveal(state: State<Shared>, name: String) -> Result<String, String> {
    let inner = lock(&state);
    let (vault, key) = inner.unlocked()?;
    // The window has to be given a copy; the one opened here is wiped.
    vault.open(key, &name).map(|value| value.to_string()).map_err(|e| e.to_string())
}

/// Copies a field to the clipboard without sending it through the window,
/// and wipes it after the configured time if it is still there.
#[tauri::command]
fn copy(state: State<Shared>, name: String, field: String) -> Result<u32, String> {
    let (text, seconds, secret) = {
        let inner = lock(&state);
        let (vault, key) = inner.unlocked()?;
        let item = vault.get(&name).map_err(|e| e.to_string())?;
        let secret = field == "value" && item.is_sealed();
        let text = match field.as_str() {
            "value" => vault.open(key, &name).map_err(|e| e.to_string())?,
            "user" => Zeroizing::new(item.user.clone()),
            "url" => Zeroizing::new(item.url.clone()),
            "name" => Zeroizing::new(item.name.clone()),
            _ => return Err("unknown field".into()),
        };
        (text, inner.config.clipboard_seconds, secret)
    };
    put_on_clipboard(&text, secret)?;
    if secret && seconds > 0 {
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(seconds as u64));
            let _ = with_clipboard(|clipboard| {
                if clipboard.get_text().map(|t| t == *text).unwrap_or(false) {
                    let _ = clipboard.clear();
                }
            });
        });
    }
    Ok(if secret { seconds } else { 0 })
}

#[tauri::command]
fn copy_text(state: State<Shared>, text: String, secret: bool) -> Result<(), String> {
    let text = Zeroizing::new(text);
    put_on_clipboard(&text, secret)?;
    let seconds = lock(&state).config.clipboard_seconds;
    if secret && seconds > 0 {
        // Recovery words and the like leave the clipboard as passwords do.
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(seconds as u64));
            let _ = with_clipboard(|clipboard| {
                if clipboard.get_text().map(|t| t == *text).unwrap_or(false) {
                    let _ = clipboard.clear();
                }
            });
        });
    }
    Ok(())
}

/// The note of an entry, opened only while the vault is unlocked.
#[tauri::command]
fn note_of(state: State<Shared>, name: String) -> Result<String, String> {
    let inner = lock(&state);
    let (vault, key) = inner.unlocked()?;
    vault.open_note(key, &name).map(|note| note.to_string()).map_err(|e| e.to_string())
}

/// Back to the vault that syncs, after a detour through another file.
#[tauri::command]
fn use_synced_vault(state: State<Shared>) -> Result<Boot, String> {
    let path = synced_vault_path(&lock(&state).config);
    let vault = Vault::load(&path).map_err(|e| e.to_string())?;
    let mut inner = lock(&state);
    let same_key = inner.vault.as_ref().is_some_and(|v| v.recipient == vault.recipient);
    if !same_key {
        inner.key = None;
        // Another vault, opened on purpose: its key is not a replaced one.
        inner.config.pinned_recipient = None;
    }
    inner.config.vault_path = Some(path.clone());
    inner.config.save().map_err(|e| e.to_string())?;
    inner.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    inner.vault = Some(vault);
    inner.header_changed = false;
    inner.verify()?;
    inner.sync = github::SyncView::default();
    github::refresh_enabled(&mut inner);
    Ok(boot_of(&inner))
}

/// The person says the file at this path is theirs after all: another vault
/// they put there. It is then treated as any vault this device never opened.
#[tauri::command]
fn trust_header(state: State<Shared>) -> Result<Boot, String> {
    let mut inner = lock(&state);
    inner.reload()?;
    inner.config.pinned_recipient = None;
    inner.config.save().map_err(|e| e.to_string())?;
    inner.header_changed = false;
    Ok(boot_of(&inner))
}

/// Puts back the copy this device last trusted. The file found at the path
/// is set aside under another name, never deleted.
#[tauri::command]
fn restore_trusted(state: State<Shared>) -> Result<Boot, String> {
    let mut inner = lock(&state);
    let path = inner.path().ok_or("no vault")?;
    let text = trusted_text(&inner).ok_or("no_copy")?;
    let copy = Vault::parse(&text).map_err(|e| e.to_string())?;
    if Some(&copy.recipient) != inner.config.pinned_recipient.as_ref() {
        return Err("no_copy".into());
    }
    let name = inner.file_name().ok_or("no vault")?;
    let stamp = foxlocker_core::now().replace(':', "-");
    let _held = foxlocker_core::lock::hold(&path).map_err(|e| e.to_string())?;
    if path.exists() {
        std::fs::rename(&path, path.with_file_name(format!("{name}.replaced-{stamp}"))).map_err(|e| e.to_string())?;
    }
    let beside = path.with_file_name(format!("{name}.restoring"));
    foxlocker_core::lock::write_whole(&path, &beside, text.as_bytes()).map_err(|e| e.to_string())?;
    inner.vault = None;
    inner.mtime = None;
    inner.key = None;
    inner.review = None;
    inner.header_changed = false;
    inner.reload()?;
    Ok(boot_of(&inner))
}

#[derive(Serialize)]
struct ApprovalView {
    id: u64,
    kind: String,
    command: String,
    program: String,
    cwd: String,
    names: Vec<String>,
    env: Vec<String>,
}

#[tauri::command]
fn pending_approvals(state: State<Shared>) -> Vec<ApprovalView> {
    let inner = lock(&state);
    let mut list: Vec<ApprovalView> = inner
        .approvals
        .iter()
        .map(|(id, a)| ApprovalView { id: *id, kind: a.kind.clone(), command: a.command.clone(), program: a.program.clone(), cwd: a.cwd.clone(), names: a.names.clone(), env: a.env.clone() })
        .collect();
    list.sort_by_key(|a| a.id);
    list
}

/// `decision`: once | always | deny
#[tauri::command]
fn answer_approval(state: State<Shared>, id: u64, decision: String) -> Result<(), String> {
    let mut inner = lock(&state);
    let Some(mut approval) = inner.approvals.remove(&id) else { return Ok(()) };
    // Only running a program can be allowed from then on. A change to the
    // vault is asked every time.
    if decision == "always" && approval.kind == "run" {
        let key = approval.key.clone();
        if !inner.config.agent_allowed.contains(&key) {
            inner.config.agent_allowed.push(key);
            inner.config.save().map_err(|e| e.to_string())?;
        }
    }
    if let Some(reply) = approval.reply.take() {
        let _ = reply.send(decision);
    }
    Ok(())
}

/// What the seals found in the open vault, for the person to settle.
#[tauri::command]
fn pending_review(state: State<Shared>) -> Option<Check> {
    let mut inner = lock(&state);
    // The window asks now and then: this is how a change made outside is noticed.
    let _ = inner.reload();
    inner.review.clone()
}

/// The person's answer: the entries named in `undo` go back to the copy this
/// device trusted, every other difference is accepted, and the vault is
/// sealed as it then stands.
#[tauri::command]
fn settle_review(app: AppHandle, state: State<Shared>, undo: Vec<String>) -> Result<(), String> {
    let mut inner = lock(&state);
    // The file may have changed again since the list was shown.
    inner.reload()?;
    let Some(check) = inner.review.take() else { return Ok(()) };
    let seal = inner.key.as_ref().ok_or("locked")?.seal_key().map_err(|e| e.to_string())?;
    let trusted = inner.trusted_copy(&seal);
    inner.vault.as_mut().ok_or("no vault")?.settle(&seal, trusted.as_ref(), &check, &undo);
    inner.write()?;
    inner.remember();
    drop(inner);
    github::after_change(&app, state.inner(), "review changes".into());
    Ok(())
}

#[tauri::command]
fn forget_allowed(state: State<Shared>) -> Result<(), String> {
    let mut inner = lock(&state);
    inner.config.agent_allowed.clear();
    inner.config.save().map_err(|e| e.to_string())
}

/// The entries a request is about, checked to exist. `None` = all but notes.
pub fn wanted_names(inner: &Inner, names: &Option<Vec<String>>) -> Result<Vec<String>, String> {
    let (vault, _) = inner.unlocked()?;
    match names {
        Some(list) => {
            for name in list {
                vault.get(name).map_err(|e| e.to_string())?;
            }
            Ok(list.clone())
        }
        // The whole vault is never handed over in one request.
        None => Err("name the entries the command needs".into()),
    }
}

/// Another program may be holding the clipboard for an instant: try again.
fn put_on_clipboard(text: &str, secret: bool) -> Result<(), String> {
    let mut last = String::new();
    for _ in 0..20 {
        match try_put_on_clipboard(text, secret) {
            Ok(()) => return Ok(()),
            Err(e) => last = e,
        }
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
    Err(last)
}

/// The clipboard of the system. On Linux what was copied lives in the
/// program that copied it, so one connection is kept for as long as the app
/// runs; elsewhere a new one is opened each time.
fn with_clipboard<R>(act: impl FnOnce(&mut arboard::Clipboard) -> R) -> Result<R, String> {
    #[cfg(target_os = "linux")]
    {
        static HELD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);
        let mut held = HELD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if held.is_none() {
            *held = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
        }
        Ok(act(held.as_mut().expect("just set")))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        Ok(act(&mut clipboard))
    }
}

fn try_put_on_clipboard(text: &str, secret: bool) -> Result<(), String> {
    with_clipboard(|clipboard| {
        #[cfg(windows)]
        {
            use arboard::SetExtWindows;
            let set = clipboard.set();
            // Secrets stay out of the Windows clipboard history and cloud sync.
            let set = if secret { set.exclude_from_history().exclude_from_cloud() } else { set };
            set.text(text.to_string()).map_err(|e| e.to_string())
        }
        #[cfg(target_os = "linux")]
        {
            use arboard::SetExtLinux;
            let set = clipboard.set();
            // The hint clipboard managers that keep a history look for (KDE's Klipper and others).
            let set = if secret { set.exclude_from_history() } else { set };
            set.text(text.to_string()).map_err(|e| e.to_string())
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            let _ = secret;
            clipboard.set_text(text.to_string()).map_err(|e| e.to_string())
        }
    })?
}

#[derive(Deserialize)]
struct ItemForm {
    original: Option<String>,
    name: String,
    title: String,
    group: String,
    user: String,
    url: String,
    note: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    expires: String,
    /// None = keep the stored value.
    value: Option<String>,
    secret: bool,
}

#[tauri::command]
fn save_item(app: AppHandle, state: State<Shared>, form: ItemForm) -> Result<(), String> {
    let mut inner = lock(&state);
    inner.reload()?;
    inner.unlocked()?;
    inner.editable()?;
    let inner = &mut *inner;
    let key = inner.key.as_ref().unwrap();
    let vault = inner.vault.as_mut().unwrap();

    if !foxlocker_core::valid_name(&form.name) {
        return Err("invalid_name".into());
    }
    let renamed = form.original.as_deref() != Some(form.name.as_str());
    if renamed && vault.get(&form.name).is_ok() {
        return Err("duplicate".into());
    }

    let touched = form.value.is_some();
    let note = Zeroizing::new(form.note.trim().to_string());
    let new_value = match (&form.original, form.value) {
        (_, Some(v)) => Some(Zeroizing::new(v)),
        (Some(original), None) => {
            let was_secret = vault.get(original).map_err(|e| e.to_string())?.is_sealed();
            // Name and note live inside the sealed value: a sealed entry is
            // resealed on every save, a plain one only when it changes kind.
            if form.secret || renamed || was_secret != form.secret {
                Some(vault.open(key, original).map_err(|e| e.to_string())?)
            } else {
                None
            }
        }
        (None, None) => Some(Zeroizing::default()),
    };
    let sealed = match new_value {
        Some(v) if form.secret => Some(vault.seal_with_note(&form.name, &v, &note).map_err(|e| e.to_string())?),
        Some(v) => Some(Value::Plain(v.to_string())),
        None => None,
    };

    if form.original.is_none() {
        let mut item = blank_item();
        item.name = form.name.clone();
        vault.add(item).map_err(|e| e.to_string())?;
    }
    let item = vault
        .get_mut(form.original.as_deref().unwrap_or(&form.name))
        .map_err(|e| e.to_string())?;
    item.name = form.name;
    item.title = form.title.trim().to_string();
    item.group = form.group.trim().to_string();
    // Another username or another site is another login than the one that was tried.
    let moved = item.user != form.user.trim() || item.url != form.url.trim();
    item.user = form.user.trim().to_string();
    item.url = form.url.trim().to_string();
    item.note = if form.secret { String::new() } else { note.to_string() };
    item.kind = match form.kind.as_str() {
        "token" | "note" => form.kind.clone(),
        _ => String::new(),
    };
    item.expires = form.expires.trim().to_string();
    if let Some(v) = sealed {
        item.value = v;
    }
    // A password that was typed again is not the one that was tried.
    if touched || moved {
        item.checked.clear();
    }
    if touched || item.updated.is_empty() {
        item.updated = foxlocker_core::now();
    }
    let message = format!("update {}", item.name);
    inner.save()?;
    github::after_change(&app, state.inner(), message);
    Ok(())
}

#[tauri::command]
fn delete_item(app: AppHandle, state: State<Shared>, name: String) -> Result<(), String> {
    let mut inner = lock(&state);
    inner.reload()?;
    inner.unlocked()?;
    inner.editable()?;
    inner.vault.as_mut().unwrap().remove(&name).map_err(|e| e.to_string())?;
    inner.save()?;
    github::after_change(&app, state.inner(), format!("remove {name}"));
    Ok(())
}

#[tauri::command]
fn generate(recipe: Recipe) -> String {
    foxlocker_core::generate(recipe).to_string()
}

#[tauri::command]
fn suggest_passphrase(lang: String) -> String {
    foxlocker_core::suggest_passphrase(&lang)
}

#[tauri::command]
fn suggest_name(state: State<Shared>, title: String) -> String {
    let base = foxlocker_core::name_from_title(&title);
    let inner = lock(&state);
    let Some(vault) = &inner.vault else { return base };
    if base.is_empty() || vault.get(&base).is_err() {
        return base;
    }
    (2..).map(|n| format!("{base}_{n}")).find(|c| vault.get(c).is_err()).unwrap()
}

#[derive(Deserialize)]
struct Prefs {
    lang: String,
    theme: String,
    autolock_minutes: u32,
    clipboard_seconds: u32,
    agent_access: bool,
    #[serde(default)]
    unlock_fx: String,
}

#[tauri::command]
fn set_prefs(state: State<Shared>, prefs: Prefs) -> Result<(), String> {
    let mut inner = lock(&state);
    inner.config.lang = prefs.lang;
    inner.config.theme = prefs.theme;
    inner.config.autolock_minutes = prefs.autolock_minutes;
    inner.config.clipboard_seconds = prefs.clipboard_seconds;
    if matches!(prefs.unlock_fx.as_str(), "full" | "silent" | "off") {
        inner.config.unlock_fx = prefs.unlock_fx;
    }
    if let Some(file) = inner.file_name() {
        inner.config.agent_vaults.retain(|f| f != &file);
        if prefs.agent_access {
            inner.config.agent_vaults.push(file);
        }
    }
    inner.config.agent_access = false;
    inner.config.save().map_err(|e| e.to_string())
}

#[tauri::command]
async fn change_passphrase(app: AppHandle, state: State<'_, Shared>, current: String, new: String) -> Result<(), String> {
    let (current, new) = (Zeroizing::new(current), Zeroizing::new(new));
    let mut vault = lock(&state).vault.clone().ok_or("no vault")?;
    let key = vault.unlock(&current).map_err(|_| "wrong".to_string())?;
    vault.change_passphrase(&key, &new).map_err(|e| e.to_string())?;
    let mut inner = lock(&state);
    inner.reload()?;
    // Carry the new wrapped key onto whatever is on disk now.
    let target = inner.vault.as_mut().ok_or("no vault")?;
    target.change_passphrase(&key, &new).map_err(|e| e.to_string())?;
    inner.key = Some(key);
    inner.save()?;
    inner.spread_header()?;
    github::after_change(&app, state.inner(), "change passphrase".into());
    Ok(())
}

/// The recovery key again, only after retyping the passphrase.
#[tauri::command]
async fn recovery_key(state: State<'_, Shared>, passphrase: String, lang: String) -> Result<String, String> {
    let passphrase = Zeroizing::new(passphrase);
    let vault = lock(&state).vault.clone().ok_or("no vault")?;
    let key = vault.unlock(&passphrase).map_err(|_| "wrong".to_string())?;
    key.recovery_words(&lang).map_err(|e| e.to_string())
}

#[tauri::command]
async fn recover(app: AppHandle, state: State<'_, Shared>, recovery: String, new: String) -> Result<(), String> {
    let (recovery, new) = (Zeroizing::new(recovery), Zeroizing::new(new));
    let mut inner = lock(&state);
    inner.reload()?;
    if stage(&inner) == "replaced" {
        return Err("replaced".into());
    }
    let vault = inner.vault.as_mut().ok_or("no vault")?;
    let key = vault.recover(&recovery, &new).map_err(|_| "wrong".to_string())?;
    inner.config.pinned_recipient = Some(vault.recipient.clone());
    let _ = inner.config.save();
    inner.key = Some(key);
    inner.header_changed = false;
    // The file may come from storage the owner does not control: check it
    // before anything is sealed in their name.
    inner.verify()?;
    inner.save()?;
    inner.spread_header()?;
    github::after_change(&app, state.inner(), "change passphrase".into());
    Ok(())
}

#[tauri::command]
fn activity(state: State<Shared>) -> Vec<Activity> {
    let mut list = lock(&state).activity.clone();
    list.reverse();
    list
}

#[tauri::command]
fn take_ask(state: State<Shared>) -> Option<AskForm> {
    lock(&state).ask.take()
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("only http(s) links are opened".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_folders(state: State<Shared>) -> Vec<String> {
    lock(&state).vault.as_ref().map(|v| v.all_folders()).unwrap_or_default()
}

/// `to` empty = delete the folder; `from` empty = create `to`.
#[tauri::command]
fn folder_change(app: AppHandle, state: State<Shared>, from: String, to: String) -> Result<(), String> {
    let mut inner = lock(&state);
    inner.reload()?;
    inner.unlocked()?;
    inner.editable()?;
    let vault = inner.vault.as_mut().unwrap();
    let (from, to) = (from.trim().to_string(), to.trim().to_string());
    let message = if from.is_empty() {
        if !vault.add_folder(&to) {
            return Err("exists".into());
        }
        format!("add folder {to}")
    } else if to.is_empty() {
        vault.remove_folder(&from);
        format!("remove folder {from}")
    } else {
        if from != to && vault.all_folders().iter().any(|f| f == &to) {
            return Err("exists".into());
        }
        vault.rename_folder(&from, &to);
        format!("rename folder {from} to {to}")
    };
    inner.save()?;
    github::after_change(&app, state.inner(), message);
    Ok(())
}

#[derive(Serialize)]
struct VaultEntry {
    file: String,
    name: String,
    items: usize,
    current: bool,
}

#[tauri::command]
fn list_vaults(state: State<Shared>) -> Vec<VaultEntry> {
    let inner = lock(&state);
    let current = inner.path();
    inner
        .siblings()
        .into_iter()
        .map(|(path, vault)| VaultEntry {
            file: path.file_name().and_then(|f| f.to_str()).unwrap_or_default().to_string(),
            name: vault.name.clone(),
            items: vault.items.len(),
            current: Some(&path) == current.as_ref(),
        })
        .collect()
}

#[tauri::command]
fn switch_vault(state: State<Shared>, file: String) -> Result<Boot, String> {
    let mut inner = lock(&state);
    inner.unlocked()?;
    // Only a vault found next to the open one, with the same key, is accepted.
    let (path, vault) = inner
        .siblings()
        .into_iter()
        .find(|(p, _)| p.file_name().and_then(|f| f.to_str()) == Some(file.as_str()))
        .ok_or("vault not found")?;
    inner.config.vault_path = Some(path.clone());
    inner.config.save().map_err(|e| e.to_string())?;
    inner.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    inner.vault = Some(vault);
    inner.verify()?;
    Ok(boot_of(&inner))
}

#[tauri::command]
fn new_vault(app: AppHandle, state: State<Shared>, name: String) -> Result<Boot, String> {
    let mut inner = lock(&state);
    inner.unlocked()?;
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("name".into());
    }
    let dir = inner.path().and_then(|p| p.parent().map(|d| d.to_path_buf())).ok_or("no vault")?;
    let slug = foxlocker_core::name_from_title(&name).to_lowercase().replace('_', "-");
    let slug = if slug.is_empty() { "vault".to_string() } else { slug };
    let mut path = dir.join(format!("{slug}.fox.env"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{slug}-{n}.fox.env"));
        n += 1;
    }
    let vault = inner.vault.as_ref().ok_or("no vault")?.sibling(&name);
    vault.save(&path).map_err(|e| e.to_string())?;
    inner.config.vault_path = Some(path.clone());
    inner.config.save().map_err(|e| e.to_string())?;
    inner.mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    inner.vault = Some(vault);
    inner.verify()?;
    let boot = boot_of(&inner);
    drop(inner);
    github::after_change(&app, state.inner(), format!("add vault {slug}"));
    Ok(boot)
}

pub fn bring_to_front(app: &AppHandle) {
    if cfg!(debug_assertions) && std::env::var("FOX_DEV_HIDDEN").is_ok() {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn load_activity() -> Vec<Activity> {
    let text = std::fs::read_to_string(config::activity_file()).unwrap_or_default();
    let mut all: Vec<Activity> = text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let extra = all.len().saturating_sub(300);
    all.drain(..extra);
    all
}

/// Used by the pipe: clear values for a program the app starts for `fox run`.
pub fn resolve(inner: &Inner, names: &Option<Vec<String>>) -> Result<BTreeMap<String, String>, String> {
    let (vault, key) = inner.unlocked()?;
    let wanted: Vec<String> = match names {
        Some(list) => list.clone(),
        // Notes are for people; they only reach a program when named.
        None => vault.items.iter().filter(|i| i.kind != "note").map(|i| i.name.clone()).collect(),
    };
    let mut env = BTreeMap::new();
    for name in wanted {
        env.insert(name.clone(), vault.open(key, &name).map_err(|e| e.to_string())?.to_string());
    }
    Ok(env)
}

fn main() {
    config::adopt_legacy_home();
    let shared: Shared = Arc::new(Mutex::new(Inner {
        config: Config::load(),
        activity: load_activity(),
        ..Default::default()
    }));

    // Agent access used to be one switch; it now belongs to each vault.
    {
        let mut inner = lock(&shared);
        if inner.config.agent_access {
            if let Some(file) = inner.file_name() {
                if !inner.config.agent_vaults.contains(&file) {
                    inner.config.agent_vaults.push(file);
                }
            }
            inner.config.agent_access = false;
            let _ = inner.config.save();
        }
    }

    // Requests allowed before the app ran the programs itself were granted to
    // whoever asked on the pipe. They are asked again.
    {
        let mut inner = lock(&shared);
        let before = inner.config.agent_allowed.len();
        inner.config.agent_allowed.retain(|key| key.starts_with(foxlocker_core::ipc::ALLOW_PREFIX));
        if inner.config.agent_allowed.len() != before {
            let _ = inner.config.save();
        }
    }

    // Debug builds only: lets the end-to-end test run a hidden, pre-unlocked app.
    let dev_hidden = cfg!(debug_assertions) && std::env::var("FOX_DEV_HIDDEN").is_ok();
    if cfg!(debug_assertions) {
        if let Ok(pass) = std::env::var("FOX_DEV_PASSPHRASE") {
            let mut inner = lock(&shared);
            let _ = inner.reload();
            inner.key = inner.vault.as_ref().and_then(|v| v.unlock(&pass).ok());
            let _ = inner.verify();
        }
    }

    // A custom FOX_HOME is a separate profile: it may run beside the main one.
    let separate_profile = std::env::var("FOX_HOME").is_ok();
    let mut builder = tauri::Builder::default();
    if !dev_hidden && !separate_profile {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| bring_to_front(app)));
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(shared.clone())
        .setup(move |app| {
            pipe::serve(app.handle().clone(), shared.clone());
            // The window starts hidden so it never flashes unstyled.
            if !dev_hidden {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            boot,
            pick_new_vault,
            pick_existing_vault,
            create_vault,
            open_vault,
            unlock,
            lock_vault,
            list,
            reveal,
            copy,
            copy_text,
            save_item,
            delete_item,
            generate,
            suggest_name,
            suggest_passphrase,
            set_prefs,
            change_passphrase,
            recovery_key,
            recover,
            activity,
            take_ask,
            note_of,
            use_synced_vault,
            pending_approvals,
            answer_approval,
            pending_review,
            settle_review,
            trust_header,
            restore_trusted,
            forget_allowed,
            list_folders,
            folder_change,
            list_vaults,
            switch_vault,
            new_vault,
            github::sync_status,
            github::sync_now,
            github::github_connect,
            open_url,
            importer::pick_import_file,
            importer::import_open,
            importer::import_onepassword,
            importer::import_pending,
            importer::import_cancel,
            importer::import_apply,
            importer::import_undoable,
            importer::import_undo,
            verify::verify_item,
            verify::mark_checked,
        ])
        .run(tauri::generate_context!())
        .expect("error while running FoxLocker");
}
