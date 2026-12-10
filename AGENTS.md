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

## Do not

- Do not write commands whose purpose is to display a value (`fox run -- env`, `printenv`, `echo $NAME`).
- Do not copy values into files, commit messages, logs or chat.
- Do not edit `sealed:` payloads, `seal` lines or the `#!` header lines of the vault file by hand.
- Anything you add or change in the vault (with `fox set`, `fox import`, or by editing titles, groups and plain values as text) carries no seal. The person is shown the change in the app and has to confirm it; until then `fox run` is refused. Say so, and wait.
