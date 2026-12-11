//! Local endpoint for the `fox` command. One JSON request per connection.
//!
//! No sealed value leaves the app through here. `fox run` is carried out by
//! the app: it starts the program with the values in its environment and
//! sends back what the program wrote, masked. Whoever connects (the `fox`
//! command or anything pretending to be it) gets output, never values.
//!
//! Starting a program is never silent: unless the person already allowed
//! that exact program, arguments, folder and entries, the window asks.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use foxlocker_core::ipc::{self, Imported, Input, NewValue, Request, Response};
use foxlocker_core::{blank_item, Recipe, Value, Zeroize, Zeroizing};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

use crate::{bring_to_front, lock, resolve, Activity, Approval, AskForm, Shared};

/// How long a request waits for the person at the screen.
const APPROVAL_WAIT: Duration = Duration::from_secs(120);

pub fn serve(app: AppHandle, shared: Shared) {
    tauri::async_runtime::spawn(async move {
        if let Err(e) = listen(app, shared).await {
            eprintln!("fox: pipe unavailable: {e}");
        }
    });
}

#[cfg(windows)]
async fn listen(app: AppHandle, shared: Shared) -> std::io::Result<()> {
    use tokio::net::windows::named_pipe::ServerOptions;
    let name = ipc::endpoint();
    let mut server = ServerOptions::new()
        .first_pipe_instance(true)
        .reject_remote_clients(true)
        .create(&name)?;
    loop {
        server.connect().await?;
        let connection = server;
        server = ServerOptions::new().reject_remote_clients(true).create(&name)?;
        tauri::async_runtime::spawn(serve_one(connection, app.clone(), shared.clone()));
    }
}

#[cfg(unix)]
async fn listen(app: AppHandle, shared: Shared) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let path = ipc::endpoint();
    // In the app's own folder the socket is out of reach before it even has its mode.
    if let Some(parent) = std::path::Path::new(&path).parent().filter(|p| p.starts_with(foxlocker_core::config::dir())) {
        foxlocker_core::lock::private_dir(parent)?;
    }
    let _ = std::fs::remove_file(&path);
    let listener = tokio::net::UnixListener::bind(&path)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    loop {
        let (connection, _) = listener.accept().await?;
        tauri::async_runtime::spawn(serve_one(connection, app.clone(), shared.clone()));
    }
}

async fn serve_one<S: AsyncRead + AsyncWrite + Unpin + Send + 'static>(stream: S, app: AppHandle, shared: Shared) {
    let (read, mut write) = tokio::io::split(stream);
    let mut read = BufReader::new(read);
    // An import carries values in its request: the line is wiped once read.
    let mut line = Zeroizing::new(String::new());
    let got = tokio::time::timeout(Duration::from_secs(5), read.read_line(&mut line)).await;
    if !matches!(got, Ok(Ok(n)) if n > 0) {
        return;
    }
    match serde_json::from_str::<Request>(line.trim()) {
        Ok(Request::Run { args, names, cwd, env }) => {
            run(RunRequest { args, names, cwd, env }, read, write, &app, &shared).await;
        }
        Ok(request @ (Request::Set { .. } | Request::Remove { .. } | Request::Import { .. })) => {
            let response = change(request, &mut read, &app, &shared).await;
            send(&mut write, &response).await;
        }
        Ok(Request::ImportFile { path, keep_file }) => {
            let response = import_file(path, keep_file, &mut read, &app, &shared).await;
            send(&mut write, &response).await;
        }
        Ok(Request::Verify { name }) => {
            let response = verify_entry(name, &mut read, &app, &shared).await;
            send(&mut write, &response).await;
        }
        Ok(Request::ImportOnePassword { item }) => {
            let response = import_onepassword(item, &mut read, &app, &shared).await;
            send(&mut write, &response).await;
        }
        Ok(request) => {
            send(&mut write, &answer(request, &app, &shared)).await;
        }
        Err(_) => {
            let no = refused("error", "request not understood: the fox command and the FoxLocker app must be the same version");
            send(&mut write, &no).await;
        }
    }
}

/// Writes one message. False when the caller is gone.
async fn send<W: AsyncWrite + Unpin>(write: &mut W, response: &Response) -> bool {
    let mut out = serde_json::to_string(response).unwrap();
    out.push('\n');
    write.write_all(out.as_bytes()).await.is_ok() && write.flush().await.is_ok()
}

