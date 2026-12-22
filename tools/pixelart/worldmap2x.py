"""La mappa della campagna a 960x544.

L'originale (tools/pixelart/pixellab/worldmap/worldmap_v1.png, 480x272) si
raddoppia con Scale2x, che arrotonda le diagonali senza sfumare, poi si
aggiunge il dettaglio che alla nuova risoluzione mancherebbe: creste e cavi
del rilievo, una grana di un pixel nelle zone piatte.

  python3 tools/pixelart/worldmap2x.py
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "tools" / "pixelart" / "pixellab" / "worldmap" / "worldmap_v1.png"
DST = ROOT / "client" / "assets" / "override" / "worldmap.png"


def scale2x(a: np.ndarray) -> np.ndarray:
    p = np.pad(a, ((1, 1), (1, 1), (0, 0)), mode="edge")
    c, up, dn, lf, rt = p[1:-1, 1:-1], p[:-2, 1:-1], p[2:, 1:-1], p[1:-1, :-2], p[1:-1, 2:]
    same = lambda x, y: np.abs(x.astype(int) - y).sum(-1, keepdims=True) < 30
    out = np.empty((a.shape[0] * 2, a.shape[1] * 2, 3), a.dtype)
    out[0::2, 0::2] = np.where(same(lf, up) & ~same(lf, dn) & ~same(up, rt), up, c)
    out[0::2, 1::2] = np.where(same(up, rt) & ~same(up, lf) & ~same(rt, dn), rt, c)
    out[1::2, 0::2] = np.where(same(dn, lf) & ~same(dn, rt) & ~same(lf, up), lf, c)
    out[1::2, 1::2] = np.where(same(rt, dn) & ~same(rt, up) & ~same(dn, lf), dn, c)
    return out


def main() -> None:
    src = np.array(Image.open(SRC).convert("RGB"))
    big = scale2x(src).astype(np.float64)
    h, w = big.shape[:2]
    lum = big @ [0.3, 0.59, 0.11]
    pad = np.pad(lum, 1, mode="edge")
    # Luce da sinistra in alto: chiaro dove la luminosità sale, scuro dove cala.
    relief = lum - pad[:-2, :-2]
    k = np.zeros((h, w))
    k += np.where(relief > 14, 0.07, 0) + np.where(relief < -14, -0.09, 0)
    flat = np.abs(relief) < 6
    rng = np.random.default_rng(7)
    grain = rng.random((h, w))
    y, x = np.mgrid[:h, :w]
    k += np.where(flat & (grain > 0.93), 0.07, 0) + np.where(flat & (grain < 0.07), -0.07, 0)
    k += np.where(flat & ((x + y) % 2 == 0), 0.012, -0.012)
    out = np.clip(big * (1 + k[..., None]), 0, 255).astype(np.uint8)
    Image.fromarray(out, "RGB").save(DST, optimize=True)
    print("worldmap.png", out.shape[1], "x", out.shape[0])


if __name__ == "__main__":
    main()
