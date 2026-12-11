"""End-to-end: the `fox` command against a hidden, pre-unlocked debug app.

    cargo build -p foxlocker -p foxlocker-cli && cargo build -p foxlocker-core --example make_vault
    python tests/e2e.py

Uses a temporary home, vault and pipe, so it never touches a real vault.
"""
import base64, json, os, pathlib, socket, subprocess, sys, tempfile, time

ROOT = pathlib.Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "debug"
EXE = ".exe" if os.name == "nt" else ""
FOX = str(BIN / f"fox{EXE}")
APP = str(BIN / f"foxlocker{EXE}")
MAKE = str(BIN / "examples" / f"make_vault{EXE}")
PASS = "correct horse battery staple"

tmp = pathlib.Path(tempfile.mkdtemp(prefix="fox-e2e-"))
vault = tmp / "vault.fox.env"
home = tmp / "home"
home.mkdir()
pipe = rf"\\.\pipe\foxlocker-e2e-{os.getpid()}" if os.name == "nt" else str(tmp / "fox.sock")
env = {**os.environ, "FOX_HOME": str(home), "FOX_VAULT": str(vault), "FOX_PIPE": pipe}
passed = 0


def fox(*args, stdin=None, cwd=None):
    r = subprocess.run([FOX, *args], env=env, capture_output=True, text=True, timeout=60, input=stdin,
                       stdin=None if stdin is not None else subprocess.DEVNULL, cwd=cwd)
    return r.returncode, r.stdout, r.stderr


class Pipe:
    """A program that talks to the app directly, without the fox command."""

    def __init__(self):
        if os.name == "nt":
            self.file = open(pipe, "r+b", buffering=0)
        else:
            self.sock = socket.socket(socket.AF_UNIX)
            self.sock.connect(pipe)
            self.file = self.sock.makefile("rwb", buffering=0)
        self.pending = b""

    def send(self, message):
        self.file.write((json.dumps(message) + "\n").encode())

    def receive(self):
        while b"\n" not in self.pending:
            chunk = self.file.read(65536)
            if not chunk:
                return None
            self.pending += chunk
        line, self.pending = self.pending.split(b"\n", 1)
        return json.loads(line)

    def everything(self):
        """Every message until the app ends the conversation, and the raw bytes of all of them."""
        messages, raw = [], b""
        while True:
            message = self.receive()
            if message is None:
                return messages, raw
            messages.append(message)
            raw += json.dumps(message).encode()
            if message.get("data"):
                raw += base64.b64decode(message["data"] + "=" * (-len(message["data"]) % 4))
            if message["result"] in ("exit", "refused"):
                return messages, raw

    def close(self):
        self.file.close()
        if os.name != "nt":
            self.sock.close()


def check(label, condition, detail=""):
    global passed
    if not condition:
        print(f"FAIL  {label}\n{detail}")
        sys.exit(1)
    passed += 1
    print(f"ok    {label}")


def start_app(agent_access, approve=True, allowed=()):
    (home / "config.json").write_text(json.dumps({"vault_path": str(vault), "agent_access": agent_access, "agent_allowed": list(allowed)}))
    dev = {"FOX_DEV_HIDDEN": "1", "FOX_DEV_PASSPHRASE": PASS, **({"FOX_DEV_APPROVE": "1"} if approve else {})}
    app = subprocess.Popen([APP], env={**env, **dev})
    # The first start of a freshly built app can take a while (antivirus scan).
    for _ in range(300):
        if fox("status")[0] == 0:
            return app
        time.sleep(0.2)
    app.kill()
    check("app starts and answers on the pipe", False)


subprocess.run([MAKE, str(vault), PASS], check=True)

# --- locked, app closed ---
code, out, err = fox("set", "API_TOKEN", "--generate", "--title", "Example API", "--group", "Tests")
check("set --generate works with the vault locked", code == 0 and "sealed" in out, out + err)
code, out, err = fox("set", "API_HOST", "--plain", "api.example.com")
check("set --plain stores a readable value", code == 0, out + err)
text = vault.read_text()
check("the file holds a sealed value and the plain one", "API_TOKEN=sealed:" in text and 'API_HOST="api.example.com"' in text)
code, out, err = fox("ls")
check("ls shows names", code == 0 and "API_TOKEN" in out and "Example API" in out, out + err)
KNOWN = "known-value-7f3a9c21"
(tmp / "known.env").write_text(f"KNOWN_SECRET={KNOWN}\n")
code, out, err = fox("import", str(tmp / "known.env"))
check("import seals a dotenv file with the vault locked", code == 0 and KNOWN not in vault.read_text(), out + err)
# Commands that write at the same moment do not undo each other.
# Each import reads the file, seals its entries and writes the file back: long
# enough for the others to do the same in between.
for batch in range(6):
    (tmp / f"batch{batch}.env").write_text("".join(f"AT_ONCE_{batch}_{n}=value-{batch}-{n}\n" for n in range(25)))
