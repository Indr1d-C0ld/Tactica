# Grafica: specifiche per il pixel artist

Tutta la grafica del gioco è originale. Lo schermo è di **960×540 pixel in 256 colori** ([palette.gpl](palette.gpl), per GIMP, Aseprite e Krita): un disegno nuovo può usare altri colori, ma a schermo ognuno diventa il più vicino della palette. Font, cornici, vegetazione, fondali e grafica di riserva sono generati da `tools/pixelart` (vedi il suo README); il terreno è dipinto da `client-ext/src/paint.rs`. Gli effetti degli incantesimi li disegna dal vivo `client-ext/src/fx.rs`. Le altre otto classi, 88 ritratti su 100 e 130 icone su 228 li disegnano i programmi di `tools/pixelart`. I personaggi delle prime dodici classi (anche per popolo), i loro dodici ritratti umani, 98 icone e la mappa del mondo sono fatti con [PixelLab](https://pixellab.ai): le immagini scaricate sono nel repository e il gioco non ha bisogno di PixelLab per funzionare. Questa pagina spiega anche come sostituire la grafica con altra disegnata a mano, senza toccare il codice del client.

## Personaggi, ritratti e icone

Qui convivono disegni fatti con PixelLab e disegni dei nostri programmi, nello stesso stile. Secondo i termini di servizio di PixelLab (sezione 3.3), le immagini generate appartengono a chi le crea e si possono usare e distribuire per qualsiasi scopo, tranne l'addestramento di altri modelli. Per questo sono incluse nel repository sotto la licenza del progetto.

**Personaggi** (`tools/pixelart/pixellab/<classe>/pack/`):

- un personaggio per ognuna delle prime dodici classi, alto 32 pixel, in 8 direzioni;
- animazioni: camminata (fronte e retro), caduta e un'azione propria della classe (fendente, tiro con l'arco, incantesimo...);
- il blu dei vestiti diventa il colore della squadra.

**Popoli** (`tools/pixelart/pixellab/people/<popolo>/<classe>/pack/`): le stesse dodici classi rifatte per Silvani (orecchie a punta, pelle verde oliva), Rocciosi (pelle di pietra screpolata, occhi ambra), Alati (ali piumate) e Ondini (pelle verde mare, pinne), con le stesse animazioni: 48 personaggi in più.

![Popoli](img/popoli.png)

`python3 tools/pixelart/pixellab_import.py` compone il foglio base e scrive `client/assets/override/units.png` (atlante classico) e `units_people.png`: una riga per classe × popolo × squadra, riga `(classe * 5 + popolo) * 2 + squadra`, 11 fotogrammi da 32 (in tutto 352×6400). Il client usa quest'ultimo quando c'è. Per ogni classe usa:

| Fotogrammi | Da dove |
|---|---|
| riposo, fronte e retro | dalle rotazioni |
| secondo fotogramma del riposo | si ricava abbassando il busto di un pixel |
| azione, KO e camminata | da fotogrammi scelti delle animazioni |
| colore della squadra | il blu saturo dei vestiti va nei colori chiave della squadra; l'acciaio, bluastro ma poco saturo, resta com'è |

**Le otto classi nuove** (Asceta, Negromante, Cronomante, Danzalame, Berserker, Artificiere, Tempestario, Oracolo) le disegna `newclasses.py`. Ognuna parte dal corpo di una classe esistente, così eredita le animazioni di tutti e cinque i popoli, e poi cambia mestiere: stoffe, copricapo o chioma ridisegnati, e un'arma impugnata, con l'asta fino a terra e il pugno chiuso sopra. Le posizioni delle mani, per popolo e fotogramma, sono nella tabella `HAND`.

| Classe | Corpo di partenza | Segni |
|---|---|---|
| Asceta | Alchimista | testa rasata, fascia della squadra annodata, drappo zafferano, rosario, pugni fasciati |
| Negromante | Geomante | mantello viola, bastone col teschio cornuto, occhi e orlo verdi |
| Cronomante | Invocatore | bastone con l'orologio, quadrante ricamato sulla schiena |
| Danzalame | Spadaruna | coda di capelli, diadema, sciabola rosa, sete dorate |
| Berserker | Custode | testa di lupo per cappuccio, pelliccia, barba, ascia doppia |
| Artificiere | Alchimista | occhialoni verdi, caldaia sulla schiena che sbuffa, chiave inglese |
| Tempestario | Alchimista | chioma ritta, forcella d'acciaio col fulmine |
| Oracolo | Guaritore | cappuccio lilla, benda viola con l'occhio d'oro, bastone con l'occhio |

**Ritratti:** 64×64, uno per classe e popolo, cento in tutto. I dodici umani delle prime classi (`tools/pixelart/pixellab/portraits/human_<classe>.png`) sono fatti con lo strumento Pro Flash di PixelLab, tutti nello stile del primo. Gli altri 88 li disegnano i nostri programmi:

