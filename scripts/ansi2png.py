#!/usr/bin/env python3
"""Draw terminal output (text with ANSI colour codes) as a PNG image.

    mp --color=always README.md | scripts/ansi2png.py -o out.png --title 'mp README.md'

The script draws each character in a fixed cell, as a terminal does, so that
box-drawing characters join. It needs Pillow and the DejaVu fonts.
"""

import argparse
import re
import sys
import unicodedata
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

FONT_DIRS = [
    "/usr/share/fonts/truetype/dejavu",
    "/usr/share/fonts/dejavu-sans-mono-fonts",
    "/usr/share/fonts/TTF",
    "/Library/Fonts",
    str(Path.home() / "Library/Fonts"),
    str(Path.home() / ".local/share/fonts"),
]

# Window colours: background, text, title bar, title text.
WINDOWS = {
    "dark": ((22, 24, 29), (212, 215, 221), (38, 41, 49), (150, 155, 165)),
    "light": ((255, 255, 255), (36, 41, 47), (233, 235, 239), (95, 100, 110)),
}

BASE16 = [
    (0, 0, 0), (205, 49, 49), (13, 188, 121), (229, 229, 16),
    (36, 114, 200), (188, 63, 188), (17, 168, 205), (229, 229, 229),
    (102, 102, 102), (241, 76, 76), (35, 209, 139), (245, 245, 67),
    (59, 142, 234), (214, 112, 214), (41, 184, 219), (255, 255, 255),
]  # fmt: skip


