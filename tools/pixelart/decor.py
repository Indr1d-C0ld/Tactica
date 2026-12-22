"""Vegetazione e oggetti della mappa, disegnati alla scala dello schermo.

A ingrandimento 1 un pixel del disegno è un pixel del gioco (960x540). La luce
viene da sinistra in alto, come nel terreno dipinto da client-ext/src/paint.rs,
e le rampe di colore sono le stesse.

Scrive client/assets/decor.png e decor.json: per ogni nome "bioma/tipo" la
lista dei riquadri [x, y, larghezza, altezza]; il piede è al centro in basso.

  python3 tools/pixelart/decor.py [anteprima.png]
"""

from __future__ import annotations

import json
import math
import random
import sys
from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[2] / "client" / "assets"


def ramp(*cols: int) -> list[tuple[int, int, int, int]]:
    return [((c >> 16) & 255, (c >> 8) & 255, c & 255, 255) for c in cols]


LEAF = {
    "meadow": ramp(0x12282A, 0x1C4431, 0x2A6238, 0x43853F, 0x6BAA48, 0x9CCB59, 0xD0E987),
    "marsh": ramp(0x111F20, 0x1C332E, 0x2C4A3A, 0x426446, 0x5F8053, 0x86A065, 0xB4C388),
    "highlands": ramp(0x13262C, 0x1D3E3E, 0x2B5A4C, 0x427A59, 0x669A68, 0x95BB80, 0xCBDCA8),
    "desert": ramp(0x23301F, 0x3A4A28, 0x566632, 0x76833F, 0x9A9F50, 0xBFBC69, 0xE2DB92),
    "volcano": ramp(0x1B171B, 0x31272A, 0x4C3A35, 0x6D5340, 0x927052, 0xB5946B, 0xD8BE92),
}
AUTUMN = ramp(0x34161C, 0x5F2420, 0x923A22, 0xC25C28, 0xE38A38, 0xF5B957, 0xFFE294)
PINK = ramp(0x3E1B3A, 0x6E2F56, 0xA34B74, 0xD0708F, 0xEE9CB0, 0xFBC6CC, 0xFFECEA)
BARK = ramp(0x1E1418, 0x352222, 0x51352B, 0x714D38, 0x946B4A, 0xB88E64, 0xD9B78A)
ASH = ramp(0x141015, 0x241C22, 0x3A2E34, 0x55464A, 0x746367, 0x96858A, 0xB9ABAE)
STONE = {
    "meadow": ramp(0x23222E, 0x383847, 0x525365, 0x717385, 0x9395A2, 0xB7B9BE, 0xDDDCD7),
    "highlands": ramp(0x23222E, 0x383847, 0x525365, 0x717385, 0x9395A2, 0xB7B9BE, 0xDDDCD7),
    "marsh": ramp(0x1E292B, 0x31403E, 0x4A5B53, 0x677769, 0x889481, 0xAAB29B, 0xCFD2BA),
    "desert": ramp(0x3B2430, 0x5C3A3D, 0x82564A, 0xA77A5C, 0xC79E76, 0xE0C197, 0xF4E2C0),
    "volcano": ramp(0x17141C, 0x28232D, 0x3C3540, 0x544B55, 0x70656C, 0x8E8286, 0xB1A5A3),
}
GRASS = {
    "meadow": ramp(0x1B3A2C, 0x275733, 0x387737, 0x52963B, 0x78B547, 0xA6D35C, 0xD9EE8C),
    "marsh": ramp(0x1A2D2A, 0x274236, 0x395A3E, 0x517348, 0x708D57, 0x97AB6C, 0xC4CD90),
    "highlands": ramp(0x1D3438, 0x2B4E47, 0x3F6D54, 0x5A8C60, 0x80AA72, 0xADC88D, 0xDDE6B8),
    "desert": ramp(0x3A3420, 0x574B29, 0x7A6A33, 0x9C8A42, 0xBCA956, 0xD8C877, 0xEFE5A4),
    "volcano": ramp(0x272326, 0x3D3732, 0x564E3E, 0x72664A, 0x90825E, 0xAEA27A, 0xCFC6A2),
}
CACTUS = ramp(0x142A2A, 0x1F4638, 0x2F6645, 0x4A8751, 0x72A85F, 0xA3C878, 0xD9E8A6)
CRYSTAL = ramp(0x4A1022, 0x861E30, 0xC83C34, 0xF2703A, 0xFFA850, 0xFFDA86, 0xFFF8DC)
SNOW = ramp(0x4A5A86, 0x6D80AA, 0x93A7C8, 0xB8CBE0, 0xD6E4EE, 0xEEF6F8, 0xFFFFFF)
CAP = ramp(0x3C1424, 0x6A1E30, 0xA0303A, 0xCF4C40, 0xEE7A54, 0xFBB27C, 0xFFE2B4)
CREAM = ramp(0x5A463F, 0x84695A, 0xAE917A, 0xD0B89C, 0xE8D8BE, 0xF7EEDB, 0xFFFFFF)


