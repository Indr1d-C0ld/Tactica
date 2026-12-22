"""Icone 32x32 disegnate in casa: armi e vesti nuove, leggendari, gemme,
essenze, catalizzatori, consumabili e pergamene che PixelLab non ha ancora.

Ogni pezzo è una sagoma con un suo rilievo: la luce viene dall'alto a sinistra,
la rampa va dal più scuro al più chiaro, il contorno è quasi nero e dove un
pezzo ne copre un altro resta un filo d'ombra. I leggendari il cui modello è
già disegnato si ricavano da quella icona, con metalli e aura propri.

  python3 tools/pixelart/icons.py            # scrive pixellab/icons_extra/*.png e rifà l'atlante
  python3 tools/pixelart/icons.py --check    # elenca le icone che il gioco chiede e non ci sono
"""

from __future__ import annotations

import colorsys
import math
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).parent
ROOT = HERE.parents[1]
DONE = HERE / "pixellab" / "icons"
OUT = HERE / "pixellab" / "icons_extra"
N, S = 32, 8


def hx(*cs):
    return [tuple(int(c[i:i + 2], 16) for i in (0, 2, 4)) for c in cs]


STEEL = hx("2a2c40", "4e5470", "7c869e", "aab6c8", "d6e0ea", "ffffff")
IRON = hx("1c1a26", "343244", "54526a", "7a7a92", "a4a6ba", "d8dae6")
GOLD = hx("4a2410", "8a4c18", "c47c24", "eab040", "fbdc78", "fff8d0")
BRASS = hx("38200e", "6c4218", "a06c28", "cc9a44", "ecc878", "fff0c0")
WOOD = hx("28140c", "4a2814", "704020", "965c30", "b88048", "dcb078")
LEATHER = hx("240f0c", "4c2216", "743a20", "9a5630", "c07c4c", "e4b080")
CLOTH_G = hx("0e2418", "1a4428", "2c6a38", "48924c", "78ba68", "b8e4a0")
CLOTH_R = hx("300818", "640f24", "9c1e30", "cc3c40", "ec7464", "ffc0a4")
CLOTH_B = hx("0c1034", "1a2464", "2c449c", "4c70cc", "80a4ee", "c4dcff")
CLOTH_P = hx("1c0c34", "3a1c64", "5e3498", "8a58c8", "b88cec", "e8d0ff")
CLOTH_W = hx("3a3c58", "686c8c", "989cb8", "c4c8da", "e6e8f2", "ffffff")
SAND = hx("4a2a14", "86562a", "bc8844", "e2b868", "f6de9c", "fff6d8")
PAPER = hx("4c3018", "86602f", "b88e52", "dab87c", "f0dcaa", "fff8dc")
BONE = hx("40342c", "746050", "a89478", "d2c2a0", "eee4c8", "fffcf0")
FIRE = hx("3c0a10", "8c1c14", "d44a14", "f88a1c", "fecc48", "fffcc8")
ICE = hx("0c2048", "1c4c8c", "3c88c8", "74c0ea", "b4e8fc", "ffffff")
BOLT = hx("4a3008", "94680c", "d8a414", "f8d838", "fdf490", "ffffff")
HOLY = hx("5c4818", "a08434", "d8c060", "f4e498", "fef8d0", "ffffff")
WATER = hx("081c40", "0c4078", "1870b4", "38a4dc", "80d4f4", "e0faff")
EARTH = hx("20140c", "443018", "6c5028", "94783c", "bca45c", "e4d49c")
WIND = hx("0c3830", "1a6a58", "34a084", "64cca8", "a8f0d0", "f0fff8")
DARK = hx("0c0618", "241040", "441e70", "7038a8", "a870dc", "e4c4ff")
ROSE = hx("3c0c2c", "7c1c50", "bc3c7c", "e870a4", "fcacc8", "ffe8f0")
NIGHT = hx("06081c", "121a44", "242e74", "4450a8", "7c88dc", "ccd4ff")
JADE = hx("06281c", "0c5438", "188858", "3cbc7c", "84e8ac", "e0ffe8")


def lum(c):
    return 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]


class Icon:
    """Tela 32x32: `a` colori, `m` pezzo che occupa ogni pixel (0 = vuoto)."""

    def __init__(self):
        self.a = np.zeros((N, N, 3), int)
        self.m = np.zeros((N, N), int)
        self.edge = np.zeros((N, N), bool)
        self.n = 0
        self.glow = []

    # ------------------------------------------------------------ sagome

    def mask(self, draw):
        im = Image.new("L", (N * S, N * S), 0)
        draw(ImageDraw.Draw(im))
        v = np.asarray(im, float).reshape(N, S, N, S).mean(axis=(1, 3)) / 255
        return v >= 0.5

    def poly(self, pts, ramp, **k):
        return self.part(self.mask(lambda d: d.polygon([(x * S, y * S) for x, y in pts], fill=255)), ramp, **k)

    def oval(self, cx, cy, rx, ry, ramp, **k):
        k.setdefault("ball", (cx, cy, rx, ry))
        return self.part(self.mask(lambda d: d.ellipse([(cx - rx) * S, (cy - ry) * S, (cx + rx) * S, (cy + ry) * S], fill=255)), ramp, **k)

    def ring(self, cx, cy, rx, ry, w, ramp, **k):
        def dr(d):
            d.ellipse([(cx - rx) * S, (cy - ry) * S, (cx + rx) * S, (cy + ry) * S], fill=255)
            d.ellipse([(cx - rx + w) * S, (cy - ry + w) * S, (cx + rx - w) * S, (cy + ry - w) * S], fill=0)
        return self.part(self.mask(dr), ramp, **k)

    def path(self, pts, w, ramp, **k):
        """Asta o nastro: spezzata di larghezza `w` (un numero, o inizio e fine)."""
        w0, w1 = (w, w) if not isinstance(w, tuple) else w

        def dr(d):
            t = 0.0
            tot = sum(math.dist(a, b) for a, b in zip(pts, pts[1:])) or 1
            for a, b in zip(pts, pts[1:]):
                ln = math.dist(a, b)
                k2 = max(2, int(ln * 4))
                for i in range(k2 + 1):
                    x, y = a[0] + (b[0] - a[0]) * i / k2, a[1] + (b[1] - a[1]) * i / k2
                    r = (w0 + (w1 - w0) * (t + ln * i / k2) / tot) / 2
                    d.ellipse([(x - r) * S, (y - r) * S, (x + r) * S, (y + r) * S], fill=255)
                t += ln
        return self.part(self.mask(dr), ramp, **k)

    # ------------------------------------------------------------ rilievo

    def part(self, mask, ramp, ball=None, lift=0.0, flat=False, depth=3.0, grain=0.0, line=True):
        self.n += 1
        ys, xs = np.nonzero(mask)
        if not len(ys):
            return mask
        if ball:
            cx, cy, rx, ry = ball
            nx, ny = (xs + 0.5 - cx) / rx, (ys + 0.5 - cy) / ry
            nz = np.sqrt(np.clip(1.0 - nx * nx - ny * ny, 0.03, 1))
            l = -0.55 * nx - 0.62 * ny + 0.56 * nz
        elif flat:
            l = np.full(len(ys), 0.45)
        else:
            h = self.height(mask, depth)
            gy, gx = np.gradient(np.pad(h, 1))
            gy, gx = gy[1:-1, 1:-1][ys, xs], gx[1:-1, 1:-1][ys, xs]
            l = 0.50 - 0.42 * gx - 0.50 * gy
            l = l / np.sqrt(1 + 0.18 * (gx * gx + gy * gy))
        if grain:
            l = l + grain * (((xs * 7 + ys * 13) % 5) / 4 - 0.5)
        t = np.clip((l + lift) * len(ramp), 0, len(ramp) - 0.01).astype(int)
        # Dove il pezzo ne copre un altro, un filo d'ombra sul bordo.
        if line:
            under = self.m > 0
            up = self.grow(mask) & ~mask & under
            self.a[up] = (self.a[up] * 0.42).astype(int)
        self.a[ys, xs] = np.array(ramp)[t]
        self.m[ys, xs] = self.n
        return mask

    @staticmethod
    def grow(m):
        p = np.pad(m, 1)
        return (p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]) | m

    @staticmethod
    def height(m, depth):
        h, cur = np.zeros(m.shape), m.copy()
        for i in range(int(depth)):
            h += cur
            p = np.pad(cur, 1)
            cur = cur & p[:-2, 1:-1] & p[2:, 1:-1] & p[1:-1, :-2] & p[1:-1, 2:]
        return h

    def px(self, pts, c):
        for x, y in pts:
            if 0 <= x < N and 0 <= y < N:
                self.a[y, x] = c
                self.m[y, x] = self.m[y, x] or self.n or 1

    def shine(self, x, y, c=(255, 255, 255), r=1):
        self.px([(x, y)] + [(x + d * i, y + e * i) for i in range(1, r + 1) for d, e in ((1, 0), (-1, 0), (0, 1), (0, -1))], c)

    def spark(self, x, y, c, r=1):
        """Scintilla fuori dalla sagoma, senza contorno."""
        self.glow += [(x, y, c)] + [(x + d * i, y + e * i, c) for i in range(1, r + 1) for d, e in ((1, 0), (-1, 0), (0, 1), (0, -1))]

    def aura(self, c, r=2, k=0.7):
        self._aura = (c, r, k)

    def image(self):
        m = self.m > 0
        out = np.zeros((N, N, 4), np.uint8)
        ol = self.grow(m) & ~m
        # Contorno: il colore vicino molto scurito, non nero piatto.
        for y, x in zip(*np.nonzero(ol)):
            near = [self.a[yy, xx] for yy, xx in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)) if 0 <= yy < N and 0 <= xx < N and m[yy, xx]]
            c = np.mean(near, axis=0) * 0.16 + np.array([8, 6, 16])
            out[y, x] = (*c.astype(int), 255)
        out[m] = np.dstack([np.clip(self.a, 0, 255), np.full((N, N), 255)])[m]
        if getattr(self, "_aura", None):
            c, r, k = self._aura
            cur = m | ol
            for i in range(r):
                nxt = self.grow(cur)
                rim = nxt & ~cur
                for y, x in zip(*np.nonzero(rim)):
                    if i == 0 or (x + y) % 2 == 0:
                        out[y, x] = (*c, int(255 * k * (1 - i / (r + 0.5))))
                cur = nxt
        for x, y, c in self.glow:
            if 0 <= x < N and 0 <= y < N and not (m[y, x] or ol[y, x]):
                out[y, x] = (*c, 255)
        return Image.fromarray(out, "RGBA")