fn refused(code: &str, message: &str) -> Response {
    Response::Refused { code: code.into(), message: message.into() }
}

fn gate(inner: &crate::Inner) -> Option<Response> {
    if inner.key.is_none() {
        Some(refused("locked", "the vault is locked"))
    } else if !inner.agent_on() {
        Some(refused("agent_off", "agent access is off"))
    } else if inner.review.is_some() {
        Some(refused("review", "the vault file changed outside the app: review the changes in the FoxLocker window"))
    } else {
        None
    }
}

fn record(shared: &Shared, app: &AppHandle, command: &str, names: Vec<String>, allowed: bool) {
    lock(shared).record(Activity {
        time: foxlocker_core::now(),
        kind: "run".into(),
        command: command.to_string(),
        names,
        allowed,
    });
    let _ = app.emit("activity", ());
}

struct RunRequest {
    args: Vec<String>,
    names: Option<Vec<String>>,
    cwd: String,
    env: BTreeMap<String, String>,
}

/// A request the person agreed to, ready to start.
struct Granted {
    program: PathBuf,
    /// The entries, as environment variables of the program.
    secrets: BTreeMap<String, String>,
    masks: std::sync::Arc<Masks>,
}

/// The app's copy of the values is wiped as soon as the program has them.
impl Drop for Granted {
    fn drop(&mut self) {
        for value in self.secrets.values_mut() {
            value.zeroize();
        }
    }
}

/// Each value and the label that replaces it in the output. Shared by the two
/// output streams, wiped when the last of them ends.
struct Masks(Vec<(Vec<u8>, Vec<u8>)>);

impl Drop for Masks {
    fn drop(&mut self) {
        for (value, _) in &mut self.0 {
            value.zeroize();
        }
    }
}

/// `fox run`: the program is started here, and the connection carries its
/// output back. The values never travel on the pipe.
async fn run<R, W>(request: RunRequest, mut read: R, mut write: W, app: &AppHandle, shared: &Shared)
where
    R: AsyncBufRead + Unpin + Send,
    W: AsyncWrite + Unpin + Send,
{
    let granted = match grant(&request, &mut read, app, shared).await {
        Ok(granted) => granted,
        Err(no) => {
            send(&mut write, &no).await;
            return;
        }
    };

    let mut command = tokio::process::Command::new(&granted.program);
    command
        .args(&request.args[1..])
        .current_dir(&request.cwd)
        // The caller's environment, not the app's, then the entries on top.
        .env_clear()
        .envs(&request.env)
        .envs(&granted.secrets)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    // A group of its own, so that what the program starts can be ended with it.
    #[cfg(unix)]
    command.process_group(0);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            send(&mut write, &refused("error", &format!("{}: {e}", request.args[0]))).await;
            return;
        }
    };
    // Whatever the program starts dies with it if the caller goes away.
    #[cfg(windows)]
    let job = child.raw_handle().and_then(job::Job::around);

    let (frames, mut outbox) = mpsc::channel::<Response>(64);
    if let Some(out) = child.stdout.take() {
        tauri::async_runtime::spawn(pump(out, "out", granted.masks.clone(), frames.clone()));
    }
    if let Some(err) = child.stderr.take() {
        tauri::async_runtime::spawn(pump(err, "err", granted.masks.clone(), frames.clone()));
    }
    drop(frames);
    // The program has the values now: the copies made to start it are wiped
    // (`granted`) or at least released (`command`, which this code cannot wipe).
    drop(granted);
    drop(command);
    let mut stdin = child.stdin.take();

    // Ends when the caller is gone: closed terminal, Ctrl+C, a killed agent.
    let caller = async {
        let mut line = String::new();
        loop {
            line.clear();
            match read.read_line(&mut line).await {
                Ok(0) | Err(_) => return,
                Ok(_) => match serde_json::from_str::<Input>(line.trim()) {
                    Ok(Input::Stdin { data }) => {
                        if let (Some(pipe), Some(bytes)) = (stdin.as_mut(), ipc::decode(&data)) {
                            if pipe.write_all(&bytes).await.is_err() || pipe.flush().await.is_err() {
                                stdin = None;
                            }
                        }
                    }
                    Ok(Input::StdinEnd) => stdin = None,
                    Err(_) => {}
                },
            }
        }
    };
    // Ends with the exit code, once the program closed its output and exited.
    let program = async {
        while let Some(frame) = outbox.recv().await {
            if !send(&mut write, &frame).await {
                return None;
            }
        }
        child.wait().await.ok().map(|status| status.code().unwrap_or(1))
    };
    let code = tokio::select! {
        code = program => code,
        _ = caller => None,
    };
    match code {
        Some(code) => {
            // A program that ended on its own may leave others running, as in a shell.
            #[cfg(windows)]
            if let Some(job) = job {
                job.release();
            }
            send(&mut write, &Response::Exit { code }).await;
        }
        None => {
            // The whole group: the program and whatever it started.
            #[cfg(unix)]
            if let Some(pid) = child.id() {
                unsafe {
                    libc::killpg(pid as libc::pid_t, libc::SIGKILL);
                }
            }
            let _ = child.kill().await;
            // Dropping the job ends everything the program started.
            #[cfg(windows)]
            drop(job);
        }
    }
}

