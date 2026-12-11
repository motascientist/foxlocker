//! Reads the password export of a browser or of Bitwarden and decides what
//! would enter the vault: the same site and username become one entry, the
//! same password comes in once, and of different passwords the newest wins
//! when the export says when each was changed.

use zeroize::Zeroizing;

/// One line of an export, as the other app wrote it.
pub struct Incoming {
    pub title: String,
    pub user: String,
    pub url: String,
    pub password: Zeroizing<String>,
    pub note: String,
    pub folder: String,
    /// When the password was last changed, `YYYY-MM-DDTHH:MM:SSZ`. Empty when the export does not say.
    pub updated: String,
}

pub struct Export {
    /// browser | bitwarden
    pub format: &'static str,
    pub entries: Vec<Incoming>,
    /// Lines with no password: nothing to keep.
    pub no_password: usize,
    /// Cards, identities and notes of a Bitwarden export, left out.
    pub other_kinds: usize,
}

/// Reads an export. `Err` is a code: encrypted_export | unknown_format | empty
pub fn read(text: &str) -> Result<Export, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut export = if text.trim_start().starts_with('{') { bitwarden_json(text)? } else { table(text)? };
    let before = export.entries.len();
    export.entries.retain(|e| !e.password.is_empty());
    export.no_password = before - export.entries.len();
    if export.entries.is_empty() {
        return Err("empty".into());
    }
    Ok(export)
}

/// Splits CSV text into rows of fields: quoted fields, doubled quotes and
/// line breaks inside quotes included.
fn csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                '"' => quoted = false,
                c => field.push(c),
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => quoted = true,
            ',' => row.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            c => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows.retain(|r| r.iter().any(|f| !f.is_empty()));
    rows
}

/// A CSV export: Chrome, Edge, Brave, Firefox and Bitwarden name their
/// columns differently, so each field is found by its header.
fn table(text: &str) -> Result<Export, String> {
    let mut rows = csv(text).into_iter();
    let header: Vec<String> = rows.next().ok_or("unknown_format")?.iter().map(|h| h.trim().to_lowercase()).collect();
    let column = |names: &[&str]| names.iter().find_map(|n| header.iter().position(|h| h == n));
    let password = column(&["password", "login_password"]).ok_or("unknown_format")?;
    let url = column(&["url", "login_uri", "origin"]);
    let user = column(&["username", "login_username"]);
    let title = column(&["name", "title"]);
    let note = column(&["note", "notes"]);
    let folder = column(&["folder"]);
    let kind = column(&["type"]);
    let changed = column(&["timepasswordchanged"]);
    if url.is_none() && user.is_none() && title.is_none() {
        return Err("unknown_format".into());
    }
    let bitwarden = header.iter().any(|h| h == "login_password");
    let mut export = Export { format: if bitwarden { "bitwarden" } else { "browser" }, entries: Vec::new(), no_password: 0, other_kinds: 0 };
    for mut row in rows {
        let mut take = |index: Option<usize>| index.and_then(|i| row.get_mut(i)).map(std::mem::take).unwrap_or_default();
        if bitwarden && !matches!(take(kind).as_str(), "login" | "") {
            export.other_kinds += 1;
            continue;
        }
        export.entries.push(Incoming {
            password: Zeroizing::new(take(Some(password))),
            title: take(title).trim().to_string(),
            user: take(user).trim().to_string(),
            // Bitwarden writes several addresses in one field.
            url: take(url).split(',').next().unwrap_or_default().trim().to_string(),
            note: take(note).trim().to_string(),
            folder: take(folder).trim().to_string(),
            updated: take(changed).trim().parse::<i64>().ok().and_then(from_millis).unwrap_or_default(),
        });
    }
    Ok(export)
}

fn from_millis(millis: i64) -> Option<String> {
    (millis > 0).then(|| chrono::DateTime::from_timestamp_millis(millis)).flatten().map(|t| t.format("%Y-%m-%dT%H:%M:%SZ").to_string())
}

