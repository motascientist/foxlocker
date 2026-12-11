//! Bringing passwords in from the export of a browser or of Bitwarden.
//!
//! The file is read by the app and what it holds waits in memory until the
//! person has seen what would enter. Nothing about it leaves the app but
//! titles, usernames, sites, dates and lengths. Importing only adds: an
//! entry the vault already has for the same site and username is left alone.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use foxlocker_core::import::{self, Candidate, Group};
use foxlocker_core::ipc::Response;
use foxlocker_core::{blank_item, Vault, Zeroizing};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::{github, lock, Activity, Inner, Shared};

/// An export that was read and waits for the person's decision.
pub struct Pending {
    pub path: PathBuf,
    /// False when it came from another app directly: there is no file to delete.
    has_file: bool,
    format: &'static str,
    groups: Vec<Group>,
    /// For each group: the vault already has an entry for that site and username.
    exists: Vec<bool>,
    no_password: usize,
    other_kinds: usize,
    /// The caller asked for the export to stay on disk afterwards.
    keep_file: bool,
    /// Set when the `fox` command asked: it is told what was done.
    pub reply: Option<tokio::sync::oneshot::Sender<Response>>,
}

/// What the last import added, so it can be taken back while nothing else changed.
pub struct Undo {
    names: Vec<String>,
    mtime: Option<SystemTime>,
}

#[derive(Serialize)]
pub struct CandidateView {
    /// `YYYY-MM-DD`, or empty when the export does not say.
    date: String,
    length: usize,
}

#[derive(Serialize)]
pub struct GroupView {
    title: String,
    user: String,
    host: String,
    folder: String,
    exists: bool,
    decided: bool,
    repeats: usize,
    candidates: Vec<CandidateView>,
}

#[derive(Serialize)]
pub struct PlanView {
    file: String,
    format: &'static str,
    by_command: bool,
    has_file: bool,
    keep_file: bool,
    no_password: usize,
    other_kinds: usize,
    groups: Vec<GroupView>,
}

fn view(pending: &Pending) -> PlanView {
    PlanView {
        file: pending.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        format: pending.format,
        by_command: pending.reply.is_some(),
        has_file: pending.has_file,
        keep_file: pending.keep_file,
        no_password: pending.no_password,
        other_kinds: pending.other_kinds,
        groups: pending
            .groups
            .iter()
            .zip(&pending.exists)
            .map(|(group, exists)| GroupView {
                title: group.title.clone(),
                user: group.user.clone(),
                host: group.host.clone(),
                folder: group.folder.clone(),
                exists: *exists,
                decided: group.decided,
                repeats: group.repeats,
                candidates: group
                    .candidates
                    .iter()
                    .map(|c| CandidateView { date: c.updated.get(..10).unwrap_or_default().to_string(), length: c.password.chars().count() })
                    .collect(),
            })
            .collect(),
    }
}

fn already_there(vault: &Vault, group: &Group) -> bool {
    vault.infos().iter().any(|item| import::same_place(&item.url, &item.user, &item.title, group))
}

/// Reads the export and leaves it waiting. `Err` is a code the window turns into a sentence.
pub fn prepare(inner: &mut Inner, path: &Path, keep_file: bool, reply: Option<tokio::sync::oneshot::Sender<Response>>) -> Result<(), String> {
    ready(inner)?;
    let bytes = Zeroizing::new(std::fs::read(path).map_err(|_| "unreadable")?);
    let text = Zeroizing::new(String::from_utf8_lossy(&bytes).into_owned());
    stage(inner, path.to_path_buf(), true, import::read(&text)?, keep_file, reply)
}

/// The vault can take an import now.
pub fn ready(inner: &mut Inner) -> Result<(), String> {
    inner.reload()?;
    inner.unlocked()?;
    inner.editable()
}

/// Leaves what was read waiting for the person. `path` names where it came from; `has_file` says it is a file that can be deleted.
pub fn stage(inner: &mut Inner, path: PathBuf, has_file: bool, export: import::Export, keep_file: bool, reply: Option<tokio::sync::oneshot::Sender<Response>>) -> Result<(), String> {
    ready(inner)?;
    let groups = import::group(export.entries);
    let vault = inner.vault.as_ref().ok_or("locked")?;
    let exists = groups.iter().map(|g| already_there(vault, g)).collect();
    // An earlier one that was never answered is withdrawn.
    cancel(inner, "another import took its place");
    inner.import = Some(Pending { path, has_file, format: export.format, groups, exists, no_password: export.no_password, other_kinds: export.other_kinds, keep_file, reply });
    Ok(())
}

