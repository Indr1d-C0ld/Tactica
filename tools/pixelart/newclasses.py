"""Le otto classi nuove (Asceta, Negromante, Cronomante, Danzalame, Berserker,
Artificiere, Tempestario, Oracolo), ricavate dai personaggi già disegnati.

Ogni classe parte da una esistente (stesso corpo, stesse animazioni, tutti e
cinque i popoli) e cambia mestiere: tinte nuove per stoffe, pelli e metalli,
accessori dietro la figura (quadrante, caldaia, nastri) e un'arma o un simbolo
in mano, appoggiato dove nell'originale c'era la gemma del bastone.
Lavora sulle righe con i colori chiave della squadra, quindi le due squadre
restano riconoscibili. `pixellab_import.py` la usa per comporre `units_people.png`.
"""

from __future__ import annotations

import colorsys
import math

from PIL import Image

CELL = 32
NEW = ("ascetic", "necromancer", "chronomancer", "bladedancer", "berserker", "engineer", "stormcaller", "oracle")
PARENT = {
    "ascetic": "alchemist", "necromancer": "geomancer", "chronomancer": "summoner", "bladedancer": "runeblade",
    "berserker": "warden", "engineer": "alchemist", "stormcaller": "arcanist", "oracle": "mender",
}
FRONT = (0, 1, 4, 7, 8)
BACK = (2, 3, 5, 9, 10)
KO = 6

C = {
    ".": None, "k": (20, 14, 24), "K": (46, 34, 52),
    "w": (250, 246, 232), "i": (222, 206, 172), "I": (164, 142, 118),
    "g": (246, 200, 84), "G": (190, 128, 44), "d": (112, 70, 34),
    "y": (255, 244, 130), "Y": (250, 206, 40),
    "s": (214, 222, 232), "S": (142, 152, 172), "D": (78, 84, 106),
    "r": (232, 62, 58), "R": (150, 28, 44),
    "p": (250, 130, 186), "P": (196, 58, 132), "Q": (120, 28, 92),
    "e": (140, 255, 150), "E": (44, 190, 96), "F": (18, 104, 66),
    "c": (150, 240, 255), "B": (70, 170, 230),
    "v": (206, 176, 250), "V": (138, 96, 214), "U": (78, 48, 140),
    "o": (244, 150, 48), "O": (196, 92, 28), "b": (132, 80, 44), "n": (84, 48, 30),
}

SKULL = [".kkkkk.", "kiiwwik", "kwewewk", "kiwkwik", ".kiiik.", ".kikik.", "..k.k.."]
CLOCK = ["..kkkkk..", ".kggggGk.", "kgwwkwwGk", "kgwwkwwGk", "kgwwkkwGk", "kgwwwwwGk", "kGwwwwwGk", ".kGGGGGk.", "..kkkkk.."]
BOLT = ["...kkkkk", "..kywYk.", ".kywYk..", "kywYkkk.", "kyyywYk.", ".kkywYk.", "..kwYk..", ".kyYk...", ".kYk....", ".kk....."]
EYE = ["..kkkkk..", ".kvvvvVk.", "kvwwwwwVk", "kwwVUVwwk", "kwwUkUwwk", "kVwVUVwVk", ".kVwwwVk.", "..kUUUk..", "...kkk..."]
AXE = [
    "...kk..kk...", ".kksk..kskk.", "kswsskkssSSk", "kwssSSbkSSSk", "kssSSkbkSSDk", "ksSSkkbkkSDk", ".kDk.kbk.kk.",
    "..k..kbk....", ".....kbk....", ".....kok....", ".....kbk....", ".....kbk....", ".....kbk....", ".....kbk....", ".....knk....",
    "......k.....",
]
SCIMITAR = ["......kk", ".....kwk", "....kwpk", "...kwpk.", "..kwpPk.", "..kwPk..", ".kwpPk..", ".kpPk...", "kgGk....", ".kbk....", "..k....."]
WRENCH = [".kk.kk.", "ksk.ksk", "kskkkSk", "kssssSk", ".kssSk.", "..ksk..", "..kSk..", "..ksk..", "..kSk..", "..kok..", "..kOk..", "..kkk.."]
BOILER = [
    "..kSk....", "..kDk....", "..kSk....", ".kkkkkk..", "kgggGGdk.", "kgwgGGdk.", "kkkkkkkk.", "kggGGGdk.", "kgrwGGdk.", "kgrrGGdk.",
    "kggGGGdk.", "kkkkkkkk.", ".kDDDDk..", "..kkkk...",
]
FIST = ["kkk", "wik", "kkk"]
FUR = ["k.k.k.kk.k.k", "kikibinbikik", "kbinbbibnbbk", ".kbnbnbbnbk.", "..kkbkkbkk.."]