# ------------------------------------------------------------------ basi nuove


def tir(i, blade=STEEL, body=LEATHER, stone=None):
    i.path([(8, 25), (13, 20), (20, 13), (25, 8)], 6, body)
    for t in range(4):
        x, y = 9 + t * 4.6, 20 - t * 4.6
        i.ring(x + 1.6, y + 1.8, 3.6, 3.6, 1.7, blade)
    for t in range(4):
        x, y = 7.6 + t * 4.6, 16.4 - t * 4.6
        i.poly([(x - 1.2, y + 3), (x - 4.6, y - 3.6), (x + 2.4, y + 0.2)], blade)
    if stone:
        i.oval(20, 20, 3, 3, stone)


def fac(i, blade=STEEL, wood=WOOD, tie=CLOTH_R):
    i.path([(25, 30), (20, 20), (12, 4)], 2.6, wood)
    i.path([(15.5, 11), (17, 14)], 3.6, tie)
    i.poly([(11, 6), (14, 2), (21, 2), (27, 6), (30, 13), (30, 18), (26, 12), (20, 8.5), (14, 8)], blade)
    i.px([(17, 4), (19, 4), (21, 5), (23, 6), (25, 8)], blade[5])


def clx(i, frame=GOLD, sand=SAND, glass=ICE):
    i.poly([(9, 7), (23, 7), (22, 12), (17.5, 16), (22, 20), (23, 25), (9, 25), (10, 20), (14.5, 16), (10, 12)], glass, lift=0.1)
    i.poly([(11.5, 10), (20.5, 10), (16, 15)], sand, line=False)
    i.poly([(10.5, 24.5), (21.5, 24.5), (19, 20.5), (16, 18.5), (13, 20.5)], sand, line=False)
    i.px([(16, 15), (16, 16), (16, 17), (16, 18)], sand[4])
    for y in (4.5, 27.5):
        i.poly([(6, y - 2), (26, y - 2), (26, y + 2), (6, y + 2)], frame)
    for x in (7.5, 24.5):
        i.path([(x, 7), (x, 25)], 1.9, frame)
    i.px([(12, 9), (12, 10), (13, 11), (12, 22)], (255, 255, 255))


def ven(i, cloth=CLOTH_R, rib=BONE, tip=STEEL):
    cx, cy = 16, 28
    for k in range(7):
        a0, a1 = math.radians(200 + k * 20), math.radians(220 + k * 20)
        i.poly([(cx + 4 * math.cos(a0), cy + 4 * math.sin(a0)), (cx + 22 * math.cos(a0), cy + 22 * math.sin(a0)),
                (cx + 22 * math.cos(a1), cy + 22 * math.sin(a1)), (cx + 4 * math.cos(a1), cy + 4 * math.sin(a1))],
               cloth, lift=0.10 if k % 2 else -0.12, line=False)
    for k in range(8):
        a = math.radians(200 + k * 20)
        i.path([(cx, cy), (cx + 21 * math.cos(a), cy + 21 * math.sin(a))], 1.1, rib, line=False)
        x, y = cx + 22 * math.cos(a), cy + 22 * math.sin(a)
        i.poly([(x + 2 * math.sin(a), y - 2 * math.cos(a)), (x + 4.5 * math.cos(a), y + 4.5 * math.sin(a)), (x - 2 * math.sin(a), y + 2 * math.cos(a))], tip, line=False)
    i.oval(cx, cy, 2.4, 2.4, GOLD)


def ama(i, blade=STEEL, wood=WOOD, grip=CLOTH_R):
    i.path([(6, 28), (24, 8)], 3, wood)
    i.path([(8, 26), (12, 21.5)], 3.6, grip)
    i.poly([(18, 9), (13, 4), (17, 2.5), (22, 3.5), (25, 7)], blade)
    i.poly([(22, 14), (25, 19), (28, 16), (29, 11), (26.5, 8)], blade, lift=-0.1)
    i.poly([(13, 4), (9, 8), (9, 13), (12, 15.5), (18, 9)], blade, lift=0.08)
    i.poly([(25, 19), (22, 23.5), (17, 23), (15.5, 20), (22, 14)], blade)
    i.oval(20.8, 11.4, 2.2, 2.2, GOLD)
    i.px([(10, 9), (10, 10), (11, 12), (17, 22), (19, 22)], blade[5])


