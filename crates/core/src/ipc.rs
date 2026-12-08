//! Messages between the `fox` command and the running app.
//!
//! The app holds the unlocked key in memory and listens on a local pipe
//! (Windows named pipe, remote clients rejected) or a 0600 Unix socket.
//! One JSON request per connection, one JSON response.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Status,
    /// Clear values for a child process. `names: None` = every sealed entry.
    Resolve { names: Option<Vec<String>>, command: String },
    /// Ask the person at the screen to type a value for `name`.
    Ask { name: String, title: String, group: String, user: String, url: String },
    /// Length and age of a value, without the value.
    Check { name: String },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Response {
    Status { unlocked: bool, agent_access: bool, vault: String },
    Values { env: BTreeMap<String, String> },
    Checked { length: usize, updated: String },
    Asked,
    /// `code`: locked | agent_off | not_found | error
    Refused { code: String, message: String },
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
        let base = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
        format!("{base}/foxlocker-{user}.sock")
    }
}
