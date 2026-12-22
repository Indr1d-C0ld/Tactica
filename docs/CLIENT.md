# Client Godot

Il progetto Godot 4.7 è in `client/`; l'estensione Rust (GDExtension) che porta `tactica-core` dentro Godot è in `client-ext/`.

Il gioco è disegnato a **960×540 pixel**, 16:9, con **256 colori**:

- **Schermo:** ogni pixel del gioco è un quadrato di pixel dello schermo (×2 su 1920×1080, ×4 su 3840×2160). Se l'ingrandimento intero lascerebbe bordi troppo larghi si riempie la finestra. Alla prima partenza il client sceglie da solo fra finestra e schermo intero; F11 o il pulsante «Schermo» cambiano, e la scelta resta in `user://view.cfg`.
- **Palette:** l'ultimo passaggio (`shaders/palette.gdshader`) porta ogni pixel sul colore più vicino fra i 256 di `assets/palette.png`, con una tabella 64×64×64 già calcolata.
- **Mappa:** un'isola sospesa in isometria 2:1. La casella è un rombo di 32×16 pixel e un livello di altezza vale 10 pixel. Il terreno lo dipinge l'estensione Rust (`client-ext/src/paint.rs`), una volta per ciascuna delle quattro viste: sommità, fianchi, bordi sfumati fra terreni diversi, ombre, cascate e quattro fotogrammi per acqua e lava.
- **Vegetazione:** 69 disegni, scelti in base all'ambiente. Quelli che coprono un'unità o una casella evidenziata diventano trasparenti; se è il rilievo a coprire un'unità, se ne vede la sagoma col colore della squadra.
- **Personaggi:** sprite chibi verticali. A seconda dell'angolo da cui li guardi mostrano la vista frontale o posteriore, specchiata quando serve.
- **Telecamera:** ortogonale, agganciata ai pixel, con zoom per numeri interi. La rotazione si ferma sempre su una delle quattro viste isometriche. Il tasto centrale orbita e inclina: solo durante l'inclinazione i pixel del terreno non sono più quadrati.
- **Caselle evidenziate:** all'inizio del proprio turno compaiono subito, in azzurro, le caselle raggiungibili. Scegliendo un'abilità tutta la sua portata si colora di rosso (pieno dove c'è un'unità, tenue altrove); per gli oggetti in verde. Le caselle pulsano e hanno un bordo chiaro, visibili su ogni terreno.
- **Sopra la scena:** barre degli HP, colore di squadra e numeri fluttuanti, sempre leggibili.

Le texture vengono da `tools/pixelart` (vedi il suo README). Tutto è pixel-art originale:

- **Font:** due bitmap disegnati a pixel, uno da 15 pixel per i testi e uno da 11 per le note; i titoli sono il primo raddoppiato.
- **Finestre:** cornici d'oro sbalzato su blu notte, con borchie agli angoli.
- **Fondali:** uno per ambiente (prateria, palude, altopiano, deserto, vulcano), con cielo, monti e un mare di nuvole.
- **Personaggi:** sprite diversi per classe e popolo; cento ritratti 64×64 (venti classi per cinque popoli) nella scheda dell'unità e nel roster.
- **Effetti:** disegnati dal vivo dall'estensione Rust (`client-ext/src/fx.rs`) su una tela di 960×540, nei colori della palette.

![Battaglia](img/battaglia.png)
![Battaglia ruotata](img/battaglia_ruotata.png)
![Anteprima di un attacco](img/anteprima.png)
![Equipaggiamento](img/roster.png)
![Mestieri](img/mestieri.png)
![Recluta](img/recluta.png)
![Bottega, le gemme](img/gemme.png)
![Mercante](img/mercante.png)
![Emporio](img/negozio.png)
![Tornei](img/tornei.png)
![Clan](img/clan.png)
![Stanza di una missione cooperativa](img/stanza.png)
![Stagione](img/stagione.png)
![Statistiche del mondo](img/statistiche.png)

