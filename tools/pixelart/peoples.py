"""I ritratti dei quattro popoli non umani, disegnati sui ritratti umani.

Dal ritratto umano restano posa, vestiti e luce; cambiano la carne e quello che
il popolo ha di suo:

  silvani    orecchie lunghe, chiome di foglia, segni verdi sul viso, rametti
  petrigni   pelle di roccia a lastre con crepe, arcata pesante, occhi d'ambra, cristalli
  alati      grandi ali dietro le spalle, ciuffo di piume all'orecchio, chiome chiare
  ondine     pelle verdazzurra con squame, pinne al posto delle orecchie, perle e bolle

Ogni classe ha i suoi punti di riferimento in `FACE` e le sue tinte in `LOOK`,
così i ritratti di uno stesso popolo non si somigliano per forza.
"""

from __future__ import annotations

import math

import numpy as np
from PIL import Image

import brush as B
from brush import Canvas, hsv, hx, rgb

N = 64

# box = (x0, y0, x1, y1). `ear` è l'attacco dell'orecchio in vista, `ear2` quello lontano (se si vede),
# `wear` dice se la testa è coperta: "hood", "helm", "hat" o "bare".
FACE = {
    "vanguard": dict(face=(17, 18, 40, 41), hands=[], hair=("brown", (15, 18, 38, 27)), eyes=(18, 23, 33, 28), ear=(37, 27), wear="helm", brow=(19, 32, 23), chin=(26, 37), hook=(25, 47)),
    "scout": dict(face=(15, 18, 36, 39), hands=[(46, 43, 57, 57)], hair=("brown", [(10, 12), (22, 12), (36, 30), (36, 40), (28, 40), (12, 30), (10, 26)]), eyes=(16, 21, 29, 25), ear=(32, 26), wear="hood", brow=(17, 28, 21), chin=(23, 34), hook=(20, 13)),
    "arcanist": dict(face=(19, 20, 40, 43), hands=[(8, 45, 18, 60)], hair=("brown", (15, 17, 44, 39)), eyes=(21, 25, 33, 30), ear=(36, 29), wear="hat", brow=(22, 32, 24), chin=(27, 37), hook=(36, 15)),
    "mender": dict(face=(12, 14, 30, 39), hands=[(40, 40, 52, 61)], hair=("white", [(9, 15), (15, 12), (21, 13), (28, 19), (34, 29), (35, 37), (30, 42), (24, 38), (19, 41), (15, 41), (9, 33)]), eyes=(15, 20, 28, 26), ear=(31, 25), wear="hood", brow=(16, 27, 20), chin=(20, 34), hook=(20, 11)),
    "runeblade": dict(face=(22, 17, 46, 38), hands=[], hair=("navy", [(16, 2), (52, 2), (52, 30), (39, 30), (37, 32), (24, 32), (16, 26)]), eyes=(24, 20, 36, 26), ear=(41, 24), ear2=(20, 22), wear="bare", brow=(25, 35, 20), chin=(29, 34), hook=(44, 12)),
    "warden": dict(face=(20, 18, 36, 23), hands=[], hair=None, eyes=(22, 20, 35, 22), ear=(40, 22), wear="helm", brow=None, chin=None, hook=(35, 10)),
    "shadowblade": dict(face=(16, 15, 31, 29), hands=[(15, 49, 22, 64), (37, 55, 45, 64)], hair=("brown", (11, 12, 37, 31)), eyes=(18, 20, 30, 25), ear=(34, 24), wear="hood", brow=(19, 29, 21), chin=None, hook=(22, 12)),
    "dragoon": dict(face=(20, 18, 42, 38), hands=[], hair=("brown", (16, 18, 35, 26)), eyes=(21, 22, 34, 27), ear=(41, 23), wear="helm", brow=(23, 33, 23), chin=(27, 36), hook=(36, 10)),
    "bard": dict(face=(15, 17, 37, 43), hands=[(43, 41, 55, 58), (11, 59, 25, 64)], hair=("brown", (8, 13, 44, 35)), eyes=(17, 23, 30, 28), ear=(34, 27), ear2=(13, 25), wear="hat", brow=(18, 29, 22), chin=(23, 37), hook=(18, 9)),
    "alchemist": dict(face=(15, 15, 41, 39), hands=[], hair=("brown", (10, 0, 49, 35)), eyes=(16, 22, 31, 27), ear=(37, 25), ear2=(13, 25), wear="bare", brow=(18, 29, 21), chin=(23, 35), hook=(40, 14)),
    "geomancer": dict(face=(10, 17, 29, 43), hands=[(41, 47, 52, 64)], hair=("brown", (8, 12, 38, 43)), eyes=(11, 23, 25, 28), ear=(29, 27), wear="hood", brow=(12, 23, 23), chin=(17, 36), hook=(15, 11)),
    "summoner": dict(face=(23, 20, 40, 38), hands=[(8, 46, 17, 60)], hair=("sea", [(25, 21), (28, 17), (33, 20), (38, 28), (42, 34), (41, 50), (35, 50), (37, 34), (26, 26), (29, 34), (28, 47), (24, 45)]), eyes=(25, 25, 38, 29), ear=(41, 28), wear="hood", brow=(26, 37, 24), chin=(32, 37), hook=(33, 15)),
}