def hsv(c):
    return colorsys.rgb_to_hsv(c[0] / 255, c[1] / 255, c[2] / 255)


def rgb(h, s, v):
    r, g, b = colorsys.hsv_to_rgb(h % 1.0, max(0.0, min(1.0, s)), max(0.0, min(1.0, v)))
    return int(r * 255 + 0.5), int(g * 255 + 0.5), int(b * 255 + 0.5)


def stamp(im, art, cx, cy, flip=False, behind=False):
    """Appoggia un disegno a caratteri con il centro in (cx, cy)."""
    h, w = len(art), len(art[0])
    layer = Image.new("RGBA", im.size, (0, 0, 0, 0))
    for y, row in enumerate(art):
        for x, ch in enumerate(row[::-1] if flip else row):
            c = C[ch]
            px, py = cx - w // 2 + x, cy - h // 2 + y
            if c and 0 <= px < im.width and 0 <= py < im.height:
                layer.putpixel((px, py), c + (255,))
    if behind:
        layer.alpha_composite(im)
        im.paste(layer)
    else:
        im.alpha_composite(layer)


def top_of(im):
    """Prima riga della testa (nelle colonne centrali: le ali non contano)."""
    for y in range(CELL):
        if any(im.getpixel((x, y))[3] for x in range(13, 20)):
            return y
    return 4


def spot(im, test, box=(0, 0, CELL, CELL), off_face=False):
    """Centro dei pixel che superano la prova (la gemma del bastone), o None."""
    pts = [(x, y) for y in range(box[1], box[3]) for x in range(box[0], box[2])
           if im.getpixel((x, y))[3] and test(*hsv(im.getpixel((x, y))))]
    if off_face:
        pts = [q for q in pts if abs(q[0] - 16) >= 6]
    if len(pts) < 2:
        return None
    # Il gruppo più fitto: media dei punti vicini a quello con più vicini.
    best = max(pts, key=lambda p: sum(abs(p[0] - q[0]) + abs(p[1] - q[1]) <= 4 for q in pts))
    near = [q for q in pts if abs(best[0] - q[0]) + abs(best[1] - q[1]) <= 4]
    return round(sum(p[0] for p in near) / len(near)), round(sum(p[1] for p in near) / len(near))


def recolour(im, fn, keys):
    px = im.load()
    for y in range(im.height):
        for x in range(im.width):
            r, g, b, a = px[x, y]
            if not a:
                continue
            c = fn(x, y, *hsv((r, g, b)), (r, g, b) in keys)
            if c:
                px[x, y] = c + (a,)


# ------------------------------------------------------------------ ricette


def ascetic(im, f, people, keys):
    t = top_of(im)
    level = {k: i for i, k in enumerate(keys)}
    saffron = [(150, 62, 22), (206, 96, 26), (242, 146, 40), (255, 196, 92)]

    def fn(x, y, h, s, v, key):
        if key and y < t + 21:
            r, g, b, _ = im.getpixel((x, y))
            return saffron[level[(r, g, b)]]
        if f != KO and y < t + 9:
            if 0.45 < h < 0.62 and s > 0.25 and v > (0.85 if people == "undine" else 0.5):  # lenti -> fascia
                return C["r"]
        if people == "human" and h < 0.12 and s > 0.4 and v < 0.66 and y < t + (13 if f in BACK else 9) and f != KO:  # capelli
            return rgb(0.62, 0.25, v * 0.55)
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    # Fascia sulla fronte con i capi al vento.
    row = t + 5
    xs = [x for x in range(8, 25) if im.getpixel((x, row))[3]]
    if people == "winged":
        xs = [x for x in xs if x >= 11]
    if xs:
        for x in range(xs[0] + 1, xs[-1]):
            im.putpixel((x, row), C["r"] + (255,))
            if im.getpixel((x, row + 1))[3] and (x + f) % 3 == 0:
                im.putpixel((x, row + 1), C["R"] + (255,))
        side = xs[-1] if f in FRONT else xs[0]
        d = 1 if f in FRONT else -1
        for i, (dx, dy, c) in enumerate([(0, 0, "R"), (1, 1, "r"), (2, 1, "r"), (3, 2 + f % 2, "R"), (1, 2, "R"), (2, 3, "r")]):
            q = (side + d * dx, row + dy)
            if 0 <= q[0] < CELL:
                im.putpixel(q, C[c] + (255,))
    if f in FRONT:  # rosario di legno
        for x, y in ((12, 14), (13, 15), (15, 16), (17, 16), (19, 15), (20, 14)):
            if im.getpixel((x, t + y))[3]:
                im.putpixel((x, t + y), C["n" if x % 2 else "b"] + (255,))


