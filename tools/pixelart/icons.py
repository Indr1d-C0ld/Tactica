"""Icone 32x32 disegnate in casa col pennello di `brush.py`: armi e vesti nuove, leggendari, gemme,
essenze, catalizzatori, consumabili e pergamene.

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
import os
import subprocess
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE))

import brush  # noqa: E402

ROOT = HERE.parents[1]
DONE = HERE / "pixellab" / "icons"
OUT = HERE / "pixellab" / "icons_extra"
N = 32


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
PAPER = hx("44220f", "80502c", "b88450", "deb47c", "f4d8a6", "fff0d0")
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


class Icon(brush.Canvas):
    """Tela 32x32 sul pennello comune: fili scuri tra i pezzi, contorno quasi nero attorno."""

    def __init__(self):
        super().__init__(N, bg=(0, 0, 0))
        self.glow = []

    def part(self, hi, ramp, flat=False, line=True, lift=0.0, depth=2.6, **k):
        if flat:
            k["gain"], lift = 0.0, lift - 0.05
        if line is True:
            line = tuple(int(v * 0.42) for v in ramp[0])
        return super().part(hi, ramp, depth=depth, lift=lift, line=line or None, **k)

    def path(self, pts, w, ramp, **k):
        """Asta o nastro: spezzata di larghezza `w` (un numero, o le larghezze lungo il tratto)."""
        return self.stroke(pts, list(w) if isinstance(w, tuple) else w, ramp, smooth=False, **k)

    def shine(self, x, y, c=(255, 255, 255), r=1):
        self.px([(x, y)] + [(x + d * j, y + e * j) for j in range(1, r + 1) for d, e in ((1, 0), (-1, 0), (0, 1), (0, -1))], c)

    def spark(self, x, y, c, r=1):
        """Scintilla fuori dalla sagoma, senza contorno."""
        self.glow += [(x, y, c)] + [(x + d * j, y + e * j, c) for j in range(1, r + 1) for d, e in ((1, 0), (-1, 0), (0, 1), (0, -1))]

    def image(self):
        m = self.m > 0
        out = np.zeros((N, N, 4), np.uint8)
        ol = brush.grow(m) & ~m
        for y, x in zip(*np.nonzero(ol)):  # il contorno prende appena il colore vicino
            near = [self.a[yy, xx] for yy, xx in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)) if 0 <= yy < N and 0 <= xx < N and m[yy, xx]]
            c = np.mean(near, axis=0) * 0.10 + np.array([7, 5, 12])
            out[y, x] = (*c.astype(int), 255)
        out[m] = np.dstack([np.clip(self.a, 0, 255), np.full((N, N), 255)])[m]
        for x, y, c in self.glow:
            if 0 <= x < N and 0 <= y < N and not (m[y, x] or ol[y, x]):
                out[y, x] = (*c, 255)
        return Image.fromarray(out, "RGBA")


def turn(pts, cx=0.0, cy=0.0, k=1.0, ang=0.0):
    """Porta dei punti disegnati attorno allo zero in (cx, cy), scalati e ruotati."""
    c, q = math.cos(ang), math.sin(ang)
    return [(cx + k * (x * c - y * q), cy + k * (x * q + y * c)) for x, y in pts]


def star_pts(n, r, q, a0=-90.0):
    return [((r if j % 2 == 0 else q) * math.cos(math.radians(a0 + j * 180 / n)), (r if j % 2 == 0 else q) * math.sin(math.radians(a0 + j * 180 / n))) for j in range(2 * n)]


def shard(i, base, tip, w, ramp, lift=0.0):
    """Scheggia a due facce: chiara a sinistra, scura a destra."""
    (x0, y0), (x1, y1) = base, tip
    d = math.dist(base, tip)
    ux, uy = (x1 - x0) / d, (y1 - y0) / d
    nx, ny = -uy, ux
    if nx > 0:
        nx, ny = -nx, -ny
    s1, s2 = (x0 + ux * d * 0.62, y0 + uy * d * 0.62), (x0, y0)
    i.poly([(s2[0] + nx * w * 0.7, s2[1] + ny * w * 0.7), (s1[0] + nx * w, s1[1] + ny * w), tip, (s1[0] - nx * w, s1[1] - ny * w), (s2[0] - nx * w * 0.7, s2[1] - ny * w * 0.7)], ramp, flat=True, lift=-0.12)
    i.poly([(s2[0] + nx * w * 0.7, s2[1] + ny * w * 0.7), (s1[0] + nx * w, s1[1] + ny * w), tip, (s1[0] + nx * w * 0.1, s1[1] + ny * w * 0.1), (s2[0], s2[1])], ramp, flat=True, lift=0.2 + lift, line=False)
    i.poly([(s1[0] + nx * w, s1[1] + ny * w), tip, (s1[0] + nx * w * 0.1, s1[1] + ny * w * 0.1)], ramp, flat=True, lift=0.38 + lift, line=False)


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
    pale = [glass[1], glass[2], glass[3], glass[4], glass[5], glass[5]]
    i.path([(16, 5), (16, 27)], 1.6, frame, lift=-0.25)
    i.oval(16, 10.6, 6.6, 5.8, pale)
    i.oval(16, 21.4, 6.6, 5.8, pale)
    i.poly([(14.4, 14), (17.6, 14), (17.6, 18), (14.4, 18)], pale, line=False)
    i.blob([(11.2, 11.4), (16, 10.6), (20.8, 11.4), (17.6, 14.6), (16, 15.6), (14.4, 14.6)], sand, line=False)
    i.blob([(10.8, 24.6), (13, 22), (16, 20.2), (19, 22), (21.2, 24.6), (16, 26.4)], sand, line=False)
    i.px([(16, 15), (16, 16), (16, 17), (16, 18), (16, 19)], sand[4])
    i.px([(12, 8), (12, 9), (13, 7), (11, 20), (11, 21), (12, 19)], (255, 255, 255))
    for x, l in ((7.6, 0.05), (24.4, -0.12)):
        i.path([(x, 5), (x, 27)], 2.2, frame, lift=l)
        i.oval(x, 16, 1.9, 1.5, frame)
    for y in (4.4, 27.6):
        i.poly([(5, y - 1.6), (27, y - 1.6), (28, y + 0.2), (27, y + 1.9), (5, y + 1.9), (4, y + 0.2)], frame)
    i.px([(7, 3), (8, 3), (9, 3), (7, 27), (8, 27)], frame[5])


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
    i.stroke([(12, 8), (11, 3.4), (16, 1.4), (21, 3.4), (20, 8)], 1.8, strap)
    i.stroke([(8, 15), (4, 16), (2.6, 20), (4, 23)], [2, 1.4], strap)
    i.stroke([(24, 15), (28, 16), (29.4, 20), (28, 23)], [2, 1.4], strap)
    i.blob([(11, 7), (16, 6.2), (21, 7), (21.6, 12), (24.8, 16), (26.2, 24), (25.4, 29.6), (21, 28.4), (16, 30.2), (11, 28.4), (6.6, 29.6), (5.8, 24), (7.2, 16), (10.4, 12)], body, folds=(0.05, 7, 0.07))
    i.path([(11.6, 8.4), (20.4, 8.4)], 1, metal, line=False)
    i.path([(7.4, 15.6), (24.6, 15.6)], 2.4, strap)
    i.poly([(14, 14), (18, 14), (18, 17.4), (14, 17.4)], metal)
    i.px([(15, 15), (16, 15), (15, 16), (16, 16)], strap[0])
    i.path([(12.6, 24), (11.6, 17.6)], 1.6, STEEL)
    i.path([(20, 24), (20.6, 18)], 1.8, CLOTH_R)
    i.path([(20.6, 18.6), (20.8, 17)], 1.6, STEEL)
    i.blob([(9.4, 20.6), (16, 21.4), (22.6, 20.6), (22, 26), (16, 27.2), (10, 26)], body, lift=0.1)
    i.path([(16, 21.6), (16, 26.6)], 0.8, [strap[1]] * 6, line=False)
    i.px([(10, 21), (21, 21), (12, 8), (19, 8)], metal[5])


def csc(i, body=CLOTH_G, trim=GOLD, inner=CLOTH_W):
    i.blob([(11, 4.4), (6, 6.4), (2.6, 13), (1.4, 19), (5.6, 21), (8, 17), (11, 12)], body, folds=(0.9, 5, 0.08))
    i.blob([(21, 4.4), (26, 6.4), (29.4, 13), (30.6, 19), (26.4, 21), (24, 17), (21, 12)], body, folds=(2.2, 5, 0.08), lift=-0.08)
    i.path([(1.8, 18.6), (6.4, 20.6)], 2, trim)
    i.path([(30.2, 18.6), (25.6, 20.6)], 2, trim)
    i.blob([(10.6, 3.6), (16, 5), (21.4, 3.6), (23.6, 10), (23, 17), (25.4, 24), (25.8, 29), (16, 30), (6.2, 29), (6.6, 24), (9, 17), (8.4, 10)], body, folds=(0.0, 6, 0.09))
    i.poly([(12.4, 3.2), (19.6, 3.2), (16.4, 11)], inner)
    i.path([(11.8, 3), (16.4, 12), (15.2, 29)], 1.7, trim)
    i.path([(20.4, 3), (16.4, 12)], 1.7, trim)
    i.path([(8.8, 18.4), (23.4, 18.4)], 2.6, LEATHER)
    i.poly([(14, 16.8), (18, 16.8), (18, 20.4), (14, 20.4)], trim)
    i.path([(6.4, 28.6), (16, 29.6), (25.6, 28.6)], 1.2, trim, line=False)
    i.px([(12, 14), (12, 23), (20, 14), (20, 24)], trim[4])


def mas(i, face=BONE, gem=CLOTH_R, trim=GOLD):
    for q in (1, -1):  # penne ai lati
        for (x, y, w), r in zip(((3.4, 4, 2.6), (6, 1.6, 2.8)), (gem, trim)):
            i.stroke([(16 - q * 8, 11), (16 - q * (15.4 - x), y + 4), (16 - q * (17 - x), y)], [w, w, 0.8], r)
    i.blob([(6, 8), (11, 4.6), (16, 6), (21, 4.6), (26, 8), (26.4, 15), (23.4, 22), (19.4, 28), (16, 30.4), (12.6, 28), (8.6, 22), (5.6, 15)], face, depth=4)
    ink = [(18, 8, 20)] * 6
    for q in (1, -1):
        i.blob([(16 - q * 8, 12.6), (16 - q * 5.4, 11), (16 - q * 2, 13.6), (16 - q * 4, 16), (16 - q * 7, 15.4)], ink, line=False)
        i.stroke([(16 - q * 9, 10.4), (16 - q * 5.4, 8.8), (16 - q * 2, 11)], [0.8, 1.6], trim, line=False)
        i.stroke([(16 - q * 6.6, 17.4), (16 - q * 6, 20.4), (16 - q * 4.6, 22.6)], [1.8, 0.8], gem, line=False)
        i.px([(16 - q * 5 - (q < 0), 13)], gem[4])
    i.stroke([(16, 12.6), (16, 18.6)], [1.6, 3.2], face, lift=0.12, line="soft")
    i.blob([(11.8, 23.4), (16, 22.4), (20.2, 23.4), (16, 26)], ink, line=False)
    i.px([(13, 24), (15, 24), (17, 24), (19, 24)], face[4])
    i.poly([(16, 4), (18.4, 7.6), (16, 11.2), (13.6, 7.6)], gem)
    i.px([(15, 6), (15, 7)], (255, 255, 255))


def tia(i, metal=GOLD, gem=CLOTH_B, side=CLOTH_W):
    dark = [metal[0], metal[0], metal[1], metal[1], metal[2], metal[2]]
    i.stroke([(3, 19), (8, 15.6), (16, 14.4), (24, 15.6), (29, 19)], 2, dark)  # il giro dietro la testa
    for x, y, h, w in ((4.8, 23, 8, 2), (27.2, 23, 8, 2), (9.8, 25, 13, 2.8), (22.2, 25, 13, 2.8), (16, 26, 21, 3.6)):
        i.poly([(x - w, y), (x - w * 0.6, y - h * 0.45), (x, y - h), (x + w * 0.6, y - h * 0.45), (x + w, y)], metal)
        i.oval(x, y - h - 0.2, 1.3, 1.3, side)
    i.stroke([(2.8, 19.4), (7, 24), (16, 26.6), (25, 24), (29.2, 19.4)], 3.8, metal)
    i.stroke([(4, 23), (8, 26), (16, 28.4), (24, 26), (28, 23)], 0.9, [metal[1]] * 6, line=False)
    i.oval(16, 20, 3.2, 4, gem)
    i.px([(15, 18), (15, 19), (14, 19)], (255, 255, 255))
    for x, y in ((8.6, 23.6), (23.4, 23.6)):
        i.oval(x, y, 1.7, 1.9, gem)


def emt(i, metal=IRON, trim=BRASS, lens=BOLT):
    i.blob([(4.6, 19), (5.6, 11), (10, 5), (16, 3), (22, 5), (26.4, 11), (27.4, 19), (16, 21)], metal, depth=5)
    i.stroke([(16, 2.4), (16, 12)], [3.4, 4.2], trim)
    for x, y in ((9.4, 8), (22.6, 8), (7, 13), (25, 13)):
        i.oval(x, y, 1.1, 1.1, trim)
    i.stroke([(6, 22), (6.4, 26), (9, 29.4)], [4.4, 3], LEATHER)
    i.stroke([(26, 22), (25.6, 26), (23, 29.4)], [4.4, 3], LEATHER, lift=-0.1)
    i.stroke([(2.6, 20), (9, 22.2), (16, 23), (23, 22.2), (29.4, 20)], 3.6, trim)
    i.stroke([(4.4, 15.4), (16, 13.4), (27.6, 15.4)], 2.6, LEATHER)
    for x in (10.6, 21.4):
        i.oval(x, 15.6, 5, 5, trim)
        i.oval(x, 15.6, 3.3, 3.3, lens)
        i.px([(int(x) - 1, 14), (int(x) - 1, 15), (int(x), 14)], (255, 255, 255))
    i.px([(7, 21), (12, 22), (19, 22), (24, 21)], trim[5])


def orc(i, metal=GOLD, gem=CLOTH_B, pearl=CLOTH_W):
    i.ring(16, 7, 4.6, 5, 1.6, metal)
    i.oval(16, 13, 2.2, 2.2, pearl)
    i.poly([(16, 14.5), (22.5, 23), (20, 28.5), (16, 30.5), (12, 28.5), (9.5, 23)], metal)
    i.poly([(16, 17.5), (20.4, 23.4), (18.6, 27.2), (16, 28.4), (13.4, 27.2), (11.6, 23.4)], gem)
    i.px([(14, 22), (15, 21), (14, 23)], (255, 255, 255))


def sct(i, face=CLOTH_B, rim=STEEL, mark=GOLD):
    out = [(16, 1.6), (21, 4), (28, 5), (28.4, 13), (26, 21), (21, 27), (16, 30.6), (11, 27), (6, 21), (3.6, 13), (4, 5), (11, 4)]
    i.poly(out, rim, depth=2)
    i.poly([(16 + (x - 16) * 0.78, 15.6 + (y - 15.6) * 0.8) for x, y in out], face, depth=5)
    inner = [(16 + (x - 16) * 0.74, 15.6 + (y - 15.6) * 0.76) for x, y in out]
    i.poly([p for p in inner if p[0] >= 15.9] , face, flat=True, lift=-0.12, line=False)
    i.poly([(14.4, 6), (17.6, 6), (17.2, 25), (16, 27), (14.8, 25)], mark)
    i.poly([(8, 11.6), (24, 11.6), (23.6, 14.8), (8.4, 14.8)], mark)
    i.oval(16, 13.2, 3.6, 3.6, mark)
    i.oval(16, 13.2, 1.8, 1.8, face)
    i.px([(6, 6), (7, 6), (6, 7), (25, 6), (25, 16), (7, 17)], rim[5])


def gua(i, skin=LEATHER, cuff=CLOTH_R, metal=BRASS):
    for pts, w in (([(12, 15), (9.4, 8.6), (8.4, 4.4)], 4), ([(15.4, 14), (14.4, 7), (14.2, 2.6)], 4.2), ([(18.8, 14), (19.6, 7), (20.2, 3)], 4.2), ([(22, 15), (24, 9.6), (25.4, 6)], 3.8)):
        i.stroke(pts, [w, w, w * 0.8], skin)
        x, y = pts[1]
        i.stroke([(x - 1.4, y + 1), (x + 1.4, y + 1)], 1.4, metal, line=False)
    i.blob([(9.6, 13), (16, 11.4), (24, 13.6), (24, 19), (22, 23.4), (10.6, 23.4), (8.6, 18)], skin, depth=4)
    i.stroke([(10, 21.4), (5.6, 18.4), (3.4, 13.6)], [5, 4.4, 3.2], skin)
    i.blob([(12.4, 14.4), (17, 13.4), (21.4, 15), (20.6, 19.4), (16.6, 21.2), (12.8, 19)], metal, depth=3)
    i.oval(16.8, 17, 2, 2, cuff)
    i.blob([(8.6, 23.4), (16.4, 24.8), (24, 23.4), (27, 30), (16.4, 31), (5.6, 30)], cuff, folds=(0.1, 5, 0.1))
    i.stroke([(8.8, 23.6), (16.4, 25), (24, 23.6)], 2.4, metal)
    i.px([(16, 16), (13, 15)], (255, 255, 255))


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


def l_ore(i):
    clx(i, DARK, BOLT, WATER)
    i.px([(16, 11), (15, 12), (17, 12), (16, 22), (14, 23), (18, 23)], (255, 255, 255))
    stars(i, [(3, 12), (29, 19), (2, 22), (29, 9)], BOLT[4])


def l_urlo(i):
    ama(i, CLOTH_R, IRON, BONE)
    flames(i, [(7, 4), (29, 22), (5, 17)])
    i.px([(11, 9), (12, 11), (24, 17), (20, 21)], FIRE[4])


def l_mille(i):
    ven(i, FIRE, IRON, BOLT)
    flames(i, [(3, 6), (28, 5), (15, 2), (9, 3), (23, 2)])


def l_muto(i):
    tir(i, BONE, CLOTH_W, JADE)
    stars(i, [(4, 8), (27, 24), (24, 28)], JADE[4])


def l_maree(i):
    tri(i, WATER, JADE, GOLD)
    for x, y in ((8, 12), (5, 16), (26, 23), (22, 27), (12, 6)):
        i.spark(x, y, WATER[5], 0)
        i.spark(x, y + 1, WATER[4], 0)


def l_sibilla(i):
    sfe(i, NIGHT, GOLD)
    i.oval(16, 14, 6.6, 4, CLOTH_W)
    i.oval(16, 14, 3, 3.4, BOLT)
    i.oval(16, 14, 1.2, 2.6, [(10, 6, 20)] * 6, line=False)


def l_voce(i):
    spf(i, CLOTH_R, IRON, GOLD)
    flames(i, [(30, 8), (31, 2), (28, 2)])


def l_specchio(i):
    sct(i, ICE, GOLD, CLOTH_W)
    i.px([(9, 9), (10, 8), (11, 7), (10, 9), (9, 10), (20, 21), (21, 20), (22, 19)], (255, 255, 255))


def l_senzavolto(i):
    for q in (1, -1):
        i.stroke([(16 - q * 9, 8), (16 - q * 13, 13), (16 - q * 12, 20), (16 - q * 14, 26)], [2.4, 2.6, 1.2], DARK)
    i.blob([(6.4, 8), (11, 3.6), (16, 2.8), (21, 3.6), (25.6, 8), (26, 15), (23, 23), (16, 30), (9, 23), (6, 15)], CLOTH_W, depth=5)
    ink = [(26, 14, 40)] * 6
    i.path([(15, 3.4), (18, 10), (13.6, 16), (17.4, 22), (15.6, 28.6)], 1.2, ink, line=False)
    i.path([(18, 10), (22.6, 13), (24.6, 12)], 1, ink, line=False)
    i.path([(13.6, 16), (9.4, 17.6)], 1, ink, line=False)
    stars(i, [(3, 5), (28, 4), (29, 20)], DARK[4])


def l_eclissi(i):
    tia(i, HOLY, DARK, BOLT)
    i.oval(16, 6.6, 5.4, 5.4, BOLT)
    i.oval(17.2, 6.6, 4.2, 4.2, NIGHT, lift=-0.2)
    stars(i, [(4, 8), (28, 7), (24, 3)], BOLT[4])


def l_fermo(i):
    csc(i, WIND, CLOTH_W, HOLY)
    stars(i, [(3, 4), (28, 26), (29, 3)], WIND[4])


def l_artefice(i):
    emt(i, BRASS, IRON, FIRE)
    i.path([(24, 7), (28, 2)], 1.6, STEEL)
    i.oval(28.4, 2.6, 1.8, 1.8, CLOTH_R)


def l_stelle(i):
    gua(i, NIGHT, DARK, HOLY)
    for x, y in ((10, 6), (14, 4), (18, 3), (22, 6), (26, 13)):
        i.px([(x, y)], (255, 255, 230))
    stars(i, [(5, 5), (28, 6), (4, 17), (29, 24)])


def l_sirena(i):
    orc(i, CLOTH_W, WATER, ROSE)
    i.path([(24, 6), (27, 10), (24, 14)], 1.6, WATER)
    i.path([(8, 6), (5, 10), (8, 14)], 1.6, WATER)


def l_lento(i):
    col(i, IRON, BOLT, BOLT)
    stars(i, [(16, 7), (4, 24), (27, 26)], BOLT[4])
    i.path([(12, 5), (17, 9), (14, 11), (19, 16)], 1.5, BOLT)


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
    stars(i, pts, aura)
    out = np.asarray(i.image()).copy()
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
    if purity == 1:  # schegge grezze sulla loro roccia
        i.blob([(5, 26), (9, 22.6), (16, 23.4), (23, 22.6), (27, 26), (22, 29), (10, 29)], brush.STONE, grain=0.12)
        for base, tip, w in (((20.6, 25), (25, 13.6), 2.8), ((10.6, 25), (7, 15), 2.6), ((15.6, 26), (15, 7.6), 3.8)):
            shard(i, base, tip, w, ramp)
        i.px([(14, 13), (13, 15)], (255, 255, 255))
        return i.image()
    r = (0, 0, 8.4, 9.8, 11.2, 12.0)[purity]
    cx, cy = 16, 16
    out = [(cx + x * r, cy + y * r) for x, y in cut(kind)]
    inn = [(cx + x * r * 0.56, cy + y * r * 0.54 - 0.3) for x, y in cut(kind)]
    if kind == "brill":  # brillante di profilo: corona e padiglione
        inn = [(cx - 0.34 * r, cy - 0.72 * r), (cx + 0.34 * r, cy - 0.72 * r), (cx + 0.5 * r, cy - 0.2 * r), (cx, cy + 0.98 * r), (cx - 0.5 * r, cy - 0.2 * r)]
    n = len(out)
    if purity == 5:  # castone d'oro agli angoli
        for a in (45, 135, 225, 315):
            q = {"step": 1.1, "round": 1.0, "oval": 0.98}.get(kind, 0.88)
            x, y = cx + r * q * math.cos(math.radians(a)), cy + r * q * math.sin(math.radians(a))
            i.oval(x, y, 3.2, 3.2, GOLD)
    i.poly(out, ramp, flat=True)
    for k in range(n):
        a, b, c, d = out[k], out[(k + 1) % n], inn[(k + 1) % n], inn[k]
        mx, my = (a[0] + b[0] + c[0] + d[0]) / 4 - cx, (a[1] + b[1] + c[1] + d[1]) / 4 - cy
        l = (-0.62 * mx - 0.72 * my) / r
        i.poly([a, b, c, d], ramp, flat=True, lift=-0.08 + 0.68 * l + (0.08 if k % 2 else -0.05), line=False)
    if kind == "brill":
        top = cy - 0.2 * r
        i.poly([inn[4], inn[2], inn[3]], ramp, flat=True, lift=0.06, line=False)
        i.poly([inn[4], (cx, top), inn[3]], ramp, flat=True, lift=0.26, line=False)
        i.poly([inn[0], inn[1], inn[2], inn[4]], ramp, flat=True, lift=0.32, line=False)
        i.path([(cx - 1.0 * r, top), (cx + 1.0 * r, top)], 0.9, [ramp[1]] * 6, line=False)
    else:
        i.poly(inn, ramp, flat=True, lift=0.10, line=False)
        k = n // 2
        i.poly([inn[0], *inn[k:]], ramp, flat=True, lift=0.28, line=False)
        # La luce entra in alto a sinistra ed esce in basso a destra.
        i.poly([(cx + r * 0.08, cy + r * 0.44), (cx + r * 0.44, cy + r * 0.04), (cx + r * 0.36, cy + r * 0.36)], ramp, flat=True, lift=0.40, line=False)
    if code == "tig":
        i.stroke([(cx + 0.6, cy - r * 0.92), (cx + 2, cy), (cx + 0.6, cy + r * 0.92)], [0.8, 3.4, 0.8], EARTH, line=False)
        i.stroke([(cx - 0.6, cy - r * 0.7), (cx + 0.6, cy), (cx - 0.6, cy + r * 0.7)], [0.7, 1.4, 0.7], HOLY, line=False)
    if code == "opa":
        for k, (dx, dy) in enumerate(((-4, -1), (2, -5), (5, 2), (-2, 5), (1, 0), (-6, 3), (5, -3), (2, 6))):
            x, y = int(cx + dx * r / 11), int(cy + dy * r / 11)
            c = [WATER, BOLT, JADE, CLOTH_P][k % 4]
            i.px([(x, y), (x + 1, y)], c[4])
            i.px([(x, y + 1)], c[3])
    if code == "amb":  # l'insetto nella resina
        i.px([(16, 17), (17, 17), (17, 18), (18, 18), (18, 19)], (70, 24, 12))
        i.px([(15, 18), (16, 19), (19, 17), (18, 16)], (120, 44, 14))
    x, y = int(cx - r * 0.40), int(cy - r * 0.44)
    i.px([(x, y), (x + 1, y), (x, y + 1)], (255, 255, 255))
    if purity >= 4:
        i.spark(cx + int(r * 0.95), cy - int(r * 0.95), (255, 255, 255), 1)
    if purity == 5:
        i.spark(cx - int(r * 1.05), cy + int(r * 1.0), ramp[5], 1)
        i.spark(cx - int(r * 1.1), cy - int(r * 0.9), ramp[4], 0)
        i.spark(cx + int(r * 1.05), cy + int(r * 0.8), ramp[4], 0)
    return i.image()


# ------------------------------------------------------------------ materiali


def swirl(cx, cy, r, turns=1.6, a0=0.0, n=26):
    """Punti di una spirale che si chiude verso il centro."""
    return [(cx + r * (1 - t) * math.cos(a0 + t * turns * 2 * math.pi), cy + r * (1 - t) * math.sin(a0 + t * turns * 2 * math.pi)) for t in (j / n for j in range(n))]


def essence(kind):
    """Un frammento vivo di ogni elemento, ciascuno con la sua sagoma."""
    i = Icon()
    if kind == "fire":
        i.blob([(16, 2), (18.4, 8), (23, 9), (23, 6), (27, 13), (27.4, 20), (24, 27), (16, 30), (8, 27), (4.6, 20), (6, 13), (9.6, 9), (10, 13), (13, 10)], FIRE[:4] + [FIRE[3], FIRE[3]], lift=-0.12)
        i.blob([(17, 9), (19, 14), (23.4, 16), (23, 23), (16, 28), (9, 23.6), (9, 17), (12, 18), (14.6, 14)], [FIRE[2], FIRE[3], FIRE[3], FIRE[4], FIRE[4], FIRE[4]], line=False)
        i.blob([(16.4, 16), (18.6, 20), (20, 23.4), (16, 27), (12.4, 24), (13.6, 20.4)], [FIRE[4], FIRE[4], FIRE[5], FIRE[5], (255, 255, 255), (255, 255, 255)], line=False)
        flames(i, [(4, 8), (28, 6), (12, 3)])
    elif kind == "ice":
        for base, tip, w in (((20, 25), (28, 14), 2.8), ((12, 25), (4, 15), 2.8), ((19, 26), (22.6, 6.6), 3.2), ((13, 26), (9.4, 8), 3.2), ((16, 28), (16, 1.6), 4.2)):
            shard(i, base, tip, w, ICE)
        i.blob([(6, 27), (10, 24.4), (16, 25.6), (22, 24.4), (26, 27), (21, 30), (11, 30)], CLOTH_W)
        stars(i, [(4, 5), (28, 7)], ICE[5])
    elif kind == "thunder":
        i.oval(16, 16.4, 11.6, 11.6, NIGHT, lift=-0.1)
        i.stroke([(6.6, 20), (10, 24.6), (16, 26.6)], [0.8, 1.6, 0.6], [NIGHT[4]] * 6, line=False)
        i.poly([(20.4, 1), (8, 17.4), (14.6, 17.4), (10.4, 31), (25, 12.6), (17.6, 12.6)], BOLT, depth=2.4)
        i.poly([(19.4, 3.4), (10.4, 16), (13, 16)], [BOLT[5]] * 6, line=False)
        for pts in ([(3, 9), (5.6, 10.6), (5, 13)], [(29, 23), (26.8, 21.4), (27.4, 19)], [(25, 3), (26, 6), (28.4, 6.4)]):
            for q in pts:
                i.spark(round(q[0]), round(q[1]), BOLT[4], 0)
    elif kind == "holy":
        i.ring(16, 16, 12.6, 12.6, 2, GOLD)
        i.poly(turn(star_pts(4, 11, 3.4, -45), 16, 16), GOLD, depth=2)
        i.poly(turn(star_pts(4, 15.4, 3.8), 16, 16), HOLY, depth=2.4)
        for a in range(4):  # mezze facce in ombra: la stella è sfaccettata
            i.poly(turn([(0, 0), (0, -14.6), (3, -3)], 16, 16, 1, a * math.pi / 2), HOLY, flat=True, lift=-0.14, line=False)
        i.oval(16, 16, 3.4, 3.4, [HOLY[4], HOLY[5], HOLY[5], HOLY[5], HOLY[5], HOLY[5]], line=False)
        stars(i, [(4, 4), (28, 4), (4, 28), (28, 28)], HOLY[4])
    elif kind == "water":
        i.blob([(16, 1.6), (20, 8.6), (25, 15), (26, 21), (22.6, 27), (16, 29.6), (9.4, 27), (6, 21), (7, 15), (12, 8.6)], WATER, depth=6)
        i.blob([(7.6, 19), (12, 16.6), (16, 19), (20.4, 21), (24.8, 18.6), (24, 24), (20.6, 27), (16, 28.2), (11, 26.6), (8, 23)], [WATER[1], WATER[1], WATER[2], WATER[2], WATER[3], WATER[3]], line=False)
        i.stroke([(7.8, 18.6), (12, 16.6), (16, 19), (20.4, 21), (24.6, 18.6)], 1.1, [WATER[4]] * 6, line=False)
        i.stroke([(11.6, 12), (9.8, 15)], 1.8, [(255, 255, 255)] * 6, line=False)
        i.px([(13, 9), (12, 23), (18, 25), (20, 24)], WATER[5])
        for x, y in ((4, 10), (28, 8), (28, 26)):
            i.spark(x, y, WATER[5], 0)
            i.spark(x, y + 1, WATER[4], 0)
    elif kind == "earth":
        i.blob([(4, 25), (6, 17), (11, 11.6), (18, 11), (25, 15), (28.4, 23), (25, 28.6), (15, 30), (7, 28.6)], EARTH, grain=0.06, depth=6)
        i.path([(9, 17), (13, 21), (12, 26)], 1, [EARTH[0]] * 6, line=False)
        i.path([(13, 21), (18, 23), (21, 28)], 1, [EARTH[0]] * 6, line=False)
        for base, tip, w in (((21, 16), (26.6, 6), 2.6), ((12, 15), (8, 6), 2.4), ((16.6, 17), (17, 1.8), 3.6)):
            shard(i, base, tip, w, JADE)
        i.blob([(8, 15), (13, 14), (18, 15.6), (24, 15), (22, 18), (15, 18.6), (10, 17.6)], CLOTH_G)
        stars(i, [(4, 10), (28, 14)], JADE[4])
    elif kind == "wind":
        for (cx, cy, r, turns, a0), w in (((16, 15.6, 13.6, 1.35, 2.7), [0.8, 3.4, 3.8, 2]), ((16, 17, 13, 0.62, 5.6), [0.6, 2.6, 3, 1])):
            i.stroke(swirl(cx, cy, r, turns, a0)[: 22 if turns > 1 else 14], w, WIND, smooth=False)
        i.oval(16, 16, 2.6, 2.6, [WIND[4], WIND[5], WIND[5], WIND[5], WIND[5], WIND[5]], line=False)
        i.blob([(24, 24), (28, 23), (29.6, 26.6), (26, 28)], CLOTH_G)
        stars(i, [(5, 4), (28, 6), (3, 26)], WIND[4])
    else:
        for pts, w in (([(9, 14), (6, 9), (8, 3.4)], [6, 4, 0.6]), ([(16, 10), (14, 5), (17, 1)], [6, 4, 0.6]), ([(23, 14), (26.4, 9), (24.6, 4)], [6, 4, 0.6]), ([(6, 19), (3, 17), (2, 13)], [4, 2.6, 0.6]), ([(26, 20), (29.4, 18), (30, 14)], [4, 2.6, 0.6])):
            i.stroke(pts, w, DARK, lift=0.05)
        i.oval(16, 19, 11, 11, [DARK[0], DARK[0], DARK[1], DARK[1], DARK[2], DARK[3]])
        i.stroke(swirl(16, 19, 9, 1.5, 3.6)[:22], [0.8, 2.4, 2, 0.8], DARK, smooth=False, lift=0.12, line=False)
        i.oval(16.4, 19.2, 3, 3, [(4, 2, 10)] * 6, line=False)
        i.px([(16, 18), (17, 19)], (255, 255, 255))
        i.px([(8, 14), (9, 12), (10, 11)], DARK[5])
        stars(i, [(3, 28), (29, 27)], DARK[4])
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
    elif key == "moon_tear":
        i.poly([(16, 4), (22, 14), (24, 20), (21, 26), (16, 28), (11, 26), (8, 20), (10, 14)], ICE, lift=0.08)
        i.oval(16, 20, 4.6, 4.6, CLOTH_W)
        i.oval(18, 18.8, 3.8, 3.8, ICE, lift=-0.1, line=False)
        i.px([(12, 16), (13, 14), (12, 17), (14, 12)], (255, 255, 255))
        stars(i, [(5, 7), (27, 9), (26, 26)], ICE[5])
    elif key == "dragon_heart":
        i.poly([(16, 28), (6, 18), (5, 11), (9, 7), (14, 8), (16, 11), (18, 8), (23, 7), (27, 11), (26, 18)], CLOTH_R, depth=6)
        for r, y in enumerate((12, 15.4, 18.8, 22.2)):
            for x in range(8 + (r % 2) * 2, 26, 4):
                if abs(x - 16) < 10.6 - r * 2.2:
                    i.stroke([(x - 1.9, y - 0.8), (x, y + 1.4), (x + 1.9, y - 0.8)], 0.9, [CLOTH_R[1]] * 6, line=False)
                    i.px([(x, int(y) - 1)], CLOTH_R[4] if x < 16 else CLOTH_R[3])
        i.path([(18, 8), (20, 4), (24, 3)], 2, FIRE)
        i.path([(14, 8), (12, 4)], 2, FIRE)
        i.px([(9, 10), (8, 11), (9, 11), (8, 12)], (255, 220, 200))
    elif key == "star_dust":
        i.blob([(3, 27), (7, 23.6), (11, 19), (16, 17.4), (21, 19.6), (26, 24), (29, 27.4), (22, 30), (9, 30)], GOLD, grain=0.22, depth=5, lift=0.05)
        i.px([(12, 22), (18, 21), (22, 25), (8, 26), (15, 26), (19, 28), (25, 27)], (255, 255, 255))
        i.px([(14, 23), (10, 24), (20, 23), (17, 25), (12, 28), (23, 28)], HOLY[4])
        i.poly(turn(star_pts(5, 7.6, 3.2), 16.6, 9.4), BOLT, depth=2.2)
        i.px([(15, 7), (15, 8), (14, 8)], (255, 255, 255))
        for x, y, r in ((6, 9, 1), (27, 11, 1), (24, 3, 0), (8, 16, 0), (4, 19, 0), (27, 18, 0)):
            i.spark(x, y, HOLY[5] if r else BOLT[4], r)
    elif key == "legend_shard":
        shard(i, (22, 27), (27, 13), 3, GOLD)
        shard(i, (10, 27), (5, 15), 2.8, GOLD)
        shard(i, (16, 29), (16.6, 1.6), 5.4, GOLD)
        i.path([(13.4, 14), (18, 18), (15.4, 23)], 1, [GOLD[1]] * 6, line=False)
        i.px([(14, 9), (14, 10), (13, 12)], (255, 255, 255))
        stars(i, [(26, 5), (5, 6), (28, 27)], GOLD[5])
    elif key == "myth_shard":
        shard(i, (22, 26), (28.4, 10), 3.4, ROSE)
        shard(i, (10, 26), (3.6, 11), 3.4, ROSE)
        shard(i, (16, 30), (16, 1), 5.6, CLOTH_R)
        i.poly([(16, 12), (18.4, 16), (16, 20), (13.6, 16)], ROSE, lift=0.2)
        i.px([(14, 8), (14, 9), (13, 11), (15, 15)], (255, 255, 255))
        stars(i, [(6, 4), (27, 4), (4, 28), (28, 28)], ROSE[5])
    return i.image()


# ------------------------------------------------------------------ consumabili


def flask(liquid, neck=BRASS):
    glass = [ICE[1], ICE[2], ICE[3], ICE[4], ICE[5], ICE[5]]
    i = Icon()
    i.poly([(12.8, 6), (19.2, 6), (19.2, 13), (12.8, 13)], glass)
    i.oval(16, 20, 10.2, 9.6, glass)
    i.oval(16, 20.4, 8.2, 7.6, liquid, line=False)
    i.stroke([(8.4, 17.4), (12, 16.2), (16, 17.4), (20, 16.2), (23.6, 17.4)], 1.2, [liquid[4]] * 6, line=False)
    i.poly([(11.4, 2.4), (20.6, 2.4), (20, 6.6), (12, 6.6)], neck)
    i.stroke([(12, 9.4), (20, 9.4)], 1.7, neck)
    i.px([(10, 15), (9, 16), (9, 17), (10, 16), (11, 13), (14, 11)], (255, 255, 255))
    i.px([(21, 24), (20, 25)], liquid[5])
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
        for x, y in ((4, 5), (28, 8), (27, 28)):
            i.spark(x, y, BOLT[5], 1)
        return i.image()
    if code == "ombra":
        i = flask(DARK, IRON)
        i.blob([(10.6, 21.4), (16, 18.4), (21.4, 21.4), (16, 24.4)], ROSE)
        i.px([(16, 20), (16, 21), (16, 22), (15, 21)], (10, 4, 20))
        stars(i, [(4, 8), (28, 11), (5, 27)], DARK[4])
        return i.image()
    if code == "fumo":
        i = Icon()
        for x, y, r in ((22.4, 9.6, 4.6), (9, 9, 4.4), (16, 6.4, 5.4), (25.6, 14.6, 3), (5.6, 14, 2.8)):
            i.oval(x, y, r, r * 0.86, CLOTH_W)
        i.oval(16, 21.6, 9.4, 8.6, IRON)
        i.poly([(12, 11.6), (20, 11.6), (20.6, 15), (11.4, 15)], BRASS)
        i.stroke([(6.8, 22), (12, 24.4), (20, 24.4), (25.2, 22)], 2.4, CLOTH_R)
        i.blob([(14, 22.6), (18, 22.6), (18, 26.4), (14, 26.4)], BRASS)
        i.px([(10, 17), (11, 16), (10, 18), (9, 19)], IRON[5])
        i.px([(14, 5), (13, 6), (8, 7)], (255, 255, 255))
        return i.image()
    if code == "benedetta":
        i = flask(HOLY, GOLD)
        i.path([(16, 15.6), (16, 26)], 2.6, GOLD)
        i.path([(12, 19.4), (20, 19.4)], 2.6, GOLD)
        stars(i, [(5, 6), (27, 8), (28, 27)], HOLY[5])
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


# Pergamene: cinque pose diverse e un simbolo grande e luminoso per ogni incantesimo.


def rolled(i, a, b, w, ramp=PAPER, lift=0.0):
    """Rotolo da `a` a `b`: cilindro con la spirale della carta in vista sul capo `b`."""
    d = math.dist(a, b)
    ang = math.atan2(b[1] - a[1], b[0] - a[0])
    h = w / 2
    i.poly(turn([(0, -h), (d, -h), (d, h), (0, h)], *a, 1, ang), ramp, depth=h, lift=lift)
    e = [(d + 0.30 * w * math.cos(t), h * 1.12 * math.sin(t)) for t in (k * math.pi / 12 for k in range(24))]
    i.poly(turn(e, *a, 1, ang), ramp, flat=True, lift=0.28)
    i.poly(turn([(d + (x - d) * 0.62, y * 0.62) for x, y in e], *a, 1, ang), [ramp[1]] * 6, line=False)
    i.poly(turn([(d + (x - d) * 0.3, y * 0.36) for x, y in e], *a, 1, ang), [ramp[4]] * 6, line=False)


def seal(i, x, y, ramp, r=2.6):
    i.path([(x - 0.6, y + 1), (x - 2, y + r + 2.6)], 1.7, ramp, lift=-0.1)
    i.path([(x + 0.8, y + 1), (x + 2.2, y + r + 2.2)], 1.7, ramp, lift=-0.1)
    i.oval(x, y, r, r, ramp)
    i.px([(int(x) - 1, int(y) - 1)], ramp[5])


def p_open(i, mark, ramp):
    """Srotolata in piedi."""
    i.blob([(6.6, 6), (16, 6.6), (25.4, 6), (24.8, 13), (26, 20), (25, 26.6), (16, 26), (7, 26.6), (6, 20), (7.2, 13)], PAPER, depth=5, lift=0.06)
    i.path([(7, 8.8), (25, 8.8)], 1.2, [PAPER[1]] * 6, line=False)
    mark(i, 16, 16.4, 0.92)
    rolled(i, (4.4, 5), (27, 5), 5.4)
    rolled(i, (27.6, 27.4), (5, 27.4), 5.6)
    seal(i, 23, 26, ramp, 2.2)


def p_tilt(i, mark, ramp):
    """Arrotolata in diagonale: l'incantesimo esce dal capo."""
    rolled(i, (4.4, 27.4), (17.4, 14.4), 9)
    i.path([(6.4, 19.4), (12.6, 25.6)], 2.8, ramp)
    i.blob([(10.4, 26.6), (15, 25), (17.4, 28.4), (13, 30.4)], ramp)
    i.blob([(13, 25), (17.4, 21.6), (20, 24.4), (15.6, 27)], ramp, lift=0.08)
    i.oval(13, 25.6, 1.8, 1.8, ramp, lift=0.15)
    mark(i, 21, 10.6, 1.12)