together = [subprocess.Popen([FOX, "import", str(tmp / f"batch{batch}.env")], env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) for batch in range(6)]
ended = [(p.communicate(timeout=120), p.returncode) for p in together]
text = vault.read_text()
missing = [f"{batch}_{n}" for batch in range(6) for n in range(25) if f"AT_ONCE_{batch}_{n}=sealed:" not in text]
check("six imports writing at once all leave their entries", not missing and all(code == 0 for _, code in ended), f"{len(missing)} missing: {ended}")

# What exists is never replaced or deleted from the command alone.
before = vault.read_text()
code, out, err = fox("set", "API_TOKEN", "--generate")
check("replacing a value is refused while the app is closed", code != 0 and "app open" in err and vault.read_text() == before, out + err)
code, out, err = fox("rm", "API_TOKEN")
check("so is deleting an entry", code != 0 and "app open" in err and vault.read_text() == before, out + err)
code, out, err = fox("import", str(tmp / "known.env"), "--replace")
check("and importing over entries that exist", code != 0 and "app open" in err and vault.read_text() == before, out + err)
code, out, err = fox("import", str(tmp / "known.env"))
check("an import without --replace leaves them as they were", code == 0 and "left as they were (1): KNOWN_SECRET" in out and vault.read_text() == before, out + err)
code, out, err = fox("run", "--only", "API_TOKEN,API_HOST", "--", sys.executable, "-c", "print(1)")
check("run is refused while the app is closed", code != 0 and "not running" in err, out + err)

PRINT = "import os; v = os.environ['API_TOKEN']; print(len(v)); print('value=' + v); print(os.environ['API_HOST'])"

# --- unlocked, agent access off ---
app = start_app(False)
try:
    code, out, err = fox("run", "--only", "API_TOKEN,API_HOST", "--", sys.executable, "-c", PRINT)
    check("run is refused while agent access is off", code != 0 and "agent access is off" in err, out + err)
finally:
    app.kill()
    app.wait()

