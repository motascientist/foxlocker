//! Messages between the `fox` command and the running app.
//!
//! The app holds the unlocked key in memory and listens on a local pipe
//! (Windows named pipe, remote clients rejected) or a 0600 Unix socket.
//! One JSON request per connection, one JSON line per message.
//!
//! No message carries a sealed value out of the app. `run` is carried out by
//! the app itself: it starts the program, and the connection brings back
//! only what the program wrote, with the values masked.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD_NO_PAD as B64;
use base64::Engine;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Status,
    /// Run `args` with the named entries in its environment. `names: None` =
    /// every entry but the notes. `cwd` and `env` are those of the caller.
    /// Answered with `Output` messages and one final `Exit`.
    Run { args: Vec<String>, names: Option<Vec<String>>, cwd: String, env: BTreeMap<String, String> },
    /// Ask the person at the screen to type a value for `name`.
    Ask { name: String, title: String, group: String, user: String, url: String },
    /// Length and age of a value, without the value.
    Check { name: String },
    /// Create an entry or replace one. Replacing asks the person first.
    Set {
        name: String,
        value: NewValue,
        title: Option<String>,
        group: Option<String>,
        user: Option<String>,
        url: Option<String>,
        kind: Option<String>,
        expires: Option<String>,
    },
    /// Delete an entry. Always asks the person first.
    Remove { name: String },
    /// Seal a list of entries. With `replace`, the ones that exist are
    /// replaced (after the person agrees); without, they are left alone.
    Import { entries: Vec<Imported>, group: String, kind: String, replace: bool },
    /// Read the password export of a browser or of Bitwarden at `path` and
    /// show the person what would enter. The app reads the file: its values
    /// never pass through the caller. Answered with `Imported` once the
    /// person has decided in the window.
    ImportFile { path: String, keep_file: bool },
    /// Fetch logins from 1Password with its command-line tool and show the
    /// person what would enter. `item`: one item by name or id; `None`: every
    /// login. The app runs the tool: no value passes through the caller.
    /// Answered with `Imported`.
    ImportOnePassword { item: Option<String> },
    /// Try the login of an entry on its own site, once, after the person
    /// allows it. Answered with `Verified`: the result, never the value.
    Verify { name: String },
}

