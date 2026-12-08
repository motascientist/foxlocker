//! Optional Git sync. If the vault file lives inside a Git work tree, every
//! change becomes a commit and is pushed; opening pulls first.
//!
//! This shells out to the user's `git`. The access token is handed to Git's
//! credential helper (Windows Credential Manager, macOS Keychain, libsecret)
//! and is never written to a file by this program. Commit messages carry
//! entry names only.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const VAULT_FILE: &str = "vault.fox.env";
/// The file's name while the app was called Local Password. Still opened and synced.
pub const LEGACY_VAULT_FILE: &str = "vault.lpw.env";
const SUFFIXES: [&str; 2] = [".fox.env", ".lpw.env"];

/// Is this the name of a vault file, under either name of the app?
pub fn is_vault_name(name: &str) -> bool {
    SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
}

/// The vault file of a synced folder: the old name if that is what the folder holds.
pub fn vault_in(dir: &Path) -> PathBuf {
    let old = dir.join(LEGACY_VAULT_FILE);
    if old.exists() && !dir.join(VAULT_FILE).exists() { old } else { dir.join(VAULT_FILE) }
}

fn base() -> Command {
    let mut command = Command::new("git");
    // Never block on a prompt: a sync that cannot authenticate fails instead.
    command.env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    command
}

fn finish(mut command: Command) -> Result<String, String> {
    let output = command.output().map_err(|_| "git_missing".to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(err.lines().last().unwrap_or("git failed").to_string())
    }
}

fn run(dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = base();
    command.arg("-C").arg(dir).args(args);
    finish(command)
}

fn dir_of(vault: &Path) -> PathBuf {
    vault.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."))
}

/// True when the vault file is inside a Git work tree with a remote.
pub fn enabled(vault: &Path) -> bool {
    let dir = dir_of(vault);
    run(&dir, &["rev-parse", "--is-inside-work-tree"]).map(|o| o == "true").unwrap_or(false)
        && run(&dir, &["remote"]).map(|o| !o.is_empty()).unwrap_or(false)
}

/// "owner/name" of the remote, for display.
pub fn remote_label(vault: &Path) -> Option<String> {
    let url = run(&dir_of(vault), &["remote", "get-url", "origin"]).ok()?;
    let tail = url.trim_end_matches(".git").rsplit("github.com").next()?.trim_start_matches([':', '/']);
    Some(tail.to_string())
}

/// Brings remote changes in. A vault edited on two machines merges line by
/// line; a real conflict is reported and left for the person to resolve.
pub fn pull(vault: &Path) -> Result<(), String> {
    let dir = dir_of(vault);
    // An empty remote (first use) has nothing to pull.
    if run(&dir, &["ls-remote", "--heads", "origin"])?.is_empty() {
        return Ok(());
    }
    match run(&dir, &["pull", "--rebase", "--autostash", "--quiet"]) {
        Ok(_) => Ok(()),
        Err(e) => {
            let _ = run(&dir, &["rebase", "--abort"]);
            Err(e)
        }
    }
}

/// Commits the vault files if any changed. Returns whether a commit was made.
pub fn commit(vault: &Path, message: &str) -> Result<bool, String> {
    let dir = dir_of(vault);
    // Every vault in the folder travels together.
    // Git refuses a pattern that matches nothing: name only the kinds present.
    let present: Vec<String> = std::fs::read_dir(&dir)
        .map(|entries| entries.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect())
        .unwrap_or_default();
    let specs: Vec<String> = SUFFIXES
        .iter()
        .filter(|suffix| present.iter().any(|name| name.ends_with(*suffix)))
        .map(|suffix| format!(":(glob)*{suffix}"))
        .collect();
    if specs.is_empty() {
        return Ok(false);
    }
    let with = |head: &[&str]| -> Vec<String> { head.iter().map(|s| s.to_string()).chain(specs.iter().cloned()).collect() };
    let call = |head: &[&str]| -> Result<String, String> {
        let args = with(head);
        run(&dir, &args.iter().map(String::as_str).collect::<Vec<_>>())
    };
    call(&["add", "--"])?;
    if call(&["status", "--porcelain", "--"])?.is_empty() {
        return Ok(false);
    }
    call(&["commit", "--quiet", "-m", message, "--"])?;
    Ok(true)
}