- `newfaces.py` compone gli umani delle otto classi nuove: riusa volti, mani e busti degli originali e ridisegna capelli, copricapi, armi e accessori;
- `peoples.py` trasforma un ritratto umano negli altri quattro popoli. Riconosce pelle, capelli e occhi, li ritinge secondo classe e popolo, poi aggiunge i tratti propri: orecchie a punta, foglie e fiori per i Silvani; pelle a facce di pietra e cristalli per i Rocciosi; ali e piume alle tempie per gli Alati; pinne, perle e bolle per gli Ondini;
- `brush.py` è il pennello comune: forme calcolate a otto volte la risoluzione, luce dall'alto a sinistra, pochi toni per rampa, contorno quasi nero, nessun pixel isolato.

`python3 tools/pixelart/pixellab_portraits.py` li monta in `client/assets/override/portraits.png`: una colonna per classe, riga `popolo * 2 + squadra`; per la squadra 1 il blu (vestiti e sfondo) ruota verso il rosso. Per sostituirne uno con un disegno a mano basta mettere `<popolo>_<classe>.png` in `pixellab/portraits/`: ha la precedenza su quello generato. Compaiono nella scheda dell'unità in battaglia e nel roster.

![Ritratti](img/ritratti.png)

**Effetti della versione precedente** (`tools/pixelart/pixellab/vfx/`), oggi non più usati dal client: fatti con il laboratorio degli effetti di PixelLab (`vfx_workbench`), che li disegna da parti regolabili senza consumare generazioni: arco della lama, stella d'impatto, esplosione di fuoco, schegge di ghiaccio, saetta, colonna di luce, croci di cura, frecce su e giù, bolle di veleno, energia che converge (risucchio) e la freccia in volo. `python3 tools/pixelart/pixellab_vfx.py` scrive `client/assets/override/vfx.png`: celle 64×64, 8 fotogrammi per riga, centrati sull'origine dell'effetto.

**Freccia dell'unità attiva** (`tools/pixelart/pixellab/scene/`): dorata, 32×32, Pixflux. `python3 tools/pixelart/pixellab_scene.py` la installa in `client/assets/override/` in una copia di `terrain.png`.

**Icone degli oggetti:** 228, da 32×32, in un atlante a 16 colonne (`client/assets/items.png`, indice in `items.json`). Novantotto vengono da PixelLab (`tools/pixelart/pixellab/icons/`); le altre 130 (basi e leggendari nuovi, gemme nelle cinque purezze, essenze, catalizzatori, consumabili e pergamene) le disegna `icons.py` in `pixellab/icons_extra/`, con lo stesso pennello dei ritratti. Le sedici pergamene hanno cinque pose e un simbolo per incantesimo; le gemme crescono con la purezza, dalle schegge sulla roccia alla pietra montata in oro. `icons.py --check` elenca quelle che il gioco chiede e che mancano.

![Icone](img/icone.png)

```bash
PIXELLAB_TOKEN=... python3 tools/pixelart/pixellab_icons.py generate
```

```bash
python3 tools/pixelart/pixellab_icons.py atlas
```

**Non più usati dal client:** le tessere 32×32 dei terreni (`pixellab/terrain/`), i pannelli dell'interfaccia (`pixellab/ui/`) e il fondale (`pixellab/scene/backdrop.png`). Dal passaggio a 960×540 li sostituiscono `client-ext/src/paint.rs`, `frames.py` e `backdrop.py`; gli originali restano nel repository con i loro script.

**Mappa del mondo** (`tools/pixelart/pixellab/worldmap/`): pergamena 480×272 fatta con lo strumento «Pro» di PixelLab, usando la mappa generata come riferimento per la disposizione delle cinque regioni da ovest a est. `worldmap2x.py` la raddoppia a 960×544 con Scale2x, aggiunge il dettaglio fine e la installa come `client/assets/override/worldmap.png`; le tappe della campagna (`server/src/campaign.rs`) sono posizionate sui punti di riferimento del disegno (tempio, oasi, fortezza di lava, Sala dei Custodi). I nomi delle regioni compaiono in targhe in fondo a ogni fascia.

Il primo comando genera solo le icone mancanti; il secondo compone `client/assets/items.png` e l'indice `items.json`. Per rifare un'icona basta cancellarne il PNG e rilanciare `generate`.

## Come si sostituisce un atlante

Il client cerca ogni immagine in quest'ordine:

1. **Prova immediata:** `user://override/NOME.png`, letta all'avvio senza reimportare. Su Linux la cartella è `~/.local/share/godot/app_userdata/Tactica/override/`.
2. **Sostituzione definitiva:** `client/assets/override/NOME.png`. Va inclusa nel progetto e poi importata con `godot --headless --path client --import`.
3. **Altrimenti:** la grafica generata in `client/assets/NOME.png`.

Le dimensioni e la disposizione delle celle devono restare quelle indicate qui sotto. Tutte le immagini sono PNG RGBA; il trasparente è alfa 0. Il gioco le ingrandisce solo per multipli interi, con filtro "nearest".

