# Instructions for AI agents

Secrets for this machine live in a FoxLocker vault. You work with entry names. You never read, print or ask for a value.

## Find what exists

```
fox ls            # names, titles, usernames; grouped
fox ls --json
fox status        # is the app unlocked, is agent access on
```

## Run code that needs secrets

```
fox run --only API_KEY -- python scripts/job.py
fox run --only DATABASE_URL,API_KEY -- node deploy.mjs
```

Each named entry becomes an environment variable with the entry's name. Read it in code with `os.environ["NAME"]` or the equivalent. Name only what the program needs.

The first time a command asks for a set of entries, the person is asked to allow it in the app window. The command waits for the answer. If it is denied, stop and say so.

If `run` answers that the vault is locked or agent access is off, tell the person and wait. Do not look for another way to obtain the value.

## Add or change an entry

```
fox set NAME --title "Service — purpose" --group "Group"   # the person types the value in the app
fox set NAME --generate                                     # a new random value, sealed immediately
fox set NAME --plain "not-a-secret"                         # hosts, URLs, ids
fox check NAME                                              # filled? length and date
```

Names are `A-Z`, `0-9` and `_`. Renaming is done in the app, because the name is bound into the sealed value.

With the app open and unlocked, a new entry is made by the app and can be used right away.

Replacing or deleting an entry that exists (`fox set` on it, `fox import --replace`, `fox rm NAME`) asks the person in the app window, every time. The command waits for the answer. If it is denied, stop and say so.

With the app closed or locked, only new entries can be added. They wait for the person to confirm them at the next unlock; until then `fox run` is refused. Replacing and deleting are refused: ask the person to open the app.

## Bring passwords in from another app

```
fox import "C:\path\Chrome Passwords.csv" --from chrome      # also: edge, brave, firefox
fox import bitwarden_export.json --from bitwarden
fox import --from 1password                                   # every login; no file
fox import --from 1password --item "Item name"                # one item
```

For 1Password there is no file: the FoxLocker app asks 1Password's own tool (`op`), and 1Password asks the person to allow it. Do not run `op` yourself to read an item.

The person exports the file from the other app and tells you where it is. Do not open, read or copy that file: it holds every password in clear. Pass its path to `fox import --from`; the FoxLocker app reads it and shows the person the list of what would enter. The command waits while they review it, then prints the names of the new entries. The export is deleted afterwards unless you pass `--keep-file`.

Entries the vault already has for the same site and username are left alone. If the person cancels, stop and say so.

## Check whether a login still works

```
fox verify NAME
```

The app asks the person, then tries to sign in once on the site written in the entry and marks the entry. You are told the result: accepted, refused, accepted with a second factor asked, or that the site cannot be tested. Exit code 0 means it works, 1 means the site refused it, 2 means nothing was learned. Do not repeat a refused test: each one is a failed sign-in on that account. Do not try a password yourself with another tool.

## Do not

- Do not read a password export yourself to "check" it. `fox import --from` is the only thing that touches it.

- Do not write commands whose purpose is to display a value (`fox run -- env`, `printenv`, `echo $NAME`).
- Do not copy values into files, commit messages, logs or chat.
- Do not edit `sealed:` payloads, `seal` lines or the `#!` header lines of the vault file by hand.
- Do not work around a refusal by editing the vault file as text. An edit made outside the app carries no seal: the person is shown it and has to confirm it, and until then `fox run` is refused.