HAIR = {
    "leaf": hx("0e2410", "1f461c", "356e28", "58983a", "8cc850", "ccf08c"),
    "moss": hx("1c2010", "38401c", "586428", "7e8c38", "acb858", "dce494"),
    "wheat": hx("3c2410", "6e4a1c", "a4782c", "d4a848", "f4d47c", "fff4c0"),
    "autumn": hx("30100c", "601c10", "983418", "cc5c24", "f09048", "ffcc94"),
    "olive": hx("241c0c", "443814", "6c5c20", "948438", "c0b05c", "ece09c"),
    "blossom": hx("401428", "78284c", "b44c74", "e07ca0", "fcb0c4", "ffe4e8"),
    "silver": hx("2c3048", "545a78", "8890ac", "b8c0d4", "e0e6f0", "ffffff"),
    "platinum": hx("4c3c2c", "84705a", "bca888", "e4d4b0", "faf0d4", "ffffff"),
    "gold": hx("4c2810", "8c5418", "c88828", "f0b844", "fce080", "fff8d0"),
    "sky": hx("1c2c4c", "345480", "5c88b4", "8cb8dc", "bce0f4", "f0fcff"),
    "rust": hx("30140c", "602814", "944420", "c46c34", "e89c5c", "fcd4a4"),
    "ink": hx("0c0c18", "1c1c30", "30304c", "4c4c70", "747498", "a8a8c8"),
    "kelp": hx("04201c", "0a3c34", "14604c", "2c8c68", "58b888", "a4e8b8"),
    "abyss": hx("0c1030", "1c2058", "343c8c", "5464bc", "8498e4", "c4d4ff"),
    "coral": hx("480c20", "842038", "c44454", "f07870", "fcac98", "ffe0d0"),
    "violet": hx("1c0c38", "3c1c64", "643494", "9058c4", "bc8cec", "e8d0ff"),
    "foam": hx("1c4450", "3c7880", "6cacac", "9cd8d0", "ccf4e8", "ffffff"),
}

SKINS = {
    "fair": B.SKIN,
    "bark": hx("4c2414", "844428", "b46c40", "d8945c", "f0b884", "ffdcb0"),
    "olive": hx("50401c", "84682c", "b4944c", "d8bc74", "f0dc9c", "fff4c8"),
    "granite": B.STONE,
    "basalt": hx("14161c", "282c36", "40464f", "5c646e", "828a92", "b4bac0"),
    "sandstone": hx("2c2018", "544030", "806850", "a88e70", "ccb494", "ecdcc0"),
    "marble": hx("30323e", "60646e", "9094a0", "b8bcc4", "dcdee2", "fafafa"),
    "slate": B.SLATE,
    "pale": hx("88504c", "c07c70", "e4a894", "f8ccb8", "ffe4d4", "fff6ee"),
    "bronze": hx("3c1810", "703420", "a05838", "c88058", "e4a87c", "fcd0a8"),
    "aqua": B.TEAL,
    "jade": hx("08281c", "12503c", "24805c", "4cb084", "8cdcb0", "d4fce0"),
    "lagoon": hx("082440", "10486c", "2478a0", "4ca8c8", "88d8e4", "d4fcff"),
}

