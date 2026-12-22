"""Il pennello dei ritratti e delle icone disegnati in casa.

Le forme si descrivono con pochi punti e curve morbide, si calcolano a 8 volte
la risoluzione (volume, luce dall'alto a sinistra, pieghe) e poi si riducono a
pixel pieni: pochi toni per rampa, macchie pulite senza pixel isolati, contorno
quasi nero. È lo stesso modo di disegnare degli originali, così i pezzi nuovi
si appoggiano su quelli vecchi senza che si veda la giunta.
"""

from __future__ import annotations

import colorsys
import math

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

S = 8
INK = (6, 5, 10)
LIGHT = np.array([-0.52, -0.62, 0.59])


def hx(*cs):
    return [tuple(int(c[i:i + 2], 16) for i in (0, 2, 4)) for c in cs]


def hsv(c):
    return colorsys.rgb_to_hsv(c[0] / 255, c[1] / 255, c[2] / 255)


def rgb(h, s, v):
    r, g, b = colorsys.hsv_to_rgb(h % 1.0, max(0.0, min(1.0, s)), max(0.0, min(1.0, v)))
    return int(r * 255 + 0.5), int(g * 255 + 0.5), int(b * 255 + 0.5)


# Rampe prese dai ritratti originali o accordate a loro: dal più scuro al più chiaro.
STEEL = hx("2c2e40", "565a6e", "8c8c9e", "b9b8c4", "dcdce4", "fcfcfe")
IRON = hx("16161e", "2c2d38", "474854", "686a78", "9496a4", "d0d2da")
GOLD = hx("4c2814", "8c5a2c", "c98a45", "f0b45e", "f9d490", "fff4d4")
BRASS = hx("38200e", "6c4218", "a06c28", "cc9a44", "ecc878", "fff0c0")
WOOD = hx("20100a", "3e2013", "62381c", "8a5228", "b0733c", "d8a468")
LEATHER = hx("1c0d0a", "3a1d12", "5a3020", "7e4a2a", "a46a3e", "d09a68")
BLUE = hx("030f3c", "052274", "0c3aac", "1450d2", "2468ec", "5c9cfc")
SKIN = hx("8c3c30", "c86450", "ea8d75", "f7b296", "fcc8ae", "ffe2d0")
BONE = hx("3a2c28", "6e5a4c", "a89078", "d8c6a8", "f0e6d0", "fffdf4")
WHITE = hx("40425c", "74768e", "a8a9bc", "d2d2de", "f0f0f4", "ffffff")
FEATHER = hx("38446c", "6a7aa4", "9cb0d0", "c8d6ea", "ecf2fa", "ffffff")
SAFFRON = hx("4c1c0c", "8c3a14", "c8641c", "ee9230", "fcbe5c", "ffe4a4")
VIOLET = hx("160c28", "2c1848", "482a70", "6c449c", "9870c8", "ccacf0")
PURPLE = hx("180e24", "2c1a3c", "44295a", "5e3c78", "7e589a", "a986c0")
RED = hx("2c0612", "5c0f20", "94182c", "c82c3a", "ec5c54", "ffa488")
ROSE = hx("3c0c2c", "7c1c50", "bc3c7c", "e870a4", "fcacc8", "ffe8f0")
GREEN = hx("0c2010", "1c4420", "306c30", "4c9640", "80c05c", "c4ec94")
LEAF = hx("0e2a12", "1f5220", "378032", "5cae42", "98d85c", "dcf8a4")
JADE = hx("06281c", "0c5438", "188858", "3cbc7c", "84e8ac", "e0ffe8")
TEAL = hx("06242c", "0c4650", "187078", "30a09c", "6cd4c0", "c4fce8")
CORAL = hx("48101c", "8c2c30", "cc5440", "f0845c", "fcb888", "ffe8c8")
STONE = hx("1e2028", "3a3d48", "5a5e6a", "7e838e", "a4a9b2", "d0d5da")
SLATE = hx("10131e", "222838", "384154", "525d72", "768296", "a6b2c2")
AMBER = hx("4c1c08", "98440c", "e07c14", "fcb430", "ffe078", "fffbd8")
ICE = hx("0c2048", "1c4c8c", "3c88c8", "74c0ea", "b4e8fc", "ffffff")
BOLT = hx("5c3c08", "a87410", "e4b41c", "fce048", "fff8a0", "ffffff")
FIRE = hx("3c0a10", "8c1c14", "d44a14", "f88a1c", "fecc48", "fffcc8")


def curve(pts, closed=True, k=10):
    """Catmull-Rom: curva morbida che passa per tutti i punti."""
    n = len(pts)
    p = [np.array(q[:2], float) for q in pts]
    out = []
    for i in range(n if closed else n - 1):
        a, b = p[i], p[(i + 1) % n]
        a0 = p[i - 1] if closed or i else a
        b1 = p[(i + 2) % n] if closed or i + 2 < n else b
        for j in range(k):
            t = j / k
            out.append(tuple(0.5 * (2 * a + (b - a0) * t + (2 * a0 - 5 * a + 4 * b - b1) * t * t + (3 * a - a0 - 3 * b + b1) * t ** 3)))
    if not closed:
        out.append(tuple(p[-1]))
    return out


