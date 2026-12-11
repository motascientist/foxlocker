# Security model

FoxLocker has not had an independent review. This document states what the design protects, what it does not, and why.

## Cryptography

No primitive is implemented here. Everything is the [`age`](https://crates.io/crates/age) crate.

| Purpose | Mechanism |
|---|---|
| Value encryption | age to an `age1pq1…` recipient: ML-KEM-768 + X25519 hybrid, ChaCha20-Poly1305 payload |
| Private key at rest | age passphrase encryption: scrypt at a fixed work factor of 2^18 (about one second on a current laptop); stored in the device profile, never in the vault file |
| Seal of the file | HMAC-SHA-256; key derived from the private key with HKDF-SHA-256, never stored |
| Randomness | operating system generator |

Each sealed value is the JSON object `{"n": name, "v": value}`. On opening, `n` must equal the entry name.

## What an attacker with the file can do

The file is designed to be stored in places the owner does not fully control.

- **Read names, titles, usernames, URLs and folder names.** These are plain text by design. Notes are sealed with the value.
- **Not guess the passphrase.** The file holds no wrapped key, so there is nothing to test a guess against. (Vaults created before version 0.1 embedded the key; the app moves it to the device at the next unlock, but old copies and Git history keep it.)
- **Not read values** without the 256-bit key, which exists only as the 24 recovery words and as the wrapped copy on each set-up device.

## What an attacker with a set-up device can do

The device profile holds the key wrapped with the passphrase. Someone with the disk can guess the passphrase offline, one scrypt evaluation per guess. Disk encryption and a passphrase of four or more random words are the defence.

## What an attacker who can modify the file can do

Sealing a value needs only the public key, so anyone who can write the file can produce a valid sealed value, change a URL or a username, delete an entry or put an old copy back. The seal is what tells: each entry carries a keyed hash of its name, descriptive fields and value, and the header carries one of the list of sealed entries with a version number. The key of the seals is derived from the private key, so only an unlocked app can make them. Each device also keeps the last copy of the file it trusted.

When the vault is unlocked, and whenever the file changes while it is open, the app checks the seals. What nobody with the key signed is shown as a list of entries added, changed or removed; nothing is handed to a program and nothing can be edited until the person accepts each difference or puts the entry back as that device last trusted it.

- **Not replace a value, a URL or a username unnoticed.** The entry is shown as changed and can be put back.
- **Not delete an entry unnoticed** on a device that has opened the vault before: it is shown as removed and can be put back.
- **Not put an old copy back unnoticed** on a device that saw a later one: the version number is lower than the one the device remembers.
- **Add an entry, which then waits.** An entry without a seal is what `fox set --generate` and `fox import` write while the vault is locked. It is listed for the person to confirm and is not used before that.

What the seal does not give:

- **A device being set up has nothing to compare with.** It accepts any copy whose seals hold, including an old one, and if the header's seal is broken it can say that entries may be missing but not which. A file with no seal at all is taken for a vault from before version 0.2 and sealed as it is, with a notice saying so: on a new device, that notice is the only sign that seals were stripped.
- **It is not a signature.** Every device that holds the key can make seals. The seal says "someone with the key", not which device.
- **Free comments and the order of entries are not covered**, nor is the list of empty folders.
- **Version 0.1 does not keep seals.** A vault saved by it comes back without them, and version 0.2 then shows every difference for review.
- **Not move a sealed value under another name.** The name is bound inside the ciphertext; the app reports the entry as damaged.
- **Not silently replace the key.** The public key is pinned on each machine at unlock. The command refuses to seal to a different key, and the app locks if the header changes while it is open. A file whose key differs from the pinned one is not offered the passphrase or the recovery words: the app says the key was replaced, and offers to put back the copy that device trusted (the file found is set aside, not deleted), to open another vault, or, if the person put the file there themselves, to use it.

## The agent boundary

`fox run` exists so an AI agent or a script can use a secret without the secret entering its context or its logs.

What holds:

- No request on the local pipe returns a value, to the `fox` command or to anything else that connects. The pipe returns names, lengths, dates and the output of programs.
- **The app starts the program.** `fox run` sends the arguments, the folder and the environment of the caller; the app starts the program with the values in its environment and sends back what it wrote. The values never enter the `fox` process or the process that called it. (Up to version 0.1 the values were sent to whoever asked on the pipe, and that process started the program.)
- Nothing is started silently. The window shows the command line, the file that will be started, the folder and the entries requested, and the person allows it once, allows it from then on, or denies it.
- "From then on" means the same program file, the same arguments one by one, the same folder and the same entries. Requests allowed by version 0.1 are not carried over.
- `run` is refused while the vault is locked or **Agent access** is off. Every request is recorded with its command line.
- Sealed values found in the program's output are replaced with `[NAME]` before the output leaves the app.
- If the caller goes away (closed terminal, Ctrl+C), the program is ended, and so is everything it started: a job object on Windows, a process group on Linux. A program that moves itself to another group on purpose escapes this on Linux.
- **The command does not replace or delete what exists.** `fox set` on an existing entry, `fox import --replace` and `fox rm` are requests to the app: the window names the entries, the person allows or denies, every time, and the app makes the change, seals it and records it. With the app closed or locked they are refused.
- Creating an entry through the app is asked as well, every time, and recorded: what the app adds is sealed as the owner's. With the app closed or locked, the command can still add a new entry to the file; it carries no seal and waits for the person at the next unlock.

What does not hold:

- **A program that was allowed is trusted with what it received.** It can encode its output to avoid masking, or write the values to a file or the network. The prompt shows a command line, not what the program will do.
- **Allowing a command from then on trusts the files it runs.** `python job.py` is allowed as a command line; whoever can edit `job.py`, or the program file itself, decides what runs with the values next time. Use it only for programs the agent cannot change.
- **The vault is a text file.** Whoever can run the command can also edit or delete lines in the file. That is not prevented; the seal finds it, and the device's trusted copy can put the entry back.
- **An entry is an environment variable.** One named `PYTHONPATH` or `NODE_OPTIONS` changes what the program it is handed to loads. A request names its entries one by one (there is no way to ask for the whole vault), and the window shows them.
- **The rest of the environment comes from the caller.** The variables that decide what code is loaded or found (`PATH`, `PYTHONPATH`, `PYTHONSTARTUP`, `NODE_OPTIONS`, `LD_PRELOAD` and the like) are part of what "from then on" allows, and the unusual ones are named in the prompt: a request that comes with different ones is asked again. Any other variable is passed as it comes and is not shown, so a program that takes, say, the address of its server from the environment can be pointed elsewhere by whoever asks.
- **The prompt can be answered by anything that controls the screen.** Malware running as the user can click.
- The activity list lets the owner see what ran, allowed or denied.

The boundary protects against accidental disclosure: a value pasted into a chat, echoed in a log, committed to a repository. It is not a sandbox. Keep agent access off when it is not needed.

Planned: per-entry rules (which command, which host) and a mode where the app performs the HTTP request itself, so the value never enters a process the agent controls.

## The local pipe

Windows: named pipe `\\.\pipe\foxlocker-<user>`, created with `FILE_FLAG_FIRST_PIPE_INSTANCE` and remote clients rejected. Other local users cannot send requests under the default pipe ACL. Linux: a socket with mode `0600` in the session's own folder (`$XDG_RUNTIME_DIR`), or in the app's folder where a system has none. Only the owner can enter either folder, so the socket is out of reach even before it is given its mode. It is never placed in `/tmp`.

## The app

- The webview runs under a Content-Security-Policy with no inline or evaluated scripts and no network access.
- A value is sent to the webview only when the person presses **Show**. Copy is done on the Rust side.
- Clipboard: cleared after the configured time if unchanged. On Windows a secret is kept out of the clipboard history and of cloud sync. On Linux it carries the hint that clipboard managers with a history look for (`x-kde-passwordManagerHint`); a manager that ignores the hint keeps what it saw.
- On Linux a new file is readable by every account of the machine unless it is made otherwise. The app's folder (`~/.config/foxlocker`), this computer's key, the settings, the record of what was run and the vault file are created for their owner only (`0700` for folders, `0600` for files). A Windows profile is private already.
- The app and the command hold the vault while they read, change and write it, so two of them never undo each other's change, and the app refuses to save over a file that was written since it read it. Files are flushed to the disk before they replace the old ones. A sync client or an editor does not take part in this: what they write is found by the seal.
- The unlocked private key is held in process memory until lock, auto-lock or exit. Memory is not locked against swapping.
- What the Rust side holds only for a moment is overwritten when it is done with it: the passphrase and the recovery words as typed, a value or a note opened to be copied, sealed again or handed to a program, a generated value, and the app's copy of what a program received. This shortens how long a secret can be found in a memory dump or a crash report. It does not reach the copies other code makes: the window (a passphrase typed, a value shown), the channel between the window and the Rust side, the clipboard, the encryption library's own working memory, and the environment of a program that was started.
- Malware running as the user while the vault is unlocked can read it. No password manager changes this.

## Testing a login on its site

This is the one place where the app sends a secret over the network.

- It happens only when the person asks: **Test on the site** in the window, or `fox verify` allowed in the window. The window names the site first.
- The username and password go to the site written in the entry, and nowhere else: over TLS with certificate verification (plain http only for `localhost`), with redirects refused, one attempt per request. No third party is involved.
- It is done only for services whose sign-in is known to the app: n8n (recognised by its public settings, then its own sign-in address) and sites that ask for HTTP Basic authentication. For any other site the app answers that it cannot test and sends no secret.
- An entry whose site was changed by someone who can modify the vault file would send the password to that site. Such a change is shown for review before the vault can be used, like any change made without the key.
- A refused test counts as a failed sign-in on the account. The app does not repeat it.
- The result is written in the entry (`checked`), under the entry's seal. `fox verify` returns the result, never the value.

## Importing from another app

- The export of a browser or of Bitwarden is a file with every password in clear. It is the weakest moment of moving to any password manager: until it is deleted, anything that can read the person's files can read it.
- The app reads the file, not the `fox` command and not the webview. The window is given titles, usernames, sites, dates and lengths; the `fox` command is given the names of the entries that were made.
- What was read waits in the app's memory until the person imports or cancels, and is dropped when the vault locks.
- From 1Password there is no file: the app starts 1Password's command-line tool (`op`), found on the `PATH`, and reads what it prints. 1Password asks the person to allow that. A program named `op` planted earlier on the `PATH` would be started instead; it would receive nothing from the vault, and what it printed would be shown for review like any import.
- Importing only adds. An entry the vault already has for the same site and username is left alone, whatever the window sends.
- The export is deleted when the import ends, unless the person asks to keep it. Deleting removes the file; it does not overwrite the disk blocks it used, which no program can promise on an SSD.
- Passwords that lost to the chosen one are kept in the entry's note, which is sealed with the value.

## Git sync

Optional. The app runs the machine's `git` against one private repository.

- The repository must refuse anonymous access; a public one is rejected at connection time.
- The access token is passed to Git's credential helper and is not written to any file of this program.
- Commit messages contain entry names. The repository host sees names, titles, usernames, URLs and the full history of ciphertexts.
- History is permanent. If the passphrase is ever exposed, every past version can be opened; changing the passphrase does not re-encrypt history. Rotate the stored secrets themselves.
- History also gives what the file alone lacks: a record of deletions and substitutions.
- When two devices changed the vault apart, the app joins the two copies entry by entry instead of leaving it to Git's line merge. If both copies carry valid seals the result is sealed; if the other copy does not, what came from it is shown for review.

## Recovery

The recovery key is the raw age identity. Whoever holds it and the file can read everything. Store it offline, away from the file.

## Reporting

Open an issue for anything that is not sensitive. For a vulnerability, use GitHub's private security advisory on this repository.