/// Sends what the program writes, line by line, with the values masked.
async fn pump<S: AsyncRead + Unpin>(source: S, stream: &'static str, masks: std::sync::Arc<Masks>, frames: mpsc::Sender<Response>) {
    let mut reader = BufReader::new(source);
    let mut buf = Vec::new();
    loop {
        // A line may hold a value before it is masked.
        buf.zeroize();
        match reader.read_until(b'\n', &mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let frame = Response::Output { stream: stream.into(), data: ipc::encode(&ipc::mask(&buf, &masks.0)) };
                if frames.send(frame).await.is_err() {
                    break;
                }
            }
        }
    }
}

/// Puts a request in front of the person and waits for the answer. A caller
/// that goes away withdraws it. `Err` says why it was not allowed.
async fn ask_person<R: AsyncBufRead + Unpin + Send>(mut approval: Approval, read: &mut R, app: &AppHandle, shared: &Shared) -> Result<(), &'static str> {
    let (reply, decision) = tokio::sync::oneshot::channel::<String>();
    approval.reply = Some(reply);
    let id = {
        let mut inner = lock(shared);
        inner.approval_seq += 1;
        let id = inner.approval_seq;
        inner.approvals.insert(id, approval);
        id
    };
    bring_to_front(app);
    let _ = app.emit("approve", ());
    let gone = async {
        // Input for a program may arrive early; only the end of the connection counts.
        match read.fill_buf().await {
            Ok(bytes) if !bytes.is_empty() => std::future::pending::<()>().await,
            _ => {}
        }
    };
    let decision = tokio::select! {
        decision = tokio::time::timeout(APPROVAL_WAIT, decision) => Some(decision),
        _ = gone => None,
    };
    lock(shared).approvals.remove(&id);
    let _ = app.emit("approve", ());
    match decision {
        Some(Ok(Ok(d))) if d == "once" || d == "always" => Ok(()),
        Some(Ok(_)) => Err("the request was denied in the FoxLocker window"),
        Some(Err(_)) => Err("nobody answered the request in the FoxLocker window"),
        None => Err("the request was withdrawn"),
    }
}

/// `fox verify`: tries the login of an entry on its own site, once, after the
/// person allows it in the window. The caller learns the result.
async fn verify_entry<R: AsyncBufRead + Unpin + Send>(name: String, read: &mut R, app: &AppHandle, shared: &Shared) -> Response {
    let site = {
        let inner = lock(shared);
        if let Some(no) = gate(&inner) {
            return no;
        }
        let Ok((vault, _)) = inner.unlocked() else { return refused("locked", "the vault is locked") };
        match vault.get(&name) {
            Ok(item) => crate::verify::origin(&item.url),
            Err(_) => return refused("not_found", &format!("no entry named {name}")),
        }
    };
    let Some(site) = site else {
        return Response::Verified { outcome: "no_site".into() };
    };
    let approval = Approval {
        kind: "verify".into(),
        command: site.clone(),
        program: String::new(),
        cwd: String::new(),
        names: vec![name.clone()],
        env: Vec::new(),
        key: String::new(),
        reply: None,
    };
    let command = format!("verify {site}");
    if let Err(why) = ask_person(approval, read, app, shared).await {
        record(shared, app, &command, vec![name], false);
        return refused("denied", why);
    }
    match crate::verify::run(shared, app, &name).await {
        Ok(outcome) => {
            record(shared, app, &command, vec![name], true);
            Response::Verified { outcome: outcome.code().into() }
        }
        Err(code) => refused("error", &code),
    }
}

