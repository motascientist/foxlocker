//! `fox`: the side of the vault meant for scripts and AI agents.
//!
//! It can list names, add or rotate sealed values and ask the app to run a
//! command with the values in its environment. It never holds a value: the
//! app starts the command and sends back its output, masked. Reading a
//! secret is done by a person, in the app.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use foxlocker_core::config::Config;
use foxlocker_core::ipc::{self, Input, Request, Response};
use foxlocker_core::{blank_item, generate, now, Recipe, Value, Vault};

#[derive(Parser)]
#[command(name = "fox", version, about = "Use sealed values without reading them.")]
struct Cli {
    /// Vault file (default: the one the app has open, or $FOX_VAULT)
    #[arg(long, global = true)]
    vault: Option<PathBuf>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// List entries: names and descriptions, never values
    Ls {
        #[arg(long)]
        json: bool,
    },
    /// Whether the app is running, unlocked and accepting `run`
    Status,
    /// Run a command with the sealed values in its environment
    Run {
        /// The entries the command needs (comma separated)
        #[arg(long, value_delimiter = ',')]
        only: Option<Vec<String>>,
        /// Every entry of the vault, except notes
        #[arg(long, conflicts_with = "only")]
        all: bool,
        #[arg(trailing_var_arg = true, required = true)]
        command: Vec<String>,
    },
    /// Create or replace an entry. The value is generated here or typed in the app
    Set {
        name: String,
        /// Generate a random value and seal it (works with the vault locked)
        #[arg(long)]
        generate: bool,
        #[arg(long, default_value_t = 24)]
        length: usize,
        #[arg(long)]
        no_symbols: bool,
        /// Store a non-secret value in clear (URL, host, id)
        #[arg(long, conflicts_with = "generate")]
        plain: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        group: Option<String>,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        url: Option<String>,
        /// login (default), token or note
        #[arg(long)]
        kind: Option<String>,
        /// Expiry date of a token, YYYY-MM-DD
        #[arg(long)]
        expires: Option<String>,
    },
    /// Seal every KEY=VALUE of a dotenv file into the vault (works locked)
    Import {
        file: PathBuf,
        /// Folder for the imported entries
        #[arg(long)]
        group: Option<String>,
        /// login, token (default) or note
        #[arg(long, default_value = "token")]
        kind: String,
        /// Overwrite entries that already exist
        #[arg(long)]
        replace: bool,
        /// Do not turn the comments above each entry into its note
        #[arg(long)]
        no_notes: bool,
    },
    /// Is the entry filled? Shows length and date, never the value
    Check { name: String },
    /// Remove an entry
    Rm { name: String },
    /// Print the vault path
    Path,
}

fn main() -> ExitCode {
    foxlocker_core::config::adopt_legacy_home();
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("fox: {message}");
            ExitCode::from(1)
        }
    }
}

fn vault_path(cli: &Cli) -> Result<PathBuf, String> {
    cli.vault
        .clone()
        .or_else(|| Config::load().vault_path())
        .ok_or_else(|| "no vault yet. Open the FoxLocker app to create one, or pass --vault.".to_string())
}