def p_hover(i, mark, ramp):
    """Rotolo legato in basso, simbolo sospeso sopra."""
    rolled(i, (3.6, 26), (27.4, 26), 7.4)
    i.path([(11, 22.2), (11, 29.8)], 2.2, ramp)
    i.path([(20.6, 22.2), (20.6, 29.8)], 2.2, ramp)
    seal(i, 15.8, 26, ramp, 2.7)
    mark(i, 16, 10.8, 1.22)


def p_drape(i, mark, ramp):
    """Mezza srotolata, di sbieco."""
    i.blob([(5, 9), (13, 5.4), (21.4, 4), (24, 11), (26.4, 18), (28, 23), (20, 25), (11.4, 28.6), (8.4, 21), (6, 15)], PAPER, depth=5, lift=0.06)
    mark(i, 16.4, 15.4, 0.95)
    rolled(i, (3.6, 10.4), (21.4, 4), 5.4)
    rolled(i, (28.4, 22.4), (9.6, 28.4), 5.4)
    i.path([(22, 24), (25.4, 30)], 1.8, ramp)
    i.path([(23, 24), (28.6, 28.4)], 1.8, ramp, lift=0.1)
    i.oval(22.4, 24, 2.4, 2.4, ramp)


def p_medal(i, mark, ramp):
    """Arrotolata, col simbolo su un medaglione."""
    rolled(i, (4, 9.6), (26.6, 23), 9.6)
    i.path([(5.4, 24.6), (24.6, 6)], 2.8, ramp)
    i.path([(24.4, 6), (28, 3), (29.4, 7)], 2, ramp)
    i.oval(15.6, 15.8, 9, 9, GOLD)
    i.oval(15.6, 15.8, 7.4, 7.4, [ramp[0], ramp[0], ramp[1], ramp[1], ramp[1], ramp[2]])
    mark(i, 15.6, 15.8, 0.74)