/// The value of an entry made by `fox set`. A generated one is made in the
/// app, so it never exists in the command's process.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "how", rename_all = "snake_case")]
pub enum NewValue {
    Generate { length: usize, symbols: bool },
    Plain { text: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Imported {
    pub name: String,
    pub value: String,
    pub note: String,
}

/// What the caller may send after `Run`, while the program is running.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Input {
    /// Bytes for the program's standard input (`encode`d).
    Stdin { data: String },
    StdinEnd,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Response {
    Status { unlocked: bool, agent_access: bool, vault: String },
    /// Bytes the program wrote (`encode`d), already masked. `stream`: out | err
    Output { stream: String, data: String },
    /// The program ended. Last message of a `Run`.
    Exit { code: i32 },
    Checked { length: usize, updated: String },
    Asked,
    /// What a `Set`, `Remove` or `Import` did, by entry name.
    Changed { added: Vec<String>, replaced: Vec<String>, removed: Vec<String>, kept: Vec<String> },
    /// What an `ImportFile` did: the names of the new entries, how many lines
    /// were left out, and whether the export was deleted afterwards.
    Imported { added: Vec<String>, left_out: usize, file_deleted: bool },
    /// `outcome`: ok | second_factor | wrong | unsupported | unreachable | no_site
    Verified { outcome: String },
    /// `code`: locked | agent_off | review | not_found | denied | error
    Refused { code: String, message: String },
}

pub fn encode(bytes: &[u8]) -> String {
    B64.encode(bytes)
}

pub fn decode(text: &str) -> Option<Vec<u8>> {
    B64.decode(text).ok()
}

pub fn endpoint() -> String {
    // Tests run a second, isolated app next to the real one.
    if let Ok(custom) = std::env::var("FOX_PIPE") {
        return custom;
    }
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "user".into());
    let user: String = user.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if cfg!(windows) {
        format!(r"\\.\pipe\foxlocker-{user}")
    } else {
        // The session's own folder, which only this account can enter. Where a
        // system has none, the app's folder: never a place others can write to.
        match std::env::var("XDG_RUNTIME_DIR") {
            Ok(base) if !base.is_empty() => format!("{base}/foxlocker-{user}.sock"),
            _ => crate::config::dir().join("fox.sock").display().to_string(),
        }
    }
}

// ---- running a program on behalf of the caller ---------------------------

/// The file a program name stands for, as the caller's shell would find it:
/// a path is taken from the caller's folder, a bare name is searched in the
/// caller's `PATH`. The person approves this file, not the name typed.
pub fn resolve_program(program: &str, cwd: &Path, env: &BTreeMap<String, String>) -> Option<PathBuf> {
    if program.is_empty() {
        return None;
    }
    let with_extensions = |base: PathBuf| -> Option<PathBuf> {
        if base.is_file() {
            return Some(base);
        }
        if cfg!(windows) {
            for ext in [".exe", ".com", ".cmd", ".bat"] {
                let mut name = base.clone().into_os_string();
                name.push(ext);
                let candidate = PathBuf::from(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        None
    };
    if program.contains('/') || (cfg!(windows) && (program.contains('\\') || program.contains(':'))) {
        let path = Path::new(program);
        let path = if path.is_absolute() { path.to_path_buf() } else { cwd.join(path) };
        return with_extensions(path);
    }
    // Windows keeps the variable as `Path`; names of variables are caseless there.
    let path_var = env
        .iter()
        .find(|(k, _)| if cfg!(windows) { k.eq_ignore_ascii_case("PATH") } else { k.as_str() == "PATH" })
        .map(|(_, v)| v.as_str())
        .unwrap_or("");
    std::env::split_paths(path_var)
        .filter(|dir| dir.is_absolute())
        .find_map(|dir| with_extensions(dir.join(program)))
}

/// The command line as one readable string, for the approval window and the
/// activity list. Arguments with spaces or quotes are quoted.
pub fn display_command(args: &[String]) -> String {
    args.iter()
        .map(|arg| {
            if !arg.is_empty() && !arg.chars().any(|c| c.is_whitespace() || c == '"') {
                arg.clone()
            } else {
                format!("\"{}\"", arg.replace('\\', "\\\\").replace('"', "\\\""))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Variables of the caller that decide what code a program loads or which
/// programs it finds. Whoever sets one of them runs their own code inside a
/// program the person allowed, so they are part of what was allowed.
pub const LOADERS: [&str; 22] = [
    "PATH", "PATHEXT", "PYTHONPATH", "PYTHONSTARTUP", "PYTHONHOME", "PYTHONINSPECT", "PYTHONUSERBASE", "NODE_OPTIONS", "NODE_PATH",
    "RUBYOPT", "RUBYLIB", "PERL5OPT", "PERL5LIB", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "CLASSPATH", "BASH_ENV", "ENV",
    "LD_PRELOAD", "LD_LIBRARY_PATH", "DYLD_INSERT_LIBRARIES", "DYLD_LIBRARY_PATH",
];

/// The loader variables the caller has set, by their upper-case name.
pub fn loaders(env: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    env.iter()
        .filter_map(|(name, value)| {
            // Windows keeps `Path` and finds it under any spelling.
            let known = if cfg!(windows) { name.to_ascii_uppercase() } else { name.clone() };
            (LOADERS.contains(&known.as_str()) && !value.is_empty()).then(|| (known, value.clone()))
        })
        .collect()
}

/// The loader variables worth naming to the person: all but the search paths
/// every terminal has.
pub fn unusual_loaders(env: &BTreeMap<String, String>) -> Vec<String> {
    loaders(env).into_keys().filter(|name| name != "PATH" && name != "PATHEXT").collect()
}

/// One always-allowed request: this vault, this program file, these exact
/// arguments, this folder, these entries, and these loader variables of the
/// caller. Nothing in it is joined with separators the caller could forge.
pub fn allow_key(vault_file: &str, program: &Path, args: &[String], cwd: &str, names: &[String], env: &BTreeMap<String, String>) -> String {
    let mut names = names.to_vec();
    names.sort();
    // An array, so the text does not depend on how a map orders its keys.
    let key = serde_json::json!([vault_file, program.to_string_lossy(), args, cwd, names, loaders(env)]);
    format!("{ALLOW_PREFIX}{key}")
}

/// Keys written before the loader variables were part of them do not start
/// with this, and are dropped: they would be honoured for any environment.
pub const ALLOW_PREFIX: &str = "v3:";

/// Replaces every occurrence of each value with its label.
pub fn mask(line: &[u8], masks: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
    let mut out = line.to_vec();
    for (value, label) in masks {
        if value.is_empty() || out.len() < value.len() {
            continue;
        }
        let mut replaced = Vec::with_capacity(out.len());
        let mut i = 0;
        while i < out.len() {
            if out[i..].starts_with(value) {
                replaced.extend_from_slice(label);
                i += value.len();
            } else {
                replaced.push(out[i]);
                i += 1;
            }
        }
        out = replaced;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_masked_wherever_they_appear() {
        let masks = vec![(b"s3cr3t-value".to_vec(), b"[TOKEN]".to_vec()), (b"hunter22".to_vec(), b"[PASS]".to_vec())];
        assert_eq!(mask(b"a=s3cr3t-value b=s3cr3t-value\n", &masks), b"a=[TOKEN] b=[TOKEN]\n");
        assert_eq!(mask(b"hunter22s3cr3t-value", &masks), b"[PASS][TOKEN]");
        assert_eq!(mask(b"nothing here\n", &masks), b"nothing here\n");
        assert_eq!(mask(b"\xff\xfehunter22\xff", &masks), b"\xff\xfe[PASS]\xff");
        assert_eq!(mask(b"short", &masks), b"short");
    }

    #[test]
    fn command_lines_show_where_arguments_end() {
        let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(display_command(&args(&["python", "job.py", "--month", "2026-12"])), "python job.py --month 2026-12");
        assert_eq!(display_command(&args(&["python", "-c", "print(1)"])), "python -c print(1)");
        // One argument with a space is not two arguments.
        assert_eq!(display_command(&args(&["run", "a b"])), "run \"a b\"");
        assert_ne!(display_command(&args(&["run", "a b"])), display_command(&args(&["run", "a", "b"])));
        assert_eq!(display_command(&args(&["echo", ""])), "echo \"\"");
    }

    #[test]
    fn an_allowed_request_is_exact() {
        let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let names = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let program = Path::new("/usr/bin/python");
        let env = |list: &[(&str, &str)]| list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>();
        let usual = env(&[("PATH", "/usr/bin"), ("HOME", "/home/ana"), ("TERM", "xterm")]);
        let key = allow_key("vault.fox.env", program, &args(&["python", "job.py"]), "/work", &names(&["B", "A"]), &usual);
        assert!(key.starts_with(ALLOW_PREFIX));
        // The order of the entries does not matter; everything else does.
        assert_eq!(key, allow_key("vault.fox.env", program, &args(&["python", "job.py"]), "/work", &names(&["A", "B"]), &usual));
        assert_ne!(key, allow_key("vault.fox.env", program, &args(&["python", "job.py", "x"]), "/work", &names(&["A", "B"]), &usual));
        assert_ne!(key, allow_key("vault.fox.env", program, &args(&["python job.py"]), "/work", &names(&["A", "B"]), &usual));
        assert_ne!(key, allow_key("vault.fox.env", Path::new("/tmp/python"), &args(&["python", "job.py"]), "/work", &names(&["A", "B"]), &usual));
        assert_ne!(key, allow_key("vault.fox.env", program, &args(&["python", "job.py"]), "/elsewhere", &names(&["A", "B"]), &usual));
        assert_ne!(key, allow_key("vault.fox.env", program, &args(&["python", "job.py"]), "/work", &names(&["A"]), &usual));
        assert_ne!(key, allow_key("other.fox.env", program, &args(&["python", "job.py"]), "/work", &names(&["A", "B"]), &usual));
        // A variable that makes the interpreter load other code is another request; so is another search path.
        let same = |e: &BTreeMap<String, String>| allow_key("vault.fox.env", program, &args(&["python", "job.py"]), "/work", &names(&["A", "B"]), e);
        assert_ne!(key, same(&env(&[("PATH", "/usr/bin"), ("HOME", "/home/ana"), ("PYTHONSTARTUP", "/tmp/x.py")])));
        assert_ne!(key, same(&env(&[("PATH", "/tmp/evil:/usr/bin"), ("HOME", "/home/ana")])));
        assert_ne!(key, same(&env(&[("PATH", "/usr/bin"), ("NODE_OPTIONS", "--require /tmp/x.js")])));
        // What does not load code does not count: a terminal's own variables change all the time.
        assert_eq!(key, same(&env(&[("PATH", "/usr/bin"), ("HOME", "/elsewhere"), ("WT_SESSION", "abc")])));
        assert_eq!(unusual_loaders(&env(&[("PATH", "/usr/bin"), ("PYTHONPATH", "/x"), ("NODE_OPTIONS", "")])), vec!["PYTHONPATH".to_string()]);
    }

    #[test]
    fn a_program_is_found_in_the_callers_folder_or_path() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        let work = dir.path().join("work");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(&work).unwrap();
        let tool = if cfg!(windows) { "tool.exe" } else { "tool" };
        std::fs::write(bin.join(tool), "").unwrap();
        std::fs::write(work.join(tool), "").unwrap();
        let path_name = if cfg!(windows) { "Path" } else { "PATH" };
        let env: BTreeMap<String, String> = [(path_name.to_string(), bin.display().to_string())].into();

        // A bare name is searched in the caller's PATH, not in its folder.
        assert_eq!(resolve_program("tool", &work, &env), Some(bin.join(tool)));
        // A path is taken from the caller's folder.
        let local = if cfg!(windows) { r".\tool" } else { "./tool" };
        assert_eq!(resolve_program(local, &work, &env).map(|p| p.file_name().unwrap().to_owned()), Some(tool.into()));
        assert!(resolve_program(local, &work, &env).unwrap().starts_with(&work));
        assert_eq!(resolve_program(bin.join(tool).to_str().unwrap(), &work, &env), Some(bin.join(tool)));
        assert_eq!(resolve_program("missing", &work, &env), None);
        assert_eq!(resolve_program("tool", &work, &BTreeMap::new()), None);
        assert_eq!(resolve_program("", &work, &env), None);
    }
}
