"""Cornici dell'interfaccia a 960x540: finestre, barre, pulsanti, campi, schede.

Oro lavorato su blu notte, luce da sinistra in alto. Ogni immagine è un
riquadro a nove parti; i margini da usare stanno in FRAMES in
client/scripts/main.gd.

  python3 tools/pixelart/frames.py
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[2] / "client" / "assets" / "ui"


def c(v: int, a: int = 255) -> tuple[int, int, int, int]:
    return ((v >> 16) & 255, (v >> 8) & 255, v & 255, a)


INK = c(0x0B0A1A)
GOLD = [c(0x4A2C14), c(0x7D4E1E), c(0xB57C2C), c(0xE0AE48), c(0xF8DC86), c(0xFFF6CC)]
NIGHT = [c(0x0E1130), c(0x141A42), c(0x1B2453), c(0x243068)]
STEEL = [c(0x23222E), c(0x383847), c(0x525365), c(0x717385), c(0x9395A2)]


def rounded(x: int, y: int, w: int, h: int, r: int) -> bool:
    """Dentro il rettangolo con gli angoli smussati di `r` pixel."""
    return min(x, w - 1 - x) + min(y, h - 1 - y) >= r and 0 <= x < w and 0 <= y < h


def window(size: int = 48, alpha: int = 255, ornate: bool = True) -> Image.Image:
    im = Image.new("RGBA", (size, size))
    n = size
    for y in range(n):
        for x in range(n):
            if not rounded(x, y, n, n, 3):
                continue
            d = min(x, y, n - 1 - x, n - 1 - y)
            if min(x, n - 1 - x) + min(y, n - 1 - y) == 3:
                d = 0
            top, left = y == d, x == d
            lit = top or left
            if d == 0:
                col = INK
            elif d == 1:
                col = GOLD[4] if lit else GOLD[2]
            elif d == 2:
                col = GOLD[3] if lit else GOLD[1]
            elif d == 3:
                col = GOLD[1] if lit else GOLD[3]
            elif d == 4:
                col = INK
            else:
                # Trama diagonale appena visibile, che si ripete ogni 8 pixel.
                k = 2 if (x + y) % 8 == 0 else (1 if (x - y) % 8 == 0 else 1)
                col = NIGHT[k][:3] + (alpha,)
                if d == 5:
                    col = NIGHT[0][:3] + (alpha,)
            im.putpixel((x, y), col)
    if ornate:
        corner(im)
    return im


def corner(im: Image.Image) -> None:
    """Borchie agli angoli, con una gemma blu."""
    art = [
        "..kkkkkk....",
        ".k555443kk..",
        "k54444332k..",
        "k5433333221k",
        "k54kkkk32210",
        "k43kGgk321k.",
        "k43kgbk321k.",
        "k33kkkk21k..",
        ".k3222221k..",
        ".k322111k...",
        "..k221kk....",
        "...k10......",
    ]
    gem = {"G": c(0xD6F2FF), "g": c(0x5AA8F0), "b": c(0x2450A8), "k": INK}
    n = im.width
    for y, row in enumerate(art):
        for x, ch in enumerate(row):
            if ch == ".":
                continue
            col = gem[ch] if ch in gem else GOLD[int(ch)]
            for px, py in ((x, y), (n - 1 - x, y), (x, n - 1 - y), (n - 1 - x, n - 1 - y)):
                im.putpixel((px, py), col)


def button(face: list[int], rim: list, pressed: bool = False) -> Image.Image:
    w, h = 32, 24
    im = Image.new("RGBA", (w, h))
    tones = [c(v) for v in face]
    for y in range(h):
        for x in range(w):
            if not rounded(x, y, w, h, 2):
                continue
            d = min(x, y, w - 1 - x, h - 1 - y)
            if min(x, w - 1 - x) + min(y, h - 1 - y) == 2:
                d = 0
            lit = (y == d or x == d) != pressed
            if d == 0:
                col = INK
            elif d == 1:
                col = rim[1] if lit else rim[0]
            elif d == 2:
                col = tones[0] if pressed else (tones[4] if lit else tones[0])
            else:
                # Faccia a tre fasce con un filo di retino fra l'una e l'altra.
                k = y / h
                if pressed:
                    k = 1 - k
                band = 3 if k < 0.36 else (2 if k < 0.68 else 1)
                if abs(k - 0.36) < 0.03 or abs(k - 0.68) < 0.03:
                    band -= (x + y) % 2
                col = tones[max(1, band)]
            im.putpixel((x, y), col)
    for x, y in ((3, 3), (w - 4, 3), (3, h - 4), (w - 4, h - 4)):
        im.putpixel((x, y), rim[2] if not pressed else rim[0])
    return im


def field() -> Image.Image:
    im = button([0x07081A, 0x0B0E26, 0x0E1230, 0x0E1230, 0x07081A], [GOLD[1], GOLD[2], GOLD[3]], True)
    return im


def slot() -> Image.Image:
    """Cornice sottile per ritratti e icone (interno trasparente)."""
    n = 24
    im = Image.new("RGBA", (n, n))
    for y in range(n):
        for x in range(n):
            d = min(x, y, n - 1 - x, n - 1 - y)
            if d < 3 and rounded(x, y, n, n, 1):
                lit = x == d or y == d
                im.putpixel((x, y), INK if d in (0, 2) else (GOLD[4] if lit else GOLD[2]))
    return im


def check(on: bool) -> Image.Image:
    im = button([0x07081A, 0x0B0E26, 0x141A42, 0x141A42, 0x07081A], [GOLD[1], GOLD[3], GOLD[4]], True).crop((0, 0, 8, 24))
    box = Image.new("RGBA", (14, 14))
    for y in range(14):
        for x in range(14):
            d = min(x, y, 13 - x, 13 - y)
            if rounded(x, y, 14, 14, 1):
                box.putpixel((x, y), INK if d == 0 else (GOLD[3 if x == 1 or y == 1 else 2] if d == 1 else c(0x0E1230)))
    del im
    if on:
        for x, y in ((3, 7), (4, 8), (5, 9), (6, 8), (7, 7), (8, 6), (9, 5), (10, 4)):
            for k, col in ((0, c(0xD9EE8C)), (1, c(0x78B547))):
                box.putpixel((x, y + k), col)
    return box


def logo(text: str = "TACTICA") -> Image.Image:
    """Il titolo: lettere del font ingrandite 4 volte con Scale2x, in oro sbalzato."""
    import font15

    rows = [""] * 9
    for ch in text:
        g = font15.glyph(ch)[3:12]
        rows = [a + b + "." for a, b in zip(rows, g)]
    grid = [[v == "#" for v in r] for r in rows]
    for _ in range(2):  # Scale2x: raddoppia arrotondando le diagonali.
        h, w = len(grid), len(grid[0])
        at = lambda x, y, g=grid, w=w, h=h: 0 <= x < w and 0 <= y < h and g[y][x]
        big = [[False] * (w * 2) for _ in range(h * 2)]
        for y in range(h):
            for x in range(w):
                p, a, b, cc, d = at(x, y), at(x, y - 1), at(x + 1, y), at(x - 1, y), at(x, y + 1)
                big[y * 2][x * 2] = a if cc == a and cc != d and a != b else p
                big[y * 2][x * 2 + 1] = b if a == b and a != cc and b != d else p
                big[y * 2 + 1][x * 2] = cc if d == cc and d != b and cc != a else p
                big[y * 2 + 1][x * 2 + 1] = d if b == d and b != a and d != cc else p
        grid = big
    h, w = len(grid), len(grid[0])
    im = Image.new("RGBA", (w + 6, h + 9))
    on = lambda x, y: 0 <= x < w and 0 <= y < h and grid[y][x]
    for y in range(-2, h + 6):
        for x in range(-2, w + 4):
            if on(x, y):
                edge = not (on(x - 1, y) and on(x, y - 1))
                low = not (on(x + 1, y) and on(x, y + 1))
                k = y / h
                band = 4 if k < 0.3 else (3 if k < 0.52 else (2 if k < 0.6 else 3))
                col = GOLD[5] if edge else (GOLD[1] if low else GOLD[band])
                if not edge and not low and abs(k - 0.3) < 0.03 and (x + y) % 2:
                    col = GOLD[3]
            elif any(on(x + i, y + j) for i in (-2, -1, 0, 1, 2) for j in (-2, -1, 0, 1, 2) if abs(i) + abs(j) < 3):
                col = INK
            elif any(on(x - i, y - i - 1) for i in range(1, 4)):
                col = c(0x3A0F1C)  # Spessore, in basso a destra.
            else:
                continue
            im.putpixel((x + 2, y + 2), col)
    return im


def bar(fill: bool) -> Image.Image:
    im = Image.new("RGBA", (12, 10))
    for y in range(10):
        for x in range(12):
            d = min(x, y, 11 - x, 9 - y)
            if not rounded(x, y, 12, 10, 1):
                continue
            if fill:
                im.putpixel((x, y), c([0xF8DC86, 0xE0AE48, 0xE0AE48, 0xB57C2C, 0x7D4E1E][min(4, max(0, y - 2))] if d >= 2 else 0, 255 if d >= 2 else 0))
            else:
                im.putpixel((x, y), INK if d == 0 else (GOLD[1] if d == 1 else c(0x0E1230)))
    return im


def build() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    pics = {
        "window": window(),
        "bar": window(24, 255, False),
        "button": button([0x10153A, 0x1D2860, 0x293A80, 0x37509F, 0x5F82CC], [GOLD[1], GOLD[3], GOLD[4]]),
        "button_hover": button([0x1B2560, 0x2E459A, 0x4364C0, 0x5C86DC, 0x9CC4F8], [GOLD[2], GOLD[5], GOLD[5]]),
        "button_pressed": button([0x0B0E2A, 0x1A2456, 0x233270, 0x2C3F86, 0x3C57A4], [GOLD[1], GOLD[3], GOLD[4]], True),
        "button_disabled": button([0x16171F, 0x24252F, 0x2D2E3A, 0x363744, 0x4A4B5A], STEEL[1:4]),
        "main": button([0x3A0F1C, 0x6B1C2A, 0x97303A, 0xBE4A48, 0xEC8A72], [GOLD[1], GOLD[3], GOLD[4]]),
        "main_hover": button([0x561A28, 0x92303C, 0xC44A4A, 0xE66C5C, 0xFFB898], [GOLD[2], GOLD[5], GOLD[5]]),
        "field": field(),
        "slot": slot(),
        "logo": logo(),
        "bar_back": bar(False),
        "bar_fill": bar(True),
        "check_on": check(True),
        "check_off": check(False),
    }
    for name, im in pics.items():
        im.save(OUT / f"{name}.png")
    print(f"ui/: {len(pics)} cornici")


if __name__ == "__main__":
    build()