def necromancer(im, f, people, keys):
    gem = spot(im, lambda h, s, v: 0.33 < h < 0.55 and s > 0.45 and v > 0.45, (0, 0, CELL, 20), True) if f not in (KO, 4) else None
    if people == "undine" and gem and 12 <= gem[0] <= 20:
        gem = None

    def fn(x, y, h, s, v, key):
        if key:
            return None
        if h < 0.13 and s > 0.42 and (v < 0.68 or people in ("sylvan", "stonekin")) and not (people == "human" and v > 0.6 and s < 0.6):
            return rgb(0.76, 0.42, v * 0.62)
        if people == "sylvan" and 0.18 < h < 0.36:  # chioma
            return rgb(0.72, 0.12, v * 0.95)
        if people in ("human", "winged") and h < 0.12 and s <= 0.55 and v > 0.7:  # pelle esangue
            return rgb(0.25, 0.12, v * 0.9)
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    left = {"human": (10, 6), "sylvan": (9, 7), "stonekin": (11, 8)}.get(people)
    if left and f in FRONT:
        gem = (27, top_of(im) + 7) if f == 4 else (left[0], top_of(im) + left[1])
    if gem:
        stamp(im, SKULL, gem[0], gem[1])
    # Occhi verdi sotto il cappuccio.
    if f in FRONT:
        t = top_of(im)
        for x in (14, 18):
            im.putpixel((x, t + 10), C["e"] + (255,))


def chronomancer(im, f, people, keys):
    orb = spot(im, lambda h, s, v: 0.46 < h < 0.60 and s > 0.15 and v > 0.8, (0, 0, CELL, 22), True) if f != KO else None

    def fn(x, y, h, s, v, key):
        if not key and h < 0.14 and s > 0.4 and v > 0.3 and (y < 8 or y > 16):
            return rgb(0.12, 0.72, v * 1.15)
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    t = top_of(im)
    halo = Image.new("RGBA", im.size, (0, 0, 0, 0))
    cx, cy, r = 16, t + 8, 10.5
    for a in range(0, 720):
        k = math.radians(a / 2)
        for rr, c in ((r, "G"), (r - 1, "g"), (r + 1, "k"), (r - 2, "k")):
            x, y = round(cx + rr * math.cos(k)), round(cy + rr * math.sin(k))
            if 0 <= x < CELL and 0 <= y < CELL and not halo.getpixel((x, y))[3]:
                halo.putpixel((x, y), C[c] + (255,))
    for i in range(12):
        k = math.radians(i * 30 + f * 6)
        x, y = round(cx + (r - 0.5) * math.cos(k)), round(cy + (r - 0.5) * math.sin(k))
        if 0 <= x < CELL and 0 <= y < CELL:
            halo.putpixel((x, y), C["w"] + (255,))
    if f in FRONT:
        halo.alpha_composite(im)
        im.paste(halo)
    else:  # di spalle il quadrante sta sulla schiena, più piccolo
        stamp(im, CLOCK, 16, t + 15)
    if not orb and f in FRONT:
        orb = (25, t + 10)
    if orb:
        stamp(im, CLOCK, max(4, min(27, orb[0])), max(4, orb[1]))


