# FoxLocker

**English** · [Português](README.pt-BR.md)

A password manager that lives on your own computer. No account, no subscription, nothing sent to anyone.

![FoxLocker](docs/en/main.png)

## What you get

- **One passphrase opens everything.** You remember one phrase. FoxLocker keeps all the other passwords.
- **Your passwords stay with you.** They are saved in a locked file on your computer. There is no FoxLocker server and no account to create.
- **A paper backup.** FoxLocker gives you 24 words to write on paper. They bring everything back if the computer breaks or you forget the passphrase.
- **Free.** No plans, no ads. The code is public.

## Download

1. Click **[Download FoxLocker for Windows](https://github.com/motascientist/foxlocker/releases/latest/download/foxlocker.exe)**.
2. Open the file you downloaded. There is nothing to install.
3. The first time, Windows shows a blue warning, because the app is new and not registered with Microsoft. Click **More info**, then **Run anyway**.

Works on Windows 10 and 11.

## First time: about 5 minutes

![First time: download and open, create a vault, choose a passphrase, write the 24 words on paper, save your first password](docs/en/guide-first-time.png)

### 1. Open FoxLocker

Download it and open it, as described above.

### 2. Click **Create a vault**

The vault is the locked file that will hold your passwords.

![The first screen, with the Create a vault button](docs/en/welcome.png)

### 3. Choose where to save it and a passphrase

1. Click **Choose where to save** and pick a folder. Your Documents folder is fine.
2. Type a passphrase: a few words you will remember. **Suggest** picks six random words for you.
3. Type it again and click **Create vault**.

The passphrase is the one thing you will type every day. Nobody can reset it for you, so choose something you will not forget.

![New vault: where to save and the passphrase](docs/en/create.png)

### 4. Write the 24 words on paper

FoxLocker shows 24 words, only once. Write them on paper, in order, and keep the paper somewhere safe, away from the computer. Then tick **I wrote the words down and stored them**.

You will need them in two situations: on a new computer, and if you forget the passphrase.

![The 24 recovery words](docs/en/recovery-words.png)

### 5. Save your first password

1. Click **New**.
2. Fill in **Title** (for example, "Email"), **Username** and **Password**. **Generate** creates a strong password for you.
3. Click **Save**.

The same form saves two other things, chosen at the top: an **API token** and a **Secure note**, which is any private text.

![New entry](docs/en/new.png)

## Every day

![Every day: open and type the passphrase, find the entry, click copy, paste](docs/en/guide-every-day.png)

1. **Open FoxLocker and type your passphrase.** The chains turn for about a second and the vault opens.
2. **Find the entry.** Type part of its name in **Search** and click it.
3. **Click the copy icon next to the password.** The eye icon shows the password on the screen for 30 seconds.
4. **Paste it where you need it**, with Ctrl+V.

FoxLocker clears the copied password after 30 seconds and locks itself after 5 minutes without use. Both times can be changed in **Settings**.

| The lock screen | An entry, with the password shown |
|---|---|
| ![Lock screen](docs/en/lock.png) | ![An entry](docs/en/revealed.png) |

To keep things tidy, click **New folder** in the left column. To move an entry, click **Edit** and pick another folder.

## Keep a copy somewhere safe

Your vault is one file. If the computer breaks and there is no copy of that file, the passwords are gone. Choose one of these:

| Where | How |
|---|---|
| **A cloud folder** (the simplest) | When you create the vault, save it inside your Google Drive, OneDrive or Dropbox folder. The file is locked, so the cloud service cannot read your passwords. |
| **A pendrive** | Copy the vault file to it from time to time. |
| **GitHub** (automatic, for people who already use it) | Create an empty **private** repository. In FoxLocker, open **Settings → GitHub sync**, type `owner/name` and click **Connect**. From then on every change is saved there by itself. It needs Git installed; the [technical notes](docs/technical.md#github-sync) have the details. |

Did you already create the vault somewhere else? Close FoxLocker, move the file into the cloud folder and open FoxLocker again. It says **Vault not found**: click **Open another vault** and pick the file.

## A new computer

![New computer: download, tell where the vault file is, type the 24 words, choose a passphrase for this computer](docs/en/guide-new-computer.png)

1. **Download FoxLocker on the new computer and open it.**
2. **Tell it where your vault is.**
   - On GitHub: click **Use a GitHub repository**, type `owner/name` and connect.
   - In a cloud folder or on a pendrive: click **Open an existing vault** and pick the file.
3. **Type the 24 words from your paper.** FoxLocker shows a screen called **New computer**.
4. **Choose a passphrase for this computer** and click **Set up this computer**.

The passphrase of the old computer does not work on the new one, on purpose: a copy of your file is useless to anyone who does not have the paper.

![The New computer screen](docs/en/new-computer.png)

## If something goes wrong

| What happened | What to do |
|---|---|
| I forgot the passphrase | On the lock screen, click **Use the recovery words**, type the 24 words and choose a new passphrase. |
| My computer broke or was stolen | Follow **A new computer**, with your copy of the vault file. Whoever has the old computer still needs your passphrase to open anything. |
| I lost the paper with the 24 words | While you can still open the vault, go to **Settings → Show the recovery words** and write them down again. |
| I lost the passphrase **and** the 24 words | The vault cannot be opened, by you or by anyone else. There is no back door and nobody to call. |
| Windows says the file may be dangerous | It says so about every new app whose author did not buy a certificate. Click **More info**, then **Run anyway**. |
| I do not want the chains or the sound | **Settings → When the vault opens**: choose **Chains, no sound** or **Nothing**. |

## Common questions

**Is it safe?**
Each password is encrypted on your computer before it is saved, and the key that opens the file is never stored inside the file. The code is public, so anyone can check it. It has not yet been reviewed by an independent security company. The details are in [SECURITY.md](SECURITY.md).

**Does it need the internet?**
No. FoxLocker connects to nothing, unless you turn on the GitHub copy.

**Does it type passwords into the browser for me?**
No. You copy the password in FoxLocker and paste it on the website.

**Does it work on a phone or a Mac?**
Not yet. Windows only.

**What does it cost?**
Nothing.

## For developers and AI agents

The technical side is in [docs/technical.md](docs/technical.md): the file format, the encryption, the `fox` command that lets scripts and AI agents use a secret without reading it, and how to build the app. The security model is in [SECURITY.md](SECURITY.md), and [AGENTS.md](AGENTS.md) has instructions to paste into an agent's context.

## License

MIT. Fonts: Instrument Sans and JetBrains Mono (SIL OFL). Icons: Lucide (ISC). Brand marks: Simple Icons (CC0); they are trademarks of their owners and are shown only to identify entries.
