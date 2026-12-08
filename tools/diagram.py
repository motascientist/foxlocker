"""Draws the three guides of the README as BPMN diagrams: what to do the
first time, every day, and on a new computer. The numbers match the steps of
the README. Saves docs/<lang>/guide-*.png. Usage: python tools/diagram.py"""
import functools, html, http.server, pathlib, threading
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent
BG, PANEL, BAND, LINE, INK, MUTED, FLOW, RED = "#0b0b0c", "#101011", "#17171a", "#2d2d32", "#f3f3f4", "#a4a4ad", "#7c7c86", "#ff1e1e"
W, TW, TH = 1120, 286, 92
C1, C2, C3 = 150, 468, 786          # the three task columns

TEXT = {
    "en": dict(
        first="First time", daily="Every day", move="New computer",
        f=[("Download foxlocker.exe and open it", "Windows asks once: More info → Run anyway"),
           ("Click “Create a vault”", "The vault is the locked file that holds your passwords"),
           ("Choose where to save it and a passphrase", "“Suggest” picks six random words for you"),
           ("Write the 24 words on paper", "They are shown only once"),
           ("Click “New” and save your first password", "Title, username, password → Save")],
        f_end="Vault ready",
        d=[("Open FoxLocker and type your passphrase", "The vault opens in about a second"),
           ("Find the entry", "Type part of its name in “Search”"),
           ("Click the copy icon next to the password", "The eye icon shows it for 30 seconds"),
           ("Paste it where you need it", "Ctrl+V on the website or program")],
        d_end="Done",
        d_note=["FoxLocker clears the copied password", "after 30 seconds and locks itself", "after 5 minutes without use."],
        m1=("Download FoxLocker and open it", "On the new computer"),
        m_ask=["Where is your", "vault file?"],
        m_a="On GitHub", m_b="In a folder or pendrive",
        m2a=("Click “Use a GitHub repository”", "Type owner/name and connect"),
        m2b=("Click “Open an existing vault”", "Pick the file vault.fox.env"),
        m3=("Type the 24 words from your paper", "FoxLocker shows “New computer”"),
        m4=("Choose a passphrase for this computer", "Then click “Set up this computer”"),
        m_end="Everything is back",
    ),
    "pt": dict(
        first="Primeira vez", daily="No dia a dia", move="Computador novo",
        f=[("Baixe o foxlocker.exe e abra", "O Windows pergunta uma vez: Mais informações → Executar assim mesmo"),
           ("Clique em “Criar cofre”", "O cofre é o arquivo trancado que guarda as suas senhas"),
           ("Escolha onde salvar e a frase-mestra", "“Sugerir” sorteia seis palavras para você"),
           ("Anote as 24 palavras no papel", "Elas aparecem uma única vez"),
           ("Clique em “Novo” e guarde a primeira senha", "Título, usuário, senha → Salvar")],
        f_end="Cofre pronto",
        d=[("Abra o FoxLocker e digite a frase-mestra", "O cofre abre em cerca de um segundo"),
           ("Ache o item", "Digite parte do nome em “Buscar”"),
           ("Clique em copiar, ao lado da senha", "O olho mostra a senha por 30 segundos"),
           ("Cole onde precisar", "Ctrl+V no site ou no programa")],
        d_end="Pronto",
        d_note=["O FoxLocker apaga a senha copiada", "depois de 30 segundos e se tranca sozinho", "depois de 5 minutos sem uso."],
        m1=("Baixe o FoxLocker e abra", "No computador novo"),
        m_ask=["Onde está o arquivo", "do cofre?"],
        m_a="No GitHub", m_b="Numa pasta ou pendrive",
        m2a=("Clique em “Usar um repositório do GitHub”", "Digite usuario/repositorio e conecte"),
        m2b=("Clique em “Abrir cofre existente”", "Escolha o arquivo vault.fox.env"),
        m3=("Digite as 24 palavras do papel", "O FoxLocker mostra “Computador novo”"),
        m4=("Escolha a frase-mestra deste computador", "Depois clique em “Configurar este computador”"),
        m_end="Tudo de volta",
    ),
}