def spf(i, barrel=IRON, stock=WOOD, trim=BRASS):
    i.poly([(3, 26), (6, 20), (12, 17), (15, 20), (9, 24), (7, 30)], stock)
    i.path([(11, 19.5), (25, 8.5)], 5, barrel)
    for t in (0.18, 0.5, 0.8):
        x, y = 11 + 14 * t, 19.5 - 11 * t
        i.path([(x - 1.5, y - 2), (x + 1.7, y + 2)], 1.7, trim)
    i.oval(26.3, 7.4, 4, 4, trim)
    i.oval(27, 6.8, 2.1, 2.1, [(8, 6, 12)] * 6, line=False)
    i.path([(13, 22), (15, 25), (18, 23)], 1.4, trim)
    i.path([(11, 14), (13, 17)], 2, trim)
    for x, y, c in ((30, 3, FIRE[4]), (29, 2, FIRE[3]), (31, 5, FIRE[3]), (27, 1, FIRE[2])):
        i.spark(x, y, c, 0)


def sfe(i, glass=CLOTH_P, stand=GOLD, core=None):
    i.poly([(8, 30), (24, 30), (21, 25), (11, 25)], stand)
    i.path([(8, 22), (10, 26.5), (16, 28), (22, 26.5), (24, 22)], 2.2, stand)
    i.oval(16, 14, 10.4, 10.4, glass)
    c = core or glass
    i.path([(11, 17), (14, 14), (18, 16), (21, 12)], 1.6, c[2:] + [c[5]] * 2, line=False)
    i.px([(11, 8), (12, 7), (13, 7), (10, 9), (10, 10), (11, 9)], (255, 255, 255))
    i.px([(21, 20), (22, 19), (20, 21)], glass[4])


def tri(i, blade=STEEL, wood=WOOD, tie=CLOTH_B):
    i.path([(4, 28), (20, 12)], 2.6, wood)
    i.path([(16, 9), (23, 16)], 2.6, blade)
    for (x0, y0), (x1, y1) in (((16, 9), (23, 2)), ((20, 12), (29, 3)), ((23, 16), (30, 9))):
        i.path([(x0, y0), (x1, y1)], 2, blade)
        i.poly([(x1 + 1.8, y1 - 1.8), (x1 - 2.6, y1 - 0.6), (x1 + 0.6, y1 + 2.6)], blade)
    i.path([(15, 15), (18, 18)], 3, tie)


def gre(i, body=LEATHER, strap=WOOD, metal=BRASS):
    i.path([(12, 8), (12, 3), (16, 1.6), (20, 3), (20, 8)], 1.6, strap)
    i.path([(9, 14), (3, 17), (2, 21)], 1.6, strap)
    i.path([(23, 14), (29, 17), (30, 21)], 1.6, strap)
    i.poly([(11, 6), (21, 6), (22, 13), (25, 16), (26, 30), (22, 28.6), (16, 30), (10, 28.6), (6, 30), (7, 16), (10, 13)], body, grain=0.08)
    i.path([(12, 8), (20, 8)], 1.2, metal, line=False)
    i.path([(8, 15.6), (24, 15.6)], 1.8, strap)
    i.poly([(11, 19), (21, 19), (20.4, 25), (11.6, 25)], body, lift=0.14)
    i.path([(14, 21), (14, 16.4)], 1.4, STEEL)
    i.path([(18, 21), (18.4, 16)], 1.6, CLOTH_R)
    i.px([(12, 7), (19, 7), (11, 19), (20, 19)], metal[4])


def csc(i, body=CLOTH_G, trim=GOLD, inner=CLOTH_W):
    i.poly([(11, 4), (5, 7), (1, 16), (6, 19), (9, 14)], body, lift=-0.05)
    i.poly([(21, 4), (27, 7), (31, 16), (26, 19), (23, 14)], body, lift=-0.12)
    i.poly([(10, 4), (22, 4), (24, 14), (26, 28), (6, 28), (8, 14)], body)
    i.poly([(12, 3), (20, 3), (16, 12)], inner)
    i.path([(12, 3), (16, 12), (16, 28)], 1.6, trim)
    i.path([(20, 3), (16, 12)], 1.6, trim)
    i.path([(8, 18), (24, 18)], 2.4, trim)
    i.path([(6, 27.5), (26, 27.5)], 1.6, trim, line=False)


def mas(i, face=BONE, gem=CLOTH_R, trim=GOLD):
    i.poly([(5, 6), (10, 3), (16, 5), (22, 3), (27, 6), (27, 16), (23, 24), (16, 30), (9, 24), (5, 16)], face)
    for x0, s in ((9, 1), (23, -1)):
        i.poly([(x0, 12), (x0 + 2.5 * s, 10.5), (x0 + 5 * s, 13), (x0 + 3 * s, 15.5)], [(16, 8, 20)] * 6)
    i.poly([(16, 14), (18, 20), (14, 20)], face, lift=0.1)
    i.poly([(11, 23), (16, 22), (21, 23), (16, 26)], [(16, 8, 20)] * 6)
    i.poly([(16, 4), (18.4, 7.5), (16, 11), (13.6, 7.5)], gem)
    i.path([(6, 17), (10, 20)], 1.4, gem, line=False)
    i.path([(26, 17), (22, 20)], 1.4, gem, line=False)
    i.path([(6, 7), (10, 5), (13, 6)], 1.2, trim, line=False)
    i.path([(26, 7), (22, 5), (19, 6)], 1.2, trim, line=False)


def tia(i, metal=GOLD, gem=CLOTH_B, side=CLOTH_W):
    i.ring(16, 19, 14, 9, 2.6, metal)
    i.a[:19][i.m[:19] > 0] = (i.a[:19][i.m[:19] > 0] * 0.55).astype(int)
    i.path([(2.8, 19), (6, 25), (16, 28), (26, 25), (29.2, 19)], 2.8, metal)
    for x, y, h in ((8, 24, 8), (24, 24, 8), (16, 26, 16)):
        i.poly([(x - 3.4, y), (x, y - h), (x + 3.4, y)], metal)
    i.oval(16, 20, 3, 3.6, gem)
    i.oval(8, 23, 1.8, 2, side)
    i.oval(24, 23, 1.8, 2, side)
    i.px([(15, 18)], (255, 255, 255))


def emt(i, metal=IRON, trim=BRASS, lens=BOLT):
    i.poly([(4, 21), (5, 12), (10, 5), (16, 3), (22, 5), (27, 12), (28, 21), (16, 23)], metal)
    i.poly([(14.2, 3), (17.8, 3), (18.4, 20), (13.6, 20)], trim)
    i.path([(3, 21), (10, 23), (16, 23.6), (22, 23), (29, 21)], 3.4, trim)
    i.poly([(5, 22), (10, 24), (9, 30), (6, 28)], metal)
    i.poly([(27, 22), (22, 24), (23, 30), (26, 28)], metal, lift=-0.1)
    for x in (9.8, 22.2):
        i.oval(x, 15.4, 3.8, 3.8, trim)
        i.oval(x, 15.4, 2.4, 2.4, lens)
    i.px([(7, 21), (12, 22), (19, 22), (25, 21)], trim[5])


def orc(i, metal=GOLD, gem=CLOTH_B, pearl=CLOTH_W):
    i.ring(16, 7, 4.6, 5, 1.6, metal)
    i.oval(16, 13, 2.2, 2.2, pearl)
    i.poly([(16, 14.5), (22.5, 23), (20, 28.5), (16, 30.5), (12, 28.5), (9.5, 23)], metal)
    i.poly([(16, 17.5), (20.4, 23.4), (18.6, 27.2), (16, 28.4), (13.4, 27.2), (11.6, 23.4)], gem)
    i.px([(14, 22), (15, 21), (14, 23)], (255, 255, 255))


