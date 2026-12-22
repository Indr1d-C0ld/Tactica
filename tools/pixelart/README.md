# Pixel-art procedurale

Script Python (Pillow, numpy e scipy) che generano tutta la grafica del client in `client/assets/`. La grafica è originale: niente asset di altri giochi.

```bash
python3 tools/pixelart/build.py
```

```bash
godot --headless --path client --import
```

| File | Contenuto |
|---|---|
| `pixlib.py` | tela a livelli: forme, timbri ASCII, ombreggiatura a smusso con luce dall'alto a sinistra, linee interne tra le parti, contorno colorato |
| `palette.py` | rampe dei personaggi generati, da 4 toni con ombre fredde e luci calde; squadre, capelli, carnagioni, materiali |
| `units.py` | personaggi chibi delle 6 classi, composti da parti (corpo, abiti, copricapo, arma) |
| `tiles3d.py` | mappa del mondo di riserva e, non più usati dal client, i vecchi terreni 16x16 e il vecchio fondale |
| `font.py` | font bitmap originale proporzionale (cella di 11 px, accenti italiani e simboli dell'interfaccia), esportato come BMFont `.fnt` + PNG |
| `tiles.py` | caselle isometriche 2:1 (rombo 32x16, 8 px per livello) dei 6 terreni, fianchi stratificati, sovrapposizioni (evidenziazione, cursore, freccia, ombra) |
| `font15.py` | font dei testi, alto 15 px |
| `decor.py` | vegetazione, sassi e cristalli per ambiente: `decor.png` e `decor.json` |
| `backdrop.py` | i cinque fondali 960x540 |
| `frames.py` | cornici, pulsanti, barre, caselle di spunta e logo in `client/assets/ui/` |
| `pixellab_import.py` | compone i personaggi di PixelLab in `units.png` e `units_people.png` (20 classi × 5 popoli × 2 squadre) |
| `newclasses.py` | personaggi delle otto classi nuove, per tutti i popoli e i fotogrammi, sul corpo di una classe esistente; lo usa `pixellab_import.py` |
| `brush.py` | il pennello dei ritratti e delle icone: volume, luce, pieghe, contorno e rampe di colore |
| `newfaces.py` | ritratti umani delle otto classi nuove |
| `peoples.py` | da un ritratto umano a quelli di silvani, rocciosi, alati e ondini |
| `pixellab_portraits.py` | monta i cento ritratti 64x64 nell'atlante, per classe, popolo e squadra |
| `icons.py` | 130 icone 32x32 disegnate in casa e atlante `items.png` (16 colonne, 228 icone); `--check` elenca quelle mancanti |
| `doc_sheets.py` | fogli per la documentazione: `docs/img/sprite_sheet.png`, `popoli.png`, `ritratti.png`, `icone.png` |
| `worldmap2x.py` | mappa della campagna raddoppiata a 960x544 |
| `master_palette.py` | riduce tutta la grafica a 256 colori (k-means in OKLab): `palette.png`, `palette_lut.png`, `docs/palette.gpl`. Va lanciato per ultimo |
| `build.py` | lancia tutti i generatori, in parallelo dove si può, e la palette alla fine |
| `preview.py` | anteprima ingrandita degli sprite |

## Atlante dei personaggi

- **Fotogrammi:** celle 32x32 con i piedi a (16, 30), in quest'ordine: `front_idle0`, `front_idle1`, `back_idle0`, `back_idle1`, `front_act`, `back_act`, `ko`.
- **Direzioni:** la vista "front" guarda in basso a destra e la "back" in alto a destra. Le altre due direzioni si ottengono specchiando.
- **Righe:** `((classe * 2 + squadra) * 5 + capelli) * 3 + carnagione`. Ci sono 6 classi, 2 colori di squadra, 5 colori di capelli e 3 carnagioni. Il client deriva capelli e carnagione dal nome dell'unità.

## Sostituire la grafica

Il client legge soltanto gli atlanti, quindi per sostituire la grafica con quella di un pixel artist basta rispettare le dimensioni delle celle e l'ordine di fotogrammi e righe.