def grow(m):
    p = np.pad(m, 1)
    return (p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]) | m


class Canvas:
    """`a` colori, `m` quale pezzo occupa ogni pixel (0 = sfondo libero)."""

    def __init__(self, n=64, base=None, free=None, bg=(20, 38, 74)):
        self.n = n
        if base is None:
            self.a = np.zeros((n, n, 3), int) + np.array(bg)
            self.m = np.zeros((n, n), int)
        else:
            self.a = np.asarray(base.convert("RGB"), int).copy()
            self.m = np.ones((n, n), int) if free is None else (~free).astype(int)
        self.k = 1

    # ------------------------------------------------------------ sagome (8x)

    def hi(self, draw):
        im = Image.new("L", (self.n * S, self.n * S), 0)
        draw(ImageDraw.Draw(im))
        return np.asarray(im) > 0

    def poly_m(self, pts, smooth=False):
        pts = curve(pts) if smooth else pts
        return self.hi(lambda d: d.polygon([(x * S, y * S) for x, y in pts], fill=255))

    def oval_m(self, cx, cy, rx, ry=None):
        ry = rx if ry is None else ry
        return self.hi(lambda d: d.ellipse([(cx - rx) * S, (cy - ry) * S, (cx + rx) * S, (cy + ry) * S], fill=255))

    def stroke_m(self, pts, w, smooth=True):
        """Tratto a larghezza variabile: `w` è un numero o la lista delle larghezze lungo il tratto."""
        q = curve(pts, closed=False, k=16) if smooth and len(pts) > 2 else pts
        ln = [0.0]
        for a, b in zip(q, q[1:]):
            ln.append(ln[-1] + math.dist(a, b))
        ws = [w, w] if not isinstance(w, (list, tuple)) else list(w)

        def dr(d):
            for (a, b), l0, l1 in zip(zip(q, q[1:]), ln, ln[1:]):
                c = max(2, int((l1 - l0) * 5))
                for i in range(c + 1):
                    t = (l0 + (l1 - l0) * i / c) / (ln[-1] or 1)
                    r = float(np.interp(t, np.linspace(0, 1, len(ws)), ws)) / 2
                    x, y = a[0] + (b[0] - a[0]) * i / c, a[1] + (b[1] - a[1]) * i / c
                    d.ellipse([(x - r) * S, (y - r) * S, (x + r) * S, (y + r) * S], fill=255)
        return self.hi(dr)

    def low(self, hi):
        n = self.n
        return hi.reshape(n, S, n, S).mean(axis=(1, 3))

    # ------------------------------------------------------------ pittura

    def part(self, hi, ramp, depth=3.0, lift=0.0, folds=None, ball=None, line=True, behind=False, clip=None, gain=1.0, grain=0.0, cut=0.5, tones=None):
        """Dipinge una sagoma con volume. `folds` = (angolo, passo, forza) per le pieghe,
        `ball` = (cx, cy, rx, ry) per le sfere, `line` True (contorno nero), "soft" o None."""
        n = self.n
        cov = self.low(hi.astype(float))
        mask = cov >= cut
        if clip is not None:
            mask &= clip
        if behind:
            mask &= self.m == 0
        if not mask.any():
            return mask
        # Si lavora solo sul riquadro della sagoma: è quello che rende il pennello veloce.
        ys, xs = np.nonzero(cov > 0)
        y0, y1 = max(0, ys.min() - 1), min(n, ys.max() + 2)
        x0, x1 = max(0, xs.min() - 1), min(n, xs.max() + 2)
        sub = hi[y0 * S:y1 * S, x0 * S:x1 * S]
        yy, xx = np.mgrid[y0 * S:y1 * S, x0 * S:x1 * S] / S
        if ball:
            cx, cy, rx, ry = ball
            nx, ny = (xx - cx) / rx, (yy - cy) / ry
            nz = np.sqrt(np.clip(1 - nx * nx - ny * ny, 0.02, 1))
            l = nx * LIGHT[0] + ny * LIGHT[1] + nz * LIGHT[2]
            l = 0.42 + 0.58 * l
        else:
            d = ndimage.distance_transform_edt(np.pad(sub, 1))[1:-1, 1:-1] / S
            t = np.clip(d / depth, 0, 1)
            z = np.sqrt(1 - (1 - t) ** 2) * depth
            z = ndimage.gaussian_filter(z, S * 0.45, truncate=2.5)
            gy, gx = np.gradient(z * S)
            q = np.sqrt(gx * gx + gy * gy + 1)
            l = (-gx * LIGHT[0] - gy * LIGHT[1] + LIGHT[2]) / q
            l = 0.30 + 0.52 * l
        if folds:
            ang, step, force = folds
            u = xx * math.cos(ang) + yy * math.sin(ang)
            v = -xx * math.sin(ang) + yy * math.cos(ang)
            l = l + force * np.sin(2 * math.pi * u / step + 1.3 * np.sin(v / (step * 1.7)) + 0.7 * np.sin(v / 3.1))
        w = sub.astype(float)
        dn = lambda q: q.reshape(y1 - y0, S, x1 - x0, S).mean(axis=(1, 3))  # noqa: E731
        lo = np.zeros((n, n))
        lo[y0:y1, x0:x1] = dn(l * w) / np.maximum(dn(w), 1e-6)
        if grain:
            ys, xs = np.mgrid[0:n, 0:n]
            lo = lo + grain * (((xs * 7 + ys * 13 + (xs * ys) % 3) % 5) / 4 - 0.5)
        lo = (lo - 0.5) * gain + 0.5 + lift
        t = np.clip((lo * len(ramp)).astype(int), 0, len(ramp) - 1)
        t = self.clean(t, mask)
        self.k += 1
        if line:
            ring = grow(mask) & ~mask
            if behind:
                ring &= self.m == 0
            if clip is not None:
                ring &= clip
            if line == "soft":
                ring &= self.m > 0
                self.a[ring] = (self.a[ring] * 0.45).astype(int)
            elif isinstance(line, tuple):  # filo di un colore dato, solo sopra altri pezzi
                ring &= self.m > 0
                self.a[ring] = line
            else:
                self.a[ring] = INK
                self.m[ring] = self.k
        self.a[mask] = np.array(ramp)[t[mask]]
        self.m[mask] = self.k
        return mask

    @staticmethod
    def clean(t, mask):
        """Niente pixel isolati: chi è diverso da tutti i vicini prende il tono più comune."""
        n = t.shape[0]
        out = t.copy()
        for y, x in zip(*np.nonzero(mask)):
            near = [t[b, a] for b, a in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)) if 0 <= a < n and 0 <= b < n and mask[b, a]]
            if len(near) >= 3 and t[y, x] not in near:
                out[y, x] = sorted(near)[len(near) // 2]
        return out

    def outline(self, his, ramp, clip=None, tone=2):
        """Fondo unico con contorno nero per un gruppo di pezzi (piume, ciocche) che poi si separano con fili."""
        hi = np.logical_or.reduce(his)
        n = self.n
        mask = self.low(hi.astype(float)) >= 0.5
        if clip is not None:
            mask &= clip
        ring = grow(mask) & ~mask
        if clip is not None:
            ring &= clip
        self.k += 1
        self.a[ring] = INK
        self.a[mask] = ramp[tone]
        self.m[ring | mask] = self.k
        return mask

    # scorciatoie
    def poly(self, pts, ramp, **k):
        return self.part(self.poly_m(pts), ramp, **k)

    def blob(self, pts, ramp, **k):
        return self.part(self.poly_m(pts, True), ramp, **k)

    def oval(self, cx, cy, rx, ry, ramp, **k):
        k.setdefault("ball", (cx, cy, rx, ry))
        return self.part(self.oval_m(cx, cy, rx, ry), ramp, **k)

    def stroke(self, pts, w, ramp, smooth=True, **k):
        return self.part(self.stroke_m(pts, w, smooth), ramp, **k)

    def ring(self, cx, cy, rx, ry, w, ramp, **k):
        return self.part(self.oval_m(cx, cy, rx, ry) & ~self.oval_m(cx, cy, rx - w, ry - w), ramp, **k)

    # ------------------------------------------------------------ dettagli a pixel

    def px(self, pts, c, only=None):
        for x, y in pts:
            if 0 <= x < self.n and 0 <= y < self.n and (only is None or only[y, x]):
                self.a[y, x] = c
                self.m[y, x] = self.m[y, x] or 1

    def art(self, x0, y0, rows, pal, flip=False, only=None):
        """Disegno a caratteri; il punto è trasparente."""
        for y, row in enumerate(rows):
            for x, ch in enumerate(row[::-1] if flip else row):
                if ch != "." and ch != " ":
                    self.px([(x0 + x, y0 + y)], pal[ch], only)

    def spark(self, x, y, c, r=1, c2=None):
        """Scintilla a croce, solo sullo sfondo."""
        free = self.m == 0
        for i in range(r, 0, -1):
            for d, e in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                X, Y = x + d * i, y + e * i
                if 0 <= X < self.n and 0 <= Y < self.n and free[Y, X]:
                    self.a[Y, X] = c2 or c
        if 0 <= x < self.n and 0 <= y < self.n and free[y, x]:
            self.a[y, x] = c

    def image(self, alpha=False):
        out = np.dstack([np.clip(self.a, 0, 255), np.full((self.n, self.n), 255)]).astype(np.uint8)
        if alpha:
            out[self.m == 0] = 0
        return Image.fromarray(out, "RGBA")