/// Reads a password export and waits for the person to decide in the window.
/// The caller learns the names of what entered, never a value.
async fn import_file<R: AsyncBufRead + Unpin + Send>(path: String, keep_file: bool, read: &mut R, app: &AppHandle, shared: &Shared) -> Response {
    let (reply, done) = tokio::sync::oneshot::channel::<Response>();
    {
        let mut inner = lock(shared);
        if let Some(no) = gate(&inner) {
            return no;
        }
        if let Err(code) = crate::importer::prepare(&mut inner, std::path::Path::new(&path), keep_file, Some(reply)) {
            let message = match code.as_str() {
                "unreadable" => "the file could not be read",
                "encrypted_export" => "this export is encrypted: export it again from Bitwarden as .json or .csv without a password",
                "unknown_format" => "this file is not a password export FoxLocker knows: Chrome, Edge, Brave, Firefox (.csv) or Bitwarden (.json, .csv)",
                "empty" => "the file has no entry with a password",
                other => other,
            };
            return refused("error", message);
        }
    }
    wait_import(done, read, app, shared).await
}

/// Fetches logins from 1Password and waits for the person to decide in the window.
async fn import_onepassword<R: AsyncBufRead + Unpin + Send>(item: Option<String>, read: &mut R, app: &AppHandle, shared: &Shared) -> Response {
    {
        let mut inner = lock(shared);
        if let Some(no) = gate(&inner) {
            return no;
        }
        if let Err(code) = crate::importer::ready(&mut inner) {
            return refused("error", &code);
        }
    }
    // 1Password asks the person to allow its tool: nothing of ours is held while it waits.
    let fetched = tokio::task::spawn_blocking(move || crate::importer::fetch_onepassword(item.as_deref())).await;
    let staged = match fetched {
        Ok(Ok(text)) => foxlocker_core::import::read_onepassword(&text).map(|export| (export, tokio::sync::oneshot::channel::<Response>())),
        Ok(Err(code)) => Err(code),
        Err(_) => Err("op_refused".to_string()),
    };
    let done = match staged.and_then(|(export, (reply, done))| {
        crate::importer::stage(&mut lock(shared), std::path::PathBuf::from("1Password"), false, export, true, Some(reply)).map(|()| done)
    }) {
        Ok(done) => done,
        Err(code) => {
            let message = match code.as_str() {
                "op_missing" => "the 1Password command-line tool (op) is not installed on this computer",
                "op_refused" => "1Password did not hand the items over: unlock the 1Password app, turn on Settings > Developer > Integrate with 1Password CLI, allow the request, and check the item name",
                "unknown_format" => "the answer of the 1Password tool was not understood",
                "empty" => "1Password returned no login with a password",
                other => other,
            };
            return refused("error", message);
        }
    };
    wait_import(done, read, app, shared).await
}

/// Shows the staged import and waits for the person's answer.
async fn wait_import<R: AsyncBufRead + Unpin + Send>(done: tokio::sync::oneshot::Receiver<Response>, read: &mut R, app: &AppHandle, shared: &Shared) -> Response {
    bring_to_front(app);
    let _ = app.emit("import", ());
    let gone = async {
        match read.fill_buf().await {
            Ok(bytes) if !bytes.is_empty() => std::future::pending::<()>().await,
            _ => {}
        }
    };
    // Reading a long list takes a person longer than answering one request.
    let answer = tokio::select! {
        answer = tokio::time::timeout(Duration::from_secs(15 * 60), done) => answer.ok().and_then(Result::ok),
        _ = gone => None,
    };
    match answer {
        Some(response) => response,
        None => {
            crate::importer::cancel(&mut lock(shared), "withdrawn");
            let _ = app.emit("import", ());
            refused("denied", "nobody answered the import in the FoxLocker window")
        }
    }
}

/// What a `Set`, `Remove` or `Import` would do to the open vault.
struct Plan {
    /// create | replace | remove: what the person is asked, and what is recorded.
    kind: &'static str,
    command: &'static str,
    /// Entries that exist and would be replaced or removed.
    existing: Vec<String>,
    created: Vec<String>,
    /// Entries of an import that exist and are left alone.
    kept: Vec<String>,
}

