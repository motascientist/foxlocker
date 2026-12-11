# FoxLocker

<p>
<img src="docs/flags/us.svg" width="18" alt=""> <b>English</b> ·
<a href="README.pt-BR.md"><img src="docs/flags/br.svg" width="18" alt=""> Português</a> ·
<a href="README.es.md"><img src="docs/flags/es.svg" width="18" alt=""> Español</a> ·
<a href="README.fr.md"><img src="docs/flags/fr.svg" width="18" alt=""> Français</a> ·
<a href="README.de.md"><img src="docs/flags/de.svg" width="18" alt=""> Deutsch</a> ·
<a href="README.ru.md"><img src="docs/flags/ru.svg" width="18" alt=""> Русский</a> ·
<a href="README.zh-CN.md"><img src="docs/flags/cn.svg" width="18" alt=""> 简体中文</a> ·
<a href="README.ja.md"><img src="docs/flags/jp.svg" width="18" alt=""> 日本語</a> ·
<a href="README.ko.md"><img src="docs/flags/kr.svg" width="18" alt=""> 한국어</a>
</p>

A password manager that lives on your own computer. No account, no subscription, nothing sent to anyone.

![FoxLocker](docs/en/main.png)

## What you get

- **One passphrase opens everything.** You remember one phrase. FoxLocker keeps all the other passwords.
- **Your passwords stay with you.** They are saved in a locked file on your computer. There is no FoxLocker server and no account to create.
- **A paper backup.** FoxLocker gives you 24 words to write on paper. They bring everything back if the computer breaks or you forget the passphrase.
- **Free.** No plans, no ads. The code is public.

## Download

### Windows

1. Click **[Download FoxLocker for Windows](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker.exe)**.
2. Open the file you downloaded. There is nothing to install.
3. The first time, Windows shows a blue warning, because the app is new and not registered with Microsoft. Click **More info**, then **Run anyway**.

Works on Windows 10 and 11.

### Linux