/// Bitwarden's own format, which carries the date of each entry.
fn bitwarden_json(text: &str) -> Result<Export, String> {
    let root: serde_json::Value = serde_json::from_str(text).map_err(|_| "unknown_format")?;
    if root.get("encrypted").and_then(|e| e.as_bool()) == Some(true) {
        return Err("encrypted_export".into());
    }
    let items = root.get("items").and_then(|i| i.as_array()).ok_or("unknown_format")?;
    let text_of = |value: &serde_json::Value, key: &str| value.get(key).and_then(|v| v.as_str()).unwrap_or_default().trim().to_string();
    let folders: Vec<(String, String)> = root
        .get("folders")
        .and_then(|f| f.as_array())
        .map(|list| list.iter().map(|f| (text_of(f, "id"), text_of(f, "name"))).collect())
        .unwrap_or_default();
    let mut export = Export { format: "bitwarden", entries: Vec::new(), no_password: 0, other_kinds: 0 };
    for item in items {
        let Some(login) = item.get("login").filter(|_| item.get("type").and_then(|t| t.as_i64()) == Some(1)) else {
            export.other_kinds += 1;
            continue;
        };
        let folder_id = text_of(item, "folderId");
        // The export says when the password itself changed; when it never did, the entry's own date stands.
        let changed = text_of(login, "passwordRevisionDate");
        let changed = if changed.is_empty() { text_of(item, "revisionDate") } else { changed };
        export.entries.push(Incoming {
            title: text_of(item, "name"),
            user: text_of(login, "username"),
            url: login.get("uris").and_then(|u| u.as_array()).and_then(|u| u.first()).map(|u| text_of(u, "uri")).unwrap_or_default(),
            password: Zeroizing::new(login.get("password").and_then(|p| p.as_str()).unwrap_or_default().to_string()),
            note: text_of(item, "notes"),
            folder: folders.iter().find(|(id, _)| !id.is_empty() && *id == folder_id).map(|(_, name)| name.clone()).unwrap_or_default(),
            // 2024-03-01T12:00:00.000Z -> 2024-03-01T12:00:00Z
            updated: match changed.get(..19) {
                Some(head) if changed.ends_with('Z') => format!("{head}Z"),
                _ => String::new(),
            },
        });
    }
    Ok(export)
}

/// What 1Password's own command-line tool prints for one item or for many
/// (`op item get --format json`): one JSON object after another, or a list.
pub fn read_onepassword(text: &str) -> Result<Export, String> {
    let mut export = Export { format: "onepassword", entries: Vec::new(), no_password: 0, other_kinds: 0 };
    let text_of = |value: &serde_json::Value, key: &str| value.get(key).and_then(|v| v.as_str()).unwrap_or_default().trim().to_string();
    let mut items: Vec<serde_json::Value> = Vec::new();
    for value in serde_json::Deserializer::from_str(text).into_iter::<serde_json::Value>() {
        match value.map_err(|_| "unknown_format")? {
            serde_json::Value::Array(list) => items.extend(list),
            one => items.push(one),
        }
    }
    for item in &items {
        if text_of(item, "category") != "LOGIN" {
            export.other_kinds += 1;
            continue;
        }
        let fields = item.get("fields").and_then(|f| f.as_array()).cloned().unwrap_or_default();
        let field = |purpose: &str| fields.iter().find(|f| text_of(f, "purpose") == purpose).and_then(|f| f.get("value")).and_then(|v| v.as_str()).unwrap_or_default().to_string();
        let urls = item.get("urls").and_then(|u| u.as_array()).cloned().unwrap_or_default();
        let url = urls.iter().find(|u| u.get("primary").and_then(|p| p.as_bool()) == Some(true)).or(urls.first()).map(|u| text_of(u, "href")).unwrap_or_default();
        let changed = text_of(item, "updated_at");
        export.entries.push(Incoming {
            title: text_of(item, "title"),
            user: field("USERNAME").trim().to_string(),
            url,
            password: Zeroizing::new(field("PASSWORD")),
            note: field("NOTES").trim().to_string(),
            folder: String::new(),
            updated: match changed.get(..19) {
                Some(head) if changed.ends_with('Z') => format!("{head}Z"),
                _ => String::new(),
            },
        });
    }
    let before = export.entries.len();
    export.entries.retain(|e| !e.password.is_empty());
    export.no_password = before - export.entries.len();
    if export.entries.is_empty() {
        return Err("empty".into());
    }
    Ok(export)
}