fn plan(request: &Request, vault: &foxlocker_core::Vault) -> Result<Plan, Response> {
    let exists = |name: &str| vault.get(name).is_ok();
    let valid = |name: &str| {
        if foxlocker_core::valid_name(name) {
            Ok(())
        } else {
            Err(refused("error", &foxlocker_core::Error::InvalidName(name.to_string()).to_string()))
        }
    };
    let (mut existing, mut created, mut kept) = (Vec::new(), Vec::new(), Vec::new());
    let (kind, command) = match request {
        Request::Set { name, .. } => {
            valid(name)?;
            if exists(name) { existing.push(name.clone()) } else { created.push(name.clone()) }
            (if exists(name) { "replace" } else { "create" }, "fox set")
        }
        Request::Remove { name } => {
            if !exists(name) {
                return Err(refused("not_found", &foxlocker_core::Error::NotFound(name.clone()).to_string()));
            }
            existing.push(name.clone());
            ("remove", "fox rm")
        }
        Request::Import { entries, replace, .. } => {
            for entry in entries {
                valid(&entry.name)?;
                let list = match (exists(&entry.name), replace) {
                    (true, true) => &mut existing,
                    (true, false) => &mut kept,
                    (false, _) => &mut created,
                };
                if !list.contains(&entry.name) {
                    list.push(entry.name.clone());
                }
            }
            (if existing.is_empty() { "create" } else { "replace" }, "fox import")
        }
        _ => return Err(refused("error", "not a change")),
    };
    Ok(Plan { kind, command, existing, created, kept })
}

/// `fox set`, `fox rm`, `fox import`: the app makes the change, so it is
/// sealed and recorded. Replacing or deleting what exists is asked every
/// time, and so is creating an entry: what the app adds is sealed as the owner's.
async fn change<R: AsyncBufRead + Unpin + Send>(request: Request, read: &mut R, app: &AppHandle, shared: &Shared) -> Response {
    let ready = |inner: &mut crate::Inner| -> Result<(), Response> {
        inner.reload().map_err(|e| refused("error", &e))?;
        if inner.key.is_none() {
            return Err(refused("locked", "the vault is locked"));
        }
        inner.editable().map_err(|_| refused("review", "the vault file changed outside the app: review the changes in the FoxLocker window"))
    };

    // 1. What would it do, and does a person have to agree?
    let (plan, waiting) = {
        let mut inner = lock(shared);
        if let Err(no) = ready(&mut inner) {
            return no;
        }
        let plan = match plan(&request, inner.vault.as_ref().expect("ready")) {
            Ok(plan) => plan,
            Err(no) => return no,
        };
        let asking = !plan.existing.is_empty() || !plan.created.is_empty();
        let automatic = cfg!(debug_assertions) && std::env::var("FOX_DEV_APPROVE").is_ok();
        let waiting = (asking && !automatic).then(|| Approval {
            kind: plan.kind.into(),
            command: plan.command.into(),
            program: String::new(),
            cwd: String::new(),
            names: plan.existing.iter().chain(&plan.created).cloned().collect(),
            env: Vec::new(),
            key: String::new(),
            reply: None,
        });
        (plan, waiting)
    };
    let touched: Vec<String> = plan.existing.iter().chain(&plan.created).cloned().collect();
    let note = |shared: &Shared, allowed: bool| {
        lock(shared).record(Activity {
            time: foxlocker_core::now(),
            kind: plan.kind.into(),
            command: plan.command.into(),
            names: touched.clone(),
            allowed,
        });
        let _ = app.emit("activity", ());
    };
    if touched.is_empty() {
        return Response::Changed { added: vec![], replaced: vec![], removed: vec![], kept: plan.kept };
    }

    // 2. Ask the person at the screen.
    if let Some(approval) = waiting {
        if let Err(message) = ask_person(approval, read, app, shared).await {
            note(shared, false);
            return refused("denied", message);
        }
    }

    // 3. Make the change here, where it is sealed. The vault may have been
    // locked or changed while waiting.
    let outcome = {
        let mut inner = lock(shared);
        ready(&mut inner).and_then(|()| apply(&mut inner, request).map_err(|e| refused("error", &e)))
    };
    note(shared, outcome.is_ok());
    match outcome {
        Ok(()) => {
            crate::github::after_change(app, shared, format!("{} {}", plan.kind, touched.join(", ")));
            let (added, replaced, removed) = match plan.kind {
                "remove" => (vec![], vec![], plan.existing),
                _ => (plan.created, plan.existing, vec![]),
            };
            Response::Changed { added, replaced, removed, kept: plan.kept }
        }
        Err(no) => no,
    }
}