LOOK = {
    "sylvan": {
        "vanguard": ("fair", "leaf", "2ca04c"), "scout": ("bark", "autumn", "5cc83c"), "arcanist": ("olive", "wheat", "3cb464"),
        "mender": ("fair", "blossom", "48b058"), "runeblade": ("fair", "olive", "38b070"), "warden": ("bark", "moss", "8cd838"),
        "shadowblade": ("olive", "leaf", "c8e040"), "dragoon": ("bark", "wheat", "38a878"), "bard": ("fair", "leaf", "48b848"),
        "alchemist": ("bark", "moss", "f0a830"), "geomancer": ("olive", "autumn", "58c040"), "summoner": ("fair", "wheat", "30a870"),
        "ascetic": ("bark", "leaf", "58c040"), "necromancer": ("olive", "moss", "b4fc60"), "chronomancer": ("fair", "blossom", "e0a828"),
        "bladedancer": ("fair", "leaf", "e0588c"), "berserker": ("bark", "autumn", "f0b028"), "engineer": ("olive", "wheat", "48b870"),
        "stormcaller": ("fair", "olive", "f0e04c"), "oracle": ("bark", "blossom", "ffffff"),
    },
    "stonekin": {
        "vanguard": ("granite", "basalt", "fcb430"), "scout": ("sandstone", "rust", "fc9c28"), "arcanist": ("slate", "amethyst", "fcd040"),
        "mender": ("marble", "quartz", "fcb040"), "runeblade": ("granite", "ruby", "ff7030"), "warden": ("basalt", "basalt", "ff8c28"),
        "shadowblade": ("basalt", "ink", "ff5c3c"), "dragoon": ("sandstone", "basalt", "fcc038"), "bard": ("granite", "topaz", "fcb838"),
        "alchemist": ("granite", "emerald", "fca428"), "geomancer": ("sandstone", "moss", "a4e848"), "summoner": ("marble", "topaz", "4cd0fc"),
        "ascetic": ("sandstone", "topaz", "fcb430"), "necromancer": ("basalt", "emerald", "8cfc8c"), "chronomancer": ("marble", "topaz", "fcd040"),
        "bladedancer": ("granite", "ruby", "fc7ca0"), "berserker": ("basalt", "rust", "ff6c28"), "engineer": ("granite", "topaz", "fca428"),
        "stormcaller": ("slate", "sapphire", "fcf060"), "oracle": ("marble", "amethyst", "ffffff"),
    },
    "winged": {
        "vanguard": ("pale", "gold", "3c90e0"), "scout": ("bronze", "platinum", "e8a828"), "arcanist": ("pale", "sky", "9068e0"),
        "mender": ("bronze", "silver", "4ca0e8"), "runeblade": ("pale", "silver", "e0a028"), "warden": ("bronze", "silver", "60c8fc"),
        "shadowblade": ("pale", "ink", "e85848"), "dragoon": ("bronze", "gold", "38a8d8"), "bard": ("pale", "rust", "38a068"),
        "alchemist": ("bronze", "platinum", "50b8e0"), "geomancer": ("pale", "gold", "60a838"), "summoner": ("pale", "platinum", "b070e8"),
        "ascetic": ("bronze", "gold", "3c9ce0"), "necromancer": ("pale", "ink", "78e878"), "chronomancer": ("pale", "gold", "e0a028"),
        "bladedancer": ("bronze", "platinum", "38b0a0"), "berserker": ("pale", "rust", "f0a828"), "engineer": ("pale", "gold", "38a868"),
        "stormcaller": ("bronze", "silver", "f8dc40"), "oracle": ("pale", "platinum", "ffffff"),
    },
    "undine": {
        "vanguard": ("aqua", "kelp", "fcd848"), "scout": ("jade", "coral", "fce060"), "arcanist": ("lagoon", "violet", "fcf080"),
        "mender": ("aqua", "foam", "7c4ce0"), "runeblade": ("lagoon", "coral", "fcd040"), "warden": ("jade", "kelp", "fcec5c"),
        "shadowblade": ("lagoon", "abyss", "a0fc80"), "dragoon": ("jade", "abyss", "fcb83c"), "bard": ("aqua", "coral", "6838c8"),
        "alchemist": ("jade", "violet", "fce060"), "geomancer": ("aqua", "kelp", "f8a040"), "summoner": ("lagoon", "foam", "e878d0"),
        "ascetic": ("aqua", "coral", "fcd848"), "necromancer": ("lagoon", "abyss", "a0fc80"), "chronomancer": ("jade", "foam", "fcb83c"),
        "bladedancer": ("aqua", "violet", "fce060"), "berserker": ("jade", "coral", "fcec5c"), "engineer": ("lagoon", "kelp", "fca040"),
        "stormcaller": ("aqua", "foam", "fcf080"), "oracle": ("jade", "violet", "ffffff"),
    },
}

CRYSTAL = {
    "amethyst": hx("241040", "482478", "7c48b8", "ac7ce4", "d8b4fc", "ffffff"), "ruby": hx("3c0414", "780c24", "c0203c", "f04c5c", "fc9c98", "ffffff"),
    "quartz": hx("50486c", "8880a8", "b8b4d4", "dcdcf0", "f4f4fc", "ffffff"), "topaz": hx("4c2004", "985010", "dc8c1c", "fcc040", "fce890", "ffffff"),
    "emerald": hx("042818", "0c5434", "189458", "48cc84", "98f4b8", "ffffff"), "sapphire": hx("081c4c", "14408c", "2c74d0", "5cb0f4", "a4e0fc", "ffffff"),
    "rust": hx("30140c", "602814", "944420", "c46c34", "e89c5c", "fcd4a4"), "basalt": B.SLATE, "ink": HAIR["ink"], "moss": HAIR["moss"],
}


def lum(a):
    return a[..., 0] * 0.3 + a[..., 1] * 0.59 + a[..., 2] * 0.11


def planes(a):
    """Tinta, saturazione e valore di tutta l'immagine."""
    f = a / 255.0
    mx, mn = f.max(2), f.min(2)
    d = mx - mn
    h = np.zeros(mx.shape)
    r, g, b = f[..., 0], f[..., 1], f[..., 2]
    nz = d > 1e-9
    i = nz & (mx == r)
    h[i] = ((g - b)[i] / d[i]) % 6
    i = nz & (mx == g) & (mx != r)
    h[i] = (b - r)[i] / d[i] + 2
    i = nz & (mx == b) & (mx != r) & (mx != g)
    h[i] = (r - g)[i] / d[i] + 4
    return h / 6, np.where(mx > 0, d / np.maximum(mx, 1e-9), 0), mx


def box(b):
    m = np.zeros((N, N), bool)
    m[b[1]:b[3], b[0]:b[2]] = True
    return m


def area(shape):
    if isinstance(shape, tuple):
        return box(shape)
    c = Canvas(N)
    return c.low(c.poly_m(shape).astype(float)) >= 0.5


