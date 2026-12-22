"""I ritratti umani delle otto classi nuove.

Volti, mani e parte delle vesti vengono dai ritratti originali, così la mano è
la stessa; teste, copricapi, armi e sfondi sono disegnati con `brush.py`.
`FACE` dà i punti di riferimento che servono a `peoples.py` per ricavarne i
quattro popoli non umani.
"""

from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image

import brush as B
from brush import INK, Canvas, hx, rgb
from peoples import area, background, box, lum, planes, tint

SRC = Path(__file__).parent / "pixellab" / "portraits"
N = 64
BRONZE = hx("301408", "643410", "9c5c1c", "d0903c", "f0c474", "fff0c0")
SPECTRE = hx("0c3020", "14603c", "28a05c", "64dc84", "b4fcb0", "f4ffe8")

FACE = {
    "ascetic": dict(face=(15, 7, 45, 41), hands=[(4, 34, 20, 44), (24, 38, 40, 53)], hair=None, eyes=(16, 22, 31, 27), ear=(38, 25), wear="hood", brow=(18, 29, 21), chin=(23, 35), hook=(42, 16)),
    "necromancer": dict(face=(10, 17, 29, 43), hands=[(41, 47, 52, 64)], hair=("white", [(8, 12), (22, 11), (38, 30), (38, 43), (20, 43), (8, 36)]), eyes=(11, 23, 25, 28), ear=(29, 27), wear="hood", brow=(12, 23, 23), chin=(17, 36), hook=(15, 11)),
    "chronomancer": dict(face=(23, 20, 40, 38), hands=[(8, 46, 17, 60)], hair=("white", [(25, 21), (28, 17), (33, 20), (38, 28), (42, 34), (41, 50), (35, 50), (37, 34), (26, 26), (29, 34), (28, 47), (24, 45)]), eyes=(25, 25, 38, 29), ear=(41, 28), wear="hood", brow=(26, 37, 24), chin=(32, 37), hook=(33, 15)),
    "bladedancer": dict(face=(22, 14, 42, 39), hands=[(0, 34, 64, 64)], hair=("mask", None), eyes=(25, 25, 38, 29), ear=(41, 28), wear="bare", brow=(26, 37, 24), chin=(32, 37), hook=(44, 14)),
    "berserker": dict(face=(22, 17, 43, 36), hands=[(0, 36, 64, 64)], hair=("mask", None), eyes=(24, 20, 36, 26), ear=(41, 25), wear="hood", brow=(25, 35, 20), chin=(29, 34), hook=(46, 14)),
    "engineer": dict(face=(15, 15, 41, 39), hands=[], hair=("brown", (10, 0, 49, 35)), eyes=(16, 22, 31, 27), ear=(37, 25), ear2=(13, 25), wear="bare", brow=(18, 29, 21), chin=(23, 35), hook=(40, 14)),
    "stormcaller": dict(face=(19, 20, 40, 43), hands=[(8, 45, 18, 60)], hair=("mask", None), eyes=(21, 25, 33, 30), ear=(37, 29), wear="bare", brow=(22, 32, 24), chin=(27, 37), hook=(43, 20)),
    "oracle": dict(face=(12, 14, 30, 39), hands=[(40, 40, 52, 61)], hair=("white", [(9, 15), (15, 12), (21, 13), (28, 19), (34, 29), (35, 37), (30, 42), (24, 38), (19, 41), (15, 41), (9, 33)]), blind=True, eyes=(15, 21, 28, 27), ear=(31, 25), wear="hood", brow=None, chin=(20, 34), hook=(20, 11)),
}


def src(cls):
    return Image.open(SRC / f"human_{cls}.png").convert("RGBA")


def paste(c, im, mask, dx=0, dy=0):
    a = np.asarray(im.convert("RGB"), int)
    for y, x in zip(*np.nonzero(mask)):
        X, Y = x + dx, y + dy
        if 0 <= X < N and 0 <= Y < N:
            c.a[Y, X] = a[y, x]
            c.m[Y, X] = c.k
    c.k += 1


def flesh_of(im, where):
    """Pelle del ritratto originale dentro `where`, col suo contorno."""
    a = np.asarray(im.convert("RGB"), int)
    h, s, v = planes(a)
    m = ((h < 0.078) | (h > 0.965)) & (s > 0.14) & (s < 0.8) & (v > 0.40) & where
    return m


def scrub(c, where, keep, tone=None):
    """Toglie dal volto i resti di capelli e contorni che non servono più (salvo `keep`)."""
    h, s, v = planes(c.a)
    bad = where & ~keep & ((v < .62) | (h > .1) & (h < .95) & (s > .18))
    col = B.SKIN[4] if tone is None else tone
    c.a[bad] = col


def arm_wraps(c, pts, w, ramp=B.WHITE):
    """Avambraccio fasciato."""
    m = c.stroke(pts, w, ramp, depth=4, lift=-0.04)
    (x0, y0), (x1, y1) = pts[0], pts[-1]
    n = int(math.dist(pts[0], pts[-1]) / 3.2)
    for i in range(1, n + 1):
        t = i / (n + 0.5)
        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
        c.part(c.stroke_m([(x - 9, y + 3), (x + 9, y - 3)], 1.0, False), [ramp[2]] * 2, depth=1, line=None, clip=m, cut=0.4)
    return m


# ------------------------------------------------------------------ asceta