def sct(i, face=CLOTH_B, rim=STEEL, mark=GOLD):
    out = [(16, 2), (28, 5), (28, 16), (24, 24), (16, 30.5), (8, 24), (4, 16), (4, 5)]
    i.poly(out, rim)
    i.poly([(16 + (x - 16) * 0.76, 15 + (y - 15) * 0.78) for x, y in out], face)
    i.poly([(14.6, 6), (17.4, 6), (17.4, 26), (16, 27), (14.6, 26)], mark)
    i.poly([(8, 11.5), (24, 11.5), (24, 14.5), (8, 14.5)], mark)
    i.oval(16, 13, 3, 3, mark)
    i.px([(6, 6), (7, 6), (6, 7), (25, 6), (25, 17), (7, 17)], rim[5])


def gua(i, skin=LEATHER, cuff=CLOTH_R, metal=BRASS):
    i.poly([(9, 21), (23, 21), (25, 30), (7, 30)], cuff)
    i.path([(8, 22), (24, 22)], 2.2, metal)
    for x, y in ((9.6, 6), (13.6, 3.4), (17.6, 3), (21.6, 5.4)):
        i.path([(x, y), (x + 0.4, 14)], 3.6, skin)
    i.path([(26.6, 12), (23, 18)], 4, skin)
    i.poly([(8, 11), (23.5, 11), (24, 21), (9, 21)], skin)
    i.poly([(12, 13), (20, 13), (18.5, 18.5), (13.5, 18.5)], metal)
    i.px([(13, 14), (14, 14)], metal[5])


def col(i, metal=GOLD, gem=CLOTH_R, bead=CLOTH_W):
    pts = [(5, 4), (6, 11), (10, 17), (16, 20), (22, 17), (26, 11), (27, 4)]
    i.path(pts, 1.6, metal)
    for x, y in ((5.6, 8), (8, 14.4), (12.4, 18.6), (19.6, 18.6), (24, 14.4), (26.4, 8)):
        i.oval(x, y, 1.9, 1.9, bead)
    i.poly([(16, 17), (21, 23), (16, 30.5), (11, 23)], metal)
    i.poly([(16, 19.4), (19.2, 23.2), (16, 28), (12.8, 23.2)], gem)
    i.px([(15, 22), (14, 23)], (255, 255, 255))


BASES = {f.__name__: f for f in (tir, fac, clx, ven, ama, spf, sfe, tri, gre, csc, mas, tia, emt, orc, sct, gua, col)}


# ------------------------------------------------------------------ leggendari


def flames(i, pts, ramp=FIRE):
    for x, y in pts:
        i.spark(x, y, ramp[4], 0)
        i.spark(x, y + 1, ramp[3], 0)
        i.spark(x + 1, y + 1, ramp[2], 0)


def stars(i, pts, c=(255, 250, 200)):
    for n, (x, y) in enumerate(pts):
        i.spark(x, y, c, 1 if n % 2 == 0 else 0)


def l_notte(i):
    fac(i, NIGHT, IRON, DARK)
    stars(i, [(5, 8), (8, 22), (28, 24), (4, 27), (18, 16)])
    i.px([(20, 5), (24, 8), (27, 12)], (255, 250, 200))
    i.aura(DARK[3])


def l_ore(i):
    clx(i, DARK, BOLT, WATER)
    stars(i, [(3, 12), (29, 19), (3, 22), (28, 9)], BOLT[4])
    i.aura(BOLT[3])


def l_urlo(i):
    ama(i, CLOTH_R, IRON, BONE)
    i.px([(11, 9), (12, 11), (24, 17), (20, 21)], FIRE[4])
    i.aura(FIRE[2])


def l_mille(i):
    ven(i, FIRE, IRON, BOLT)
    flames(i, [(3, 6), (28, 5), (15, 2), (9, 3), (23, 2)])


def l_muto(i):
    tir(i, BONE, CLOTH_W, JADE)
    i.aura(CLOTH_W[4])


def l_maree(i):
    tri(i, WATER, JADE, GOLD)
    for x, y in ((8, 12), (5, 16), (26, 23), (22, 27), (12, 6)):
        i.spark(x, y, WATER[5], 0)
        i.spark(x, y + 1, WATER[4], 0)
    i.aura(WATER[3])


def l_sibilla(i):
    sfe(i, NIGHT, GOLD)
    i.oval(16, 14, 6.6, 4, CLOTH_W)
    i.oval(16, 14, 3, 3.4, BOLT)
    i.oval(16, 14, 1.2, 2.6, [(10, 6, 20)] * 6, line=False)
    i.aura(DARK[4])


def l_voce(i):
    spf(i, CLOTH_R, IRON, GOLD)
    flames(i, [(30, 8), (31, 2), (28, 2)])
    i.aura(FIRE[3])


def l_specchio(i):
    sct(i, ICE, GOLD, CLOTH_W)
    i.px([(9, 9), (10, 8), (11, 7), (10, 9), (9, 10), (20, 21), (21, 20), (22, 19)], (255, 255, 255))
    i.aura(ICE[4])


def l_senzavolto(i):
    i.poly([(5, 6), (10, 3), (16, 4), (22, 3), (27, 6), (27, 16), (23, 24), (16, 30), (9, 24), (5, 16)], CLOTH_W)
    i.path([(15, 4), (18, 11), (14, 18), (17, 29)], 1.2, [(20, 14, 34)] * 6, line=False)
    i.path([(18, 11), (23, 14)], 1, [(20, 14, 34)] * 6, line=False)
    i.path([(5, 8), (3, 14)], 1.4, DARK)
    i.path([(27, 8), (29, 14)], 1.4, DARK)
    i.aura(DARK[4])


def l_eclissi(i):
    tia(i, HOLY, DARK, BOLT)
    i.oval(16, 9, 5, 5, BOLT)
    i.oval(17.4, 9, 4.2, 4.2, NIGHT, lift=-0.2)
    i.aura(BOLT[4])


def l_fermo(i):
    csc(i, WIND, CLOTH_W, HOLY)
    i.aura(WIND[4])


def l_artefice(i):
    emt(i, BRASS, IRON, FIRE)
    i.path([(24, 7), (28, 2)], 1.6, STEEL)
    i.oval(28.4, 2.6, 1.8, 1.8, CLOTH_R)
    i.aura(FIRE[4])


def l_stelle(i):
    gua(i, NIGHT, DARK, HOLY)
    for x, y in ((10, 6), (14, 4), (18, 3), (22, 6), (26, 13)):
        i.px([(x, y)], (255, 255, 230))
    stars(i, [(5, 5), (28, 6), (4, 17), (29, 24)])
    i.aura(HOLY[3])


def l_sirena(i):
    orc(i, CLOTH_W, WATER, ROSE)
    i.path([(24, 6), (27, 10), (24, 14)], 1.6, WATER)
    i.path([(8, 6), (5, 10), (8, 14)], 1.6, WATER)
    i.aura(WATER[4])


def l_lento(i):
    col(i, IRON, BOLT, BOLT)
    i.path([(12, 5), (17, 9), (14, 11), (19, 16)], 1.5, BOLT)
    i.aura(BOLT[3])


LEGENDS = {"notte": l_notte, "ore": l_ore, "urlo": l_urlo, "mille": l_mille, "muto": l_muto, "maree": l_maree, "sibilla": l_sibilla,
           "voce": l_voce, "specchio": l_specchio, "senzavolto": l_senzavolto, "eclissi": l_eclissi, "fermo": l_fermo,
           "artefice": l_artefice, "stelle": l_stelle, "sirena": l_sirena, "lento": l_lento}