WHITE1 = [(255, 255, 255)] * 6


def e_torrente(i, x, y, k):
    i.blob(turn([(-9, 8), (-8.4, 0), (-4.6, -6.4), (2, -8), (7.6, -4.4), (8, 0), (5.4, 1), (4, -2.4), (0.4, -2.6), (-1, 1.4), (2.4, 5), (9.4, 5.6), (9, 8.6)], x, y, k), WATER, depth=4)
    i.stroke(turn([(-6, -2.4), (-2, -6.4), (3, -6.6), (7, -2.6)], x, y, k), [0.8, 1.6, 0.8], WHITE1, line=False)
    i.stroke(turn([(-7, 6), (-4, 2), (-3, 5.4), (3, 7)], x, y, k), 1, [WATER[4]] * 6, line=False)
    for dx, dy in ((9, -6), (4, -11), (-9, -6)):
        i.spark(round(x + dx * k), round(y + dy * k), WATER[5], 0)


def e_pioggia(i, x, y, k):
    for dx, dy in ((-6, 4), (-1.6, 5.6), (3, 4), (7, 5.4)):
        i.stroke(turn([(dx + 1, dy - 1), (dx - 1, dy + 3.6)], x, y, k), 1.9 * k, WATER, lift=0.15)
    for dx, dy, r in ((-5.4, -1, 4.4), (5.4, -0.6, 4.4), (0, -4, 5.8)):
        i.oval(x + dx * k, y + dy * k, r * k, r * k * 0.92, NIGHT, lift=0.1)
    i.poly(turn([(-6.4, 0), (6.4, 0), (6.4, 3), (-6.4, 3)], x, y, k), NIGHT, line=False, lift=-0.05)
    i.px([(round(x - 2 * k), round(y - 7 * k)), (round(x - 7 * k), round(y - 3 * k))], NIGHT[5])