# --- unlocked, agent access on ---
app = start_app(True)
try:
    code, out, err = fox("status")
    check("status reports unlocked", "unlocked: true" in out and "agent access: true" in out, out + err)
    code, out, err = fox("run", "--only", "API_TOKEN,API_HOST", "--", sys.executable, "-c", PRINT)
    lines = out.split()
    check("the child process receives the value", code == 0 and lines[0] == "24", out + err)
    check("the value is masked in the output", lines[1] == "value=[API_TOKEN]", out + err)
    check("plain values pass through", lines[2] == "api.example.com", out + err)
    code, out, err = fox("run", "--only", "API_TOKEN,API_HOST", "--", sys.executable, "-c", "import sys; sys.exit(7)")
    check("the exit code of the child is kept", code == 7, out + err)
    code, out, err = fox("check", "API_TOKEN")
    check("check reports the length, not the value", code == 0 and "24 chars" in out, out + err)
    code, out, err = fox("run", "--only", "MISSING", "--", sys.executable, "-c", "print(1)")
    check("an unknown name is refused", code != 0, out + err)
    code, out, err = fox("run", "--", sys.executable, "-c", "print(1)")
    check("run without naming entries is refused", code != 0 and "--only" in err, out + err)
    log = (home / "activity.jsonl").read_text()
    check("each use is recorded, without values", '"kind":"run"' in log and "API_TOKEN" in log and "sealed:" not in log)
    code, out, err = fox("set", "TYPED_BY_PERSON", "--title", "Typed in the window")
    check("set without a value hands over to the window", code == 0 and "waiting" in out, out + err)

    # --- the program runs in the app, as if started from the caller's terminal ---
    code, out, err = fox("run", "--only", "API_HOST", "--", sys.executable, "-c", "import sys; print(sys.stdin.read().upper())", stdin="typed by the caller")
    check("standard input reaches the program", code == 0 and "TYPED BY THE CALLER" in out, out + err)
    work = tmp / "work dir"
    work.mkdir()
    code, out, err = fox("run", "--only", "API_HOST", "--", sys.executable, "-c", "import os; print(os.getcwd())", cwd=work)
    check("the program runs in the caller's folder", code == 0 and os.path.samefile(out.strip(), work), out + err)
    code, out, err = fox("run", "--only", "API_HOST", "--", sys.executable, "-c", "import os, sys; print(os.environ['FROM_CALLER'], file=sys.stderr)")
    check("without the variable, the program fails as it would in a terminal", code != 0, out + err)
    env["FROM_CALLER"] = "seen"
    code, out, err = fox("run", "--only", "API_HOST", "--", sys.executable, "-c", "import os, sys; print(os.environ['FROM_CALLER'], file=sys.stderr)")
    check("the caller's environment and standard error come through", code == 0 and "seen" in err and "seen" not in out, out + err)
    code, out, err = fox("run", "--only", "API_HOST", "--", "no-such-program-here")
    check("a program that does not exist is refused", code != 0 and "not found" in err, out + err)

    # --- no request on the pipe returns a value ---
    SHOW = "import os; print('v=' + os.environ['KNOWN_SECRET'])"
    code, out, err = fox("run", "--only", "KNOWN_SECRET", "--", sys.executable, "-c", SHOW)
    check("fox itself sees the value masked", code == 0 and "v=[KNOWN_SECRET]" in out and KNOWN not in out + err, out + err)
    request = {"op": "run", "args": [sys.executable, "-c", SHOW], "names": ["KNOWN_SECRET"], "cwd": str(tmp), "env": dict(env)}
    client = Pipe()
    client.send(request)
    messages, raw = client.everything()
    client.close()
    check("a program talking to the app directly gets output, masked", messages[-1] == {"result": "exit", "code": 0} and b"v=[KNOWN_SECRET]" in raw, str(messages))
    check("and never the value", KNOWN.encode() not in raw, str(messages))
    client = Pipe()
    client.send({"op": "resolve", "names": ["KNOWN_SECRET"], "command": " ".join([sys.executable, "-c", SHOW])})
    messages, raw = client.everything()
    client.close()
    check("the old request for clear values no longer exists", messages[-1]["result"] == "refused" and KNOWN.encode() not in raw, str(messages))

    # --- changes go through the app: sealed there, and recorded ---
    def line_of(name):
        return next(line for line in vault.read_text().splitlines() if line.startswith(name + "="))

    def all_sealed():
        text = vault.read_text()
        return "#!seal " in text and text.count("#: seal = ") == sum(1 for line in text.splitlines() if "=" in line and not line.startswith("#"))

    code, out, err = fox("set", "MADE_WHILE_OPEN", "--generate", "--title", "Made by an agent")
    check("a new entry is made by the app, already sealed", code == 0 and "MADE_WHILE_OPEN=sealed:" in vault.read_text() and all_sealed(), out + err)
    code, out, err = fox("run", "--only", "MADE_WHILE_OPEN", "--", sys.executable, "-c", "import os; print(len(os.environ['MADE_WHILE_OPEN']))")
    check("and can be used right away, with nothing to confirm", code == 0 and out.strip() == "24", out + err)
    old = line_of("API_TOKEN")
    code, out, err = fox("set", "API_TOKEN", "--generate")
    check("replacing a value goes through the app", code == 0 and line_of("API_TOKEN") != old and all_sealed(), out + err)
    code, out, err = fox("import", str(tmp / "known.env"), "--replace")
    check("so does an import over entries that exist", code == 0 and "0 new, 1 replaced" in out and all_sealed(), out + err)
    code, out, err = fox("run", "--only", "KNOWN_SECRET", "--", sys.executable, "-c", SHOW)
    check("the imported value is the one in use", code == 0 and "v=[KNOWN_SECRET]" in out, out + err)
    code, out, err = fox("rm", "MADE_WHILE_OPEN")
    check("and deleting an entry", code == 0 and "MADE_WHILE_OPEN" not in vault.read_text() and all_sealed(), out + err)
    code, out, err = fox("rm", "MADE_WHILE_OPEN")
    check("an entry that is not there cannot be deleted", code != 0 and "not found" in err, out + err)
    log = (home / "activity.jsonl").read_text()
    check("every change is recorded by kind, without values", all(f'"kind":"{kind}"' in log for kind in ("create", "replace", "remove")) and KNOWN not in log)

    # --- a caller that goes away takes the program with it ---
    beat = tmp / "heartbeat"
    HEART = "import sys, time, pathlib\nfor i in range(600):\n    pathlib.Path(sys.argv[1]).write_text(str(i)); time.sleep(0.1)"
    PARENT = "import subprocess, sys; print('started', flush=True); subprocess.run([sys.executable, '-c', sys.argv[1], sys.argv[2]])"
    client = Pipe()
    client.send({"op": "run", "args": [sys.executable, "-c", PARENT, HEART, str(beat)], "names": ["API_HOST"], "cwd": str(tmp), "env": dict(env)})
    first = client.receive()
    check("a long program starts", first and first["result"] == "output", str(first))
    for _ in range(50):
        if beat.exists():
            break
        time.sleep(0.1)
    client.close()
    time.sleep(1.5)
    before = beat.read_text()
    time.sleep(1.0)
    check("when the caller leaves, the program and what it started are ended", beat.read_text() == before, before)