/// The site of an address, for telling two entries of the same place:
/// no scheme, no `www.`, no path, lower case.
pub fn host_of(url: &str) -> String {
    let url = url.trim();
    // An Android app's entry has no host: the whole address is its identity.
    if url.starts_with("android://") {
        return url.to_lowercase();
    }
    let rest = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    // The port stays: another port on the same machine is another service.
    let host = host.rsplit('@').next().unwrap_or_default().to_lowercase();
    host.strip_prefix("www.").unwrap_or(&host).to_string()
}

pub struct Candidate {
    pub password: Zeroizing<String>,
    pub updated: String,
    pub note: String,
}

/// Every line of the export for one site and username.
pub struct Group {
    pub title: String,
    pub user: String,
    pub url: String,
    pub host: String,
    pub folder: String,
    /// The different passwords found, newest first; the ones with no date last.
    pub candidates: Vec<Candidate>,
    /// Lines that said the same as another one.
    pub repeats: usize,
    /// One password, or dates that say which is the newest. Otherwise the person chooses.
    pub decided: bool,
}

fn place(host: &str, user: &str, title: &str) -> (String, String) {
    // With no address, the title is all that says where the entry is from.
    (if host.is_empty() { format!("title:{}", title.to_lowercase()) } else { host.to_string() }, user.to_lowercase())
}

/// Joins the lines of an export by site and username, in the order they first appear.
pub fn group(entries: Vec<Incoming>) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let mut index: std::collections::HashMap<(String, String), usize> = std::collections::HashMap::new();
    for entry in entries {
        let host = host_of(&entry.url);
        let at = *index.entry(place(&host, &entry.user, &entry.title)).or_insert_with(|| {
            groups.push(Group {
                title: String::new(),
                user: entry.user.clone(),
                url: entry.url.clone(),
                host: host.clone(),
                folder: String::new(),
                candidates: Vec::new(),
                repeats: 0,
                decided: true,
            });
            groups.len() - 1
        });
        let group = &mut groups[at];
        if group.title.is_empty() {
            group.title = entry.title.clone();
        }
        if group.folder.is_empty() {
            group.folder = entry.folder.clone();
        }
        match group.candidates.iter_mut().find(|c| *c.password == *entry.password) {
            Some(same) => {
                group.repeats += 1;
                // The same password seen again: its latest date and a note, if it had none, are kept.
                if entry.updated > same.updated {
                    same.updated = entry.updated;
                }
                if same.note.is_empty() {
                    same.note = entry.note;
                }
            }
            None => group.candidates.push(Candidate { password: entry.password, updated: entry.updated, note: entry.note }),
        }
    }
    for group in &mut groups {
        // ISO dates sort as text; an empty one sorts last.
        group.candidates.sort_by(|a, b| b.updated.cmp(&a.updated));
        group.decided = match group.candidates.as_slice() {
            [first, second, ..] => group.candidates.iter().all(|c| !c.updated.is_empty()) && first.updated > second.updated,
            _ => true,
        };
        if group.title.is_empty() {
            group.title = if group.host.is_empty() { group.user.clone() } else { group.host.clone() };
        }
    }
    groups
}

/// Does an entry of the vault stand for the same site and username as a group?
pub fn same_place(item_url: &str, item_user: &str, item_title: &str, group: &Group) -> bool {
    place(&host_of(item_url), item_user, item_title) == place(&group.host, &group.user, &group.title)
}