def e_ciclone(i, x, y, k):
    for dy, w, dx in ((7.6, 1.8, 1.4), (4.6, 3.2, -0.8), (1, 5, 0.8), (-3, 7, -0.6), (-7, 9, 0.4)):
        i.oval(x + dx * k, y + dy * k, w * k, 2.5 * k, WIND)
        i.stroke(turn([(dx - w * 0.6, dy - 0.6), (dx, dy - 1.2), (dx + w * 0.4, dy - 0.9)], x, y, k), 0.9, [WIND[5]] * 6, line=False)
    i.oval(x + 0.4 * k, y - 7.2 * k, 6.4 * k, 1.2 * k, [WIND[0]] * 6, line=False)


def e_globo(i, x, y, k):
    i.oval(x, y, 8.6 * k, 8.6 * k, NIGHT)
    i.poly(turn([(2.4, -8), (-5, 1), (-0.6, 1), (-2.6, 8.4), (5.4, -1.8), (1, -1.8)], x, y, k), BOLT, lift=0.1)
    i.px([(round(x - 5 * k), round(y - 4 * k)), (round(x - 4 * k), round(y - 5 * k))], (255, 255, 255))
    for dx, dy in ((10, -5), (-10, 4), (8, 8), (-8, -8)):
        i.spark(round(x + dx * k), round(y + dy * k), BOLT[4], 0)


