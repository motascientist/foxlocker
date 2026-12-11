"""Writes the README in every language from one structure and one text file
per language (tools/readme/<lang>.py). Usage: python tools/readme.py"""
import io, pathlib, runpy

ROOT = pathlib.Path(__file__).resolve().parent.parent
# language, file, flag, name in the language itself
LANGS = [("en", "README.md", "us", "English"), ("pt", "README.pt-BR.md", "br", "Português"), ("es", "README.es.md", "es", "Español"),
         ("fr", "README.fr.md", "fr", "Français"), ("de", "README.de.md", "de", "Deutsch"), ("ru", "README.ru.md", "ru", "Русский"),
         ("zh-CN", "README.zh-CN.md", "cn", "简体中文"), ("ja", "README.ja.md", "jp", "日本語"), ("ko", "README.ko.md", "kr", "한국어")]
# The app's screens exist in these languages; the others show the English screens.
SCREENS = {"en": "en", "pt": "pt"}

TEMPLATE = """# FoxLocker

{bar}

{tagline}

![FoxLocker](docs/{shots}/main.png)
{ui_note}
## {h_get}

- {get1}
- {get2}
- {get3}
- {get4}

## {h_download}

### Windows

1. {dl1}
2. {dl2}
3. {dl3}

{dl_req}

### Linux

- {dl_deb}
- {dl_appimage}

{dl_linux_req}

## {h_first}

![{h_first}](docs/{lang}/guide-first-time.png)

### 1. {s1_t}

{s1}

### 2. {s2_t}

{s2}

![{s2_t}](docs/{shots}/welcome.png)

### 3. {s3_t}

1. {s3a}
2. {s3b}
3. {s3c}

{s3_note}

![{s3_t}](docs/{shots}/create.png)

### 4. {s4_t}

{s4}

{s4_note}

![{s4_t}](docs/{shots}/recovery-words.png)

### 5. {s5_t}

1. {s5a}
2. {s5b}
3. {s5c}

{s5_note}

![{s5_t}](docs/{shots}/new.png)

## {h_daily}

![{h_daily}](docs/{lang}/guide-every-day.png)

1. {d1}
2. {d2}
3. {d3}
4. {d4}

{d_note}

| {d_tab1} | {d_tab2} |
|---|---|
| ![{d_tab1}](docs/{shots}/lock.png) | ![{d_tab2}](docs/{shots}/revealed.png) |

{d_folders}

## {h_import}

{i_intro}

1. {i1}
2. {i2}
3. {i3}
4. {i4}

![{h_import}](docs/{shots}/import.png)

{i_op}

{i_note}

{i_agent}

## {h_check}

{c_intro}

- {c1}
- {c2}
- {c3}

![{h_check}](docs/{shots}/checked.png)

{c_note}

## {h_backup}

{b_intro}

| {b_where} | {b_how} |
|---|---|
| {b1_w} | {b1_h} |
| {b2_w} | {b2_h} |
| {b3_w} | {b3_h} |

{b_move}

## {h_new}

![{h_new}](docs/{lang}/guide-new-computer.png)

1. {n1}
2. {n2}
   - {n2a}
   - {n2b}
3. {n3}
4. {n4}

{n_note}

![{h_new}](docs/{shots}/new-computer.png)

## {h_agent}

{a_intro}

![{h_agent}](docs/{lang}/guide-agent.png)

1. {a1}
2. {a2}
3. {a3}
4. {a4}
5. {a5}

{a_why}

{a_change}

![{h_agent}](docs/{shots}/approve.png)

{a_req}

{a1_linux}

## {h_wrong}

| {w_what} | {w_do} |
|---|---|
| {w1} | {w1d} |
| {w2} | {w2d} |
| {w3} | {w3d} |
| {w4} | {w4d} |
| {w5} | {w5d} |
| {w6} | {w6d} |
| {w7} | {w7d} |
| {w8} | {w8d} |

## {h_faq}

**{q1}**
{q1a}

**{q2}**
{q2a}

**{q3}**
{q3a}

**{q4}**
{q4a}

**{q5}**
{q5a}

## {h_dev}

{dev}

## {h_license}

{license}
"""


def bar(current):
    """the row of languages, each with its flag; the current one is not a link"""
    parts = []
    for lang, file, flag, name in LANGS:
        image = f'<img src="docs/flags/{flag}.svg" width="18" alt="">'
        parts.append(f"{image} <b>{name}</b>" if lang == current else f'<a href="{file}">{image} {name}</a>')
    return "<p>\n" + " ·\n".join(parts) + "\n</p>"


if __name__ == "__main__":
    for lang, file, flag, name in LANGS:
        text = runpy.run_path(str(ROOT / "tools" / "readme" / f"{lang}.py"))["T"]
        note = f"\n> {text['ui_note']}\n" if text.get("ui_note") else ""
        page = TEMPLATE.format(**{**text, "ui_note": note}, bar=bar(lang), lang=lang, shots=SCREENS.get(lang, "en"))
        io.open(ROOT / file, "w", encoding="utf-8", newline="\n").write(page)
        print(file, len(page.split("\n")), "lines")