def task(x, y, number, text, w=TW, h=TH):
    """a numbered task, centred on y: what to do, and a hint under it"""
    title, hint = text
    return (f'<rect x="{x}" y="{y - h / 2}" width="{w}" height="{h}" rx="12" fill="{BAND}" stroke="{LINE}" stroke-width="1.5"/>'
            f'<foreignObject x="{x + 14}" y="{y - h / 2}" width="{w - 28}" height="{h}"><div class="t"><b>{html.escape(title)}</b><span>{html.escape(hint)}</span></div></foreignObject>'
            f'<circle cx="{x + 2}" cy="{y - h / 2 + 2}" r="15" fill="{RED}"/><text x="{x + 2}" y="{y - h / 2 + 7.5}" text-anchor="middle" class="b">{number}</text>')


def event(cx, cy, end=False):
    return f'<circle cx="{cx}" cy="{cy}" r="{19 if end else 20}" fill="{BG}" stroke="{RED}" stroke-width="{6 if end else 2}"/>'


def gateway(cx, cy, s=32):
    k = 10
    return (f'<polygon points="{cx},{cy - s} {cx + s},{cy} {cx},{cy + s} {cx - s},{cy}" fill="{BG}" stroke="{RED}" stroke-width="2"/>'
            f'<path d="M{cx - k},{cy - k} L{cx + k},{cy + k} M{cx + k},{cy - k} L{cx - k},{cy + k}" stroke="{RED}" stroke-width="2.5" stroke-linecap="round"/>')


def flow(*points):
    d = "M" + " L".join(f"{x},{y}" for x, y in points)
    return f'<path d="{d}" fill="none" stroke="{FLOW}" stroke-width="1.8" stroke-linejoin="round" marker-end="url(#arrow)"/>'


def label(x, y, text, anchor="middle", cls="l"):
    return f'<text x="{x}" y="{y}" text-anchor="{anchor}" class="{cls}">{html.escape(text)}</text>'


def note(x, y, lines):
    """a BPMN text annotation: an open bracket and its text"""
    h = len(lines) * 21 + 14
    s = [f'<path d="M{x + 12},{y - h / 2} H{x} V{y + h / 2} H{x + 12}" fill="none" stroke="{FLOW}" stroke-width="1.6"/>']
    for i, line in enumerate(lines):
        s.append(label(x + 16, y - h / 2 + 25 + i * 21, line, "start", "a"))
    return "".join(s)


def pool(h, title):
    y = 20
    return (f'<rect x="0.75" y="{y}" width="{W - 1.5}" height="{h}" rx="12" fill="{PANEL}" stroke="{LINE}" stroke-width="1.5"/>'
            f'<path d="M12.75,{y} H44 V{y + h} H12.75 A12,12 0 0 1 0.75,{y + h - 12} V{y + 12} A12,12 0 0 1 12.75,{y} Z" fill="{BAND}" stroke="{LINE}" stroke-width="1.5"/>'
            f'<text transform="translate(28 {y + h / 2}) rotate(-90)" text-anchor="middle" class="p">{html.escape(title)}</text>')


def wrap(from_x, row1, row2):
    """from the bottom of the last task of a row to the first task of the next"""
    mid = (row1 + row2) / 2
    return flow((from_x, row1 + TH / 2), (from_x, mid), (104, mid), (104, row2), (C1 - 2, row2))


def first_time(t):
    r1, r2 = 96, 240
    s = [pool(304, t["first"]), event(96, r1), flow((116, r1), (C1 - 2, r1))]
    for x, n in ((C1, 0), (C2, 1), (C3, 2)):
        s.append(task(x, r1, n + 1, t["f"][n]))
    s += [flow((C1 + TW, r1), (C2 - 2, r1)), flow((C2 + TW, r1), (C3 - 2, r1)), wrap(C3 + TW / 2, r1, r2),
          task(C1, r2, 4, t["f"][3]), flow((C1 + TW, r2), (C2 - 2, r2)), task(C2, r2, 5, t["f"][4]),
          flow((C2 + TW, r2), (C3 + 60, r2)), event(C3 + 82, r2, end=True), label(C3 + 118, r2 + 6, t["f_end"], "start", "e")]
    return 344, s


def every_day(t):
    r1, r2 = 96, 240
    s = [pool(304, t["daily"]), event(96, r1), flow((116, r1), (C1 - 2, r1))]
    for x, n in ((C1, 0), (C2, 1), (C3, 2)):
        s.append(task(x, r1, n + 1, t["d"][n]))
    s += [flow((C1 + TW, r1), (C2 - 2, r1)), flow((C2 + TW, r1), (C3 - 2, r1)), wrap(C3 + TW / 2, r1, r2),
          task(C1, r2, 4, t["d"][3]), flow((C1 + TW, r2), (C2 + 20, r2)), event(C2 + 42, r2, end=True), label(C2 + 78, r2 + 6, t["d_end"], "start", "e"),
          note(C3 - 40, r2, t["d_note"])]
    return 344, s