/// Asks 1Password's own command-line tool for the logins: all of them, or the one named.
/// 1Password asks the person to allow it. What it prints stays in this process.
/// `Err` is a code: op_missing | op_refused
pub fn fetch_onepassword(item: Option<&str>) -> Result<Zeroizing<String>, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let tool = |args: &[&str]| {
        let mut command = Command::new("op");
        command.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // no console window
        }
        command
    };
    let finish = |child: std::process::Child| -> Result<Zeroizing<String>, String> {
        let output = child.wait_with_output().map_err(|_| "op_refused")?;
        let text = Zeroizing::new(String::from_utf8_lossy(&output.stdout).into_owned());
        if output.status.success() { Ok(text) } else { Err("op_refused".into()) }
    };
    match item {
        Some(name) => finish(tool(&["item", "get", name, "--format", "json", "--reveal"]).stdin(Stdio::null()).spawn().map_err(|_| "op_missing")?),
        None => {
            let list = finish(tool(&["item", "list", "--categories", "Login", "--format", "json"]).stdin(Stdio::null()).spawn().map_err(|_| "op_missing")?)?;
            let mut get = tool(&["item", "get", "-", "--format", "json", "--reveal"]).spawn().map_err(|_| "op_missing")?;
            let mut input = get.stdin.take().ok_or("op_refused")?;
            // Written from another thread: the tool starts answering before it has read the whole list.
            let writer = std::thread::spawn(move || {
                let _ = input.write_all(list.as_bytes());
            });
            let fetched = finish(get);
            let _ = writer.join();
            fetched
        }
    }
}

#[tauri::command]
pub async fn import_onepassword(state: State<'_, Shared>, item: Option<String>) -> Result<PlanView, String> {
    ready(&mut lock(&state))?;
    let item = item.map(|i| i.trim().to_string()).filter(|i| !i.is_empty());
    let text = tauri::async_runtime::spawn_blocking(move || fetch_onepassword(item.as_deref())).await.map_err(|e| e.to_string())??;
    let mut inner = lock(&state);
    stage(&mut inner, PathBuf::from("1Password"), false, import::read_onepassword(&text)?, true, None)?;
    Ok(view(inner.import.as_ref().unwrap()))
}

/// Drops what waits, telling the command that asked, if one did.
pub fn cancel(inner: &mut Inner, why: &str) {
    if let Some(reply) = inner.import.take().and_then(|pending| pending.reply) {
        let _ = reply.send(Response::Refused { code: "denied".into(), message: why.into() });
    }
}

#[tauri::command]
pub async fn pick_import_file(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog()
        .file()
        .add_filter("CSV, JSON", &["csv", "json"])
        .blocking_pick_file()
        .and_then(|f| f.into_path().ok())
        .map(|p| p.display().to_string())
}

#[tauri::command]
pub fn import_open(state: State<Shared>, path: String) -> Result<PlanView, String> {
    let mut inner = lock(&state);
    prepare(&mut inner, Path::new(&path), false, None)?;
    Ok(view(inner.import.as_ref().unwrap()))
}

/// The import waiting for an answer, if any: asked by the window after the `fox` command brought one.
#[tauri::command]
pub fn import_pending(state: State<Shared>) -> Option<PlanView> {
    lock(&state).import.as_ref().map(view)
}

#[tauri::command]
pub fn import_cancel(state: State<Shared>) {
    cancel(&mut lock(&state), "the import was cancelled in the FoxLocker window");
}

#[derive(Deserialize)]
pub struct Decision {
    /// For each group, the password to keep (its place in the list), or -1 to leave the group out.
    picks: Vec<i64>,
    delete_file: bool,
    /// Heading of the earlier passwords kept in the note, in the person's language.
    earlier_label: String,
}

#[derive(Serialize)]
pub struct Done {
    added: usize,
    /// Left out: the vault already had them, or the person unticked them.
    left_out: usize,
    file_deleted: bool,
    /// The file was to be deleted and could not be.
    file_kept: bool,
}

/// A name no entry has yet, from the title or the site.
fn free_name(vault: &Vault, taken: &[String], group: &Group) -> String {
    let mut base = foxlocker_core::name_from_title(&group.title);
    if base.is_empty() {
        base = foxlocker_core::name_from_title(&group.host);
    }
    if base.is_empty() || !foxlocker_core::valid_name(&base) {
        base = "IMPORTED".into();
    }
    let free = |name: &str| vault.get(name).is_err() && !taken.iter().any(|t| t == name);
    if free(&base) {
        return base;
    }
    (2..).map(|n| format!("{base}_{n}")).find(|name| free(name)).unwrap()
}

