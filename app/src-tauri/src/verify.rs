//! Trying a login where it belongs, once, to learn whether the stored
//! username and password are still right.
//!
//! This is the one place where the app talks to a site on its own. It does
//! so only when the person asks, only to the site written in the entry, over
//! TLS, never following a redirect, and only for services whose way of
//! logging in is known here. Anything else is answered `unsupported`, not
//! guessed: a wrong "this password is bad" is worse than no answer.

use std::time::Duration;

use base64::Engine;
use foxlocker_core::Zeroizing;
use serde::Serialize;
use tauri::{AppHandle, State};

use crate::{github, lock, Shared};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The site accepted the username and password.
    Ok,
    /// The password was accepted and the site asked for a second factor.
    SecondFactor,
    /// The site refused them.
    Wrong,
    /// No known way to try a login on this site.
    Unsupported,
    /// The site did not answer, or answered something that settles nothing.
    Unreachable,
    /// The entry has no site, or one that is not https.
    NoSite,
}

impl Outcome {
    pub fn code(self) -> &'static str {
        match self {
            Outcome::Ok => "ok",
            Outcome::SecondFactor => "second_factor",
            Outcome::Wrong => "wrong",
            Outcome::Unsupported => "unsupported",
            Outcome::Unreachable => "unreachable",
            Outcome::NoSite => "no_site",
        }
    }

    /// What is written in the entry, if the try settled anything.
    fn mark(self) -> Option<&'static str> {
        match self {
            Outcome::Ok => Some("ok"),
            Outcome::SecondFactor => Some("2fa"),
            Outcome::Wrong => Some("bad"),
            _ => None,
        }
    }
}

/// `https://host[:port]` of an entry's site. Plain http is taken only for this computer itself.
pub fn origin(url: &str) -> Option<String> {
    let url = url.trim();
    let (scheme, rest) = url.split_once("://").unwrap_or(("https", url));
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if host.is_empty() || host.contains('@') || host.contains(char::is_whitespace) {
        return None;
    }
    let name = host.split(':').next().unwrap_or_default();
    let local = name == "localhost" || name == "127.0.0.1";
    match scheme.to_ascii_lowercase().as_str() {
        "https" => Some(format!("https://{host}")),
        "http" if local => Some(format!("http://{host}")),
        _ => None,
    }
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        // A redirect could carry the password to another host.
        .redirects(0)
        .timeout(Duration::from_secs(15))
        .user_agent(concat!("FoxLocker/", env!("CARGO_PKG_VERSION")))
        .build()
}

/// Status and body of an answer, whatever the status. `None`: no answer.
fn answer(result: Result<ureq::Response, ureq::Error>) -> Option<(u16, ureq::Response)> {
    match result {
        Ok(response) => Some((response.status(), response)),
        Err(ureq::Error::Status(code, response)) => Some((code, response)),
        Err(ureq::Error::Transport(_)) => None,
    }
}

/// n8n: its settings say so without a login, and it has one address to log in.
fn try_n8n(origin: &str, user: &str, password: &str) -> Option<Outcome> {
    let (status, settings) = answer(agent().get(&format!("{origin}/rest/settings")).call())?;
    let settings: serde_json::Value = if status == 200 { settings.into_json().ok()? } else { return None };
    settings.get("data")?.get("userManagement")?.get("authenticationMethod")?;
    let body = serde_json::json!({ "emailOrLdapLoginId": user, "email": user, "password": password });
    let Some((status, response)) = answer(agent().post(&format!("{origin}/rest/login")).send_json(body)) else {
        return Some(Outcome::Unreachable);
    };
    Some(match status {
        200 => Outcome::Ok,
        401 => {
            // 998: the password was right and a code from the second factor is missing.
            let code = response.into_json::<serde_json::Value>().ok().and_then(|b| b.get("code").and_then(|c| c.as_i64()));
            if code == Some(998) { Outcome::SecondFactor } else { Outcome::Wrong }
        }
        _ => Outcome::Unreachable,
    })
}