class Pic:
    """Tela con toni: un pixel è (rampa, tono) e si converte alla fine."""

    def __init__(self, w: int, h: int, seed: int):
        self.w, self.h = w, h
        self.px: dict[tuple[int, int], tuple[list, float]] = {}
        self.r = random.Random(seed)

    def put(self, x: float, y: float, r: list, t: float) -> None:
        x, y = math.floor(x), math.floor(y)
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[x, y] = (r, t)

    def image(self, outline: bool = True) -> Image.Image:
        im = Image.new("RGBA", (self.w, self.h), (0, 0, 0, 0))
        for (x, y), (r, t) in self.px.items():
            if outline:
                # Contorno selettivo: scuro in basso e a destra, assente in luce.
                if (x + 1, y) not in self.px or (x, y + 1) not in self.px:
                    t = min(t - 1.6, 1.4)
                elif (x - 1, y) not in self.px:
                    t -= 0.7
            im.putpixel((x, y), r[max(0, min(6, round(t)))])
        return im


def trunk(p: Pic, x: float, y0: float, y1: float, w0: float, w1: float, r: list, lean: float = 0.0) -> None:
    for y in range(int(y0), int(y1) + 1):
        k = (y - y0) / max(1, y1 - y0)
        w = w0 + (w1 - w0) * k * k
        cx = x + lean * (1 - k) + math.sin(y * 0.35) * 0.4
        lo, hi = math.floor(cx - w / 2), math.ceil(cx + w / 2)
        for xx in range(lo, hi):
            s = (xx + 0.5 - cx) / max(1.0, w / 2)
            bark = 0.8 if (xx * 3 + y * 5 // 3) % 5 == 0 else 0.0
            p.put(xx, y, r, 3.6 - s * 2.0 - bark - (0.9 if k < 0.25 else 0))


def roots(p: Pic, x: float, y: int, r: list) -> None:
    for d, n in ((-1, 5), (1, 4), (-1, 3)):
        for i in range(n):
            p.put(x + d * (1.5 + i), y - max(0, 2 - i), r, 3.4 - (d > 0) * 1.2 - i * 0.2)


def leaves(p: Pic, cx: float, cy: float, rx: float, ry: float, n: int, size: float, r: list, berries: list | None = None) -> None:
    """Chioma a ciuffi: quelli in ombra dietro, quelli in luce davanti."""
    spots = []
    for i in range(n):
        a, d = i * 2.39996, math.sqrt((i + 0.5) / n)
        spots.append((cx + math.cos(a) * rx * d + p.r.uniform(-1, 1), cy + math.sin(a) * ry * d + p.r.uniform(-1, 1)))
    spots.sort(key=lambda s: (s[0] - cx) / rx * -0.55 - (s[1] - cy) / ry)
    for sx, sy in spots:
        lit = -((sx - cx) / rx) * 0.5 - ((sy - cy) / ry) * 0.85
        rad = size * p.r.uniform(0.85, 1.15)
        for y in range(int(-rad - 1), int(rad + 2)):
            for x in range(int(-rad - 1), int(rad + 2)):
                d = math.hypot(x, y * 1.15) / rad
                if d + p.r.uniform(-0.16, 0.16) > 1.0:
                    continue
                loc = (-x * 0.6 - y) / rad
                t = 2.7 + lit * 1.5 + loc * 1.45
                if d > 0.78 and loc < 0:
                    t -= 1.0
                # Foglioline: coppie di pixel più chiare o più scure.
                k = p.r.random()
                t += 0.9 if k > 0.86 else (-0.8 if k < 0.12 else 0.0)
                p.put(sx + x, sy + y, r, t)
    if berries:
        for _ in range(max(3, n // 3)):
            sx, sy = p.r.choice(spots)
            x, y = sx + p.r.randint(-2, 2), sy + p.r.randint(-1, 2)
            if (math.floor(x), math.floor(y)) in p.px:
                p.put(x, y, berries, 4.6)
                p.put(x, y + 1, berries, 2.8)
                p.put(x - 1, y, berries, 5.6)


def broadleaf(b: str, seed: int, leaf: list | None = None, fruit: list | None = None) -> Image.Image:
    p = Pic(38, 46, seed)
    trunk(p, 19, 24, 44, 4.0, 7.0, BARK, p.r.uniform(-1.5, 1.5))
    roots(p, 19, 45, BARK)
    for s in (-1, 1):
        for i in range(7):
            p.put(19 + s * i, 30 - i, BARK, 3.0 - (s > 0))
            p.put(19 + s * i, 31 - i, BARK, 2.0)
    leaves(p, 19, 17, 13.0, 11.0, 20, 5.0, leaf or LEAF[b], fruit)
    return p.image()


def pine(b: str, seed: int, snow: bool = False) -> Image.Image:
    p = Pic(28, 48, seed)
    trunk(p, 14, 38, 46, 3.0, 5.0, BARK)
    leaf = LEAF[b]
    tiers = 5
    for k in range(tiers):  # Dal basso: i palchi alti coprono quelli bassi.
        top = 32 - k * 7.4
        half = 12.5 - k * 2.2
        tall = 11
        for y in range(tall):
            wid = half * (y + 1.2) / tall
            for x in range(-int(wid) - 1, int(wid) + 2):
                jag = wid + (1.6 if (x + k) % 3 == 0 else -0.6) * (y / tall)
                if abs(x) > jag:
                    continue
                t = 3.1 - x / half * 1.6 - (1.4 if y >= tall - 2 else 0) + (0.9 if (x * 2 + y) % 5 == 0 else 0)
                t -= 1.2 if y < 2 and k < tiers - 1 else 0
                r = leaf
                if snow and y < tall * 0.62 and x < half * 0.35 and (x + y * 3 + k) % 7 != 0:
                    r, t = SNOW, t + 1.9
                p.put(14 + x, top + y + (1 if x % 3 == 0 and y == tall - 1 else 0), r, t)
    return p.image()


def dead_tree(r: list, seed: int) -> Image.Image:
    p = Pic(36, 44, seed)

    def branch(x: float, y: float, a: float, length: float, w: float) -> None:
        steps = int(length)
        for i in range(steps):
            a += p.r.uniform(-0.16, 0.16)
            x += math.cos(a)
            y += math.sin(a)
            ww = max(1.0, w * (1 - i / steps * 0.55))
            for k in range(math.ceil(ww)):
                p.put(x - ww / 2 + k + 0.5, y, r, 4.4 - k * 1.3)
        if w > 1.2:
            for s in (-1, 1):
                branch(x, y, a + s * p.r.uniform(0.4, 0.85), length * p.r.uniform(0.55, 0.78), w * 0.6)

    branch(18, 43, -math.pi / 2, 15, 5.0)
    roots(p, 18, 43, r)
    return p.image()


def palm(seed: int) -> Image.Image:
    p = Pic(42, 48, seed)
    bend = p.r.choice([-1, 1]) * p.r.uniform(3, 6)
    for y in range(14, 47):
        k = (46 - y) / 32
        cx = 21 + bend * k * k
        w = 2.4 + (1 - k) * 2.2
        for x in range(math.floor(cx - w / 2), math.ceil(cx + w / 2)):
            p.put(x, y, BARK, 4.2 - (x + 0.5 - cx) / w * 3.6 - (1.3 if y % 3 == 0 else 0))
    hx, hy = 21 + bend, 14
    for a in (-2.95, -0.2, -2.45, -0.7, -1.95, -1.2, 2.85, 0.3):
        droop = p.r.uniform(0.045, 0.065)
        for i in range(1, 17):
            x = hx + math.cos(a) * i
            y = hy + math.sin(a) * i * 0.75 + droop * i * i * 0.75
            half = 2.6 * math.sin(min(1.0, i / 15) * math.pi * 0.85) + 0.6
            for k in range(-1, int(half) + 2):
                if k > 0 and i % 2 == 0 and k > half - 1:
                    continue
                p.put(x, y + k, LEAF["desert" if a > 0 else "meadow"], 4.7 - max(0, k) * 1.2 - (math.cos(a) > 0) * 0.7 - (k < 0) * -0.6)
    for dx, dy in ((-2, 1), (1, 2), (0, 0)):
        p.put(hx + dx, hy + dy + 1, BARK, 3)
        p.put(hx + dx + 1, hy + dy + 1, BARK, 2)
        p.put(hx + dx, hy + dy, BARK, 5)
    return p.image()


def bush(r: list, seed: int, berries: list | None = None) -> Image.Image:
    p = Pic(26, 18, seed)
    leaves(p, 13, 10.5, 8.2, 4.8, 11, 3.9, r, berries)
    return p.image()


def boulder(r: list, seed: int, moss: list | None = None) -> Image.Image:
    p = Pic(28, 20, seed)
    n = p.r.choice([2, 3])
    lumps = [(14 + p.r.uniform(-1, 1), 11.5, 8.0, 7.0)]
    if n > 1:
        lumps.append((6.5, 15.0, 4.8, 3.8))
    if n > 2:
        lumps.append((22.0, 15.5, 4.2, 3.4))
    for cx, cy, rx, ry in lumps:
        # Facce piane: la normale è presa a scatti.
        cuts = [(math.cos(a), math.sin(a), p.r.uniform(0.78, 0.98)) for a in [i * math.tau / 7 + p.r.uniform(-0.3, 0.3) for i in range(7)]]
        ridge = p.r.uniform(-0.25, 0.1)
        for y in range(int(cy - ry), int(cy + ry) + 1):
            for x in range(int(cx - rx), int(cx + rx) + 1):
                u, v = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
                if v > 0.75 or any(u * a + v * b > c for a, b, c in cuts):
                    continue
                if v < -0.35 - u * 0.25:
                    t = 5.3
                elif u < ridge + v * 0.35:
                    t = 4.1
                else:
                    t = 2.4
                t += (p.r.random() > 0.88) * 0.9 - (p.r.random() > 0.9) * 0.9
                if moss and v < -0.2 and p.r.random() < 0.55 - u * 0.3:
                    p.put(x, y, moss, t - 0.6)
                else:
                    p.put(x, y, r, t)
    return p.image()


def tuft(r: list, seed: int, tall: int = 13, n: int = 13, heads: list | None = None) -> Image.Image:
    p = Pic(22, tall + 8, seed)
    base = tall + 7
    for i in range(n):
        x0 = 11 + p.r.uniform(-4, 4)
        lean = (x0 - 11) * 0.16 + p.r.uniform(-0.25, 0.25)
        length = tall * p.r.uniform(0.6, 1.05)
        tone = p.r.uniform(-0.8, 0.8)
        for k in range(int(length)):
            q = k / length
            x = x0 + lean * k * (0.5 + q)
            p.put(x, base - k, r, 1.6 + q * 3.4 + tone)
            if q < 0.45:
                p.put(x + 1, base - k, r, 1.0 + q * 3 + tone)
        if heads and i % 3 == 0:
            for k in range(5):
                p.put(x, base - length - k + 1, heads, 3.6 - k * 0.1)
                p.put(x + 1, base - length - k + 1, heads, 2.2)
    return p.image(outline=False)


def fern(r: list, seed: int) -> Image.Image:
    p = Pic(28, 18, seed)
    for a in (-2.8, -2.35, -1.9, -1.25, -0.8, -0.35):
        for i in range(12):
            x = 14 + math.cos(a) * i
            y = 16 + math.sin(a) * i * 0.95 + 0.055 * i * i
            for k in (-1, 0, 1):
                if k == 0 or i % 2 == 0:
                    p.put(x + k * 0.4, y + k, r, 4.6 - (math.cos(a) > 0) * 1.1 - k * 0.9 - (i < 3) * 1.6)
    return p.image(outline=False)


def flowers(b: str, seed: int, cols: list[list]) -> Image.Image:
    p = Pic(20, 15, seed)
    for i in range(6):
        x, y = 3 + i * 2.7 + p.r.uniform(-0.8, 0.8), 4 + p.r.randint(0, 5)
        for k in range(y + 1, 14):
            p.put(x + 0.2 * math.sin(k), k, GRASS[b], 2.6 + (k % 3 == 0) * 1.4)
        p.put(x - 1, 11 + i % 2, GRASS[b], 4.4)
        c = cols[i % len(cols)]
        for dx, dy, t in ((0, -1, 5.4), (-1, 0, 5.0), (1, 0, 3.8), (0, 1, 3.4)):
            p.put(x + dx, y + dy, c, t)
        p.put(x, y, AUTUMN, 5.4)
    return p.image(outline=False)


def mushrooms(seed: int) -> Image.Image:
    p = Pic(20, 17, seed)
    for cx, top, rad in ((6, 7, 4.2), (13, 4, 5.4), (16, 11, 2.6)):
        for y in range(int(top), 16):
            for x in (-1, 0, 1):
                p.put(cx + x, y, CREAM, 4.4 - x * 1.3 - (y < top + 2) * 1.4)
        for y in range(int(-rad), 2):
            for x in range(int(-rad - 1), int(rad + 2)):
                if (x / (rad + 0.6)) ** 2 + (y / rad) ** 2 <= 1.0:
                    spot = (x * 5 + y * 3 + seed) % 9 == 0 and y < 0
                    p.put(cx + x, top + y, CREAM if spot else CAP, 5.2 if spot else 3.8 - x / rad * 1.4 - y / rad * 1.4)
    return p.image()


def cactus(seed: int) -> Image.Image:
    p = Pic(26, 34, seed)

    def limb(x: float, y0: int, y1: int, w: int) -> None:
        for y in range(y0, y1 + 1):
            ww = w - (1 if y == y0 else 0)
            for k in range(-ww, ww + 1):
                p.put(x + k, y, CACTUS, 3.5 - k / w * 1.9 - (1.0 if (k + w) % 2 else 0) + ((y * 3 + k) % 5 == 0) * 1.4)

    limb(13, 4, 33, 3)
    for s, y in ((-1, 14 + seed % 4), (1, 10 + seed % 5)):
        for i in range(3, 8):
            for k in range(3):
                p.put(13 + s * i, y + 5 + k, CACTUS, 3.8 - k * 1.1 - (s > 0) * 0.8)
        limb(13 + s * 8, y - 2, y + 6, 2)
    for dx, dy in ((-1, 0), (1, 0), (0, -1)):
        p.put(13 + dx, 3 + dy, PINK, 4.5 - dx)
    return p.image()


def crystals(seed: int) -> Image.Image:
    p = Pic(26, 28, seed)
    for cx, h, w, lean in ((8, 13, 3.2, -0.22), (18, 15, 3.0, 0.24), (13, 23, 4.2, 0.02)):
        for k in range(h):
            q = k / h
            half = w * (1.0 if q < 0.68 else max(0.12, (1 - q) / 0.32))
            x = cx + lean * k
            for dx in range(-math.ceil(half), math.ceil(half) + 1):
                if abs(dx) <= half:
                    face = 5.4 if dx < -half * 0.25 else (3.9 if dx < half * 0.45 else 2.0)
                    p.put(x + dx, 27 - k, CRYSTAL, face + (q > 0.7) * 0.6 - (q < 0.18) * 1.6)
    return p.image()


def stump(seed: int) -> Image.Image:
    p = Pic(20, 16, seed)
    trunk(p, 10, 5, 14, 9, 12, BARK)
    for y in range(-3, 4):
        for x in range(-5, 6):
            d = math.hypot(x / 5.2, y / 3.0)
            if d <= 1:
                p.put(10 + x, 5 + y, CREAM if d < 0.85 else BARK, 3.4 + (int(d * 7) % 2) * 1.0)
    return p.image()


def catalog() -> dict[str, list[Image.Image]]:
    c: dict[str, list[Image.Image]] = {}
    c["meadow/tree"] = [broadleaf("meadow", 1), broadleaf("meadow", 2, fruit=CAP), broadleaf("meadow", 3), broadleaf("meadow", 4, PINK)]
    c["meadow/bush"] = [bush(LEAF["meadow"], 11), bush(LEAF["meadow"], 12, CAP), bush(LEAF["meadow"], 13), fern(LEAF["meadow"], 14)]
    c["meadow/rock"] = [boulder(STONE["meadow"], 21, GRASS["meadow"]), boulder(STONE["meadow"], 22), boulder(STONE["meadow"], 23)]
    c["meadow/plant"] = [tuft(GRASS["meadow"], 31), flowers("meadow", 32, [PINK, CREAM]), flowers("meadow", 33, [SNOW, AUTUMN]), tuft(GRASS["meadow"], 34, 10), stump(35)]
    c["marsh/tree"] = [dead_tree(BARK, 41), broadleaf("marsh", 42), broadleaf("marsh", 43), dead_tree(BARK, 48)]
    c["marsh/bush"] = [fern(LEAF["marsh"], 44), bush(LEAF["marsh"], 45), fern(LEAF["marsh"], 46), bush(LEAF["marsh"], 47, PINK)]
    c["marsh/rock"] = [boulder(STONE["marsh"], 51, GRASS["marsh"]), boulder(STONE["marsh"], 52, GRASS["marsh"])]
    c["marsh/plant"] = [tuft(GRASS["marsh"], 53, 17, 12, BARK), mushrooms(54), tuft(GRASS["marsh"], 55, 14), tuft(GRASS["marsh"], 56, 18, 13, BARK)]
    c["highlands/tree"] = [pine("highlands", 61), pine("highlands", 62, True), pine("highlands", 63), broadleaf("highlands", 64, AUTUMN)]
    c["highlands/bush"] = [bush(LEAF["highlands"], 65), bush(LEAF["highlands"], 66, SNOW), fern(LEAF["highlands"], 67)]
    c["highlands/rock"] = [boulder(STONE["highlands"], 71), boulder(STONE["highlands"], 72, SNOW), boulder(STONE["highlands"], 73, GRASS["highlands"])]
    c["highlands/plant"] = [tuft(GRASS["highlands"], 74), flowers("highlands", 75, [SNOW, PINK]), tuft(GRASS["highlands"], 76, 11), stump(77)]
    c["desert/tree"] = [palm(81), palm(82), palm(83)]
    c["desert/bush"] = [bush(LEAF["desert"], 84), tuft(GRASS["desert"], 85, 11, 16), bush(LEAF["desert"], 86, CAP)]
    c["desert/rock"] = [boulder(STONE["desert"], 91), boulder(STONE["desert"], 92), boulder(STONE["desert"], 93)]
    c["desert/plant"] = [cactus(94), tuft(GRASS["desert"], 95, 12), cactus(97), tuft(GRASS["desert"], 98, 9)]
    c["volcano/tree"] = [dead_tree(ASH, 101), dead_tree(ASH, 105), broadleaf("volcano", 103, AUTUMN)]
    c["volcano/bush"] = [bush(LEAF["volcano"], 104), tuft(GRASS["volcano"], 106, 11), bush(LEAF["volcano"], 107, CRYSTAL)]
    c["volcano/rock"] = [boulder(STONE["volcano"], 111), crystals(112), boulder(STONE["volcano"], 113)]
    c["volcano/plant"] = [tuft(GRASS["volcano"], 114, 12), crystals(116), tuft(GRASS["volcano"], 117, 9)]
    return c


def build(out: Path = OUT) -> None:
    width, x, y, row = 512, 0, 0, 0
    places, meta = [], {}
    for name, pics in catalog().items():
        for im in pics:
            # Si toglie il vuoto sotto e ai lati, tenendo il piede al centro.
            box = im.getbbox()
            half = max(im.width // 2 - box[0], box[2] - im.width // 2)
            im = im.crop((im.width // 2 - half, box[1], im.width // 2 + half, box[3]))
            if x + im.width > width:
                x, y, row = 0, y + row, 0
            places.append((im, x, y))
            meta.setdefault(name, []).append([x, y, im.width, im.height])
            x, row = x + im.width, max(row, im.height)
    sheet = Image.new("RGBA", (width, y + row), (0, 0, 0, 0))
    for im, px, py in places:
        sheet.paste(im, (px, py))
    sheet.save(out / "decor.png")
    (out / "decor.json").write_text(json.dumps(meta), encoding="utf-8")
    print(f"decor.png: {len(places)} disegni, {sheet.size}")


if __name__ == "__main__":
    build()
    if len(sys.argv) > 1:
        im = Image.open(OUT / "decor.png")
        bg = Image.new("RGBA", im.size, (88, 128, 72, 255))
        bg.alpha_composite(im)
        bg.resize((im.width * 3, im.height * 3), Image.NEAREST).save(sys.argv[1])
