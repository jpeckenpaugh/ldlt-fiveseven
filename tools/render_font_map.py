#!/usr/bin/env python3
"""Render the FiveSeven font map from src/tables.rs into a PNG."""

import re
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "font-map.png"

BG = "#0f141b"
CELL = "#18212c"
CELL_ALT = "#1c2734"
BORDER = "#2b3948"
INK = "#f2f5f8"
MUTED = "#8fa0b3"
ACCENT = "#ffcc66"


def load_font(size, bold=False):
    for path, index in (
        ("/System/Library/Fonts/Menlo.ttc", 1 if bold else 0),
        ("/System/Library/Fonts/Menlo.ttc", 0),
        ("/Library/Fonts/Menlo.ttc", 0),
    ):
        try:
            return ImageFont.truetype(path, size, index=index)
        except OSError:
            pass
    return ImageFont.load_default()


def load_glyphs():
    src = (ROOT / "src" / "tables.rs").read_text()
    ranges = [
        (int(a, 16), int(b, 16), int(base))
        for a, b, base in re.findall(
            r"\((0x[0-9A-Fa-f]+), (0x[0-9A-Fa-f]+), (\d+)\)",
            src[src.index("FIVESEVEN_RANGES"):src.index("FIVESEVEN_PACKED")],
        )
    ]
    packed = []
    for vals, _cp in re.findall(
        r"\[([^\]]+)\], // U\+([0-9A-Fa-f]+)",
        src[src.index("FIVESEVEN_PACKED"):],
    ):
        packed.append([int(x, 16) for x in re.findall(r"0x[0-9A-Fa-f]+", vals)])
    glyphs = {}
    for a, b, base in ranges:
        for offset, cp in enumerate(range(a, b + 1)):
            bs = packed[base + offset]
            w = sum(byte << (8 * i) for i, byte in enumerate(bs))
            rows = [(w >> (5 * r)) & 0x1F for r in range(7)]
            dy = (w >> 35) & 0x3
            glyphs[cp] = (rows, dy)
    return glyphs


CP437_CONTROL = {
    0x01: "☺", 0x02: "☻", 0x03: "♥", 0x04: "♦", 0x05: "♣", 0x06: "♠",
    0x07: "•", 0x08: "◘", 0x09: "○", 0x0A: "◙", 0x0B: "♂", 0x0C: "♀",
    0x0D: "♪", 0x0E: "♫", 0x0F: "☼", 0x10: "►", 0x11: "◄", 0x12: "↕",
    0x13: "‼", 0x14: "¶", 0x15: "§", 0x16: "▬", 0x17: "↨", 0x18: "↑",
    0x19: "↓", 0x1A: "→", 0x1B: "←", 0x1C: "∟", 0x1D: "↔", 0x1E: "▲",
    0x1F: "▼", 0x7F: "⌂",
}


def cp437_table():
    out = []
    for byte in range(256):
        if byte == 0:
            out.append(None)
        elif byte in CP437_CONTROL:
            out.append(ord(CP437_CONTROL[byte]))
        elif 0x20 <= byte <= 0x7E:
            out.append(byte)
        else:
            out.append(ord(bytes([byte]).decode("cp437")))
    return out


def draw_glyph(draw, rows, x, y, scale, color, dy=0):
    oy = y + dy * scale
    for r, row in enumerate(rows):
        for c in range(5):
            if row & (1 << (4 - c)):
                draw.rectangle(
                    [
                        x + c * scale,
                        oy + r * scale,
                        x + (c + 1) * scale - 1,
                        oy + (r + 1) * scale - 1,
                    ],
                    fill=color,
                )