def bladedancer(im, f, people, keys):
    hair = {"human": (0.97, 0.78, 1.5), "sylvan": (0.93, 0.6, 1.1), "winged": (0.90, 0.45, 1.0), "undine": (0.86, 0.5, 1.0), "stonekin": (0.95, 0.5, 1.2)}[people]
    t = top_of(im)

    def fn(x, y, h, s, v, key):
        if key:
            return None
        head = y < t + 11
        if people == "human" and h < 0.13 and s > 0.3 and v < 0.52 and (head or f in BACK):
            return rgb(hair[0], hair[1], v * hair[2])
        if people == "sylvan" and 0.1 < h < 0.2 and s > 0.3 and v < 0.75 and (head or f in BACK):
            return rgb(hair[0], hair[1], v * hair[2])
        if people == "undine" and 0.36 < h < 0.5 and y < t + 7:
            return rgb(hair[0], hair[1], v)
        if s < 0.32 and v > 0.28 and y >= t + 9 and not (people == "winged" and x < 13) and not (people == "stonekin" and v < 0.45):
            return rgb(0.11, 0.55, v * 1.05)  # armatura -> sete dorate
        if 0.44 < h < 0.58 and s > 0.3 and v > 0.5:
            return rgb(0.92, 0.45, v)  # rune della lama -> rosa
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    # Nastri che seguono il giro.
    back = Image.new("RGBA", im.size, (0, 0, 0, 0))
    for side in (-1, 1):
        for i in range(13):
            x = 16 + side * (5 + i * 3 // 4)
            y = t + 15 + round(2.4 * math.sin(i * 0.42 + f * 1.3 + side)) + i // 4
            for dy, c in ((-1, "Q"), (0, "p"), (1, "P"), (2, "Q")):
                if 0 <= x < CELL and 0 <= y + dy < CELL:
                    back.putpixel((x, y + dy), C[c] + (255,))
    back.alpha_composite(im)
    im.paste(back)
    if f in (0, 1, 7, 8):
        stamp(im, SCIMITAR, 26, t + 11)
    elif f in (2, 3, 9, 10):
        stamp(im, SCIMITAR, 6, t + 11, flip=True)


def berserker(im, f, people, keys):
    t = top_of(im)

    def fn(x, y, h, s, v, key):
        if key:
            return None
        if people == "winged" and x < 12 and y < t + 15:
            return None
        if s < 0.42 and v > 0.13:
            if y < t + 10:  # elmo d'osso
                return rgb(0.09, 0.30, min(1.0, v * 1.45))
            return rgb(0.06, 0.52, min(0.75, v * 0.95))  # pelliccia e cuoio
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    stamp(im, FUR, 16, t + 15)
    if f in FRONT:
        for x in (14, 18):
            im.putpixel((x, t + 10), C["r"] + (255,))
        stamp(im, AXE, 25, t + 14 if f != 4 else t + 10)
    else:
        stamp(im, AXE, 25, t + 12)


def engineer(im, f, people, keys):
    t = top_of(im)

    def fn(x, y, h, s, v, key):
        if key:
            return None
        if y < t + 9 and 0.45 < h < 0.62 and s > 0.25 and v > (0.85 if people == "undine" else 0.5):
            return C["Y"] if v < 0.95 else C["y"]
        if people == "human" and (y < t + 7 or f in BACK and y < t + 12) and h < 0.12 and s > 0.4 and v < 0.7:
            return rgb(0.055, 0.82, v * 1.35)
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    if f in FRONT:
        stamp(im, BOILER, 7, t + 13, behind=True)
        stamp(im, WRENCH, 25, t + 15 if f != 4 else t + 11)
        if people != "stonekin":
            stamp(im, ["kkkkkkkk", "kbooooOk", "kkkkkkkk"], 16, t + 21)
    else:
        stamp(im, BOILER, 16, t + 15)
        stamp(im, WRENCH, 26, t + 14)


def stormcaller(im, f, people, keys):
    t = top_of(im)
    orb = spot(im, lambda h, s, v: 0.45 < h < 0.62 and s > 0.12 and v > 0.85, (0, 0, CELL, 24), True) if f != KO else None

    def fn(x, y, h, s, v, key):
        if key:
            return None
        if 0.45 < h < 0.62 and s > 0.12 and v > 0.7:
            return rgb(0.15, 0.7, v)
        if h < 0.12 and s > 0.45 and v < 0.62:
            return rgb(0.62, 0.28, v * 0.95)  # cuoio -> grigio tempesta
        if 0.08 < h < 0.17 and s > 0.5 and v > 0.6:
            return rgb(0.15, 0.85, 1.0)
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    x, y = orb if orb else (26, t + 9)
    if f == 4:
        x, y = 26, t + 11
    stamp(im, BOLT, max(4, min(27, x)), max(5, y))
    for dx, dy in ((-6, -3), (5, -5), (6, 4), (-5, 5)):
        q = (x + dx - f % 2, y + dy + f % 3)
        if 0 <= q[0] < CELL and 0 <= q[1] < CELL and not im.getpixel(q)[3]:
            im.putpixel(q, C["y"] + (255,))


def oracle(im, f, people, keys):
    t = top_of(im)

    def fn(x, y, h, s, v, key):
        if key:
            return None
        if people == "winged" and x < 13 and y < t + 16:
            return None
        if people == "stonekin" and s < 0.2 and v < 0.7:
            return None
        if s < 0.24 and v > 0.45:
            return rgb(0.73, 0.40 - 0.28 * max(0.0, v - 0.6) / 0.4, v)
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    if f in FRONT:
        # Benda sugli occhi, con l'occhio dipinto.
        for x in range(12, 21):
            for y, c in ((t + 9, "g"), (t + 10, "G")):
                p = im.getpixel((x, y))
                if p[3] and sum(p[:3]) > 90:
                    im.putpixel((x, y), C[c] + (255,))
        im.putpixel((16, t + 9), C["U"] + (255,))
        im.putpixel((16, t + 10), C["U"] + (255,))
    stamp(im, EYE, 26, t + 9 + (f % 2))


RECIPES = {"ascetic": ascetic, "necromancer": necromancer, "chronomancer": chronomancer, "bladedancer": bladedancer,
           "berserker": berserker, "engineer": engineer, "stormcaller": stormcaller, "oracle": oracle}


def transform(cls: str, row: Image.Image, people: str, key_colours) -> Image.Image:
    """Riga di 11 fotogrammi della classe madre -> riga della classe nuova."""
    keys = [tuple(k[:3]) for k in key_colours]
    out = Image.new("RGBA", row.size, (0, 0, 0, 0))
    for f in range(row.width // CELL):
        cell = row.crop((f * CELL, 0, (f + 1) * CELL, CELL))
        RECIPES[cls](cell, f, people, keys)
        out.paste(cell, (f * CELL, 0))
    return out


# ------------------------------------------------------------------ ritratti 64x64

P = 64
INK = (10, 8, 22, 255)


def _bg(im):
    """Maschera dello sfondo: blu notte collegato ai bordi."""
    from collections import deque

    ref = im.getpixel((62, 3))
    seen, q = set(), deque()
    for i in range(P):
        q.extend([(i, 0), (0, i), (P - 1, i)])
    while q:
        x, y = q.popleft()
        if (x, y) in seen or not (0 <= x < P and 0 <= y < P):
            continue
        p = im.getpixel((x, y))
        if sum(abs(p[i] - ref[i]) for i in range(3)) > 40:
            continue
        seen.add((x, y))
        q.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)])
    return seen