# Dal modello già disegnato: (icona, rampa dei metalli o della stoffa, rampa del resto, aura, scintille).
REWORK = {
    "montagna": ("amu", EARTH, JADE, JADE[4], [(5, 24), (27, 22)]),
    "fame": ("ane", IRON, CLOTH_R, CLOTH_R[3], [(4, 5), (27, 27)]),
    "rovi": ("usb", CLOTH_G, ROSE, CLOTH_G[4], [(4, 26), (27, 5)]),
    "lunanera": ("arc", NIGHT, DARK, DARK[4], [(6, 6), (26, 25), (4, 20)]),
    "pietraviva": ("maz", EARTH, SAND, SAND[4], [(27, 25)]),
    "maestrale": ("sci", WIND, HOLY, WIND[4], [(6, 7), (25, 27), (9, 15)]),
    "martire": ("tun", CLOTH_W, CLOTH_R, HOLY[4], [(4, 4), (28, 3)]),
    "domani": ("tom", CLOTH_P, HOLY, BOLT[4], [(5, 5), (27, 4), (4, 26)]),
    "pellegrino": ("bas", HOLY, WIND, HOLY[4], [(24, 24), (7, 8), (12, 12)]),
}


def rework(code):
    base, main, other, aura, pts = REWORK[code]
    im = Image.open(DONE / f"{base}.png").convert("RGBA")
    a = np.asarray(im).astype(int).copy()
    solid = a[..., 3] > 100
    ls = np.array([lum(c) for c in a[solid][:, :3]])
    lo, hi = np.percentile(ls, 12), np.percentile(ls, 97)
    hues = {}
    for y, x in zip(*np.nonzero(solid)):
        h, s, v = colorsys.rgb_to_hsv(*(a[y, x, :3] / 255))
        hues.setdefault("grigio" if s < 0.28 else int(h * 6 + 0.5) % 6, []).append((y, x))
    order = sorted(hues, key=lambda k: -len(hues[k]))
    i = Icon()
    for r, k in enumerate(order):
        for y, x in hues[k]:
            l = (lum(a[y, x]) - lo) / max(1, hi - lo)
            if lum(a[y, x]) < 34:
                i.a[y, x] = a[y, x, :3]
            else:
                ramp = main if r == 0 else other
                i.a[y, x] = ramp[max(0, min(5, int(l * 6)))]
            i.m[y, x] = 1
    i.aura(aura)
    stars(i, pts, aura)
    out = np.asarray(i.image()).copy()
    # L'icona di partenza ha già il suo contorno: qui serve solo l'aura.
    return Image.fromarray(out, "RGBA")


# ------------------------------------------------------------------ gemme

GEMS = {
    "rub": (CLOTH_R, "oval"), "zaf": (WATER, "round"), "top": (BOLT, "kite"), "sme": (JADE, "step"), "ame": (CLOTH_P, "drop"),
    "dia": (CLOTH_W, "brill"), "oni": (IRON, "step"), "opa": (ROSE, "round"), "amb": (FIRE, "drop"), "tig": (SAND, "oval"),
}


def cut(kind, n=0):
    if kind == "round":
        return [(math.cos(math.radians(a)), math.sin(math.radians(a))) for a in range(22, 382, 45)]
    if kind == "oval":
        return [(0.82 * math.cos(math.radians(a)), 1.0 * math.sin(math.radians(a))) for a in range(18, 378, 36)]
    if kind == "kite":
        return [(0, -1), (0.72, -0.35), (0.72, 0.3), (0, 1), (-0.72, 0.3), (-0.72, -0.35)]
    if kind == "step":
        return [(-0.5, -1), (0.5, -1), (0.8, -0.68), (0.8, 0.68), (0.5, 1), (-0.5, 1), (-0.8, 0.68), (-0.8, -0.68)]
    if kind == "drop":
        return [(0, -1.05), (0.5, -0.35), (0.8, 0.25), (0.5, 0.82), (0, 1), (-0.5, 0.82), (-0.8, 0.25), (-0.5, -0.35)]
    return [(-0.6, -0.72), (0.6, -0.72), (1.02, -0.22), (0, 1.02), (-1.02, -0.22)]


def gem(code, purity):
    ramp, kind = GEMS[code]
    i = Icon()
    if purity == 1:  # scheggia grezza
        for cx, cy, w, h, t in ((12, 18, 5, 9, -0.25), (19, 19, 4.4, 7, 0.3), (15.5, 23, 4, 4.6, 0.05)):
            i.poly([(cx + t * h - w * 0.2, cy - h), (cx + w * 0.7, cy - h * 0.3), (cx + w * 0.8, cy + h * 0.55), (cx, cy + h * 0.75), (cx - w * 0.8, cy + h * 0.4), (cx - w * 0.5, cy - h * 0.4)],
                   ramp, lift=-0.08)
        i.px([(11, 13), (18, 15)], ramp[5])
        return i.image()
    r = (0, 0, 8.2, 9.6, 11.0, 12.4)[purity]
    cx, cy = 16, 16
    out = [(cx + x * r, cy + y * r) for x, y in cut(kind)]
    inn = [(cx + x * r * 0.52, cy + y * r * 0.52) for x, y in cut(kind)]
    n = len(out)
    i.poly(out, ramp, flat=True)
    for k in range(n):
        a, b, c, d = out[k], out[(k + 1) % n], inn[(k + 1) % n], inn[k]
        mx, my = (a[0] + b[0]) / 2 - cx, (a[1] + b[1]) / 2 - cy
        l = (-0.6 * mx - 0.7 * my) / r
        i.poly([a, b, c, d], ramp, flat=True, lift=-0.02 + 0.44 * l + (0.06 if k % 2 else -0.04), line=False)
    i.poly(inn, ramp, flat=True, lift=0.16, line=False)
    i.poly([inn[0], inn[1], (cx, cy), inn[-1]], ramp, flat=True, lift=0.34, line=False)
    if code == "tig":
        i.path([(cx - 1, cy - r * 0.8), (cx + 1, cy), (cx - 1, cy + r * 0.8)], 1.8, EARTH, line=False)
        i.path([(cx + 1, cy - r * 0.7), (cx + 2.4, cy), (cx + 1, cy + r * 0.7)], 1, HOLY, line=False)
    if code == "opa":
        for k, (dx, dy) in enumerate(((-4, -2), (2, -5), (4, 2), (-2, 4), (1, 0), (-5, 3), (5, -2))):
            i.px([(int(cx + dx * r / 11), int(cy + dy * r / 11)), (int(cx + dx * r / 11) + 1, int(cy + dy * r / 11))], [WATER, BOLT, JADE, CLOTH_P][k % 4][4])
    if code == "amb":
        i.px([(17, 18), (18, 18), (17, 19), (16, 17), (19, 19)], FIRE[0])
    x, y = int(cx - r * 0.36), int(cy - r * 0.42)
    i.px([(x, y), (x + 1, y), (x, y + 1)], (255, 255, 255))
    if purity >= 4:
        i.spark(cx + int(r * 0.8), cy - int(r * 0.8), (255, 255, 255), 1)
    if purity == 5:
        i.spark(cx - int(r * 0.9), cy + int(r * 0.75), ramp[5], 1)
        i.aura(ramp[4])
    return i.image()


# ------------------------------------------------------------------ materiali