fn load(cli: &Cli) -> Result<(PathBuf, Vault), String> {
    let path = vault_path(cli)?;
    let vault = Vault::load(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((path, vault))
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    match &cli.command {
        Cmd::Path => println!("{}", vault_path(&cli)?.display()),

        Cmd::Ls { json } => {
            let (_, vault) = load(&cli)?;
            let infos = vault.infos();
            if *json {
                println!("{}", serde_json::to_string_pretty(&infos).unwrap());
            } else {
                let mut group = None;
                for i in &infos {
                    if group != Some(&i.group) {
                        println!("{}", if i.group.is_empty() { "(no group)" } else { &i.group });
                        group = Some(&i.group);
                    }
                    let kind = if i.sealed { "sealed" } else { "plain " };
                    let mut extra = vec![];
                    if !i.kind.is_empty() {
                        extra.push(format!("[{}]", i.kind));
                    }
                    if !i.title.is_empty() {
                        extra.push(i.title.clone());
                    }
                    if !i.user.is_empty() {
                        extra.push(i.user.clone());
                    }
                    println!("  {:<32} {kind}  {}", i.name, extra.join(" · "));
                }
            }
        }

        Cmd::Status => match ask(&Request::Status)? {
            Response::Status { unlocked, agent_access, vault } => {
                println!("app: running");
                println!("vault: {vault}");
                println!("unlocked: {unlocked}");
                println!("agent access: {agent_access}");
            }
            other => return Err(refusal(other)),
        },

        Cmd::Check { name } => {
            let (_, vault) = load(&cli)?;
            let item = vault.get(name).map_err(|e| e.to_string())?;
            match &item.value {
                Value::Plain(v) => println!("{name}: plain, {} chars", v.chars().count()),
                Value::Sealed(_) => {
                    let updated = if item.updated.is_empty() { "unknown" } else { &item.updated };
                    match ask(&Request::Check { name: name.clone() }) {
                        Ok(Response::Checked { length, .. }) => {
                            println!("{name}: sealed, {length} chars, updated {updated}")
                        }
                        _ => println!("{name}: sealed, updated {updated} (unlock the app to see the length)"),
                    }
                }
            }
        }

        Cmd::Import { file, group, kind, replace, no_notes } => {
            let (path, mut vault) = load(&cli)?;
            if let Some(pinned) = Config::load().pinned_recipient {
                if pinned != vault.recipient {
                    return Err("the key in the vault header changed since it was last unlocked on this machine. Unlock it in the FoxLocker window to confirm it is yours.".into());
                }
            }
            let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
            let (pairs, mut unreadable) = parse_dotenv(&String::from_utf8_lossy(&bytes));
            let folder = group.clone().unwrap_or_default();
            let kind = if kind == "login" { String::new() } else { kind.clone() };
            let (mut added, mut replaced, mut kept, mut with_note) = (0, 0, Vec::new(), 0);
            for (line, raw_name, value, comment) in pairs {
                let name = raw_name.to_ascii_uppercase();
                if !foxlocker_core::valid_name(&name) {
                    unreadable.push(line);
                    continue;
                }
                let exists = vault.get(&name).is_ok();
                if exists && !*replace {
                    kept.push(name);
                    continue;
                }
                // The note travels inside the sealed value, never in clear.
                let note = if *no_notes { String::new() } else { comment };
                if !note.is_empty() {
                    with_note += 1;
                }
                let sealed = vault.seal_with_note(&name, &value, &note).map_err(|e| e.to_string())?;
                if !exists {
                    let mut item = blank_item();
                    item.name = name.clone();
                    item.title = name.clone();
                    item.group = folder.clone();
                    item.kind = kind.clone();
                    vault.add(item).map_err(|e| e.to_string())?;
                    added += 1;
                } else {
                    replaced += 1;
                }
                let item = vault.get_mut(&name).unwrap();
                item.value = sealed;
                item.updated = now();
                item.seal.clear();
            }
            if !folder.is_empty() {
                vault.add_folder(&folder);
            }
            vault.save(&path).map_err(|e| e.to_string())?;
            // Names and line numbers only: nothing here prints a value.
            println!("imported: {added} new, {replaced} replaced, {with_note} with a note taken from the comments");
            if !kept.is_empty() {
                println!("already in the vault, left as they were ({}): {}", kept.len(), kept.join(", "));
            }
            if !unreadable.is_empty() {
                unreadable.sort_unstable();
                let lines: Vec<String> = unreadable.iter().map(|n| n.to_string()).collect();
                println!("lines not understood ({}): {}", lines.len(), lines.join(", "));
            }
            if foxlocker_core::sync::enabled(&path) {
                match foxlocker_core::sync::sync(&path, &format!("import {added} entries")) {
                    Ok(()) => println!("synced"),
                    Err(e) => eprintln!("fox: saved, but not synced: {e}"),
                }
            }
        }

        Cmd::Rm { name } => {
            let (path, mut vault) = load(&cli)?;
            vault.remove(name).map_err(|e| e.to_string())?;
            vault.save(&path).map_err(|e| e.to_string())?;
                push_change(&path, name);
            println!("removed {name}");
        }

        Cmd::Set { name, generate: gen, length, no_symbols, plain, title, group, user, url, kind, expires } => {
            let (path, mut vault) = load(&cli)?;
            // Sealing to a replaced public key would hand the value to someone else.
            if let Some(pinned) = Config::load().pinned_recipient {
                if pinned != vault.recipient {
                    return Err("the key in the vault header changed since it was last unlocked on this machine. Unlock it in the FoxLocker window to confirm it is yours.".into());
                }
            }
            if !foxlocker_core::valid_name(name) {
                return Err(foxlocker_core::Error::InvalidName(name.clone()).to_string());
            }
            let exists = vault.get(name).is_ok();
            if !exists {
                let mut item = blank_item();
                item.name = name.clone();
                vault.add(item).map_err(|e| e.to_string())?;
            }
            let new_value = if let Some(p) = plain {
                Some(Value::Plain(p.clone()))
            } else if *gen {
                let recipe = Recipe { length: *length, digits: true, symbols: !*no_symbols };
                Some(vault.seal(name, &generate(recipe)).map_err(|e| e.to_string())?)
            } else {
                None
            };
            let typed_in_app = new_value.is_none();
            let item = vault.get_mut(name).unwrap();
            let before = item.clone();
            if let Some(v) = title { item.title = v.clone() }
            if let Some(v) = group { item.group = v.clone() }
            if let Some(v) = user { item.user = v.clone() }
            if let Some(v) = url { item.url = v.clone() }
            if let Some(v) = kind { item.kind = if v == "login" { String::new() } else { v.clone() } }
            if let Some(v) = expires { item.expires = v.clone() }
            if let Some(v) = new_value {
                item.value = v;
                item.updated = now();
            }
            // This command holds no key: what it changes carries no seal, and
            // waits for the person to confirm it in the app.
            if *item != before {
                item.seal.clear();
            }
            let request = Request::Ask {
                name: name.clone(),
                title: item.title.clone(),
                group: item.group.clone(),
                user: item.user.clone(),
                url: item.url.clone(),
            };
            if typed_in_app {
                // The value is typed by a person in the app window, never here.
                match ask(&request)? {
                    Response::Asked => {
                        println!("{name}: waiting for the value in the FoxLocker window")
                    }
                    other => return Err(refusal(other)),
                }
                if exists {
                    vault.save(&path).map_err(|e| e.to_string())?;
                push_change(&path, name);
                }
            } else {
                vault.save(&path).map_err(|e| e.to_string())?;
                push_change(&path, name);
                println!("{name}: {}", if *gen { "generated and sealed" } else { "saved" });
            }
        }

        Cmd::Run { only, all, command } => {
            if only.is_none() && !*all {
                return Err("name the entries the command needs: --only A,B (or --all for the whole vault)".into());
            }
            // The app starts the program and sends back what it writes. The
            // values stay there: this process never holds one.
            let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
            let request = Request::Run {
                args: command.clone(),
                names: only.clone(),
                cwd: cwd.to_string_lossy().into_owned(),
                env: std::env::vars_os()
                    .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
                    .collect(),
            };
            let code = run_in_app(&request)?;
            return Ok(ExitCode::from(code.clamp(0, 255) as u8));
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// KEY=VALUE lines of a dotenv file: line number, name, value and the
/// comments that explain the entry (the heading of its block plus the lines
/// right above it). Quoted values may span lines. Lines without `=` are
/// reported, not guessed.
fn parse_dotenv(text: &str) -> (Vec<(usize, String, String, String)>, Vec<usize>) {
    let lines: Vec<&str> = text.lines().collect();
    let (mut found, mut unreadable) = (Vec::new(), Vec::new());
    // A block is a run of lines with no blank line in it.
    let (mut heading, mut above, mut block_has_entry): (Vec<String>, Vec<String>, bool) = (Vec::new(), Vec::new(), false);
    let mut i = 0;
    while i < lines.len() {
        let number = i + 1;
        let line = lines[i].trim();
        i += 1;
        if line.is_empty() {
            heading.clear();
            above.clear();
            block_has_entry = false;
            continue;
        }
        if let Some(comment) = line.strip_prefix('#') {
            // Drop the rules people draw with dashes and equal signs.
            let comment = comment.trim().trim_matches(|c| c == '-' || c == '=').trim();
            if !comment.is_empty() {
                if block_has_entry { above.push(comment.to_string()) } else { heading.push(comment.to_string()) }
            }
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let Some((key, value)) = line.split_once('=') else {
            unreadable.push(number);
            continue;
        };
        let mut value = value.trim().to_string();
        for quote in ['"', '\''] {
            if value.starts_with(quote) {
                while !(value.len() >= 2 && value.ends_with(quote)) && i < lines.len() {
                    value.push('\n');
                    value.push_str(lines[i]);
                    i += 1;
                }
                if value.len() >= 2 && value.ends_with(quote) {
                    value = value[1..value.len() - 1].to_string();
                }
                break;
            }
        }
        let mut note = heading.clone();
        note.append(&mut above);
        block_has_entry = true;
        found.push((number, key.trim().to_string(), value, note.join("\n")));
    }
    (found, unreadable)
}

#[cfg(test)]
mod tests {
    use super::parse_dotenv;

    #[test]
    fn dotenv_lines() {
        let text = "# comment\nA=1\nexport B = \"two words\"\nloose-token-without-name\nC='x=y#z'\nD=\"line one\nline two\"\nE=\n";
        let (found, unreadable) = parse_dotenv(text);
        let pairs: Vec<(&str, &str)> = found.iter().map(|(_, k, v, _)| (k.as_str(), v.as_str())).collect();
        assert_eq!(pairs, vec![("A", "1"), ("B", "two words"), ("C", "x=y#z"), ("D", "line one\nline two"), ("E", "")]);
        assert_eq!(unreadable, vec![4]);
    }

    #[test]
    fn dotenv_comments_become_notes() {
        let text = "# ---------- Mail service (account 7) ----------\n# keys from the panel\nMAIL_USER=a\n# rotate every quarter\nMAIL_KEY=b\nMAIL_HOST=c\n\nLONE=1\n\n# =====\n# only a banner\n";
        let (found, _) = parse_dotenv(text);
        let notes: Vec<(&str, &str)> = found.iter().map(|(_, k, _, n)| (k.as_str(), n.as_str())).collect();
        assert_eq!(notes, vec![
            ("MAIL_USER", "Mail service (account 7)\nkeys from the panel"),
            ("MAIL_KEY", "Mail service (account 7)\nkeys from the panel\nrotate every quarter"),
            ("MAIL_HOST", "Mail service (account 7)\nkeys from the panel"),
            ("LONE", ""),
        ]);
    }
}

/// If the vault is in a Git work tree, record and push the change.
fn push_change(path: &std::path::Path, name: &str) {
    if !foxlocker_core::sync::enabled(path) {
        return;
    }
    if let Err(e) = foxlocker_core::sync::sync(path, &format!("update {name}")) {
        eprintln!("fox: saved, but not synced: {e}");
    }
}

fn app_closed() -> String {
    "the FoxLocker app is not running. Open it and unlock the vault.".to_string()
}

#[cfg(windows)]
async fn connect() -> Result<tokio::net::windows::named_pipe::NamedPipeClient, String> {
    use tokio::net::windows::named_pipe::ClientOptions;
    // Every instance of the pipe may be taken for an instant while the app
    // serves another request (ERROR_PIPE_BUSY).
    for _ in 0..40 {
        match ClientOptions::new().open(ipc::endpoint()) {
            Ok(pipe) => return Ok(pipe),
            Err(e) if e.raw_os_error() == Some(231) => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(_) => break,
        }
    }
    Err(app_closed())
}

#[cfg(unix)]
async fn connect() -> Result<tokio::net::UnixStream, String> {
    tokio::net::UnixStream::connect(ipc::endpoint()).await.map_err(|_| app_closed())
}

/// `fox run`: asks the app to run the program, forwards this process's
/// standard input to it and prints what comes back. Returns the exit code.
fn run_in_app(request: &Request) -> Result<i32, String> {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

    let runtime = tokio::runtime::Builder::new_current_thread().enable_io().build().map_err(|e| e.to_string())?;
    runtime.block_on(async {
        let (read, mut write) = tokio::io::split(connect().await?);
        let mut line = serde_json::to_string(request).unwrap();
        line.push('\n');
        write.write_all(line.as_bytes()).await.map_err(|e| e.to_string())?;
        write.flush().await.map_err(|e| e.to_string())?;

        // Standard input is read on a plain thread: a read from a terminal
        // cannot be interrupted, and must not keep the command from ending.
        let (chunks, mut inbox) = tokio::sync::mpsc::channel::<Option<Vec<u8>>>(8);
        std::thread::spawn(move || {
            let mut stdin = std::io::stdin().lock();
            let mut buf = [0u8; 8192];
            loop {
                match stdin.read(&mut buf) {
                    Ok(0) | Err(_) => {
                        let _ = chunks.blocking_send(None);
                        return;
                    }
                    Ok(n) => {
                        if chunks.blocking_send(Some(buf[..n].to_vec())).is_err() {
                            return;
                        }
                    }
                }
            }
        });
        let input = async {
            while let Some(chunk) = inbox.recv().await {
                let ended = chunk.is_none();
                let message = match chunk {
                    Some(bytes) => Input::Stdin { data: ipc::encode(&bytes) },
                    None => Input::StdinEnd,
                };
                let mut line = serde_json::to_string(&message).unwrap();
                line.push('\n');
                if write.write_all(line.as_bytes()).await.is_err() || write.flush().await.is_err() || ended {
                    break;
                }
            }
            // The connection stays open: closing it would tell the app we left.
            std::future::pending::<()>().await
        };
        let output = async {
            let mut read = tokio::io::BufReader::new(read);
            let mut line = String::new();
            loop {
                line.clear();
                match read.read_line(&mut line).await {
                    Ok(0) | Err(_) => return Err("the FoxLocker app closed before the command ended".to_string()),
                    Ok(_) => {}
                }
                match serde_json::from_str::<Response>(line.trim()).map_err(|e| format!("bad answer from the app: {e}"))? {
                    Response::Output { stream, data } => {
                        let bytes = ipc::decode(&data).unwrap_or_default();
                        if stream == "err" {
                            let mut sink = std::io::stderr().lock();
                            let _ = sink.write_all(&bytes);
                            let _ = sink.flush();
                        } else {
                            let mut sink = std::io::stdout().lock();
                            let _ = sink.write_all(&bytes);
                            let _ = sink.flush();
                        }
                    }
                    Response::Exit { code } => return Ok(code),
                    other => return Err(refusal(other)),
                }
            }
        };
        tokio::select! {
            code = output => code,
            _ = input => unreachable!("input never ends"),
        }
    })
}

fn refusal(response: Response) -> String {
    match response {
        Response::Refused { code, message } => match code.as_str() {
            "locked" => "the vault is locked. Unlock it in the FoxLocker window.".into(),
            "agent_off" => "agent access is off. Turn it on in the FoxLocker window.".into(),
            "denied" => format!("{message}."),
            _ => message,
        },
        _ => "unexpected answer from the app".into(),
    }
}

/// One request, one answer, over the local pipe of the running app.
fn ask(request: &Request) -> Result<Response, String> {
    let closed = || "the FoxLocker app is not running. Open it and unlock the vault.".to_string();
    let mut line = serde_json::to_string(request).unwrap();
    line.push('\n');

    #[cfg(windows)]
    let mut stream = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(ipc::endpoint())
        .map_err(|_| closed())?;
    #[cfg(unix)]
    let mut stream = std::os::unix::net::UnixStream::connect(ipc::endpoint()).map_err(|_| closed())?;

    stream.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer).map_err(|e| e.to_string())?;
    serde_json::from_str(answer.trim()).map_err(|e| format!("bad answer from the app: {e}"))
}