/// The note of an imported entry: its own, then the passwords that lost to
/// the chosen one, so none of them is gone. It is sealed with the value.
pub fn note_with_earlier(note: &str, label: &str, earlier: &[&Candidate]) -> Zeroizing<String> {
    let mut out = Zeroizing::new(note.trim().to_string());
    if earlier.is_empty() {
        return out;
    }
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str(label);
    for candidate in earlier {
        out.push('\n');
        if let Some(day) = candidate.updated.get(..10) {
            out.push_str(day);
            out.push_str("  ");
        }
        out.push_str(&candidate.password);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_export_with_quotes_commas_and_line_breaks() {
        let text = "name,url,username,password,note\r\n\
                    Mail,https://mail.example.com/login,ana@example.com,\"p,a\"\"ss\",\"two\nlines\"\r\n\
                    Empty,https://none.example.com,ana,,\r\n\
                    ,android://hash@com.example.app/,ana,app-pass,\r\n";
        let export = read(text).unwrap();
        assert_eq!((export.format, export.entries.len(), export.no_password), ("browser", 2, 1));
        let mail = &export.entries[0];
        assert_eq!((mail.title.as_str(), mail.user.as_str(), mail.password.as_str(), mail.note.as_str()), ("Mail", "ana@example.com", "p,a\"ss", "two\nlines"));
        assert_eq!(host_of(&mail.url), "mail.example.com");
        assert_eq!(host_of("https://user@www.Example.com:8443/x?y"), "example.com:8443");
        assert!(host_of(&export.entries[1].url).starts_with("android://"));
    }

    #[test]
    fn a_firefox_export_brings_the_date_of_each_password() {
        let text = "\"url\",\"username\",\"password\",\"httpRealm\",\"formActionOrigin\",\"guid\",\"timeCreated\",\"timeLastUsed\",\"timePasswordChanged\"\n\
                    \"https://shop.example.com\",\"ana\",\"old\",,\"\",\"{1}\",\"1700000000000\",\"1700000000000\",\"1700000000000\"\n\
                    \"https://shop.example.com\",\"ana\",\"new\",,\"\",\"{2}\",\"1700000000000\",\"1700000000000\",\"1710000000000\"\n";
        let groups = group(read(text).unwrap().entries);
        assert_eq!(groups.len(), 1);
        assert!(groups[0].decided);
        assert_eq!(groups[0].candidates[0].password.as_str(), "new");
        assert_eq!(groups[0].candidates[0].updated, "2024-03-09T16:00:00Z");
    }

    #[test]
    fn a_bitwarden_export_in_both_of_its_formats() {
        let json = r#"{"encrypted":false,"folders":[{"id":"f1","name":"Work"}],"items":[
            {"type":1,"name":"Bank","notes":"ask Ana","folderId":"f1","revisionDate":"2024-05-01T10:00:00.000Z",
             "login":{"username":"ana","password":"s3cret","uris":[{"uri":"https://www.bank.example.com/app"}]}},
            {"type":1,"name":"Bank again","folderId":null,"revisionDate":"2025-01-01T10:00:00.000Z",
             "login":{"username":"ANA","password":"newer","passwordRevisionDate":"2025-02-02T08:30:00.000Z","uris":[{"uri":"bank.example.com"}]}},
            {"type":2,"name":"A note","notes":"text","secureNote":{}},
            {"type":3,"name":"A card","card":{}}]}"#;
        let export = read(json).unwrap();
        assert_eq!((export.format, export.entries.len(), export.other_kinds), ("bitwarden", 2, 2));
        assert_eq!((export.entries[0].folder.as_str(), export.entries[0].updated.as_str()), ("Work", "2024-05-01T10:00:00Z"));
        let groups = group(export.entries);
        assert_eq!(groups.len(), 1, "www. and the case of the username do not make another place");
        assert!(groups[0].decided);
        assert_eq!((groups[0].candidates[0].password.as_str(), groups[0].candidates[0].updated.as_str()), ("newer", "2025-02-02T08:30:00Z"));
        assert_eq!((groups[0].title.as_str(), groups[0].folder.as_str()), ("Bank", "Work"));

        let csv = "folder,favorite,type,name,notes,fields,reprompt,login_uri,login_username,login_password,login_totp\n\
                   Work,,login,Bank,,,0,\"https://bank.example.com,https://other.example.com\",ana,s3cret,\n\
                   ,,note,A note,text,,0,,,,\n";
        let export = read(csv).unwrap();
        assert_eq!((export.format, export.entries.len(), export.other_kinds), ("bitwarden", 1, 1));
        assert_eq!(export.entries[0].url, "https://bank.example.com");

        assert_eq!(read(r#"{"encrypted":true,"data":"2.abc"}"#).err().unwrap(), "encrypted_export");
        assert_eq!(read("just,some,table\n1,2,3\n").err().unwrap(), "unknown_format");
        assert_eq!(read("name,url,username,password\nA,https://a.example.com,ana,\n").err().unwrap(), "empty");
    }

    #[test]
    fn what_the_1password_tool_prints_for_one_item_or_for_many() {
        let one = r#"{"id":"abc","title":"Workflow","category":"LOGIN","updated_at":"2026-03-04T05:06:07Z","vault":{"name":"Team"},
            "urls":[{"href":"https://old.example.com"},{"primary":true,"href":"https://flow.example.com"}],
            "fields":[{"id":"username","purpose":"USERNAME","value":"ops@example.com"},{"id":"password","purpose":"PASSWORD","value":"op-s3cret"},
                      {"id":"notesPlain","purpose":"NOTES","value":"shared"},{"id":"x","label":"Full name","value":"Ops"}]}"#;
        let export = read_onepassword(one).unwrap();
        let e = &export.entries[0];
        assert_eq!((export.format, e.title.as_str(), e.user.as_str(), e.url.as_str(), e.password.as_str(), e.note.as_str(), e.updated.as_str()),
                   ("onepassword", "Workflow", "ops@example.com", "https://flow.example.com", "op-s3cret", "shared", "2026-03-04T05:06:07Z"));
        // Several items come one object after another; a card is not a login; a login with no password has nothing to keep.
        let many = format!("{one}\n{}\n{}", r#"{"title":"Card","category":"CREDIT_CARD","fields":[]}"#, r#"{"title":"Empty","category":"LOGIN","fields":[{"purpose":"USERNAME","value":"a"}]}"#);
        let export = read_onepassword(&many).unwrap();
        assert_eq!((export.entries.len(), export.other_kinds, export.no_password), (1, 1, 1));
        assert_eq!(read_onepassword(&format!("[{one}]")).unwrap().entries.len(), 1);
        assert_eq!(read_onepassword("[ERROR] not signed in").err().unwrap(), "unknown_format");
    }

    #[test]
    fn the_same_place_becomes_one_entry_and_no_password_is_lost() {
        let line = |title: &str, url: &str, user: &str, pass: &str| Incoming {
            title: title.into(),
            user: user.into(),
            url: url.into(),
            password: Zeroizing::new(pass.into()),
            note: String::new(),
            folder: String::new(),
            updated: String::new(),
        };
        let groups = group(vec![
            line("Shop", "https://shop.example.com/login", "ana", "one"),
            line("Shop", "https://www.shop.example.com/", "Ana", "one"),
            line("Shop", "http://shop.example.com", "ana", "two"),
            line("Shop", "https://shop.example.com", "bruno", "one"),
            line("Wifi", "", "", "home"),
            line("Wifi", "", "", "home"),
        ]);
        assert_eq!(groups.len(), 3);
        // Five lines for one account: one repeat, two passwords, and no date to choose by.
        assert_eq!((groups[0].candidates.len(), groups[0].repeats, groups[0].decided), (2, 1, false));
        assert_eq!((groups[1].user.as_str(), groups[1].decided), ("bruno", true));
        assert_eq!((groups[2].title.as_str(), groups[2].candidates.len(), groups[2].repeats), ("Wifi", 1, 1));

        assert!(same_place("shop.example.com/account", "ANA", "Anything", &groups[0]));
        assert!(!same_place("https://shop.example.com", "carla", "Shop", &groups[0]));
        assert!(same_place("", "", "wifi", &groups[2]));

        let earlier: Vec<&Candidate> = groups[0].candidates.iter().skip(1).collect();
        let note = note_with_earlier("mine", "Earlier passwords:", &earlier);
        assert_eq!(note.as_str(), "mine\n\nEarlier passwords:\ntwo");
        assert_eq!(note_with_earlier("mine", "Earlier passwords:", &[]).as_str(), "mine");
    }
}