def new_computer(t):
    ra, rb, mid, turn, r2 = 96, 216, 156, 292, 376
    gx, bx, mx = 470, 646, 1016
    s = [pool(444, t["move"]), event(96, mid), flow((116, mid), (C1 - 2, mid)), task(C1, mid, 1, t["m1"], w=236),
         flow((C1 + 236, mid), (gx - 34, mid)), gateway(gx, mid),
         label(gx - 14, mid + 64, t["m_ask"][0], "end"), label(gx - 14, mid + 83, t["m_ask"][1], "end"),
         flow((gx, mid - 32), (gx, ra), (bx - 2, ra)), label((gx + bx) / 2 + 4, ra - 10, t["m_a"]),
         flow((gx, mid + 32), (gx, rb), (bx - 2, rb)), label((gx + bx) / 2 + 4, rb - 10, t["m_b"]),
         task(bx, ra, 2, t["m2a"], w=300, h=84), task(bx, rb, 2, t["m2b"], w=300, h=84),
         flow((bx + 300, ra), (mx, ra), (mx, mid - 34)), flow((bx + 300, rb), (mx, rb), (mx, mid + 34)), gateway(mx, mid),
         flow((mx + 32, mid), (1082, mid), (1082, turn), (104, turn), (104, r2), (C1 - 2, r2)),
         task(C1, r2, 3, t["m3"]), flow((C1 + TW, r2), (C2 - 2, r2)), task(C2, r2, 4, t["m4"]),
         flow((C2 + TW, r2), (C3 + 60, r2)), event(C3 + 82, r2, end=True), label(C3 + 118, r2 + 6, t["m_end"], "start", "e")]
    return 484, s


GUIDES = {"guide-first-time": first_time, "guide-every-day": every_day, "guide-new-computer": new_computer}

PAGE = '''<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/app/ui/style.css">
<style>
  html, body {{ margin: 0; background: {bg}; overflow: visible; height: auto; }}
  #d {{ display: inline-block; padding: 0 20px; background: {bg}; }}
  svg {{ display: block; font-family: 'Instrument Sans', sans-serif; }}
  .t {{ height: 100%; display: flex; flex-direction: column; justify-content: center; gap: 5px; text-align: left; font-family: 'Instrument Sans', sans-serif; }}
  .t b {{ color: {ink}; font-size: 16.5px; line-height: 1.22; font-weight: 650; letter-spacing: -0.005em; }}
  .t span {{ color: {muted}; font-size: 13px; line-height: 1.25; font-weight: 500; }}
  .b {{ fill: #ffffff; font-size: 15px; font-weight: 700; }}
  .l {{ fill: {muted}; font-size: 14px; font-weight: 600; }}
  .a {{ fill: {muted}; font-size: 14px; font-weight: 500; }}
  .e {{ fill: {ink}; font-size: 16px; font-weight: 650; }}
  .p {{ fill: {ink}; font-size: 14px; font-weight: 700; letter-spacing: 0.07em; text-transform: uppercase; dominant-baseline: middle; }}
</style><div id="d">{svg}</div>'''


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


if __name__ == "__main__":
    out = ROOT / "_out" / "diagram"
    out.mkdir(parents=True, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=str(ROOT)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with sync_playwright() as p:
        browser = p.chromium.launch()
        for lang, t in TEXT.items():
            for name, draw in GUIDES.items():
                height, parts = draw(t)
                svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{height}" viewBox="0 0 {W} {height}">'
                       f'<defs><marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse">'
                       f'<path d="M0,1 L10,5 L0,9 Z" fill="{FLOW}"/></marker></defs>{"".join(parts)}</svg>')
                (out / f"{name}-{lang}.html").write_text(PAGE.format(bg=BG, ink=INK, muted=MUTED, svg=svg), encoding="utf-8")
                page = browser.new_page(viewport={"width": W + 40, "height": height}, device_scale_factor=2)
                page.goto(f"http://127.0.0.1:{server.server_port}/_out/diagram/{name}-{lang}.html")
                page.wait_for_timeout(400)
                page.locator("#d").screenshot(path=str(ROOT / "docs" / lang / f"{name}.png"))
                page.close()
        browser.close()
    print(ROOT / "docs")
