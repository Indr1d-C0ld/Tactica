# Server di gioco

Binario `tactica-server` (crate `server/`). Gestisce account, roster persistente, partite PvE e PvP via WebSocket, replay e statistiche. I dati stanno in SQLite in modalità WAL.

**Il server è l'unica autorità:**

- il client invia solo intenzioni;
- il server le valida con lo stesso motore `tactica-core` e risolve i tiri;
- il seed resta segreto fino a fine partita, così nessun client può prevedere colpi o mancati;
- a fine partita il seed è pubblico nel replay.

## Avvio locale

```bash
cargo run --release -p tactica-server
```

La configurazione si fa con variabili d'ambiente:

| Variabile | Predefinito | Significato |
|---|---|---|
| `TACTICA_ADDR` | `127.0.0.1:7777` | indirizzo di ascolto |
| `TACTICA_DB` | `sqlite://tactica.db` | database (`sqlite::memory:` per le prove) |
| `TACTICA_TURN_SECS` | `60` | tempo per turno quando più umani sono in partita (PvP, cooperativa, guerre); alla scadenza l'IA completa il turno. Nelle partite in solitaria non c'è limite |
| `TACTICA_RESUME_SECS` | `3600` | quanto una partita in solitaria aspetta chi ha perso la connessione prima di farla finire all'IA |
| `TACTICA_AI_DELAY_MS` | `400` | pausa tra i turni dell'IA, perché il client possa seguirli |
| `TACTICA_SESSION_DAYS` | `30` | durata dei token di accesso |
| `TACTICA_BACKUP_DIR` | vuoto (backup disattivati) | cartella dei backup (`VACUUM INTO`, coerenti anche a server attivo) |
| `TACTICA_BACKUP_EVERY_HOURS` | `24` | frequenza dei backup |
| `TACTICA_BACKUP_KEEP` | `14` | quanti backup conservare |
| `TACTICA_SEASON_DAYS` | `28` | durata di una stagione classificata |
| `TACTICA_COOP_MIN_PLAYERS` | `2` | giocatori minimi per avviare una missione cooperativa |
| `TACTICA_WAR_MIN_PLAYERS` | `1` | giocatori minimi per lato in una guerra fra clan |
| `TACTICA_AUTH_PER_MINUTE` | `30` | richieste di accesso o registrazione al minuto per indirizzo IP |
| `TACTICA_REGISTER_PER_HOUR` | `5` | registrazioni all'ora per indirizzo IP |
| `TACTICA_ACHIEVEMENT_COINS` | `1` | `0` spegne all'avvio le monete in premio per i traguardi (poi si riaccendono dal pannello admin) |
| `TACTICA_TOURNAMENT_MATCH_HOURS` | `72` | ore per giocare un incontro di torneo prima che vada a tavolino |
| `TACTICA_ADMINS` | (vuoto) | nomi utente amministratori, separati da virgole: lo diventano all'avvio (o alla registrazione, se l'account non esiste ancora) |
| `RUST_LOG` | `info,sqlx=warn` | livello dei log |

## API HTTP

Le rotte indicate con 🔒 richiedono l'header `Authorization: Bearer <token>`.

