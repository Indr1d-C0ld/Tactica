"""Fondali della battaglia a 960x540, uno per ambiente, un pixel per pixel.

La mappa è un'isola sospesa: dietro ci sono cielo, astri, monti lontani e un
mare di nuvole. Le nuvole sono mucchi di sfere illuminate dalla stessa parte
del terreno (sinistra); i passaggi di tono usano un retino ordinato, mai
sfumature continue.

  python3 tools/pixelart/backdrop.py [ambiente ...]
"""

from __future__ import annotations

import sys
from pathlib import Path

import numpy as np
from PIL import Image

W, H = 960, 540
OUT = Path(__file__).resolve().parents[2] / "client" / "assets"
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0 + 1 / 32
DITHER = np.tile(BAYER, (H // 4 + 1, W // 4))[:H, :W]


def cols(*c: int) -> np.ndarray:
    return np.array([[(v >> 16) & 255, (v >> 8) & 255, v & 255] for v in c], dtype=np.uint8)


# sky: dall'alto all'orizzonte. cloud: ombra -> luce. ridge: creste (lontane -> vicine).
MOODS = {
    "meadow": dict(sky=cols(0x2A5FA8, 0x3E7DC0, 0x5B9BD2, 0x82B8DF, 0xACD3E8, 0xD3E8EA, 0xF3F0DC),
                   cloud=cols(0x7E9CC8, 0x9DB8D8, 0xBCD3E5, 0xDAE8EE, 0xF2F5F0, 0xFFFDF2),
                   ridge=[cols(0x86A9CC, 0x9ABAD6, 0xB2CCE0), cols(0x5F8CB4, 0x769FC0, 0x92B5CE)], sun=(770, 96, 26, 0xFFF6D0), snow=True),
    "marsh": dict(sky=cols(0x14303C, 0x1D4450, 0x2A5B62, 0x3D7673, 0x5B9383, 0x86B193, 0xB7CDA2),
                  cloud=cols(0x24474F, 0x33605F, 0x497B71, 0x679682, 0x8DB295, 0xB9CFAC),
                  ridge=[cols(0x3A6A6C, 0x477B78, 0x588C83), cols(0x275056, 0x315F62, 0x3D6F6D)], sun=(170, 90, 22, 0xE9F2D2), snow=False),
    "highlands": dict(sky=cols(0x1B2A63, 0x283F82, 0x3B5BA0, 0x587DBB, 0x80A3D0, 0xAFC8E0, 0xE2E6E8),
                      cloud=cols(0x5F78AE, 0x7E97C4, 0xA0B6D6, 0xC3D3E5, 0xE2EAF0, 0xFAFBF8),
                      ridge=[cols(0x5B79B0, 0x7C98C6, 0xDDE8F2), cols(0x3C568F, 0x5672A8, 0xC5D6E8)], sun=(200, 84, 20, 0xFFFBEA), snow=True),
    "desert": dict(sky=cols(0x4A2A63, 0x7A3A6C, 0xAE4F68, 0xD96F5C, 0xF09A5E, 0xF9C378, 0xFFE6A6),
                   cloud=cols(0x9A4A66, 0xC0635F, 0xDE8562, 0xF2AC74, 0xFBD095, 0xFFECC0),
                   ridge=[cols(0xB0586A, 0xC46C66, 0xDB8766), cols(0x7E3E60, 0x984C62, 0xB56064)], sun=(740, 210, 40, 0xFFF2C0), snow=False),
    "volcano": dict(sky=cols(0x150E1C, 0x25121F, 0x3C1822, 0x5C2024, 0x852C24, 0xB54726, 0xE27A35),
                    cloud=cols(0x1D141F, 0x2E1C27, 0x45262C, 0x64322F, 0x8E4632, 0xBF6638),
                    ridge=[cols(0x4A1E28, 0x5C262A, 0x74312C), cols(0x28131E, 0x341923, 0x452127)], sun=None, snow=False),
}


def shade(img: np.ndarray, mask: np.ndarray, tone: np.ndarray, ramp: np.ndarray, soft: float = 1.0) -> None:
    """Toni continui -> gradini della rampa, con il retino solo al confine."""
    t = np.clip(tone, 0, len(ramp) - 1.001)
    base = np.floor(t).astype(int)
    frac = (t - base - 0.5) * (1 / max(soft, 1e-3)) + 0.5
    idx = np.clip(base + (frac > DITHER), 0, len(ramp) - 1)
    img[mask] = ramp[idx][mask]


def line_noise(rng: np.random.Generator, octaves: list[tuple[int, float]]) -> np.ndarray:
    x = np.arange(W)
    out = np.zeros(W)
    for step, amp in octaves:
        pts = rng.uniform(-1, 1, W // step + 3)
        out += np.interp(x / step, np.arange(len(pts)), pts) * amp
    return out


def ridge(img: np.ndarray, rng: np.random.Generator, base: float, tall: float, ramp: np.ndarray, snow: bool, mesa: bool) -> None:
    crest = line_noise(rng, [(130, tall), (47, tall * 0.42), (17, tall * 0.16), (5, tall * 0.05)])
    if mesa:
        # Tavolati: cime piatte, scarpate ripide ma non verticali.
        low = np.convolve(np.pad(line_noise(rng, [(150, 1.0), (60, 0.5)]), 12, "edge"), np.ones(25) / 25, "valid")
        crest = tall * np.clip(low * 3.2, 0.05, 1.0) * 0.8 + crest * 0.07
    top = base - np.abs(crest) - tall * 0.25
    y = np.arange(H)[:, None]
    mask = y >= np.round(top)[None, :]
    slope = np.gradient(np.convolve(top, np.ones(5) / 5, "same"))
    # Versanti: costole oblique, chiare verso sinistra.
    ribs = np.sin((np.arange(W)[None, :] + (y - top[None, :]) * np.sign(slope)[None, :] * 0.9) / 7.0 + line_noise(rng, [(23, 2.0)])[None, :])
    depth = y - top[None, :]
    if mesa:
        ribs = np.sin((y + line_noise(rng, [(60, 4.0), (13, 1.0)])[None, :]) / 3.1) * 0.9 + ribs * 0.25
    tone = 0.75 - slope[None, :] * 0.9 + ribs * 0.42 - depth / 200
    if snow:
        lit = (depth < 14 + 9 * ribs + 6 * rng.random(W)[None, :]) & (tone > 0.1)
        tone = np.where(lit, 2.4, np.minimum(tone, 1.4))
    shade(img, mask, tone + 0.5, ramp, 0.5)


def field(rng: np.random.Generator, step: int) -> np.ndarray:
    """Rumore morbido grande quanto lo schermo, fra -1 e 1."""
    g = rng.uniform(-1, 1, (H // step + 3, W // step + 3))
    y, x = np.arange(H) / step, np.arange(W) / step
    yi, xi = y.astype(int), x.astype(int)
    fy, fx = (y - yi)[:, None], (x - xi)[None, :]
    fy, fx = fy * fy * (3 - 2 * fy), fx * fx * (3 - 2 * fx)
    a = g[yi][:, xi] * (1 - fx) + g[yi][:, xi + 1] * fx
    b = g[yi + 1][:, xi] * (1 - fx) + g[yi + 1][:, xi + 1] * fx
    return a * (1 - fy) + b * fy


def clouds(img: np.ndarray, rng: np.random.Generator, y0: float, spread: float, n: int, rmin: float, rmax: float,
           ramp: np.ndarray, dim: float, flat: bool = False) -> None:
    """Un banco di cumuli. Ogni cumulo è un corpo con intorno batuffoli sempre
    più piccoli; solo le creste prendono luce, sotto il banco è uniforme."""
    wob = field(rng, 9) * 0.6 + field(rng, 4) * 0.4
    soft = field(rng, 34)
    swell = line_noise(rng, [(230, 1.0), (80, 0.5)])
    puffs = []
    for _ in range(max(3, n // 9)):
        cx, r = rng.uniform(-40, W + 40), rmin + (rmax - rmin) * rng.uniform(0.45, 1.0)
        cy = y0 + rng.uniform(0, spread) - swell[int(np.clip(cx, 0, W - 1))] * spread * 0.5
        puffs.append((cy + r * 0.35, cx, cy, r))
        for _ in range(16):
            a = rng.uniform(np.pi * 0.98, np.pi * 2.02)
            k = rng.uniform(0.55, 1.25)
            q = r * rng.uniform(0.22, 0.55)
            puffs.append((cy + r * 0.35 + rng.uniform(-1, 1) * r * 0.2, cx + np.cos(a) * r * 1.5 * k, cy + np.sin(a) * r * 0.62 * k, q))
    base = (len(ramp) - 1) * 0.44 - dim
    for _, cx, cy, r in sorted(puffs):
        x0, x1 = max(0, int(cx - r * 1.5)), min(W, int(cx + r * 1.5) + 2)
        t0, t1 = max(0, int(cy - r * 1.2)), min(H, int(cy + r * (0.55 if flat else 1.6)) + 1)
        if x0 >= x1 or t0 >= t1:
            continue
        yy, xx = np.mgrid[t0:t1, x0:x1]
        u, v = (xx + 0.5 - cx) / (r * 1.2), (yy + 0.5 - cy) / r
        # Sotto la metà il batuffolo si allarga e si fonde col banco.
        d2 = u * u + np.where(v < 0, v * v, v * v * (0.9 if flat else 0.32))
        inside = d2 + wob[t0:t1, x0:x1] * 0.2 <= 1
        crest = np.clip(-v * 0.95 - u * 0.45 + 0.12, 0, 1.2)
        tone = base + crest * (len(ramp) - 1) * 0.62 + soft[t0:t1, x0:x1] * 0.55 + wob[t0:t1, x0:x1] * 0.35
        tone -= np.clip(u - 0.45, 0, 1) * 0.9 + np.clip((yy - y0) / 150, 0, 1.3)
        t = np.clip(tone, 0, len(ramp) - 1.001)
        b = np.floor(t).astype(int)
        idx = np.clip(b + ((t - b - 0.5) * 1.5 + 0.5 > DITHER[t0:t1, x0:x1]), 0, len(ramp) - 1)
        img[t0:t1, x0:x1][inside] = ramp[idx][inside]


def streaks(img: np.ndarray, rng: np.random.Generator, ramp: np.ndarray, y0: int, y1: int, n: int) -> None:
    """Veli sottili d'alta quota."""
    for _ in range(n):
        y, x, length = int(rng.integers(y0, y1)), int(rng.integers(-60, W)), int(rng.integers(50, 230))
        for k in range(int(rng.integers(2, 6))):
            a = max(0, x + int(rng.integers(0, 40)) + k * 9)
            b = min(W, x + length - int(rng.integers(0, 50)) - k * 6)
            if b > a:
                row = img[min(H - 1, y + k), a:b]
                keep = (np.arange(a, b) + y) % 4 != 0 if k in (0, 4) else np.ones(b - a, bool)
                row[keep] = ramp[-3 if k < 2 else -4]


def paint(name: str) -> Image.Image:
    m = MOODS[name]
    rng = np.random.default_rng(sum(map(ord, name)) * 7)
    img = np.zeros((H, W, 3), np.uint8)
    sky = m["sky"]
    y = np.arange(H)[:, None] * np.ones((1, W))
    tone = (y / 330.0) ** 1.15 * (len(sky) - 1)
    if m["sun"]:
        sx, sy, sr, _ = m["sun"]
        far = np.hypot(np.arange(W)[None, :] - sx, (y - sy) * 1.1)
        tone = tone + np.clip(1 - far / 230, 0, 1) ** 2 * 2.3
    else:
        far = np.abs(np.arange(W)[None, :] - 690) / 300
        tone = tone + np.clip(1 - far, 0, 1) * np.clip(y / 200, 0, 1) * 1.6
    shade(img, np.ones((H, W), bool), tone, sky, 0.85)
    if name in ("marsh", "highlands", "volcano", "desert"):
        for _ in range(150):
            a, b = int(rng.integers(0, W)), int(rng.integers(0, 150))
            if rng.random() > b / 170:
                img[b, a] = sky[min(len(sky) - 1, 4 + int(rng.integers(0, 3)))]
                if rng.random() > 0.9 and 0 < a < W - 1 and b > 0:
                    img[b - 1:b + 2, a] = img[b, a - 1:a + 2] = sky[4]
                    img[b, a] = sky[-1]
    if m["sun"]:
        sx, sy, sr, c = m["sun"]
        disc = np.hypot(np.arange(W)[None, :] + 0.5 - sx, np.arange(H)[:, None] + 0.5 - sy)
        img[disc <= sr] = cols(c)[0]
        ring = (disc > sr) & (disc <= sr + 3)
        img[ring & (DITHER > 0.4)] = cols(c)[0]
        if name == "marsh":  # La luna ha i suoi mari.
            for dx, dy, r in ((-6, -4, 6), (5, 5, 4), (7, -8, 3)):
                img[np.hypot(np.arange(W)[None, :] - sx - dx, np.arange(H)[:, None] - sy - dy) <= r] = cols(0xC9D9B4)[0]
    streaks(img, rng, m["cloud"], 40, 220, 9 if name != "volcano" else 5)
    clouds(img, rng, 232, 30, 60, 6, 20, m["cloud"], 0.6, True)
    ridge(img, rng, 318, 82, m["ridge"][0], m["snow"], name == "desert")
    if name == "volcano":
        cone(img, rng, 690, 170, 330)
    clouds(img, rng, 312, 20, 200, 7, 20, m["cloud"], 0.9)
    ridge(img, rng, 372, 70, m["ridge"][1], m["snow"], name == "desert")
    clouds(img, rng, 372, 30, 260, 12, 34, m["cloud"], 0.4)
    clouds(img, rng, 430, 40, 260, 18, 48, m["cloud"], 0.8)
    clouds(img, rng, 496, 46, 240, 26, 64, m["cloud"], 1.3)
    if name == "volcano":
        for _ in range(170):
            a, b = int(rng.integers(0, W)), int(rng.integers(30, H))
            img[b, a] = cols(0xFFB04A, 0xF2703A, 0xC83C28)[int(rng.integers(0, 3))]
    return Image.fromarray(img, "RGB")


def cone(img: np.ndarray, rng: np.random.Generator, cx: int, top: int, base: int) -> None:
    """Il vulcano, con le colate e il pennacchio."""
    ramp = cols(0x1A0F1A, 0x2A1620, 0x3D1D25, 0x562829)
    edge = line_noise(rng, [(9, 3.0), (31, 6.0)])
    for y in range(top, base):
        half = 22 + (y - top) * 0.95 + (y - top) ** 2 * 0.004
        for x in range(int(cx - half), int(cx + half)):
            if 0 <= x < W and abs(x - cx) < half + edge[(x + y) % W]:
                s = (x - cx) / half
                rib = np.sin(x / 5.0 + s * y / 9.0 + edge[x] * 0.4)
                t = 1.6 - s * 1.4 + rib * 0.6
                img[y, x] = ramp[int(np.clip(t + DITHER[y, x] - 0.5, 0, 3))]
    lava = cols(0xC23A18, 0xF2762A, 0xFFC25A)
    for start in (-12, 3, 14):
        x = float(cx + start)
        for y in range(top, base - 20):
            x += rng.uniform(-0.9, 0.9) + start * 0.035
            for k in (-1, 0, 1):
                if 0 <= int(x) + k < W:
                    img[y, int(x) + k] = lava[2 - abs(k) * (1 + (y - top > 60))]
    img[top - 2:top + 3, cx - 20:cx + 20] = lava[1]
    img[top - 1:top + 1, cx - 15:cx + 15] = lava[2]
    smoke = cols(0x2A1822, 0x43232A, 0x66322E, 0x994A33, 0xCF7440)
    for i in range(46):
        k = i / 46
        r = 9 + k * 34
        x, y = cx - k * 150 + rng.uniform(-14, 14), top - 8 - k * 150 + rng.uniform(-8, 8)
        yy, xx = np.mgrid[max(0, int(y - r)):max(0, int(y + r)), max(0, int(x - r)):min(W, int(x + r))]
        d = ((xx - x) ** 2 + (yy - y) ** 2) / r**2
        t = 1.3 + ((yy - y) - (xx - x) * 0.2) / r * 1.6 + (1 - k) * 1.2
        idx = np.clip(np.floor(t + DITHER[yy, xx] - 0.5), 0, 4).astype(int)
        img[yy[d <= 1], xx[d <= 1]] = smoke[idx[d <= 1]]


def build(names: list[str] | None = None) -> None:
    for n in names or MOODS:
        im = paint(n).quantize(64, dither=Image.Dither.NONE)
        im.save(OUT / f"backdrop_{n}.png", optimize=True)
        print(f"backdrop_{n}.png")


if __name__ == "__main__":
    build(sys.argv[1:])