def background(im):
    """Sfondo: blu notte collegato ai bordi, più le sacche chiuse dello stesso colore."""
    a = np.asarray(im.convert("RGB"), int)
    ref = a[3, 62]
    near = np.abs(a - ref).sum(2) <= 34
    from scipy import ndimage
    lab, n = ndimage.label(near)
    keep = np.zeros((N, N), bool)
    for i in range(1, n + 1):
        part = lab == i
        edge = part[0].any() or part[:, 0].any() or part[:, -1].any()
        if edge or part.sum() > 30:
            keep |= part
    return keep


MOUTH = {"runeblade": [(27, 30), (28, 30), (29, 30)]}


def tint(c, mask, ramp, lo=None, hi=None, gamma=1.0):
    """Porta i toni dei pixel della maschera sulla rampa, dal più scuro al più chiaro."""
    if not mask.any():
        return
    l = lum(c.a)[mask]
    lo = np.percentile(l, 4) if lo is None else lo
    hi = np.percentile(l, 98) if hi is None else hi
    t = np.clip((l - lo) / max(1.0, hi - lo), 0, 1) ** gamma * (len(ramp) - 1)
    r = np.array(ramp, float)
    i = np.clip(np.round(t * 2) / 2, 0, len(ramp) - 1)  # mezzi toni: pochi colori
    j = np.floor(i).astype(int)
    k = np.minimum(j + 1, len(ramp) - 1)
    f = (i - j)[:, None]
    c.a[mask] = (r[j] * (1 - f) + r[k] * f + 0.5).astype(int)


class Subject:
    """Un ritratto umano aperto: tela, maschere e punti di riferimento."""

    def __init__(self, cls, im, face=None):
        self.cls, self.f = cls, face or FACE[cls]
        self.bg = self.f["bg"] if "bg" in self.f else background(im)
        self.c = Canvas(N, im, free=self.bg)
        a = self.c.a
        h, s, v = planes(a)
        f = self.f
        flesh = ((h < 0.078) | (h > 0.965)) & (s > 0.14) & (s < 0.66) & (v > 0.68)
        flesh |= ((h < 0.047) | (h > 0.965)) & (s > 0.3) & (s < 0.8) & (v > 0.40)  # le ombre fra le dita
        if "hair_mask" in f:
            flesh &= ~f["hair_mask"]
        self.skin = flesh & (box(f["face"]) | np.any([box(b) for b in f["hands"]] or [np.zeros((N, N), bool)], axis=0)) & ~self.bg
        if "skin_mask" in f:
            self.skin = f["skin_mask"]
        self.head = self.skin & box(f["face"])
        self.hair = np.zeros((N, N), bool)
        if f["hair"]:
            kind, where = f["hair"]
            w = (area(where) if where else np.ones((N, N), bool)) & ~self.bg & ~self.skin
            l = lum(a)
            if kind == "brown":
                self.hair = w & ((h < 0.12) | (h > 0.94)) & (v < 0.66) & (s > 0.12) & (l > 14)
            elif kind == "white":
                self.hair = w & (s < 0.24) & (l > 40)
            elif kind == "navy":
                self.hair = w & (h > 0.52) & (h < 0.75) & (v > 0.12) & (v < 0.92) & (l > 16)
            elif kind == "sea":
                self.hair = w & (h > 0.5) & (h < 0.7) & (s > 0.5) & (v > 0.16) & ~box(f["eyes"])
            elif kind == "mask":
                self.hair = f["hair_mask"] & ~self.bg & ~self.skin & (l > 14)
        e = box(f["eyes"]) & ~self.skin
        self.iris = e & (s > 0.42) & (v > 0.25) & (h > 0.28) & (h < 0.80)
        self.white = e & (s < 0.25) & (v > 0.6)
        if f.get("blind"):  # occhi bendati
            self.iris, self.white = self.iris & False, self.white & False
        self.gold = (h > 0.065) & (h < 0.125) & (s > 0.36) & (v > 0.42) & ~self.skin & ~self.hair & ~self.bg

    def eyes(self, color):
        """Iride: tono scuro sopra, chiaro sotto."""
        a = self.c.a
        base = tuple(int(color[i:i + 2], 16) for i in (0, 2, 4))
        for y, x in zip(*np.nonzero(self.iris)):
            above = y > 0 and self.iris[y - 1, x]
            a[y, x] = base if above else tuple(int(q * 0.58) for q in base)

    def level(self):
        """Luminosità della pelle originale: guance, ombre, bocca."""
        return lum(self.c.a)


# ------------------------------------------------------------------ silvani


def leaf(c, x, y, ang, ln, ramp=B.LEAF, **k):
    dx, dy = math.cos(ang), math.sin(ang)
    px, py = -dy, dx
    w = ln * 0.30
    c.blob([(x, y), (x + dx * ln * .35 + px * w, y + dy * ln * .35 + py * w), (x + dx * ln * .7 + px * w * .7, y + dy * ln * .7 + py * w * .7),
            (x + dx * ln, y + dy * ln), (x + dx * ln * .7 - px * w * .7, y + dy * ln * .7 - py * w * .7), (x + dx * ln * .35 - px * w, y + dy * ln * .35 - py * w)],
           ramp, depth=1.6, **k)