| Metodo e rotta | Descrizione |
|---|---|
| `POST /api/register` `{username, password}` | crea l'account e restituisce `{token, username}`. Nome: 3-20 caratteri `[A-Za-z0-9_]`; password: almeno 8 caratteri |
| `POST /api/login` | come sopra |
| `POST /api/logout` 🔒 | invalida il token |
| `GET /api/me` 🔒 | profilo, ELO, monete e roster; `is_admin`, messaggio del giorno (`motd`) e `maintenance` |
| `GET /api/classes` | classi con requisiti di sblocco, statistiche al livello 1, abilità innate e imparabili (con soglia RP e oggetti che le insegnano) |
| `GET /api/items` | catalogo degli oggetti: slot, classi, bonus, abilità insegnata, prezzo, disponibilità al negozio |
| `GET /api/roster` 🔒 | elenco delle unità del roster |
| `POST /api/roster` 🔒 `{name, class, people?}` | recluta un'unità di classe base (massimo 12), già equipaggiata con il kit iniziale; riceve un carattere e una storia. Con il nome vuoto lo sceglie il server, secondo il popolo. Classi base: `vanguard`, `scout`, `arcanist`, `mender` |
| `DELETE /api/roster/{id}` 🔒 | congeda un'unità; il suo equipaggiamento torna nell'inventario |
| `PUT /api/roster/{id}/equipment` 🔒 `{items:[...]}` | imposta l'intero equipaggiamento (al massimo un oggetto per slot, adatto alla classe). Tutto o niente: i vecchi oggetti tornano nell'inventario, i nuovi ne vengono prelevati |
| `PUT /api/roster/{id}/bag` 🔒 `{items:[...]}` | prepara la borsa di battaglia (al massimo 2 consumabili, 4 per l'Alchimista, presi dall'inventario; i precedenti vi tornano) |
| `PUT /api/roster/{id}/class` 🔒 `{class}` | cambia classe se è sbloccata (403 altrimenti, con il requisito); gli oggetti non adatti tornano nell'inventario |
| `PUT /api/roster/{id}/job` 🔒 `{talents?, second?, reflex?}` | scelte di maestria: tre talenti (0 = nessuno, 1 o 2 = strada), seconda scuola e reazione (stringa vuota per toglierle). I campi assenti restano com'erano |
| `GET /api/nemeses` 🔒 | le proprie nemesi, prima quelle ancora in giro |
| `GET /api/inventory` 🔒 | monete e oggetti non equipaggiati |
| `POST /api/shop/buy` 🔒 `{item}` | compra un oggetto (solo quelli marcati `in_shop`) |
| `POST /api/shop/sell` 🔒 `{item}` | vende a metà prezzo un oggetto non equipaggiato |
| `/api/craft…`, `/api/market…`, `/api/mail…`, `/api/merchants…` 🔒 | bottega, mercato, posta e mercanti: tabelle nelle sezioni dedicate |
| `GET /api/players/{name}` | statistiche personali: vittorie, sconfitte, totali, classi, roster, ultime partite |
| `GET /api/leaderboard?limit=20` | classifica ELO |
| `GET /api/stats` | statistiche globali: classi (uso, % vittorie, medie), biomi, statuti |
| `GET /api/stats/trends` | ultimi 30 giorni (partite, nuovi account, giocatori attivi al giorno), modalità, popoli (schieramenti e % vittorie), turni e durata medi |
| `GET /api/me/matches?mode=&offset=&limit=` 🔒 | storico delle proprie partite: esito, ELO prima e dopo, monete, alleati e avversari, le proprie unità con danni, cure, KO ed esperienza |
| `GET /api/me/stats` 🔒 | statistiche personali: serie di vittorie attuale e migliore, miglior ELO, precisione, andamento ELO (ultime 120 partite), per modalità, per ambiente e per unità del roster |
| `GET /api/matches/{id}/summary` 🔒 | riepilogo di una partita: statuti, giocatori con esito ed ELO, tutte le unità con danni inflitti e subiti, cure, KO, colpi a segno e violazioni |
| `GET /api/matches/{id}` | replay: setup con seed, azioni, hash finale e versione delle regole (`rules_version`): il replay si riproduce solo con un motore della stessa versione |
| `GET /api/clans` | elenco dei clan con membri e punti della stagione |
| `POST /api/clans` 🔒 `{name, tag, motto?, open?}` | fonda un clan (costa 200 monete; nome di 3-24 caratteri, sigla di 2-5) |
| `GET /api/clans/{tag}` | dettaglio: membri e ruoli, punti stagionali, storico delle stagioni |
| `PUT /api/clans/{tag}` 🔒 `{motto?, open?}` | modifica il clan (solo il capo) |
| `POST /api/clans/{tag}/join` 🔒 | entra nel clan: libero se aperto, altrimenti serve un invito (massimo 20 membri) |
| `POST /api/clans/{tag}/invite` 🔒 `{username}` | invita un giocatore (capo o ufficiali) |
| `POST /api/clans/{tag}/kick` 🔒 `{username}` | espelle: il capo può espellere chiunque, gli ufficiali solo i membri |
| `POST /api/clans/{tag}/role` 🔒 `{username, role}` | nomina ufficiali o membri; assegnando `leader` il capo cede il comando |
| `POST /api/clans/leave` 🔒 | lascia il clan: il comando passa all'ufficiale più anziano, altrimenti al membro più anziano; l'ultimo che esce scioglie il clan |
| `GET /api/wars` 🔒 | guerre del proprio clan (aperte e ultime concluse) |
| `POST /api/wars` 🔒 `{tag}` | dichiara guerra a un clan (capo o ufficiale) |
| `POST /api/wars/{id}/accept`, `POST /api/wars/{id}/decline` 🔒 | il clan sfidato accetta o rifiuta (capo o ufficiale) |
| `POST /api/wars/{id}/cancel` 🔒 | annulla una guerra non ancora iniziata (capo o ufficiale di uno dei due clan) |
| `GET /api/tournaments` | elenco dei tornei (in corso, con iscrizioni aperte, conclusi) |
| `POST /api/tournaments` 🔒 `{name, max_clans}` | organizza un torneo da 2 a 16 clan (capo o ufficiale); il proprio clan è iscritto |
| `GET /api/tournaments/{id}` | iscritti con teste di serie e tabellone con turni, guerre e vincitori |
| `POST /api/tournaments/{id}/join`, `POST /api/tournaments/{id}/leave` 🔒 | iscrive o ritira il proprio clan finché le iscrizioni sono aperte |
| `POST /api/tournaments/{id}/start`, `POST /api/tournaments/{id}/cancel` 🔒 | il clan organizzatore avvia (almeno 2 clan) o annulla |
| `GET /api/campaign` 🔒 | campagna: regioni, tappe con stato (vinta o sbloccata), storia; la chiusura di una regione compare quando la si completa |
| `GET /api/seasons/current` | stagione in corso con classifica dei giocatori e dei clan |
| `GET /api/seasons` | tutte le stagioni |
| `GET /api/seasons/{number}` | classifica finale di una stagione |
| `GET /health` | `ok` |
| `GET /api/version` | versione richiesta ai client (`regole.protocollo`) |
| `PUT /api/me/password` 🔒 `{old, new}` | cambia la propria password: chiude tutte le sessioni e restituisce un nuovo `{token, username}` |
| `DELETE /api/me` 🔒 `{password}` | cancella il proprio account con roster, inventario e statistiche personali (non durante una partita); dal clan si esce come con «Lascia» |

Password: hash Argon2id. Token: nel database si salva solo il loro SHA-256.

**Limiti ai tentativi** (in memoria, si azzerano al riavvio). Oltre il limite la risposta è `429`:

- per indirizzo IP, richieste di accesso o registrazione al minuto e registrazioni all'ora (variabili nella tabella sopra);
- per nome utente, dopo 5 password sbagliate in 5 minuti l'accesso resta bloccato fino allo scadere dei 5 minuti, anche con la password giusta. Un accesso riuscito azzera il conteggio.

L'indirizzo è quello della connessione. Se la connessione arriva da localhost, cioè dal reverse proxy, conta l'**ultimo** indirizzo di `X-Forwarded-For`, quello aggiunto dal proxy: Caddy riscrive l'intestazione, Apache accoda il vero indirizzo a quello mandato dal client, quindi le voci precedenti (falsificabili) non contano.

**Connessioni WebSocket:** il server manda un ping ogni 30 secondi, così i proxy (Apache chiude i tunnel inattivi dopo `Timeout`, 300 secondi di base) non chiudono chi resta nel menu.

**Messaggi WebSocket:** al massimo 16 KB l'uno (oltre, la connessione si chiude). Ogni connessione ha 10 messaggi al secondo in media, con una scorta di 30 per i picchi (le mosse in partita non contano: la partita le elabora una per volta e valgono solo nel proprio turno); quelli in eccesso vengono scartati con l'avviso «troppi messaggi», e dopo 100 scarti la connessione si chiude.

**Versione del client:** il client manda la sua versione (`regole.protocollo`, es. `6.1`) nell'header `X-Tactica-Version` e nel parametro `v` del WebSocket. Se non coincide con quella del server, la risposta è `426` con l'invito a scaricare l'ultima versione; le richieste senza versione (curl, strumenti, test) passano. La versione unisce `RULES_VERSION` e `PROTOCOL_VERSION` di `tactica-core`: quando un aggiornamento rende inservibili i client vecchi (messaggi, snapshot o rotte cambiate) si incrementa `PROTOCOL_VERSION`, si pubblicano i nuovi pacchetti e si aggiorna il server.

**Password dimenticate:** non si raccolgono indirizzi email, quindi non c'è un recupero automatico; un amministratore la reimposta dal pannello. La schermata d'accesso lo spiega.