def _paint(im, fn, box=(0, 0, P, P)):
    px = im.load()
    for y in range(box[1], box[3]):
        for x in range(box[0], box[2]):
            c = fn(x, y, *hsv(px[x, y][:3]))
            if c:
                px[x, y] = tuple(c[:3]) + (255,)


def _ball(im, cx, cy, r, shades):
    """Sfera ombreggiata: `shades` dal più scuro al più chiaro."""
    for y in range(P):
        for x in range(P):
            d = math.hypot(x - cx, y - cy)
            if d <= r + 0.4:
                if d > r - 0.7:
                    im.putpixel((x, y), INK)
                else:
                    k = 0.62 - ((x - cx) + (y - cy)) / (3.0 * r)
                    im.putpixel((x, y), shades[max(0, min(len(shades) - 1, int(k * len(shades))))] + (255,))


def _clock(im, cx, cy, r):
    _ball(im, cx, cy, r, [C["d"], C["G"], C["G"], C["g"], C["y"]])
    for y in range(P):
        for x in range(P):
            d = math.hypot(x - cx, y - cy)
            if d <= r - 2.2:
                im.putpixel((x, y), (C["w"] if (x + y) < cx + cy + 3 else C["i"]) + (255,))
    for i in range(12):
        k = math.radians(i * 30)
        im.putpixel((round(cx + (r - 2.6) * math.cos(k)), round(cy + (r - 2.6) * math.sin(k))), C["b"] + (255,))
    for i in range(int(r - 3)):
        im.putpixel((round(cx), round(cy - i)), INK)
    for i in range(int(r - 4)):
        im.putpixel((round(cx + i), round(cy + i * 0.4)), C["R"] + (255,))


def _line(im, a, b, c, only=None):
    n = int(max(abs(a[0] - b[0]), abs(a[1] - b[1]))) or 1
    for i in range(n + 1):
        q = (round(a[0] + (b[0] - a[0]) * i / n), round(a[1] + (b[1] - a[1]) * i / n))
        if 0 <= q[0] < P and 0 <= q[1] < P and (only is None or q in only):
            im.putpixel(q, tuple(c[:3]) + (255,))