def essence(kind):
    ramp = {"fire": FIRE, "ice": ICE, "thunder": BOLT, "holy": HOLY, "water": WATER, "earth": EARTH, "wind": WIND, "dark": DARK}[kind]
    i = Icon()
    i.oval(16, 17, 10, 10, [ramp[0], ramp[1], ramp[1], ramp[2], ramp[2], ramp[3]])
    if kind == "fire":
        i.poly([(16, 5), (20, 11), (22, 17), (20, 23), (16, 25), (12, 23), (10, 17), (13, 14), (14, 10)], ramp, line=False)
        i.poly([(16, 14), (19, 19), (16, 24), (13, 19)], ramp, lift=0.35, line=False)
    elif kind == "ice":
        for a in range(0, 180, 60):
            c, s = math.cos(math.radians(a + 90)), math.sin(math.radians(a + 90))
            i.path([(16 - 8 * c, 17 - 8 * s), (16 + 8 * c, 17 + 8 * s)], 1.5, ramp, lift=0.3, line=False)
        i.px([(13, 11), (19, 11), (13, 23), (19, 23), (9, 17), (23, 17)], ramp[5])
    elif kind == "thunder":
        i.poly([(18, 7), (10, 18), (15, 18), (13, 27), (22, 15), (17, 15), (20, 8)], ramp, lift=0.3, line=False)
    elif kind == "holy":
        i.poly([(16, 6), (18, 15), (27, 17), (18, 19), (16, 28), (14, 19), (5, 17), (14, 15)], ramp, lift=0.3, line=False)
    elif kind == "water":
        i.poly([(16, 7), (21, 15), (22, 20), (19, 25), (16, 26), (13, 25), (10, 20), (11, 15)], ramp, lift=0.12, line=False)
        i.px([(13, 18), (13, 19), (14, 20), (14, 16)], ramp[5])
    elif kind == "earth":
        i.poly([(9, 22), (11, 14), (16, 9), (20, 13), (23, 22), (16, 25)], ramp, grain=0.25, lift=0.12, line=False)
        i.path([(15, 12), (16, 17), (13, 21)], 1, [ramp[0]] * 6, line=False)
    elif kind == "wind":
        i.path([(8, 14), (14, 12), (20, 13), (21, 10), (18, 9)], 1.7, ramp, lift=0.3, line=False)
        i.path([(8, 18), (16, 17), (24, 18), (25, 21), (22, 22)], 1.7, ramp, lift=0.3, line=False)
        i.path([(11, 22), (16, 21.6), (18, 24)], 1.5, ramp, lift=0.2, line=False)
    else:
        i.oval(16, 17, 6, 6, [ramp[4], ramp[3], ramp[3], ramp[4], ramp[5], ramp[5]], line=False)
        i.oval(18.6, 15.4, 5, 5, [ramp[0]] * 6, line=False)
        i.px([(20, 21), (11, 11)], ramp[5])
    i.aura(ramp[3])
    for x, y in ((6, 6), (26, 7), (27, 27)):
        i.spark(x, y, ramp[4], 0)
    return i.image()


def material(key):
    if key.startswith("ess_"):
        return essence(key[4:])
    i = Icon()
    if key == "ember":
        i.poly([(7, 22), (10, 12), (17, 8), (24, 12), (26, 21), (19, 27), (11, 27)], IRON, grain=0.2, lift=-0.12)
        for p in ([(11, 24), (14, 18), (12, 14)], [(14, 18), (20, 17), (24, 20)], [(20, 17), (18, 11)], [(18, 26), (20, 17)]):
            i.path(p, 1.6, FIRE, lift=0.25, line=False)
        flames(i, [(12, 5), (18, 3), (24, 6), (6, 10)])
        i.aura(FIRE[3])
    elif key == "moon_tear":
        i.poly([(16, 4), (22, 14), (24, 20), (21, 26), (16, 28), (11, 26), (8, 20), (10, 14)], ICE, lift=0.08)
        i.oval(16, 20, 4.6, 4.6, CLOTH_W)
        i.oval(18, 18.8, 3.8, 3.8, ICE, lift=-0.1, line=False)
        i.px([(12, 16), (13, 14), (12, 17), (14, 12)], (255, 255, 255))
        i.aura(ICE[4])
        stars(i, [(5, 7), (27, 9), (26, 26)], ICE[5])
    elif key == "dragon_heart":
        i.poly([(16, 28), (6, 18), (5, 11), (9, 7), (14, 8), (16, 11), (18, 8), (23, 7), (27, 11), (26, 18)], CLOTH_R)
        for y in (13, 17, 21):
            for x in range(9 + (y % 2) * 2, 24, 4):
                i.path([(x - 1.6, y), (x, y + 1.6), (x + 1.6, y)], 0.9, [CLOTH_R[0]] * 6, line=False)
        i.path([(18, 8), (20, 4), (24, 3)], 2, FIRE)
        i.path([(14, 8), (12, 4)], 2, FIRE)
        i.px([(9, 10), (8, 11), (9, 11), (8, 12)], (255, 220, 200))
        i.aura(FIRE[2])
    elif key == "star_dust":
        i.poly([(5, 27), (9, 20), (14, 17), (20, 18), (26, 23), (28, 27), (16, 29.5)], BOLT, grain=0.45)
        i.px([(12, 22), (18, 21), (21, 25), (9, 26), (15, 26)], (255, 255, 255))
        for x, y, r in ((9, 9, 1), (18, 6, 2), (25, 12, 1), (14, 13, 0), (22, 3, 0), (5, 15, 0)):
            i.spark(x, y, HOLY[5] if r else BOLT[4], r)
    elif key == "legend_shard":
        i.poly([(10, 27), (7, 15), (15, 3), (21, 9), (19, 17), (24, 22), (17, 29)], GOLD, lift=0.05)
        i.path([(15, 4), (14, 16), (17, 28)], 1, [GOLD[5]] * 6, line=False)
        i.path([(14, 16), (20, 15)], 1, [GOLD[1]] * 6, line=False)
        i.aura(GOLD[4])
        stars(i, [(25, 7), (5, 8), (27, 27)], GOLD[5])
    elif key == "myth_shard":
        i.poly([(16, 2), (22, 12), (20, 24), (16, 30), (11, 23), (10, 11)], CLOTH_R, lift=0.05)
        i.poly([(16, 2), (18, 13), (16, 30), (11, 23), (10, 11)], ROSE, lift=0.05, line=False)
        i.poly([(6, 12), (9, 17), (7, 24), (4, 18)], CLOTH_R)
        i.poly([(26, 9), (28, 15), (25, 21), (23, 15)], ROSE)
        i.px([(14, 9), (13, 11), (13, 12)], (255, 255, 255))
        i.aura(CLOTH_R[4])
        stars(i, [(4, 6), (28, 26)], ROSE[5])
    return i.image()


# ------------------------------------------------------------------ consumabili


def flask(liquid, neck=BRASS):
    i = Icon()
    i.poly([(13, 5), (19, 5), (19, 12), (13, 12)], ICE, lift=0.05)
    i.oval(16, 20, 9.4, 9, ICE)
    i.part(i.mask(lambda d: d.chord([(16 - 8) * S, (20 - 7.6) * S, (16 + 8) * S, (20 + 7.6) * S], -12, 192, fill=255)), liquid, ball=(16, 20, 8, 7.6), line=False)
    i.poly([(12, 3), (20, 3), (20, 6.4), (12, 6.4)], neck)
    i.px([(10, 16), (10, 17), (11, 15), (11, 18)], (255, 255, 255))
    return i