## Campagna, audio ed effetti

- **Campagna:** «Le Terre di Velmara», dal pulsante nella scheda Gioca. Ha una mappa del mondo su pergamena con 5 regioni e 15 tappe; l'ultima tappa di ogni regione è la caccia a un campione. Si sblocca una tappa alla volta e la storia si legge nel pannello laterale. La prima tappa è un tutorial: un riquadro spiega movimento, abilità e anteprime, fine turno e direzione, statuti.
- **Movimento:** le unità camminano casella per casella lungo il percorso, con i passi animati e un piccolo salto nei cambi di altezza.
- **Effetti degli incantesimi:** ogni abilità ha una messa in scena in più tempi: cerchio d'incantesimo e preparazione, volo o tracciato, impatto, strascico. Elemento, potenza e area cambiano forme, particelle, luce e durata; critici, reazioni elementali e KO hanno un segno proprio, con scossa e fermo immagine all'impatto.
- **Campi e presagi:** fiamme, ghiaccio, bruma, miasma, suolo sacro e rovi sono animati sulle caselle; il presagio della battaglia appare in un cartiglio all'inizio e resta nella barra in alto.
- **Battute:** le unità parlano in un fumetto, secondo il carattere, all'inizio, dopo un colpo grosso, quando cade un compagno, quando vincono.
- **Audio:** tutto originale e sintetizzato in codice, in stile anni '90: FM a operatori come la Sound Blaster (OPL3) e strumenti orchestrali con riverbero come i moduli MIDI tipo MT-32.
  - **Musiche:**
    - menu (re maggiore, flauto e corno su archi e arpa);
    - mappa del mondo (6/8, flauto e pizzicati);
    - battaglia (la minore, ottoni e lead FM);
    - battaglia fra giocatori e clan (mi minore, FM marcata);
    - campione (re minore, coro, organo e timpani);
    - bottega (fa maggiore, swing; per Mercato e Bottega);
    - fanfare di vittoria e sconfitta.

    Le musiche sono in loop senza giunture e si alternano con una breve dissolvenza.
  - **Effetti (108):**
    - **armi:** taglio, colpo pesante, affondo, contundente, freccia, lancio;
    - **colpi:** normale, fatale, mancato, parata, KO;
    - **elementi:** preparazione, volo e impatto degli otto elementi, reazioni elementali, risucchio;
    - **status:** un suono per ogni famiglia di status;
    - **oggetti:** pozione, bomba, pergamena, rianimazione, MP;
    - **bottino:** caduta e raccolta;
    - **statuti:** gong della violazione, sospensione, espulsione;
    - **progressi:** livello, padronanza, inizio del proprio turno;
    - **passi:** diversi per erba, roccia, sabbia, acqua, boscaglia;
    - **lava:** bruciatura;
    - **interfaccia:** clic, passaggio del mouse, conferma, annulla, errore, schede;
    - **gestione:** equipaggiare, togliere, comprare, vendere, forgiare, incantare, smantellare, alchimia, recluta, cambio di classe.

    Taglio, colpi e passi variano un po' di intonazione a ogni uso.

  Il pulsante «Audio» nel menu attiva o disattiva tutto; con `--mute` il gioco parte senza audio.
- **Turni:** il gioco è a turni. Nelle partite in solitaria non c'è limite di tempo; il limite per turno vale solo quando altri giocatori aspettano.

## Avvio

```bash
cargo build -p tactica-godot
```

```bash
godot --path client
```

L'estensione viene caricata da `target/debug/libtactica_godot.so`, oppure da `target/release/` nelle build di rilascio; i percorsi sono in `client/tactica.gdextension`. Va ricompilata dopo ogni modifica al core.

Per aprire il progetto nell'editor:

```bash
godot --path client --editor
```

## Pacchetti per i giocatori

```bash
tools/package/build.sh --server https://gioco.esempio.it
```