fn apply(inner: &mut crate::Inner, request: Request) -> Result<(), String> {
    let text = |e: foxlocker_core::Error| e.to_string();
    let (Some(vault), Some(key)) = (inner.vault.as_mut(), inner.key.as_ref()) else { return Err("locked".into()) };
    match request {
        Request::Set { name, value, title, group, user, url, kind, expires } => {
            let existed = vault.get(&name).is_ok();
            let value = match value {
                NewValue::Generate { length, symbols } => {
                    // A new value keeps the note the entry had.
                    let note = if existed { vault.open_note(key, &name).unwrap_or_default() } else { Zeroizing::default() };
                    let generated = foxlocker_core::generate(Recipe { length, digits: true, symbols });
                    vault.seal_with_note(&name, &generated, &note).map_err(text)?
                }
                NewValue::Plain { text } => Value::Plain(text),
            };
            if !existed {
                let mut item = blank_item();
                item.name = name.clone();
                vault.add(item).map_err(text)?;
            }
            let item = vault.get_mut(&name).map_err(text)?;
            if let Some(v) = title { item.title = v }
            if let Some(v) = group { item.group = v }
            if let Some(v) = user { item.user = v }
            if let Some(v) = url { item.url = v }
            if let Some(v) = kind { item.kind = v }
            if let Some(v) = expires { item.expires = v }
            item.value = value;
            item.checked.clear();
            item.updated = foxlocker_core::now();
        }
        Request::Remove { name } => {
            vault.remove(&name).map_err(text)?;
        }
        Request::Import { entries, group, kind, replace } => {
            for Imported { name, value, note } in entries {
                let (value, note) = (Zeroizing::new(value), Zeroizing::new(note));
                let existed = vault.get(&name).is_ok();
                if existed && !replace {
                    continue;
                }
                let sealed = vault.seal_with_note(&name, &value, &note).map_err(text)?;
                if !existed {
                    let mut item = blank_item();
                    item.name = name.clone();
                    item.title = name.clone();
                    item.group = group.clone();
                    item.kind = kind.clone();
                    vault.add(item).map_err(text)?;
                }
                let item = vault.get_mut(&name).map_err(text)?;
                item.value = sealed;
                item.checked.clear();
                item.updated = foxlocker_core::now();
            }
            if !group.is_empty() {
                vault.add_folder(&group);
            }
        }
        _ => return Err("not a change".into()),
    }
    inner.save()
}

/// Checks the request and, unless it was allowed before, asks the person.
async fn grant<R: AsyncBufRead + Unpin + Send>(request: &RunRequest, read: &mut R, app: &AppHandle, shared: &Shared) -> Result<Granted, Response> {
    let command = ipc::display_command(&request.args);
    let asked = request.names.clone().unwrap_or_default();

    // 1. Is it possible at all, and was this exact request allowed before?
    let (program, wanted, waiting) = {
        let mut inner = lock(shared);
        inner.reload().map_err(|e| refused("error", &e))?;
        let checked = match gate(&inner) {
            Some(no) => Err(no),
            None => crate::wanted_names(&inner, &request.names).map_err(|e| refused("not_found", &e)).and_then(|wanted| {
                let cwd = std::path::Path::new(&request.cwd);
                if request.args.is_empty() || !cwd.is_absolute() || !cwd.is_dir() {
                    return Err(refused("error", "the request names no command or no folder"));
                }
                let program = ipc::resolve_program(&request.args[0], cwd, &request.env)
                    .ok_or_else(|| refused("not_found", &format!("program not found: {}", request.args[0])))?;
                Ok((program, wanted))
            }),
        };
        let (program, wanted) = match checked {
            Ok(found) => found,
            Err(no) => {
                drop(inner);
                record(shared, app, &command, asked, false);
                return Err(no);
            }
        };
        let key = ipc::allow_key(&inner.file_name().unwrap_or_default(), &program, &request.args, &request.cwd, &wanted, &request.env);
        let allowed_before = inner.config.agent_allowed.contains(&key);
        let automatic = cfg!(debug_assertions) && std::env::var("FOX_DEV_APPROVE").is_ok();
        let waiting = (!allowed_before && !automatic).then(|| Approval {
            kind: "run".into(),
            command: command.clone(),
            program: program.display().to_string(),
            cwd: request.cwd.clone(),
            names: wanted.clone(),
            env: ipc::unusual_loaders(&request.env),
            key,
            reply: None,
        });
        (program, wanted, waiting)
    };

    // 2. Ask the person at the screen.
    if let Some(approval) = waiting {
        if let Err(message) = ask_person(approval, read, app, shared).await {
            record(shared, app, &command, wanted, false);
            return Err(refused("denied", message));
        }
    }

    // 3. Open the values, here. The vault may have been locked while waiting.
    let outcome = {
        let inner = lock(shared);
        match gate(&inner) {
            Some(no) => Err(no),
            None => resolve(&inner, &Some(wanted.clone())).map_err(|e| refused("not_found", &e)).map(|secrets| {
                // Values that reach the output are replaced by their names. This
                // catches accidents, not a program that encodes what it prints.
                let sealed = |name: &String| inner.vault.as_ref().and_then(|v| v.get(name).ok()).is_some_and(|i| i.is_sealed());
                let masks = secrets
                    .iter()
                    .filter(|(name, value)| value.len() >= 6 && sealed(name))
                    .map(|(name, value)| (value.as_bytes().to_vec(), format!("[{name}]").into_bytes()))
                    .collect::<Vec<_>>();
                (secrets, std::sync::Arc::new(Masks(masks)))
            }),
        }
    };
    record(shared, app, &command, wanted.clone(), outcome.is_ok());
    let (secrets, masks) = outcome?;
    Ok(Granted { program, secrets, masks })
}