finally:
    app.kill()
    app.wait()

# --- unlocked, agent access on, a person has to answer ---
# What version 0.1 wrote for "always allow": vault, command line, entries.
OLD_GRANT = "vault.fox.env\n" + " ".join([sys.executable, "-c", "pass"]) + "\nKNOWN_SECRET"
app = start_app(True, approve=False, allowed=[OLD_GRANT])
try:
    kept = json.loads((home / "config.json").read_text()).get("agent_allowed")
    check("requests allowed by the first version are forgotten", kept == [], str(kept))
    ran = tmp / "ran-without-consent"
    MARK = "import sys, pathlib; pathlib.Path(sys.argv[1]).write_text('x')"
    (home / "activity.jsonl").unlink()
    client = Pipe()
    client.send({"op": "run", "args": [sys.executable, "-c", MARK, str(ran)], "names": ["KNOWN_SECRET"], "cwd": str(tmp), "env": dict(env)})
    time.sleep(1.0)
    check("nothing starts before the person answers", not ran.exists())
    client.close()
    log = ""
    for _ in range(50):
        log = (home / "activity.jsonl").read_text() if (home / "activity.jsonl").exists() else ""
        if log:
            break
        time.sleep(0.1)
    check("a caller that leaves withdraws the request, and it is recorded as not allowed", '"allowed":false' in log and not ran.exists(), log)

    # Deleting and replacing wait for the person, every time.
    before = vault.read_text()
    for request in ({"op": "remove", "name": "KNOWN_SECRET"},
                    {"op": "set", "name": "KNOWN_SECRET", "value": {"how": "generate", "length": 24, "symbols": True}},
                    {"op": "import", "entries": [{"name": "KNOWN_SECRET", "value": "overwritten", "note": ""}], "group": "", "kind": "", "replace": True}):
        client = Pipe()
        client.send(request)
        time.sleep(0.8)
        unchanged = vault.read_text() == before
        client.close()
        time.sleep(0.3)
        check(f"{request['op']} on an entry that exists changes nothing before the person answers", unchanged and vault.read_text() == before)
    # Creating waits too, even while agent access is on: what the app adds is sealed as the owner's.
    client = Pipe()
    client.send({"op": "set", "name": "CREATED_FREELY", "value": {"how": "generate", "length": 24, "symbols": True}})
    time.sleep(0.8)
    unchanged = vault.read_text() == before
    client.close()
    time.sleep(0.3)
    check("creating an entry is asked too, while agent access is on", unchanged and "CREATED_FREELY" not in vault.read_text())
    # The whole vault is never asked for in one request.
    code, out, err = fox("run", "--", "python", "-c", "print(1)")
    check("run without --only is refused by the command", code != 0 and "--only" in err, out + err)
    client = Pipe()
    client.send({"op": "run", "args": ["python", "-c", "print(1)"], "names": None, "cwd": str(tmp), "env": dict(os.environ)})
    answer = client.receive()
    client.close()
    check("and by the app, for anything else on the pipe", answer.get("result") == "refused", str(answer))
finally:
    app.kill()
    app.wait()

# --- unlocked, agent access off, a person has to answer ---
app = start_app(False, approve=False)
try:
    before = vault.read_text()
    client = Pipe()
    client.send({"op": "set", "name": "NOT_ASKED_FOR", "value": {"how": "plain", "text": "x"}})
    time.sleep(0.8)
    unchanged = vault.read_text() == before
    client.close()
    time.sleep(0.3)
    check("with agent access off, creating an entry waits for the person too", unchanged and vault.read_text() == before)
    if os.name != "nt":
        # On Linux and macOS a new file is readable by every account of the machine unless it is made otherwise.
        mode = lambda path: oct(path.stat().st_mode & 0o777)
        inside = [p for p in home.rglob("*") if not p.is_socket()]
        wide = [f"{p.relative_to(home)} {mode(p)}" for p in [home, *inside] if mode(p) != ("0o700" if p.is_dir() else "0o600")]
        check("the app's folder and everything in it (settings, keys, the record of what was run) is its owner's only", not wide and (home / "config.json").exists() and (home / "activity.jsonl").exists(), str(wide) + str([p.name for p in inside]))
        check("and the vault file itself", mode(vault) == "0o600", mode(vault))
        check("the channel the fox command uses is open to its owner only", mode(pathlib.Path(pipe)) == "0o600", mode(pathlib.Path(pipe)))
finally:
    app.kill()
    app.wait()

print(f"\n{passed} checks passed")