/// A site behind HTTP Basic authentication: the protocol itself says whether the pair is right.
fn try_basic(url: &str, user: &str, password: &str) -> Option<Outcome> {
    let (status, response) = answer(agent().get(url).call())?;
    let asks_basic = response.header("www-authenticate").is_some_and(|h| h.trim_start().to_ascii_lowercase().starts_with("basic"));
    if status != 401 || !asks_basic {
        return None;
    }
    let pair = Zeroizing::new(format!("{user}:{password}"));
    // With padding, as the protocol asks.
    let header = Zeroizing::new(format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(pair.as_bytes())));
    Some(match answer(agent().get(url).set("Authorization", &header).call()) {
        Some((401, _)) => Outcome::Wrong,
        Some((status, _)) if status < 400 => Outcome::Ok,
        _ => Outcome::Unreachable,
    })
}

/// One try, on the site of the entry.
pub fn verify(url: &str, user: &str, password: &str) -> Outcome {
    let Some(origin) = origin(url) else { return Outcome::NoSite };
    if let Some(outcome) = try_n8n(&origin, user, password) {
        return outcome;
    }
    // The page the entry points at, but never on another host or scheme than the one checked above.
    let page = if url.trim().starts_with(&origin) { url.trim().to_string() } else { origin.clone() };
    if let Some(outcome) = try_basic(&page, user, password) {
        return outcome;
    }
    // Did the site answer at all?
    match answer(agent().get(&origin).call()) {
        Some(_) => Outcome::Unsupported,
        None => Outcome::Unreachable,
    }
}

/// Writes the result in the entry. `result`: ok | 2fa | bad, or empty to clear it.
pub fn mark(shared: &Shared, app: &AppHandle, name: &str, result: &str) -> Result<(), String> {
    if !matches!(result, "ok" | "2fa" | "bad" | "") {
        return Err("bad_mark".into());
    }
    let mut inner = lock(shared);
    inner.reload()?;
    inner.unlocked()?;
    inner.editable()?;
    let item = inner.vault.as_mut().unwrap().get_mut(name).map_err(|e| e.to_string())?;
    item.checked = if result.is_empty() { String::new() } else { format!("{result} {}", foxlocker_core::now()) };
    inner.save()?;
    drop(inner);
    github::after_change(app, shared, format!("check {name}"));
    Ok(())
}

/// Tries the login of an entry and writes what was learned. The password leaves the vault only towards the entry's own site.
pub async fn run(shared: &Shared, app: &AppHandle, name: &str) -> Result<Outcome, String> {
    let (url, user, password) = {
        let mut inner = lock(shared);
        inner.reload()?;
        inner.editable()?;
        let (vault, key) = inner.unlocked()?;
        let item = vault.get(name).map_err(|e| e.to_string())?;
        if !item.is_sealed() || !item.kind.is_empty() {
            return Err("not_a_login".into());
        }
        (item.url.clone(), item.user.clone(), vault.open(key, name).map_err(|e| e.to_string())?)
    };
    let outcome = tauri::async_runtime::spawn_blocking(move || verify(&url, &user, &password)).await.map_err(|e| e.to_string())?;
    if let Some(result) = outcome.mark() {
        mark(shared, app, name, result)?;
    }
    Ok(outcome)
}

#[tauri::command]
pub async fn verify_item(app: AppHandle, state: State<'_, Shared>, name: String) -> Result<Outcome, String> {
    run(state.inner(), &app, &name).await
}

#[tauri::command]
pub fn mark_checked(app: AppHandle, state: State<Shared>, name: String, result: String) -> Result<(), String> {
    mark(state.inner(), &app, &name, &result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_site_of_the_entry_and_only_over_tls() {
        assert_eq!(origin("https://flow.example.com/signin?next=1").as_deref(), Some("https://flow.example.com"));
        assert_eq!(origin("flow.example.com:8443/x").as_deref(), Some("https://flow.example.com:8443"));
        assert_eq!(origin("http://localhost:5678/").as_deref(), Some("http://localhost:5678"));
        assert_eq!(origin("http://flow.example.com"), None);
        assert_eq!(origin("https://user@evil.example.com"), None);
        assert_eq!(origin("android://hash@com.example.app/"), None);
        assert_eq!(origin(""), None);
    }
}
