//! FoxLocker vault: a dotenv-shaped text file where names stay readable and
//! values are sealed with age (post-quantum hybrid: ML-KEM-768 + X25519). The private key lives in the file
//! header, wrapped with the owner's passphrase (age scrypt).
//!
//! Sealing needs only the public key, so tools can add or rotate secrets
//! while the vault is locked. Opening a value needs the passphrase.
//!
//! A vault is either portable (the wrapped key travels in the file header)
//! or bound to devices: the file carries no key at all, each device keeps
//! its own wrapped copy, and a new device is set up with the recovery words.

pub mod config;
pub mod import;
pub mod ipc;
pub mod lock;
pub mod seal;
pub mod sync;

use std::fmt::Write as _;
use std::path::Path;
use std::str::FromStr;

use age::secrecy::{ExposeSecret, SecretString};
use base64::engine::general_purpose::STANDARD_NO_PAD as B64;
use base64::Engine;
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};
/// Wraps a secret so its memory is overwritten when it is dropped. Used for
/// everything this program can wipe: passphrases, opened values, notes.
pub use zeroize::{Zeroize, Zeroizing};

pub const FORMAT_VERSION: &str = "1";
/// log2 of the scrypt cost that wraps the key. Left alone, age measures the
/// machine on every wrap and aims at "about a second"; the measurement is
/// noisy, and the same computer has produced keys that take five seconds to
/// open. This cost opens in about a second on a current laptop.
pub const WORK_FACTOR: u8 = 18;
const SEALED_PREFIX: &str = "sealed:";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("wrong passphrase")]
    WrongPassphrase,
    #[error("this device has no key for the vault yet: set it up with the recovery words")]
    NewDevice,
    #[error("not a FoxLocker vault: {0}")]
    Format(String),
    #[error("invalid name `{0}`: use A-Z, 0-9 and _ (not starting with a digit)")]
    InvalidName(String),
    #[error("`{0}` already exists")]
    Duplicate(String),
    #[error("`{0}` not found")]
    NotFound(String),
    #[error("sealed value for `{0}` is damaged or was moved from another entry")]
    Tampered(String),
    #[error("crypto: {0}")]
    Crypto(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// The unlocked private key. Never serialized, never logged.
pub struct Key(age::pq::Identity);

impl Key {
    /// A second copy of the key, for work that runs beside the unlocked vault.
    pub fn twin(&self) -> Result<Key> {
        age::pq::Identity::from_str(self.0.to_string().expose_secret())
            .map(Key)
            .map_err(|e| Error::Crypto(e.to_string()))
    }

    /// The raw age identity (`AGE-SECRET-KEY-PQ-1...`).
    pub fn recovery_string(&self) -> String {
        self.0.to_string().expose_secret().to_string()
    }

    /// The same 256-bit key as 24 words from the BIP-39 list of `lang`
    /// ("pt" or "en"): easier to write down, with a built-in checksum.
    pub fn recovery_words(&self, lang: &str) -> Result<String> {
        let bytes = identity_bytes(&self.0)?;
        let words = bip39::Mnemonic::from_entropy_in(word_language(lang), &bytes)
            .map_err(|e| Error::Crypto(e.to_string()))?;
        Ok(words.to_string())
    }
}

const IDENTITY_HRP: &str = "AGE-SECRET-KEY-PQ-";

fn word_language(lang: &str) -> bip39::Language {
    if lang == "pt" {
        bip39::Language::Portuguese
    } else {
        bip39::Language::English
    }
}

fn identity_bytes(identity: &age::pq::Identity) -> Result<Zeroizing<Vec<u8>>> {
    age_core::primitives::bech32_decode(
        identity.to_string().expose_secret(),
        |_| Error::Crypto("identity encoding".into()),
        |_| Ok(()),
        |_, bytes| Ok(Zeroizing::new(bytes.collect::<Vec<u8>>())),
    )
}

fn identity_from_bytes(bytes: &[u8]) -> Result<age::pq::Identity> {
    let hrp = bech32::Hrp::parse_unchecked(IDENTITY_HRP);
    let text = Zeroizing::new(age_core::primitives::bech32_encode(hrp, bytes).to_uppercase());
    age::pq::Identity::from_str(&text).map_err(|e| Error::Crypto(e.to_string()))
}

/// Accepts the 24 recovery words (any supported language) or the raw identity.
fn identity_from_recovery(recovery: &str) -> Result<age::pq::Identity> {
    let text = recovery.trim();
    if text.to_ascii_uppercase().starts_with("AGE-SECRET-KEY") {
        return age::pq::Identity::from_str(text).map_err(|_| Error::WrongPassphrase);
    }
    let words = Zeroizing::new(text.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" "));
    let mnemonic = bip39::Mnemonic::parse_normalized(&words).map_err(|_| Error::WrongPassphrase)?;
    identity_from_bytes(&Zeroizing::new(mnemonic.to_entropy()))
}

