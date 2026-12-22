"""I personaggi 32x32 delle otto classi nuove (Asceta, Negromante, Cronomante,
Danzalame, Berserker, Artificiere, Tempestario, Oracolo).

Ogni classe parte dal corpo di una esistente (stesse animazioni, tutti e cinque
i popoli) e cambia mestiere: tinte delle stoffe, copricapo o chioma disegnati
di nuovo, e un'arma impugnata davvero, con l'asta fino a terra e il pugno chiuso
sopra. Gli stessi segni tornano nei ritratti di `newfaces.py`.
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
    "berserker": "warden", "engineer": "alchemist", "stormcaller": "alchemist", "oracle": "mender",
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

# ------------------------------------------------------------------ disegni a caratteri

SKULL = ["k.........k", "kIk.kkk.kIk", "kIIkwwikIIk", ".kkwwwwikk.", "..kwkwkik..", "..kewewik..", "...kwkik...", "...kikik...", "....kkk...."]
CLOCK = ["...kgk...", "..kkkkk..", ".kygggGk.", "kywwkwwGk", "kgwwkwwGk", "kgwwkrwdk", "kGwwwwidk", ".kGwiidk.", "..kGddk..", "...kkk..."]
FORK = [".k.....k.", "kwk...kSk", "kwk.y.kSk", "kwk.wYkSk", "kskyywkSk", "ksk.wykSk", "kssk.kSDk", ".kssSSDk.", "..kkgkk..", "...kGk..."]
EYE = ["....k....", "..kkgkk..", ".kygggGk.", "kyvwwwVGk", "kgwoKowGk", "kgwoKowdk", "kGVwwwUdk", ".kGGGdk..", "..kkkkk.."]
AXE = [".kkk.kbk.kkk.", "kwsskkbkkSSDk", "kwsssSrSSSSDk", "kwsssSbSSSSDk", "kwssskbkSSSDk", "kwsskkbkkSSDk", ".kkk.kbk.kkk."]
SABER = ["......kk", ".....kwk", "....kwpk", "...kwsPk", "...kwpk.", "..kwsPk.", "..kwpPk.", "..kwpPk.", "..kwsPk.", "...kwpPk", ".kkgggkk", "..kkGk.."]
WRENCH = [".kk.kk.", "kwk.ksk", "kwk.kSk", "kwskkSk", "kwssSDk", ".kwsDk.", "..ksk..", "..kSk..", "..ksk..", "..kSk..", "..krk..", "..kRk.."]
BOILER = [
    "..kSk....", "..kDk....", ".kkkkkk..", "kyggGGdk.", "kgwgGGdk.", "kkkkkkkk.", "kygGGGdk.", "kgrwGGdk.", "kgrrGGdk.", "kygGGGdk.", "kkkkkkkk.", ".kDDDDk..", "..kkkk...",
]
FUR = ["k.k.k.kk.k.k", "kikibinbikik", "kbinbbibnbbk", ".kbnbnbbnbk.", "..kkbkkbkk.."]
# Testa di lupo a elmo: di fronte (muso a destra) e di spalle.
WOLF = [
    "..kk....kk......", ".kbbk..kbbk.....", ".kbnbkkbnbk.....", ".kbbbbbbbbbk....", "kbbiibbbbiibkkk.", "kbiiibbkkbiiiink", "kbbiibbkykbiiikk", "kbbbbbbbbbiiiiik", "knbbbbbnkwkkwkk.", ".knbbbnk.k..k...",
    "..knnbk.........", "...kkk..........",
]
WOLF_BACK = [
    "..k.......k..", ".kbk.....kbk.", ".kbbkkkkkbnk.", ".kbiibibbbnk.", "kbiibbibbbnnk", "kiibbibbnbnnk", "kbibbbbnbbnnk", "kbbbnbbbnbnnk", "knbbnbnbbnnnk", ".knbnnbnnnnk.", ".kknbknnbkkk.", "...kk.kkk....",
]
BEARD = ["kOoooOk", "koOoOok", ".koOok.", "..kOk.."]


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


# ------------------------------------------------------------------ impugnature

WOOD = [(140, 88, 48), (104, 62, 34)]
METAL = [(214, 222, 232), (142, 152, 172)]
FLESH = {"human": [(248, 196, 160), (206, 128, 96)], "sylvan": [(240, 188, 116), (186, 120, 62)], "stonekin": [(188, 194, 206), (112, 118, 134)],
         "winged": [(250, 204, 172), (212, 134, 104)], "undine": [(124, 226, 196), (52, 146, 134)]}

# Mano destra (a destra di chi guarda) nei fotogrammi dell'alchimista, l'unico corpo che non regge armi.
HAND = {
    "human": {0: (23, 22), 2: (23, 22), 4: (22, 20), 7: (22, 17), 8: (24, 17), 9: (23, 19), 10: (22, 20)},
    "sylvan": {0: (22, 22), 2: (22, 22), 4: (23, 20), 7: (19, 19), 8: (20, 19), 9: (21, 20), 10: (21, 21)},
    "stonekin": {0: (25, 23), 2: (26, 23), 4: (24, 21), 7: (21, 20), 8: (21, 21), 9: (25, 20), 10: (23, 22)},
    "winged": {0: (23, 21), 2: (22, 20), 4: (23, 20), 7: (20, 18), 8: (22, 17), 9: (23, 17), 10: (21, 20)},
    "undine": {0: (23, 22), 2: (23, 22), 4: (25, 20), 7: (21, 21), 8: (23, 18), 9: (23, 19), 10: (21, 21)},
}


def hand(people, f):
    """Dove sta la mano in questo fotogramma (i secondi fotogrammi seguono il primo)."""
    table = HAND[people]
    if f in (1, 3):
        return table[f - 1]
    if f == 5:
        x, y = table[2]
        return x + 1, y - 1
    return table[f]


def put(im, x, y, c):
    if 0 <= x < CELL and 0 <= y < CELL:
        im.putpixel((x, y), tuple(c) + (255,))


def shaft(im, x, y0, y1, ramp=WOOD, lean=0.0):
    """Asta di un pixel col suo contorno; `lean` la inclina."""
    for y in range(y0, min(CELL - 1, y1) + 1):
        q = x + round((y - y0) * lean)
        put(im, q - 1, y, C["k"])
        put(im, q + 1, y, C["k"])
    for y in range(y0, min(CELL - 1, y1) + 1):
        put(im, x + round((y - y0) * lean), y, ramp[(y // 2) % 2])
    put(im, x + round((y1 - y0) * lean), min(CELL - 1, y1 + 1), C["k"])


def fist(im, x, y, people, glove=None):
    """Pugno chiuso sull'asta."""
    a, b = glove or FLESH[people]
    for dx in range(-2, 2):
        for dy in range(-1, 3):
            if dx in (-2, 1) or dy in (-1, 2):
                if not (dx in (-2, 1) and dy in (-1, 2)):
                    put(im, x + dx, y + dy, C["k"])
            else:
                put(im, x + dx, y + dy, a if dy == 0 else b)


