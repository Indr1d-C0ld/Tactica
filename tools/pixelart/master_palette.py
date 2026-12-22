"""La palette unica del gioco: 256 colori per tutto quello che va a schermo.

Raccoglie i colori di tutta la grafica (atlanti, fondali, cornici, terreno
dipinto da paint.rs, colori scritti nel codice del client) e li riduce a 256
con un raggruppamento nello spazio OKLab, dove le distanze somigliano a quelle
percepite. I colori delle rampe e dell'interfaccia contano di più.

Scrive:
  client/assets/palette.png      i 256 colori, 16x16
  client/assets/palette_lut.png  tabella 64x64x64 usata da shaders/palette.gdshader
  docs/palette.gpl               la stessa palette per GIMP, Aseprite e Krita

  python3 tools/pixelart/master_palette.py
"""

from __future__ import annotations

import re
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.spatial import cKDTree

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "client" / "assets"
N = 256
CUBE = 64


def oklab(rgb: np.ndarray) -> np.ndarray:
    c = rgb.astype(np.float64) / 255
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    m1 = np.array([[0.4122214708, 0.5363325363, 0.0514459929], [0.2119034982, 0.6806995451, 0.1073969566],
                   [0.0883024619, 0.2817188376, 0.6299787005]])
    m2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099],
                   [0.0259040371, 0.0457255100, 0.8086757660]])
    return np.cbrt(c @ m1.T) @ m2.T


def code_colors() -> set[tuple[int, int, int]]:
    """Colori scritti nei sorgenti: rampe, cornici, interfaccia."""
    out = set()
    files = [ROOT / "client-ext" / "src" / "paint.rs", *(ROOT / "tools" / "pixelart").glob("[bdf]*.py"), *(ROOT / "client" / "scripts").glob("*.gd")]
    for f in files:
        if f.name == "build.py":
            continue
        text = f.read_text(encoding="utf-8")
        for h in re.findall(r'(?:0x|#|Color\(")([0-9a-fA-F]{6})\b', text):
            out.add((int(h[:2], 16), int(h[2:4], 16), int(h[4:], 16)))
        for m in re.findall(r"Color\(([\d.]+), ([\d.]+), ([\d.]+)", text):
            out.add(tuple(min(255, round(float(v) * 255)) for v in m))
    return out


def collect() -> tuple[np.ndarray, np.ndarray]:
    weight: dict[tuple[int, int, int], float] = {}
    for p in sorted(ASSETS.rglob("*.png")):
        if p.name.startswith("palette") or "fonts" in p.parts:
            continue
        if (ASSETS / "override" / p.name).exists() and p.parent == ASSETS:
            continue  # sostituito: non va mai a schermo
        a = np.array(Image.open(p).convert("RGBA")).reshape(-1, 4)
        a = a[a[:, 3] > 127][:, :3]
        if not len(a):
            continue
        packed, n = np.unique(a.astype(np.uint32) @ np.array([65536, 256, 1], np.uint32), return_counts=True)
        u = np.stack([packed >> 16, packed >> 8 & 255, packed & 255], 1)
        # La radice smorza le grandi superfici; ogni file pesa uguale.
        w = np.sqrt(n)
        w /= w.sum()
        for col, k in zip(map(tuple, u.tolist()), w):
            weight[col] = weight.get(col, 0) + float(k)
    top = max(weight.values())
    for col in code_colors():
        weight[col] = max(weight.get(col, 0), top * 0.35)
    # Le scene in penombra (grandi magie, presagi): anche i colori scuriti
    # verso il blu devono avere un posto, o le pietre virano al rosso.
    for col, k in list(weight.items()):
        for dark in (0.3, 0.5):
            c = tuple(int(v * (1 - dark) + n * dark) for v, n in zip(col, (6, 10, 40)))
            weight[c] = max(weight.get(c, 0), k * 0.25)
    keys = np.array(list(weight), dtype=np.uint8)
    return keys, np.array(list(weight.values()))


def pinned() -> np.ndarray:
    """Colori delle cornici: l'occhio li ha sempre davanti, entrano così come sono."""
    text = (ROOT / "tools" / "pixelart" / "frames.py").read_text(encoding="utf-8")
    text += (ROOT / "client" / "scripts" / "ui.gd").read_text(encoding="utf-8")
    hexes = sorted(set(re.findall(r'(?:0x|Color\(")([0-9a-fA-F]{6})\b', text)))
    return np.array([[int(h[i:i + 2], 16) for i in (0, 2, 4)] for h in hexes], dtype=np.uint8)