def long_ear(c, x, y, skin, ln=17, ang=-0.62, w=6.2, far=False):
    """Orecchio da elfo: foglia di pelle con la conca in ombra."""
    dx, dy = math.cos(ang), math.sin(ang)
    px, py = -dy, dx
    P = lambda t, o: (x + dx * ln * t + px * w * o, y + dy * ln * t + py * w * o)  # noqa: E731
    c.blob([P(-.06, .10), P(.12, .52), P(.40, .46), P(.72, .20), P(1.0, -.06), P(.70, -.28), P(.38, -.46), P(.10, -.42)], skin, depth=2.6, lift=0.10)
    if not far:
        c.blob([P(.12, .16), P(.36, .22), P(.72, .02), P(.40, -.14), P(.16, -.12)], skin[:4], depth=2.0, lift=-0.06, line=None)


def sylvan(s, look):
    c, f = s.c, s.f
    skin, hair, eye = SKINS[look[0]], HAIR[look[1]], look[2]
    tint(c, s.skin, skin, 60, 234)
    tint(c, s.hair, hair)
    s.eyes(eye)
    if f["chin"]:  # due foglie dipinte sotto l'occhio vicino
        cx, cy = f["eyes"][2] - 5, f["eyes"][3]
        for dx, dy, t in ((0, 0, 3), (1, 1, 2), (3, 0, 3), (2, 1, 2), (1, 2, 3)):
            if s.head[min(63, cy + dy), min(63, cx + dx)]:
                c.a[cy + dy, cx + dx] = B.LEAF[t]
    if "ear2" in f:
        x, y = f["ear2"]
        long_ear(c, x + 2, y + 1, skin, ln=10, ang=math.pi + 0.55, w=4.4, far=True)
    x, y = f["ear"]
    long_ear(c, x, y, skin)
    # Rametto al fermaglio della stoffa o dei capelli: ogni classe ha il suo.
    x, y = f["hook"]
    if f["wear"] == "helm":
        x, y = f["ear"][0] + 2, f["ear"][1] - 6
    sprig = sum(map(ord, s.cls)) % 4
    ramp = {"autumn": hx("3c140c", "7c2c10", "c05018", "ec8428", "fcc05c", "ffeca8"), "wheat": B.LEAF}.get(look[1], B.LEAF)
    if sprig == 0:  # agrifoglio
        for a, ln in ((-2.75, 7), (-0.45, 7.5), (-1.55, 6.5)):
            leaf(c, x, y, a, ln, ramp)
        c.oval(x + .5, y + .5, 1.6, 1.6, B.RED)
    elif sprig == 1:  # tralcio di edera lungo il bordo
        for i, a in enumerate((-2.2, -0.9, -2.6, -0.2)):
            leaf(c, x + (i - 1) * 2.6, y + (i - 1) * 1.6, a, 5.5 + (i % 2), ramp)
    elif sprig == 2:  # fiore a cinque petali
        for i in range(5):
            a = i * 2 * math.pi / 5 - 1.57
            c.oval(x + 2.5 * math.cos(a) + .5, y + 2.5 * math.sin(a) + .5, 1.7, 1.7, B.ROSE if look[1] != "blossom" else B.WHITE, line=i == 0 or "soft")
        c.oval(x + .5, y + .5, 1.3, 1.3, B.GOLD, line=None)
        leaf(c, x + 3, y + 2, 0.3, 6, ramp)
    else:  # due foglie lunghe a mo' di penne
        leaf(c, x, y, -0.75, 10, ramp)
        leaf(c, x - 1, y - 1, -1.35, 9, ramp)
        c.oval(x + .3, y + .6, 1.4, 1.4, B.GOLD)


# ------------------------------------------------------------------ petrigni


def facets(c, mask, ramp, seed, cell=4.4):
    """Riempie la maschera di lastre: ogni cella ha la sua inclinazione, i bordi sono crepe."""
    if not mask.any():
        return
    rng = np.random.default_rng(seed)
    ys, xs = np.nonzero(mask)
    k = max(3, int(len(ys) / (cell * cell)))
    pts = np.array([(xs[i] + rng.random(), ys[i] + rng.random()) for i in rng.choice(len(ys), k, replace=False)])
    d = np.hypot(xs[:, None] - pts[:, 0], ys[:, None] - pts[:, 1])
    o = np.argsort(d, 1)
    near, gap = o[:, 0], np.take_along_axis(d, o[:, 1:2], 1)[:, 0] - np.take_along_axis(d, o[:, :1], 1)[:, 0]
    x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
    base = 3.4 - 1.7 * (pts[:, 0] - x0) / (x1 - x0) - 1.0 * (pts[:, 1] - y0) / (y1 - y0) + rng.uniform(-0.9, 0.9, k)
    for i, (y, x) in enumerate(zip(ys, xs)):
        px, py = pts[near[i]]
        t = base[near[i]] + (0.9 if (x - px) + (y - py) < -1.6 else -0.5 if (x - px) + (y - py) > 2.2 else 0)
        if gap[i] < 0.75:
            t = 0.6
        c.a[y, x] = ramp[int(np.clip(round(t), 0, len(ramp) - 1))]