fn answer(request: Request, app: &AppHandle, shared: &Shared) -> Response {
    let mut inner = lock(shared);
    if let Err(e) = inner.reload() {
        return refused("error", &e);
    }
    match request {
        Request::Status => Response::Status {
            unlocked: inner.key.is_some(),
            agent_access: inner.agent_on(),
            vault: inner.path().map(|p| p.display().to_string()).unwrap_or_default(),
        },

        Request::Run { .. } | Request::Set { .. } | Request::Remove { .. } | Request::Import { .. } | Request::ImportFile { .. } | Request::ImportOnePassword { .. } | Request::Verify { .. } => refused("error", "handled elsewhere"),

        Request::Check { name } => {
            if let Some(no) = gate(&inner) {
                return no;
            }
            let (vault, key) = inner.unlocked().expect("gated");
            match (vault.open(key, &name), vault.get(&name)) {
                (Ok(value), Ok(item)) => Response::Checked {
                    length: value.chars().count(),
                    updated: item.updated.clone(),
                },
                (Err(e), _) | (_, Err(e)) => refused("not_found", &e.to_string()),
            }
        }

        Request::Ask { name, title, group, user, url } => {
            inner.record(Activity {
                time: foxlocker_core::now(),
                kind: "ask".into(),
                command: String::new(),
                names: vec![name.clone()],
                allowed: true,
            });
            inner.ask = Some(AskForm { name, title, group, user, url });
            drop(inner);
            bring_to_front(app);
            let _ = app.emit("ask", ());
            Response::Asked
        }
    }
}

/// A Windows job object: the program and everything it starts, as one group
/// that ends when the job is closed.
#[cfg(windows)]
mod job {
    use std::os::windows::io::RawHandle;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    pub struct Job(HANDLE);

    // A job handle may be used and closed from any thread.
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    impl Job {
        pub fn around(process: RawHandle) -> Option<Job> {
            // SAFETY: plain Win32 calls on a handle this function owns and on
            // the live process handle of a child that has not been waited for.
            unsafe {
                let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if handle.is_null() {
                    return None;
                }
                let job = Job(handle);
                if !job.limit(JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE) || AssignProcessToJobObject(job.0, process as HANDLE) == 0 {
                    return None;
                }
                Some(job)
            }
        }

        fn limit(&self, flags: u32) -> bool {
            // SAFETY: `limits` is a zeroed, correctly sized structure that lives through the call.
            unsafe {
                let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                limits.BasicLimitInformation.LimitFlags = flags;
                SetInformationJobObject(
                    self.0,
                    JobObjectExtendedLimitInformation,
                    &limits as *const _ as *const core::ffi::c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                ) != 0
            }
        }

        /// Closes the job without ending what is still running in it.
        pub fn release(self) {
            self.limit(0);
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: the handle came from CreateJobObjectW and is closed once.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}