def e_stella(i, x, y, k):
    for (ax, ay), (bx, by), r in (((1, 0), (10, -8), FIRE), ((-2, -2), (4, -10), BOLT), ((3, 3), (11, -1), BOLT)):
        i.stroke(turn([(ax, ay), (bx, by)], x, y, k), [3.4 * k, 0.6], r)
    i.poly(turn(star_pts(5, 8.4, 3.6, -100), x - 1.6 * k, y + 1.6 * k, k), HOLY, depth=2.4)
    i.oval(x - 1.6 * k, y + 1.6 * k, 2 * k, 2 * k, WHITE1, line=False)


def e_consacra(i, x, y, k):
    for a in range(8):
        i.path(turn([(0, -6), (0, -10.4 if a % 2 == 0 else -8.6)], x, y, k, a * math.pi / 4), 1.6 * k, GOLD)
    i.oval(x, y, 7.4 * k, 7.4 * k, GOLD)
    i.oval(x, y, 5.8 * k, 5.8 * k, CLOTH_B, lift=-0.08)
    i.path(turn([(0, -4.4), (0, 4.6)], x, y, k), 2 * k, HOLY, lift=0.2)
    i.path(turn([(-3.4, -1), (3.4, -1)], x, y, k), 2 * k, HOLY, lift=0.2, line=False)