- **Ubuntu, Debian, Linux Mint and relatives:** download **[foxlocker_amd64.deb](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker_amd64.deb)** and open it, or run `sudo apt install ./foxlocker_amd64.deb` in the folder where it was saved. It installs the app and the `fox` command.
- **Any other distribution:** download **[FoxLocker-x86_64.AppImage](https://github.com/motascientist/foxlocker/releases/latest/download/FoxLocker-x86_64.AppImage)**, allow it to run (`chmod +x FoxLocker-x86_64.AppImage`) and open it.

Works on 64-bit Intel/AMD systems from Ubuntu 22.04 or Debian 12 on. The copy on GitHub needs Git installed.

## First time: about 5 minutes

![First time: about 5 minutes](docs/en/guide-first-time.png)

### 1. Open FoxLocker

Download it and open it, as described above.

### 2. Click **Create a vault**

The vault is the locked file that will hold your passwords.

![Click **Create a vault**](docs/en/welcome.png)

### 3. Choose where to save it and a passphrase

1. Click **Choose where to save** and pick a folder. Your Documents folder is fine.
2. Type a passphrase: a few words you will remember. **Suggest** picks six random words for you.
3. Type it again and click **Create vault**.

The passphrase is the one thing you will type every day. Nobody can reset it for you, so choose something you will not forget.

![Choose where to save it and a passphrase](docs/en/create.png)

### 4. Write the 24 words on paper

FoxLocker shows 24 words, only once. Write them on paper, in order, and keep the paper somewhere safe, away from the computer. Then tick **I wrote the words down and stored them**.

You will need them in two situations: on a new computer, and if you forget the passphrase.

![Write the 24 words on paper](docs/en/recovery-words.png)

### 5. Save your first password

1. Click **New**.
2. Fill in **Title** (for example, "Email"), **Username** and **Password**. **Generate** creates a strong password for you.
3. Click **Save**.

The same form saves two other things, chosen at the top: an **API token** and a **Secure note**, which is any private text.

![Save your first password](docs/en/new.png)

## Every day

![Every day](docs/en/guide-every-day.png)

1. **Open FoxLocker and type your passphrase.** The chains turn for about a second and the vault opens.
2. **Find the entry.** Type part of its name in **Search** and click it.
3. **Click the copy icon next to the password.** The eye icon shows the password on the screen for 30 seconds.
4. **Paste it where you need it**, with Ctrl+V.

FoxLocker clears the copied password after 30 seconds and locks itself after 5 minutes without use. Both times can be changed in **Settings**.

| The lock screen | An entry, with the password shown |
|---|---|
| ![The lock screen](docs/en/lock.png) | ![An entry, with the password shown](docs/en/revealed.png) |

To keep things tidy, click **New folder** in the left column. To move an entry, click **Edit** and pick another folder.

## Bring your passwords from Chrome or Bitwarden

You do not have to type again what another app already keeps. FoxLocker reads the file that app exports.

1. **Export from the other app.** Chrome, Edge, Brave or Firefox: in the browser's password settings, choose **Export passwords**. Bitwarden: **Tools → Export vault**, format `.json`, with no password on the file.
2. **In FoxLocker, open Settings → Import passwords** and click **Choose the exported file**.
3. **Read the list.** Lines for the same site and username become one entry. If the same account came with different passwords, FoxLocker keeps the newest when the file says the dates, and asks you to choose when it does not. What the vault already has is left as it is.
4. **Click Import.** The passwords that were not chosen are not lost: they stay in the note of the entry.

![Bring your passwords from Chrome or Bitwarden](docs/en/import.png)

**1Password** needs no file. With its command-line tool (`op`) installed, click **Fetch from 1Password** in the same place: 1Password asks you to allow it, and the same list opens.

The exported file holds your passwords in clear text. FoxLocker deletes it when it finishes, unless you untick that. Changed your mind? **Settings → Undo the last import** takes everything back, as long as nothing else was changed since.

With an AI agent, the agent runs `fox import <file> --from chrome` (or `bitwarden`). The same list opens in FoxLocker for you to confirm, and the agent learns only the names of what entered.

## Find the logins that no longer work

A vault filled over the years collects passwords that were changed somewhere else. Each login shows whether it was checked: **Works**, **Does not work** or **Never checked**.

- **Open the login and click Test on the site.** FoxLocker says which site it will connect to, tries to sign in once and writes the result in the entry.
- **That works for the sites whose sign-in FoxLocker knows** (today: n8n, and sites behind HTTP Basic authentication). For any other site it sends nothing and asks you instead: sign in yourself and answer **Yes** or **No**.
- **Use the filter above the list** to see only the logins never checked, the ones that do not work, or the **repeated** ones: two entries for the same site and username, of which one is usually stale.

![Find the logins that no longer work](docs/en/checked.png)

Changing the password or the username of an entry clears its mark. With an AI agent: `fox verify NAME` asks you in the window and tells the agent only the result.

## Keep a copy somewhere safe

Your vault is one file. If the computer breaks and there is no copy of that file, the passwords are gone. Choose one of these:

| Where | How |
|---|---|
| **A cloud folder** (the simplest) | When you create the vault, save it inside your Google Drive, OneDrive or Dropbox folder. The file is locked, so the cloud service cannot read your passwords. |
| **A pendrive** | Copy the vault file to it from time to time. |
| **GitHub** (automatic, for people who already use it) | Create an empty **private** repository. In FoxLocker, open **Settings → GitHub sync**, type `owner/name` and click **Connect**. From then on every change is saved there by itself. It needs Git installed; the [technical notes](docs/technical.md#github-sync) have the details. |

Did you already create the vault somewhere else? Close FoxLocker, move the file into the cloud folder and open FoxLocker again. It says **Vault not found**: click **Open another vault** and pick the file.

## A new computer

![A new computer](docs/en/guide-new-computer.png)

1. **Download FoxLocker on the new computer and open it.**
2. **Tell it where your vault is.**
   - On GitHub: click **Use a GitHub repository**, type `owner/name` and connect.
   - In a cloud folder or on a pendrive: click **Open an existing vault** and pick the file.
3. **Type the 24 words from your paper.** FoxLocker shows a screen called **New computer**.
4. **Choose a passphrase for this computer** and click **Set up this computer**.

The passphrase of the old computer does not work on the new one, on purpose: a copy of your file is useless to anyone who does not have the paper.

![A new computer](docs/en/new-computer.png)

## With an AI agent

FoxLocker can let an AI agent, such as Claude Code, use a password or a token without ever seeing it. The agent asks, **you click a button to allow it**, and the value goes straight to the program that needs it.

![With an AI agent](docs/en/guide-agent.png)

1. **Download [`fox.exe`](https://github.com/motascientist/foxlocker/releases/latest/download/fox.exe)** and save it in a folder the agent's terminal can reach, for example next to your project. It is the small command the agent uses to ask.
2. **Turn on Agent access**, the switch at the bottom of the left column in FoxLocker. It starts off.
3. **Tell the agent how to ask.** Paste the text of [AGENTS.md](AGENTS.md) into the agent's instructions.
4. **When the agent needs a secret, FoxLocker shows a window** with the command it wants to run and the entries it asks for. Click **Allow once**. **Always allow this command** stops asking for that same command, and **Deny** hands nothing over.
5. **FoxLocker runs the command with the value.** The value never reaches the agent or its terminal: if the program prints it, it shows as `[NAME]`.

Why the button exists: nothing leaves the vault unless a person at the screen says yes. The agent can see the names of your entries, never their values. If nobody answers within two minutes the request is denied, and every request is listed under **Activity**.

The agent can also ask to add, replace or delete an entry. FoxLocker asks you every time, and nothing changes unless you allow it.

![With an AI agent](docs/en/approve.png)

FoxLocker has to be open and unlocked. The commands the agent can use are in the [technical notes](docs/technical.md#scripts-and-ai-agents).

On Linux the `fox` command comes with the `.deb`. With the AppImage, download [`fox`](https://github.com/motascientist/foxlocker/releases/latest/download/fox-linux-x86_64), allow it to run (`chmod +x`) and put it in a folder of your `PATH`.

## If something goes wrong

| What happened | What to do |
|---|---|
| I forgot the passphrase | On the lock screen, click **Use the recovery words**, type the 24 words and choose a new passphrase. |
| My computer broke or was stolen | Follow **A new computer**, with your copy of the vault file. Whoever has the old computer still needs your passphrase to open anything. |
| I lost the paper with the 24 words | While you can still open the vault, go to **Settings → Show the recovery words** and write them down again. |
| I lost the passphrase **and** the 24 words | The vault cannot be opened, by you or by anyone else. There is no back door and nobody to call. |
| Windows says the file may be dangerous | It says so about every new app whose author did not buy a certificate. Click **More info**, then **Run anyway**. |
| I do not want the chains or the sound | **Settings → When the vault opens**: choose **Chains, no sound** or **Nothing**. |
| FoxLocker says the vault changed outside it | Something was added, changed or removed without the app: another computer, the `fox` command while the app was closed, an edit by hand, or someone who can reach the file. If it was you, click **Confirm**. Tick **Undo** on anything you do not recognise, and that entry goes back to how this computer last saw it. |
| FoxLocker says this is not the vault this computer knows | The key inside the file was replaced, so it is no longer your vault. Click **Put back the copy this computer trusted**. That screen never asks for your passphrase or your 24 words; do not type them anywhere because of it. |

## Common questions

**Is it safe?**
Each password is encrypted on your computer before it is saved, and the key that opens the file is never stored inside the file. The code is public, so anyone can check it. It has not yet been reviewed by an independent security company. The details are in [SECURITY.md](SECURITY.md).

**Does it need the internet?**
No. FoxLocker connects only when you ask for it: for the GitHub copy, and when you click **Test on the site**, which talks to that one site.

**Does it type passwords into the browser for me?**
No. You copy the password in FoxLocker and paste it on the website.

**Does it work on a phone or a Mac?**
Not yet. Windows and Linux only.

**What does it cost?**
Nothing.

## For developers

The technical side is in [docs/technical.md](docs/technical.md): the file format, the encryption, every `fox` command and how to build the app. The security model is in [SECURITY.md](SECURITY.md).

## License

MIT. Fonts: Instrument Sans and JetBrains Mono (SIL OFL). Icons: Lucide (ISC). Flags: flag-icons (MIT). Brand marks: Simple Icons (CC0); they are trademarks of their owners and are shown only to identify entries.
