"""The mark: a fox with a key in its mouth, drawn as a crest. Generates the SVGs.
Usage: python design/logo.py <out_dir> [variant ...]"""
import math, pathlib, subprocess, sys

VC = r"C:\Program Files\VectorCraft\vectorcraft-cli.exe"
RED = "#FF1E1E"
NIGHT, SNOW = "#0B0B0C", "#FFFFFF"
TH = math.radians(27)          # slope of the face, from the vertical
SNOUT = (500.0, 668.0)         # where the two sides of the face meet


def pts(a):
    return " ".join(f"{x:.1f},{y:.1f}" for x, y in a)


def face_x(y, side):
    """x of the face's edge at height y"""
    return 500 + side * (SNOUT[1] - y) * math.tan(TH)


def eye(side, cx=96, cy=372, length=104, width=30, tilt=20):
    a = math.radians(tilt)
    d = (side * math.cos(a), -math.sin(a))
    n = (-d[1], d[0]) if side > 0 else (d[1], -d[0])
    c = (500 + side * cx, cy)
    p = [(c[0] - d[0] * length / 2, c[1] - d[1] * length / 2),
         (c[0] + n[0] * width / 2, c[1] + n[1] * width / 2),
         (c[0] + d[0] * length / 2, c[1] + d[1] * length / 2),
         (c[0] - n[0] * width * 0.3, c[1] - n[1] * width * 0.3)]
    return f'<polygon points="{pts(p)}" fill="{RED}"/>'


def head(fill):
    """ears, flat brow, cheek tufts, straight jaw down to the snout"""
    half = [(235, 104), (92, 262)]                       # ear tip, where the ear meets the brow
    right = [(500 + x, y) for x, y in [(92, 262), (235, 104), (226, 300), (266, 398), (198, 448), (0, 692)]]
    left = [(1000 - x, y) for x, y in right[::-1]][1:]
    return f'<polygon points="{pts(right + left)}" fill="{fill}"/>'


def key(fill, y=598, x0=196, x1=806, shaft=32, bow=70, hole=33, gap=None, gap_w=10):
    """a key held sideways: the bow on the left, the bit on the right"""
    s = []
    if gap:  # a gap of background around the key, where it crosses the face
        s.append(f'<g fill="{gap}" stroke="{gap}" stroke-width="{gap_w * 2}" stroke-linejoin="round">'
                 f'<rect x="{x0 + bow}" y="{y - shaft / 2}" width="{x1 - x0 - bow}" height="{shaft}"/>'
                 f'<circle cx="{x0 + bow}" cy="{y}" r="{bow}"/></g>')
    s.append(f'<circle cx="{x0 + bow}" cy="{y}" r="{bow - (bow - hole) / 2}" fill="none" stroke="{fill}" stroke-width="{bow - hole}"/>')
    s.append(f'<rect x="{x0 + 2 * bow - 6}" y="{y - shaft / 2}" width="{x1 - x0 - 2 * bow + 6}" height="{shaft}" fill="{fill}"/>')
    for x, h in ((x1 - 36, 84), (x1 - 94, 60)):
        s.append(f'<rect x="{x}" y="{y}" width="36" height="{h}" fill="{fill}"/>')
    for x in (x0 + 2 * bow + 22, x0 + 2 * bow + 46):  # two collars next to the bow
        s.append(f'<rect x="{x}" y="{y - shaft / 2 - 9}" width="11" height="{shaft + 18}" fill="{fill}"/>')
    return "".join(s)


def ring(fill, r_out=470, r_in=410):
    return f'<circle cx="500" cy="500" r="{(r_out + r_in) / 2}" fill="none" stroke="{fill}" stroke-width="{r_out - r_in}"/>'


def solid(ink, paper, with_ring=True, shift=0, scale=1.0):
    """the fox as a solid head: ink on paper, red eyes, red key"""
    g = [f'<g transform="translate(500 {500 + shift}) scale({scale}) translate(-500 -398)">',
         head(ink), eye(-1), eye(1),
         # the muzzle closes over the key: a slit of background above and below the shaft
         key(RED, gap=paper),
         "</g>"]
    return ([ring(ink)] if with_ring else []) + g


def void(ink, paper):
    """the fox in the void: the ring and the brow are ink, the fox is what is left out"""
    brow, r = 262, 412
    hc = (SNOUT[1] - brow) * math.tan(TH)
    top = SNOUT[1] * math.tan(TH)
    dx = math.sqrt(r * r - (500 - brow) ** 2)
    s = [ring(ink),
         f'<clipPath id="wedge"><polygon points="{500 - hc:.1f},{brow} {500 - top:.1f},0 {500 + top:.1f},0 {500 + hc:.1f},{brow}"/></clipPath>',
         f'<path clip-path="url(#wedge)" d="M {500 - dx:.1f},{brow} A {r},{r} 0 0 1 {500 + dx:.1f},{brow} Z" fill="{ink}"/>']
    for side in (-1, 1):
        xo = 500 + side * (hc - 30)
        s.append(f'<polygon points="{xo:.1f},{brow + 2} {xo + side * 22:.1f},{brow - 112} {xo - side * 118:.1f},{brow + 2}" fill="{paper}"/>')
    s += [eye(-1, cy=366), eye(1, cy=366)]
    # cheeks: two thin strokes that close the face on the snout
    for side in (-1, 1):
        a, b = (face_x(brow, side), brow), (face_x(640, side), 640)
        s.append(f'<line x1="{a[0]:.1f}" y1="{a[1]}" x2="{b[0]:.1f}" y2="{b[1]}" stroke="{ink}" stroke-width="16"/>')
    s.append(key(RED, y=600, gap=paper))
    return s


VARIANTS = {
    "a-solid-ring": lambda ink, paper: solid(ink, paper, True, shift=0, scale=0.86),
    "b-solid": lambda ink, paper: solid(ink, paper, False, shift=0, scale=1.3),
    "c-void": void,
    "icon": lambda ink, paper: solid(ink, paper, False, shift=6, scale=1.1),
}


def svg(name, dark=True, bg=True, radius=0):
    ink, paper = (SNOW, NIGHT) if dark else (NIGHT, SNOW)
    body = VARIANTS[name](ink, paper)
    back = f'<rect width="1000" height="1000" rx="{radius}" fill="{paper}"/>' if bg else ""
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1000" width="1000" height="1000">{back}{"".join(body)}</svg>'


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
    if sys.argv[2:] == ["icon"]:  # the app icon: the dark mark on a rounded tile, 1024 px
        f = out / "icon.svg"
        f.write_text(svg("icon", True, True, 228), encoding="utf-8")
        subprocess.run([VC, "convert", str(f), str(out / "icon.png"), "--scale", "1.024"], check=True, capture_output=True)
        sys.exit(print(out / "icon.png"))
    for name in (sys.argv[2:] or VARIANTS):
        for dark in (True, False):
            f = out / f"{name}-{'dark' if dark else 'light'}.svg"
            f.write_text(svg(name, dark), encoding="utf-8")
            subprocess.run([VC, "convert", str(f), str(f.with_suffix(".png")), "--scale", "0.5"], check=True, capture_output=True)
    print(out)
