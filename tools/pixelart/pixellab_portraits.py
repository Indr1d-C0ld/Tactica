"""Atlante dei ritratti (64x64) per schede e roster.

I dodici ritratti umani di PixelLab stanno in `pixellab/portraits/human_<classe>.png`;
le otto classi nuove le disegna `newfaces.py` e i quattro popoli non umani
`peoples.py`, partendo sempre dal ritratto umano. Un file
`pixellab/portraits/<popolo>_<classe>.png`, se c'è, ha la precedenza.
L'atlante ha una colonna per classe e due righe per popolo (squadra 0 e 1):
riga popolo * 2 + squadra. Per la squadra 1 il blu (vestiti e sfondo) ruota
verso il rosso mantenendo luce e saturazione.

  python3 tools/pixelart/pixellab_portraits.py   # scrive client/assets/override/portraits.png
"""

from __future__ import annotations

import colorsys
import os
import sys
from multiprocessing import Pool
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))

import artkit  # noqa: E402
import newclasses  # noqa: E402
import newfaces  # noqa: E402
import peoples  # noqa: E402
from pixellab_import import PEOPLE  # noqa: E402

HERE = Path(__file__).parent
SRC = HERE / "pixellab" / "portraits"
OUT = HERE.parents[1] / "client" / "assets" / "override" / "portraits.png"
P = 64


def red_team(im: Image.Image) -> Image.Image:
    """Squadra 1: il blu saturo dei vestiti ruota verso il rosso."""
    out = im.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            r, g, b, a = px[x, y]
            if not a:
                continue
            h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
            if 0.53 <= h <= 0.72 and s >= 0.4:
                nr, ng, nb = colorsys.hsv_to_rgb(0.995, min(1.0, s * 1.05), v)
                px[x, y] = (int(nr * 255), int(ng * 255), int(nb * 255), a)
    return out


def draw(cls: str) -> list[tuple[Image.Image, str]]:
    """I cinque ritratti di una classe, uno per popolo."""
    human, face, out = SRC / f"human_{cls}.png", None, []
    base = Image.open(human).convert("RGBA") if human.exists() else None
    if base is None:
        base, face = newfaces.human(cls)
    for people in PEOPLE:
        own = SRC / f"{people}_{cls}.png"
        if own.exists():
            out.append((Image.open(own).convert("RGBA"), "dato"))
        else:
            out.append((base if people == "human" else peoples.make(people, cls, base, face), "disegnato"))
    return out


def main() -> None:
    order = [*artkit.CLASS_ORDER, *newclasses.NEW]
    with Pool(min(6, os.cpu_count() or 1)) as pool:
        done = pool.map(draw, order, chunksize=1)
    atlas = Image.new("RGBA", (P * len(order), P * 2 * len(PEOPLE)), (0, 0, 0, 0))
    for c, faces in enumerate(done):
        for p, (im, _) in enumerate(faces):
            atlas.alpha_composite(im, (c * P, p * 2 * P))
            atlas.alpha_composite(red_team(im), (c * P, (p * 2 + 1) * P))
    done = [f for faces in done for f in faces]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    atlas.save(OUT)
    print(OUT.relative_to(HERE.parents[1]), atlas.size, "ritratti:", len(done), "di cui disegnati qui:", sum(k == "disegnato" for _, k in done))


if __name__ == "__main__":
    main()