def _poly(im, pts, shade):
    """Poligono con contorno scuro; `shade(x, y)` dà il colore interno."""
    from PIL import ImageDraw

    m = Image.new("L", im.size, 0)
    ImageDraw.Draw(m).polygon(pts, fill=255)
    inside = {(x, y) for y in range(P) for x in range(P) if m.getpixel((x, y))}
    for x, y in inside:
        edge = any((x + dx, y + dy) not in inside for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
        im.putpixel((x, y), INK if edge else tuple(shade(x, y)[:3]) + (255,))


BIG_SKULL = [
    "....kkkkkkk....", "..kkwwwwwiikk..", ".kwwwwwwwwiiIk.", ".kwwwwwwwwiiIk.", "kwwwwwwwwwwiiIk", "kwkkkwwwkkkwiIk", "kwkeekwkeekwiIk",
    "kwkeekwkeekwiIk", "kwwkkwkwkkwwiIk", ".kwwwwkkwwwwIk.", "..kwwwwwwwiIk..", "...kwkwkwkik...", "...kwkwkwkik...", "....kkkkkkk....",
]


def p_ascetic(im):
    saffron = [(104, 40, 18), (160, 70, 22), (206, 100, 28), (242, 150, 44), (255, 200, 100)]

    def fn(x, y, h, s, v):
        if y < 34 and 0.55 < h < 0.72 and s > 0.4 and v > 0.4 and x < 32:
            return rgb(0.99, 0.85, v)
        if h < 0.12 and s > 0.35 and v < 0.62 and y < 36:
            return rgb(0.64, 0.28, v * 0.6)
        if y > 38 and 0.55 < h < 0.70 and s > 0.6 and v > 0.3 and (x > 38 or x < 13):
            return saffron[min(4, int(v * 5.2))]
        return None

    _paint(im, fn, (3, 3, 61, 64))
    _poly(im, [(24, 47), (50, 46), (52, 64), (22, 64)], lambda x, y: saffron[(x * 2 + y) // 5 % 4 + (1 if x < 36 else 0)])
    beads = [(14, 38), (15, 43), (17, 48), (21, 52), (26, 55), (32, 56), (38, 55), (43, 51), (46, 46), (47, 41)]
    for i, (x, y) in enumerate(beads):
        big = i == 5
        _ball(im, x, y, 4.2 if big else 2.7, [C["R"], C["r"], (255, 150, 120)] if big else [C["n"], C["b"], (190, 130, 80)])


def p_necromancer(im):
    bg = _bg(im)

    def fn(x, y, h, s, v):
        if (x, y) in bg:
            return None
        if 40 <= x and y < 34 and 0.18 < h < 0.42 and s > 0.3:
            return rgb(0.38, s * 0.9, v * 1.1)
        if 41 <= x <= 52 and 44 <= y <= 60 and h < 0.09 and v > 0.5:  # la mano
            return rgb(0.28, 0.14, v * 0.88)
        if 8 < x < 30 and 13 < y < 42 and h < 0.09 and v > 0.66 and not (s > 0.5 and x < 11):
            return rgb(0.28, 0.14 + 0.1 * (v < 0.9), v * 0.92)
        if 0.02 < h < 0.13 and s > 0.35 and v < 0.62:
            if x < 36 and 10 < y < 44:
                return rgb(0.70, 0.10, v * 1.6)
            return rgb(0.76, 0.40, v * 0.72)
        if 0.05 < h < 0.13 and s > 0.4 and v >= 0.62 and y > 30:
            return rgb(0.33, 0.45, v * 0.8)
        if 0.2 < h < 0.42 and s > 0.4 and v > 0.4:
            return C["e"]
        return None

    _paint(im, fn)
    stamp(im, BIG_SKULL, 53, 15)
    for x, y in ((45, 6), (60, 5), (44, 25), (61, 27), (50, 2)):
        for dx, dy, c in ((0, 0, "e"), (0, -1, "E"), (0, 1, "E"), (0, -2, "F")):
            if (x + dx, y + dy) in bg:
                im.putpixel((x + dx, y + dy), C[c] + (255,))


def p_chronomancer(im):
    bg = _bg(im)
    cx, cy = 34, 26
    for (x, y) in bg:
        d, a = math.hypot(x - cx, y - cy), math.degrees(math.atan2(y - cy, x - cx)) % 360
        if 23 <= d <= 29:
            tooth = d > 27 and (a % 20) < 9
            if 24 <= d <= 27 or tooth:
                near = abs((a % 30) - 15) > 13
                c = C["w"] if near and d < 26 else (C["G"] if d < 25 or tooth else C["g"])
                im.putpixel((x, y), tuple(int(v * 0.72) for v in c) + (255,))
            elif d < 24:
                im.putpixel((x, y), INK)
    _clock(im, 10, 17, 8.4)


def p_bladedancer(im):
    bg = _bg(im)

    def fn(x, y, h, s, v):
        if (x, y) in bg:
            return None
        if x > 15 and y < 33 and 0.55 < h < 0.75 and 0.15 < s < 0.62 and v < 0.62:
            return rgb(0.965, 0.78, v * 1.55)
        if x < 22 and y < 44 and 0.45 < h < 0.62 and s > 0.15:
            return rgb(0.92, s * 0.75, v)
        if x > 42 and s < 0.25 and v > 0.3:
            return rgb(0.11, 0.55, v * 1.05)
        if y > 34 and 0.55 < h < 0.75 and s < 0.6 and v < 0.4:
            return rgb(0.90, 0.6, v * 1.7)
        return None

    _paint(im, fn)
    for x, y in ((52, 8), (58, 16), (54, 24), (48, 4), (60, 28), (20, 6), (61, 6)):
        for dx, dy, c in ((0, 0, "p"), (1, 0, "P"), (0, 1, "P"), (-1, 0, "Q")):
            if (x + dx, y + dy) in bg:
                im.putpixel((x + dx, y + dy), C[c] + (255,))
    _ball(im, 43, 28, 1.8, [C["G"], C["g"], C["y"]])


def p_berserker(im):
    bg = _bg(im)

    def fn(x, y, h, s, v):
        if (x, y) in bg or s > 0.35 or x < 16 and y > 20:
            return None
        if 20 < x < 36 and 17 < y < 23:
            return None
        if y < 16 and (x < 23 or x > 40):
            return None
        if y < 38 and x < 44:
            return rgb(0.10, 0.28, min(1.0, v * 1.35 + 0.05))
        return rgb(0.06, 0.55, min(0.8, v * 0.95))

    _paint(im, fn)
    for x, y in ((23, 21), (24, 21), (29, 21), (30, 21)):
        im.putpixel((x, y), C["y"] + (255,))
    for x, y in ((22, 21), (25, 21), (28, 21), (31, 21), (23, 20), (24, 22), (29, 22), (30, 20)):
        im.putpixel((x, y), C["r"] + (255,))
    for i in range(7):  # tre graffi rossi sull'elmo
        for k in range(3):
            q = (33 + k * 3 - i // 2, 5 + i + k)
            if q not in bg:
                im.putpixel(q, (C["R"] if i in (0, 6) else C["r"]) + (255,))
    # Pelliccia sulle spalle.
    for x in range(17, 62):
        top = 36 + (x * 7 % 5) + (abs(x - 30) // 10)
        for y in range(top, top + 7 - (x * 3 % 3)):
            k = (x * 5 + y * 3) % 7
            im.putpixel((x, min(63, y)), (INK[:3] if y == top else C["i"] if k == 0 else C["b"] if k < 4 else C["n"]) + (255,))
    # Ascia a due tagli davanti allo scudo.
    _poly(im, [(50, 12), (54, 12), (54, 64), (50, 64)], lambda x, y: C["o"] if y % 9 < 2 else (C["b"] if x < 52 else C["n"]))
    steel = [C["D"], C["S"], C["s"], (250, 252, 255)]
    _poly(im, [(50, 18), (44, 12), (38, 14), (35, 23), (38, 33), (44, 35), (50, 28)],
          lambda x, y: steel[3 if x < 39 else 2 if x < 43 else 1 if (x + y) % 9 else 0])
    _poly(im, [(54, 18), (59, 12), (63, 14), (63, 33), (59, 35), (54, 28)],
          lambda x, y: steel[2 if x > 60 else 1 if x > 57 else 0])


def p_engineer(im):
    bg = _bg(im)

    def gear(cx, cy, r, n):
        for (x, y) in bg:
            d, a = math.hypot(x - cx, y - cy), math.degrees(math.atan2(y - cy, x - cx)) % 360
            if r * 0.45 < d < r or (d < r + 3 and (a * n / 360) % 1 < 0.5 and d >= r):
                im.putpixel((x, y), tuple(int(v * (0.72 if d > r - 1 or d < r * 0.45 + 1.2 else 0.5) * (1.12 if x + y < cx + cy else 0.9)) for v in C["G"]) + (255,))

    gear(56, 12, 9, 9)
    gear(4, 26, 7, 8)

    def fn(x, y, h, s, v):
        if (x, y) in bg:
            return None
        if y < 14 and x < 32 and 0.52 < h < 0.72 and s > 0.35 and v > 0.3:
            return rgb(0.13, 0.75, min(1.0, v * 1.35))
        if y < 36 and h < 0.12 and s > 0.4 and v < 0.6:
            return rgb(0.05, 0.85, v * 1.45)
        return None

    _paint(im, fn)
    for x, y in ((19, 28), (20, 29), (18, 29), (28, 29), (29, 28)):
        im.putpixel((x, y), (150, 100, 90, 255))
    steel = [C["D"], C["S"], C["s"], (250, 252, 255)]
    _poly(im, [(4, 34), (9, 34), (10, 64), (4, 64)], lambda x, y: steel[2 if x < 7 else 1])
    _poly(im, [(1, 20), (4, 18), (4, 25), (9, 25), (9, 18), (12, 20), (13, 28), (10, 34), (3, 34), (0, 28)],
          lambda x, y: steel[3 if x < 4 else 2 if x < 8 else 1])
    _poly(im, [(3, 48), (11, 48), (11, 64), (3, 64)], lambda x, y: C["r"] if x < 8 else C["R"])


def p_stormcaller(im):
    bg = _bg(im)
    for (x, y) in bg:  # nembi
        k = math.sin(x * 0.22 + 1.0) * 4 + math.sin(x * 0.5) * 2 + 12
        if y < k:
            shade = 0.26 + 0.05 * int(y / 4) + 0.10 * (y > k - 2) - 0.05 * (y > k - 4 and (x + y) % 2)
            im.putpixel((x, y), rgb(0.66, 0.28, shade) + (255,))
    for pts in ([(58, 12), (54, 20), (58, 21), (52, 33)], [(20, 10), (17, 15), (20, 16), (15, 23)]):
        for a, b in zip(pts, pts[1:]):
            _line(im, a, b, C["y"], bg)
            _line(im, (a[0] + 1, a[1]), (b[0] + 1, b[1]), C["Y"], bg)

    def fn(x, y, h, s, v):
        if (x, y) in bg:
            return None
        if x < 14 and y < 31 and 0.5 < h < 0.68 and s > 0.2:
            return rgb(0.15, 0.75, v)
        if 14 < x < 46 and 16 < y < 42 and h < 0.12 and s > 0.15 and v < 0.62:
            return rgb(0.60, 0.10, min(1.0, v * 1.9))
        if 0.05 < h < 0.14 and s > 0.4 and v > 0.7:
            return rgb(0.14, 0.75, 1.0)
        return None

    _paint(im, fn)
    _poly(im, [(9, 6), (15, 6), (10, 15), (15, 15), (3, 32), (7, 20), (2, 20)], lambda x, y: C["w"] if x + y // 3 < 11 else C["y"] if x < 10 else C["Y"])


def p_oracle(im):
    bg = _bg(im)

    def fn(x, y, h, s, v):
        if (x, y) in bg:
            return None
        if s < 0.2 and v > 0.4 and not (10 < x < 34 and 12 < y < 44):
            return rgb(0.74, 0.42 - 0.30 * max(0.0, v - 0.5) / 0.5, v)
        return None

    _paint(im, fn)
    for x in range(13, 33):  # benda con l'occhio ricamato
        y0 = 20 + (x - 13) // 9
        for y in range(y0, y0 + 6):
            c = INK[:3] if y in (y0, y0 + 5) else C["V"] if (x + y) % 5 else C["U"]
            im.putpixel((x, y), c + (255,))
    for x, y, c in ((21, 23, "g"), (22, 22, "g"), (23, 22, "g"), (24, 23, "g"), (22, 24, "g"), (23, 24, "g"), (22, 23, "w"), (23, 23, "U")):
        im.putpixel((x, y), C[c] + (255,))
    _ball(im, 53, 20, 9.4, [C["U"], C["V"], C["V"], C["v"], C["w"]])
    for y in range(P):
        for x in range(P):
            k = ((x - 53) / 7.0) ** 2 + ((y - 20) / 4.2) ** 2
            if k <= 1.0:
                d = math.hypot(x - 53, y - 20)
                im.putpixel((x, y), (INK[:3] if k > 0.78 or d < 1.5 else C["g"] if d < 3.4 else C["w"]) + (255,))
    for x, y in ((6, 8), (4, 22), (46, 5), (60, 38), (9, 34), (40, 2)):
        for dx, dy, c in ((0, 0, "w"), (1, 0, "g"), (-1, 0, "g"), (0, 1, "g"), (0, -1, "g")):
            if (x + dx, y + dy) in bg:
                im.putpixel((x + dx, y + dy), C[c] + (255,))


FACES = {"ascetic": p_ascetic, "necromancer": p_necromancer, "chronomancer": p_chronomancer, "bladedancer": p_bladedancer,
         "berserker": p_berserker, "engineer": p_engineer, "stormcaller": p_stormcaller, "oracle": p_oracle}


def portrait(cls: str, parent: Image.Image) -> Image.Image:
    im = parent.convert("RGBA").copy()
    FACES[cls](im)
    return im