def e_velo(i, x, y, k):
    i.blob(turn([(0, -9), (5.4, -6.6), (7.4, 0), (8.4, 7.4), (5, 6), (2.6, 9.4), (0, 6.4), (-3, 9.4), (-5, 6), (-8.6, 7.4), (-7.4, 0), (-5.4, -6.6)], x, y, k), CLOTH_P, depth=4, folds=(0.0, 5 * k, 0.08))
    i.blob(turn([(0, -6), (4, -3.4), (3.6, 1.4), (0, 3), (-3.6, 1.4), (-4, -3.4)], x, y, k), [DARK[0]] * 6, line=False)
    for d in (-2, 1.4):
        i.px([(round(x + d * k), round(y - 1.4 * k)), (round(x + d * k), round(y - 0.4 * k))], BOLT[4])


def e_bagliore(i, x, y, k):
    i.poly(turn(star_pts(8, 9.4, 4.4, -67.5), x, y, k), FIRE[2:] + [FIRE[4]] * 2, depth=2)
    i.poly(turn(star_pts(4, 11, 3), x, y, k), BOLT, depth=2)
    i.oval(x, y, 3.6 * k, 3.6 * k, [BOLT[4], BOLT[5], BOLT[5], BOLT[5], BOLT[5], BOLT[5]], line=False)