def reduce(cols: np.ndarray, w: np.ndarray) -> np.ndarray:
    lab = oklab(cols)
    rng = np.random.default_rng(5)
    # Semi scelti lontani fra loro, poi medie pesate.
    seeds = [int(np.argmax(w))]
    d = ((lab - lab[seeds[0]]) ** 2).sum(1)
    for _ in range(N - 1):
        p = d * np.sqrt(w)
        seeds.append(int(rng.choice(len(lab), p=p / p.sum())))
        d = np.minimum(d, ((lab - lab[seeds[-1]]) ** 2).sum(1))
    cen = lab[seeds]
    for _ in range(60):
        near = cKDTree(cen).query(lab)[1]
        tot = np.bincount(near, w, N)
        new = np.stack([np.bincount(near, w * lab[:, k], N) for k in range(3)], 1)
        ok = tot > 0
        cen[ok] = new[ok] / tot[ok, None]
    # Ogni centro diventa il colore vero più vicino: niente tinte inventate.
    pick = np.unique(cKDTree(lab).query(cen)[1])
    while len(pick) < N:
        far = cKDTree(lab[pick]).query(lab)[0] * np.sqrt(w)
        pick = np.unique(np.append(pick, int(np.argmax(far))))
    pal = cols[pick]
    keep = {(0, 0, 0): None, (255, 255, 255): None}
    for k in keep:  # Nero e bianco puri ci sono sempre.
        pal[np.argmin(((pal.astype(int) - k) ** 2).sum(1))] = k
    # Ogni colore delle cornici prende il posto del vicino più simile.
    free = np.ones(len(pal), bool)
    for k in keep:
        free[(pal == k).all(1)] = False
    for c in pinned():
        if (pal == c).all(1).any():
            free[(pal == c).all(1)] = False
            continue
        gap = ((oklab(pal) - oklab(c[None])) ** 2).sum(1)
        gap[~free] = np.inf
        i = int(np.argmin(gap))
        pal[i], free[i] = c, False
    order = np.lexsort((oklab(pal)[:, 0], np.round(np.arctan2(oklab(pal)[:, 2], oklab(pal)[:, 1]) * 2)))
    return pal[order]


def main() -> None:
    cols, w = collect()
    pal = reduce(cols, w)
    assert len(np.unique(pal, axis=0)) <= N
    Image.fromarray(pal.reshape(16, 16, 3), "RGB").save(ASSETS / "palette.png")
    # Le cornici si riscrivono già nella palette: i menu a tendina sono finestre
    # a parte e non passano dal filtro finale.
    tree = cKDTree(oklab(pal))
    for p in sorted((ASSETS / "ui").glob("*.png")):
        a = np.array(Image.open(p).convert("RGBA"))
        a[..., :3] = pal[tree.query(oklab(a[..., :3].reshape(-1, 3)))[1]].reshape(a[..., :3].shape)
        a[a[..., 3] == 0] = 0
        Image.fromarray(a, "RGBA").save(p)
    axis = (np.arange(CUBE) * 255 / (CUBE - 1)).round()
    b, g, r = np.meshgrid(axis, axis, axis, indexing="ij")
    grid = np.stack([r, g, b], -1).reshape(-1, 3)
    # Colori esatti della palette: la loro cella porta proprio a loro.
    idx = cKDTree(oklab(pal)).query(oklab(grid))[1].reshape(CUBE, CUBE, CUBE)
    cell = (pal.astype(np.float64) * (CUBE - 1) / 255).round().astype(int)
    for i, (cr, cg, cb) in enumerate(cell):
        idx[cb, cg, cr] = i
    lut = pal[idx]  # [b][g][r]
    side = 8
    sheet = np.zeros((CUBE * side, CUBE * side, 3), np.uint8)
    for k in range(CUBE):
        y, x = divmod(k, side)
        sheet[y * CUBE:(y + 1) * CUBE, x * CUBE:(x + 1) * CUBE] = lut[k]
    Image.fromarray(sheet, "RGB").save(ASSETS / "palette_lut.png", optimize=True)
    lines = ["GIMP Palette", "Name: Tactica 256", "Columns: 16", "#"]
    lines += [f"{r:3d} {g:3d} {b:3d}\t{r:02x}{g:02x}{b:02x}" for r, g, b in pal.tolist()]
    (ROOT / "docs" / "palette.gpl").write_text("\n".join(lines) + "\n")
    err = cKDTree(oklab(pal)).query(oklab(cols))[0]
    print(f"{len(cols)} colori -> {len(np.unique(pal, axis=0))}; scarto medio {np.average(err, weights=w):.4f}, 99° percentile {np.quantile(err, .99):.4f} (OKLab)")


if __name__ == "__main__":
    main()