pub fn push(vault: &Path) -> Result<(), String> {
    let dir = dir_of(vault);
    if run(&dir, &["rev-parse", "--verify", "--quiet", "HEAD"]).is_err() {
        return Ok(()); // nothing committed yet
    }
    let branch = run(&dir, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    run(&dir, &["push", "--quiet", "-u", "origin", &branch]).map(|_| ())
}

/// Commit (if needed), pull, push.
pub fn sync(vault: &Path, message: &str) -> Result<(), String> {
    commit(vault, message)?;
    pull(vault)?;
    push(vault)
}

// ---- connecting a GitHub repository ---------------------------------------

/// Accepts `owner/name`, `https://github.com/owner/name(.git)` or the SSH form.
pub fn parse_repo(input: &str) -> Option<(String, String)> {
    let s = input.trim().trim_end_matches('/').trim_end_matches(".git");
    let s = s.rsplit("github.com").next()?.trim_start_matches([':', '/']);
    let (owner, name) = s.split_once('/')?;
    let ok = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    (ok(owner) && ok(name)).then(|| (owner.to_string(), name.to_string()))
}

/// A repository that answers without credentials is public: entry names,
/// usernames and URLs would be readable by anyone.
pub fn is_public(owner: &str, name: &str) -> Result<bool, String> {
    let mut command = base();
    command
        .args(["-c", "credential.helper=", "ls-remote"])
        .arg(format!("https://github.com/{owner}/{name}.git"));
    match command.output() {
        Ok(output) => Ok(output.status.success()),
        Err(_) => Err("git_missing".into()),
    }
}

fn credential(action: &str, owner: &str, token: &str) -> Result<(), String> {
    let mut command = base();
    command.args(["credential", action]).stdin(Stdio::piped()).stdout(Stdio::null());
    let mut child = command.spawn().map_err(|_| "git_missing".to_string())?;
    let request = format!("protocol=https\nhost=github.com\nusername={owner}\npassword={token}\n\n");
    child.stdin.take().expect("piped").write_all(request.as_bytes()).map_err(|e| e.to_string())?;
    child.wait().map_err(|e| e.to_string())?;
    Ok(())
}

/// Clones `owner/name` into `dest`. A non-empty `token` is stored in Git's
/// credential helper under the user name `owner`. Returns the vault path
/// inside the clone.
pub fn connect(owner: &str, name: &str, token: &str, dest: &Path) -> Result<PathBuf, String> {
    if is_public(owner, name)? {
        return Err("public".into());
    }
    // With no token, Git uses whatever credential the machine already has.
    if !token.is_empty() {
        credential("approve", owner, token)?;
    }
    // The user name in the URL keeps this credential apart from any other
    // GitHub account already used on the machine.
    let url = format!("https://{owner}@github.com/{owner}/{name}.git");
    let mut command = base();
    command.args(["clone", "--quiet", &url]).arg(dest);
    if finish(command).is_err() {
        if !token.is_empty() {
            let _ = credential("reject", owner, token);
        }
        return Err("auth".into());
    }
    // Commits are signed with a neutral identity, not the machine's default.
    // The vault is written with LF; keep Git from rewriting line endings.
    run(dest, &["config", "core.autocrlf", "false"])?;
    run(dest, &["config", "user.name", owner])?;
    run(dest, &["config", "user.email", &format!("{owner}@users.noreply.github.com")])?;
    if run(dest, &["rev-parse", "--verify", "--quiet", "HEAD"]).is_err() {
        run(dest, &["checkout", "--quiet", "-B", "main"])?;
    }
    Ok(vault_in(dest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_forms() {
        let want = Some(("ana".to_string(), "vault".to_string()));
        assert_eq!(parse_repo("ana/vault"), want);
        assert_eq!(parse_repo(" https://github.com/ana/vault.git "), want);
        assert_eq!(parse_repo("https://github.com/ana/vault/"), want);
        assert_eq!(parse_repo("git@github.com:ana/vault.git"), want);
        assert_eq!(parse_repo("vault"), None);
        assert_eq!(parse_repo("ana/va ult"), None);
    }

    #[test]
    fn commit_and_push_to_a_local_remote() {
        let tmp = tempfile::tempdir().unwrap();
        let remote = tmp.path().join("remote.git");
        let work = tmp.path().join("work");
        let other = tmp.path().join("other");
        let git = |dir: &Path, args: &[&str]| run(dir, args).unwrap();
        git(tmp.path(), &["init", "--quiet", "--bare", "-b", "main", remote.to_str().unwrap()]);
        for dir in [&work, &other] {
            git(tmp.path(), &["clone", "--quiet", remote.to_str().unwrap(), dir.to_str().unwrap()]);
            git(dir, &["config", "core.autocrlf", "false"]);
            git(dir, &["config", "user.name", "t"]);
            git(dir, &["config", "user.email", "t@example.com"]);
            git(dir, &["checkout", "--quiet", "-B", "main"]);
        }
        let vault = work.join(VAULT_FILE);
        assert!(enabled(&vault));
        std::fs::write(&vault, "A=1\n").unwrap();
        sync(&vault, "add A").unwrap();
        assert!(!commit(&vault, "nothing").unwrap());

        // A second machine picks it up, adds a line, and the first one merges.
        let vault2 = other.join(VAULT_FILE);
        pull(&vault2).unwrap();
        assert_eq!(std::fs::read_to_string(&vault2).unwrap(), "A=1\n");
        std::fs::write(&vault2, "A=1\n\n\n\nB=2\n").unwrap();
        sync(&vault2, "add B").unwrap();
        std::fs::write(&vault, "Z=0\n\n\n\nA=1\n").unwrap();
        sync(&vault, "add Z").unwrap();
        let merged = std::fs::read_to_string(&vault).unwrap();
        assert!(merged.contains("Z=0") && merged.contains("B=2"), "{merged}");
    }

    #[test]
    fn a_folder_holding_the_first_file_name_keeps_syncing_it() {
        let tmp = tempfile::tempdir().unwrap();
        let remote = tmp.path().join("remote.git");
        let work = tmp.path().join("work");
        let git = |dir: &Path, args: &[&str]| run(dir, args).unwrap();
        git(tmp.path(), &["init", "--quiet", "--bare", "-b", "main", remote.to_str().unwrap()]);
        git(tmp.path(), &["clone", "--quiet", remote.to_str().unwrap(), work.to_str().unwrap()]);
        for (key, value) in [("core.autocrlf", "false"), ("user.name", "t"), ("user.email", "t@example.com")] {
            git(&work, &["config", key, value]);
        }
        git(&work, &["checkout", "--quiet", "-B", "main"]);
        assert_eq!(vault_in(&work), work.join(VAULT_FILE));
        let old = work.join(LEGACY_VAULT_FILE);
        std::fs::write(&old, "A=1
").unwrap();
        std::fs::write(work.join("notes.env"), "NOT_A_VAULT=1
").unwrap();
        assert_eq!(vault_in(&work), old);
        assert!(is_vault_name("vault.lpw.env") && is_vault_name("work.fox.env") && !is_vault_name("notes.env"));
        sync(&old, "add A").unwrap();
        std::fs::write(&old, "A=2
").unwrap();
        assert!(commit(&old, "change A").unwrap());
        assert!(!commit(&old, "nothing").unwrap());
        let tracked = git(&work, &["ls-files"]);
        assert_eq!(tracked.trim(), LEGACY_VAULT_FILE);
    }
}