Lo script esporta il gioco con i modelli di Godot e crea due archivi in `dist/`:

| Archivio | Dimensione | Contenuto |
|---|---|---|
| `tactica-linux.tar.gz` | circa 40 MB | `Tactica.x86_64`, `Tactica.pck`, `libtactica_godot.so` |
| `tactica-windows.zip` | circa 49 MB | `Tactica.exe`, `Tactica.pck`, `tactica_godot.dll` (Windows 10/11 a 64 bit) |

In entrambi ci sono anche `server.txt`, con l'indirizzo del server predefinito, e `LEGGIMI.txt`. Il giocatore estrae l'archivio e avvia l'eseguibile. L'indirizzo si può cambiare nella schermata di accesso, oppure per sempre in `server.txt`; `-- --server=URL` ha la precedenza su entrambi. Con `tools/package/build.sh … linux` (o `windows`) si crea un solo pacchetto.

Requisiti, già installati su questa macchina:

- **Modelli di esportazione di Godot 4.7.2** in `~/.local/share/godot/export_templates/4.7.2.stable/`. Ci sono solo quelli per Linux e Windows x86_64, presi dall'archivio ufficiale (verificato con SHA-512).
- **Per Windows, llvm-mingw** (release 20261020, verificata con SHA-256) in `~/Android/llvm-mingw`, più il target Rust `x86_64-pc-windows-gnullvm`. La DLL usa solo librerie di sistema di Windows (UCRT), quindi non servono altri file.

Il pacchetto Windows è stato provato con Wine, offline e contro un server locale.

## Schermate

- **Accesso:** indirizzo del server, accesso o registrazione, schermaglia offline contro l'IA senza server.
- **Menu:**
  - **Gioca:** scelta di fino a 4 unità, coda PvE o PvP, annullamento della coda.
  - **Roster:** fino a 12 unità, in quattro pagine:
    - **Scheda:** ritratto, carattere, storia, statistiche con ciò che le compone, abilità usabili, congedo;
    - **Equipaggiamento:** quattro slot e borsa; l'inventario si filtra e ogni oggetto mostra il confronto con quello indossato;
    - **Mestieri:** le venti classi con grado, requisiti mancanti, talenti, seconda scuola, reazione e progressi di risonanza;
    - **Recluta:** popolo, classe e nome, con anteprima. Sotto l'elenco ci sono i «Conti in sospeso»: le nemesi, con taglia e trascorsi.
  - **Mercato:**
    - **Tra giocatori:** vetrina con filtri, annunci e aste, vendita con prezzo consigliato e storico, richieste d'acquisto, i propri affari;
    - **Mercanti:** il banco di ognuno, con ritratto, battute, pazienza, borsa, fiducia, trattativa e commessa del giorno;
    - **Emporio:** gli oggetti del catalogo, sempre disponibili;
    - **Posta:** ricavi, rimborsi e consegne da ritirare.
  - **Bottega:** livelli dei quattro mestieri e sei pagine: Banco (lavorazioni con costo, probabilità, rischio e anteprima), Gemme, Trasmuta, Forgia, Alchimia, Materiali.
  - **Clan:** fondazione, adesione, inviti ricevuti, membri e ruoli, inviti, espulsioni, motto, apertura, uscita. Da qui si gestiscono anche le **missioni cooperative**: apri una stanza scegliendo la difficoltà, vedi ed entri nelle stanze del clan, avvii la missione se sei il capostanza. C'è anche la sezione **Guerre fra clan**:
    - ELO e record del clan;
    - dichiarazione di guerra a un altro clan (capo o ufficiali);
    - guerre in arrivo da accettare o rifiutare, e guerre da annullare;
    - schieramento con i "pronti" dei comandanti;
    - storico con l'ELO del clan prima e dopo.
  - **Stagione:** tempo rimanente, premi, il tuo punteggio, classifiche di giocatori e clan, stagioni passate.
  - **Tornei:** organizzazione, iscrizione, avvio; tabellone a colonne per turno con vincitori evidenziati e pulsante «Schierati» per gli incontri del proprio clan.
  - **Statistiche**, in quattro sezioni:
    - **Profilo:** partite, vittorie, serie attuale e migliore, miglior ELO, precisione, grafico dell'andamento ELO, risultati per modalità e per ambiente, statistiche di ogni unità del roster;
    - **Le mie partite:** storico filtrabile per modalità, a pagine, con esito, variazione ELO, monete e avversari; «Dettagli» apre il riepilogo unità per unità (danni inflitti e subiti, cure, KO, colpi a segno, violazioni);
    - **Classifica:** i primi 50 per ELO;
    - **Mondo:** grafici delle partite e dei nuovi giocatori negli ultimi 30 giorni, modalità, popoli, classi, ambienti e statuti.
  - **Traguardi:** riepilogo, filtri per categoria (con il conteggio di ognuna) e per stato, e per ogni traguardo icona della categoria, medaglia del grado, progresso, data di sblocco e percentuale di giocatori che ce l'hanno. Le icone sono di PixelLab (`client/assets/achievements/`). Quando se ne sblocca uno compare un avviso con la medaglia e le monete guadagnate.
  - **Admin** (solo amministratori): panoramica del server, utenti (ricerca, sospensione, monete, password, disconnessione, ruolo), connessioni aperte, ultime partite, tornei (annullamento, assegnazione di un incontro, proroga e applicazione delle scadenze), impostazioni di gioco, chiusura anticipata della stagione, backup e registro delle azioni.
  - **Avvisi:** sotto l'intestazione compaiono il messaggio del giorno e l'avviso di manutenzione.
  - **Account** (pulsante in alto): cambio della password (le altre sessioni si chiudono) e cancellazione dell'account, con password e conferma.
