//! The seal: proof that the vault file is as its owner left it.
//!
//! Sealing a value needs only the public key, so anyone who can write the
//! file could replace a value, change a URL, delete an entry or put an old
//! copy back. The seal closes that: a keyed hash (HMAC-SHA-256) whose key is
//! derived from the private key, so only an unlocked app can produce it.
//!
//! - Each entry carries the seal of its name, descriptive fields and value.
//! - The header carries the seal of the list of sealed entries, with a
//!   version number that grows with every save.
//! - Each device keeps the last file it trusted. What the seal cannot
//!   explain is shown to the person as a list of differences from that copy.
//!
//! Entries added while the vault is locked (`fox set --generate`) have no
//! seal and do not break the header's: they wait for the person to confirm.

use std::collections::BTreeSet;

use base64::engine::general_purpose::STANDARD_NO_PAD as B64;
use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use serde::Serialize;
use sha2::Sha256;

use crate::{identity_bytes, Error, Item, Key, Result, Value, Vault};

/// The key of the seals. Derived from the private key; never stored.
#[derive(Clone)]
pub struct SealKey([u8; 32]);

impl Key {
    pub fn seal_key(&self) -> Result<SealKey> {
        let secret = identity_bytes(&self.0)?;
        let mut key = [0u8; 32];
        hkdf::Hkdf::<Sha256>::new(None, &secret)
            .expand(b"foxlocker/seal/1", &mut key)
            .map_err(|e| Error::Crypto(e.to_string()))?;
        Ok(SealKey(key))
    }
}

/// Every field is written with its length, so no two lists of fields give
/// the same bytes.
struct Sealer(Hmac<Sha256>);

impl Sealer {
    fn new(key: &SealKey, purpose: &str) -> Sealer {
        let mut sealer = Sealer(<Hmac<Sha256> as KeyInit>::new_from_slice(&key.0).expect("any key length"));
        sealer.put(purpose);
        sealer
    }

    fn put(&mut self, field: &str) {
        self.0.update(&(field.len() as u64).to_le_bytes());
        self.0.update(field.as_bytes());
    }

    fn number(&mut self, n: u64) {
        self.0.update(&n.to_le_bytes());
    }

    fn finish(self) -> Vec<u8> {
        self.0.finalize().into_bytes().to_vec()
    }
}

/// Compares in constant time, so a wrong seal says nothing about the right one.
fn matches(seal: &str, expected: &[u8]) -> bool {
    use subtle::ConstantTimeEq;
    match B64.decode(seal) {
        Ok(bytes) => bytes.len() == expected.len() && bool::from(bytes.ct_eq(expected)),
        Err(_) => false,
    }
}

fn item_seal(key: &SealKey, item: &Item) -> Vec<u8> {
    let mut sealer = Sealer::new(key, "foxlocker/entry/1");
    for field in [&item.name, &item.group, &item.title, &item.user, &item.url, &item.note, &item.kind, &item.expires, &item.updated] {
        sealer.put(field);
    }
    match &item.value {
        Value::Sealed(text) => {
            sealer.put("sealed");
            sealer.put(text);
        }
        Value::Plain(text) => {
            sealer.put("plain");
            sealer.put(text);
        }
    }
    // Added after the first format: an entry never checked seals as it always did.
    if !item.checked.is_empty() {
        sealer.put("checked");
        sealer.put(&item.checked);
    }
    sealer.finish()
}

/// What a seal protects in an entry. Free comments are not part of it.
fn same_content(a: &Item, b: &Item) -> bool {
    a.name == b.name
        && a.group == b.group
        && a.title == b.title
        && a.user == b.user
        && a.url == b.url
        && a.note == b.note
        && a.kind == b.kind
        && a.expires == b.expires
        && a.checked == b.checked
        && a.updated == b.updated
        && a.value == b.value
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    /// In the file, with no seal: added while the vault was locked, or by someone else.
    Added,
    /// The entry is not as it was sealed.
    Changed,
    /// The entry was in the copy this device trusted and is gone.
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub name: String,
    pub title: String,
    pub change: Change,
    /// The entry can be put back as this device last trusted it (or, for an
    /// added one, taken out).
    pub can_undo: bool,
}

