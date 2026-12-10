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
finally:
    app.kill()
    app.wait()

print(f"\n{passed} checks passed")