- **Rientro in partita:** se la connessione cade durante una battaglia compare un avviso e il client riprova ogni 3 secondi finché non rientra; se si chiude il gioco, al prossimo accesso la partita in corso si riapre da sola.
- **Pannello di battaglia:** abilità e consumabili scorrono; «Fine turno», le direzioni, «Mossa IA» e «Abbandona» (con conferma) restano sempre visibili in fondo. Quando le cure si affievoliscono, la barra in alto ne mostra la percentuale.
- **Versione:** il client manda al server la sua versione di compatibilità (mostrata nella schermata d'accesso); se il server ne richiede un'altra, l'accesso spiega di scaricare l'ultima versione.

![Statistiche](img/statistiche_profilo.png)
![Riepilogo di una partita](img/statistiche_dettaglio.png)
![Pannello admin](img/admin_panoramica.png)
![Gestione di un utente](img/admin_utente.png)
- **Battaglia:**
  - **Mappa:** isometrica, al centro fra i due pannelli.
  - **Pannello sinistro:** scheda dell'unità attiva (o di quella sotto il mouse) e azioni: muovi, abilità con costo in MP, fine turno con scelta della direzione, suggerimento dell'IA, abbandono.
  - **Anteprima al passaggio sul bersaglio:** area d'effetto, danni, probabilità di colpire e di critico per ogni unità, tenaglia e reazione elementale in arrivo, avviso se l'azione viola uno statuto.
  - **Registro degli eventi** in italiano, con numeri fluttuanti per danni, cure, mancati, sanzioni e livelli.
  - **Status alterati:** icone colorate sopra la barra degli HP, elenco con i turni rimanenti nella scheda dell'unità, scritte fluttuanti (status applicato, "resiste", "Zzz"), probabilità di status nell'anteprima dell'attacco.
  - **Fine partita:** risultato, ELO, punteggio stagionale, monete (con il bonus del clan), punti clan, bottino, materiali, esperienza, maestria e punti risonanza per unità, notizie sulle nemesi.

Comandi:

- clic sinistro per scegliere la casella, clic destro per annullare;
- Q/E o i pulsanti ⟲/⟳ ruotano di 90°, da una vista isometrica all'altra; R o "Vista" riporta la vista iniziale;
- rotella per lo zoom;
- tasto centrale trascinato: orbita e inclinazione (con Maiusc sposta la vista);
- F11 passa da finestra a schermo intero.

## Divisione dei compiti

- **Partite online:** il client invia solo intenzioni e riceve eventi più lo snapshot pubblico. Con `TacticaEngine.from_snapshot` calcola in locale caselle raggiungibili, bersagli, anteprime e suggerimenti; la risoluzione resta al server.
- **Schermaglia offline:** `TacticaEngine.new_local` crea una battaglia completa.
- **Scambio dati:** i dati strutturati passano come testo JSON. Snapshot ed eventi vengono letti dal testo grezzo del messaggio (`set_snapshot_from_message`, `describe_message_events`), così i numeri non passano dalle conversioni float di GDScript.

## Modalità automatica (test e dimostrazioni)

Argomenti dopo `--`:

| Argomento | Effetto |
|---|---|
| `--autoplay` | gioca da solo con i suggerimenti dell'IA |
| `--offline` | schermaglia locale |
| `--server=URL` | server da usare |
| `--user=… --pass=…` | credenziali; se l'account non esiste viene registrato |
| `--mode=pve`, `--mode=pvp` oppure `--mode=coop` | modalità della partita |
| `--role=host` oppure `--role=guest`, `--clan=SIGLA` | solo in cooperativa: chi fonda il clan e apre la stanza, e chi entra |
| `--mode=war --role=host` oppure `--role=guest`, `--clan=SIGLA --enemy=SIGLA` | guerra fra clan: ognuno fonda il proprio clan; l'host dichiara guerra e il guest accetta |
| `--mode=campaign` | gioca la prima tappa disponibile della campagna |
| `--mode=tour` | visita tutte le schermate del menu, le fotografa (con `--shots`) ed esce |
| `--mode=affari` | preme davvero i pulsanti di roster, bottega, mercato, mercanti, Emporio e posta e scrive le risposte (righe `AFFARI …`) |
| `--seed=N` | schermaglia locale con un seme fisso |
| `--shots=CARTELLA` | salva schermate dei momenti salienti |
| `--film=MS` | in battaglia salva 60 fotogrammi, uno ogni MS millisecondi, nella cartella di `--shots`; con `--film-from=S` comincia dopo S secondi |
| `--paced` | con `--autoplay`: gioca alla velocità normale, con animazioni ed effetti completi |
| `--test-mouse` | con `--autoplay`: spinge nella finestra un passaggio e un clic del mouse su una casella raggiungibile e visibile, ed esce con 0 se la casella si evidenzia e l'unità ci va (1 altrimenti). Funziona anche senza schermo (`--headless`) |
| `--test-panel` | con `--autoplay --offline`: chiude otto turni con clic veri su «Fine turno» e su una direzione, senza muoversi né agire, metà delle volte col pannello pieno; esce con 1 se un pulsante è fuori dallo schermo |
| `--test-reconnect` | con `--autoplay --server=URL`: a metà partita fa cadere la connessione, rientra e finisce la partita; scrive `RIENTRO turno A -> B` |

In modalità online, se il roster è vuoto il client:

1. recluta una squadra;
2. compra e equipaggia la Verga di brina;
3. fotografa le schede del menu;
4. gioca;
5. mostra le ricompense e chiude.

Esempi:

```bash
godot --path client -- --autoplay --offline --shots=/tmp/shots
```

```bash
godot --path client -- --autoplay --server=http://127.0.0.1:7777 --user=prova --pass=password-lunga
```

Per una prova senza finestra (niente schermate):

```bash
godot --headless --path client -- --autoplay --offline
```