def heart(x, y, k):
    return turn([(0, 8.6), (-5.6, 3.4), (-8.4, -1.6), (-7, -6), (-3.4, -7), (0, -4), (3.4, -7), (7, -6), (8.4, -1.6), (5.6, 3.4)], x, y, k)


def e_malia(i, x, y, k):
    i.blob(heart(x, y, k), ROSE, depth=4)
    i.stroke(turn([(-5.6, -2), (-4, -4.6)], x, y, k), 1.6, WHITE1, line=False)
    i.stroke(turn([(-10.6, 5.6), (-7, 4)], x, y, k), 1.7, GOLD)
    i.stroke(turn([(5.4, -2), (11, -5)], x, y, k), 1.7, GOLD)
    i.poly(turn([(9, -6.6), (12, -5), (9.4, -2)], x, y, k), GOLD)
    for dx, dy in ((9, 4), (-9, -8), (7, -10)):
        i.spark(round(x + dx * k), round(y + dy * k), ROSE[4], 0)


def e_condanna(i, x, y, k):
    for pts in ([(-5, -3), (-8.4, -6), (-7, -11)], [(0, -6), (-1, -9), (1.4, -12.4)], [(5, -3), (8.6, -6), (7.4, -11)]):
        i.stroke(turn(pts, x, y, k), [5 * k, 3.4 * k, 0.6], DARK)
    i.blob(turn([(0, -8), (6, -6), (8, 0), (5.6, 4), (4.4, 8.4), (-4.4, 8.4), (-5.6, 4), (-8, 0), (-6, -6)], x, y, k), BONE, depth=4)
    ink = [(22, 8, 30)] * 6
    for d in (-3.2, 3.2):
        i.oval(x + d * k, y + 0.4 * k, 2.3 * k, 2.6 * k, ink, line=False)
        i.px([(round(x + d * k - 0.5), round(y + 0.2 * k))], DARK[4])
    i.px([(round(x - 0.5), round(y + 3.6 * k))], ink[0])
    for d in (-2, 0.4, 2.8):
        i.px([(round(x + (d - 0.6) * k), round(y + 6.6 * k)), (round(x + (d - 0.6) * k), round(y + 7.6 * k))], BONE[1])


def e_miasma(i, x, y, k):
    for dx, dy, r in ((-5.4, 2, 4.6), (5.6, 2.6, 4.4), (0.4, 4.6, 4.4), (-2.6, -3, 5), (4, -3.4, 4)):
        i.oval(x + dx * k, y + dy * k, r * k, r * k * 0.9, JADE)
    for d in (-2.6, 2.4):
        i.oval(x + d * k, y + 0.6 * k, 1.7 * k, 1.9 * k, [JADE[0]] * 6, line=False)
    for dx, dy, r in ((8, -8, 1.8), (-8.6, -6.4, 1.4)):
        i.oval(x + dx * k, y + dy * k, r * k, r * k, JADE, lift=0.15)


