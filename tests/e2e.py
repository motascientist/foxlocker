"""End-to-end: the `fox` command against a hidden, pre-unlocked debug app.

    cargo build -p foxlocker -p foxlocker-cli && cargo build -p foxlocker-core --example make_vault
    python tests/e2e.py

Uses a temporary home, vault and pipe, so it never touches a real vault.
"""
import json, os, pathlib, subprocess, sys, tempfile, time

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


def fox(*args):
    r = subprocess.run([FOX, *args], env=env, capture_output=True, text=True, timeout=60)
    return r.returncode, r.stdout, r.stderr


def check(label, condition, detail=""):
    global passed
    if not condition:
        print(f"FAIL  {label}\n{detail}")
        sys.exit(1)
    passed += 1
    print(f"ok    {label}")


def start_app(agent_access):
    (home / "config.json").write_text(json.dumps({"vault_path": str(vault), "agent_access": agent_access}))
    app = subprocess.Popen([APP], env={**env, "FOX_DEV_HIDDEN": "1", "FOX_DEV_PASSPHRASE": PASS, "FOX_DEV_APPROVE": "1"})
    for _ in range(100):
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
finally:
    app.kill()
    app.wait()

print(f"\n{passed} checks passed")