## Personaggi: un solo foglio base

L'atlante `units.png` contiene 180 varianti (6 classi × 2 squadre × 5 colori di capelli × 3 carnagioni). L'artista non deve disegnarle tutte: basta un foglio base, e lo script ricolora tutto il resto.

- **Foglio base:** 352×192 pixel, cioè 11 fotogrammi × 6 classi in celle 32×32.
- **Righe, nell'ordine:** Avanguardia, Esploratore, Arcanista, Guaritore, Spadaruna, Custode.
- **Colonne:** 0-1 fronte a riposo; 2-3 retro a riposo; 4 fronte in azione; 5 retro in azione; 6 KO; 7-8 fronte in cammino; 9-10 retro in cammino.
- **Viste:** il "fronte" guarda in basso a destra, il "retro" in alto a destra. Il gioco specchia gli sprite per le altre due direzioni.
- **Appoggio dei piedi:** pixel (16, 30) di ogni cella. Il personaggio è alto circa 28 pixel.
- **Colori chiave:** sono riservati e vengono sostituiti dalle palette del gioco. Ogni gruppo va dal tono più scuro al più chiaro.

  | Uso | Colori chiave |
  |---|---|
  | Squadra (stoffe, cimieri, scudi) | `#400040` `#800080` `#c000c0` `#ff40ff` |
  | Capelli | `#004040` `#008080` `#00c0c0` `#40ffff` |
  | Pelle | `#404000` `#808000` `#c0c000` `#ffff40` |

  Si possono usare anche le due varianti di contorno che il generatore ricava dal tono più scuro di ciascun gruppo, scurito al 55% e al 78%. Tutti gli altri colori restano invariati.

Punti di partenza:
- **`tools/pixelart/templates/units_base.png`:** il foglio base attuale, da ridipingere.
- **`units_base_guide.png`:** la stessa immagine ingrandita 4×, con griglia, numeri dei fotogrammi e punto d'appoggio.

Per generare l'atlante completo dal foglio disegnato:

```bash
python3 tools/pixelart/artkit.py build percorso/units_base.png
```

Lo script scrive `client/assets/override/units.png`. Ho verificato che il foglio base generato, ricolorato così, riproduce l'atlante del gioco identico pixel per pixel.

## Altri atlanti

| File | Formato |
|---|---|
| `decor.png` + `decor.json` | vegetazione e sassi, di misura libera: il JSON dà per ogni disegno il riquadro nell'atlante; il piede sta al centro del bordo inferiore |
| `terrain.png` | celle 32×32; dalla riga 6 servono la freccia sopra l'unità attiva (colonna 2) |
| `vfx.png` | celle quadrate (32 per il generato, 64 per PixelLab: lato = altezza / 12), fino a 8 fotogrammi per riga. Righe: slash, arrow (proiettile nel fotogramma 0), impact, fire, ice, thunder, holy, heal, buff, debuff, poison, drain. Il client conta da solo i fotogrammi non vuoti |
| `backdrop_<ambiente>.png` | 960×540, cielo dietro la mappa: `meadow`, `marsh`, `highlands`, `desert`, `volcano` |
| `portraits.png` | ritratti 64×64: colonna = classe, riga = popolo * 2 + squadra |
| `units_people.png` | 11 fotogrammi da 32 per riga, riga = (classe * 5 + popolo) * 2 + squadra |
| `worldmap.png` | 960×544, pergamena della mappa del mondo; le tappe sono in coordinate 0..1 (`server/src/campaign.rs`) |
| `items.png` + `items.json` | icone 32×32 su 16 colonne; il JSON dà la posizione di ogni chiave |
| `ui/*.png` | cornici a 9 parti; i margini stanno in `FRAMES` in `client/scripts/main.gd` (non passano da `override/`) |
| `fonts/tactica15.fnt` e `.png` | font dei testi, alto 15 pixel |
| `fonts/tactica.fnt` e `.png` | font BMFont con cella di 11 pixel (righe 0-1 per gli accenti delle maiuscole, linea di base sotto la riga 8) |

## Audio

Musiche ed effetti sono sintetizzati in codice in `tools/audio/`:
- **`fm.py`:** il motore. Operatori FM in stile OPL3, con forme d'onda del chip, feedback e inviluppi; strumenti orchestrali con coro e vibrato; percussioni sintetiche; riverbero a convoluzione;
- **`music.py`:** sei brani e due fanfare, con melodie e arrangiamenti scritti nel codice. Esce in OGG Vorbis 32 kHz stereo, con loop senza giunture;
- **`sfx.py`:** 108 effetti in WAV mono 32 kHz, con code tagliate sotto i -50 dB.

Ogni file in `client/assets/audio/` si può sostituire con uno dallo stesso nome: `music_*.ogg` (o `.wav`) in loop, `jingle_*.ogg`, `sfx_*.wav`.