def consumable(code):
    if code == "otre":
        i = Icon()
        i.poly([(9, 28), (5, 20), (8, 12), (14, 9), (20, 11), (26, 19), (24, 27), (16, 30)], LEATHER, grain=0.08)
        i.path([(17, 11), (20, 5)], 4.4, LEATHER)
        i.path([(18.6, 6), (22, 7)], 2, BRASS)
        i.path([(9, 14), (6, 7), (14, 3), (19, 5)], 1.4, WOOD)
        i.oval(14, 20, 3.4, 4, WATER)
        i.spark(26, 6, WATER[4], 0)
        i.spark(28, 10, WATER[4], 0)
        return i.image()
    if code == "sfera":
        i = Icon()
        i.oval(16, 17, 10.6, 10.6, NIGHT)
        i.poly([(18, 7), (10, 18), (15, 18), (13, 28), (22, 15), (17, 15), (20, 8)], BOLT, lift=0.2)
        i.px([(9, 12), (10, 11), (11, 10)], (255, 255, 255))
        i.aura(BOLT[4])
        for x, y in ((4, 5), (28, 8), (27, 28)):
            i.spark(x, y, BOLT[5], 1)
        return i.image()
    if code == "ombra":
        i = flask(DARK, IRON)
        i.oval(16, 21, 3, 2, ROSE, line=False)
        i.px([(16, 20), (16, 21), (16, 22)], (10, 4, 20))
        i.aura(DARK[3])
        return i.image()
    if code == "fumo":
        i = Icon()
        i.poly([(9, 14), (23, 14), (25, 28), (7, 28)], EARTH)
        i.poly([(11, 11), (21, 11), (21, 15), (11, 15)], IRON)
        for x, y, r in ((12, 8, 4), (18, 6, 4.6), (23, 9, 3.4), (8, 5, 2.8)):
            i.oval(x, y, r, r * 0.8, CLOTH_W)
        i.path([(8, 21), (24, 21)], 1.8, LEATHER)
        return i.image()
    if code == "benedetta":
        i = flask(HOLY, GOLD)
        i.path([(16, 16), (16, 25)], 1.9, GOLD)
        i.path([(12.6, 19), (19.4, 19)], 1.9, GOLD)
        i.aura(HOLY[4])
        return i.image()
    if code == "siero":
        i = Icon()
        i.path([(8, 24), (22, 10)], 7, ICE)
        i.path([(9, 23), (18, 14)], 5, CLOTH_R, line=False)
        i.path([(20, 7), (25, 12)], 3, STEEL)
        i.path([(23.5, 8.5), (28, 4)], 1.4, STEEL)
        i.path([(4, 28), (8, 24)], 2.4, BRASS)
        i.path([(2.6, 25.4), (6.6, 29.4)], 2.2, BRASS)
        i.px([(9, 19), (11, 17), (13, 15)], (255, 255, 255))
        i.aura(CLOTH_R[3])
        return i.image()
    if code == "sabbia":
        i = Icon()
        i.poly([(8, 28), (5, 20), (10, 13), (22, 13), (27, 20), (24, 28)], LEATHER, grain=0.08)
        i.poly([(9, 13), (12, 8), (20, 8), (23, 13), (16, 15)], SAND, grain=0.3, lift=0.1)
        i.path([(9, 14), (16, 15.4), (23, 14)], 1.8, GOLD)
        i.oval(16, 21.6, 4.2, 4.2, CLOTH_W)
        i.path([(16, 21.6), (16, 18.8)], 1, [(20, 12, 24)] * 6, line=False)
        i.path([(16, 21.6), (18.4, 22.4)], 1, [(20, 12, 24)] * 6, line=False)
        stars(i, [(10, 4), (18, 3), (24, 6)], BOLT[4])
        return i.image()
    i = Icon()  # rovo
    for x, y in ((10, 21), (21, 22), (16, 14)):
        i.oval(x, y, 5, 5, EARTH)
        for a in range(0, 360, 45):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            i.path([(x + 4.4 * c, y + 4.4 * s), (x + 7 * c, y + 7 * s)], (1.8, 0.6), CLOTH_G, line=False)
        i.px([(x - 2, y - 2)], EARTH[5])
    i.path([(16, 9), (18, 5), (23, 4)], 1.6, CLOTH_G)
    i.poly([(18, 5), (23, 1.5), (25, 5), (21, 7)], CLOTH_G, lift=0.15)
    return i.image()


# Rune 9x9 delle pergamene: a = scuro, b = pieno, c = chiaro.
RUNES = {
    "torrente": (WATER, ["...b.....", "..bcb....", ".bb.bb...", "....b...b", "..bbcb.bb", ".b...bbb.", ".........", "bbbb.bbbb", "...bbb..."]),
    "pioggia": (WATER, ["..bbbb...", ".bccccb..", "bccccccbb", "bbbbbbbbb", ".........", ".b..b..b.", "b..b..b..", "..b..b..b", ".b..b..b."]),
    "ciclone": (WIND, ["bbbbbbbbb", ".ccccccc.", ".bbbbbbb.", "...cccc..", "..bbbbb..", "..ccc....", "...bbb...", "....c....", "....bb..."]),
    "globo": (BOLT, ["..bbbbb..", ".b....cb.", "b...cb..b", "b..cb...b", "b.cccb..b", "b...cb..b", "b..cb...b", ".b.....b.", "..bbbbb.."]),
    "stella": (HOLY, ["....c....", "....b....", "...bcb...", "bbbcccbbb", ".bbcccbb.", "..bcccb..", ".bbbbbbb.", ".bb...bb.", "b.......b"]),
    "consacra": (HOLY, ["...bbb...", "..b.c.b..", ".b..c..b.", "b.ccccc.b", "b...c...b", "b...c...b", ".b..c..b.", "..b.c.b..", "...bbb..."]),
    "velo": (NIGHT, ["..bbbbb..", ".bcccccb.", "bcccccccb", "bcc.c.ccb", "bcccccccb", "bcccccccb", "bcbccbccb", "bb.bb.bbb", "b...b...b"]),
    "bagliore": (BOLT, ["b...b...b", ".b..b..b.", "..bbbbb..", "..bcccb..", "bbbcccbbb", "..bcccb..", "..bbbbb..", ".b..b..b.", "b...b...b"]),
    "malia": (ROSE, [".bb...bb.", "bccb.bccb", "bcccbcccb", "bcccccccb", ".bcccccb.", "..bcccb..", "...bcb...", "....b....", "........."]),
    "condanna": (DARK, [".bbbbbbb.", "bcccccccb", "bc.bcb.cb", "bc.bcb.cb", "bcccccccb", ".bcc.ccb.", "..bcccb..", "..b.b.b..", "..bbbbb.."]),
    "miasma": (JADE, ["..bb.....", ".bccb.bb.", "bccccbccb", ".bccbbccb", "..bb..bb.", ".bb..bb..", "bccbbccb.", "bccbbccb.", ".bb..bb.."]),
    "ore": (GOLD, ["bbbbbbbbb", ".b.....b.", "..bcccb..", "...bcb...", "....b....", "...b.b...", "..b.c.b..", ".bcccccb.", "bbbbbbbbb"]),
    "frana": (EARTH, ["...bb....", "..bccb...", "..bbbb.bb", ".....bccb", ".bbb.bbbb", "bcccb....", "bcccbbbb.", ".bbbbcccb", "bbbbbbbbb"]),
    "terremoto": (EARTH, ["b...b...b", "bb.bb.bb.", ".bbb.bb.b", "....b....", "bbbb.bbbb", "ccc...ccc", "bbbb.bbbb", "...b.b...", "....b...."]),
    "rovi": (CLOTH_G, ["b...c...b", ".b.bcb.b.", "..bbcbb..", ".b..c..b.", "bcb.c.bcb", ".b..c..b.", "..bbcbb..", ".b.bcb.b.", "b...c...b"]),
    "abisso": (DARK, ["..bbbbb..", ".bcccccb.", "bc..c..cb", "bcccccccb", ".bcccccb.", "b.b.b.b.b", "b.b.b.b.b", ".b..b..b.", "b...b...b"]),
}