def xterm(n):
    """Return the RGB value of colour n in the xterm 256-colour palette."""
    if n < 16:
        return BASE16[n]
    if n < 232:
        n -= 16
        steps = (0, 95, 135, 175, 215, 255)
        return (steps[n // 36], steps[n // 6 % 6], steps[n % 6])
    grey = 8 + 10 * (n - 232)
    return (grey, grey, grey)


def find_font(name):
    for d in FONT_DIRS:
        path = Path(d) / name
        if path.exists():
            return str(path)
    sys.exit(f"ansi2png: cannot find the font {name}")


class Fonts:
    """The four styles of the monospace font, and a fallback for symbols."""

    def __init__(self, size):
        def load(name):
            return ImageFont.truetype(find_font(name), size)

        self.styles = {
            (False, False): load("DejaVuSansMono.ttf"),
            (True, False): load("DejaVuSansMono-Bold.ttf"),
            (False, True): load("DejaVuSansMono-Oblique.ttf"),
            (True, True): load("DejaVuSansMono-BoldOblique.ttf"),
        }
        self.fallback = load("DejaVuSans.ttf")
        regular = self.styles[(False, False)]
        self.ascent, self.descent = regular.getmetrics()
        self.cell_w = round(regular.getlength("M"))
        self.cell_h = self.ascent + self.descent
        self._missing = self._bitmap("\U0010ffff")
        self._has = {}

    def _bitmap(self, ch):
        img = Image.new("L", (self.cell_w * 2, self.cell_h), 0)
        ImageDraw.Draw(img).text((0, 0), ch, font=self.styles[(False, False)], fill=255)
        return img.tobytes()

    def pick(self, ch, bold, italic):
        """Return the font for ch, and True if it is the monospace font."""
        font = self.styles[(bold, italic)]
        if ch not in self._has:
            self._has[ch] = ch.isascii() or self._bitmap(ch) != self._missing
        return (font, True) if self._has[ch] else (self.fallback, False)


SGR = re.compile(r"\x1b\[([0-9;]*)m")
OSC = re.compile(r"\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)")


def parse(text, default_fg):
    """Return a list of lines. Each line is a list of (char, style) cells."""
    style = {"fg": None, "bg": None, "bold": False, "dim": False,
             "italic": False, "underline": False, "strike": False}  # fmt: skip
    reset = dict(style)
    lines = []
    for raw in OSC.sub("", text).split("\n"):
        cells = []
        pos = 0
        for m in SGR.finditer(raw):
            cells += [(c, dict(style)) for c in raw[pos : m.start()]]
            pos = m.end()
            codes = [int(c) if c else 0 for c in m.group(1).split(";")]
            i = 0
            while i < len(codes):
                c = codes[i]
                if c == 0:
                    style = dict(reset)
                elif c in (1, 2, 3, 4, 9):
                    key = {1: "bold", 2: "dim", 3: "italic", 4: "underline", 9: "strike"}[c]
                    style[key] = True
                elif c == 22:
                    style["bold"] = style["dim"] = False
                elif c in (23, 24, 29):
                    style[{23: "italic", 24: "underline", 29: "strike"}[c]] = False
                elif c in (38, 48):
                    key = "fg" if c == 38 else "bg"
                    if codes[i + 1] == 5:
                        style[key] = xterm(codes[i + 2])
                        i += 2
                    else:
                        style[key] = tuple(codes[i + 2 : i + 5])
                        i += 4
                elif c in (39, 49):
                    style["fg" if c == 39 else "bg"] = None
                elif 30 <= c <= 37 or 90 <= c <= 97:
                    style["fg"] = BASE16[c - 30 if c < 90 else c - 82]
                elif 40 <= c <= 47 or 100 <= c <= 107:
                    style["bg"] = BASE16[c - 40 if c < 100 else c - 92]
                i += 1
        cells += [(c, dict(style)) for c in raw[pos:]]
        lines.append(cells)
    while lines and not lines[-1]:
        lines.pop()
    return lines


def width(ch):
    if unicodedata.combining(ch):
        return 0
    return 2 if unicodedata.east_asian_width(ch) in "WF" else 1


def blend(fg, bg, amount):
    return tuple(round(b + (f - b) * amount) for f, b in zip(fg, bg))


def render(lines, title, theme, cols, size):
    bg, fg, bar, bar_fg = WINDOWS[theme]
    fonts = Fonts(size)
    cw, ch = fonts.cell_w, fonts.cell_h
    cols = max([cols] + [sum(width(c) for c, _ in line) for line in lines])
    pad_x, pad_y = cw * 2, ch
    bar_h = round(ch * 1.9)
    img_w = cols * cw + 2 * pad_x
    img_h = bar_h + len(lines) * ch + 2 * pad_y

    img = Image.new("RGB", (img_w, img_h), bg)
    draw = ImageDraw.Draw(img)

    # Title bar with three window buttons.
    draw.rectangle([0, 0, img_w, bar_h], fill=bar)
    r = round(ch * 0.3)
    for i, colour in enumerate([(255, 95, 87), (254, 188, 46), (40, 200, 64)]):
        cx = pad_x + r + i * round(r * 3.4)
        draw.ellipse([cx - r, bar_h // 2 - r, cx + r, bar_h // 2 + r], fill=colour)
    title_font = fonts.styles[(False, False)]
    draw.text((img_w // 2, bar_h // 2), title, font=title_font, fill=bar_fg, anchor="mm")

    line_w = max(1, round(size / 14))
    for row, line in enumerate(lines):
        y = bar_h + pad_y + row * ch
        col = 0
        for c, st in line:
            w = width(c)
            if w == 0:
                continue
            x = pad_x + col * cw
            cell_bg = st["bg"] or bg
            cell_fg = st["fg"] or fg
            if st["dim"]:
                cell_fg = blend(cell_fg, cell_bg, 0.6)
            if st["bg"]:
                draw.rectangle([x, y, x + w * cw - 1, y + ch - 1], fill=cell_bg)
            if c != " ":
                font, mono = fonts.pick(c, st["bold"], st["italic"])
                if mono:
                    draw.text((x, y + fonts.ascent), c, font=font, fill=cell_fg, anchor="ls")
                else:
                    centre = (x + w * cw / 2, y + fonts.ascent)
                    draw.text(centre, c, font=font, fill=cell_fg, anchor="ms")
            if st["underline"]:
                uy = y + fonts.ascent + round(fonts.descent * 0.45)
                draw.rectangle([x, uy, x + w * cw - 1, uy + line_w - 1], fill=cell_fg)
            if st["strike"]:
                sy = y + fonts.ascent - round(size * 0.27)
                draw.rectangle([x, sy, x + w * cw - 1, sy + line_w - 1], fill=cell_fg)
            col += w

    # Round the corners of the window. The area outside is transparent.
    mask = Image.new("L", (img_w * 2, img_h * 2), 0)
    radius = round(ch * 0.55) * 2
    ImageDraw.Draw(mask).rounded_rectangle(
        [0, 0, img_w * 2 - 1, img_h * 2 - 1], radius=radius, fill=255
    )
    img.putalpha(mask.resize((img_w, img_h), Image.LANCZOS))
    return img


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("-o", "--output", required=True, help="PNG file to write")
    ap.add_argument("--title", default="", help="text for the title bar")
    ap.add_argument("--theme", choices=sorted(WINDOWS), default="dark")
    ap.add_argument("--cols", type=int, default=0, help="minimum width in columns")
    ap.add_argument("--size", type=int, default=28, help="font size in pixels")
    args = ap.parse_args()

    lines = parse(sys.stdin.read(), WINDOWS[args.theme][1])
    img = render(lines, args.title, args.theme, args.cols, args.size)
    img.save(args.output, optimize=True)
    print(f"{args.output}: {img.width}x{img.height}", file=sys.stderr)


if __name__ == "__main__":
    main()