def ascetic():
    al, ar = src("alchemist"), src("arcanist")
    c = Canvas(N)
    # Cerchio di fuoco interiore dietro la testa.
    for r, col in ((25.5, (52, 62, 92)), (24.3, (120, 92, 62)), (23.2, (206, 144, 62)), (22.0, (120, 92, 62))):
        for i in range(720):
            t = math.radians(i / 2)
            x, y = round(31 + r * math.cos(t)), round(23 + r * math.sin(t))
            if 0 <= x < N and 0 <= y < 46 and (i // 20) % 6 != 5:
                c.a[y, x] = col
    # Spalle: veste blu, drappo zafferano di traverso.
    c.blob([(3, 66), (4, 53), (11, 45), (23, 40), (39, 40), (52, 44), (60, 53), (62, 66)], B.BLUE, depth=9, folds=(0.5, 7.5, 0.13), gain=1.25, lift=0.02)
    c.poly([(21, 40), (38, 40), (31, 55)], B.SKIN, depth=5, lift=0.12)
    c.stroke([(28, 46), (30, 53)], 0.9, [B.SKIN[2]] * 2, line=None, cut=0.3)
    c.stroke([(20, 40), (25, 48), (32, 57), (34, 66)], 3.2, B.GOLD, depth=1.8)
    c.blob([(36, 41), (45, 41), (56, 46), (62, 56), (63, 66), (26, 66), (30, 57), (36, 49)], B.SAFFRON, depth=7, folds=(0.95, 6.0, 0.17), gain=1.2, lift=0.03)
    # Testa rasata: cranio dipinto, volto originale.
    c.blob([(17, 24), (17, 14), (22, 8), (30, 6), (38, 8), (43, 15), (43, 24), (40, 31), (33, 35), (24, 34), (18, 30)], B.SKIN, depth=9, lift=0.16)
    neck = flesh_of(al, area([(24, 32), (36, 32), (36, 40), (24, 40)]))
    c.poly([(26, 33), (39, 30), (40, 42), (27, 42)], B.SKIN, depth=5, lift=-0.06)
    face = area([(17, 21), (31, 21), (32, 34), (27, 37), (20, 36), (16, 30)])
    paste(c, al, face)
    paste(c, al, area([(34, 21), (40, 21), (40, 30), (34, 30)]))
    # La frangia dell'alchimista sparisce sotto la pelle; restano ciglia, occhi e bocca.
    scrub(c, area([(17, 20), (34, 20), (34, 31), (31, 34), (18, 34)]), box((17, 22, 31, 27)))
    c.px([(x, y) for x in (31, 32, 33) for y in range(24, 31)], B.SKIN[3])
    c.px([(17, y) for y in range(24, 31)], INK)
    c.px([(34, 30), (33, 31), (32, 32), (31, 33), (30, 34)], INK)  # mascella
    c.px([(31, 32), (30, 33), (32, 31)], B.SKIN[2])
    c.px([(x, 21) for x in (19, 20, 26, 27, 28, 29)] + [(25, 22), (21, 22)], (70, 36, 30))  # sopracciglia
    c.px([(x, 9 + (x % 2)) for x in range(24, 38, 2)] + [(x, 12 + x % 3) for x in range(30, 42, 3)], B.SKIN[3])  # rasatura
    c.oval(24.5, 12, 1.2, 1.2, B.SAFFRON, line=None, lift=-.3)
    c.px([(24, 15)], (150, 60, 24))
    # Fascia rossa, nodo e capi al vento.
    c.stroke([(44, 19), (50, 17), (55, 20), (62, 17)], [3.4, 4.4, 4.0, 1.6], B.BLUE, depth=2.4, folds=(0.3, 7, .12), lift=.04)
    c.stroke([(44, 20), (49, 24), (53, 29), (59, 31)], [3.0, 4.2, 3.6, 1.4], B.BLUE, depth=2.4)
    c.stroke([(16.5, 18.6), (23, 16.4), (32, 15.8), (43.5, 18.8)], 4.2, B.BLUE, depth=2.2, lift=.06)
    c.oval(44, 19.5, 2.5, 2.7, B.BLUE)
    c.stroke([(19, 17.6), (24, 16.2)], 1.0, [B.GOLD[3]] * 2, line=None, cut=.35)
    # Rosario di grani grossi.
    beads = [(16, 43), (18, 47.5), (22, 51.5), (27, 54.5), (33, 56), (39, 54.5), (43.5, 51), (46, 46.5)]
    for i, (x, y) in enumerate(beads):
        c.oval(x, y, 2.9, 2.9, B.WOOD, lift=.10)
    c.oval(30.5, 58.5, 3.9, 3.9, B.RED)
    # Pugno alzato, fasciato.
    arm_wraps(c, [(11, 48), (9, 57), (6, 68)], [8.5, 11, 13])
    hand = box((9, 45, 18, 58))
    paste(c, ar, flesh_of(ar, hand) | (box((9, 46, 18, 55)) & (lum(np.asarray(ar.convert("RGB"), int)) < 30)), -2, -9)
    c.stroke([(6, 45.5), (16, 45.5)], 3.2, B.RED, depth=1.8)
    return c, None


# ------------------------------------------------------------------ negromante


def big_skull(c, cx, cy, k=1.0, ramp=B.BONE, eye=SPECTRE, horns=True):
    if horns:
        for d in (-1, 1):
            c.stroke([(cx + d * 5 * k, cy - 4 * k), (cx + d * 9.5 * k, cy - 6 * k), (cx + d * 10.5 * k, cy - 11 * k), (cx + d * 7 * k, cy - 13.5 * k)], [4.2 * k, 3.6 * k, 2.6 * k, 1.0], hx("1c1418", "3a2c30", "5c484a", "84706c", "b49c90", "dcccbc"), depth=2)
    c.blob([(cx - 7.6 * k, cy - 1 * k), (cx - 6 * k, cy - 6.5 * k), (cx, cy - 8.6 * k), (cx + 6 * k, cy - 6.5 * k), (cx + 7.6 * k, cy - 1 * k), (cx + 6 * k, cy + 3.5 * k),
            (cx + 4 * k, cy + 8 * k), (cx, cy + 8.8 * k), (cx - 4 * k, cy + 8 * k), (cx - 6 * k, cy + 3.5 * k)], ramp, depth=6 * k, lift=.06)
    for d in (-1, 1):
        c.oval(cx + d * 3.3 * k, cy - .2 * k, 2.3 * k, 2.6 * k, [(16, 12, 20)] * 2, line=None)
        x, y = int(cx + d * 3.3 * k), int(cy)
        c.px([(x, y - 1), (x, y), (x - 1, y)], eye[3])
        c.px([(x, y)], eye[4])
    c.poly([(cx, cy + 1.6 * k), (cx + 1.5 * k, cy + 4.4 * k), (cx - 1.5 * k, cy + 4.4 * k)], [(30, 20, 26)] * 2, line=None, cut=.4)
    for i in range(-3, 4):
        x = int(cx + i * 1.15 * k)
        if i % 2:
            c.px([(x, int(cy + 6 * k)), (x, int(cy + 7 * k))], (44, 30, 34))


def flame(c, x, y, h, w, ramp, clip=None):
    c.blob([(x, y + h * .35), (x - w * .55, y), (x - w * .25, y - h * .35), (x - w * .1, y - h * .8), (x + w * .28, y - h * .38), (x + w * .5, y)], ramp[1:4], depth=2, clip=clip, line=None)
    c.blob([(x, y + h * .28), (x - w * .28, y + h * .02), (x, y - h * .4), (x + w * .25, y + h * .02)], ramp[3:5], depth=1.5, clip=clip, line=None)


def necromancer():
    im = src("geomancer")
    c = Canvas(N, im, free=background(im))
    a = c.a
    h, s, v = planes(a)
    fig = c.m > 0
    staff = box((40, 0, 62, 47)) | area([(40, 36), (52, 36), (52, 64), (44, 64)])
    skin = ((h < .078) & (s > .14) & (s < .66) & (v > .68)) & (box((10, 17, 29, 43)) | box((41, 47, 52, 64)))
    skin |= (h < .047) & (s > .3) & (v > .4) & (box((10, 17, 29, 43)) | box((41, 47, 52, 64)))
    brown = fig & ((h < .12) | (h > .94)) & (v < .66) & (s > .2) & (v > .08) & ~skin
    hair = brown & area([(8, 12), (22, 12), (36, 30), (37, 43), (22, 43), (8, 36)])
    gold = fig & (h > .065) & (h < .13) & (s > .36) & (v > .5) & ~skin
    green = fig & (h > .18) & (h < .46) & (s > .25)
    tint(c, hair, B.WHITE)
    tint(c, brown & ~hair & ~staff, B.PURPLE[:5])
    tint(c, brown & staff, hx("0e0a16", "20182c", "383048", "544a64", "786c88", "a89cb4"))
    tint(c, gold & ~staff, SPECTRE[:5])
    tint(c, gold & staff, hx("383048", "544a64", "786c88"))
    tint(c, green, SPECTRE)
    tint(c, skin, hx("4c5058", "80888c", "acb8ac", "d0d8c8", "e4ecdc", "f8fcf0"), 60, 234)
    c.skin = skin
    # Occhiaie.
    for x, y in ((13, 28), (14, 28), (20, 28), (21, 28), (22, 28)):
        a[y, x] = (150, 146, 170)
    # Via la gemma e le foglie: al loro posto un teschio cornuto fra i rami.
    gone = (box((49, 8, 59, 23)) | box((42, 0, 64, 9)) | box((43, 23, 48, 29)) | box((54, 28, 62, 35))) & ((h > .18) & (h < .46) | (lum(np.asarray(im.convert("RGB"), int)) < 18))
    for y, x in zip(*np.nonzero(gone)):
        a[y, x] = (20, 38, 74)
        c.m[y, x] = 0
    c.back = c.m == 0
    for x, y, hh, w in ((52, 3, 9, 7), (44, 10, 7, 5), (61, 9, 7, 5)):
        flame(c, x, y, hh, w, SPECTRE, clip=c.m == 0)
    c.front = c.k
    big_skull(c, 52.5, 17.5, 1.0)
    for x, y in ((41, 30), (58, 34), (60, 26), (46, 34), (61, 42)):
        c.spark(x, y, SPECTRE[4], 1, SPECTRE[2])
    # Spallaccio di vertebre.
    for x, y, r in ((3, 43, 3.6), (9.5, 42.5, 3.4), (2, 50, 3.2), (7.5, 49.5, 3.0)):
        c.oval(x, y, r, r * .85, B.BONE, lift=.04)
    return c, None


# ------------------------------------------------------------------ cronomante


def clock(c, cx, cy, r, ramp=BRONZE, face=B.BONE, hands=((-1.35, .72), (0.35, .5)), **k):
    c.oval(cx, cy, r, r, ramp, **k)
    d = r - 2.1
    c.oval(cx, cy, d, d, face, line="soft", lift=.14)
    for i in range(12):
        t = math.radians(i * 30)
        x, y = cx + (d - 1.2) * math.cos(t), cy + (d - 1.2) * math.sin(t)
        c.px([(int(x), int(y))], (40, 28, 52) if i % 3 == 0 else (150, 120, 96))
    for t, ln in hands:
        n = int(d * ln * 2)
        c.px([(int(cx + math.cos(t) * j / 2), int(cy + math.sin(t) * j / 2)) for j in range(n + 1)], (30, 20, 40) if ln > .6 else (150, 34, 48))
    c.px([(int(cx), int(cy))], ramp[4])


def gear_m(c, cx, cy, r, teeth, depth=2.6, hole=.45, turn=0.0):
    pts = []
    for i in range(teeth):
        a0 = turn + i * 2 * math.pi / teeth
        st = 2 * math.pi / teeth
        for t, rr in ((0.0, r), (.12, r + depth), (.42, r + depth), (.54, r)):
            pts.append((cx + rr * math.cos(a0 + st * t), cy + rr * math.sin(a0 + st * t)))
    return c.poly_m(pts) & ~c.oval_m(cx, cy, r * hole)


def chronomancer():
    im = src("summoner")
    bg = background(im)
    c = Canvas(N, im, free=bg)
    a = c.a
    h, s, v = planes(a)
    orb = box((0, 5, 20, 27)) | box((0, 26, 7, 38)) | box((14, 8, 19, 33))
    for y, x in zip(*np.nonzero(orb)):  # via il globo: resta il manico
        a[y, x] = (20, 38, 74)
        c.m[y, x] = 0
    pend = box((56, 7, 62, 32))
    for y, x in zip(*np.nonzero(pend & (h < .2) | pend & bg | box((56, 17, 62, 25)))):
        a[y, x] = (20, 38, 74)
        c.m[y, x] = 0
    hair = area(FACE["chronomancer"]["hair"][1]) & (h > .5) & (h < .7) & (s > .5) & (v > .16) & ~box((25, 24, 38, 29))
    tint(c, hair, B.WHITE)
    iris = box((25, 25, 38, 29)) & (s > .42) & (h > .5) & (h < .75) & (v > .25)
    for y, x in zip(*np.nonzero(iris)):
        a[y, x] = (240, 176, 40) if iris[y - 1, x] else (150, 92, 20)
    # Quadrante ciclopico alle spalle: due cerchi sottili, tacche e ingranaggi sospesi.
    free = c.m == 0
    c.back = c.m == 0
    cx, cy = 37, 27
    for r, col in ((29.5, (150, 112, 64)), (24.5, (96, 78, 76))):
        for i in range(1440):
            t = math.radians(i / 4)
            x, y = round(cx + r * math.cos(t)), round(cy + r * math.sin(t))
            if 0 <= x < N and 0 <= y < N and free[y, x]:
                a[y, x] = col
    for i in range(24):
        t = math.radians(i * 15 + 4)
        r0 = 25.6 if i % 2 else 26.4
        c.stroke([(cx + r0 * math.cos(t), cy + r0 * math.sin(t)), (cx + 28.4 * math.cos(t), cy + 28.4 * math.sin(t))], 1.1, [(226, 184, 104) if i % 2 == 0 else (150, 112, 64)] * 2, smooth=False, line=None, clip=free, cut=.4)
    dim = hx("241c34", "4c3840", "80603c", "b08848", "d8b468", "f8e4ac")
    for x, y, r, n, t in ((59, 33, 4.6, 8, .2), (61, 5, 3.6, 7, .5), (20, 6, 2.6, 6, .1)):
        c.part(gear_m(c, x, y, r, n, 1.9, .42, t), dim, depth=1.8, clip=free)
    c.px([(30, 33), (31, 33), (32, 33)], (206, 120, 100))
    c.front = c.k
    # In cima al bastone, l'orologio coronato.
    c.stroke([(10.5, 27), (11, 40)], 3.0, BRONZE, depth=1.8)
    c.poly([(8, 4.5), (10.5, 1), (13, 4.5), (12, 8), (9, 8)], BRONZE, depth=2)
    clock(c, 10.5, 16.5, 9.6)
    c.oval(10.8, 29, 3.0, 2.2, BRONZE)
    # Granelli di sabbia sospesi.
    for x, y in ((3, 33), (18, 34), (4, 41), (19, 6), (2, 4), (61, 40), (17, 40)):
        c.spark(x, y, (255, 236, 160), 0)
    # Ingranaggio come fermaglio.
    c.part(gear_m(c, 28.5, 48.5, 3.6, 8, 1.5, .0), BRONZE, depth=2)
    c.oval(28.5, 48.5, 1.8, 1.8, B.ICE, line="soft")
    return c, None


# ------------------------------------------------------------------ danzalame


def saber(c, pts, w, grip, ramp=B.STEEL, edge=None):
    c.stroke(pts, w, ramp, depth=2.0, lift=.05, gain=1.3)
    if edge:
        c.stroke(pts, [q * .30 for q in w], edge, line=None, depth=1, cut=.45)
    (x, y), (x2, y2) = pts[0], grip
    c.stroke([(x, y), (x2, y2)], 3.0, B.LEATHER, depth=1.5)
    dx, dy = x2 - x, y2 - y
    ln = math.hypot(dx, dy)
    px, py = -dy / ln, dx / ln
    c.stroke([(x + px * 4.6, y + py * 4.6 - 1), (x, y), (x - px * 4.6, y - py * 4.6 - 1)], [2.0, 3.0, 2.0], B.GOLD, depth=1.6)
    c.oval(x2, y2, 1.9, 1.9, B.GOLD)


def bladedancer():
    su, ar = src("summoner"), src("arcanist")
    c = Canvas(N)
    H = hx("2c0614", "5c0c20", "98182c", "cc3034", "ec6448", "ffa87c")
    # Lama dietro la spalla e nastri.
    saber(c, [(50, 40), (56, 28), (57, 15), (51, 3)], [4.4, 6.2, 5.6, 1.0], (46, 47), edge=B.ROSE)
    for pts, w in (([(1, 28), (8, 34), (16, 33), (22, 40)], [1.4, 4, 4, 3]), ([(63, 47), (57, 42), (50, 46), (44, 44)], [1.4, 4, 4, 3])):
        c.stroke(pts, w, B.ROSE, depth=2.4, folds=(.6, 8, .16))
    # Chioma lunga raccolta, dietro.
    back = [c.stroke_m([(40, 12), (49, 17), (52, 29), (48, 41), (53, 52)], [8, 10, 9, 7, 1.5]), c.stroke_m([(38, 14), (45, 22), (45, 34), (41, 46)], [8, 9, 8, 2]),
            c.stroke_m([(42, 11), (52, 12), (58, 22), (57, 34), (61, 42)], [6, 7, 6, 4, 1])]
    hair = c.outline(back, H)
    for i, m in enumerate(back):
        c.part(m, H, depth=3.4, line=tuple(H[0]), clip=hair, folds=(.2, 4.6, .14), lift=-.04 + .05 * i)
    # Busto: spalle nude, corpetto blu, collare d'oro.
    c.blob([(8, 66), (9, 56), (15, 48), (26, 43), (38, 43), (50, 48), (56, 57), (57, 66)], B.SKIN, depth=7, lift=.13)
    c.blob([(15, 66), (17, 57), (23, 53), (31, 57), (40, 52), (47, 57), (49, 66)], B.BLUE, depth=6, folds=(1.2, 6, .13), gain=1.2)
    c.stroke([(17, 57), (23, 53.4), (31, 57), (40, 52.4), (47, 57)], 1.7, B.GOLD, depth=1.2)
    c.poly([(28, 34), (38, 34), (39, 45), (27, 45)], B.SKIN, depth=5, lift=-.02)
    c.stroke([(24, 43.5), (29, 46.5), (36, 46.5), (42, 43)], [2.4, 3.6, 3.6, 2.4], B.GOLD, depth=2)
    for x, y in ((26, 48.5), (30, 50.5), (35, 50.5), (39.5, 48.5)):
        c.oval(x, y, 1.3, 1.6, B.GOLD, line="soft")
    c.oval(32.6, 50.8, 2.2, 2.5, B.ROSE)
    # Volto e ciocche.
    c.blob([(25, 27), (25, 18), (31, 14), (38, 16), (41, 23), (40, 32), (36, 37), (32, 39), (28, 37), (25, 32)], B.SKIN, depth=9, lift=.18)
    face = area([(25, 22), (38.5, 22), (39, 34), (35, 38), (30, 38), (25, 33)])
    paste(c, su, face)
    a = c.a
    h, s, v = planes(a)
    scrub(c, face, box((25, 24, 38, 29)))
    c.a[box((25, 24, 38, 25)) & (planes(c.a)[2] < .9) & (h > .4)] = INK
    c.px([(38, y) for y in range(24, 32)], B.SKIN[3])
    c.px([(25, 32), (26, 33), (27, 34), (28, 35), (29, 36), (30, 37), (31, 38), (32, 38), (33, 38), (34, 37), (35, 36), (36, 35), (37, 34)], INK)
    c.px([(34, 36), (35, 35), (36, 34), (33, 37)], B.SKIN[2])
    h, s, v = planes(a)
    iris = box((25, 25, 38, 29)) & (s > .42) & (h > .5) & (h < .75) & (v > .25)
    for y, x in zip(*np.nonzero(iris)):
        a[y, x] = (52, 190, 160) if iris[y - 1, x] else (18, 104, 96)
    c.px([(30, 34), (31, 34), (32, 34)], (206, 70, 78))
    c.px([(24, y) for y in range(25, 32)], INK)
    front = [c.stroke_m([(35, 9), (28, 13), (24, 20), (24, 28)], [6, 7, 4.6, 1.2]), c.stroke_m([(35, 10), (31, 15), (29, 21)], [6, 5.4, 1.4]),
             c.stroke_m([(37, 10), (36, 16), (35, 22)], [6, 5, 1.2]), c.stroke_m([(37, 9), (42, 15), (43, 25), (41, 35)], [7, 7, 5, 1.2]), c.stroke_m([(25, 18), (22, 26), (23, 35)], [2.4, 3.4, .8])]
    f = c.outline(front, H)
    for i, m in enumerate(front):
        c.part(m, H, depth=2.8, line=tuple(H[1]), clip=f, lift=.07 - .02 * i)
    hair |= f
    c.stroke([(24, 17.5), (30, 14.6), (37, 14.6), (43.5, 18)], 2.3, B.GOLD, depth=1.4)
    c.poly([(31, 12), (33.4, 15.6), (31, 19.4), (28.6, 15.6)], B.ROSE, depth=1.8)
    c.art(38, 32, [".kkkk.", "kyggdk", "kg..gk", "kg..dk", "kdggdk", ".kkkk."], {"k": INK, "y": B.GOLD[5], "g": B.GOLD[3], "d": B.GOLD[2]})
    # Prima lama, in pugno.
    saber(c, [(13.5, 45), (17, 32), (15, 17), (6, 3)], [4.6, 6.6, 6.4, 1.0], (12, 58), edge=B.ROSE)
    c.stroke([(10, 55), (6, 60), (4, 68)], [7, 8.5, 9], B.SKIN, depth=4, lift=.12)
    hand = box((9, 45, 18, 58))
    paste(c, ar, flesh_of(ar, hand) | (box((9, 46, 18, 55)) & (lum(np.asarray(ar.convert("RGB"), int)) < 30)), -1, 1)
    c.stroke([(3, 60.5), (11, 61.5)], 3, B.GOLD, depth=1.6)
    free = c.m == 0
    for x, y, t in ((3, 14, .3), (22, 6, 1.2), (61, 8, 2.2), (4, 46, .8), (21, 44, 0), (62, 58, 1)):
        c.part(c.poly_m([(x - 1.8 * math.cos(t), y - 1.8 * math.sin(t)), (x + .9 * math.sin(t), y - .9 * math.cos(t)), (x + 1.8 * math.cos(t), y + 1.8 * math.sin(t)), (x - .9 * math.sin(t), y + .9 * math.cos(t))]), B.ROSE[2:], depth=1, line=None, clip=free, cut=.3)
    return c, (hair, H)


# ------------------------------------------------------------------ berserker


def berserker():
    ru, ge = src("runeblade"), src("geomancer")
    c = Canvas(N)
    F = hx("16100e", "30221c", "523c2e", "7c5e44", "a88864", "d4b890")
    FL = hx("241a16", "48362a", "765a42", "a4845e", "ccb088", "f0dcb8")
    BE = hx("28100a", "54200e", "863414", "b8521c", "e08030", "fcb868")
    # Mantello di pelo dietro.
    def tuft(cx, cy, ang, ln, w, ramp, **k):
        dx, dy = math.cos(ang), math.sin(ang)
        return c.stroke_m([(cx, cy), (cx + dx * ln * .55 + dy * 1.1, cy + dy * ln * .55 - dx * 1.1), (cx + dx * ln, cy + dy * ln)], [w, w * .8, .7])
    # Torso nudo, cinghia, fascia blu.
    c.blob([(4, 66), (5, 55), (12, 47), (24, 42), (40, 42), (52, 46), (59, 55), (61, 66)], B.SKIN, depth=9, lift=.10)
    c.stroke([(31, 48), (30, 64)], 1.0, [B.SKIN[2]] * 2, line=None, cut=.4)
    c.stroke([(17, 58), (23, 61), (29, 60)], 1.1, [B.SKIN[2]] * 2, line=None, cut=.4)
    c.stroke([(33, 60), (40, 61), (46, 58)], 1.1, [B.SKIN[2]] * 2, line=None, cut=.4)
    for x in (37, 40, 43):  # cicatrici
        c.stroke([(x, 50), (x - 3, 57)], 1.0, [(206, 92, 78)] * 2, line=None, cut=.35)
    c.poly([(14, 45), (22, 42), (47, 66), (34, 66)], B.BLUE, depth=4, folds=(-.8, 5, .14), gain=1.2)
    c.stroke([(14.5, 45.5), (34.5, 66)], 1.6, B.GOLD, depth=1.2, smooth=False)
    # Volto del guerriero.
    c.blob([(24, 22), (26, 15), (33, 13), (40, 16), (42, 24), (40, 32), (35, 36), (28, 35), (24, 30)], B.SKIN, depth=8, lift=.15)
    c.poly([(29, 34), (40, 31), (42, 45), (29, 45)], B.SKIN, depth=5, lift=-.05)
    face = area([(24, 18.5), (36.5, 18.5), (37, 31), (33, 35), (28, 34), (24, 28)])
    paste(c, ru, face)
    a = c.a
    h, s, v = planes(a)
    dark = face & ((h > .5) & (h < .75) & (v < .62) | (v < .2)) & ~box((24, 20, 37, 24))
    for y, x in zip(*np.nonzero(dark)):
        a[y, x] = B.SKIN[4]
    iris = box((24, 20, 36, 26)) & (s > .42) & (h > .5) & (h < .75) & (v > .3)
    for y, x in zip(*np.nonzero(iris)):
        a[y, x] = (252, 196, 48)
    for pts in ([(25, 25), (26, 26), (26, 27), (27, 28)], [(32, 25), (32, 26), (33, 27), (33, 28), (34, 29)], [(35, 25), (35, 26), (36, 27)]):  # pittura di guerra
        c.px(pts, (196, 34, 44))
    # Barba a ciocche.
    be = [c.stroke_m([(24.5 + i * 2.6, 29 - abs(i - 2.5) * .7), (24.6 + i * 2.6, 35), (28.4 + (i - 2.5) * 1.5, 44 - abs(i - 2.2) * 2.6)], [3.0, 4.0, .8]) for i in (0, 5, 1, 4, 2, 3)]
    be += [c.stroke_m([(29.6, 29.4), (26.5, 30.2), (24.6, 32.6)], [2.4, 2.2, .8]), c.stroke_m([(30, 29.4), (34, 30), (36.6, 32.4)], [2.4, 2.4, .8])]
    b = c.outline(be, BE)
    for i, m in enumerate(be):
        c.part(m, BE, depth=2.4, line=tuple(BE[1]), clip=b, lift=.03)
    c.px([(28, 32), (29, 32), (30, 32)], (96, 26, 26))
    # Criniera del lupo attorno al viso.
    mane = [tuft(42 + (i % 2) * 2.2, 12 + i * 3.3, .75 + i * .05, 11 + (i * 5) % 4, 6, F) for i in range(9)]
    mane += [tuft(22.5 - (i % 2) * 1.0, 19 + i * 4.2, 2.35 - i * .05, 8 + (i * 3) % 4, 5.6, F) for i in range(5)]
    mane += [tuft(10 + i * 5.2, 44 - (3 - abs(i - 4)) * .5, 1.35 + (i - 4) * -.07, 9 + (i * 7) % 4, 6.4, F) for i in (0, 1, 6, 7, 8)]
    m0 = c.outline(mane, F)
    for i, m in enumerate(mane):
        c.part(m, F, depth=2.8, line=tuple(F[1]), clip=m0, lift=.02 + .05 * (i % 2))
    # Testa del lupo a elmo: orecchie, muso in avanti, zanne.
    for pts in ([(38, 11), (43, -3), (49, 10)], [(27, 9), (29, -3), (37, 7)]):
        c.poly(pts, F, depth=3)
        x = sum(p[0] for p in pts) / 3
        c.poly([(x - 1, 8), (pts[1][0] + .3, 2.4), (x + 1.4, 8)], hx("5c2c30", "8c4c48", "b87468"), depth=1.5, line=None)
    c.blob([(12, 14), (16, 10), (24, 7), (31, 3.5), (40, 4), (47, 10), (49, 19), (44, 21), (37, 17.5), (28, 17), (20, 19), (13, 19)], FL, depth=7, folds=(.35, 5, .11), gain=1.15)
    c.blob([(11, 13), (15, 11.6), (17, 13.6), (15, 16), (11.6, 16)], hx("0c0a10", "1c1820", "3c3844"), depth=2)
    c.stroke([(13, 18.6), (21, 18.2), (28, 16.8)], 1.0, [(48, 20, 24)] * 2, line=None, cut=.35)
    for x, ln in ((15, 5), (19.4, 3.4), (23.5, 4.2), (27.5, 3)):
        c.poly([(x - 1.5, 18), (x + 1.5, 18), (x, 18 + ln)], B.BONE[3:], depth=1.4)
    c.poly([(26, 8.6), (32, 8), (31, 11.4), (27, 11.6)], [(12, 8, 12)] * 2, depth=1, line=None)
    c.px([(28, 9), (29, 9), (30, 9), (29, 10)], (255, 92, 40)); c.px([(29, 9)], (255, 220, 120))
    c.stroke([(24, 8.2), (28, 6.6), (33, 6)], 1.2, F[:3], line=None, depth=1)
    # Ascia a due lame.
    c.stroke([(56, 1), (52, 34), (48, 68)], 3.4, B.WOOD, depth=1.8)
    for d, k in ((-1, 0.0), (1, -.10)):
        c.blob([(54.6 + d * 1, 9), (54 + d * 6, 5), (54 + d * 9.5, 5.5), (54 + d * 11, 15), (53 + d * 9, 25), (53 + d * 5.4, 24.5), (52.8 + d * 1, 19)], B.STEEL, depth=5, lift=k + .02, gain=1.25)
        c.stroke([(54 + d * 9.3, 6.4), (54 + d * 10.3, 15), (53 + d * 8.6, 24)], 1.3, B.STEEL[4:], line=None, clip=c.m == c.k)
    c.stroke([(55, 8), (53.6, 20.5)], 4.4, IRON2, depth=2)
    c.oval(54.3, 14.2, 1.8, 1.8, B.RED)
    for y in (30, 34):
        c.stroke([(50.6 - (y - 30) * .1, y), (54.4 - (y - 30) * .1, y + .6)], 2, B.LEATHER, depth=1.2)
    c.stroke([(50, 55), (56, 60), (62, 68)], [8, 10, 12], B.SKIN, depth=5, lift=.10)
    hand = box((41, 46, 52, 62))
    paste(c, ge, flesh_of(ge, hand) | (box((42, 47, 50, 57)) & (lum(np.asarray(ge.convert("RGB"), int)) < 26)), 5, -2)
    c.stroke([(48, 57.5), (57, 56)], 3.4, B.LEATHER, depth=1.8)
    return c, (b, BE)


IRON2 = B.IRON


# ------------------------------------------------------------------ artificiere


def wrench(c, x0, y0, x1, y1, w=4.2, ramp=B.STEEL):
    """Chiave inglese dal manico (x0, y0) alla testa (x1, y1)."""
    a = math.atan2(y1 - y0, x1 - x0)
    dx, dy = math.cos(a), math.sin(a)
    px, py = -dy, dx
    P = lambda t, o: (x1 + dx * t + px * o, y1 + dy * t + py * o)  # noqa: E731
    shaft = c.stroke_m([(x0, y0), (x1, y1)], w, False)
    head = c.poly_m([P(-4, -2.4), P(0, -6.4), P(6, -7), P(10, -4.6), P(9.4, -2), P(4.6, -2.4), P(3.4, 0), P(4.6, 2.4), P(9.4, 2.6), P(9.2, 5.4), P(5.4, 7.4), P(0, 6.6), P(-4, 2.4)])
    c.part(shaft | head, ramp, depth=2.6, gain=1.25, lift=.03)
    c.stroke([(x0 + dx * 4, y0 + dy * 4), P(-7, 0)], 1.2, [ramp[1]] * 2, line=None, cut=.45)
    c.oval(*P(-.4, 0), 1.8, 1.8, ramp[:4], line="soft")


def engineer():
    im = src("alchemist")
    bg = background(im)
    c = Canvas(N, im, free=bg)
    a = c.a
    h, s, v = planes(a)
    skin = ((h < .078) & (s > .14) & (s < .66) & (v > .68)) & box((15, 15, 41, 39))
    hair = box((10, 0, 49, 35)) & ~bg & ~skin & ((h < .12) | (h > .94)) & (v < .66) & (s > .12) & (lum(a) > 14)
    c.hairs = hair
    tint(c, hair, hx("280a0a", "4e160e", "7c2a16", "a84820", "d07434", "f0ac6c"))
    glass = box((10, 4, 33, 15)) & ~bg & (h > .5) & (h < .72) & (s > .3)
    tint(c, glass, hx("0c3430", "14685c", "24a88c", "64e4b8", "c0fce0", "ffffff"))
    c.px([(26, 29), (27, 30), (28, 29)], (196, 140, 122))  # fuliggine
    free = c.m == 0
    # Caldaia e tubi alle spalle, vapore.
    c.back = c.m == 0
    pipe = BRONZE
    c.part(gear_m(c, 56, 30, 7.5, 10, 2.6, .42, .2), hx("1c1c30", "3c3440", "64504c", "947450", "c0986c", "e4c89c"), depth=2.6, clip=free)
    for x, y, r in ((47, 4, 3.4), (52, 2, 4.2), (57, 5, 3.8), (61, 2, 3.4)):
        c.oval(x, y, r, r * .9, hx("5c6888", "8894b0", "b0bad0", "d4dcea", "f0f4fa"), clip=free, line=None)
    c.part(c.stroke_m([(55, 44), (55, 20), (52, 13), (52, 8)], 5.6), pipe, depth=2.8, clip=free)
    for y in (17, 34):
        c.part(c.stroke_m([(51, y), (59, y)], 2.8, False), pipe, depth=1.6, clip=free, lift=.08)
    c.part(c.stroke_m([(48.5, 8), (55.5, 8)], 2.8, False), pipe, depth=1.6, clip=free, lift=.1)
    c.front = c.k
    # Spallaccio meccanico.
    c.blob([(43, 50), (45, 42), (52, 39), (60, 43), (63, 52), (62, 57), (52, 55), (44, 56)], pipe, depth=7, gain=1.15)
    c.stroke([(44, 53), (53, 51.6), (62.4, 54.4)], 2.2, pipe, depth=1.3, lift=.10)
    for x, y in ((47, 45), (52, 42.4), (58, 45.4)):
        c.oval(x + .5, y + .5, 1.3, 1.3, pipe, line="soft", lift=.2)
    c.part(gear_m(c, 53.4, 47.6, 2.5, 7, 1.3, 0), B.STEEL, depth=1.4)
    c.px([(53, 47)], (40, 40, 60))
    # Chiave inglese impugnata col guanto.
    wrench(c, 8, 68, 8, 26, 4.6)
    G = B.LEATHER
    c.stroke([(9, 58), (6, 63), (3, 68)], [9, 11, 12], G, depth=4)
    ar = src("arcanist")
    hand = box((9, 45, 18, 58))
    ink = box((9, 46, 18, 55)) & (lum(np.asarray(ar.convert("RGB"), int)) < 30)
    before = c.k
    paste(c, ar, flesh_of(ar, hand) | ink, -4, 0)
    glove = (c.m == before) & (lum(c.a) > 30)
    tint(c, glove, G[1:], 60, 236)
    c.stroke([(2, 59.4), (13, 58.4)], 3.2, BRONZE, depth=1.6)
    # Attrezzi al posto delle fiale.
    for x, r in ((31, B.STEEL), (37.5, B.RED), (43.5, BRONZE)):
        c.poly([(x - 1.6, 46), (x + 1.6, 46), (x + 1.4, 55), (x - 1.4, 55)], r, depth=1.6)
    c.oval(31, 46, 2.6, 2.4, B.STEEL)
    c.px([(30, 45), (31, 44), (31, 45)], (36, 36, 54))
    c.poly([(36, 44), (39, 44), (38.4, 47), (36.6, 47)], B.STEEL, depth=1.2, line="soft")
    c.poly([(27.4, 54), (47, 53.6), (47, 66), (27.4, 66)], G, depth=2.6)
    for x in (34, 40.5):
        c.stroke([(x, 55), (x, 66)], 1.0, [G[0]] * 2, line=None, cut=.4)
    c.stroke([(28, 55.6), (46.6, 55.2)], 1.4, B.GOLD, line=None, depth=1)
    return c, None


# ------------------------------------------------------------------ tempestario


def bolt(c, pts, w, clip=None, ramp=B.BOLT, halo=True):
    if halo:
        c.part(c.stroke_m(pts, [q + 2.2 for q in w], False), [(70, 84, 150)] * 2, line=None, clip=clip, depth=1)
    c.part(c.stroke_m(pts, w, False), ramp[3:5], line=None, clip=clip, depth=1)
    c.part(c.stroke_m(pts, [q * .45 for q in w], False), [ramp[5]] * 2, line=None, clip=clip, depth=1, cut=.4)


def stormcaller():
    im = src("arcanist")
    bg = background(im)
    c = Canvas(N, im, free=bg)
    a = c.a
    # Via cappello e gemma: resta il volto, il corpo, il bastone.
    keep = area([(21, 24), (34, 24), (34.6, 33), (31, 37.5), (26, 38), (21, 33)]) | area([(28, 33), (39, 32), (39, 44), (28, 46)]) | area([(0, 46), (18, 46), (20, 36), (28, 40), (36, 41), (48, 36.6), (58, 48), (64, 64), (0, 64)]) | area([(8.4, 33), (15, 33), (16, 48), (9, 48)])
    out = ~keep | bg
    a[out] = (20, 38, 74)
    c.m[out] = 0
    c.m[~out] = 1
    free = c.m == 0
    c.back = c.m == 0
    # Nembi, con la pancia chiara di lampo.
    N1 = hx("1c2240", "2a3052", "3c4468", "545e84", "7480a4", "a0accc")
    for x, y, r in ((2, 2, 9), (14, -1, 8), (26, 1, 7.5), (38, -1, 9), (50, 1, 9.5), (62, 3, 9), (57, 9, 6), (6, 9, 5), (45, 8, 5)):
        c.oval(x, y, r, r * .82, N1, clip=free, line=None, lift=-.10)
    bolt(c, [(57, 11), (53, 19), (58, 21), (52, 31), (55, 33), (50, 41)], [2.4, 2.2, 2.2, 1.8, 1.4, .8], clip=free)
    bolt(c, [(58, 21), (62, 27), (61, 32)], [1.4, 1.2, .6], clip=free, halo=False)
    c.front = c.k
    # Bastone: forcella d'acciaio con il fulmine prigioniero.
    c.stroke([(12, 34), (11.6, 30)], 4.2, B.GOLD, depth=1.8)
    for d in (-1, 1):
        c.stroke([(11.5, 30), (11.5 + d * 6, 26), (11.5 + d * 7, 17), (11.5 + d * 4.4, 9)], [4.2, 3.8, 3.2, 1.0], B.STEEL, depth=2, gain=1.2)
    c.oval(11.5, 19.5, 4.9, 4.9, hx("2c3c9c", "4870dc", "78b0fc", "c0e8ff", "ffffff"))
    bolt(c, [(12.6, 12), (9.8, 18), (13.6, 19.6), (10.4, 27)], [2.0, 2.0, 2.0, .8], halo=False)
    for p in ((3, 21), (20, 14), (3, 12), (21, 25), (12, 5)):
        c.spark(*p, (252, 236, 120), 1, (150, 130, 80))
    # Capelli bianchi ritti, carichi d'elettricità.
    H = hx("2a3054", "545c88", "8c98c0", "bcc8e4", "e4ecfa", "ffffff")
    c.blob([(20, 28), (20, 19), (27, 14), (36, 14), (43, 20), (43, 30), (39, 37), (35, 36), (34, 26), (22, 25)], H, depth=6)
    locks = [([(38, 28), (46, 27), (53, 31)], [8, 5.6, .8]), ([(39, 24), (48, 20), (56, 21)], [9, 6, .8]), ([(37, 20), (45, 13), (54, 10)], [9, 6.4, .8]), ([(33, 18), (38, 9), (45, 3)], [9, 6.4, .8]),
             ([(29, 18), (30, 9), (34, 1)], [8.4, 6, .8]), ([(25, 19), (22, 11), (23, 4)], [7, 5, .8]), ([(38, 31), (43, 35), (48, 37)], [6, 4, .8]),
             ([(24, 18), (19.5, 21), (18.6, 30)], [6, 4.4, .8]), ([(28, 17), (24, 22), (23.4, 28)], [6, 4.4, .8]), ([(32, 17), (30, 22), (29.6, 26.4)], [6, 4.6, .8]), ([(36, 18), (36, 25), (36, 34)], [6, 4.2, .8])]
    hs = [c.stroke_m(p, w) for p, w in locks]
    hair = c.outline(hs, H, clip=~area([(21.5, 26.4), (34, 26.4), (34, 34), (30, 38), (24, 37), (21.5, 32)]))
    for i, m in enumerate(hs):
        c.part(m, H, depth=3, line=tuple(H[1]), clip=hair, lift=.03 + (.05 if i > 6 else 0))
    eyes = box((21, 25, 33, 30))
    h, s, v = planes(c.a)
    iris = eyes & (s > .42) & (h > .5) & (h < .75) & (v > .25)
    for y, x in zip(*np.nonzero(iris)):
        c.a[y, x] = (250, 214, 60) if iris[y - 1, x] else (164, 110, 20)
    # Oro -> ottone chiaro, fermaglio a saetta.
    c.poly([(28.6, 45), (25.6, 50), (28, 50), (26, 55), (31, 48.6), (28.6, 48.6), (30.6, 45)], B.BOLT[2:], depth=1.4)
    return c, (hair | area([(20, 28), (20, 19), (27, 14), (36, 14), (43, 20), (43, 30), (39, 37), (35, 36), (34, 26), (22, 25)]), H)


# ------------------------------------------------------------------ oracolo


def oracle():
    im = src("mender")
    bg = background(im)
    c = Canvas(N, im, free=bg)
    a = c.a
    h, s, v = planes(a)
    fig = c.m > 0
    head = area([(9, 15), (15, 12), (21, 13), (28, 19), (34, 29), (35, 37), (30, 42), (24, 38), (19, 41), (15, 41), (9, 33)])
    pale = fig & (s < .24) & (lum(a) > 30) & ~head & ~box((42, 0, 64, 40))
    tint(c, pale, hx("241c44", "4c4080", "8878b8", "b8a8dc", "dccff2", "f8f4ff"), 20, 246)
    # Via il sole del bastone: al suo posto l'occhio che non dorme.
    gone = box((42, 6, 64, 30))
    keep = area([(30, 6), (42, 14), (43, 40), (30, 40)])
    g = gone & ~keep
    a[g] = (20, 38, 74)
    c.m[g] = 0
    free = c.m == 0
    c.back = c.m == 0
    # Costellazione.
    stars = [(47, 3), (56, 6), (61, 34), (58, 42), (4, 5), (3, 19), (8, 30), (42, 6)]
    for i, j in ((0, 1), (2, 3), (4, 5), (5, 6), (7, 0)):
        (x0, y0), (x1, y1) = stars[i], stars[j]
        n = max(abs(x1 - x0), abs(y1 - y0))
        for k in range(0, n, 2):
            x, y = round(x0 + (x1 - x0) * k / n), round(y0 + (y1 - y0) * k / n)
            if free[y, x]:
                a[y, x] = (92, 104, 160)
    for i, (x, y) in enumerate(stars):
        c.spark(x, y, (255, 250, 220), 1 + (i % 3 == 0), (232, 196, 110))
    c.front = c.k
    gold = B.GOLD
    c.stroke([(50.4, 30), (48.6, 41)], 2.6, gold, depth=1.6)
    for i in range(8):
        t = i * math.pi / 4 + .39
        c.poly([(53 + 8 * math.cos(t - .2), 19 + 8 * math.sin(t - .2)), (53 + 12.4 * math.cos(t), 19 + 12.4 * math.sin(t)), (53 + 8 * math.cos(t + .2), 19 + 8 * math.sin(t + .2))], gold, depth=1.6)
    c.oval(53, 19, 9.4, 9.4, gold)
    c.oval(53, 19, 7.6, 7.6, hx("1c1040", "3c2478", "6440ac", "9468dc", "c8a8fc", "f8f0ff"), line="soft")
    lid = c.poly_m([(46, 19), (49, 15.4), (53, 14), (57, 15.4), (60, 19), (57, 22.6), (53, 24), (49, 22.6)])
    c.part(lid, B.WHITE[3:], depth=3, line=True)
    c.oval(53, 19, 3.2, 3.6, hx("7c3c08", "c47814", "f4b428", "ffe474", "fffbd0"), line=None)
    c.poly([(53, 15.8), (54.1, 19), (53, 22.2), (51.9, 19)], [(14, 8, 24)] * 2, depth=1, line=None, cut=.4)
    c.px([(51, 17)], (255, 255, 255))
    # Benda di seta sugli occhi, con il terzo occhio ricamato, e i capi annodati.
    SI = hx("1c0c3c", "3c1c70", "6436a8", "8c5cd4", "b890f4", "e8d8ff")
    clip = area([(12, 15), (30, 15), (31, 33), (12, 33)]) | area([(29, 20), (36, 24), (36, 40), (29, 40)])
    c.stroke([(14, 23.6), (20, 22.6), (27.6, 23.4)], 5.2, SI, depth=2.4, clip=clip)
    c.stroke([(27.4, 23.6), (31, 28), (31.6, 36), (34, 41)], [3.2, 3.6, 3.4, 1.0], SI, depth=2)
    c.px([(18, 23), (19, 22), (20, 22), (21, 22), (22, 23), (19, 24), (20, 24), (21, 24)], (252, 214, 110))
    c.px([(20, 23)], (255, 255, 255))
    # Mezzaluna sul cappuccio.
    c.part(c.oval_m(25, 9.5, 3.2) & ~c.oval_m(26.6, 8.6, 2.6), gold[2:], depth=1.2, line="soft")
    return c, None


MAKE = {"ascetic": ascetic, "necromancer": necromancer, "chronomancer": chronomancer, "bladedancer": bladedancer,
        "berserker": berserker, "engineer": engineer, "stormcaller": stormcaller, "oracle": oracle}


def human(cls):
    """Ritratto umano della classe e i suoi punti di riferimento."""
    c, hair = MAKE[cls]()
    face = dict(FACE[cls])
    face["bg"] = c.m == 0
    if hasattr(c, "back"):  # nembi, ingranaggi e stelle stanno dietro: le ali li coprono
        face["bg"] = face["bg"] | c.back & (c.m < c.front)
    if hair is not None:  # solo i pixel rimasti dei colori della chioma: diademi e fermagli restano fuori
        locks, ramp = hair
        tones = {tuple(q) for q in ramp}
        face["hair_mask"] = locks & np.array([[tuple(q) in tones for q in row] for row in c.a.tolist()])
    elif hasattr(c, "hairs"):
        face["hair_mask"] = c.hairs & (c.m == 1)
    if "hair_mask" in face:
        face["hair"] = ("mask", None)
    if hasattr(c, "skin"):
        face["skin_mask"] = c.skin & (c.m == 1)
    return c.image(), face