#[tauri::command]
pub fn import_apply(app: AppHandle, state: State<Shared>, decision: Decision) -> Result<Done, String> {
    let mut guard = lock(&state);
    guard.reload()?;
    guard.unlocked()?;
    guard.editable()?;
    let inner = &mut *guard;
    let pending = inner.import.take().ok_or("nothing_to_import")?;
    if decision.picks.len() != pending.groups.len() {
        inner.import = Some(pending);
        return Err("nothing_to_import".into());
    }
    let vault = inner.vault.as_mut().unwrap();
    let mut names: Vec<String> = Vec::new();
    let mut left_out = 0;
    let before = vault.clone();
    let built = (|| -> Result<(), String> {
        for (group, pick) in pending.groups.iter().zip(&decision.picks) {
            // What the vault already holds is never replaced, whatever the window sent.
            let chosen = usize::try_from(*pick).ok().and_then(|i| group.candidates.get(i)).filter(|_| !already_there(vault, group));
            let Some(chosen) = chosen else {
                left_out += 1;
                continue;
            };
            let earlier: Vec<&Candidate> = group.candidates.iter().filter(|c| !std::ptr::eq(*c, chosen)).collect();
            let note = import::note_with_earlier(&chosen.note, &decision.earlier_label, &earlier);
            let name = free_name(vault, &names, group);
            let mut item = blank_item();
            item.name = name.clone();
            item.title = group.title.clone();
            item.user = group.user.clone();
            item.url = group.url.clone();
            item.group = group.folder.clone();
            item.updated = if chosen.updated.is_empty() { foxlocker_core::now() } else { chosen.updated.clone() };
            item.value = vault.seal_with_note(&name, &chosen.password, &note).map_err(|e| e.to_string())?;
            vault.add(item).map_err(|e| e.to_string())?;
            if !group.folder.is_empty() {
                vault.add_folder(&group.folder);
            }
            names.push(name);
        }
        Ok(())
    })();
    let saved = built.and_then(|()| if names.is_empty() { Ok(()) } else { inner.save() });
    if let Err(e) = saved {
        // Nothing half done: the vault in memory goes back, and the import waits to be tried again.
        inner.vault = Some(before);
        inner.import = Some(pending);
        return Err(e);
    }
    inner.import_undo = (!names.is_empty()).then(|| Undo { names: names.clone(), mtime: inner.mtime });

    let (mut file_deleted, mut file_kept) = (false, false);
    if decision.delete_file && pending.has_file {
        file_deleted = std::fs::remove_file(&pending.path).is_ok();
        file_kept = !file_deleted;
    }
    let file = pending.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    inner.record(Activity { time: foxlocker_core::now(), kind: "create".into(), command: format!("import {file}"), names: names.clone(), allowed: true });
    if let Some(reply) = pending.reply {
        let _ = reply.send(Response::Imported { added: names.clone(), left_out, file_deleted });
    }
    drop(guard);
    let _ = app.emit("activity", ());
    if !names.is_empty() {
        github::after_change(&app, state.inner(), format!("import {} entries", names.len()));
    }
    Ok(Done { added: names.len(), left_out, file_deleted, file_kept })
}

/// How many entries the last import added, while it can still be taken back.
#[tauri::command]
pub fn import_undoable(state: State<Shared>) -> usize {
    let mut inner = lock(&state);
    let _ = inner.reload();
    match &inner.import_undo {
        Some(undo) if undo.mtime == inner.mtime && inner.key.is_some() => undo.names.len(),
        _ => 0,
    }
}

#[tauri::command]
pub fn import_undo(app: AppHandle, state: State<Shared>) -> Result<usize, String> {
    let mut inner = lock(&state);
    inner.reload()?;
    inner.unlocked()?;
    inner.editable()?;
    let undo = inner.import_undo.take().ok_or("nothing_to_undo")?;
    // Only while the file is as the import left it: after any other change,
    // taking entries away by name could take away what the person did since.
    if undo.mtime != inner.mtime {
        return Err("changed_since".into());
    }
    let vault = inner.vault.as_mut().unwrap();
    let mut removed = 0;
    for name in &undo.names {
        removed += usize::from(vault.remove(name).is_ok());
    }
    inner.save()?;
    drop(inner);
    github::after_change(&app, state.inner(), format!("undo import of {removed} entries"));
    Ok(removed)
}