/// What a file looks like to a device that holds the key.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Check {
    /// Differences nobody with the key signed. The person decides.
    pub findings: Vec<Finding>,
    /// The file is an older sealed version than the one this device trusted.
    pub rollback: bool,
    /// The seal is broken and this device has no trusted copy to compare
    /// with: entries may have been removed or put back as they once were.
    pub unexplained: bool,
    /// The vault never had a seal: it comes from before seals existed.
    pub first_seal: bool,
    /// Nothing needs a decision, but the seals have to be written again.
    pub stale: bool,
}

impl Check {
    /// Nothing for the person to decide.
    pub fn clean(&self) -> bool {
        self.findings.is_empty() && !self.unexplained
    }
}

impl Vault {
    fn manifest_seal(&self, key: &SealKey, version: u64) -> Vec<u8> {
        let mut sealer = Sealer::new(key, "foxlocker/vault/1");
        sealer.number(version);
        sealer.put(&self.recipient);
        sealer.put(&self.name);
        // Only entries that carry a seal: one added while locked does not
        // break the list, it waits outside it.
        let mut sealed: Vec<(&str, &str)> =
            self.items.iter().filter(|i| !i.seal.is_empty()).map(|i| (i.name.as_str(), i.seal.as_str())).collect();
        sealed.sort();
        sealer.number(sealed.len() as u64);
        for (name, seal) in sealed {
            sealer.put(name);
            sealer.put(seal);
        }
        sealer.finish()
    }

    fn manifest_valid(&self, key: &SealKey) -> bool {
        !self.seal_mac.is_empty() && matches(&self.seal_mac, &self.manifest_seal(key, self.seal_version))
    }

    /// Signs the list of sealed entries as it is. Entries keep the seal they
    /// have; one without a seal stays without.
    pub fn seal_list(&mut self, key: &SealKey, version: u64) {
        self.seal_version = version;
        self.seal_mac = B64.encode(self.manifest_seal(key, version));
    }

    /// Seals every entry and the list. Only for a vault whose content the
    /// person owns up to: after their own change, or after they settled the
    /// differences.
    pub fn seal_all(&mut self, key: &SealKey, version: u64) {
        for item in &mut self.items {
            item.seal = B64.encode(item_seal(key, item));
        }
        self.seal_list(key, version);
    }

    /// True when the header's seal and the seal of every sealed entry hold.
    pub fn trusted(&self, key: &SealKey) -> bool {
        self.manifest_valid(key) && self.items.iter().all(|i| i.seal.is_empty() || matches(&i.seal, &item_seal(key, i)))
    }

    /// Compares the file with its seals and with `trusted`, the copy this
    /// device last accepted (if it has one).
    pub fn check(&self, key: &SealKey, trusted: Option<&Vault>) -> Check {
        let finding = |item: &Item, change: Change, can_undo: bool| Finding {
            name: item.name.clone(),
            title: item.title.clone(),
            change,
            can_undo,
        };
        let manifest_ok = self.manifest_valid(key);
        // A continuation of what this device saw: a later version, or the same one.
        let continues = match trusted {
            None => true,
            Some(t) => self.seal_version > t.seal_version || (self.seal_version == t.seal_version && self.seal_mac == t.seal_mac),
        };
        let by_seal = || -> Vec<Finding> {
            self.items
                .iter()
                .filter_map(|item| {
                    if item.seal.is_empty() {
                        Some(finding(item, Change::Added, true))
                    } else if !matches(&item.seal, &item_seal(key, item)) {
                        let known = trusted.is_some_and(|t| t.get(&item.name).is_ok());
                        Some(finding(item, Change::Changed, known))
                    } else {
                        None
                    }
                })
                .collect()
        };

        if manifest_ok && continues {
            // The list is as some device with the key left it. Whatever is
            // wrong is wrong entry by entry.
            return Check { findings: by_seal(), ..Check::default() };
        }
        if let Some(trusted) = trusted {
            // The seal does not vouch for this file: show what differs from
            // the copy this device trusted.
            let mut findings = Vec::new();
            for item in &self.items {
                match trusted.get(&item.name) {
                    Err(_) => findings.push(finding(item, Change::Added, true)),
                    Ok(before) if !same_content(before, item) => findings.push(finding(item, Change::Changed, true)),
                    Ok(_) => {}
                }
            }
            for before in &trusted.items {
                if self.get(&before.name).is_err() {
                    findings.push(finding(before, Change::Removed, true));
                }
            }
            return Check { findings, rollback: manifest_ok, stale: true, ..Check::default() };
        }
        if self.seal_mac.is_empty() && self.items.iter().all(|i| i.seal.is_empty()) {
            return Check { first_seal: true, stale: true, ..Check::default() };
        }
        Check { findings: by_seal(), unexplained: true, stale: true, ..Check::default() }
    }

