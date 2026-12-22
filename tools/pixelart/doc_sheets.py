"""Fogli dimostrativi per la documentazione, ritagliati dagli atlanti del gioco.

    python3 tools/pixelart/doc_sheets.py

Scrive in docs/img: sprite_sheet.png (le classi e i loro fotogrammi),
popoli.png (classi per popolo), ritratti.png e icone.png. Va rilanciato quando
cambiano classi, ritratti o icone.
"""
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "client/assets"
OUT = ROOT / "docs/img"
BG = (28, 32, 48, 255)
FRAMES, PEOPLES = 11, 5


def board(w, h):
    return Image.new("RGBA", (w, h), BG)


def grow(img, k):
    return img.resize((img.width * k, img.height * k), Image.NEAREST)


def save(img, name):
    img.convert("RGB").quantize(256, dither=Image.Dither.NONE).save(OUT / name, optimize=True)
    print(name, img.size)


def main():
    units = Image.open(ASSETS / "override/units_people.png").convert("RGBA")
    classes = units.height // 32 // PEOPLES // 2

    def cell(cls, people, team, frame):
        y = ((cls * PEOPLES + people) * 2 + team) * 32
        return units.crop((frame * 32, y, frame * 32 + 32, y + 32))

    # Classi e fotogrammi, su due colonne.
    half = (classes + 1) // 2
    sheet = board(2 * FRAMES * 32 + 16, half * 32)
    for c in range(classes):
        for f in range(FRAMES):
            x = (c // half) * (FRAMES * 32 + 16) + f * 32
            sheet.alpha_composite(cell(c, 0, 0, f), (x, c % half * 32))
    save(grow(sheet, 2), "sprite_sheet.png")

    # Classi per popolo: una riga per popolo, in due fasce da dieci classi.
    sheet = board(half * 36 + 4, 2 * (PEOPLES * 34 + 6))
    for c in range(classes):
        for p in range(PEOPLES):
            band = c // half
            at = (4 + c % half * 36, band * (PEOPLES * 34 + 6) + 3 + p * 34)
            sheet.alpha_composite(cell(c, p, band, 0), at)
    save(grow(sheet, 3), "popoli.png")

    faces = Image.open(ASSETS / "override/portraits.png").convert("RGBA")
    # Venti classi per cinque popoli, in due fasce: blu sopra, rossi sotto.
    sheet = board(half * 66 + 2, 2 * (PEOPLES * 66 + 4))
    for c in range(classes):
        for p in range(PEOPLES):
            band = c // half
            y = (p * 2 + band) * 64
            face = faces.crop((c * 64, y, c * 64 + 64, y + 64))
            sheet.alpha_composite(face, (2 + c % half * 66, 2 + band * (PEOPLES * 66 + 4) + p * 66))
    save(grow(sheet, 2), "ritratti.png")

    icons = Image.open(ASSETS / "items.png").convert("RGBA")
    sheet = board(*icons.size)
    sheet.alpha_composite(icons)
    save(grow(sheet, 2), "icone.png")


if __name__ == "__main__":
    main()