def main():
    glyphs = load_glyphs()
    cp437 = cp437_table()
    cp437_set = {cp for cp in cp437 if cp}
    extended = sorted(cp for cp in glyphs if cp not in cp437_set)

    width = 1232
    margin = 56
    label_font = load_font(11)
    label_font_small = load_font(10)
    title_font = load_font(30, bold=True)
    subtitle_font = load_font(14)
    section_font = load_font(18, bold=True)
    footer_font = load_font(11)

    # Layout
    top = 42
    header_h = 112
    section_gap = 34
    cell_w1, cell_h1, scale1 = 70, 78, 4
    grid1_h = 16 * cell_h1
    y1_label = top + header_h
    y1 = y1_label + 36
    y2_label = y1 + grid1_h + section_gap
    cols2, cell_w2, cell_h2, scale2 = 20, 56, 56, 3
    y2 = y2_label + 36
    rows2 = (len(extended) + cols2 - 1) // cols2
    height = y2 + rows2 * cell_h2 + 62

    img = Image.new("RGB", (width, height), BG)
    d = ImageDraw.Draw(img)

    d.text((margin, top), "FiveSeven 5×7 Bitmap Font", font=title_font, fill=INK)
    d.text(
        (margin + 1, top + 44),
        "Full ANSI coverage  ·  ASCII 95/95  ·  Windows-1252 218/218  ·  "
        "CP437 all 255 non-NUL bytes  ·  592 glyphs",
        font=subtitle_font,
        fill=MUTED,
    )
    d.rectangle([margin, top + 78, width - margin, top + 80], fill=BORDER)

    # Section 1: CP437 / ANSI byte map
    d.text(
        (margin, y1_label),
        "CP437 / ANSI map",
        font=section_font,
        fill=ACCENT,
    )
    d.text(
        (margin + 190, y1_label + 5),
        "16 × 16 bytes  ·  U+0001–U+001F graphics, printable ASCII, and 0x80–0xFF",
        font=footer_font,
        fill=MUTED,
    )

    grid_x = (width - 16 * cell_w1) // 2
    for byte in range(256):
        col, row = byte % 16, byte // 16
        x = grid_x + col * cell_w1
        y = y1 + row * cell_h1
        fill = CELL_ALT if (row + col) % 2 else CELL
        d.rounded_rectangle(
            [x + 3, y + 3, x + cell_w1 - 4, y + cell_h1 - 4],
            radius=7,
            fill=fill,
            outline=BORDER,
        )
        d.text((x + 9, y + 7), f"{byte:02X}", font=label_font, fill=MUTED)
        cp = cp437[byte]
        if cp and cp in glyphs:
            rows, dy = glyphs[cp]
            gx = x + (cell_w1 - 5 * scale1) // 2
            gy = y + 28
            draw_glyph(d, rows, gx, gy, scale1, INK, dy)

    # Section 2: Extended Unicode repertoire
    d.text(
        (margin, y2_label),
        f"Extended Unicode repertoire  ·  {len(extended)} glyphs outside CP437",
        font=section_font,
        fill=ACCENT,
    )
    grid_x2 = (width - cols2 * cell_w2) // 2
    for idx, cp in enumerate(extended):
        col, row = idx % cols2, idx // cols2
        x = grid_x2 + col * cell_w2
        y = y2 + row * cell_h2
        fill = CELL_ALT if (row + col) % 2 else CELL
        d.rounded_rectangle(
            [x + 2, y + 2, x + cell_w2 - 3, y + cell_h2 - 3],
            radius=6,
            fill=fill,
            outline=BORDER,
        )
        d.text(
            (x + 7, y + 4),
            f"{cp:04X}",
            font=label_font_small,
            fill=MUTED,
        )
        rows, dy = glyphs[cp]
        gx = x + (cell_w2 - 5 * scale2) // 2
        gy = y + 22
        draw_glyph(d, rows, gx, gy, scale2, INK, dy)

    d.text(
        (margin, height - 38),
        "Glyphs are shown from the actual 5×7 packed tables: 4× in the ANSI map, 3× in the extended map. "
        "Smooth antialiased masks for scales 2–8 are generated at runtime.",
        font=footer_font,
        fill=MUTED,
    )

    OUT.parent.mkdir(parents=True, exist_ok=True)
    img.save(OUT)
    print(f"wrote {OUT} ({img.width}x{img.height}), extended glyphs: {len(extended)}")


if __name__ == "__main__":
    main()