**Coda PvP per ELO:** chi entra in coda accetta avversari con uno scarto di ELO fino a 100 punti. Lo scarto cresce di 50 ogni 10 secondi d'attesa, e dopo 90 secondi si accetta chiunque, perché su un server con pochi giocatori nessuno resti in coda per sempre. A parità di condizioni si sceglie l'avversario con l'ELO più vicino. La coda si riesamina ogni 2 secondi.

Ogni unità del roster riporta anche:

- `equipment`: le chiavi degli oggetti equipaggiati;
- `usable`: le abilità usabili in battaglia con la configurazione attuale;
- `abilities`: l'avanzamento di ogni abilità (RP, soglia, padroneggiata, in addestramento);
- `unlocked_classes`: le classi a cui l'unità può passare;
- `temper` e `story`: carattere e storia;
- `jobs`: grado, punti e talenti di ogni classe praticata, con seconda scuola e reazione scelte.

## Progressione

- **Classi:** quattro di base (Avanguardia, Esploratore, Arcanista, Guaritore) e sedici da sbloccare. Ogni classe ha Colpo, un'abilità innata e una propria scuola da imparare con l'equipaggiamento.

  Cambiando classe, gli oggetti non adatti e i consumabili che non entrano nella nuova borsa tornano nell'inventario. Le reclute partono sempre da una classe base.
- **Risonanza:**
  - un oggetto equipaggiato che insegna un'abilità della scuola della classe attuale la rende subito usabile;
  - a fine partita l'abilità accumula punti risonanza (RP): 20 di base, più 10 se si vince, più 2 per azione fino a un massimo di 10 azioni;
  - alla soglia l'abilità è padroneggiata: resta usabile senza l'oggetto finché l'unità è in quella classe, o la porta come seconda scuola.