def e_ore(i, x, y, k):
    i.poly(turn([(-5.4, -7), (5.4, -7), (4, -3), (1, 0), (4, 3), (5.4, 7), (-5.4, 7), (-4, 3), (-1, 0), (-4, -3)], x, y, k), ICE, lift=0.1)
    i.poly(turn([(-3.4, -3.6), (3.4, -3.6), (0, -0.4)], x, y, k), FIRE[2:] + [FIRE[4]] * 2, line=False)
    i.poly(turn([(-4.2, 6.4), (4.2, 6.4), (0, 2.6)], x, y, k), FIRE[2:] + [FIRE[4]] * 2, line=False)
    for d in (-7.8, 7.8):
        i.path(turn([(-6.6, d), (6.6, d)], x, y, k), 2.6 * k, GOLD)


def e_frana(i, x, y, k):
    for (dx, dy), r, a in (((4.6, -5.4), 4.2, 0.3), ((-5.4, -1.4), 5, 1.1), ((3.6, 4.4), 5.6, 0.0)):
        i.poly(turn([(-1, -0.4), (-0.4, -1), (0.6, -0.9), (1, -0.1), (0.7, 0.8), (-0.3, 1), (-0.9, 0.6)], x + dx * k, y + dy * k, r * k, a), brush.STONE, depth=3)
    for dx, dy in ((-9, 6), (-4, 9), (10, -1), (-1, -10)):
        i.spark(round(x + dx * k), round(y + dy * k), SAND[4], 0)


def e_terremoto(i, x, y, k):
    i.poly(turn([(-10, -3), (-3, -5), (-1, -1), (-4, 3), (-1.6, 8.6), (-9, 7.6)], x, y, k), EARTH, depth=3)
    i.poly(turn([(10, -5.4), (4, -6.6), (1.6, -2), (3, 2), (0.6, 8), (9.4, 6)], x, y, k), EARTH, depth=3, lift=-0.05)
    i.path(turn([(1, -9.6), (0.6, -3), (-1, 2), (0, 9.6)], x, y, k), 1.9 * k, FIRE, lift=0.15)
    i.path(turn([(-9, -3.6), (-3.4, -5.4)], x, y, k), 1.2, [CLOTH_G[3]] * 6, line=False)
    i.path(turn([(4.4, -7), (9.6, -6)], x, y, k), 1.2, [CLOTH_G[3]] * 6, line=False)
    flames(i, [(round(x + 4 * k), round(y - 11 * k)), (round(x - 4 * k), round(y - 9 * k))])


def e_rovi(i, x, y, k):
    ring = [(7.4 * math.cos(t), 7.4 * math.sin(t)) for t in (j * math.pi / 5 for j in range(11))]
    i.path(turn(ring, x, y, k), 2.4 * k, CLOTH_G)
    for j in range(8):
        a = j * math.pi / 4 + 0.3
        i.poly(turn([(7.6, -1.6), (11.4, 0.6), (7.6, 1.4)], x, y, k, a), CLOTH_G, lift=0.12)
    i.oval(x, y, 4.6 * k, 4.6 * k, CLOTH_R)
    i.stroke(swirl(x, y, 3.4 * k, 1.2, 3.6, 14), 0.9, [CLOTH_R[0]] * 6, smooth=False, line=False)
    i.px([(round(x - 2 * k), round(y - 3 * k))], CLOTH_R[5])


def e_abisso(i, x, y, k):
    for q in (-1, 1):
        for pts in ([(q * 3, 3), (q * 8, 5), (q * 7, 9.6), (q * 10.4, 10)], [(q * 4, -1), (q * 9, -1), (q * 10, -5.6)], [(q * 1.4, 4), (q * 3, 8), (q * 1.4, 11)]):
            i.stroke(turn(pts, x, y, k), [3.4 * k, 2.4 * k, 0.8], DARK, lift=0.06)
    i.oval(x, y - 1.4 * k, 7.2 * k, 6.8 * k, DARK)
    i.blob(turn([(-5, -1.4), (0, -5), (5, -1.4), (0, 2)], x, y, k), BOLT)
    i.path(turn([(0, -4), (0, 1)], x, y, k), 1.5, [(14, 4, 24)] * 6, line=False)


SCROLLS = {
    "torrente": (p_hover, e_torrente, WATER), "pioggia": (p_hover, e_pioggia, WATER), "ciclone": (p_tilt, e_ciclone, JADE), "globo": (p_medal, e_globo, CLOTH_P),
    "stella": (p_tilt, e_stella, CLOTH_R), "consacra": (p_open, e_consacra, CLOTH_B), "velo": (p_open, e_velo, CLOTH_P), "bagliore": (p_hover, e_bagliore, FIRE),
    "malia": (p_drape, e_malia, ROSE), "condanna": (p_tilt, e_condanna, DARK), "miasma": (p_tilt, e_miasma, JADE), "ore": (p_open, e_ore, CLOTH_B),
    "frana": (p_hover, e_frana, SAND), "terremoto": (p_hover, e_terremoto, FIRE), "rovi": (p_medal, e_rovi, CLOTH_G), "abisso": (p_hover, e_abisso, DARK),
}


def scroll(code):
    pose, mark, ramp = SCROLLS[code]
    i = Icon()
    pose(i, mark, ramp)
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


TROPHIES = {"maestria": a_maestria, "reazioni": a_reazioni, "presagi": a_presagi, "collezioni": a_collezioni, "mercato": a_mercato, "nemesi": a_nemesi}


# ------------------------------------------------------------------ tutto insieme


def draw(name):
    """Disegna una sola icona dal suo nome nell'atlante."""
    if name in BASES or name.startswith("legend_") and name[7:] in LEGENDS or name.startswith("trofeo_"):
        i = Icon()
        (BASES.get(name) or LEGENDS.get(name[7:]) or TROPHIES.get(name[7:]))(i)
        return i.image()
    kind, _, rest = name.partition("_")
    if kind == "legend":
        return rework(rest)
    if kind == "gem":
        return gem(rest[:-2], int(rest[-1]))
    if kind == "mat":
        return material(rest)
    return scroll(rest[2:]) if rest.startswith("p_") else consumable(rest)


def names():
    out = [*BASES, *("legend_" + k for k in (*LEGENDS, *REWORK)), *(f"gem_{k}_{p}" for k in GEMS for p in range(1, 6))]
    out += ["mat_" + k for k in ("ess_fire", "ess_ice", "ess_thunder", "ess_holy", "ess_water", "ess_earth", "ess_wind", "ess_dark",
                                 "ember", "moon_tear", "dragon_heart", "star_dust", "legend_shard", "myth_shard")]
    out += ["use_" + k for k in ("otre", "sfera", "ombra", "fumo", "benedetta", "siero", "sabbia", "rovo")]
    return out + ["use_p_" + k for k in SCROLLS]


def sheet(extra=()):
    """Nome -> immagine di ogni icona fatta qui."""
    todo = [*names(), *extra]
    with Pool(min(6, os.cpu_count() or 1)) as pool:
        return dict(zip(todo, pool.map(draw, todo, chunksize=2)))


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
    made = sheet(["trofeo_" + k for k in TROPHIES])
    trophies = {k: made.pop("trofeo_" + k) for k in TROPHIES}
    for k, im in made.items():
        im.save(OUT / f"{k}.png")
    print(f"{OUT.relative_to(ROOT)}: {len(made)} icone")
    for k, im in trophies.items():
        for d in (HERE / "pixellab" / "achievements", ROOT / "client" / "assets" / "achievements"):
            im.save(d / f"{k}.png")
    print(f"traguardi: {len(TROPHIES)} icone di categoria")
    import pixellab_icons

    pixellab_icons.atlas()


if __name__ == "__main__":
    sys.path.insert(0, str(HERE))
    main()