/// Six random words: about 66 bits, on top of a slow key derivation.
pub fn suggest_passphrase(lang: &str) -> String {
    let list = word_language(lang).word_list();
    let mut rng = rand::rngs::OsRng;
    (0..6).map(|_| list[rng.gen_range(0..list.len())]).collect::<Vec<_>>().join(" ")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Base64 of an age ciphertext.
    Sealed(String),
    /// Not a secret (URLs, hosts, ids): stored as written.
    Plain(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Environment-variable style identifier. Readable by design.
    pub name: String,
    pub group: String,
    pub title: String,
    pub user: String,
    pub url: String,
    pub note: String,
    /// "" (login), "token" or "note". Decides which fields the app shows.
    pub kind: String,
    /// Optional expiry date of a token, `YYYY-MM-DD`.
    pub expires: String,
    pub updated: String,
    /// Whether the login was tried and when: `ok <date>`, `2fa <date>` (the
    /// password was accepted and a second factor asked) or `bad <date>`.
    /// Empty: never checked, or the value changed since.
    pub checked: String,
    /// Free comments kept above the entry.
    pub comments: Vec<String>,
    pub value: Value,
    /// Proof that the entry is as its owner left it (see `seal`). Empty for
    /// an entry added while the vault was locked.
    pub seal: String,
}

impl Item {
    pub fn is_sealed(&self) -> bool {
        matches!(self.value, Value::Sealed(_))
    }
}

/// What can be known about an entry without the passphrase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemInfo {
    pub name: String,
    pub group: String,
    pub title: String,
    pub user: String,
    pub url: String,
    pub note: String,
    pub kind: String,
    pub expires: String,
    pub updated: String,
    #[serde(default)]
    pub checked: String,
    pub sealed: bool,
}

