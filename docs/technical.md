# FoxLocker: technical notes

[← Back to the guide](../README.md) · [Português](technical.pt-BR.md)

How FoxLocker is built, for people who want to check it, script it or compile it. Using the app needs none of this.

## Design

- **One file.** `vault.fox.env` is a dotenv-shaped text file. Without the key it is ciphertext.
- **Sealed per value.** Each value is encrypted with [age](https://age-encryption.org) to a post-quantum hybrid key (ML-KEM-768 + X25519).
- **The key does not travel.** The file carries only the public key. Each computer keeps the private key in its own profile, wrapped with that computer's passphrase. A copy of the file gives an attacker nothing to guess against.
- **24 recovery words.** The key written as a BIP-39 phrase. Asked once on every new computer, and if the passphrase is forgotten.
- **Readable structure.** Entry names, titles, usernames and folders are plain text. A person or an agent can review a diff or reorganise the file without unlocking anything.
- **Use without reading.** `fox run --only NAME -- <command>` hands values to a program, after you allow it in the window. The command cannot print a secret.
- **No server, no account.** The app connects only when asked: with sync on, `git` to your own repository; and when you test a login, one sign-in attempt on that login's own site.

## GitHub sync

Needs [Git](https://git-scm.com) installed on the computer.

The vault stays in the folder where you put it: that folder becomes the checkout of the repository, and every vault file in it (`*.fox.env`) travels together. Started from the first screen, with no vault yet, the repository goes to `Documents\<name>`.

1. Create an **empty private repository** on GitHub.
2. In the app: **Settings → GitHub sync** (or **Use a GitHub repository** on the first screen).
3. Type `owner/name`. Leave the token empty if Git on this computer already reaches GitHub; otherwise paste a token (classic: scope `repo`; fine-grained: *Contents, read and write*, for that repository only).

From then on every change is a commit, pushed in the background. Public repositories are refused. The token goes to the system credential store, not to a file.

| Connect | Settings |
|---|---|
| ![GitHub](en/github.png) | ![Settings](en/settings.png) |

## Scripts and AI agents

`fox` (`fox.exe` on Windows) is a separate download, next to the app on the [release page](https://github.com/motascientist/foxlocker/releases/latest). It talks to the running app; the values never reach the terminal.

```
fox ls                          names and descriptions, never values
fox run --only A,B -- python job.py   run with entries A and B in the environment
fox set API_KEY --generate      create a random value (works locked); replacing one is asked in the app
fox rm API_KEY                  delete an entry, after the person allows it in the app
fox set API_KEY                 open the app so a person types the value
fox import .env --group API     seal every KEY=VALUE of a dotenv file
fox import passwords.csv --from chrome   bring in a browser or Bitwarden export; the app reads it and the person confirms
fox import --from 1password [--item NAME]   fetch logins from 1Password through its op tool; no file
fox check API_KEY               filled? length and date
fox verify MAIL                 try the login once on its own site, after the person allows it; prints the result
fox status                      app running, unlocked, agent access on
```

`run` works while the app is unlocked and **Agent access** is on. The app starts the command itself, in the caller's folder and with the caller's environment, and sends its output back to `fox`; the values never pass through the terminal's process. Before a command is started, the window shows the command line, the program file, the folder and the entries it asks for: **Allow once**, **Always allow this command** or **Deny**. Each use is listed under **Activity**. Values that show up in the program's output are replaced with `[NAME]`.

| Approval | Activity |
|---|---|
| ![Approval](en/approve.png) | ![Activity](en/activity.png) |

[AGENTS.md](../AGENTS.md) has instructions to paste into an agent's context.

## The file

```
#!foxlocker 1
#!recipient age1pq1…
#!folder Infrastructure
#!seal 12 m7Yc…

## Infrastructure

#: kind = token
#: title = DNS provider API
#: expires = 2027-06-30
#: updated = 2026-12-07T18:02:11Z
#: seal = 4pQ0…
DNS_API_TOKEN=sealed:YWdlLWVuY3J5cHRpb24ub3JnL3YxCi0+IG1sa2VtNzY4eDI1NTE5…
```

The values are standard age ciphertexts (base64, unpadded) holding `{"n": name, "v": value}`. The `seal` lines are the seal: an HMAC-SHA-256 of each entry (name, fields and value) and, in the header, of the list of sealed entries with a version number. The key of the seals is derived from the private key, so only the unlocked app can make them. What was changed, removed or added outside the app is shown for review at unlock. The 24 words are the BIP-39 form of the 32-byte age identity. Opening a vault with the reference `age` tool instead of this app follows from that, but has not been verified yet.

## Security

Windows and Linux are the tested platforms. On Windows the tests drive the whole window; on Linux they cover the library, the command against the running app, and a walk through the window on a virtual screen. **The code has not had an independent security review.** Read [SECURITY.md](../SECURITY.md) for what the design protects and what it does not, before trusting it with anything that matters.

## Build

Requires Rust and Node.js. On Linux also the libraries of the window: `libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev build-essential pkg-config` (Debian and Ubuntu names).

```
npm install
npm run build                           # desktop app -> target/release/foxlocker
cargo build --release -p foxlocker-cli  # command     -> target/release/fox
```

Tests:

```
cargo test -p foxlocker-core -p foxlocker-cli
cargo build -p foxlocker -p foxlocker-cli && cargo build -p foxlocker-core --examples
python tests/e2e.py     # command <-> app, hidden window
python tests/gui.py     # the real window over the WebView2 debugging port (Windows)
```

On Linux `tests/e2e.py` needs a screen; a virtual one will do: `dbus-run-session -- xvfb-run -a python3 tests/e2e.py`.

The Linux release (`.deb`, AppImage and an archive with the two programs) is built in a container based on Ubuntu 22.04, the oldest system it is promised to run on:

```
packaging/linux/build.sh    # needs Docker; leaves the files in dist/linux/
```

Where things are kept: `%APPDATA%\foxlocker` on Windows, `~/.config/foxlocker` on Linux (`FOX_HOME` overrides both).

Linux notes:

- The `.deb` installs the package `fox-locker`: `sudo apt remove fox-locker` takes it out. The vault and `~/.config/foxlocker` stay.
- An AppImage needs FUSE to mount itself. Where there is none, run it with `--appimage-extract-and-run`.
- If the window stays blank on a machine with an NVIDIA card, start it with `WEBKIT_DISABLE_DMABUF_RENDERER=1`. It is a known problem of the system's web view, not of the app.
- A GitHub token is kept by Git's credential helper. A system with none (a fresh Linux often has none) is told so when connecting: set one up, for example with the GitHub CLI (`gh auth login`, then `gh auth setup-git`), and connect with the token field empty.
