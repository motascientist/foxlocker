"""Drives the real window (WebView2 over its debugging port) against the
real Rust side, with the window hidden. Windows only.

    cargo build -p foxlocker && cargo build -p foxlocker-core --examples
    python tests/gui.py
"""
import json, os, pathlib, socket, subprocess, sys, tempfile, time
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent
# FOX_TEST_PROFILE=release drives the binaries that are shipped. Their window
# is not hidden (that is a debug-only switch), so it shows while the test runs.
BIN = ROOT / "target" / os.environ.get("FOX_TEST_PROFILE", "debug")
EXAMPLES = ROOT / "target" / "debug" / "examples"
PASS = "correct horse battery staple"

tmp = pathlib.Path(tempfile.mkdtemp(prefix="fox-gui-"))
vault = tmp / "vault.fox.env"
home = tmp / "home"
home.mkdir()
(home / "config.json").write_text(json.dumps({"vault_path": str(vault), "lang": "en"}))
subprocess.run([str(EXAMPLES / "make_vault.exe"), str(vault), PASS], check=True)

with socket.socket() as s:
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]

env = {
    **os.environ,
    "FOX_HOME": str(home),
    "FOX_PIPE": rf"\\.\pipe\foxlocker-gui-{os.getpid()}",
    "FOX_DEV_HIDDEN": "1",
    "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": f"--remote-debugging-port={port}",
    "WEBVIEW2_USER_DATA_FOLDER": str(tmp / "webview"),
}
app = subprocess.Popen([str(BIN / "foxlocker.exe")], env=env)
passed = 0


def read_vault():
    # The app replaces the file when it saves; Windows refuses to open it in that instant.
    for _ in range(50):
        try:
            return vault.read_text(encoding="utf-8")
        except PermissionError:
            time.sleep(0.05)
    return vault.read_text(encoding="utf-8")


def clipboard_available():
    # Windows refuses the clipboard while the screen is locked.
    import ctypes
    user32 = ctypes.windll.user32
    if user32.OpenClipboard(None):
        user32.CloseClipboard()
        return True
    return False


def until(predicate, seconds=10):
    # The window's CSP forbids eval, so waiting is done from this side.
    end = time.time() + seconds
    while time.time() < end:
        if predicate():
            return True
        time.sleep(0.1)
    return False


def check(label, condition, detail=""):
    global passed
    if not condition:
        print(f"FAIL  {label}\n{detail}")
        raise SystemExit(1)
    passed += 1
    print(f"ok    {label}")