impl From<&Item> for ItemInfo {
    fn from(i: &Item) -> Self {
        ItemInfo {
            name: i.name.clone(),
            group: i.group.clone(),
            title: i.title.clone(),
            user: i.user.clone(),
            url: i.url.clone(),
            note: i.note.clone(),
            kind: i.kind.clone(),
            expires: i.expires.clone(),
            updated: i.updated.clone(),
            checked: i.checked.clone(),
            sealed: i.is_sealed(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Vault {
    pub recipient: String,
    identity_wrapped: String,
    /// Whether the wrapped key is written into the file (portable vault).
    pub embed_key: bool,
    /// Display name, for people who keep several vaults side by side.
    pub name: String,
    /// Folders declared by the owner; they exist even while empty.
    /// An entry's folder is its `group`.
    pub folders: Vec<String>,
    pub items: Vec<Item>,
    /// Grows with every sealed save; lets a device notice an older copy.
    pub seal_version: u64,
    /// Seal of the list of sealed entries (see `seal`). Empty before the first.
    pub seal_mac: String,
}

#[derive(Serialize, Deserialize)]
struct Payload {
    /// Entry name, bound into the ciphertext so a sealed value cannot be
    /// moved under another name without detection.
    n: String,
    v: String,
    /// The entry's note. Sealed with the value, never written in clear.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    x: String,
}

/// The clear value and note do not outlive the payload.
impl Drop for Payload {
    fn drop(&mut self) {
        self.v.zeroize();
        self.x.zeroize();
    }
}

pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_uppercase() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Turns a human title into a valid entry name: "Gmail — Support" -> GMAIL_SUPPORT.
pub fn name_from_title(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'E',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
            'ç' | 'Ç' => 'C',
            'ñ' | 'Ñ' => 'N',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_uppercase());
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    let out = out.trim_end_matches('_').to_string();
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("_{out}")
    } else {
        out
    }
}

pub fn now() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn passphrase(p: &str) -> SecretString {
    SecretString::from(p.to_owned())
}

fn wrap_identity(identity: &age::pq::Identity, pass: &str) -> Result<String> {
    wrap_identity_at(identity, pass, WORK_FACTOR)
}

fn wrap_identity_at(identity: &age::pq::Identity, pass: &str, cost: u8) -> Result<String> {
    let mut recipient = age::scrypt::Recipient::new(passphrase(pass));
    recipient.set_work_factor(cost);
    let bytes = age::encrypt(&recipient, identity.to_string().expose_secret().as_bytes())
        .map_err(|e| Error::Crypto(e.to_string()))?;
    Ok(B64.encode(bytes))
}

impl Vault {
    /// A new, empty vault protected by `pass`.
    pub fn create(pass: &str) -> Result<(Vault, Key)> {
        let identity = age::pq::Identity::generate();
        let vault = Vault {
            recipient: identity.to_public().to_string(),
            identity_wrapped: wrap_identity(&identity, pass)?,
            embed_key: true,
            name: String::new(),
            folders: Vec::new(),
            items: Vec::new(),
            seal_version: 0,
            seal_mac: String::new(),
        };
        Ok((vault, Key(identity)))
    }

    /// From now on the file carries no key; this device keeps its own copy.
    pub fn bind_to_device(&mut self) {
        self.embed_key = false;
    }

    /// False on a device that has not been set up for this vault yet.
    pub fn has_key(&self) -> bool {
        !self.identity_wrapped.is_empty()
    }

    pub fn unlock(&self, pass: &str) -> Result<Key> {
        if !self.has_key() {
            return Err(Error::NewDevice);
        }
        let bytes = B64
            .decode(&self.identity_wrapped)
            .map_err(|e| Error::Format(format!("identity: {e}")))?;
        let mut identity = age::scrypt::Identity::new(passphrase(pass));
        // Vaults may be opened on slower machines than the one that made them.
        identity.set_max_work_factor(22);
        let plain = Zeroizing::new(age::decrypt(&identity, &bytes).map_err(|_| Error::WrongPassphrase)?);
        let text = std::str::from_utf8(&plain).map_err(|_| Error::WrongPassphrase)?;
        let identity = age::pq::Identity::from_str(text.trim())
            .map_err(|e| Error::Crypto(e.to_string()))?;
        if identity.to_public().to_string() != self.recipient {
            return Err(Error::Format(
                "the public key in the header does not match the private key".into(),
            ));
        }
        Ok(Key(identity))
    }

    /// Restores access with the recovery key and sets a new passphrase.
    pub fn recover(&mut self, recovery: &str, new_pass: &str) -> Result<Key> {
        let identity = identity_from_recovery(recovery)?;
        if identity.to_public().to_string() != self.recipient {
            return Err(Error::WrongPassphrase);
        }
        self.identity_wrapped = wrap_identity(&identity, new_pass)?;
        Ok(Key(identity))
    }

    /// An empty vault that opens with the same passphrase and recovery words.
    pub fn sibling(&self, name: &str) -> Vault {
        Vault {
            recipient: self.recipient.clone(),
            identity_wrapped: self.identity_wrapped.clone(),
            embed_key: self.embed_key,
            name: name.trim().to_string(),
            folders: Vec::new(),
            items: Vec::new(),
            seal_version: 0,
            seal_mac: String::new(),
        }
    }

    /// Takes the wrapped key of `other`, after its passphrase changed.
    pub fn adopt_header(&mut self, other: &Vault) {
        self.recipient = other.recipient.clone();
        self.identity_wrapped = other.identity_wrapped.clone();
    }

    /// log2 of the scrypt cost this computer's copy of the key was wrapped with.
    pub fn work_factor(&self) -> Option<u8> {
        let bytes = B64.decode(&self.identity_wrapped).ok()?;
        let text = String::from_utf8_lossy(&bytes);
        let stanza = text.lines().find(|line| line.starts_with("-> scrypt "))?;
        stanza.split_whitespace().nth(3)?.parse().ok()
    }

    /// The key wrapped again with the same passphrase at the standard cost.
    /// The new wrap is opened once here, so a wrap that does not open is
    /// never handed back.
    pub fn rewrapped(&self, key: &Key, pass: &str) -> Result<String> {
        self.rewrapped_at(key, pass, WORK_FACTOR)
    }

    /// Puts a wrap made by `rewrapped` in place, on disk and here, unless the
    /// key changed since `before` was read (a new passphrase, another vault).
    pub fn adopt_wrap(&mut self, before: &Vault, wrapped: String) -> std::io::Result<bool> {
        if self.recipient != before.recipient || self.identity_wrapped != before.identity_wrapped {
            return Ok(false);
        }
        config::save_device_key(&self.recipient, &wrapped)?;
        self.identity_wrapped = wrapped;
        Ok(true)
    }

    /// The same, at a chosen cost.
    pub fn rewrapped_at(&self, key: &Key, pass: &str, cost: u8) -> Result<String> {
        let wrapped = wrap_identity_at(&key.0, pass, cost)?;
        let mut probe = self.clone();
        probe.identity_wrapped = wrapped.clone();
        probe.unlock(pass)?;
        Ok(wrapped)
    }

    pub fn change_passphrase(&mut self, key: &Key, new_pass: &str) -> Result<()> {
        self.identity_wrapped = wrap_identity(&key.0, new_pass)?;
        Ok(())
    }

    /// Seals `value` for entry `name`. Works on a locked vault.
    pub fn seal(&self, name: &str, value: &str) -> Result<Value> {
        self.seal_with_note(name, value, "")
    }

    /// Seals a value together with the entry's note.
    pub fn seal_with_note(&self, name: &str, value: &str, note: &str) -> Result<Value> {
        let recipient = age::pq::Recipient::from_str(&self.recipient)
            .map_err(|e| Error::Format(format!("recipient: {e}")))?;
        let payload = Zeroizing::new(
            serde_json::to_vec(&Payload { n: name.to_string(), v: value.to_string(), x: note.to_string() })
                .expect("payload serializes"),
        );
        let bytes = age::encrypt(&recipient, &payload).map_err(|e| Error::Crypto(e.to_string()))?;
        Ok(Value::Sealed(B64.encode(bytes)))
    }

    fn payload(&self, key: &Key, name: &str, b64: &str) -> Result<Payload> {
        let tampered = || Error::Tampered(name.to_string());
        let bytes = B64.decode(b64).map_err(|_| tampered())?;
        let plain = Zeroizing::new(age::decrypt(&key.0, &bytes).map_err(|_| tampered())?);
        let payload: Payload = serde_json::from_slice(&plain).map_err(|_| tampered())?;
        if payload.n != name {
            return Err(tampered());
        }
        Ok(payload)
    }

    /// The clear value of an entry. Its memory is wiped when it is dropped.
    pub fn open(&self, key: &Key, name: &str) -> Result<Zeroizing<String>> {
        let item = self.get(name)?;
        match &item.value {
            Value::Plain(v) => Ok(Zeroizing::new(v.clone())),
            Value::Sealed(b64) => {
                let mut payload = self.payload(key, name, b64)?;
                Ok(Zeroizing::new(std::mem::take(&mut payload.v)))
            }
        }
    }

    /// The note of an entry. Older vaults kept it in clear beside the entry.
    pub fn open_note(&self, key: &Key, name: &str) -> Result<Zeroizing<String>> {
        let item = self.get(name)?;
        match &item.value {
            Value::Plain(_) => Ok(Zeroizing::new(item.note.clone())),
            Value::Sealed(b64) => {
                let mut payload = self.payload(key, name, b64)?;
                let sealed = std::mem::take(&mut payload.x);
                Ok(Zeroizing::new(if sealed.is_empty() { item.note.clone() } else { sealed }))
            }
        }
    }

    /// Moves notes that are still in clear into their sealed values.
    /// Returns how many entries changed.
    pub fn seal_clear_notes(&mut self, key: &Key) -> Result<usize> {
        let names: Vec<String> = self
            .items
            .iter()
            .filter(|i| i.is_sealed() && !i.note.is_empty())
            .map(|i| i.name.clone())
            .collect();
        for name in &names {
            let value = self.open(key, name)?;
            let note = self.get(name)?.note.clone();
            let sealed = self.seal_with_note(name, &value, &note)?;
            let item = self.get_mut(name)?;
            item.value = sealed;
            item.note.clear();
        }
        Ok(names.len())
    }

    pub fn get(&self, name: &str) -> Result<&Item> {
        self.items
            .iter()
            .find(|i| i.name == name)
            .ok_or_else(|| Error::NotFound(name.to_string()))
    }

    pub fn get_mut(&mut self, name: &str) -> Result<&mut Item> {
        self.items
            .iter_mut()
            .find(|i| i.name == name)
            .ok_or_else(|| Error::NotFound(name.to_string()))
    }

    pub fn add(&mut self, item: Item) -> Result<()> {
        if !valid_name(&item.name) {
            return Err(Error::InvalidName(item.name));
        }
        if self.items.iter().any(|i| i.name == item.name) {
            return Err(Error::Duplicate(item.name));
        }
        self.items.push(item);
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<Item> {
        let pos = self
            .items
            .iter()
            .position(|i| i.name == name)
            .ok_or_else(|| Error::NotFound(name.to_string()))?;
        Ok(self.items.remove(pos))
    }

    /// Declared folders plus those in use, sorted, without duplicates.
    pub fn all_folders(&self) -> Vec<String> {
        let mut all: Vec<String> = self.folders.clone();
        all.extend(self.items.iter().map(|i| i.group.clone()).filter(|g| !g.is_empty()));
        all.sort_by_key(|f| f.to_lowercase());
        all.dedup();
        all
    }

    pub fn add_folder(&mut self, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || self.all_folders().iter().any(|f| f == name) {
            return false;
        }
        self.folders.push(name.to_string());
        true
    }

    /// Renames a folder and moves its entries along.
    pub fn rename_folder(&mut self, from: &str, to: &str) {
        let to = to.trim();
        self.folders.retain(|f| f != from && f != to);
        if !to.is_empty() {
            self.folders.push(to.to_string());
        }
        for item in self.items.iter_mut().filter(|i| i.group == from) {
            item.group = to.to_string();
        }
    }

    /// Removes a folder. Its entries stay in the vault, without a folder.
    pub fn remove_folder(&mut self, name: &str) {
        self.rename_folder(name, "");
    }

    pub fn infos(&self) -> Vec<ItemInfo> {
        self.items.iter().map(ItemInfo::from).collect()
    }

    // ---- text format -----------------------------------------------------

    pub fn parse(text: &str) -> Result<Vault> {
        let mut version = None;
        let mut recipient = None;
        let mut identity = None;
        let mut vault_name = String::new();
        let mut folders: Vec<String> = Vec::new();
        let (mut seal_version, mut seal_mac) = (0u64, String::new());
        let mut items: Vec<Item> = Vec::new();
        let mut group = String::new();
        let mut pending = blank_item();

        for (n, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(rest) = line.strip_prefix("#!") {
                let (k, v) = rest.trim().split_once(' ').unwrap_or((rest.trim(), ""));
                match k {
                    // "localpassword" is what the app wrote under its first name.
                    "foxlocker" | "localpassword" => version = Some(v.trim().to_string()),
                    "recipient" => recipient = Some(v.trim().to_string()),
                    "identity" => identity = Some(v.trim().to_string()),
                    "name" => vault_name = v.trim().to_string(),
                    "folder" if !v.trim().is_empty() => folders.push(v.trim().to_string()),
                    "seal" => {
                        // A seal that cannot be read is no seal.
                        if let Some((version, mac)) = v.trim().split_once(' ') {
                            if let Ok(version) = version.parse() {
                                seal_version = version;
                                seal_mac = mac.trim().to_string();
                            }
                        }
                    }
                    _ => {}
                }
            } else if let Some(rest) = line.strip_prefix("##") {
                group = rest.trim().to_string();
            } else if let Some(rest) = line.strip_prefix("#:") {
                if let Some((k, v)) = rest.split_once('=') {
                    let v = unescape(v.trim());
                    match k.trim() {
                        "title" => pending.title = v,
                        "user" => pending.user = v,
                        "url" => pending.url = v,
                        "note" => pending.note = v,
                        "kind" => pending.kind = v,
                        "expires" => pending.expires = v,
                        "updated" => pending.updated = v,
                        "checked" => pending.checked = v,
                        "seal" => pending.seal = v,
                        _ => {}
                    }
                }
            } else if let Some(rest) = line.strip_prefix('#') {
                pending.comments.push(rest.trim().to_string());
            } else if let Some((name, value)) = line.split_once('=') {
                let name = name.trim().to_string();
                if !valid_name(&name) {
                    return Err(Error::Format(format!("line {}: invalid name `{name}`", n + 1)));
                }
                if items.iter().any(|i| i.name == name) {
                    return Err(Error::Format(format!("line {}: `{name}` appears twice", n + 1)));
                }
                let value = value.trim();
                let mut item = std::mem::replace(&mut pending, blank_item());
                item.value = match value.strip_prefix(SEALED_PREFIX) {
                    Some(b64) => Value::Sealed(b64.to_string()),
                    None => Value::Plain(unquote(value)),
                };
                item.name = name;
                item.group = group.clone();
                items.push(item);
            } else {
                return Err(Error::Format(format!("line {}: not understood", n + 1)));
            }
        }

        match version.as_deref() {
            Some(FORMAT_VERSION) => {}
            Some(v) => return Err(Error::Format(format!("unsupported version {v}"))),
            None => return Err(Error::Format("missing `#!foxlocker` header".into())),
        }
        Ok(Vault {
            recipient: recipient.ok_or_else(|| Error::Format("missing recipient".into()))?,
            embed_key: identity.is_some(),
            identity_wrapped: identity.unwrap_or_default(),
            name: vault_name,
            folders,
            items,
            seal_version,
            seal_mac,
        })
    }

    pub fn serialize(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "#!foxlocker {FORMAT_VERSION}");
        let _ = writeln!(out, "#!recipient {}", self.recipient);
        if self.embed_key && self.has_key() {
            let _ = writeln!(out, "#!identity {}", self.identity_wrapped);
        }
        if !self.name.is_empty() {
            let _ = writeln!(out, "#!name {}", self.name);
        }
        for folder in &self.folders {
            let _ = writeln!(out, "#!folder {folder}");
        }
        if !self.seal_mac.is_empty() {
            let _ = writeln!(out, "#!seal {} {}", self.seal_version, self.seal_mac);
        }

        // Groups keep the order of first appearance; ungrouped entries go first.
        let mut groups: Vec<&str> = vec![""];
        for i in &self.items {
            if !groups.contains(&i.group.as_str()) {
                groups.push(&i.group);
            }
        }
        for g in groups {
            let members: Vec<&Item> = self.items.iter().filter(|i| i.group == g).collect();
            if members.is_empty() {
                continue;
            }
            if !g.is_empty() {
                let _ = writeln!(out, "\n## {g}");
            }
            for i in members {
                out.push('\n');
                for c in &i.comments {
                    let _ = writeln!(out, "# {c}");
                }
                for (k, v) in [
                    ("kind", &i.kind),
                    ("title", &i.title),
                    ("user", &i.user),
                    ("url", &i.url),
                    ("note", &i.note),
                    ("expires", &i.expires),
                    ("updated", &i.updated),
                    ("checked", &i.checked),
                    ("seal", &i.seal),
                ] {
                    if !v.is_empty() {
                        let _ = writeln!(out, "#: {k} = {}", escape(v));
                    }
                }
                match &i.value {
                    Value::Sealed(b64) => {
                        let _ = writeln!(out, "{}={SEALED_PREFIX}{b64}", i.name);
                    }
                    Value::Plain(v) => {
                        let _ = writeln!(out, "{}={}", i.name, quote(v));
                    }
                }
            }
        }
        out
    }

    pub fn load(path: &Path) -> Result<Vault> {
        let mut vault = Vault::parse(&std::fs::read_to_string(path)?)?;
        // This device's own copy of the key wins, so one passphrase opens
        // every copy of the vault here, including files in the older format.
        if let Some(device) = config::load_device_key(&vault.recipient) {
            vault.identity_wrapped = device;
        }
        Ok(vault)
    }

    /// Writes through a temporary file so a crash or a sync client never
    /// sees a half-written vault. Whoever read the file to change it holds
    /// it (`lock::hold`) from before the read until after this.
    pub fn save(&self, path: &Path) -> Result<()> {
        let tmp = path.with_extension("fox-tmp");
        lock::write_whole(path, &tmp, self.serialize().as_bytes())?;
        if !self.embed_key && self.has_key() {
            config::save_device_key(&self.recipient, &self.identity_wrapped)?;
        }
        Ok(())
    }
}

pub fn blank_item() -> Item {
    Item {
        name: String::new(),
        group: String::new(),
        title: String::new(),
        user: String::new(),
        url: String::new(),
        note: String::new(),
        kind: String::new(),
        expires: String::new(),
        updated: String::new(),
        checked: String::new(),
        comments: Vec::new(),
        value: Value::Plain(String::new()),
        seal: String::new(),
    }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\r', "").replace('\n', "\\n")
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn quote(s: &str) -> String {
    format!("\"{}\"", escape(s).replace('"', "\\\""))
}

fn unquote(s: &str) -> String {
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        unescape(&s[1..s.len() - 1])
    } else {
        s.to_string()
    }
}

// ---- password generator --------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Recipe {
    pub length: usize,
    pub digits: bool,
    pub symbols: bool,
}

impl Default for Recipe {
    fn default() -> Self {
        Recipe { length: 24, digits: true, symbols: true }
    }
}

// Look-alikes (0/O, 1/l/I) are left out: these get read aloud and retyped.
const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz";
const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
const DIGITS: &[u8] = b"23456789";
const SYMBOLS: &[u8] = b"!@#$%&*-_=+?";

pub fn generate(recipe: Recipe) -> Zeroizing<String> {
    let mut rng = rand::rngs::OsRng;
    let mut classes: Vec<&[u8]> = vec![LOWER, UPPER];
    if recipe.digits {
        classes.push(DIGITS);
    }
    if recipe.symbols {
        classes.push(SYMBOLS);
    }
    let length = recipe.length.clamp(classes.len(), 128);
    let all: Vec<u8> = classes.concat();
    // One from each class, the rest from the whole alphabet, then shuffled.
    let mut out: Vec<u8> = classes.iter().map(|c| c[rng.gen_range(0..c.len())]).collect();
    while out.len() < length {
        out.push(all[rng.gen_range(0..all.len())]);
    }
    out.shuffle(&mut rng);
    Zeroizing::new(String::from_utf8(out).expect("ascii"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_vault_written_under_the_first_name_still_opens() {
        let (vault, _) = super::Vault::create("correct horse battery").unwrap();
        let text = vault.serialize();
        assert!(text.starts_with("#!foxlocker 1"));
        let old = text.replacen("#!foxlocker 1", "#!localpassword 1", 1);
        let opened = super::Vault::parse(&old).unwrap();
        assert_eq!(opened.recipient, vault.recipient);
        assert!(opened.serialize().starts_with("#!foxlocker 1"));
    }

    #[test]
    fn the_key_is_wrapped_at_the_fixed_cost_and_rewraps() {
        let (vault, key) = super::Vault::create("correct horse battery").unwrap();
        assert_eq!(vault.work_factor(), Some(super::WORK_FACTOR));
        let again = vault.rewrapped(&key, "correct horse battery").unwrap();
        assert_ne!(again, vault.identity_wrapped);
        let mut other = vault.clone();
        other.identity_wrapped = again;
        assert_eq!(other.work_factor(), Some(super::WORK_FACTOR));
        assert!(other.unlock("correct horse battery").is_ok());
        assert!(other.unlock("wrong").is_err());
        assert_eq!(key.twin().unwrap().recovery_string(), key.recovery_string());
    }

    use super::*;

    fn sample() -> (Vault, Key) {
        let (mut v, k) = Vault::create("correct horse battery staple").unwrap();
        let mut a = blank_item();
        a.name = "MAIL_PASSWORD".into();
        a.group = "Mail".into();
        a.title = "Mail — support".into();
        a.user = "support@example.com".into();
        a.url = "https://mail.example.com".into();
        a.note = "line one\nline two = with equals".into();
        a.updated = now();
        a.comments = vec!["shared mailbox".into()];
        a.value = v.seal("MAIL_PASSWORD", "s3cr3t \"quoted\" ção").unwrap();
        v.add(a).unwrap();
        let mut b = blank_item();
        b.name = "MAIL_HOST".into();
        b.group = "Mail".into();
        b.value = Value::Plain("smtp.example.com".into());
        v.add(b).unwrap();
        (v, k)
    }

    #[test]
    fn round_trip_text_and_values() {
        let (v, _) = sample();
        let text = v.serialize();
        let again = Vault::parse(&text).unwrap();
        assert_eq!(again.items, v.items);
        assert_eq!(again.serialize(), text);
        let key = again.unlock("correct horse battery staple").unwrap();
        assert_eq!(again.open(&key, "MAIL_PASSWORD").unwrap().as_str(), "s3cr3t \"quoted\" ção");
        assert_eq!(again.open(&key, "MAIL_HOST").unwrap().as_str(), "smtp.example.com");
    }

    #[test]
    fn the_file_never_contains_the_secret() {
        let (v, _) = sample();
        let text = v.serialize();
        assert!(!text.contains("s3cr3t"));
        assert!(!text.contains("AGE-SECRET-KEY"));
        assert!(text.contains("MAIL_PASSWORD=sealed:"));
    }

    #[test]
    fn wrong_passphrase_is_refused() {
        let (v, _) = sample();
        assert!(matches!(v.unlock("wrong"), Err(Error::WrongPassphrase)));
    }

    #[test]
    fn sealing_works_locked() {
        let (v, _) = sample();
        let mut locked = Vault::parse(&v.serialize()).unwrap();
        let mut item = blank_item();
        item.name = "NEW_TOKEN".into();
        item.value = locked.seal("NEW_TOKEN", "abc").unwrap();
        locked.add(item).unwrap();
        let key = locked.unlock("correct horse battery staple").unwrap();
        assert_eq!(locked.open(&key, "NEW_TOKEN").unwrap().as_str(), "abc");
    }

    #[test]
    fn a_value_moved_to_another_name_is_detected() {
        let (mut v, k) = sample();
        let stolen = v.get("MAIL_PASSWORD").unwrap().value.clone();
        let mut item = blank_item();
        item.name = "OTHER".into();
        item.value = stolen;
        v.add(item).unwrap();
        assert!(matches!(v.open(&k, "OTHER"), Err(Error::Tampered(_))));
    }

    #[test]
    fn passphrase_change_and_recovery() {
        let (mut v, k) = sample();
        let recovery = k.recovery_string();
        v.change_passphrase(&k, "a new long passphrase").unwrap();
        assert!(v.unlock("correct horse battery staple").is_err());
        assert!(v.unlock("a new long passphrase").is_ok());
        let k2 = v.recover(&recovery, "third passphrase here").unwrap();
        assert_eq!(v.open(&k2, "MAIL_PASSWORD").unwrap().as_str(), "s3cr3t \"quoted\" ção");
        assert!(v.unlock("third passphrase here").is_ok());
    }

    #[test]
    fn recovery_words_round_trip_in_both_languages() {
        let (mut v, k) = sample();
        for lang in ["en", "pt"] {
            let words = k.recovery_words(lang).unwrap();
            assert_eq!(words.split(' ').count(), 24, "{lang}");
            // Typed back in capitals with stray spaces, as people do.
            let typed = format!("  {}  ", words.to_uppercase().replace(' ', "   "));
            let k2 = v.recover(&typed, "a brand new passphrase").unwrap();
            assert_eq!(k2.recovery_string(), k.recovery_string());
        }
        assert_ne!(k.recovery_words("en").unwrap(), k.recovery_words("pt").unwrap());
        // One wrong word breaks the checksum; words of another vault are refused.
        let mut wrong: Vec<String> = k.recovery_words("en").unwrap().split(' ').map(String::from).collect();
        wrong[3] = if wrong[3] == "zoo" { "abandon".into() } else { "zoo".into() };
        assert!(v.recover(&wrong.join(" "), "x").is_err());
        let (_, other) = Vault::create("another vault entirely").unwrap();
        assert!(v.recover(&other.recovery_words("en").unwrap(), "x").is_err());
    }

    #[test]
    fn suggested_passphrases_are_six_words_and_differ() {
        let a = suggest_passphrase("pt");
        let b = suggest_passphrase("pt");
        assert_eq!(a.split(' ').count(), 6);
        assert_ne!(a, b);
        assert!(a.is_ascii());
    }

    #[test]
    fn kinds_and_multiline_notes_round_trip() {
        let (mut v, k) = sample();
        let mut note = blank_item();
        note.name = "DIARY".into();
        note.kind = "note".into();
        note.title = "Diary".into();
        let text = "first line\n\nthird line with = and # signs\n";
        note.value = v.seal("DIARY", text).unwrap();
        v.add(note).unwrap();
        let mut token = blank_item();
        token.name = "API_TOKEN".into();
        token.kind = "token".into();
        token.expires = "2027-01-31".into();
        token.value = v.seal("API_TOKEN", "tok_123").unwrap();
        v.add(token).unwrap();

        let file = v.serialize();
        assert!(!file.contains("third line"));
        let again = Vault::parse(&file).unwrap();
        // Ungrouped entries are written first, so only the set is compared.
        assert_eq!(again.items.len(), v.items.len());
        assert_eq!(again.serialize(), file);
        assert_eq!(again.get("DIARY").unwrap().kind, "note");
        assert_eq!(again.get("API_TOKEN").unwrap().expires, "2027-01-31");
        assert_eq!(again.open(&k, "DIARY").unwrap().as_str(), text);
    }

    #[test]
    fn sibling_vaults_share_the_key() {
        let (v, k) = sample();
        let mut diary = v.sibling("Secret diary");
        assert!(diary.items.is_empty());
        let mut page = blank_item();
        page.name = "DAY_ONE".into();
        page.kind = "note".into();
        page.value = diary.seal("DAY_ONE", "dear diary").unwrap();
        diary.add(page).unwrap();
        let again = Vault::parse(&diary.serialize()).unwrap();
        assert_eq!(again.name, "Secret diary");
        // One unlock, one key, both vaults.
        assert_eq!(again.open(&k, "DAY_ONE").unwrap().as_str(), "dear diary");
        assert!(again.unlock("correct horse battery staple").is_ok());
        // The main vault does not contain the diary's entries.
        assert!(v.get("DAY_ONE").is_err());
    }

    #[test]
    fn folders_exist_empty_and_carry_their_entries() {
        let (mut v, _) = sample();
        assert!(v.add_folder("Secret diary"));
        assert!(!v.add_folder("Secret diary"));
        assert!(!v.add_folder("Mail")); // already in use
        let again = Vault::parse(&v.serialize()).unwrap();
        assert_eq!(again.all_folders(), vec!["Mail".to_string(), "Secret diary".to_string()]);

        v.rename_folder("Mail", "E-mail");
        assert!(v.items.iter().all(|i| i.group == "E-mail"));
        assert_eq!(v.all_folders(), vec!["E-mail".to_string(), "Secret diary".to_string()]);
        v.remove_folder("E-mail");
        assert_eq!(v.items.len(), 2);
        assert!(v.items.iter().all(|i| i.group.is_empty()));
        assert_eq!(Vault::parse(&v.serialize()).unwrap().all_folders(), vec!["Secret diary".to_string()]);
    }

    #[test]
    fn a_device_bound_file_cannot_be_opened_with_the_passphrase_alone() {
        let (mut v, k) = sample();
        let words = k.recovery_words("en").unwrap();
        v.bind_to_device();
        let file = v.serialize();
        assert!(!file.contains("#!identity"));
        assert!(file.contains("#!recipient"));

        // What a new computer (or a thief with the repository) gets.
        let mut elsewhere = Vault::parse(&file).unwrap();
        assert!(!elsewhere.has_key());
        assert!(matches!(elsewhere.unlock("correct horse battery staple"), Err(Error::NewDevice)));
        // Sealing still works there: it needs only the public key.
        assert!(elsewhere.seal("NEW", "x").is_ok());

        // The recovery words set the device up, with its own passphrase.
        let k2 = elsewhere.recover(&words, "passphrase of the new device").unwrap();
        assert_eq!(elsewhere.open(&k2, "MAIL_PASSWORD").unwrap().as_str(), "s3cr3t \"quoted\" ção");
        assert!(elsewhere.unlock("passphrase of the new device").is_ok());
        assert!(!elsewhere.serialize().contains("#!identity"));
    }

    #[test]
    fn notes_are_sealed_with_the_value() {
        let (mut v, k) = sample();
        // The sample keeps a note in clear, as the first version did.
        assert!(v.serialize().contains("#: note = line one"));
        assert_eq!(v.open_note(&k, "MAIL_PASSWORD").unwrap().as_str(), "line one\nline two = with equals");
        assert_eq!(v.seal_clear_notes(&k).unwrap(), 1);
        let file = v.serialize();
        assert!(!file.contains("line one") && !file.contains("#: note"));
        let mut again = Vault::parse(&file).unwrap();
        assert_eq!(again.open_note(&k, "MAIL_PASSWORD").unwrap().as_str(), "line one\nline two = with equals");
        assert_eq!(again.open(&k, "MAIL_PASSWORD").unwrap().as_str(), "s3cr3t \"quoted\" ção");
        assert_eq!(again.seal_clear_notes(&k).unwrap(), 0);
    }

    #[test]
    fn names() {
        assert!(valid_name("API_KEY_2"));
        assert!(!valid_name("2FA"));
        assert!(!valid_name("api_key"));
        assert!(!valid_name(""));
        assert_eq!(name_from_title("Gmail — Suporte ção"), "GMAIL_SUPORTE_CAO");
        assert_eq!(name_from_title("2FA backup"), "_2FA_BACKUP");
    }

    #[test]
    fn duplicates_and_garbage_are_rejected() {
        let (v, _) = sample();
        let text = v.serialize() + "\nMAIL_HOST=again\n";
        assert!(Vault::parse(&text).is_err());
        assert!(Vault::parse("A=1\n").is_err());
    }

    #[test]
    fn generator_respects_the_recipe() {
        for _ in 0..50 {
            let p = generate(Recipe { length: 20, digits: true, symbols: true });
            assert_eq!(p.len(), 20);
            assert!(p.bytes().any(|b| DIGITS.contains(&b)));
            assert!(p.bytes().any(|b| SYMBOLS.contains(&b)));
            let q = generate(Recipe { length: 16, digits: false, symbols: false });
            assert!(q.bytes().all(|b| b.is_ascii_alphabetic()));
        }
    }

    #[test]
    fn save_and_load() {
        let (v, _) = sample();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.env");
        v.save(&path).unwrap();
        assert_eq!(Vault::load(&path).unwrap().items, v.items);
    }
}