    /// Applies the person's decisions and seals the result. Findings named
    /// in `undo` are reverted to the trusted copy; the others are accepted.
    pub fn settle(&mut self, key: &SealKey, trusted: Option<&Vault>, check: &Check, undo: &[String]) {
        for finding in check.findings.iter().filter(|f| f.can_undo && undo.contains(&f.name)) {
            let before = trusted.and_then(|t| t.get(&finding.name).ok()).cloned();
            match (finding.change, before) {
                (Change::Added, _) => {
                    let _ = self.remove(&finding.name);
                }
                (Change::Changed, Some(before)) => {
                    if let Ok(item) = self.get_mut(&finding.name) {
                        *item = before;
                    }
                }
                (Change::Removed, Some(before)) => {
                    if self.get(&finding.name).is_err() {
                        self.items.push(before);
                    }
                }
                _ => {}
            }
        }
        let seen = trusted.map(|t| t.seal_version).unwrap_or(0);
        self.seal_all(key, self.seal_version.max(seen) + 1);
    }
}

/// Joins two copies of a vault that changed apart, entry by entry. `base` is
/// what both started from, when known. Where both changed the same entry,
/// the one updated last is kept. Seals travel with the entries; the list is
/// not signed here.
pub fn merge(base: Option<&Vault>, ours: &Vault, theirs: &Vault) -> Result<Vault> {
    if ours.recipient != theirs.recipient {
        return Err(Error::Format("the two copies belong to different keys".into()));
    }
    let of = |vault: Option<&Vault>, name: &str| -> Option<Item> { vault.and_then(|v| v.get(name).ok()).cloned() };
    let mut names: Vec<String> = ours.items.iter().map(|i| i.name.clone()).collect();
    let known: BTreeSet<String> = names.iter().cloned().collect();
    names.extend(theirs.items.iter().filter(|i| !known.contains(&i.name)).map(|i| i.name.clone()));

    let mut merged = ours.clone();
    merged.items.clear();
    for name in &names {
        let (b, o, t) = (of(base, name), of(Some(ours), name), of(Some(theirs), name));
        let kept = if o == t {
            o
        } else if o == b {
            t // only they changed it (or removed it)
        } else if t == b {
            o // only we did
        } else {
            match (o, t) {
                (Some(o), Some(t)) => Some(if t.updated > o.updated { t } else { o }),
                // Removed on one side, changed on the other: the change is kept.
                (o, t) => o.or(t),
            }
        };
        merged.items.extend(kept);
    }
    if ours.name == base.map(|b| b.name.clone()).unwrap_or_default() {
        merged.name = theirs.name.clone();
    }
    for folder in &theirs.folders {
        if !merged.folders.contains(folder) {
            merged.folders.push(folder.clone());
        }
    }
    merged.seal_version = ours.seal_version.max(theirs.seal_version);
    Ok(merged)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blank_item;

    const PASS: &str = "correct horse battery staple";

    fn entry(vault: &Vault, name: &str, value: &str) -> Item {
        let mut item = blank_item();
        item.name = name.into();
        item.title = format!("Title of {name}");
        item.url = "https://example.com".into();
        item.updated = "2026-12-01T10:00:00Z".into();
        item.value = vault.seal(name, value).unwrap();
        item
    }

    /// A sealed vault with two entries, its key, and the same vault as the
    /// device's trusted copy.
    fn sealed() -> (Vault, SealKey, Vault) {
        let (mut vault, key) = Vault::create(PASS).unwrap();
        let seal = key.seal_key().unwrap();
        vault.add(entry(&vault, "DATABASE_URL", "postgres://real")).unwrap();
        vault.add(entry(&vault, "API_TOKEN", "tok_123")).unwrap();
        vault.seal_all(&seal, 1);
        let trusted = Vault::parse(&vault.serialize()).unwrap();
        (vault, seal, trusted)
    }

    fn reread(vault: &Vault) -> Vault {
        Vault::parse(&vault.serialize()).unwrap()
    }

    fn names(check: &Check) -> Vec<(String, Change)> {
        check.findings.iter().map(|f| (f.name.clone(), f.change)).collect()
    }

    #[test]
    fn a_sealed_vault_round_trips_and_checks_clean() {
        let (vault, seal, trusted) = sealed();
        let text = vault.serialize();
        assert!(text.contains("#!seal 1 ") && text.contains("#: seal = "));
        let again = reread(&vault);
        assert_eq!(again.serialize(), text);
        assert!(again.trusted(&seal));
        for baseline in [None, Some(&trusted)] {
            let check = again.check(&seal, baseline);
            assert!(check.clean() && !check.stale && !check.rollback && !check.first_seal, "{check:?}");
        }
    }

    #[test]
    fn the_seal_key_belongs_to_the_private_key() {
        let (vault, seal, _) = sealed();
        let (_, other) = Vault::create(PASS).unwrap();
        assert!(vault.trusted(&seal));
        assert!(!vault.trusted(&other.seal_key().unwrap()));
        // The same key, unlocked again, gives the same seals.
        let again = vault.unlock(PASS).unwrap().seal_key().unwrap();
        assert!(vault.trusted(&again));
    }

    #[test]
    fn a_replaced_value_is_found_and_can_be_put_back() {
        let (vault, seal, trusted) = sealed();
        // Sealing needs only the public key: anyone with the file can do this.
        let mut file = reread(&vault);
        file.get_mut("DATABASE_URL").unwrap().value = file.seal("DATABASE_URL", "postgres://attacker").unwrap();
        let check = file.check(&seal, Some(&trusted));
        assert_eq!(names(&check), vec![("DATABASE_URL".to_string(), Change::Changed)]);
        assert!(!check.clean() && check.findings[0].can_undo);

        let key = vault.unlock(PASS).unwrap();
        let mut undone = file.clone();
        undone.settle(&seal, Some(&trusted), &check, &["DATABASE_URL".to_string()]);
        assert_eq!(undone.open(&key, "DATABASE_URL").unwrap().as_str(), "postgres://real");
        assert!(undone.trusted(&seal) && undone.seal_version == 2);
        assert!(undone.check(&seal, Some(&trusted)).clean());

        let mut accepted = file.clone();
        accepted.settle(&seal, Some(&trusted), &check, &[]);
        assert_eq!(accepted.open(&key, "DATABASE_URL").unwrap().as_str(), "postgres://attacker");
        assert!(accepted.trusted(&seal));
    }

    #[test]
    fn a_changed_url_or_user_is_found() {
        let (vault, seal, trusted) = sealed();
        for edit in [|i: &mut Item| i.url = "https://evil.example".into(), |i: &mut Item| i.user = "someone".into(), |i: &mut Item| i.title = "x".into()] {
            let mut file = reread(&vault);
            edit(file.get_mut("API_TOKEN").unwrap());
            for baseline in [None, Some(&trusted)] {
                let check = file.check(&seal, baseline);
                assert_eq!(names(&check), vec![("API_TOKEN".to_string(), Change::Changed)], "{baseline:?}");
                // Without a trusted copy there is nothing to put back.
                assert_eq!(check.findings[0].can_undo, baseline.is_some());
            }
        }
    }

    #[test]
    fn a_removed_entry_is_found_and_can_be_put_back() {
        let (vault, seal, trusted) = sealed();
        let mut file = reread(&vault);
        file.remove("API_TOKEN").unwrap();
        let check = file.check(&seal, Some(&trusted));
        assert_eq!(names(&check), vec![("API_TOKEN".to_string(), Change::Removed)]);
        file.settle(&seal, Some(&trusted), &check, &["API_TOKEN".to_string()]);
        assert!(file.get("API_TOKEN").is_ok() && file.trusted(&seal));

        // A device with no trusted copy cannot say what is missing, only that the seal is broken.
        let mut file = reread(&vault);
        file.remove("API_TOKEN").unwrap();
        let check = file.check(&seal, None);
        assert!(check.findings.is_empty() && check.unexplained && !check.clean());
    }

    #[test]
    fn an_entry_added_while_locked_waits_for_the_person() {
        let (vault, seal, trusted) = sealed();
        let mut file = reread(&vault);
        file.add(entry(&file, "NEW_TOKEN", "abc")).unwrap();
        for baseline in [None, Some(&trusted)] {
            let check = file.check(&seal, baseline);
            assert_eq!(names(&check), vec![("NEW_TOKEN".to_string(), Change::Added)]);
            assert!(!check.unexplained && !check.rollback);
        }
        let check = file.check(&seal, Some(&trusted));
        let mut refused = file.clone();
        refused.settle(&seal, Some(&trusted), &check, &["NEW_TOKEN".to_string()]);
        assert!(refused.get("NEW_TOKEN").is_err() && refused.trusted(&seal));
        file.settle(&seal, Some(&trusted), &check, &[]);
        assert!(file.get("NEW_TOKEN").is_ok() && file.trusted(&seal) && file.check(&seal, None).clean());
    }

    #[test]
    fn an_added_entry_cannot_hide_a_removal() {
        let (vault, seal, trusted) = sealed();
        let mut file = reread(&vault);
        file.remove("API_TOKEN").unwrap();
        file.add(entry(&file, "API_TOKEN", "swapped")).unwrap();
        let check = file.check(&seal, Some(&trusted));
        assert_eq!(names(&check), vec![("API_TOKEN".to_string(), Change::Changed)]);
    }

    #[test]
    fn an_old_copy_put_back_is_a_rollback() {
        let (vault, seal, _) = sealed();
        let old = reread(&vault);
        // The owner rotates a value; the device now trusts version 2.
        let mut current = reread(&vault);
        current.get_mut("API_TOKEN").unwrap().value = current.seal("API_TOKEN", "tok_rotated").unwrap();
        current.seal_all(&seal, 2);
        let trusted = reread(&current);
        // The old file has valid seals: only the device's memory tells.
        assert!(old.trusted(&seal));
        let check = old.check(&seal, Some(&trusted));
        assert!(check.rollback && !check.clean());
        assert_eq!(names(&check), vec![("API_TOKEN".to_string(), Change::Changed)]);
        // And one old entry inside the current file breaks the list.
        let mut mixed = reread(&current);
        *mixed.get_mut("API_TOKEN").unwrap() = old.get("API_TOKEN").unwrap().clone();
        let check = mixed.check(&seal, Some(&trusted));
        assert_eq!(names(&check), vec![("API_TOKEN".to_string(), Change::Changed)]);
        assert!(!check.rollback);
        // A device that never saw version 2 cannot know.
        assert!(old.check(&seal, None).clean());
    }

    #[test]
    fn a_later_version_from_another_device_is_accepted() {
        let (vault, seal, trusted) = sealed();
        let mut other_device = reread(&vault);
        other_device.add(entry(&other_device, "ADDED_THERE", "x")).unwrap();
        other_device.remove("API_TOKEN").unwrap();
        other_device.seal_all(&seal, 2);
        let check = reread(&other_device).check(&seal, Some(&trusted));
        assert!(check.clean() && !check.stale, "{check:?}");
        // Two devices that sealed the same version number apart are not a continuation of each other.
        let mut fork = reread(&vault);
        fork.get_mut("API_TOKEN").unwrap().title = "edited here".into();
        fork.seal_all(&seal, 2);
        let check = reread(&other_device).check(&seal, Some(&fork));
        assert!(!check.clean());
    }

    #[test]
    fn a_vault_from_before_seals_is_sealed_on_first_use() {
        let (mut vault, key) = Vault::create(PASS).unwrap();
        vault.add(entry(&vault, "OLD", "x")).unwrap();
        let seal = key.seal_key().unwrap();
        let file = reread(&vault);
        assert!(!file.serialize().contains("#!seal") && !file.serialize().contains("#: seal"));
        let check = file.check(&seal, None);
        assert!(check.clean() && check.first_seal && check.stale);
        // Stripping the seals does not pass for an old vault where a trusted copy exists.
        let (sealed_vault, seal, trusted) = sealed();
        let mut stripped = reread(&sealed_vault);
        stripped.seal_mac.clear();
        stripped.seal_version = 0;
        for item in &mut stripped.items {
            item.seal.clear();
        }
        stripped.remove("API_TOKEN").unwrap();
        let check = stripped.check(&seal, Some(&trusted));
        assert_eq!(names(&check), vec![("API_TOKEN".to_string(), Change::Removed)]);
        assert!(!check.first_seal);
    }

    #[test]
    fn comments_and_order_are_free() {
        let (vault, seal, trusted) = sealed();
        let mut file = reread(&vault);
        file.items.reverse();
        file.items[0].comments.push("a remark typed by hand".into());
        file.add_folder("Empty folder");
        assert!(file.check(&seal, Some(&trusted)).clean());
        assert!(reread(&file).trusted(&seal));
    }

    #[test]
    fn two_copies_that_changed_apart_are_joined() {
        let (vault, seal, _) = sealed();
        let base = reread(&vault);
        let mut ours = reread(&vault);
        ours.add(entry(&ours, "OURS", "1")).unwrap();
        ours.get_mut("API_TOKEN").unwrap().title = "renamed here".into();
        ours.seal_all(&seal, 2);
        let mut theirs = reread(&vault);
        theirs.add(entry(&theirs, "THEIRS", "2")).unwrap();
        theirs.remove("DATABASE_URL").unwrap();
        theirs.seal_all(&seal, 2);

        let mut joined = merge(Some(&base), &ours, &theirs).unwrap();
        let got: Vec<&str> = joined.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(got, vec!["API_TOKEN", "OURS", "THEIRS"]);
        assert_eq!(joined.get("API_TOKEN").unwrap().title, "renamed here");
        // Every entry still carries a seal made by a device with the key.
        joined.seal_list(&seal, joined.seal_version + 1);
        assert!(joined.trusted(&seal) && joined.seal_version == 3);
        assert!(reread(&joined).check(&seal, Some(&ours)).clean());

        // Both changed the same entry: the later one is kept.
        let mut later = reread(&vault);
        later.get_mut("API_TOKEN").unwrap().title = "renamed there".into();
        later.get_mut("API_TOKEN").unwrap().updated = "2026-12-09T10:00:00Z".into();
        later.seal_all(&seal, 2);
        assert_eq!(merge(Some(&base), &ours, &later).unwrap().get("API_TOKEN").unwrap().title, "renamed there");
        assert_eq!(merge(Some(&base), &later, &ours).unwrap().get("API_TOKEN").unwrap().title, "renamed there");
        // Removed on one side and changed on the other: the change is kept.
        let mut gone = reread(&vault);
        gone.remove("API_TOKEN").unwrap();
        assert!(merge(Some(&base), &ours, &gone).unwrap().get("API_TOKEN").is_ok());
        // Copies of different keys are never joined.
        let (stranger, _) = Vault::create(PASS).unwrap();
        assert!(merge(None, &ours, &stranger).is_err());
    }

    #[test]
    fn a_copy_changed_by_someone_without_the_key_is_not_trusted() {
        let (vault, seal, _) = sealed();
        let mut theirs = reread(&vault);
        theirs.remove("API_TOKEN").unwrap();
        assert!(!theirs.trusted(&seal));
        let mut theirs = reread(&vault);
        theirs.get_mut("API_TOKEN").unwrap().url = "https://evil.example".into();
        assert!(!theirs.trusted(&seal));
        // An entry added while locked leaves the rest trusted.
        let mut theirs = reread(&vault);
        theirs.add(entry(&theirs, "NEW", "x")).unwrap();
        assert!(theirs.trusted(&seal));
    }
}
