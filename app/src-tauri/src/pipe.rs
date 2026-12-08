//! Local endpoint for the `fox` command. One JSON line in, one out.
//!
//! Handing values to a program is never silent: unless the person already
//! allowed that exact command for those exact entries, the window asks.

use std::time::Duration;

use foxlocker_core::ipc::{self, Request, Response};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};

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
    let _ = std::fs::remove_file(&path);
    let listener = tokio::net::UnixListener::bind(&path)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    loop {
        let (connection, _) = listener.accept().await?;
        tauri::async_runtime::spawn(serve_one(connection, app.clone(), shared.clone()));
    }
}

async fn serve_one<S: AsyncRead + AsyncWrite + Unpin>(stream: S, app: AppHandle, shared: Shared) {
    let mut stream = BufReader::new(stream);
    let mut line = String::new();
    let read = tokio::time::timeout(Duration::from_secs(5), stream.read_line(&mut line)).await;
    if !matches!(read, Ok(Ok(n)) if n > 0) {
        return;
    }
    let response = match serde_json::from_str::<Request>(line.trim()) {
        Ok(Request::Resolve { names, command }) => hand_over(names, command, &app, &shared).await,
        Ok(request) => answer(request, &app, &shared),
        Err(e) => refused("error", &e.to_string()),
    };
    let mut out = serde_json::to_string(&response).unwrap();
    out.push('\n');
    let _ = stream.get_mut().write_all(out.as_bytes()).await;
    let _ = stream.get_mut().flush().await;
}

fn refused(code: &str, message: &str) -> Response {
    Response::Refused { code: code.into(), message: message.into() }
}

fn gate(inner: &crate::Inner) -> Option<Response> {
    if inner.key.is_none() {
        Some(refused("locked", "the vault is locked"))
    } else if !inner.agent_on() {
        Some(refused("agent_off", "agent access is off"))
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

/// Values for a child process of `fox run`, after the person agrees.
async fn hand_over(names: Option<Vec<String>>, command: String, app: &AppHandle, shared: &Shared) -> Response {
    // 1. Is it possible at all, and was this exact request allowed before?
    let (wanted, waiting) = {
        let mut inner = lock(shared);
        if let Err(e) = inner.reload() {
            return refused("error", &e);
        }
        if let Some(no) = gate(&inner) {
            drop(inner);
            record(shared, app, &command, names.unwrap_or_default(), false);
            return no;
        }
        let wanted = match crate::wanted_names(&inner, &names) {
            Ok(list) => list,
            Err(e) => {
                drop(inner);
                record(shared, app, &command, names.unwrap_or_default(), false);
                return refused("not_found", &e);
            }
        };
        let allowed_before = inner.config.agent_allowed.contains(&crate::allow_key(&inner, &command, &wanted));
        let automatic = cfg!(debug_assertions) && std::env::var("FOX_DEV_APPROVE").is_ok();
        if allowed_before || automatic {
            (wanted, None)
        } else {
            let (reply, decision) = tokio::sync::oneshot::channel::<String>();
            inner.approval_seq += 1;
            let id = inner.approval_seq;
            inner.approvals.insert(id, Approval { command: command.clone(), names: wanted.clone(), reply: Some(reply) });
            (wanted, Some((id, decision)))
        }
    };

    // 2. Ask the person at the screen.
    if let Some((id, decision)) = waiting {
        bring_to_front(app);
        let _ = app.emit("approve", ());
        let decision = tokio::time::timeout(APPROVAL_WAIT, decision).await;
        lock(shared).approvals.remove(&id);
        let _ = app.emit("approve", ());
        match decision {
            Ok(Ok(d)) if d == "once" || d == "always" => {}
            Ok(_) => {
                record(shared, app, &command, wanted, false);
                return refused("denied", "the request was denied in the FoxLocker window");
            }
            Err(_) => {
                record(shared, app, &command, wanted, false);
                return refused("denied", "nobody answered the request in the FoxLocker window");
            }
        }
    }

    // 3. Hand the values over. The vault may have been locked while waiting.
    let outcome = {
        let inner = lock(shared);
        match gate(&inner) {
            Some(no) => Err(no),
            None => resolve(&inner, &Some(wanted.clone())).map_err(|e| refused("not_found", &e)),
        }
    };
    record(shared, app, &command, wanted, outcome.is_ok());
    match outcome {
        Ok(env) => Response::Values { env },
        Err(no) => no,
    }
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

        Request::Resolve { .. } => refused("error", "handled elsewhere"),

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