def shard(c, x, y, ang, ln, w, ramp, **k):
    """Cristallo a punta: faccia in luce, faccia in ombra e uno spigolo bianco."""
    dx, dy = math.cos(ang), math.sin(ang)
    px, py = -dy, dx
    P = lambda t, o: (x + dx * ln * t + px * w * o, y + dy * ln * t + py * w * o)  # noqa: E731
    side = 1 if px * -0.52 + py * -0.62 > 0 else -1
    m = c.poly([P(0, -.40), P(.38, -.5), P(1.08, 0), P(.38, .5), P(0, .40)], [ramp[2]] * 2, depth=1, **k)
    c.poly([P(-.1, .05 * side), P(.38, .05 * side), P(1.1, 0), P(.38, .6 * side), P(-.1, .6 * side)], [ramp[4]] * 2, depth=1, line=None, clip=m)
    c.poly([P(-.1, -.28 * side), P(.4, -.28 * side), P(.85, 0), P(.38, -.6 * side), P(-.1, -.6 * side)], [ramp[1]] * 2, depth=1, line=None, clip=m)
    q = P(.62, .16 * side)
    c.px([(int(q[0]), int(q[1]))], ramp[5], m)


def stonekin(s, look, seed):
    c, f = s.c, s.f
    skin, eye = SKINS[look[0]], look[2]
    cr = CRYSTAL[look[1]]
    l = lum(c.a).copy()
    hands = s.skin & ~s.head
    dark = tuple(skin[0])
    # Carne di roccia: tono pieno, spigoli e crepe.
    tint(c, s.skin, skin, 50, 224, 1.25)
    facets(c, hands, skin, seed + 5, 3.6)
    if s.hair.any():
        rock = cr if f["wear"] != "bare" else SKINS["basalt"] if s.cls == "runeblade" else SKINS["slate"]
        facets(c, s.hair | (s.head & grow_n(s.hair, 1) & (l < 190)), rock, seed, 5.0 if f["wear"] == "bare" else 3.8)
    x0, y0, x1, y1 = f["eyes"]
    # Occhi: orbita scura e brace.
    glow = tuple(int(eye[i:i + 2], 16) for i in (0, 2, 4))
    for y, x in zip(*np.nonzero(s.iris | s.white)):
        c.a[y, x] = dark
    hot = tuple(min(255, int(q * 0.5 + 140)) for q in glow)
    ys, xs = np.nonzero(s.iris | s.white)
    if len(ys):
        cut = (xs.min() + xs.max()) / 2
        for side in (xs <= cut, xs > cut):
            if side.any():
                X, Y = xs[side], ys[side]
                row = int(np.median(Y))
                for x in range(X.min(), X.max() + 1):
                    c.a[row, x] = glow
                    if row + 1 < y1 and (row + 1) in Y:
                        c.a[row + 1, x] = tuple(int(q * 0.62) for q in glow)
                c.a[row, (X.min() + X.max()) // 2] = hot
    if f["brow"]:
        bx0, bx1, by = f["brow"]
        for x in range(bx0 - 1, bx1 + 1):  # arcata pesante, in luce sopra e in ombra sotto
            for y, t in ((by - 2, 3), (by - 1, 4), (by, 0)):
                if s.head[y, x] or s.hair[y, x] and y >= by - 1:
                    c.a[y, x] = skin[t]
    if f["chin"]:
        cx, cy = f["chin"]
        ex = x1 - 4
        put = lambda x, y, t: c.a.__setitem__((y, x), skin[t]) if 0 <= x < N and 0 <= y < N and s.head[y, x] else None  # noqa: E731
        bright = s.head & (l > 188)
        # Tre lastre: guancia in luce, tempia e mascella in ombra.
        for y, x in zip(*np.nonzero(bright)):
            if y >= y1 - 1:
                k = (x - ex) + (y - y1) * 0.55
                c.a[y, x] = skin[4 if k < -4 else 3 if k < 0 else 2]
                if y >= cy - 2:
                    c.a[y, x] = skin[3 if x < cx else 2]
        for i, (dx, dy) in enumerate(((0, 0), (0, 1), (-1, 2), (-1, 3), (0, 4), (-1, 5), (-2, 6), (-2, 7))):  # la crepa grande
            put(ex + dx, y1 + dy, 0)
            put(ex + dx - 1, y1 + dy, 5 if i % 3 else 4)
        put(ex - 2, y1 + 3, 0); put(ex - 3, y1 + 4, 0); put(ex + 1, y1 + 4, 0); put(ex + 2, y1 + 5, 0)
        nose = f["eyes"][0] + 3
        for dy in range(0, 3):
            put(nose, y1 - 1 + dy, 5)
            put(nose + 1, y1 - 1 + dy, 2 if dy == 2 else 4)
        for dx in range(-4, 2):  # bocca: una fessura
            put(cx + dx, cy - 4, 0 if dx > -4 else 1)
            put(cx + dx, cy - 3, 4 if dx < 0 else 3)
        for x, y in ((cx - 5, cy - 6), (cx + 3, cy - 2), (cx - 2, cy - 1)):
            put(x, y, 1)
    # Cristalli e sporgenze.
    x, y = f["ear"]
    gem = cr if look[1] in ("amethyst", "ruby", "quartz", "topaz", "emerald", "sapphire") else CRYSTAL["topaz" if look[0] != "sandstone" else "ruby"]
    if f["wear"] == "bare":
        hx_, hy_ = f["hook"]
        for dx, dy, a, ln, w in ((0, 8, 0.05, 9, 4.6), (-10, -6, -1.50, 9, 5), (1, 4, -0.35, 13, 5.4), (-5, -4, -1.15, 13, 5.4), (-1, 0, -0.78, 18, 6.6)):
            shard(c, hx_ + dx, hy_ + dy, a, ln, w, gem)
    elif f["wear"] == "helm":
        shard(c, x, y + 2, 0.10, 11, 5, gem); shard(c, x - 1, y - 3, -1.05, 12, 5.5, gem); shard(c, x, y, -0.48, 15, 6, gem)
    else:
        shard(c, x, y + 2, 0.15, 9, 4.6, gem); shard(c, x - 1, y - 3, -1.0, 10, 5, gem); shard(c, x, y, -0.42, 13, 5.6, gem)
    if f["brow"]:
        bx = (f["brow"][0] + f["brow"][1]) // 2 - 1
        by = f["brow"][2] - 4
        if f["wear"] in ("hood", "hat", "bare"):
            c.poly([(bx, by - 2.6), (bx + 2.2, by), (bx, by + 2.8), (bx - 2.2, by)], gem, depth=1.6)
            c.px([(bx - 1, by - 1)], (255, 255, 255))


def grow_n(m, n):
    for _ in range(n):
        m = B.grow(m)
    return m


# ------------------------------------------------------------------ alati


def feather_m(c, x, y, ang, ln, w, bend=0.0, tip=.55):
    dx, dy = math.cos(ang), math.sin(ang)
    px, py = -dy, dx
    pts = [(x + dx * ln * t + px * ln * bend * math.sin(math.pi * t), y + dy * ln * t + py * ln * bend * math.sin(math.pi * t)) for t in (0, .33, .66, 1)]
    return c.stroke_m(pts, [w * .7, w, w, w * tip])


def plumes(c, his, ramp, clip=None, lifts=None):
    """Un gruppo di piume: contorno nero attorno a tutte, fili in ombra fra l'una e l'altra."""
    body = c.outline(his, ramp, clip)
    for i, hi in enumerate(his):
        c.part(hi, ramp, depth=2.2, line=tuple(ramp[1]), clip=body, lift=(lifts[i] if lifts else 0) + 0.04)


def wing(c, x, y, side, clip, ramp=B.FEATHER):
    """Ala raccolta dietro la spalla: l'arco sale accanto alla testa, le penne scendono in tre file."""
    arch = B.curve([(x, y), (x + side * 1, y - 16), (x + side * 7, y - 30), (x + side * 15, y - 33), (x + side * 22, y - 27)], closed=False, k=12)
    at = lambda t: arch[int(t * (len(arch) - 1))]  # noqa: E731
    his, lifts = [], []
    for k, ln0, ln1, w, l in ((0.0, 22, 31, 4.9, -0.12), (0.5, 14, 19, 4.7, -0.02), (0.0, 7, 9.5, 4.5, 0.10)):
        for i in range(6):
            t = 0.20 + 0.80 * (i + k) / 5.5
            q = at(t)
            a = math.pi / 2 - side * (0.02 + 0.40 * t)
            his.append(feather_m(c, q[0], q[1], a, ln0 + (ln1 - ln0) * t, w, bend=-0.05 * side, tip=.6))
            lifts.append(l)
    his.append(c.stroke_m(arch, [3.5, 5.0, 5.4, 4.4], smooth=False))
    lifts.append(0.12)
    plumes(c, his, ramp, clip, lifts)


def winged(s, look):
    c, f = s.c, s.f
    skin, hair, eye = SKINS[look[0]], HAIR[look[1]], look[2]
    tint(c, s.skin, skin, 60, 234)
    tint(c, s.hair, hair)
    s.eyes(eye)
    clip = s.bg.copy()
    plum = {"ink": hx("101020", "24243c", "3c3c5c", "5c5c80", "8888ac", "c4c4dc"), "gold": hx("5c4028", "987050", "ccaa80", "ecd4ac", "fcf0d4", "ffffff"),
            "rust": hx("3c2418", "6c4830", "a07850", "ccac84", "ecd8b8", "fff8e8"), "platinum": hx("544c4c", "8c8480", "bcb4ac", "dcd8d0", "f4f2ec", "ffffff")}.get(look[1], B.FEATHER)
    wing(c, 14, 46, -1, clip, plum)
    wing(c, 48, 46, 1, clip, plum)
    x, y = f["ear"]
    q = [feather_m(c, x + 1, y + 1, -0.02, 8, 3.2, tip=.15), feather_m(c, x + 1, y, -0.30, 13, 3.6, tip=.15), feather_m(c, x, y - 1, -0.56, 16, 3.8, tip=.15)]
    plumes(c, [*q, c.stroke_m([(x - 1, y + 2), (x, y - 1), (x + 3, y - 4)], [2.6, 4.2, 3.0])], plum, lifts=[-0.06, 0.02, 0.08, 0.16])


# ------------------------------------------------------------------ ondine


def fin(c, x, y, membrane, spine, ln=15, ang=-0.45, far=False, spread=0.42):
    """Pinna al posto dell'orecchio: tre raggi e una membrana dentellata."""
    rays = [ang - spread * 1.25, ang - spread * .3, ang + spread * .65, ang + spread * 1.6]
    lens = [ln * .92, ln, ln * .84, ln * .58]
    pts = [(x - 1, y - 2)]
    for i, (a, l) in enumerate(zip(rays, lens)):
        pts.append((x + math.cos(a) * l, y + math.sin(a) * l))
        if i < 3:
            m = (a + rays[i + 1]) / 2
            q = (l + lens[i + 1]) / 2 * .74
            pts.append((x + math.cos(m) * q, y + math.sin(m) * q))
    pts.append((x - 1, y + 3))
    m = c.poly(pts, membrane, depth=5, lift=-0.04)
    for a, l in zip(rays, lens):
        c.stroke([(x, y), (x + math.cos(a) * (l - 1.5), y + math.sin(a) * (l - 1.5))], [2.0, 1.1], spine, depth=1.2, line=None, clip=m, lift=0.12)


def undine(s, look, seed):
    c, f = s.c, s.f
    skin, hair, eye = SKINS[look[0]], HAIR[look[1]], look[2]
    l = lum(c.a).copy()
    tint(c, s.skin, skin, 60, 234)
    tint(c, s.hair, hair)
    s.eyes(eye)
    # Squame a scacchi lungo la guancia e la fronte, ai bordi del viso.
    inner = s.head.copy()
    for _ in range(2):
        p = np.pad(inner, 1)
        inner = p[:-2, 1:-1] & p[2:, 1:-1] & p[1:-1, :-2] & p[1:-1, 2:] & inner
    for y, x in zip(*np.nonzero(s.head & ~inner & (l > 190))):
        if (x + y) % 2 == 0 and (y + x // 2) % 3 and x > (f["face"][0] + f["face"][2]) / 2 and y > f["eyes"][3] - 2:
            c.a[y, x] = skin[3]
    mem = {"coral": B.CORAL, "violet": hx("2c0c40", "5c2074", "9848a8", "cc7cd0", "f0b4ec", "ffe8ff"), "kelp": B.CORAL, "abyss": hx("180c48", "382484", "6448c0", "9478e4", "c8b0fc", "f4ecff"),
           "foam": hx("401848", "7c3c84", "b46cb4", "e0a0d4", "fcd0ec", "fff4fc")}[look[1]]
    if "ear2" in f:
        x, y = f["ear2"]
        fin(c, x + 2, y + 1, mem, skin, ln=9, ang=math.pi + 0.4, far=True)
    x, y = f["ear"]
    fin(c, x, y, mem, skin[1:])
    # Perle e bolle.
    pearl = hx("5c6090", "8c90bc", "b4b4d4", "d8d4ea", "f4f0fc", "ffffff")
    if f["wear"] != "helm":
        X, Y = f["hook"]
        for dx, dy, r in ((-5, 2, 1.8), (5, 2, 1.8), (0, 0, 2.6)):
            c.oval(X + dx + .5, Y + dy + .5, r, r, pearl, lift=-0.14)
    rng = np.random.default_rng(seed)
    free = s.bg & (c.m == 0)
    done = 0
    for _ in range(200):
        x, y, r = int(rng.integers(3, 61)), int(rng.integers(3, 44)), int(rng.choice([2, 2, 3]))
        if done >= 6:
            break
        if not free[max(0, y - r - 2):y + r + 3, max(0, x - r - 2):x + r + 3].all():
            continue
        done += 1
        for a in range(24):
            X, Y = round(x + r * math.cos(a * math.pi / 12)), round(y + r * math.sin(a * math.pi / 12))
            if 0 <= X < N and 0 <= Y < N:
                c.a[Y, X] = (84, 160, 208) if X + Y > x + y else (150, 220, 244)
        if r > 1:
            c.a[y - r + 1, x - r + 1 if r > 2 else x] = (240, 252, 255)
        free[max(0, y - r - 4):y + r + 5, max(0, x - r - 4):x + r + 5] = False


def make(people, cls, im, face=None, look=None):
    """Il ritratto umano `im` di classe `cls` -> lo stesso personaggio di un altro popolo."""
    s = Subject(cls, im.convert("RGBA"), face)
    for x, y in MOUTH.get(cls, ()):
        s.c.a[y, x] = (206, 120, 100)
    look = look or LOOK[people][cls]
    seed = sum(map(ord, people + cls))
    if people == "sylvan":
        sylvan(s, look)
    elif people == "stonekin":
        stonekin(s, look, seed)
    elif people == "winged":
        winged(s, look)
    else:
        undine(s, look, seed)
    return s.c.image()