- **Maestria:** con gli stessi punti cresce il grado della classe giocata (1-10): talenti ai gradi 2, 5 e 8, seconda scuola dal 3, reazione dal 4, lascito al 10. Le regole sono in [meccaniche.md](meccaniche.md#mestieri-delle-unità), i contenuti nel [catalogo](CATALOGO.md#classi).
- **Economia:**
  - si parte con 400 monete;
  - ogni partita ne dà 120 se si vince, 70 in caso di pareggio, 40 se si perde;
  - il bottino si trova solo in battaglia, raggiungendo le unità sconfitte (sezione seguente); a fine partita arrivano anche materiali per la bottega.
- **IA in PvE:** una banda di avversari generati, con lo stesso numero di unità e gli stessi livelli della squadra del giocatore. L'equipaggiamento segue la rarità media di quello del giocatore; fino al livello medio 3 compaiono solo le classi di base.

| Classe | Requisiti |
|---|---|
| Spadaruna | livello 5, 1 abilità di Avanguardia padroneggiata, 1 abilità di Arcanista padroneggiata |
| Custode | livello 5, 1 abilità di Guaritore padroneggiata, 1 abilità di Avanguardia padroneggiata |
| Lama d'ombra | livello 8, 2 abilità di Esploratore padroneggiate, 1 abilità di Spadaruna padroneggiata |
| Dragone | livello 8, 2 abilità di Avanguardia padroneggiate, 1 abilità di Custode padroneggiata |
| Bardo | livello 6, 2 abilità di Guaritore padroneggiate, 1 abilità di Esploratore padroneggiata |
| Alchimista | livello 6, 1 abilità di Guaritore padroneggiata, 1 abilità di Arcanista padroneggiata |
| Geomante | livello 8, 1 abilità di Custode padroneggiata, 2 abilità di Arcanista padroneggiate |
| Invocatore | livello 10, 3 abilità di Arcanista padroneggiate, 1 abilità di Guaritore padroneggiata |
| Asceta | livello 5, 1 abilità di Avanguardia padroneggiata, 1 abilità di Esploratore padroneggiata |
| Negromante | livello 8, 2 abilità di Arcanista padroneggiate, 1 abilità di Guaritore padroneggiata |
| Cronomante | livello 10, 2 abilità di Arcanista padroneggiate, 1 abilità di Bardo padroneggiata |
| Danzalame | livello 8, 1 abilità di Esploratore padroneggiata, 1 abilità di Bardo padroneggiata |
| Berserker | livello 6, 2 abilità di Avanguardia padroneggiate |
| Artificiere | livello 7, 2 abilità di Esploratore padroneggiate, 1 abilità di Alchimista padroneggiata |
| Tempestario | livello 7, 1 abilità di Arcanista padroneggiata, 1 abilità di Esploratore padroneggiata |
| Oracolo | livello 9, 2 abilità di Guaritore padroneggiate, 1 abilità di Arcanista padroneggiata |

## Bottino e oggetti generati

**Come si trova.** Quando un'unità va KO può lasciare un oggetto sulla sua casella. Le unità KO non bloccano il passaggio. L'oggetto lo raccoglie chi si ferma su quella casella, purché sia della squadra avversaria di chi l'ha lasciato. È l'unico modo di trovare bottino. Gli oggetti raccolti vanno nell'inventario del giocatore che controlla l'unità, qualunque sia l'esito della partita; quelli rimasti a terra si perdono.

| Modalità | Chi lascia oggetti | Probabilità |
|---|---|---|
| PvE | i nemici dell'IA | 45% |
| PvP | entrambe le squadre | 35% |
| Missioni cooperative | i nemici | 55%, rarità più alte con la difficoltà; il campione lascia sempre un oggetto |
| Campagna | i nemici | 50% (tutorial 100%), rarità più alte con la regione; il campione lascia sempre un oggetto |
| Guerre fra clan | entrambe le squadre | 40% |

L'estrazione usa il generatore della battaglia: è deterministica e segreta fino a fine partita, come gli altri tiri. L'IA raccoglie il bottino a portata quando non ha bersagli migliori.

**Oggetti generati** (`core/src/gear.rs`). Gli elenchi completi sono nel [catalogo](CATALOGO.md#oggetti); gli epici diversi che un nemico può lasciare sono circa 325 miliardi.

- **Rarità:** comune, non comune, raro, epico, leggendario, mitico. Le rarità alte hanno più affissi, più incavi e statistiche migliori.
- **Basi (54):** 24 armi, 10 corazze, 9 copricapi e 11 accessori. Ogni base ha le sue classi.
- **Materiali:** sei livelli di qualità secondo il livello di chi lascia l'oggetto (per i metalli: bronzo, ferro, acciaio, argento runico, oricalco, ferro stellare). Moltiplicano le statistiche principali da ×1 a ×4,5.
- **Fattura:** da grezza (85% delle statistiche di base) a magistrale (125%).
- **Affissi (102):** aggettivi («affilata», «velenoso»...) e complementi («del Lupo», «della Salamandra»...), ciascuno con un grado da I a V (70%-130% del valore). Danno statistiche oppure effetti: status al colpo, assorbimento, elemento degli attacchi, resistenze, immunità, critici, rigenerazione, movimento, fortuna.
- **Incavi e gemme:** 10 gemme in cinque purezze, con un effetto sulle armi e uno sulle protezioni. Alcune sequenze di gemme formano una **parola runica** (16) con un potere proprio.
- **Completi (14):** premi con 2, 3 e 4 pezzi dello stesso completo.
- **Maledizioni (10):** un vantaggio e un difetto; in bottega si sciolgono, o si cercano apposta corrompendo un oggetto.
- **Tempra:** da +0 a +10, il 5% delle statistiche di base per punto.
- **Abilità insegnate:** gli oggetti dal raro in su possono insegnare un'abilità della scuola di una classe che può usarli.
- **Leggendari (41):** oggetti unici con nome, storia ed effetti propri, per esempio «Lama dell'Alba» o «Eco di Varen»; esistono anche in versione mitica.

Un oggetto generato è descritto per intero dalla sua chiave. Le chiavi nuove hanno la forma `h.<base>.<livello>.<rarità>.<affissi>.<abilità>.<fattura>.<tempra>.<incavi>.<gemme>.<completo>.<maledizione>.<seme>` (`v.<codice>.…` per gli unici, `j.<tipo>.<purezza>` per le gemme); quelle precedenti, come `g.spa.2.r.aff.lup.-.sweep` o `u.alba.3`, restano valide e si riscrivono uguali. Inventario, equipaggiamento, mercato e replay le salvano come stringhe. `GET /api/inventory` restituisce per ogni oggetto la scheda completa: nome, rarità, slot, classi, bonus, effetti descritti, abilità insegnata, icona e storia.

**Materiali di fine partita:** 1 erba (2 se si vince); un'essenza elementale nel 60% delle vittorie e nel 25% degli altri casi (due unità dal livello 20); nelle vittorie, di rado, un catalizzatore. Abbattere un campione o una nemesi alza le probabilità e può dare un frammento leggendario o, molto di rado, mitico.

**Equipaggiamento:** quattro slot (arma, armatura, copricapo, accessorio), al massimo un oggetto per slot.

## Consumabili e borsa di battaglia

Ogni unità porta in battaglia una **borsa** con al massimo 2 consumabili (4 per l'Alchimista), preparata dal roster. Usare un consumabile è l'azione del turno (al posto di un'abilità); quelli usati spariscono dalla borsa a fine partita, gli altri restano.

I 58 tipi sono nel [catalogo](CATALOGO.md#consumabili):

- **pozioni e preparati:** HP, MP, status, rianimazione, volo, furia, iniziativa;
- **da lancio:** bombe, fiale, polveri, otri e semi, che colpiscono un'area o lasciano un campo sulle caselle;
- **pergamene:** lanciano un incantesimo una volta, da qualsiasi classe, senza MP, con una MAG minima garantita dalla qualità.

- **Qualità:** I-VI, secondo il livello di chi lascia il consumabile. Aumenta i valori fissi (da ×1 a ×4,5) e la MAG minima delle pergamene (18 + 7 per livello di qualità).
- **Regole:** valgono gli statuti (una pozione viola «Niente cure», una pergamena di Fiamma «Niente fuoco»). Il Silenzio blocca le pergamene ma non pozioni e bombe.
- **Bottino:** un oggetto lasciato a terra è un consumabile nel 26% dei casi, una gemma nel 10%, altrimenti equipaggiamento (la metà delle volte adatto a chi l'ha lasciato).
- **Emporio:** Pozione I, Etere I, Rimedio I, Bomba di brace I e Pergamena di Cura I.
- **IA:** usa i consumabili quando rendono più del loro costo stimato; rianima appena può.

## Mestieri: bottega, forgia e alchimia

Quattro mestieri con venti livelli, che crescono lavorando: **fabbro**, **incantatore**, **alchimista**, **gioielliere**. Per arrivare al livello L servono `15 × (L − 1) × L` punti esperienza.

**Materiali (22):** gli otto comuni (metallo, legno, stoffa, cuoio, schegge di gemma, pergamena, polvere arcana, erbe), otto essenze elementali, quattro catalizzatori (brace eterna, lacrima lunare, cuore di drago, polvere di stella) e i frammenti leggendario e mitico. Arrivano dalle battaglie, smantellando gli oggetti, dai mercanti e dal mercato.

- **Banco:** quattordici lavorazioni su un oggetto generato non equipaggiato: raffina, incanta, tempra (anche con la brace), riforgia, affina, fora, incastona, estrai, lucida, purifica, corrompi, blasona, risveglia. Il banco mostra per ognuna costo, probabilità di riuscita, rischio e anteprima dell'oggetto. Gli oggetti dell'Emporio si possono solo smantellare.
- **Tempra:** la riuscita passa dal 100% dei primi due colpi al 24% dell'ultimo, più 1 per livello del fabbro. Dal +5 un fallimento toglie un punto; la brace lo evita.
- **Corruzione:** affissi più forti e una maledizione; il rischio di rovinare l'oggetto è 30 − livello dell'incantatore, mai sotto l'8%.
- **Gemme:** tre uguali si fondono in una della purezza successiva. L'estrazione le salva con probabilità 55% + 3 per livello del gioielliere, altrimenti si rompono.
- **Trasmutazione:** tre oggetti della stessa rarità ne danno uno della rarità superiore.
- **Forgia:** un progetto per qualsiasi base; rarità non comune fino al livello 3 del fabbro, rara dal 4, epica dal 10. Un'essenza orienta gli affissi verso il suo elemento.
- **Alchimia:** 34 ricette. Qualità fino alla III per tutti, IV dal livello 6, V dal 12, VI dal 18; probabilità di una dose in più 5% + 2 per livello.

| Metodo e rotta | Descrizione |
|---|---|
| `GET /api/craft` 🔒 | monete, livelli dei mestieri, materiali posseduti, ricette con costi per qualità, progetti |
| `GET /api/craft/bench?item=` 🔒 | tutto quello che si può fare a un oggetto, con costi, rischi e anteprime |
| `POST /api/craft/work` 🔒 `{item, op, arg?}` | esegue una lavorazione; `arg` è l'affisso, la gemma o il completo scelto |
| `POST /api/craft/salvage` 🔒 `{item}` o `{items:[...]}` | smantella fino a 200 oggetti insieme |
| `POST /api/craft/fuse` 🔒 `{gem}` | fonde tre gemme uguali |
| `POST /api/craft/transmute` 🔒 `{items:[a, b, c]}` | trasmuta tre oggetti |
| `POST /api/craft/forge` 🔒 `{base, tier, rarity, essence?, quote?}` | forgia da progetto; con `quote` dà solo il costo |
| `POST /api/craft/brew` 🔒 `{recipe, tier, qty}` | prepara consumabili (`tier` 0 = qualità I) |

## Mercato fra giocatori

- **Annunci:** prezzo fisso o asta, per 6, 24, 48 o 72 ore; al massimo 20 per giocatore. L'oggetto esce subito dall'inventario e torna per posta se non si vende. Si possono vendere oggetti, gemme, consumabili e materiali, anche in più pezzi (a prezzo fisso).
- **Aste:** il rilancio minimo è il 5%; le monete offerte si versano subito e tornano per posta a chi viene superato. Un'offerta negli ultimi due minuti allunga l'asta. Si può indicare un prezzo di acquisto immediato.
- **Richieste d'acquisto:** «cerco una spada rara di argento runico, pago 900»: chi ha un oggetto adatto lo consegna e incassa. Al massimo 10 per giocatore, con le monete versate in anticipo.
- **Prezzi:** `price` riporta valore di riferimento, media e forchetta delle vendite simili degli ultimi 30 giorni, prezzo più basso in vetrina e prezzo consigliato.
- **Commissione:** 5% a carico di chi vende.
- **Posta:** ricavi, rimborsi, oggetti comprati e invenduti; si ritirano uno per uno o tutti insieme.

| Metodo e rotta | Descrizione |
|---|---|
| `GET /api/market?q=&slot=&rarity=&class=&sort=&auctions=&page=` 🔒 | vetrina con filtri; `sort`: `price`, `price_desc`, `ending`, `new` |
| `POST /api/market` 🔒 `{good, qty, price, auction, buyout?, hours}` | mette in vendita |
| `GET /api/market/mine` 🔒 | i propri annunci, offerte e richieste |
| `GET /api/market/price?…` 🔒 | valutazione di un bene |
| `POST /api/market/{id}/buy`, `/bid`, `/cancel` 🔒 | compra, rilancia, ritira (un'asta con offerte non si ritira) |
| `GET` e `POST /api/market/orders` 🔒 `{want, qty, price, hours}` | richieste d'acquisto |
| `POST /api/market/orders/{id}/fill`, `/cancel` 🔒 | consegna o annulla |
| `GET /api/mail`, `POST /api/mail/claim` 🔒 `{ids}` | posta; `ids` vuoto ritira tutto |

## Mercanti

Otto mercanti guidati dall'IA (`server/src/merchants.rs`), ognuno con mestiere, luogo, carattere, battute, gusti, borsa giornaliera e pazienza:

| Mercante | Commercia |
|---|---|
| Brisca Nerofumo, maestra d'armi | armi |
| Odilone Tresca, armaiolo | corazze e copricapi |
| Vesna delle Ampolle, alchimista | pozioni, fiale, erbe |
| Ottavio Cartafina, copista | pergamene |
| Madama Opale, gioielliera | gemme e gioielli |
| Zaffo Malacorda, ricettatore | merce di dubbia provenienza, anche maledetta |
| Ser Anselmo Quercianera, antiquario | pezzi rari e leggendari |
| Mirrun Passolungo, guida della carovana | un po' di tutto; passa un giorno ogni tre |

- **Scorte:** cambiano ogni giorno e per ogni giocatore, secondo il livello della sua squadra e la fiducia.
- **Trattativa:** ogni articolo ha un prezzo segreto sotto il quale il mercante non scende. A una proposta risponde accettando, avvicinandosi un po' o offendendosi; ogni tentativo consuma pazienza, un'offerta ridicola il doppio. Il prezzo concordato resta valido per la giornata.
- **Fiducia:** cinque livelli oltre il primo (20, 60, 140, 280 e 500 punti), che si guadagnano commerciando e con le commesse. Più fiducia vuol dire prezzi migliori e merce più rara.
- **Commessa del giorno:** un oggetto da procurare, pagato più del suo valore, con 25 punti di fiducia.
- **Nessun guadagno facile:** trattando al massimo si compra all'88% del valore e si vende all'80%, quindi comprare e rivendere allo stesso banco è sempre in perdita.
- **Nel mercato dei giocatori:** ogni 10 minuti valutano gli annunci esposti da almeno 10 minuti (i giocatori hanno la precedenza), comprano se il prezzo conviene, rilanciano alle aste, esaudiscono le richieste generose ed espongono merce propria. Non spendono più della loro borsa giornaliera.

| Metodo e rotta | Descrizione |
|---|---|
| `GET /api/merchants` 🔒 | elenco con presenza, fiducia e commessa |
| `GET /api/merchants/{key}` 🔒 | il banco di oggi: scorte, prezzi, pazienza, borsa, che cosa compra |
| `POST /api/merchants/{key}/buy` 🔒 `{index, qty}` | compra |
| `POST /api/merchants/{key}/sell` 🔒 `{good, qty}` | vende |
| `POST /api/merchants/{key}/haggle` 🔒 `{index` o `good, offer}` | tratta; `outcome`: `deal`, `counter`, `insult`, `fed_up` |
| `POST /api/merchants/{key}/contract` 🔒 `{good}` | consegna la commessa |

## Nemesi

- **Nascita:** dopo una sconfitta contro l'IA, l'avversario con più KO può diventare una nemesi (60%); al massimo 5 attive per giocatore. Conserva nome, classe, popolo, talenti, carattere e storia.
- **Ritorno:** nelle battaglie contro l'IA una nemesi si presenta nel 35% dei casi, al posto di un nemico. Tiene il passo della squadra e a ogni vittoria sale di livello e porta un equipaggiamento migliore.
- **Esiti:** batterla vale una taglia di `100 + 15 × livello + 60 × vittorie` monete; se la battaglia è vinta ma lei resta in piedi, scappa e tornerà.
- **Nel protocollo:** `matched.nemesis` annuncia chi è in campo e il suo saluto; `ended.news` racconta com'è andata.

## Status alterati

I 23 status, con effetto e annullamenti reciproci, sono nel [catalogo](CATALOGO.md#status).

- **Durata:** si conta nei turni dell'unità colpita e diminuisce alla fine di ogni suo turno, anche se lo salta dormendo.
- **A chi si applicano:** quelli negativi solo ai nemici, quelli positivi solo agli alleati. Gli attacchi applicano il loro status solo se vanno a segno, con la probabilità indicata.
- **Purificazione e Rimedio** tolgono quelli negativi.
- **IA:** valuta gli status in base al bersaglio (il Silenzio vale soprattutto contro chi lancia incantesimi, il Bagnato se un compagno ha il fulmine) ed evita di riapplicare quelli già presenti.

## Clan e stagioni

- **Clan:**
  - ogni account può far parte di un solo clan;
  - i membri ricevono il 10% di monete in più;
  - con le loro partite fanno guadagnare punti stagionali al clan: 3 per una vittoria e 1 per un pareggio in PvP, 1 per una vittoria in PvE.
- **Stagioni:**
  - ce n'è sempre una attiva, con un nome che ruota (Stagione 1 dell'Alba, delle Braci...);
  - il PvP aggiorna, oltre all'ELO di carriera, un punteggio stagionale;
  - alla prima partita di una nuova stagione il punteggio parte da un reset morbido: 1000 + (punteggio precedente - 1000) / 2.
- **Fine stagione:** un controllo ogni minuto chiude le stagioni scadute.
  - **Classifica:** finale per giocatori (solo chi ha giocato) e per clan.
  - **Titoli:** Campione, Podio ed Élite della Stagione N; "Clan campione della Stagione N" ai membri del clan primo.
  - **Monete:** 1000, 600 e 400 ai primi tre; 200 dal 4° al 10° posto; 50 agli altri partecipanti; 300 a ogni membro del clan primo.
  - **Nuova stagione:** si apre subito dopo.
- **`/api/me`:** riporta clan, inviti, titoli e il punteggio stagionale; il profilo pubblico mostra la sigla del clan e i titoli.

## Missioni cooperative di clan

- **Stanze:** da 2 a 6 membri dello stesso clan aprono o raggiungono una stanza di missione e il capostanza la avvia. Il minimo di giocatori si configura con `TACTICA_COOP_MIN_PLAYERS`.
- **Squadra:** la squadra alleata ha 6 posti, divisi fra i giocatori (2 giocatori: 3 unità ciascuno; 3: 2 ciascuno; da 4 a 6: 1 ciascuno). Ognuno comanda solo le proprie unità: il server accetta un'azione solo da chi controlla l'unità di turno.
- **Generazione da seed:**
  - **Nemici:** tanti quanti gli alleati (almeno 3), uno in più all'ultima difficoltà. Il loro livello è la media degli alleati più 0, 1, 2, 3 e 3 secondo la difficoltà, con equipaggiamento via via migliore.
  - **Classi:** le avanzate compaiono dalla difficoltà Ardua, o dal livello medio 5.
  - **Statuti:** 1 a difficoltà Normale, 2 dalla Ardua in su. Il presagio si estrae a sorte.
- **Difficoltà:** Normale, Ardua, Leggendaria, Mitica, Abissale.
- **Tipi di missione:**
  - **Assedio** (30%): una banda mista da sconfiggere;
  - **Caccia** (30%): un campione con nome, più esperto e meglio armato, e la sua scorta. Abbatterlo basta;
  - **Confraternita** e **Clan** (10% ciascuna): nemici tutti della stessa classe, o tutti dello stesso popolo;
  - **Duellanti** e **Orda** (10% ciascuna, dal livello medio 4): pochi ma eccezionali, oppure tanti ma deboli.
- **Abbandono:** se un giocatore se ne va, le sue unità passano all'IA; se perde la connessione può rientrare (vedi «Rientro in partita»). La squadra si arrende solo quando non resta nessun umano.
- **Ricompense:**
  - esperienza e punti risonanza per le proprie unità;
  - in caso di vittoria, monete pari a 150 + 50 per ogni livello di difficoltà oltre il primo (più il bonus del clan);
  - il bottino raccolto in battaglia da ciascuno;
  - punti clan: 2 per la vittoria (3 per una caccia), assegnati una sola volta al clan.
- **ELO e punteggio stagionale:** non cambiano.

Messaggi WebSocket:

| Direzione | Messaggio |
|---|---|
| client → server | `room_create {difficulty, units}`, `room_join {room, units}`, `room_leave`, `room_start`, `room_list` |
| server → client | `room {room}` (stato della propria stanza, `null` se non si è in una stanza) e `rooms {rooms}` |

In `matched`:

- **`mine`:** gli indici delle unità comandate;
- **`allies`:** gli altri umani della squadra;
- **`mission`:** nome, difficoltà e tipo della missione.

Lo snapshot contiene `objective` (`Rout` oppure `{"Champion": id}`).

## Guerre fra clan

- **Dichiarazione e risposta:** un capo o ufficiale dichiara guerra a un altro clan; ci può essere una sola guerra aperta fra gli stessi due clan. Un capo o ufficiale del clan sfidato accetta o rifiuta, e finché la guerra non parte ciascuno dei due clan può annullarla.
- **Schieramenti:** dopo l'accettazione i membri dei due clan si schierano via WebSocket. Ogni lato ha 6 posti divisi fra i suoi giocatori; il minimo per lato si configura con `TACTICA_WAR_MIN_PLAYERS` (predefinito 1).
- **Avvio:** la battaglia parte quando i comandanti (capo o ufficiale) di entrambi i lati danno il "pronti". Ogni cambiamento negli schieramenti azzera i "pronti".
- **In battaglia:** la squadra 0 è lo sfidante, la 1 lo sfidato. Chi abbandona passa all'IA; un lato si arrende quando non gli resta nessun umano.
- **Esito:**
  - **ELO dei clan:** parte da 1000 e si aggiorna con K=32, a somma zero, insieme al record di vittorie, sconfitte e pareggi;
  - **punti stagionali:** 5 al clan vincitore;
  - **monete:** 200 a chi vince, 60 a chi perde, 100 in caso di pareggio, più il bonus del clan; bottino raccolto in battaglia;
  - **ELO personale e punteggio stagionale personale:** non cambiano.
- **Stati della guerra:** `pending` → `accepted` → `live` → `done`, oppure `declined` o `cancelled`. Dopo un riavvio del server le guerre rimaste `live` tornano `accepted`.

Messaggi WebSocket:

| Direzione | Messaggio |
|---|---|
| client → server | `war_join {war, units}`, `war_leave`, `war_ready {ready}` |
| server → client | `war_room {room}`, con entrambi i lati, i membri e lo stato dei "pronti" |

In `matched` il campo `war` riporta id, sigle e nomi dei due clan.

## Tornei fra clan

- **Formato:** eliminazione diretta con teste di serie in base all'ELO dei clan. Il tabellone è una potenza di due; i posti mancanti diventano turni liberi per le prime teste di serie.
- **Incontri:** ogni incontro è una guerra fra clan creata già accettata, che si gioca con gli schieramenti normali. Gli incontri di torneo non si possono annullare né rifiutare. Quando una guerra finisce il vincitore avanza; in caso di pareggio passa il clan con l'ELO più alto prima della guerra. I turni successivi si creano da soli.
- **Premi:**
  - **campioni:** titolo «Campioni del torneo "nome"», 500 monete a ogni membro e 15 punti stagionali al clan;
  - **finalisti:** titolo e 200 monete a ogni membro.
- **Intestazione:** in battaglia il campo `war.tournament` riporta il nome del torneo.
- **Scadenze:** ogni incontro va giocato entro `TACTICA_TOURNAMENT_MATCH_HOURS` ore (72 di base; il valore si fissa alla creazione del torneo). Il server controlla ogni minuto; alla scadenza l'incontro va a tavolino: vince il clan che si è presentato allo schieramento; se non c'è nessuno, passa il clan con l'ELO più alto (a parità, il primo del tabellone). Una guerra in corso non scade mai; se entrambi i clan sono già schierati, la scadenza slitta di un'ora. Nel tabellone ogni incontro mostra il tempo rimasto, oppure «a tavolino» o «assegnato da un admin».

## Campagna

- **Tappe:** 15 tappe fisse in 5 regioni (`server/src/campaign.rs`), sbloccate una alla volta.
- **Avvio:** dal client si avvia una tappa con `{"type":"campaign","node":"r1n2","units":[...]}`. La battaglia usa il bioma della regione, con nemici dal generatore di missioni e livello pari alla media della squadra più il bonus della tappa. L'ultima tappa di ogni regione è la caccia a un campione; la prima è il tutorial, con 2 nemici e 1 statuto.
- **Vittoria:** registra la tappa, dà le monete delle missioni (più il bonus del clan), e 1 punto al clan. Il bottino è quello raccolto in battaglia.

## Protocollo WebSocket

Connessione a `GET /ws?token=<token>`. Tutti i messaggi sono JSON con il campo `type`.

**Dal client al server:**

```json
{"type":"queue","mode":"pve","units":[1,2,3,4]}
{"type":"queue","mode":"pvp","units":[1,2,3,4]}
{"type":"cancel"}
{"type":"action","action":{"Move":{"x":3,"y":5}}}
{"type":"action","action":{"Act":{"ability":"Flame","target":{"x":6,"y":4}}}}
{"type":"action","action":{"EndTurn":"E"}}
{"type":"leave"}
```

**Dal server al client:**

- `welcome {username, in_match}`: con `in_match` segue subito `matched`, con lo stato attuale della partita da riprendere
- `replaced`: la partita è stata ripresa da un'altra connessione dello stesso account
- `queued`
- `matched {mode, team, opponent, snapshot}`
- `update {events, snapshot}`: arriva dopo ogni azione, anche dell'IA o dell'avversario
- `error {message}`
- `ended {match_id, winner, result, elo_before, elo_after, season_before, season_after, clan_points, coins, loot, rewards, materials, news}`: `loot` è l'elenco delle schede degli oggetti raccolti dalle proprie unità; ogni ricompensa contiene esperienza, livelli e i punti risonanza (`rp`) guadagnati, con `mastered_now` quando un'abilità viene padroneggiata, e i punti di maestria (`job`); `materials` sono i materiali raccolti, `news` i fatti da raccontare (nemesi)

Lo `snapshot` è lo stato pubblico completo: mappa, campi sulle caselle, unità, statuti, presagio, turno, unità attiva, `moved` e `acted`. Il client può ricostruire una `Battle::from_snapshot` per calcolare caselle raggiungibili, anteprime del danno e suggerimenti dell'IA. Non può risolvere le azioni, perché non conosce il seed.

**Regole di gestione:**

- **Turni:** si accettano solo le azioni della squadra di turno; l'unica eccezione è la resa (`leave`), accettata in ogni momento.
- **Tempo scaduto o assenza prolungata:** l'IA del server gioca al posto del giocatore, quindi la partita arriva sempre alla fine (chi rientra riprende i comandi: vedi «Rientro in partita»).
- **Fine partita:**
  - **PvE:** la banda dell'IA ha lo stesso numero di unità e gli stessi livelli della squadra del giocatore;
  - **PvP:** l'ELO si aggiorna con K=32, a somma zero;
  - **esperienza:** a ogni unità del roster va quella guadagnata in battaglia, più 30 se vince o 10 negli altri casi.

## Traguardi

465 traguardi in 21 categorie: battaglia, classi, popoli, crescita, abilità e status, bottino, economia, bottega, campagna, classificata e stagioni, clan (guerre e tornei), statuti, ambienti e viaggi, fedeltà, segreti, maestria, reazioni e combinazioni, presagi, collezioni, mercato e mercanti, nemesi. Il catalogo è in `server/src/achievements.rs` e `server/src/feats.rs`.

- **Gradi e premi:** bronzo 25 monete, argento 75, oro 200, platino 500 più il titolo con il nome del traguardo.
- **Segreti:** nome e descrizione restano «???» finché non si sbloccano.
- **Come funzionano:** ogni traguardo è una soglia su un contatore dell'account (tabella `counters`). I contatori si aggiornano a fine partita, all'Emporio, alla bottega, al mercato, dai mercanti, alle reclute, nei clan, a fine torneo e a fine stagione; alcuni (monete, oggetti, livelli, padronanze, classi raggiunte, popoli, clan, campagna, ELO) si ricalcolano dal database a ogni controllo. I fatti di una partita (colpo più forte, status inflitti, rianimazioni, bottino per rarità, KO con una sola azione, danni della lava...) si ricavano rigiocando le azioni salvate.
- **Rarità:** per ogni traguardo la percentuale di giocatori che l'hanno sbloccato.

| Rotta | Descrizione |
|---|---|
| `GET /api/achievements` | catalogo con la rarità (segreti nascosti) |
| `GET /api/me/achievements` 🔒 | il proprio libro: progressi, date di sblocco, monete guadagnate |
| `POST /api/me/achievements/seen` 🔒 | segna come visti gli avvisi |
| `GET /api/players/{name}/achievements` | i traguardi di un giocatore |

`GET /api/me` riporta in `new_achievements` quelli sbloccati e non ancora mostrati, e in `achievements` quanti se ne hanno.

## Amministrazione

Gli amministratori si indicano con `TACTICA_ADMINS` (nomi utente separati da virgole); dal pannello un admin può poi dare o togliere il ruolo ad altri, ma non a sé stesso. Nel client compare la scheda **Admin**. Tutte le rotte `/api/admin/*` rispondono 403 a chi non è admin, e ogni modifica finisce nel registro (`admin_log`).

| Rotta | Descrizione |
|---|---|
| `GET /api/admin/overview` | account (admin, sospesi, nuovi e attivi in 24 ore e 7 giorni), partite, giocatori online, in partita e in coda, monete e oggetti in circolazione, clan, stagione, impostazioni |
| `GET /api/admin/users?q=&filter=&offset=` | ricerca utenti; `filter` = `online`, `banned`, `admins` |
| `GET /api/admin/users/{id}` | scheda dell'utente: dati, sessioni attive, roster, partite recenti, azioni degli admin su di lui |
| `POST /api/admin/users/{id}/ban` `{days?, reason}` | sospende (senza `days`: a tempo indeterminato), chiude le sessioni e le connessioni; al login l'utente legge durata e motivo |
| `POST /api/admin/users/{id}/unban` | riattiva |
| `POST /api/admin/users/{id}/coins` `{delta, reason}` | aggiunge o toglie monete (mai sotto zero) |
| `POST /api/admin/users/{id}/password` `{password}` | imposta una nuova password e chiude le sessioni |
| `POST /api/admin/users/{id}/logout` | chiude sessioni e connessioni |
| `POST /api/admin/users/{id}/role` `{admin}` | dà o toglie il ruolo di admin |
| `GET /api/admin/online`, `POST /api/admin/online/{conn}/kick` | connessioni WebSocket aperte (chi, da quando, se è in partita) e chiusura forzata |
| `GET /api/admin/matches?mode=` | ultime partite con i giocatori |
| `GET` e `PUT /api/admin/settings` | impostazioni di gioco (vedi sotto) |
| `POST /api/admin/seasons/close` | chiude subito la stagione (premi e titoli come alla scadenza) e apre la successiva |
| `POST /api/admin/backup` | backup immediato (serve `TACTICA_BACKUP_DIR`) |
| `GET /api/admin/log` | registro delle azioni degli admin |
| `GET /api/admin/tournaments` | tornei (prima quelli in corso) con gli incontri non ancora decisi e le loro scadenze |
| `POST /api/admin/tournaments/{id}/cancel` | annulla un torneo in iscrizione o in corso, senza premi; le guerre non ancora iniziate si chiudono |
| `POST /api/admin/tournaments/{id}/extend` `{hours}` | proroga le scadenze degli incontri non decisi |
| `POST /api/admin/tournaments/{id}/matches/{round}/{slot}/winner` `{tag}` | assegna un incontro (non durante la guerra) e fa avanzare il tabellone |
| `POST /api/admin/tournaments/expire` | applica subito le scadenze |

**Impostazioni di gioco** (tabella `settings`, valide subito, senza riavvio):

- `registrations_open`: nuove registrazioni consentite;
- `maintenance`: solo gli admin avviano partite (coda, stanze, guerre, campagna); le partite in corso continuano;
- `motd`: messaggio mostrato a tutti nel menu;
- `start_coins`: monete dei nuovi account (400);
- `coins_pct`, `xp_pct`: percentuale di monete ed esperienza di fine partita (100 = normale; utile per eventi);
- `achievement_coins`: monete in premio per i traguardi.

## Rientro in partita

Chi perde la connessione non perde la partita:

- **Come:** aprire un nuovo WebSocket con lo stesso account basta. Il server risponde `welcome` con `in_match: true` e poi `matched` con lo stato attuale; anche `GET /api/me` riporta `in_match`.
- **Attesa:** in solitaria la partita resta ferma per `TACTICA_RESUME_SECS` (un'ora), poi la finisce l'IA. Fra umani si aspetta al massimo un turno in tutto (`TACTICA_TURN_SECS`); da lì l'IA gioca al posto di chi manca, che può comunque rientrare fino alla fine.
- **Due connessioni:** l'ultima prende il posto; la precedente riceve `replaced` e i suoi messaggi non contano più.
- **Abbandono:** `leave` è definitivo, non si rientra.
- **Limite:** le partite in corso vivono in memoria: se il server si riavvia, vanno perse.

## Deploy su Debian

Sul server, come utente normale, compila il binario:

```bash
cargo build --release -p tactica-server
```

Poi installa servizio e Caddy (TLS automatico con Let's Encrypt) con lo script, dalla radice del repository:

```bash
sudo deploy/install.sh --domain gioco.esempio.it --email tua@email.it
```

Lo script:

1. installa il binario in `/usr/local/bin` e il servizio `tactica-server`, poi lo avvia o lo riavvia;
2. aspetta che `/health` risponda;
3. con `--domain`, installa Caddy dai pacchetti Debian se manca, scrive il sito in `/etc/caddy/tactica.caddy` e lo importa da `/etc/caddy/Caddyfile` (con una copia `Caddyfile.bak`), poi valida la configurazione e ricarica Caddy.

Senza `--domain` installa solo il servizio, raggiungibile da `127.0.0.1:7777`. Con `--dry-run` mostra i comandi senza eseguirli e non serve `sudo`.

Prima di aprire il server su Internet:

- il DNS del dominio deve puntare all'IP pubblico della macchina;
- le porte 80 e 443 devono essere aperte sul router e sul firewall. La porta 7777 resta chiusa: il server ascolta solo su `127.0.0.1`.

Note sul deploy:

- **Isolamento:** il servizio gira con `DynamicUser` e tiene i dati in `/var/lib/tactica` (database e cartella `backup/`).
- **Aggiornamenti:** `git pull`, ricompila e rilancia lo script; le migrazioni dello schema partono da sole all'avvio.
- **Log:** `journalctl -u tactica-server -f` (server) e `journalctl -u caddy -e` (certificati).
- **Configurazione:** per cambiare una variabile senza toccare il file del servizio usa `sudo systemctl edit tactica-server` e aggiungi righe `Environment=NOME=valore` nella sezione `[Service]`.

## Limiti attuali, prossimi passi

- **Livelli in PvP:** il PvP usa i livelli reali del roster; si valuta una modalità classificata con livelli normalizzati.