def staff(im, f, people, head, x, y, ramp=WOOD, up=12, ground=29, glove=None):
    """Bastone impugnato: asta fino a terra, testa in cima, pugno in (x, y)."""
    x = max(4, min(26, x))
    top = max(len(head) - 2, y - up)
    if f == 4:  # colpo: il bastone si abbassa in avanti
        shaft(im, x, top + 3, y + 5, ramp)
        stamp(im, head, x, top + 3 - len(head) // 2 + 1)
    else:
        shaft(im, x, top, min(ground, y + 9), ramp)
        stamp(im, head, x, top - len(head) // 2 + 1)
    fist(im, x, y, people, glove)


def tone(ramp, v, lo=0.12, hi=0.95):
    return ramp[max(0, min(len(ramp) - 1, int((v - lo) / (hi - lo) * len(ramp))))]


def lower_head(im, f, y0, n):
    """Accorcia di `n` righe una testa troppo alta, togliendo le righe da y0 in giù (occhialoni compresi)."""
    top = im.crop((0, 0, CELL, y0))
    im.paste(Image.new("RGBA", (CELL, y0 + n), (0, 0, 0, 0)), (0, 0))
    im.paste(top, (0, n))


def crown(im, f, people, ramp, spikes, box_):
    """Chioma disegnata col pennello sopra la testa: `spikes` = [(punti, larghezze)] relativi al riquadro."""
    import numpy as np

    import brush

    c = brush.Canvas(CELL, bg=(0, 0, 0))
    x0, y0, w, h = box_
    his = [c.stroke_m([(x0 + px * w, y0 + py * h) for px, py in pts], [q * w for q in ws]) for pts, ws in spikes]
    c.outline(his, ramp)
    body = c.m > 0
    for hi in his:
        c.part(hi, ramp, depth=1.8, line=tuple(ramp[1]), clip=body & (c.a.sum(2) != sum(brush.INK)))
    a = c.a
    for y, x in zip(*np.nonzero(c.m > 0)):
        im.putpixel((int(x), int(y)), tuple(int(v) for v in a[y, x]) + (255,))


# ------------------------------------------------------------------ ricette

GOGGLES = {"human": (4, 4), "sylvan": (4, 3), "stonekin": (4, 3), "winged": (5, 3), "undine": (4, 3)}
SAFFRON = [(150, 62, 22), (206, 96, 26), (242, 146, 40), (255, 196, 92)]


def is_goggle(people, x, y, h, s, v, t):
    if not (t + 2 <= y < t + 9 and 11 <= x <= 23):
        return False
    if people == "stonekin":
        return 0.45 < h < 0.72 and s > 0.35 and v > 0.6 or h < 0.16 and s > 0.6 and v > 0.85
    return 0.45 < h < 0.72 and v > (0.85 if people == "undine" else 0.45) and (people != "winged" or s > 0.25) or v > 0.88 and s < 0.25 and people != "winged"


def is_brown(h, s, v):
    return (h < 0.13 or h > 0.88) and s > 0.3 and 0.12 < v < 0.72


def ascetic(im, f, people, keys):
    level = {k: i for i, k in enumerate(keys)}
    t = top_of(im)
    skin = {"human": [(120, 62, 46), (190, 116, 84), (240, 180, 142), (255, 214, 184)], "winged": [(116, 60, 44), (184, 112, 80), (236, 172, 132), (254, 208, 172)]}.get(people)

    def fn(x, y, h, s, v, key):
        if key and y < t + 21 and y >= t + 9:
            r, g, b, _ = im.getpixel((x, y))
            return SAFFRON[level[(r, g, b)]]
        if skin and (y < t + (14 if f in BACK else 10) if f != KO else x < 13) and not (people == "winged" and s < 0.3) and is_brown(h, s, v):
            return tone(skin, v, 0.06, 0.56)  # testa rasata
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    # Fascia della squadra al posto degli occhialoni, annodata con due capi al vento.
    row = t + GOGGLES[people][0] + 1
    xs = [x for x in range(7, 25) if im.getpixel((x, row + 1))[3]]
    if people == "winged":
        xs = [x for x in xs if 10 <= x <= 22]
    if people == "sylvan":
        xs = [x for x in xs if x >= 9]
    lo, hi = xs[0], xs[-1]
    for x in range(lo + 1, hi):  # due righe di stoffa e un filo d'ombra sotto
        lit = x < (lo + hi) // 2 + 1
        if people != "sylvan" or f in BACK:
            q = im.getpixel((x, row - 1))
            if sum(q[:3]) < 200:
                put(im, x, row - 1, im.getpixel((x, max(0, row - 2)))[:3])
        put(im, x, row, keys[3] if lit else keys[2])
        put(im, x, row + 1, keys[2] if lit else keys[1])
        q = im.getpixel((x, row + 2))
        if f in FRONT and sum(q[:3]) > 300:
            put(im, x, row + 2, tuple(int(v * 0.72) for v in q[:3]))
    side, d = (lo, -1) if f in FRONT else (hi - 3, 1)
    wave = f % 2
    for i, (dx, dy) in enumerate(((0, 0), (1, 0), (2, 1), (3, 1 + wave), (4, 2), (1, 2), (2, 3), (3, 4 - wave))):
        for ex, ey in ((0, -1), (0, 1), (d, 0)):
            q = (side + d * dx + ex, row + dy + ey)
            if 0 <= q[0] < CELL and 0 <= q[1] < CELL and not im.getpixel(q)[3]:
                put(im, *q, C["k"])
    for i, (dx, dy) in enumerate(((0, 0), (1, 0), (2, 1), (3, 1 + wave), (4, 2), (1, 2), (2, 3), (3, 4 - wave))):
        put(im, side + d * dx, row + dy, keys[3 if i < 3 else 1 if i > 5 else 2])
    if f in FRONT:  # rosario di grani grossi, col pendente
        for i, (x, y) in enumerate(((11, 15), (13, 17), (15, 18), (18, 18), (20, 17), (21, 15))):
            if im.getpixel((x, t + y))[3]:
                put(im, x, t + y, C["o"] if i % 2 else (150, 96, 52))
                put(im, x, t + y + 1, C["n"])
        put(im, 16, t + 19, C["r"])
        put(im, 17, t + 19, C["R"])
    # Pugni fasciati di bianco.
    x, y = hand(people, f)
    if f == 4:
        x += 2
    for dx in range(-2, 3):
        for dy in range(-2, 3):
            if abs(dx) + abs(dy) <= 3:
                ink = abs(dx) == 2 or abs(dy) == 2
                put(im, x + dx, y + dy, C["k"] if ink else C["w"] if dx + dy < 0 else C["i"] if dx + dy == 0 else FLESH[people][1])


def necromancer(im, f, people, keys):
    gem = spot(im, lambda h, s, v: 0.33 < h < 0.55 and s > 0.45 and v > 0.45, (0, 0, CELL, 20), True) if f not in (KO, 4) else None
    if people == "undine" and (f in BACK or gem and 12 <= gem[0] <= 20):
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
    t = top_of(im)
    left = {"human": (10, 6), "sylvan": (9, 7), "stonekin": (11, 8)}.get(people)
    if left and f in FRONT and f != 4:  # il bastone è già nella mano sinistra
        stamp(im, SKULL, left[0] - 2, t + left[1])
    elif gem:
        stamp(im, SKULL, max(6, min(25, gem[0])), max(4, gem[1]))
    else:
        staff(im, f, people, SKULL, 25, t + 18, [(92, 70, 108), (58, 42, 74)])
    if f in FRONT:
        for x in (14, 18):  # occhi verdi
            put(im, x, t + 10, C["e"])
        for x in (12, 16, 20):  # orlo spettrale
            p = im.getpixel((x, t + 22))
            if p[3] and sum(p[:3]) > 120:
                put(im, x, t + 22, C["E"])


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
    if f in BACK:  # quadrante ricamato sul mantello
        cx, cy = 16, t + 17
        for i in range(12):
            k = math.radians(i * 30)
            put(im, round(cx + 3.4 * math.cos(k)), round(cy + 3.4 * math.sin(k)), C["g"] if i % 3 == 0 else C["G"])
        for q in ((cx, cy), (cx, cy - 1), (cx, cy - 2), (cx + 1, cy)):
            put(im, *q, C["w"])
    if orb:
        stamp(im, CLOCK, max(5, min(26, orb[0])), max(5, orb[1]))
    else:
        staff(im, f, people, CLOCK, 25, t + 18, [(214, 160, 66), (150, 100, 40)])


def bladedancer(im, f, people, keys):
    hair = {"human": (0.985, 0.78, 1.65), "sylvan": (0.30, 0.62, 1.05), "winged": (0.11, 0.16, 1.0), "undine": (0.76, 0.5, 1.0), "stonekin": (0.95, 0.5, 1.2)}[people]
    t = top_of(im)

    def fn(x, y, h, s, v, key):
        if key:
            return None
        head = y < t + 11
        if people == "human" and h < 0.13 and s > 0.3 and v < 0.52 and (head or f in BACK):
            return rgb(hair[0], hair[1], v * hair[2])
        if people == "sylvan" and 0.1 < h < 0.2 and s > 0.3 and v < 0.75 and (head or f in BACK):
            return rgb(hair[0], hair[1], v * hair[2])
        if people == "undine" and 0.36 < h < 0.62 and y < t + (6 if f in FRONT else 14) and not key:
            return rgb(hair[0], hair[1], v)
        if s < 0.32 and v > 0.28 and y >= t + 9 and not (people == "winged" and x < 13) and not (people == "stonekin" and v < 0.45):
            return rgb(0.11, 0.55, v * 1.05)  # armatura -> sete dorate
        if 0.44 < h < 0.58 and s > 0.3 and v > 0.5 and not (people == "undine" and y < t + 14):
            return rgb(0.92, 0.45, v)  # rune della lama -> rosa
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    # Dietro: coda di capelli e nastro di seta che seguono il giro.
    back = Image.new("RGBA", im.size, (0, 0, 0, 0))
    lock = [rgb(hair[0], hair[1], v) for v in ((0.34, 0.55, 0.78, 0.92) if people != "winged" else (0.5, 0.7, 0.88, 0.98))]
    if people == "stonekin":
        lock = [(94, 24, 44), (160, 40, 62), (220, 74, 92), (252, 150, 150)]
    d = -1 if f in FRONT else 1
    if people != "winged":
        tail = {}
        for i in range(13):  # la coda si assottiglia e ondeggia
            x = 16 + d * (5 + min(6, i * 3 // 4)) + round(1.0 * math.sin(i * 0.55 + f * 1.5))
            r = 2 if i < 7 else 1 if i < 11 else 0
            for q in range(-r, r + 1):
                tail[(x + q, t + 4 + i)] = lock[max(0, min(3, 2 - q * -d - (i > 8)))]
        for (x, y) in tail:
            for ex, ey in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if (x + ex, y + ey) not in tail:
                    put(back, x + ex, y + ey, C["k"])
        for (x, y), c in tail.items():
            put(back, x, y, c)
    for i in range(11):
        x = 16 - d * (5 + i * 3 // 4)
        y = t + 16 + round(2.0 * math.sin(i * 0.5 + f * 1.3)) + i // 4
        for dy, c in ((-1, "Q"), (0, "p"), (1, "P"), (2, "Q")):
            put(back, x, y + dy, C[c])
    back.alpha_composite(im)
    im.paste(back)
    if f in FRONT and people == "human":  # ciocche lunghe ai lati del viso
        for y in range(t + 6, t + 14):
            for x, c in ((12, 2), (13, 1), (22, 1)):
                if y < t + 12 or x == 12:
                    put(im, x, y, lock[c])
            put(im, 11, y, C["k"])
        put(im, 12, t + 14, C["k"])
    # Diadema.
    if f in FRONT and people != "stonekin":
        row = t + (5 if people != "sylvan" else 6)
        for x in range(12, 22):
            p = im.getpixel((x, row))
            if p[3] and sum(p[:3]) > 60:
                put(im, x, row, C["g"] if x < 18 else C["G"])
        put(im, 18, row, C["p"])
        put(im, 18, row + 1, C["P"])
    x, y = (25, t + 19) if f in FRONT else (6, t + 19)
    if f == 4:
        x, y = 26, t + 16
    stamp(im, SABER, x + (1 if f in FRONT else -1), y - 6, flip=f in BACK)
    fist(im, x, y, people)


def berserker(im, f, people, keys):
    t = top_of(im)

    def fn(x, y, h, s, v, key):
        if key:
            return None
        if people == "winged" and x < 12 and y < t + 15:
            return None
        if s < 0.42 and v > 0.13:
            return rgb(0.06, 0.52, min(0.75, v * 0.95))  # ferro -> pelliccia e cuoio
        return None

    recolour(im, fn, keys)
    if f == KO:
        # Il cappuccio di lupo resta in testa anche a terra, col muso all'insù.
        x0, y0, _, y1 = im.getbbox()
        head = Image.new("RGBA", (CELL, CELL), (0, 0, 0, 0))
        stamp(head, WOLF, 16, 16)
        head = head.rotate(90)
        box = head.getbbox()
        head = head.crop(box)
        x, y = max(0, x0 + (5 if people == "winged" else 0) - 1), max(0, min(CELL - head.height, (y0 + y1) // 2 - head.height // 2 + 1))
        if people != "winged":
            im.paste((0, 0, 0, 0), (x0, 0, x + head.width - 2, CELL))
        im.alpha_composite(head, (x, y))
        return
    if f in FRONT:  # petto nudo e fascia della squadra di traverso, come nel ritratto
        light, dark = FLESH[people]
        deep = tuple(int(v * 0.62) for v in dark)
        t0, t = t, t - (3 if f in (7, 8) else 0)  # camminando è più basso: le gambe restano scoperte
        for y in range(t + 16, t + 25):
            half = 5 if y < t + 22 else 4
            for x in range(16 - half, 17 + half):
                if x in (16 - half, 16 + half):
                    put(im, x, y, C["k"])
                    continue
                c = light if x < 17 else dark
                if y == t + 20 and x not in (16,) or x == 16 and y > t + 18 or x == 15 + half:
                    c = dark if x < 16 else deep
                put(im, x, y, c)
        for i in range(9):
            x = 12 + i
            y = t + 17 + (i * 3) // 4
            for dy, c in ((-1, C["k"]), (0, keys[3]), (1, keys[2]), (2, keys[1]), (3, C["k"])):
                put(im, x, y + dy, c)
        for x in range(12, 21):  # cintura di cuoio, con la fibbia
            put(im, x, t + 24, C["g"] if x in (15, 16) else (120, 72, 40) if x < 17 else (84, 48, 28))
            put(im, x, t + 25, C["G"] if x in (15, 16) else C["k"])
        for x in range(13, 20):  # e il drappo sotto
            for y in (t + 26, t + 27):
                if im.getpixel((x, min(31, y)))[3]:
                    put(im, x, y, keys[3 if x < 16 else 2 if x < 18 else 1])
        t = t0
    stamp(im, FUR, 16, t + 15)
    # Via le corna: al loro posto la testa del lupo.
    for y in range(0, t + 5):
        for x in range(8 if people != "winged" else 13, 24):
            im.putpixel((x, y), (0, 0, 0, 0))
    if f in FRONT:
        stamp(im, BEARD, 18, t + 15)
        stamp(im, WOLF, 17, max(6, t + 6))
    else:
        stamp(im, WOLF_BACK, 16, max(6, t + 7))
    if f == 4:  # il colpo: l'ascia passa davanti
        staff(im, f, people, AXE, 24, t + 22, up=6)
    else:
        staff(im, f, people, AXE, 6 if f in FRONT else 25, t + 19, up=7, ground=t + 27)


def engineer(im, f, people, keys):
    t = top_of(im)

    def fn(x, y, h, s, v, key):
        if key:
            return None
        if f != KO and is_goggle(people, x, y, h, s, v, t):
            return (100, 228, 184) if v < 0.95 else (214, 255, 236)  # lenti verdi
        if people in ("human", "winged") and (y < t + 7 or f in BACK and y < t + 12) and h < 0.12 and s > 0.4 and v < 0.7:
            return rgb(0.045, 0.78, v * 1.12) if people == "human" else rgb(0.115, 0.68, min(1, v * 1.75))
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    x, y = hand(people, f)
    if f in FRONT:
        stamp(im, BOILER, 6, t + 14, behind=True)
        px, py = 5, t + 7
    else:
        stamp(im, BOILER, 16, t + 15)
        px, py = 14, t + 8
    for i, (dx, dy) in enumerate(((0, 0), (-1, -2), (1, -3 - f % 2))):  # sbuffi
        for ex, ey, c in ((0, 0, "w"), (1, 0, "s"), (0, 1, "s"), (1, 1, "S")):
            q = (px + dx + ex, py - 1 + dy + ey - f % 2)
            if 0 <= q[0] < CELL and 0 <= q[1] < CELL and not im.getpixel(q)[3]:
                put(im, *q, C[c])
    if f in FRONT and people != "stonekin":
        stamp(im, ["kkkkkkkk", "kbosooSk", "kkkkkkkk"], 16, t + 21)
    if f == 4:
        x, y = x + 2, y - 1
    stamp(im, WRENCH, min(28, x + 1), y - 5)
    fist(im, min(28, x + 1), y, people, [(164, 106, 62), (104, 62, 36)])


STORM = {"human": [(84, 92, 136), (140, 152, 192), (188, 200, 228), (228, 236, 250), (255, 255, 255)], "sylvan": [(84, 78, 34), (128, 120, 48), (172, 162, 72), (212, 204, 112), (244, 238, 168)],
         "stonekin": [(20, 60, 140), (44, 116, 208), (92, 176, 244), (164, 224, 252), (255, 255, 255)], "winged": [(84, 90, 120), (136, 144, 172), (184, 192, 212), (224, 230, 240), (255, 255, 255)],
         "undine": [(60, 120, 128), (108, 172, 172), (156, 216, 208), (204, 244, 232), (255, 255, 255)]}


def stormcaller(im, f, people, keys):
    if f != KO and people == "human":
        lower_head(im, f, 3, 4)
    t = top_of(im)
    ramp = STORM[people]

    def fn(x, y, h, s, v, key):
        if key:
            return None
        hairy = {"human": is_brown(h, s, v), "winged": is_brown(h, s, v), "sylvan": 0.2 < h < 0.42 and s > 0.3, "undine": 0.4 < h < 0.56 and v < 0.75, "stonekin": False}[people]
        if hairy and (y < t + 13 if f != KO else x < 13):
            return tone(ramp, v, 0.10, 0.75)
        if y >= t + 13 and h < 0.12 and s > 0.45 and v < 0.62:
            return rgb(0.64, 0.34, v * 0.95)  # cuoio -> grigio tempesta
        if y >= t + 13 and (0.2 < h < 0.45 or 0.8 < h < 0.95) and s > 0.3:
            return rgb(0.14, 0.75, max(0.7, v))
        return None

    recolour(im, fn, keys)
    if f == KO:
        return
    # Chioma ritta: ciocche all'indietro e in alto, frangia sugli occhi.
    xs = [x for x in range(9, 24) if im.getpixel((x, t + 6))[3]]
    if people == "winged":
        xs = [x for x in xs if 10 <= x <= 22]
    x0, w = xs[0], xs[-1] - xs[0]
    sway = 0.03 * (f % 2)
    if f in FRONT:
        sp = [([(.30, .60), (.04, .58), (-.26, .78 + sway)], [.30, .22, .05]), ([(.32, .44), (0, .28), (-.34, .34 - sway)], [.32, .25, .05]), ([(.40, .36), (.12, .06), (-.14, -.12 - sway)], [.34, .26, .05]),
              ([(.55, .34), (.42, .02), (.30, -.24 + sway)], [.34, .26, .05]), ([(.68, .34), (.72, .04), (.70, -.20 - sway)], [.32, .24, .05]), ([(.80, .38), (.96, .16), (1.08, -.06)], [.26, .20, .05]),
              ([(.24, .34), (.12, .52), (.10, .80)], [.24, .18, .06]), ([(.46, .30), (.40, .44), (.36, .58)], [.26, .20, .06]), ([(.68, .30), (.66, .42), (.62, .55)], [.24, .18, .06]), ([(.88, .34), (.94, .46), (.94, .60)], [.18, .13, .06])]
    else:
        sp = [([(.30, .70), (.02, .74), (-.24, .92 + sway)], [.36, .26, .05]), ([(.30, .50), (0, .40), (-.32, .44)], [.38, .28, .05]), ([(.36, .40), (.12, .10), (-.12, -.10 - sway)], [.38, .28, .05]), ([(.52, .40), (.46, .04), (.40, -.22 + sway)], [.38, .28, .05]),
              ([(.68, .42), (.80, .08), (.92, -.14)], [.36, .26, .05]), ([(.74, .54), (1.02, .40), (1.26, .42)], [.34, .26, .05]), ([(.70, .70), (.98, .74), (1.16, .94 - sway)], [.34, .24, .05]),
              ([(.40, .56), (.36, .88), (.34, 1.14)], [.44, .32, .06]), ([(.62, .56), (.64, .86), (.66, 1.08)], [.42, .30, .06])]
    crown(im, f, people, ramp, sp, (x0, max(2.4, t - 0.6), w, 9.6 if f in FRONT else 12.5))
    x, y = hand(people, f)
    staff(im, f, people, FORK, max(24, x + 1), y, up=11)
    for i, (dx, dy) in enumerate(((-5, -13), (4, -9), (3, -17), (-4, -6))):  # scintille
        q = (max(24, x + 1) + dx, y + dy + (f + i) % 3)
        if (f + i) % 2 == 0 and 0 <= q[0] < CELL and 0 <= q[1] < CELL and not im.getpixel(q)[3]:
            put(im, *q, C["y"])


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
        # Benda viola sugli occhi, con l'occhio d'oro, e il capo che scende.
        xs = [x for x in range(11, 23) if im.getpixel((x, t + 10))[3] and sum(im.getpixel((x, t + 10))[:3]) > 90]
        for x in xs:
            put(im, x, t + 9, C["v"] if x < 17 else C["V"])
            put(im, x, t + 10, C["V"] if x < 17 else C["U"])
        for x, y, c in ((16, 9, "g"), (17, 9, "w"), (18, 9, "g"), (17, 10, "g")):
            put(im, x, t + y, C[c])
        put(im, 16, t + 2, C["g"])  # mezzaluna sul cappuccio
        put(im, 15, t + 3, C["g"])
        put(im, 16, t + 4, C["G"])
    staff(im, f, people, EYE, 25, t + 18, [(240, 190, 90), (170, 110, 48)])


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