def scroll(code):
    ramp, rune = RUNES[code]
    i = Icon()
    i.poly([(6, 6), (26, 6), (25, 12), (26, 26), (6, 26), (7, 18)], PAPER, lift=-0.02, grain=0.06)
    i.poly([(3, 3), (29, 3), (29, 8), (3, 8)], PAPER, lift=0.1)
    i.poly([(3, 24), (29, 24), (29, 29), (3, 29)], PAPER, lift=0.02)
    for x, y in ((3, 5.5), (29, 5.5), (3, 26.5), (29, 26.5)):
        i.oval(x, y, 2, 2.4, WOOD)
    warm = ramp in (GOLD, BOLT, HOLY, EARTH)  # sulla carta serve più contrasto
    ink = {"b": ramp[1] if lum(ramp[2]) > 100 or warm else ramp[2], "c": ramp[2] if lum(ramp[3]) > 120 or warm else ramp[3]}
    if warm:
        ink["b"] = tuple(int(v * 0.8) for v in ink["b"])
    for y, r in enumerate(rune):
        for x, ch in enumerate(r):
            if ch != ".":
                i.px([(x + 12 - 1, y + 11 + 1)], ink[ch])
    i.path([(21, 27), (23.4, 31)], 2.4, ramp)
    i.oval(21, 26, 2.8, 2.8, ramp)
    i.aura(ramp[4], 1, 0.75)
    return i.image()


# ------------------------------------------------------------------ categorie dei traguardi


def a_maestria(i):
    for s in (1, -1):
        for k in range(6):
            a = math.radians(100 + k * 26)
            x, y = 16 + s * 11.5 * math.cos(a) * -1, 17 - 11.5 * math.sin(a) * -1
            i.oval(x, y, 2.6, 2, CLOTH_G if k % 2 else JADE)
    i.poly([(16 + (9 if k % 2 == 0 else 4) * math.sin(math.radians(k * 36)), 15 - (9 if k % 2 == 0 else 4) * math.cos(math.radians(k * 36))) for k in range(10)], GOLD)
    i.shine(13, 13)


def a_reazioni(i):
    i.oval(11, 18, 9, 9, FIRE)
    i.oval(21, 18, 9, 9, ICE)
    i.poly([(16, 4), (18.6, 13), (27, 9), (21, 16.6), (28, 24), (18.6, 21.6), (16, 30), (13.4, 21.6), (4, 24), (11, 16.6), (5, 9), (13.4, 13)], BOLT, lift=0.1)
    i.oval(16, 17, 3.4, 3.4, CLOTH_W)


def a_presagi(i):
    i.oval(15, 16, 12, 12, HOLY)
    i.oval(20, 13.4, 10, 10, NIGHT, lift=-0.2)
    for x, y, r in ((20, 9, 1), (25, 15, 0), (18, 17, 0), (23, 20, 1)):
        i.shine(x, y, (255, 250, 200), r)


def a_collezioni(i):
    i.poly([(4, 26), (28, 26), (30, 30), (2, 30)], WOOD)
    i.poly([(5, 8), (7, 5), (10, 7), (13, 5), (15, 8), (14, 14), (6, 14)], STEEL)
    i.oval(22, 9, 5, 5, CLOTH_P)
    i.poly([(4, 15), (28, 15), (28, 17.6), (4, 17.6)], WOOD)
    i.poly([(7, 25), (6, 19), (14, 19), (13, 25)], CLOTH_R)
    i.poly([(18, 25.6), (18, 21), (21, 19), (24, 21), (24, 25.6)], GOLD)
    i.shine(20, 7, (255, 255, 255), 0)


def a_mercato(i):
    i.path([(16, 4), (16, 26)], 2.2, BRASS)
    i.path([(5, 9), (16, 6), (27, 9)], 2, BRASS)
    i.poly([(9, 30), (23, 30), (20, 26), (12, 26)], BRASS)
    for x in (6, 26):
        i.path([(x, 9), (x - 4, 19)], 0.9, IRON, line=False)
        i.path([(x, 9), (x + 4, 19)], 0.9, IRON, line=False)
        i.poly([(x - 5.4, 18.6), (x + 5.4, 18.6), (x + 3, 22.6), (x - 3, 22.6)], BRASS)
    for x, y in ((4, 17), (7.6, 17), (6, 14.6)):
        i.oval(x, y, 2, 1.8, GOLD)
    i.poly([(26, 11.6), (29, 15), (26, 19), (23, 15)], CLOTH_R)
    i.oval(16, 4, 2, 2, GOLD)


def a_nemesi(i):
    i.path([(4, 28), (27, 5)], 2.6, STEEL)
    i.path([(28, 28), (5, 5)], 2.6, STEEL)
    i.oval(16, 14, 9.6, 9.4, BONE)
    i.poly([(11, 21), (21, 21), (20, 28), (12, 28)], BONE)
    for x in (12, 20):
        i.oval(x, 15, 2.9, 3, [(20, 6, 12)] * 6, line=False)
        i.px([(x - 1, 14), (x, 14), (x - 1, 15), (x, 15)], (255, 70, 50))
    i.poly([(16, 18), (17.6, 21), (14.4, 21)], [(20, 6, 12)] * 6, line=False)
    for x in (14, 16, 18):
        i.path([(x, 24), (x, 27.4)], 0.8, [(60, 44, 40)] * 6, line=False)
    i.aura(CLOTH_R[3])


TROPHIES = {"maestria": a_maestria, "reazioni": a_reazioni, "presagi": a_presagi, "collezioni": a_collezioni, "mercato": a_mercato, "nemesi": a_nemesi}


# ------------------------------------------------------------------ tutto insieme


def sheet():
    """Nome -> immagine di ogni icona fatta qui."""
    out = {}
    for k, f in BASES.items():
        i = Icon()
        f(i)
        out[k] = i.image()
    for k, f in LEGENDS.items():
        i = Icon()
        f(i)
        out["legend_" + k] = i.image()
    for k in REWORK:
        out["legend_" + k] = rework(k)
    for k in GEMS:
        for p in range(1, 6):
            out[f"gem_{k}_{p}"] = gem(k, p)
    for k in ("ess_fire", "ess_ice", "ess_thunder", "ess_holy", "ess_water", "ess_earth", "ess_wind", "ess_dark",
              "ember", "moon_tear", "dragon_heart", "star_dust", "legend_shard", "myth_shard"):
        out["mat_" + k] = material(k)
    for k in ("otre", "sfera", "ombra", "fumo", "benedetta", "siero", "sabbia", "rovo"):
        out["use_" + k] = consumable(k)
    for k in RUNES:
        out["use_p_" + k] = scroll(k)
    return out


def wanted():
    txt = subprocess.run(["cargo", "run", "-q", "-p", "tactica-core", "--example", "icons"], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    names = [line.split("\t")[0] for line in txt.splitlines()]
    return [f"{n}_{p}" for n in names if n.startswith("gem_") for p in range(1, 6)] + [n for n in names if not n.startswith("gem_")]


def main():
    if "--check" in sys.argv:
        import json

        have = json.loads((ROOT / "client/assets/items.json").read_text())["icons"]
        miss = [n for n in wanted() if n not in have]
        print("mancano:", ", ".join(miss) if miss else "nessuna")
        sys.exit(bool(miss))
    OUT.mkdir(parents=True, exist_ok=True)
    made = sheet()
    for k, im in made.items():
        im.save(OUT / f"{k}.png")
    print(f"{OUT.relative_to(ROOT)}: {len(made)} icone")
    for k, f in TROPHIES.items():
        i = Icon()
        f(i)
        for d in (HERE / "pixellab" / "achievements", ROOT / "client" / "assets" / "achievements"):
            i.image().save(d / f"{k}.png")
    print(f"traguardi: {len(TROPHIES)} icone di categoria")
    import pixellab_icons

    pixellab_icons.atlas()


if __name__ == "__main__":
    sys.path.insert(0, str(HERE))
    main()
