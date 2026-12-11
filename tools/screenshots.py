"""Renders the UI in a headless browser with the fictional vault from
app/ui/mock.js. Usage: python tools/screenshots.py <output_dir> [--docs]
--docs also refreshes the tutorial pictures in docs/."""
import functools, http.server, pathlib, sys, threading
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "_out"
OUT.mkdir(parents=True, exist_ok=True)

class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


handler = functools.partial(Quiet, directory=str(ROOT / "app" / "ui"))
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
base = f"http://127.0.0.1:{server.server_port}/index.html"

SHOTS = [
    ("01-lock", "?stage=locked&lang={lang}&theme={theme}", 1120, 720),
    ("02-main", "?stage=unlocked&select=CLOUD_CONSOLE&lang={lang}&theme={theme}", 1120, 720),
    ("03-revealed", "?stage=unlocked&select=CLOUD_CONSOLE&show=1&lang={lang}&theme={theme}", 1120, 720),
    ("04-new", "?stage=unlocked&select=CLOUD_CONSOLE&sheet=new&lang={lang}&theme={theme}", 1120, 720),
    ("05-activity", "?stage=unlocked&select=DATABASE_URL&sheet=activity&lang={lang}&theme={theme}", 1120, 720),
    ("06-settings", "?stage=unlocked&select=DATABASE_URL&sheet=settings&lang={lang}&theme={theme}", 1120, 720),
    ("07-welcome", "?stage=welcome&lang={lang}&theme={theme}", 1120, 720),
    ("08-create", "?stage=welcome&screen=create&lang={lang}&theme={theme}", 1120, 720),
    ("10-recovery-words", "?stage=welcome&screen=kit&lang={lang}&theme={theme}", 1120, 720),
    ("11-token", "?stage=unlocked&select=DNS_API_TOKEN&show=1&lang={lang}&theme={theme}", 1120, 720),
    ("12-note", "?stage=unlocked&select=RECOVERY_CODES&show=1&lang={lang}&theme={theme}", 1120, 720),
    ("13-new-note", "?stage=unlocked&select=RECOVERY_CODES&sheet=newnote&lang={lang}&theme={theme}", 1120, 720),
    ("15-long-title", "?stage=unlocked&select=ANALYTICS_WAREHOUSE_READONLY_SERVICE_USER&lang={lang}&theme={theme}", 980, 720),
    ("16-new-computer", "?stage=welcome&screen=newdevice&lang={lang}&theme={theme}", 1120, 760),
    ("17-github", "?stage=welcome&screen=github&lang={lang}&theme={theme}", 1120, 720),
    ("18-approve", "?stage=unlocked&select=DATABASE_URL&sheet=approve&lang={lang}&theme={theme}", 1120, 720),
    ("19-review", "?stage=unlocked&select=DATABASE_URL&sheet=review&lang={lang}&theme={theme}", 1120, 720),
    ("20-replaced", "?stage=replaced&lang={lang}&theme={theme}", 1120, 720),
    ("21-import", "?stage=unlocked&select=CLOUD_CONSOLE&sheet=import&lang={lang}&theme={theme}", 1120, 720),
    ("22-checked", "?stage=unlocked&select=SUPPORT_DESK&lang={lang}&theme={theme}", 1120, 720),
    ("09-narrow", "?stage=unlocked&lang={lang}&theme={theme}", 460, 720),
]

# The tutorial pictures in docs/<lang>/, taken in the dark theme.
DOCS = {"01-lock": "lock", "02-main": "main", "03-revealed": "revealed", "04-new": "new", "05-activity": "activity",
        "06-settings": "settings", "07-welcome": "welcome", "08-create": "create", "10-recovery-words": "recovery-words",
        "11-token": "token", "13-new-note": "new-note", "16-new-computer": "new-computer", "17-github": "github", "18-approve": "approve", "21-import": "import", "22-checked": "checked"}

errors = []
with sync_playwright() as p:
    browser = p.chromium.launch()
    for lang, theme in [("pt", "dark"), ("en", "dark"), ("pt", "light")]:
        for name, query, w, h in SHOTS:
            if theme == "light" and name not in ("02-main", "03-revealed", "01-lock", "06-settings"):
                continue
            page = browser.new_page(viewport={"width": w, "height": h}, device_scale_factor=2)
            page.on("pageerror", lambda e, n=name: errors.append(f"{n}: {e}"))
            page.on("console", lambda m, n=name: m.type == "error" and errors.append(f"{n}: {m.text}"))
            page.goto(base + query.format(lang=lang, theme=theme))
            page.wait_for_timeout(350)
            page.screenshot(path=str(OUT / f"{name}-{lang}-{theme}.png"))
            if theme == "dark" and name in DOCS and "--docs" in sys.argv:
                page.screenshot(path=str(ROOT / "docs" / lang / f"{DOCS[name]}.png"))
            page.close()
    browser.close()
print("\n".join(errors) or "no page errors")
print(OUT)