try:
    with sync_playwright() as p:
        browser = None
        for _ in range(60):
            try:
                browser = p.chromium.connect_over_cdp(f"http://127.0.0.1:{port}")
                break
            except Exception:
                time.sleep(0.5)
        check("the window exposes its debugging port", browser is not None)
        page = browser.contexts[0].pages[0]
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))

        page.wait_for_selector("#pass", timeout=15000)
        check("a vault on disk opens on the lock screen", True)

        page.fill("#pass", "not the passphrase")
        page.click("#ugo")
        page.wait_for_selector("#lerr:has-text('Wrong')", timeout=15000)
        check("a wrong passphrase is refused", True)

        page.fill("#pass", PASS)
        page.click("#ugo")
        page.wait_for_selector("#list", timeout=15000)
        check("the right passphrase unlocks", "The vault is empty" in page.inner_text("#list"))
        keys = list((home / "keys").glob("*.key"))
        check("the key moved from the file to this device", until(lambda: "#!identity" not in read_vault()) and len(list((home / "keys").glob("*.key"))) == 1, str(keys))

        page.click(".listhead [data-act=new]")
        page.fill("#etitle", "Mail — support")
        check("the script name follows the title", until(lambda: page.input_value("#ename") == "MAIL_SUPPORT"))
        page.fill("#euser", "support@example.com")
        page.fill("#eurl", "https://mail.example.com")
        page.fill("#evalue", "hunter2-Example!")
        page.fill("#enote", "spare key in the drawer")
        page.click("[data-act=saveItem]")
        page.wait_for_selector(".row[data-name=MAIL_SUPPORT]")
        text = read_vault()
        check("saving writes a sealed line", "MAIL_SUPPORT=sealed:" in text and "hunter2" not in text, text[-400:])
        check("readable fields are in the file", "#: user = support@example.com" in text)

        check("the note is sealed too, and shown when the entry is open", "drawer" not in read_vault() and until(lambda: "spare key in the drawer" in page.inner_text("#detail")))
        check("the value starts hidden", "hunter2" not in page.inner_text("#detail"))
        page.click("[data-act=reveal]")
        check("show reveals the stored value", until(lambda: "hunter2-Example!" in page.inner_text("#detail")))

        if clipboard_available():
            page.click("[data-act=copy][data-field=value]")
            # The "Saved." toast may still be on screen: wait for the one with the countdown.
            page.wait_for_selector(".toast:has-text('30 s')")
            check("copy answers with the countdown", True)
            subprocess.run("echo off | clip", shell=True)
        else:
            print("skip  copy: the clipboard is unavailable (locked screen or remote session)")

        page.click("[data-act=edit]")
        page.click("[data-act=gen]")
        until(lambda: len(page.input_value("#evalue")) == 24)
        generated = page.input_value("#evalue")
        page.fill("#ename", "MAIL_HELPDESK")
        page.click("[data-act=saveItem]")
        page.wait_for_selector(".row[data-name=MAIL_HELPDESK]")
        page.click("[data-act=reveal]")
        shown = until(lambda: generated in page.inner_text("#detail"))
        check("the note survives an edit that did not touch it", until(lambda: "spare key in the drawer" in page.inner_text("#detail")))
        check("rename plus generated value round-trips", shown and len(generated) == 24 and "MAIL_SUPPORT" not in read_vault())

        page.click("[data-act=remove]")
        page.wait_for_selector(".toast button")
        page.click(".toast button")
        page.wait_for_selector(".row[data-name=MAIL_HELPDESK]")
        check("delete can be undone", "MAIL_HELPDESK" in read_vault())

        page.click(".listhead [data-act=new]")
        page.click("#ekind [data-kind=note]")
        page.fill("#etitle", "Diary")
        page.fill("#etext", "first line\nsecond line = not for the file")
        page.click("[data-act=saveItem]")
        page.wait_for_selector(".row[data-name=DIARY]")
        text = read_vault()
        check("a note is sealed whole and marked by kind", "#: kind = note" in text and "DIARY=sealed:" in text and "second line" not in text)
        page.click("[data-act=reveal]")
        check("the note text comes back with its lines", until(lambda: "second line = not for the file" in page.inner_text("#detail")))
        page.click("[data-act=edit]")
        check("editing a note brings its text into the form", until(lambda: page.input_value("#etext") == "first line\nsecond line = not for the file"))
        page.fill("#etext", "first line\nsecond line, edited")
        page.click("[data-act=saveItem]")
        page.wait_for_selector(".toast")
        page.click("[data-act=reveal]")
        check("the edited text is what gets stored", until(lambda: "second line, edited" in page.inner_text("#detail")))
        check("the type filter starts on all types", page.input_value("select.kindsel") == "*" and page.locator("[data-act=kind]").count() == 0)
        page.select_option("select.kindsel", "note")
        check("filtering by type narrows the list", until(lambda: page.locator(".row").count() == 1))
        page.select_option("select.kindsel", "*")

        page.click(".listhead [data-act=new]")
        page.click("#ekind [data-kind=token]")
        page.fill("#etitle", "DNS API")
        page.fill("#evalue", "tok_abc123")
        page.fill("#eexpires", "2030-01-31")
        page.click("[data-act=saveItem]")
        page.wait_for_selector(".row[data-name=DNS_API]")
        text = read_vault()
        page.click("[data-act=edit]")
        page.fill("#eurl", "https://dash.cloudflare.com/profile/api-tokens")
        page.click("[data-act=saveItem]")
        page.wait_for_selector(".row[data-name=DNS_API] .avatar.branded")
        check("an entry of a known service shows its mark, with no network", page.locator("#detail .avatar.branded use").get_attribute("href") == "#b-cloudflare" and page.locator("#b-cloudflare path").count() == 1)
        text = read_vault()
        check("a token keeps its kind and expiry", "#: kind = token" in text and "#: expires = 2030-01-31" in text and "tok_abc" not in text)

        # A program asks for a value: nothing is handed over without an answer here.
        fox_env = {k: v for k, v in env.items() if not k.startswith("WEBVIEW2")}
        ask_for = [str(BIN / "fox.exe"), "run", "--only", "DNS_API", "--", sys.executable, "-c", "import os; print('got', len(os.environ['DNS_API']))"]
        def fox_run(decision):
            proc = subprocess.Popen(ask_for, env=fox_env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            if decision:
                page.wait_for_selector(".dialog", timeout=15000)
                shown = page.inner_text(".dialog")
                page.click(f".dialog [data-decision={decision}]")
            else:
                shown = ""
            out, err = proc.communicate(timeout=40)
            return proc.returncode, out, err, shown
        page.click(".rail [data-act=toggleAgent]")
        page.wait_for_selector(".rail .switch[aria-checked=true]")
        code, out, err, shown = fox_run("deny")
        check("the window shows the command and the entries it wants", "DNS_API" in shown and "print(" in shown, shown)
        check("denying hands nothing over", code != 0 and "denied" in err and "got" not in out, out + err)
        code, out, err, shown = fox_run("once")
        check("allowing once hands the value over", code == 0 and "got 10" in out, out + err)
        code, out, err, shown = fox_run("always")
        check("always allow works for this run", code == 0 and "got 10" in out, out + err)
        code, out, err, shown = fox_run(None)
        check("and the same command is not asked again", code == 0 and "got 10" in out and page.locator(".dialog").count() == 0, out + err)
        # The same command from a caller that makes the interpreter load other code is another request.
        fox_env["PYTHONSTARTUP"] = str(tmp / "not-there.py")
        code, out, err, shown = fox_run("deny")
        del fox_env["PYTHONSTARTUP"]
        check("a loader variable set by the caller is asked again and named", code != 0 and "PYTHONSTARTUP" in shown and "got" not in out, shown + out + err)
        code, out, err, shown = fox_run(None)
        check("and without it the command is still allowed", code == 0 and "got 10" in out, out + err)

        # The file changes outside the window while an entry is open.
        dotenv = tmp / "from-outside.env"
        dotenv.write_text("# from the dns panel\nDNS_API=tok_abc123\n", encoding="utf-8")
        def fox_change(decision, *args):
            proc = subprocess.Popen([str(BIN / "fox.exe"), *args], env=fox_env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            page.wait_for_selector("#approve-root .dialog", timeout=15000)
            shown = page.inner_text("#approve-root .dialog")
            always = page.locator("#approve-root [data-decision=always]").count()
            page.click(f"#approve-root [data-decision={decision}]")
            out, err = proc.communicate(timeout=40)
            # The next request must not read this one's window while it closes.
            until(lambda: page.locator("#approve-root .dialog").count() == 0)
            return proc.returncode, out, err, shown, always

        # Replacing or deleting an entry from the terminal is asked here, every time.
        code, out, err, shown, always = fox_change("deny", "rm", "DNS_API")
        check("deleting an entry from the terminal is asked in the window", "DNS_API" in shown and "delete" in shown and always == 0, shown)
        check("denying leaves the entry where it is", code != 0 and "denied" in err and "DNS_API=sealed:" in read_vault(), out + err)
        code, out, err, shown, always = fox_change("once", "import", str(dotenv), "--replace")
        check("so is replacing one", "DNS_API" in shown and "replace" in shown and always == 0, shown)
        check("fox import seals the comment as the note", code == 0 and "1 with a note" in out and "dns panel" not in read_vault(), out + err)
        sealed = read_vault()
        check("what the app changed is sealed: there is nothing to review", "#!seal " in sealed and sealed.count("#: seal = ") == sealed.count("=sealed:") and page.locator("#review-root .dialog").count() == 0, sealed[:300])
        page.click("[data-act=activity]")
        # The sheet is filled a moment after the click.
        listed = lambda: page.inner_text("#sheet-root")
        check("both requests are listed in the activity", until(lambda: "Replaced by the fox command" in listed() and "refused" in listed() and "fox rm" in listed()), listed())
        page.click(".sheet [data-act=closeSheet]")

        # Someone who can write the file points an entry at another site. Sealing
        # a value needs no key, so only the seal tells.
        real_url = "#: url = https://dash.cloudflare.com/profile/api-tokens"
        vault.write_text(sealed.replace(real_url, "#: url = https://evil.example/login"), encoding="utf-8")
        page.wait_for_selector("#review-root .dialog", timeout=15000)
        shown = page.inner_text("#review-root .dialog")
        check("an edit by someone without the key is found", "DNS_API" in shown and "Changed" in shown, shown)
        waiting = subprocess.run(ask_for, env=fox_env, capture_output=True, text=True, timeout=40)
        check("and nothing is handed to a program until it is settled", waiting.returncode != 0 and "review" in waiting.stderr and "got" not in waiting.stdout, waiting.stdout + waiting.stderr)
        page.check("#review-root [data-undo=DNS_API]")
        page.click("[data-act=settleReview]")
        check("undoing puts the entry back as this computer sealed it", until(lambda: real_url in read_vault() and "evil.example" not in read_vault()))
        check("with nothing left to review", until(lambda: page.locator("#review-root .dialog").count() == 0))

        # An entry deleted from the file comes back the same way.
        whole = read_vault()
        start = whole.index("#: kind = note\n#: title = Diary")
        end = whole.index("\n", whole.index("DIARY=sealed:", start)) + 1
        vault.write_text(whole[:start] + whole[end:], encoding="utf-8")
        page.wait_for_selector("#review-root .dialog", timeout=15000)
        shown = page.inner_text("#review-root .dialog")
        check("a deleted entry is found", "DIARY" in shown and "Removed" in shown, shown)
        page.check("#review-root [data-undo=DIARY]")
        page.click("[data-act=settleReview]")
        check("and can be put back", until(lambda: "DIARY=sealed:" in read_vault()))
        until(lambda: page.locator("#review-root .dialog").count() == 0)

        page.click("[data-act=newFolder]")
        page.fill("#foldername", "Secret diary")
        page.press("#foldername", "Enter")
        page.wait_for_selector(".nav[data-group='Secret diary']")
        check("a note written from outside shows up in the open entry", until(lambda: "from the dns panel" in page.inner_text("#detail")), page.inner_text("#detail"))
        check("a folder exists while still empty", "#!folder Secret diary" in read_vault() and "Secret diary" in page.inner_text("#list"))
        page.click("#list [data-act=new]")
        check("a new entry starts in the open folder", page.input_value("#egroup") == "Secret diary")
        page.click("#ekind [data-kind=note]")
        page.fill("#etitle", "Day one")
        page.fill("#etext", "dear diary")
        page.click("[data-act=saveItem]")
        page.wait_for_selector(".row[data-name=DAY_ONE]")
        check("the folder shows only its entries", page.locator(".row").count() == 1)
        page.click("[data-act=edit]")
        options = page.locator("#egroup option").all_inner_texts()
        check("the folder field lists every folder at once", "Secret diary" in options and "No folder" in options, str(options))
        page.select_option("#egroup", "")
        page.click("[data-act=saveItem]")
        check("an entry can be moved out of its folder", until(lambda: "## Secret diary" not in read_vault()))
        page.click(".nav[data-group='*']")
        page.click(".row[data-name=DAY_ONE]")
        page.click("[data-act=edit]")
        page.select_option("#egroup", "Secret diary")
        page.click("[data-act=saveItem]")
        check("and moved back in", until(lambda: "## Secret diary" in read_vault()))
        page.click(".nav[data-group='Secret diary']")
        page.click("[data-act=renameFolder]")
        page.fill("#folderrename", "Journal")
        page.press("#folderrename", "Enter")
        page.wait_for_selector(".nav[data-group='Journal']")
        text = read_vault()
        check("renaming moves the entries along", "## Journal" in text and "Secret diary" not in text)
        page.click("[data-act=deleteFolder]")
        check("deleting a folder keeps its entries", until(lambda: "Journal" not in read_vault()) and until(lambda: page.locator(".row[data-name=DAY_ONE]").count() == 1))
        check("the toggle for values that are not secrets is gone", page.locator("[data-act=toggleSecret]").count() == 0)

        # Passwords exported by a browser come in through the fox command: the app reads the file, the window decides.
        chrome = tmp / "Chrome Passwords.csv"
        chrome_text = ("name,url,username,password,note\n"
                       "Shop,https://shop.example.com/login,ana,first-pass,\n"
                       "Shop,https://www.shop.example.com,Ana,first-pass,\n"
                       "Shop,http://shop.example.com,ana,second-pass-9,\n"
                       'Bank,https://bank.example.com,ana,"bank,pass""1",kept note\n'
                       "Empty,https://empty.example.com,ana,,\n")
        chrome.write_text(chrome_text, encoding="utf-8")
        def fox_import(*args):
            return subprocess.Popen([str(BIN / "fox.exe"), "import", *args], env=fox_env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        proc = fox_import(str(chrome), "--from", "chrome")
        page.wait_for_selector("#sheet-root .implist", timeout=15000)
        shown = page.inner_text("#sheet-root")
        check("an export sent by the fox command is shown before anything is saved", "Chrome Passwords.csv" in shown and "Sent by the fox command" in shown and "SHOP=" not in read_vault(), shown)
        check("the same site and username is one line, and what was left out is said", page.locator("#sheet-root .imp").count() == 2 and "1 repeated line joined" in shown and "1 with no password" in shown, shown)
        check("no password reaches the window", "first-pass" not in page.content() and "second-pass" not in page.content() and "bank,pass" not in page.content())
        check("two passwords with no date wait for the person to choose", "Choose the password of 1 entry" in shown and page.locator("[data-act=importApply]").is_disabled(), shown)
        page.select_option("#sheet-root select[data-i='0']", "1")
        check("choosing one lets the import go", until(lambda: page.locator("[data-act=importApply]").is_enabled()) and "Import 2" in page.inner_text("#sheet-root"))
        page.click("[data-act=importApply]")
        out, err = proc.communicate(timeout=40)
        check("the command is told the names, never a value", proc.returncode == 0 and "added (2): SHOP, BANK" in out and "pass" not in out.replace("passwords", ""), out + err)
        text = read_vault()
        check("the entries are sealed in the vault", "SHOP=sealed:" in text and "BANK=sealed:" in text and "first-pass" not in text and "bank,pass" not in text)
        check("and the export, which held them in clear, is deleted", not chrome.exists() and "export file was deleted" in out, out)
        page.wait_for_selector(".row[data-name=SHOP]", timeout=15000)
        page.click(".row[data-name=SHOP]")
        page.click("#detail [data-act=reveal]")
        check("the chosen password is the entry's, and the other one is kept in its note", until(lambda: "second-pass-9" in page.inner_text("#detail") and "Other passwords found in the import" in page.inner_text("#detail") and "first-pass" in page.inner_text("#detail")), page.inner_text("#detail"))
        page.click(".row[data-name=BANK]")
        page.click("#detail [data-act=reveal]")
        check("a password with a comma and a quote arrives whole, with its note", until(lambda: 'bank,pass"1' in page.inner_text("#detail") and "kept note" in page.inner_text("#detail")), page.inner_text("#detail"))

        page.click("[data-act=settings]")
        page.wait_for_selector("[data-act=importUndo]", timeout=15000)
        page.click("[data-act=importUndo]")
        check("the import can be taken back whole", until(lambda: "SHOP=" not in read_vault() and "BANK=" not in read_vault() and "DNS_API=sealed:" in read_vault()))
        page.click("#sheet-root [data-act=closeSheet]")

        # Bitwarden's own format says when each password changed: the newest is taken without asking.
        bitwarden = tmp / "bitwarden_export.json"
        bitwarden.write_text(json.dumps({"encrypted": False, "folders": [{"id": "f1", "name": "Imported"}], "items": [
            {"type": 1, "name": "Shop", "folderId": "f1", "revisionDate": "2024-01-05T10:00:00.000Z", "login": {"username": "ana", "password": "bw-old-pass", "uris": [{"uri": "https://shop.example.com"}]}},
            {"type": 1, "name": "Shop", "folderId": "f1", "revisionDate": "2025-06-07T10:00:00.000Z", "login": {"username": "ana", "password": "bw-new-pass", "uris": [{"uri": "https://shop.example.com"}]}},
            {"type": 3, "name": "A card", "card": {}}]}), encoding="utf-8")
        proc = fox_import(str(bitwarden), "--from", "bitwarden", "--keep-file")
        page.wait_for_selector("#sheet-root .implist", timeout=15000)
        shown = page.inner_text("#sheet-root")
        check("dated passwords need no choice: the newest is marked", "Bitwarden" in shown and "2025-06-07" in shown and "newest" in shown and "1 that is not a login" in shown and page.locator("[data-act=importApply]").is_enabled(), shown)
        page.click("[data-act=importApply]")
        out, err = proc.communicate(timeout=40)
        check("asked to keep the file, the command says it is still there", proc.returncode == 0 and "added (1): SHOP" in out and "still on disk" in out and bitwarden.exists(), out + err)
        check("the entry carries the date and the folder of the export", "## Imported" in read_vault() and "2025-06-07T10:00:00Z" in read_vault(), read_vault()[-600:])

        # Importing only adds: what the vault already has for a site and username is left alone.
        chrome.write_text(chrome_text, encoding="utf-8")
        before = read_vault()
        proc = fox_import(str(chrome), "--from", "chrome")
        page.wait_for_selector("#sheet-root .implist", timeout=15000)
        shown = page.inner_text("#sheet-root")
        check("an entry the vault already has is shown as such and cannot be ticked", "Already in the vault" in shown and page.locator("#sheet-root .imp input[type=checkbox]").first.is_disabled(), shown)
        page.click("#sheet-root .sheet-foot [data-act=closeSheet]")
        out, err = proc.communicate(timeout=40)
        check("cancelling in the window tells the command and changes nothing", proc.returncode != 0 and "cancelled" in err and read_vault() == before and chrome.exists(), out + err)
        chrome.unlink()
        junk = tmp / "notes.csv"
        junk.write_text("a,b,c\n1,2,3\n", encoding="utf-8")
        refused = subprocess.run([str(BIN / "fox.exe"), "import", str(junk), "--from", "chrome"], env=fox_env, capture_output=True, text=True, timeout=30)
        check("a file that is not a password export is refused with the reason", refused.returncode != 0 and "not a password export" in refused.stderr and page.locator("#sheet-root .implist").count() == 0, refused.stderr)

        # Is a stored login still right? The app tries it once on the entry's own site. Two stand-in sites on this computer:
        # one answers like n8n, the other asks for HTTP Basic authentication.
        import base64, http.server, threading
        tries = []
        class Site(http.server.BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass
            def reply(self, status, body=b"{}", headers=()):
                self.send_response(status)
                for key, value in headers:
                    self.send_header(key, value)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)
            def do_GET(self):
                if self.server.kind == "flow":
                    return self.reply(200, b'{"data":{"userManagement":{"authenticationMethod":"email"}}}') if self.path == "/rest/settings" else self.reply(200, b"<html></html>")
                if self.server.kind == "plain":
                    return self.reply(200, b"<html>sign in</html>")
                given = self.headers.get("Authorization")
                if given is None:
                    return self.reply(401, b"", [("WWW-Authenticate", 'Basic realm="x"')])
                tries.append(("basic", given))
                self.reply(200 if given == "Basic " + base64.b64encode(b"ana:basic-pass-1").decode() else 401, b"")
            def do_POST(self):
                body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", "0"))) or b"{}")
                tries.append((body.get("emailOrLdapLoginId"), body.get("password")))
                right = body.get("password") == "flow-pass-1"
                if right and body.get("emailOrLdapLoginId") == "mfa@example.com":
                    return self.reply(401, b'{"code":998,"message":"MFA Error"}')
                self.reply(200 if right and body.get("emailOrLdapLoginId") == "ops@example.com" else 401, b'{"code":401}')
        sites = {}
        for kind in ("flow", "basic", "plain"):
            server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Site)
            server.kind = kind
            threading.Thread(target=server.serve_forever, daemon=True).start()
            sites[kind] = f"http://127.0.0.1:{server.server_port}"
        logins = tmp / "logins.csv"
        logins.write_text("name,url,username,password,note\n"
                          f"Flow right,{sites['flow']}/signin,ops@example.com,flow-pass-1,\n"
                          f"Flow wrong,{sites['flow']},old@example.com,stale-pass-0,\n"
                          f"Flow second factor,{sites['flow']},mfa@example.com,flow-pass-1,\n"
                          f"Basic site,{sites['basic']}/private,ana,basic-pass-1,\n"
                          f"Plain site,{sites['plain']}/login,ana,plain-pass-1,\n"
                          "Somewhere else,https://plain.invalid,ana,whatever-1,\n", encoding="utf-8")
        proc = fox_import(str(logins), "--from", "chrome")
        page.wait_for_selector("#sheet-root .implist", timeout=15000)
        page.click("[data-act=importApply]")
        out, err = proc.communicate(timeout=40)
        check("the logins to test are in", proc.returncode == 0 and "added (6)" in out, out + err)

        def fox_verify(name, decision="once"):
            proc = subprocess.Popen([str(BIN / "fox.exe"), "verify", name], env=fox_env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            page.wait_for_selector("#approve-root .dialog", timeout=15000)
            shown = page.inner_text("#approve-root .dialog")
            page.click(f"#approve-root [data-decision={decision}]")
            out, err = proc.communicate(timeout=60)
            until(lambda: page.locator("#approve-root .dialog").count() == 0)
            return proc.returncode, out + err, shown
        code, said, shown = fox_verify("FLOW_RIGHT", "deny")
        check("testing a login from the terminal is asked in the window, naming the site", "test a login" in shown and sites["flow"] in shown and "FLOW_RIGHT" in shown, shown)
        check("denied, nothing is sent to the site", code != 0 and "denied" in said and tries == [], said + str(tries))
        code, said, shown = fox_verify("FLOW_RIGHT")
        check("a login the site accepts is said to work, after one try", code == 0 and "accepted the username and password" in said and tries == [("ops@example.com", "flow-pass-1")], said + str(len(tries)))
        check("the command learns the result, not the password", "flow-pass" not in said)
        check("and the entry says so, sealed like the rest", until(lambda: "#: checked = ok 20" in read_vault()) and page.locator("#review-root .dialog").count() == 0)
        code, said, shown = fox_verify("FLOW_WRONG")
        check("a login the site refuses is said not to work, after one try", code == 1 and "REFUSED" in said and len(tries) == 2 and "#: checked = bad 20" in read_vault(), said + str(len(tries)))
        code, said, shown = fox_verify("FLOW_SECOND_FACTOR")
        check("a right password on an account with a second factor is told apart", code == 0 and "second factor" in said and "#: checked = 2fa 20" in read_vault(), said)
        code, said, shown = fox_verify("SOMEWHERE_ELSE")
        check("a site that cannot be reached marks nothing", code == 2 and "did not give an answer" in said and read_vault().count("#: checked = ") == 3, said)

        # The same test from the window, on a site behind HTTP Basic authentication.
        before = len(tries)
        page.click(".row[data-name=BASIC_SITE]")
        page.wait_for_selector("#detail .checkrow")
        check("an imported login starts as never checked", "Never checked" in page.inner_text("#detail .checkrow"))
        page.click("[data-act=checkAsk]")
        check("the window says where it will connect before trying", "127.0.0.1" in page.inner_text("#detail .checkrow") and len(tries) == before)
        page.click("[data-act=checkGo]")
        check("a site behind Basic authentication is tested by the protocol itself", until(lambda: "Works: checked" in page.inner_text("#detail .checkrow")) and len(tries) == before + 1, page.inner_text("#detail"))
        check("the app says the result itself: one button, nothing to answer", page.locator("#detail .checkrow:not(.twin) .btn").count() == 1 and page.locator("#detail [data-act=markChecked]").count() == 0)
        # A site whose sign-in the app does not know: nothing is sent, and only then the person is asked.
        before = len(tries)
        page.click(".row[data-name=PLAIN_SITE]")
        page.click("[data-act=checkAsk]")
        page.click("[data-act=checkGo]")
        check("for a site it cannot test, the app sends nothing and asks the person instead", until(lambda: "Did this password get you in?" in page.inner_text("#detail .checkrow")) and len(tries) == before and "plain-pass" not in str(tries), page.inner_text("#detail"))
        page.click("#detail [data-act=markChecked][data-result=bad]")
        check("and the answer is written in the entry", until(lambda: "Does not work" in page.inner_text("#detail .checkrow") and read_vault().count("#: checked = bad") == 2))
        page.select_option("select[data-in=kindfilter]", "bad")
        check("the logins that do not work can be listed on their own", until(lambda: sorted(r.get_attribute("data-name") for r in page.locator(".row").all()) == ["FLOW_WRONG", "PLAIN_SITE"]))
        page.select_option("select[data-in=kindfilter]", "*")
        page.click(".row[data-name=PLAIN_SITE]")
        page.click("[data-act=edit]")
        page.fill("#euser", "ana.new")
        page.click("[data-act=saveItem]")
        check("changing the username takes the mark away: it is another login", until(lambda: read_vault().count("#: checked = bad") == 1) and until(lambda: "Never checked" in page.inner_text("#detail .checkrow")))

        # Two entries for the same site and username: one is probably stale, and the window says so.
        page.click(".listhead [data-act=new]")
        page.fill("#etitle", "Flow again")
        page.fill("#euser", "OPS@example.com")
        page.fill("#eurl", sites["flow"].replace("http://", "") + "/other-page")
        page.fill("#evalue", "another-pass-2")
        page.click("[data-act=saveItem]")
        page.wait_for_selector(".row[data-name=FLOW_AGAIN]")
        page.click(".row[data-name=FLOW_AGAIN]")
        check("a login repeated for the same site and username is pointed out, with the way to the other", until(lambda: page.locator("#detail .checkrow.twin").count() == 1 and "Flow right" in page.inner_text("#detail .checkrow.twin")), page.inner_text("#detail"))
        page.select_option("select[data-in=kindfilter]", "twins")
        check("and the repeated ones can be listed on their own", until(lambda: sorted(r.get_attribute("data-name") for r in page.locator(".row").all()) == ["FLOW_AGAIN", "FLOW_RIGHT"]))
        page.select_option("select[data-in=kindfilter]", "*")

        # What the fox command changes shows up in the list at once, without the window being clicked.
        code, out, err, shown, always = fox_change("once", "set", "MADE_BY_FOX", "--plain", "not-a-secret", "--title", "Made by fox")
        check("an entry made through the fox command appears in the list right away", code == 0 and until(lambda: page.locator(".row[data-name=MADE_BY_FOX]").count() == 1, 8), out + err)

        page.click("[data-act=settings]")
        page.click("[data-act=showRecoveryAsk]")
        page.fill("#pcur", PASS)
        page.click("[data-act=showRecovery]")
        page.wait_for_selector(".words li", timeout=15000)
        check("the recovery key is shown as 24 words", page.locator(".words li").count() == 24)
        words = page.get_attribute("#kit", "data-words")
        page.click(".sheet [data-act=settings]")
        page.click("[data-act=showChangePass]")
        page.click(".sheet [data-act=suggestPass]")
        check("a suggested passphrase has six words", until(lambda: len(page.input_value("#p1").split()) == 6))
        page.click(".sheet [data-act=closeSheet]")

        page.click("[data-act=lock]")
        page.wait_for_selector("#pass")
        check("lock returns to the passphrase", True)

        # The same file on a computer that was never set up: remove this device's key.
        for key_file in (home / "keys").glob("*.key"):
            key_file.rename(key_file.with_suffix(".away"))
        # A computer that was never set up starts the app fresh.
        browser.close()
        app.kill()
        app.wait()
        app = subprocess.Popen([str(BIN / "foxlocker.exe")], env=env)
        browser = None
        for _ in range(60):
            try:
                browser = p.chromium.connect_over_cdp(f"http://127.0.0.1:{port}")
                break
            except Exception:
                time.sleep(0.5)
        page = browser.contexts[0].pages[0]
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.wait_for_selector("#rkey", timeout=15000)
        check("without the device key, the passphrase is not even asked", page.locator("#pass").count() == 0 and "New computer" in page.inner_text("body"))
        page.fill("#rkey", words)
        page.fill("#r1", "passphrase of the second computer")
        page.fill("#r2", "passphrase of the second computer")
        page.click("[data-act=recover]")
        page.wait_for_selector(".row[data-name=DAY_ONE]", timeout=20000)
        check("the 24 words set the new computer up and open the vault", "#!identity" not in read_vault())
        page.click("[data-act=lock]")
        page.wait_for_selector("#pass")
        page.fill("#pass", "passphrase of the second computer")
        page.click("#ugo")
        page.wait_for_selector("#list .row", timeout=15000)
        check("from then on, its own passphrase is enough", True)

        # A key wrapped at a heavier cost opens, and is made lighter beside the open vault.
        def key_cost():
            import base64, re
            raw = next((home / "keys").glob("*.key")).read_bytes()
            found = re.search(rb"-> scrypt \S+ (\d+)", base64.b64decode(raw + b"=" * (-len(raw) % 4)))
            return int(found.group(1)) if found else None

        browser.close()
        app.kill()
        app.wait()
        subprocess.run([str(EXAMPLES / "heavy_key.exe"), str(vault), "passphrase of the second computer", "19"], check=True, env=env)
        check("the test key was made heavy", key_cost() == 19, str(key_cost()))
        app = subprocess.Popen([str(BIN / "foxlocker.exe")], env=env)
        browser = None
        for _ in range(60):
            try:
                browser = p.chromium.connect_over_cdp(f"http://127.0.0.1:{port}")
                break
            except Exception:
                time.sleep(0.5)
        page = browser.contexts[0].pages[0]
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.wait_for_selector("#pass", timeout=15000)
        check("the lock screen shows the chained crest", page.locator(".crest .ring .lk").count() == 54)
        page.fill("#pass", "passphrase of the second computer")
        page.click("#ugo")
        page.wait_for_selector("#list .row", timeout=30000)
        check("a heavy key still opens the vault", True)
        check("and is wrapped again at the standard cost", until(lambda: key_cost() == 18, 40), str(key_cost()))
        page.click("[data-act=lock]")
        page.wait_for_selector("#pass")
        page.fill("#pass", "passphrase of the second computer")
        page.click("#ugo")
        page.wait_for_selector("#list .row", timeout=20000)
        check("the lighter key opens with the same passphrase", True)

        # Someone swaps the key in the file while the vault is locked: every value
        # sealed from then on would be theirs to read.
        page.click("[data-act=lock]")
        page.wait_for_selector("#pass")
        mine = read_vault()
        real = next(line for line in mine.splitlines() if line.startswith("#!recipient "))
        vault.write_text(mine.replace(real, "#!recipient age1pq1someoneelseskeysomeoneelseskeysomeoneelseskey"), encoding="utf-8")
        page.fill("#pass", "passphrase of the second computer")
        page.click("#ugo")
        page.wait_for_selector("[data-act=trustHeader]", timeout=15000)
        shown = page.inner_text("body")
        check("a replaced key is named for what it is", "not the vault this computer knows" in shown and page.locator("#pass").count() == 0 and page.locator("#rkey").count() == 0, shown)
        page.click("[data-act=restoreTrusted]")
        page.wait_for_selector("#pass", timeout=15000)
        check("the copy this computer trusted is put back", real in read_vault() and "someoneelse" not in read_vault())
        check("and the file that was found is kept aside", len(list(tmp.glob("vault.fox.env.replaced-*"))) == 1)
        page.fill("#pass", "passphrase of the second computer")
        page.click("#ugo")
        page.wait_for_selector("#list .row", timeout=20000)
        check("which opens as before, with nothing to review", page.locator("#review-root .dialog").count() == 0)

        # The person may have put another vault at that path on purpose.
        page.click("[data-act=lock]")
        page.wait_for_selector("#pass")
        vault.write_text(read_vault().replace(real, "#!recipient age1pq1anothervaultofminekeyanothervaultofminekey"), encoding="utf-8")
        page.fill("#pass", "passphrase of the second computer")
        page.click("#ugo")
        page.wait_for_selector("[data-act=trustHeader]", timeout=15000)
        page.click("[data-act=trustHeader]")
        page.wait_for_selector("#rkey", timeout=15000)
        check("saying the file is theirs treats it as a vault this computer never opened", "New computer" in page.inner_text("body"))
        check("no script errors in the window", not errors, "\n".join(errors))
finally:
    app.kill()
    app.wait()

print(f"\n{passed} checks passed")
