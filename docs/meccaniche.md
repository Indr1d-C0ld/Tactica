# Meccaniche di combattimento

Il motore di Tactica (`core/`) è progettato da zero: formule, valori e nomi sono nostri. Le meccaniche riprendono schemi comuni nei tattici a turni su griglia isometrica, reinterpretati e calibrati con simulazioni.

Gli elenchi completi (abilità, talenti, status, oggetti, gemme, ricette) sono nel [catalogo](CATALOGO.md), scritto dal motore stesso. Qui ci sono le regole che li tengono insieme.

## Calibrazione

```bash
cargo run --release -p tactica-core --example balance 3000
```

```bash
cargo run --release -p tactica-core --example classes
```

- `balance` fa combattere squadre speculari: su 3000 battaglie la prima squadra ne vince 1568, la seconda 1419, 13 finiscono pari; durata media 76 turni.
- `classes` mescola classi, popoli, caratteri e talenti: ogni classe vince fra il 41% e il 59% delle battaglie, ogni popolo fra il 48% e il 52%, ogni carattere fra il 46% e il 55%.

## Riepilogo

| Meccanica | Tactica | Note |
|---|---|---|
| Ordine dei turni | iniziativa (CT) che cresce con la velocità; il turno arriva a 100; muoversi e agire costano | alcune abilità spostano l'iniziativa altrui |
| Danno fisico | `ATK × potenza / 100 × 2`, ridotto da `100 / (100 + 5 × DEF)`, ±10% per livello di dislivello (massimo 3), variazione casuale ±10% | |
| Magia | `MAG × potenza / 100 × 2` ridotto dalla RES; elementi influenzati dal terreno e dai campi | fulmine sull'acqua, ghiaccio sulla lava |
| Colpire | 90% + fianco (15%) o spalle (30%) − schivata (unità, terreno e campo) | |
| Critici | 5% di base per i colpi fisici, danno ×1,5; colpire alle spalle +10%; talenti, gemme, oggetti e Marchio alzano probabilità e danno | le magie sono critiche solo con talenti o oggetti che lo permettono |
| Tenaglia | +15% ai colpi fisici se un compagno sta dalla parte opposta del bersaglio | |
| Spinta | sposta il bersaglio: cadere fa male (6% degli HP per ogni livello oltre il primo), urtare un rilievo 6%, urtare un'altra unità 5% | i Rocciosi resistono di una casella; chi vola, gli Alati e i Dragoni non si feriscono cadendo |
| Movimento | MOV e salto dipendono da classe, popolo, status ed equipaggiamento | sezione «Movimento e popoli» |
| Occupazione delle caselle | ogni unità in piedi occupa la sua casella: nessuno può fermarsi su una casella occupata né attraversarla, che sia alleato o nemico. Le unità KO non bloccano | |
| Terreno | roccia DEF +3; boscaglia schivata +15%; acqua schivata −10% e 2 punti movimento; sabbia 2 punti movimento; lava −10% HP a fine turno | il client mostra gli effetti della casella sotto il cursore |
| Cure nelle battaglie lunghe | piene per 8 giri (un giro = un turno per ogni unità schierata: 64 turni in un 4 contro 4), poi 8 punti percentuali in meno a giro, fino al 25%. Vale per abilità, consumabili e rigenerazione, non per la rianimazione | evita gli stalli fra guaritori |
| Statuti | da 1 a 2 per battaglia, estratti fra 14; chi li viola viene sospeso e poi espulso | |
| Status alterati | 23, con durate nei turni dell'unità; alcuni si annullano a vicenda | |
| Bottino | le unità KO possono lasciare un oggetto; lo raccoglie l'avversario che si ferma sulla casella | [SERVER.md](SERVER.md#bottino-e-oggetti-generati) |
| Consumabili | borsa da 2 posti per unità (4 per l'Alchimista); usarne uno è l'azione del turno | [SERVER.md](SERVER.md#consumabili-e-borsa-di-battaglia) |

## Elementi, reazioni e campi

Otto elementi: fuoco, ghiaccio, fulmine, luce, acqua, terra, vento, ombra. Da soli fanno danni; il bello è combinarli:

- **Reazioni.** Uno status prepara il terreno, l'elemento giusto lo fa scattare: l'acqua bagna, il fulmine su chi è bagnato fa il 40% in più e passa ai vicini bagnati; il ghiaccio lo congela; un colpo fisico su chi è congelato lo frantuma. Le reazioni sono nove.
- **Campi.** Alcune abilità lasciano qualcosa sulle caselle per qualche giro: fiamme, ghiaccio che copre l'acqua, bruma, miasma, suolo sacro, rovi. I campi si vedono sulla mappa, contano per tutti e cambiano le scelte di movimento.
- **Presagi.** Circa due battaglie su tre hanno una condizione che vale dall'inizio alla fine: nebbia, incendi, pioggia, luna rossa, vento di burrasca... Il nome compare all'inizio e resta nella barra in alto.

## Mestieri delle unità

Ogni unità ha una classe alla volta e può cambiarla. Quello che impara in ciascuna resta:

| Grado | Che cosa si ottiene |
|---|---|
| 1-10 | si sale giocando con quella classe: 20 punti a partita, 10 in più se si vince, 2 per ogni azione fino a dieci |
| 2, 5, 8 | un **talento** a scelta fra due strade; si può cambiare quando si vuole, fuori dalle partite |
| 3 | la classe si può usare come **seconda scuola**: le sue abilità padroneggiate restano disponibili anche con un'altra classe |
| 4 | si impara la **reazione** della classe (contrattacco, scarto, scudo di mana...); se ne porta una sola, fra tutte quelle imparate |
| 10 | un **lascito**: un piccolo bonus permanente, valido in ogni classe |

Le soglie dei gradi sono 60, 150, 270, 420, 600, 810, 1050, 1320 e 1620 punti. Le 120 strade dei talenti, le 20 reazioni e le 20 seconde scuole si combinano liberamente.

## Intelligenza e caratteri

L'IA non gioca tutta allo stesso modo. Ogni unità ha uno di **dodici caratteri**, che pesa in modo diverso le stesse domande: quanto vale il danno, quanto rischio accetto, chi attacco per primo, aiuto o colpisco, prendo il bottino, quando mi ritiro.

Per ogni mossa possibile valuta danni attesi, colpi letali, bersagli già feriti, fianchi e altezza, reazioni elementali, status utili contro quel bersaglio, campi su cui si fermerebbe, danni che rischia di subire e statuti. Sceglie da dove colpire e, dopo aver colpito, dove mettersi.

- **Personaggi.** Ogni avversario ha un nome secondo il popolo, a volte un soprannome, un carattere, una classe con talenti e reazione, e battute diverse per inizio, colpi grossi, ferite, compagni caduti, vittoria.
- **Nemesi.** Chi abbatte le tue unità in una battaglia persa può legarsela al dito: torna con lo stesso nome, più esperto e meglio armato. Batterla vale una taglia. Dettagli in [SERVER.md](SERVER.md#nemesi).

## Movimento e popoli

**Movimento (MOV)** e **salto** di base dipendono dalla classe:
- **MOV:** 5 per Esploratore, Lama d'ombra, Asceta, Danzalame; 3 per Arcanista, Invocatore; 4 per le altre classi;
- **salto:** 5 per Dragone; 3 per Esploratore, Spadaruna, Lama d'ombra, Geomante, Asceta, Danzalame, Tempestario; 2 per le altre classi.

Su questa base agiscono:

| Fonte | Effetto |
|---|---|
| Rapidità / Lentezza | MOV +1 / −1 (oltre all'iniziativa) |
| Zavorra | MOV −2, salto −1; da Sabbie mobili del Geomante e Fiala di piombo |
| Volo | ignora dislivelli e costi del terreno; da Ali del drago (Dragone) e Piuma del vento |
| Radici | nessun movimento |
| Corazza a piastre | salto −1 |
| Oggetti | «del Viandante» MOV +1, «dello Stambecco» salto +1 |
| Classe | Esploratore e Lama d'ombra non affondano nella sabbia; il Geomante paga 1 su ogni terreno; il Dragone scende da qualsiasi altezza |

Il salto non scende mai sotto 2 (lo scalino che le mappe garantiscono sempre percorribile); solo la Zavorra, temporanea, può portarlo a 1. Il MOV è almeno 1.

**Costo del terreno:** 1 punto, 2 per acqua, sabbia e boscaglia.

**Popoli** (si scelgono alla recluta):

| Popolo | Tratti |
|---|---|
| Umano | ATK, DEF, MAG e RES +1 |
| Silvano | MOV +1; la boscaglia costa 1 e dà schivata +10; DEF −2, HP −5% |
| Roccioso | MOV −1, salto −1; HP +15%, DEF +3; la lava non li brucia e costa 1 |
| Alato | salto +2; l'acqua costa 1; schivata +5; HP −5% |
| Ondino | l'acqua costa 1 e dà schivata +15; la sabbia costa 3; MAG +2 |

Ogni popolo ha i suoi sprite per tutte le classi; il popolo compare anche nella scheda dell'unità.

## Mappe

- **Dimensioni:** da 14×12 a 20×17 caselle, in media circa 220; altezze fino a 8 livelli (11 sull'altopiano).
- **Rilievo:** rumore su tre scale (forme ampie, medie e piccole) più una variazione casuale secondo la rugosità.
- **Forme del terreno:** ogni mappa ne estrae una, con pesi diversi per bioma:

  | Forma | Descrizione |
  |---|---|
  | Colline | rilievo morbido |
  | Vallata | due crinali e un corridoio fra le squadre |
  | Colle | rilievo o mesa al centro |
  | Gola | corridoio basso fra pareti ripide |
  | Gradoni | terrazze larghe, salti di due livelli |
  | Fiume | corso d'acqua (o colata di lava) fra le squadre, con due guadi |
  | Laghi | stagni sparsi |
  | Pinnacoli | colonne di roccia isolate |

- **Dettagli:** affioramenti di roccia sparsi e, nei biomi verdi, macchie di boscaglia.
- **Verifica:** ogni mappa deve permettere a tutte le unità di raggiungersi a piedi; altrimenti se ne genera un'altra.
- **Anteprima nel terminale:** `cargo run -p tactica-core --example maps 4 SEED`.

Con queste mappe le partite simulate durano in media 76 turni.

## Determinismo

- Il motore usa solo interi e un generatore pseudocasuale SplitMix64 con seed.
- A parità di seed e di azioni lo stato finale è identico, verificato con un hash.
- Lo stesso motore gira sul server (che è l'autorità), nel client (anteprime, suggerimenti, schermaglia offline) e nei test. Per questo i replay si riproducono esattamente.
- `RULES_VERSION` (oggi 6) cambia quando cambiano le regole: un replay si riproduce solo con un motore della stessa versione.
