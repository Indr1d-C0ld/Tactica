# Tactica

**Gioco tattico fantasy a turni, in pixel-art, per giocare da soli, in cooperativa o in competizione su un server proprio.**

![Incantesimi in battaglia](docs/img/incantesimi.gif)

[![Licenza: GPL v3](https://img.shields.io/badge/licenza-GPLv3-blue.svg)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-2024-orange.svg)
![Godot](https://img.shields.io/badge/Godot-4.7-478cbf.svg)
![Piattaforme](https://img.shields.io/badge/client-Linux%20%7C%20Windows-lightgrey.svg)
![Server](https://img.shields.io/badge/server-Debian%20%2B%20systemd-red.svg)

Tactica è un gioco originale ispirato ai classici tattici a turni delle console portatili. Si gioca su mappe isometriche con altezze, generate da un seed e ruotabili in 3D. Ogni battaglia ha i suoi **Statuti**, regole estratte a sorte: chi le infrange viene sospeso e poi espulso dal campo. Le unità crescono di livello, cambiano fra venti classi, imparano abilità dall'equipaggiamento e combinano talenti, seconda scuola e reazione. Gli avversari dell'IA sono personaggi con nome, carattere e memoria: chi ti batte può tornare a cercarti.

Tutto è originale: regole, storia, nomi, grafica, musica ed effetti sonori. Musiche ed effetti sonori sono sintetizzati da script inclusi nel repository, in stile Sound Blaster (FM) e moduli MIDI anni '90. I personaggi delle prime dodici classi, i loro ritratti umani, 98 icone e la mappa della campagna nascono con [PixelLab](https://pixellab.ai) e sono inclusi come immagini. Tutto il resto lo disegnano programmi inclusi nel repository: le altre otto classi, 88 ritratti su 100, 130 icone, terreni, effetti degli incantesimi, cornici e fondali ([docs/ARTE.md](docs/ARTE.md)).

*[English summary below](#in-english).*

---

## Indice

- [Caratteristiche](#caratteristiche)
- [Immagini](#immagini)
- [Come si gioca](#come-si-gioca)
- [Architettura](#architettura)
- [Compilare ed eseguire](#compilare-ed-eseguire)
- [Server su Debian](#server-su-debian)
- [Pacchetti per i giocatori](#pacchetti-per-i-giocatori)
- [Documentazione](#documentazione)
- [Stato e prossimi passi](#stato-e-prossimi-passi)
- [Licenza](#licenza)

## Caratteristiche

### Battaglia

- **Griglia isometrica con altezze** su 5 biomi (prateria, palude, deserto, vulcano, altopiano). Le mappe sono generate da un seed: da 14×12 a 20×17 caselle, fino a 8 livelli d'altezza. Ognuna ha una forma del terreno (vallata, colle, gola, gradoni, fiume con guadi, laghi, pinnacoli) con affioramenti di roccia e boscaglia. Il generatore verifica che gli schieramenti siano collegati.
- **Movimento vario:** MOV e salto cambiano con classe, popolo, status (Rapidità, Lentezza, Zavorra, Volo, Radici), armature e oggetti. Ogni terreno ha un costo che dipende da chi lo attraversa.
- **Cinque popoli** originali, scelti alla recluta: Umani, Silvani, Rocciosi, Alati e Ondini, ognuno con bonus e malus su statistiche, movimento e terreni.
- **Ogni unità occupa la sua casella:** nessuno attraversa né alleati né nemici. Il terreno conta: la roccia protegge, la boscaglia aiuta a schivare, acqua e sabbia rallentano, la lava brucia.
- **Turni a iniziativa (CT):** la velocità decide chi agisce. Muoversi e agire costano iniziativa.
- **Danno con dislivello, fianco, spalle e terreno.** Gli elementi interagiscono con il terreno: il fulmine è più forte sull'acqua, il ghiaccio più debole sulla lava.
- **Otto elementi e nove reazioni:** acqua e fulmine folgorano anche i vicini bagnati, il ghiaccio congela chi è bagnato e un colpo fisico lo frantuma, il fuoco fa esplodere il veleno.
- **Campi sulle caselle:** fiamme, ghiaccio, bruma, miasma, suolo sacro e rovi restano per qualche giro e cambiano la mappa.
- **12 presagi:** pioggia battente, luna rossa, incendi, vento di burrasca... due battaglie su tre hanno una condizione propria.
- **14 Statuti** estratti a sorte (per esempio «Niente cure» o «Divieto di colpire dall'alto»). Chi li viola viene sospeso e poi espulso.
- **23 status**, colpi critici, tenaglia fra due compagni, spinte che fanno cadere dai dislivelli.
- **Avversari con un carattere:** dodici indoli diverse (chi insegue i feriti, chi protegge i compagni, chi pensa solo al bottino) guidano l'IA; ogni nemico ha nome, popolo, talenti e battute proprie.
- **Nemesi:** chi abbatte le tue unità e se ne va vincitore può tornare, più forte e con la memoria lunga.
- **Incantesimi animati** in più tempi: cerchio, preparazione, volo, impatto e strascico, con forme e suoni diversi per elemento e potenza.
- **Anteprima del danno** e **suggerimento dell'IA** per ogni mossa.
- **Telecamera:** quattro viste isometriche, inclinazione, zoom.
- **Pixel art a 960×540 in 256 colori:** una sola palette per tutto lo schermo e ingrandimento per numeri interi, a finestra o a schermo intero. Il terreno è dipinto pixel per pixel per ogni mappa: erba che ricade sui bordi, strati di roccia, cascate, lava, ombre portate. Ogni ambiente ha la sua vegetazione e il suo cielo.
- **Niente nasconde il campo:** gli alberi che coprirebbero un'unità o una casella evidenziata diventano trasparenti.
- **Caselle evidenziate:** raggiungibili in azzurro a inizio turno, portata di attacchi e incantesimi in rosso, oggetti in verde.

### Progressione

- **20 classi:** Avanguardia, Esploratore, Arcanista e Guaritore di base; da sbloccare Spadaruna, Custode, Lama d'ombra, Dragone, Bardo, Alchimista, Geomante, Invocatore, Asceta, Negromante, Cronomante, Danzalame, Berserker, Artificiere, Tempestario e Oracolo.
- **160 abilità e incantesimi.** Un oggetto insegna un'abilità finché è equipaggiato; con i **punti risonanza** guadagnati in battaglia l'abilità diventa permanente.
- **Maestria:** dieci gradi per classe, con **120 talenti** a coppie fra cui scegliere, una **seconda scuola** da portarsi dietro, **20 reazioni** e un lascito permanente al grado più alto.
- **Bottino da conquistare sul campo:** le unità sconfitte possono lasciare un oggetto, e per prenderlo bisogna raggiungere la loro casella.
- **Oggetti generati:** sei rarità fino a **mitico**, 54 basi, sei materiali, sei fatture, 102 affissi con cinque gradi, incavi per 50 **gemme**, 16 **parole runiche**, 14 **completi**, 10 **maledizioni**, 41 leggendari con nome e storia. Solo gli epici diversi che un nemico può lasciare sono circa 325 miliardi.
- **Consumabili in battaglia:** 58 tipi in sei qualità fra pozioni, rimedi, bombe, polveri e pergamene che permettono a qualsiasi classe di lanciare un incantesimo una volta.
- **Bottega:** quattro mestieri con venti livelli (fabbro, incantatore, alchimista, gioielliere) e quattordici lavorazioni al banco: temprare, raffinare, riforgiare, forare, incastonare, corrompere, purificare, blasonare, risvegliare... più fusione delle gemme, trasmutazione, forgia da progetto e 34 ricette di alchimia.
- **Mercato fra giocatori:** annunci a prezzo fisso, aste con rilancio, richieste d'acquisto, storico dei prezzi e posta per le consegne.
- **Otto mercanti guidati dall'IA:** ognuno con gusti, carattere, scorte del giorno, borsa e pazienza. Si tratta sul prezzo, si guadagna la loro fiducia, si portano a termine commesse; comprano, vendono e rilanciano anche nel mercato dei giocatori.
- **Esperienza e livelli,** roster fino a 12 unità, ognuna con carattere e storia propri.

### Modalità

| Modalità | Giocatori | Descrizione |
|---|---|---|
| **Campagna** | 1 | «Le Terre di Velmara»: 5 regioni, 15 tappe, una storia originale e un tutorial guidato |
| **PvE** | 1 | battaglia contro una banda dell'IA all'altezza della tua squadra |
| **Schermaglia offline** | 1 | senza server, tutto in locale |
| **PvP classificato** | 2 | coda che abbina giocatori di ELO vicino; ELO di carriera e punteggio stagionale |
| **Missioni cooperative** | 2-6 | membri dello stesso clan contro l'IA: sei tipi di missione (assedio, caccia al campione, orda, duellanti...) e cinque difficoltà |
| **Guerre fra clan** | fino a 6 contro 6 | con ELO dei clan |
| **Tornei fra clan** | 2-16 clan | eliminazione diretta con teste di serie e premi |

### Comunità e statistiche

- **Clan** con capo, ufficiali, inviti e bonus di monete.
- **Stagioni classificate** con reset morbido, titoli (Campione, Podio, Élite) e premi.
- **Statistiche personali e globali:** andamento ELO, serie di vittorie, storico delle partite con il riepilogo unità per unità, statistiche per modalità, ambiente e unità; nel mondo, partite e nuovi giocatori degli ultimi 30 giorni, classi, popoli, biomi e statuti.
- **Traguardi:** 465, in 21 categorie (dalla battaglia alla maestria, dalle reazioni elementali alle collezioni, dal mercato alle nemesi), con gradi dal bronzo al platino, monete, titoli e rarità fra i giocatori.
- **Pannello di amministrazione:** per gli account indicati in `TACTICA_ADMINS`: utenti (sospensioni, monete, password, ruoli), connessioni aperte, partite, impostazioni di gioco a caldo (registrazioni, manutenzione, messaggio del giorno, monete ed esperienza per gli eventi), stagioni, backup e registro delle azioni.
- **Replay verificabili:** seed più azioni, con hash dello stato finale.

### Server

- **Autoritativo:** il client invia solo intenzioni. Il server le valida con lo stesso motore di regole e tiene segreto il seed fino a fine partita, quindi nessuno può prevedere i tiri.
- **Persistenza** su SQLite (WAL), con migrazioni automatiche e backup periodici coerenti.
- **Sicurezza:** password Argon2id, token salvati solo come SHA-256, limiti ai tentativi di accesso e registrazione, servizio systemd isolato, TLS automatico con Caddy.
- **Partite a turni senza fretta:** nelle partite in solitaria non c'è limite di tempo. Il limite per turno vale solo quando altri giocatori aspettano, e chi manca più a lungo di un turno viene sostituito dall'IA.
- **Rientro in partita:** se cade la connessione, o si chiude il gioco, la partita aspetta (un'ora in solitaria) e si riprende da dove era, anche da un altro computer.
- **Niente stalli:** nelle battaglie lunghe le cure si affievoliscono, così due guaritori non tengono in piedi lo scontro all'infinito.

## Immagini

| | |
|---|---|
| ![Battaglia](docs/img/battaglia.png) | ![Vulcano](docs/img/vulcano.png) |
| *Una battaglia nella palude: campi in fiamme e cerchi d'incantesimo* | *Vulcano: colonne di luce* |
| ![Altopiano](docs/img/altopiano.png) | ![Deserto](docs/img/deserto.png) |
| *Altopiano innevato* | *Deserto* |
| ![Mercante](docs/img/mercante.png) | ![Mercato](docs/img/mercato.png) |
| *Trattare con un mercante: prezzo, pazienza, commessa del giorno* | *Mercato fra giocatori e mercanti* |
| ![Banco della bottega](docs/img/bottega.png) | ![Forgia](docs/img/forgia.png) |
| *Bottega: lavorazioni al banco* | *Bottega: forgia da progetto* |
| ![Mestieri](docs/img/mestieri.png) | ![Equipaggiamento](docs/img/roster.png) |
| *Mestieri: gradi, talenti, seconda scuola e reazione* | *Equipaggiamento e borsa di battaglia* |
| ![Mappa del mondo](docs/img/mappa_mondo.png) | ![Tutorial](docs/img/tutorial.png) |
| *La mappa della campagna, dipinta con PixelLab* | *Il tutorial guidato* |
| ![Bottino](docs/img/bottino.png) | ![Vittoria](docs/img/vittoria.png) |
| *Presagio «Vento di burrasca» e una pergamena lasciata a terra* | *Fine battaglia: bottino, materiali e maestria* |
| ![Missione cooperativa](docs/img/missione.png) | ![Traguardi](docs/img/traguardi.png) |
| *Missione cooperativa* | *Traguardi* |
| ![Accesso](docs/img/accesso.png) | ![Palude](docs/img/palude.png) |
| *Schermata di accesso* | *Palude* |

Le quattro viste della stessa mappa:

![Telecamera](docs/img/telecamera.gif)

I 256 colori del gioco (anche in [formato GIMP](docs/palette.gpl), che si apre pure con Aseprite e Krita):

![Palette](docs/img/palette.png)

I personaggi delle venti classi (riposo, azione, KO e camminata; il blu diventa il colore della squadra):

![Personaggi](docs/img/sprite_sheet.png)

Le stesse classi per i cinque popoli (umani, silvani, rocciosi, alati, ondini):

![Popoli](docs/img/popoli.png)

Ogni classe ha un ritratto per ciascun popolo, cento in tutto, nei colori delle due squadre:

![Ritratti](docs/img/ritratti.png)

Le 228 icone degli oggetti: basi, leggendari, gemme nelle cinque purezze, materiali, consumabili e pergamene:

![Icone degli oggetti](docs/img/icone.png)

## Come si gioca

| Comando | Effetto |
|---|---|
| clic sulla mappa | sceglie la casella (movimento o bersaglio) |
| Q / E | ruota la mappa fra le quattro viste isometriche |
| rotella | zoom |
| tasto centrale | orbita; con Maiusc sposta la vista |
| F11 | finestra o schermo intero (la scelta resta salvata) |
| «Fine turno» | sempre in fondo al pannello; poi si sceglie dove guardare |
| «Mossa IA» | fa giocare all'IA la prossima mossa dell'unità |
| «Abbandona» | resa, con un secondo clic di conferma |

Ogni unità, nel suo turno, può muoversi e agire una volta. Prima di confermare un attacco vedi danno e probabilità di colpire. Tieni d'occhio gli Statuti in alto: violarli costa caro.

## Architettura

```
core/        motore di regole deterministico in Rust (solo interi, nessuna dipendenza obbligatoria)
cli/         demo da terminale: battaglia fra IA e verifica del replay
server/      server autoritativo: axum, WebSocket, SQLite (sqlx), Argon2id
client-ext/  estensione GDExtension in Rust che porta core/ dentro Godot
client/      client Godot 4.7 (GDScript, renderer Compatibility)
tools/       generatori di pixel-art e audio, script dei pacchetti
deploy/      servizio systemd, script d'installazione, Caddyfile
docs/        documentazione
```

**Un solo motore di regole per tutti.** Lo stesso `tactica-core` gira:

- sul server, che risolve le azioni;
- nel client, per anteprime, caselle raggiungibili, suggerimenti dell'IA e schermaglia offline;
- nei test.

Il motore è deterministico (SplitMix64 con seed, solo aritmetica intera), quindi i replay si riproducono identici e non ci sono desincronizzazioni.

```
 client Godot ──intenzioni (WebSocket)──▶ server ──▶ tactica-core ──▶ SQLite
      ▲                                     │
      └──────── eventi + stato pubblico ────┘
```

## Compilare ed eseguire

Servono **Rust** (edizione 2024), **Godot 4.7** e **Python 3** con Pillow, numpy e scipy (più ffmpeg), questi ultimi solo per rigenerare grafica e audio.

```bash
cargo test
```

```bash
cargo run --release -p tactica-server
```

```bash
cargo build -p tactica-godot && godot --path client
```

Altri comandi utili:

```bash
cargo run --release -p tactica-cli -- 12345
```

```bash
cargo run --release -p tactica-core --example balance 1000
```

```bash
cargo run --release -p tactica-core --example catalogo > docs/CATALOGO.md
```

```bash
godot --path client -- --offline
```

```bash
python3 tools/pixelart/build.py
```

```bash
python3 tools/audio/music.py
```

```bash
python3 tools/audio/sfx.py
```

In ordine: una battaglia fra IA nel terminale con il seed 12345; 1000 battaglie simulate per verificare il bilanciamento; il catalogo dei contenuti riscritto dal motore; una schermaglia locale senza server; la rigenerazione di tutta la grafica; la rigenerazione delle musiche (servono numpy e ffmpeg) e degli effetti sonori.

## Server su Debian

```bash
cargo build --release -p tactica-server
```

```bash
sudo deploy/install.sh --domain gioco.esempio.it --email tua@email.it
```

Lo script installa il servizio systemd (utente effimero, dati in `/var/lib/tactica`, backup automatici) e configura Caddy con un certificato Let's Encrypt. Si può rilanciare per gli aggiornamenti; `--dry-run` mostra i comandi senza eseguirli. Dettagli e variabili di configurazione: [docs/SERVER.md](docs/SERVER.md).

## Pacchetti per i giocatori

```bash
tools/package/build.sh --server https://gioco.esempio.it
```

Crea `dist/tactica-linux.tar.gz` (circa 40 MB) e `dist/tactica-windows.zip` (circa 49 MB). Basta estrarli e avviare l'eseguibile; l'indirizzo del server è in `server.txt` e si cambia anche dalla schermata di accesso. Requisiti di compilazione: [docs/CLIENT.md](docs/CLIENT.md#pacchetti-per-i-giocatori).

## Documentazione

| Documento | Contenuto |
|---|---|
| [docs/SERVER.md](docs/SERVER.md) | API HTTP e WebSocket, progressione, bottega, mercato, mercanti, nemesi, clan, stagioni, cooperative, guerre, tornei, campagna, installazione |
| [docs/CLIENT.md](docs/CLIENT.md) | client Godot, schermate, controlli, pacchetti, modalità automatica per i test |
| [docs/meccaniche.md](docs/meccaniche.md) | formule di combattimento, elementi e campi, mestieri, IA, bilanciamento, determinismo |
| [docs/CATALOGO.md](docs/CATALOGO.md) | tutto il contenuto: classi, abilità, talenti, status, oggetti, gemme, ricette (scritto dal motore) |
| [docs/ESPANSIONE.md](docs/ESPANSIONE.md) | il progetto della versione 6 delle regole |
| [docs/ARTE.md](docs/ARTE.md) | specifiche per sostituire la grafica con pixel-art disegnata a mano |
| [tools/pixelart/README.md](tools/pixelart/README.md) | generatore della pixel-art |

## Stato e prossimi passi

Il gioco è completo e giocabile. Ci sono test end-to-end per tutte le modalità online (bot che giocano contro il server) e una modalità automatica del client per le prove e le schermate.

Prossimi passi:

1. **Prova sul campo** con altri giocatori.
2. **PvP classificato a livelli normalizzati.**
3. **Grafica e musiche disegnate a mano:** il kit per il pixel artist è pronto ([docs/ARTE.md](docs/ARTE.md)).

## Licenza

Tactica è software libero: codice, grafica e audio sono distribuiti secondo la [GNU General Public License v3.0 o successiva](LICENSE).

I pacchetti per i giocatori includono il motore [Godot Engine](https://godotengine.org) (licenza MIT). Le dipendenze Rust hanno licenze compatibili (MIT, Apache-2.0, MPL-2.0, Zlib e simili).

---

## In English

**Tactica** is an original turn-based fantasy tactics game with pixel art, playable solo, co-op or competitively on a self-hosted server. The game text is in Italian.

- **Isometric battles** on seeded procedural maps with height, with four isometric views. Pixel art at 960×540 in a single 256-colour palette, scaled by whole numbers; terrain is painted pixel by pixel for every map, and trees fade when they would hide a unit or a highlighted tile. Reachable tiles and attack/spell ranges are highlighted.
- **Deep combat:** eight elements with nine reactions (wet targets conduct lightning and freeze, frozen ones shatter), tile fields such as fire, ice, mist and brambles, 23 statuses, criticals, pincers, pushes and falls, and 12 battle-wide omens.
- **Statutes:** random battle rules; breaking one gets a unit suspended, then expelled.
- **Characterful AI:** twelve temperaments drive how enemies fight; every opponent has a name, a people, talents and its own lines, and the ones who beat you may return as a nemesis.
- **Progression:** 20 classes, 160 abilities, 120 talents, a second school, reactions and permanent legacies. Abilities are learned from equipment and mastered with resonance points.
- **Loot:** six rarities up to mythic, 54 bases, 102 graded affixes, gems, rune words, sets, curses and 41 legendaries.
- **Crafting:** four trades with twenty levels, fourteen bench operations, gem fusion, transmutation, blueprints and 34 alchemy recipes.
- **Economy:** a player market with listings, auctions, buy orders and mail, plus eight AI merchants who haggle, remember you, hand out daily contracts and trade on the player market too.
- **465 achievements** in 21 categories.
- **Art:** 20 classes for five peoples, each with its own battle sprite and portrait (100 portraits), and 228 item icons. The first twelve classes, their human portraits and 98 icons were made with PixelLab; everything else is drawn by the Python programs in `tools/pixelart`.
- **Reconnect:** drop out or close the game and you resume the same battle; solo matches wait for you for an hour.
- **Modes:** single-player campaign with tutorial, PvE, offline skirmish, ELO-matched PvP, 2-6 player co-op clan missions, clan wars (up to 6v6), clan tournaments, ranked seasons.
- **Tech:**
  - deterministic rules engine in Rust (`core/`), shared by the authoritative server (axum, WebSocket, SQLite) and the Godot 4.7 client (GDExtension);
  - replays are seed plus actions;
  - Debian/systemd install script with Caddy TLS;
  - Linux and Windows client packages.
- **License:** GPL-3.0-or-later.

Quick start: `cargo test`, then `cargo run --release -p tactica-server` and `cargo build -p tactica-godot && godot --path client`.
