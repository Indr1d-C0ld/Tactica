# Espansione 6: profondità, bottino, mercato, caratteri

> **Stato: realizzata** (dicembre 2026). Questa pagina resta come progetto; le regole in vigore sono in [meccaniche.md](meccaniche.md), le rotte in [SERVER.md](SERVER.md), i contenuti nel [catalogo](CATALOGO.md).

Progetto della versione 6 delle regole (`RULES_VERSION = 6`). Obiettivo: ogni battaglia, oggetto e avversario deve sembrare diverso dal precedente. La varietà nasce da **pezzi che si combinano**, non da liste lunghe: affissi × gradi × fatture × gemme, talenti × seconda scuola × reazione, carattere × popolo × classe.

Principi:
- tutto resta deterministico, con soli interi, nel motore `core/`;
- gli oggetti già posseduti restano validi: le vecchie chiavi (`g.…`, `u.…`) si leggono e si riscrivono uguali;
- ogni novità visibile ha un testo che la spiega nel client.

## 1. Oggetti e bottino

| Dimensione | Valori |
|---|---|
| Rarità | comune, non comune, raro, epico, leggendario, **mitico** |
| Fattura | grezza 85%, modesta 93%, normale 100%, pregevole 107%, eccellente 115%, magistrale 125% (statistiche di base) |
| Affissi | da 0 a 5 secondo la rarità, ognuno con un **grado** da 1 a 5 (70%–130%) |
| Tempra | da +0 a +10, +5% delle statistiche di base ciascuna |
| Incavi | fino a 3 (arma, armatura), 2 (copricapo), 1 (accessorio); vi si montano **gemme** |
| Gemme | 10 tipi × 5 purezze; effetto diverso su armi e protezioni |
| Parole runiche | sequenze precise di gemme che accendono un potere |
| Completi | insiemi di 4 pezzi con premi a 2, 3 e 4 pezzi |
| Maledizioni | forza in più in cambio di un difetto; si possono purificare |
| Nome proprio | oggetti rari e superiori: nome generato dal seme |

Chiave nuova: `h.<base>.<livello>.<rarità>.<affissi>.<abilità>.<fattura>.<tempra>.<incavi>.<gemme>.<completo>.<maledizione>.<seme>`; per gli oggetti unici `v.<codice>.…` con gli stessi campi. Gemme: `j.<tipo>.<purezza>`.

## 2. Combattimento

- **Otto elementi:** ai quattro presenti si aggiungono acqua, terra, vento, ombra.
- **Colpi critici**, **tenaglia** (alleato dalla parte opposta del bersaglio: +15%), **spinta** (caduta, urto, acqua).
- **Reazioni elementali:** conduzione, congelamento, vapore, detonazione, propagazione, fango, frattura, esorcismo, appassimento.
- **Campi sulle caselle:** fiamme, ghiaccio, bruma, miasma, terreno sacro, rovi; durano alcuni turni e cambiano le caselle.
- **Tredici status nuovi:** Ustione, Bagnato, Congelato, Cecità, Furia, Debolezza, Breccia, Marchio, Velo, Concentrazione, Condanna, Maleficio, Ombra.

## 3. Classi

- **Otto classi nuove:** Asceta, Negromante, Cronomante, Danzalame, Berserker, Artificiere, Tempestario, Oracolo (in tutto venti).
- **Maestria:** ogni classe ha 10 gradi, che si salgono giocando con quella classe.
- **Talenti:** tre scelte per classe (gradi 2, 5, 8), ognuna fra due strade.
- **Seconda scuola:** dal grado 3 di una classe se ne usano le abilità padroneggiate anche con un'altra.
- **Reazione:** dal grado 4 si impara la reazione della classe (contrattacco, scarto, scudo di mana…); se ne porta una qualsiasi fra quelle imparate.

## 4. Intelligenza e caratteri

- **Dodici caratteri** con pesi propri: furioso, prudente, protettore, cacciatore, astuto, avido, ligio, codardo, comandante, vendicativo, crudele, onorevole.
- L'IA valuta minacce, colpi letali, fuoco concentrato, fianchi, altezza, campi, reazioni, ritirata e distanza preferita.
- **Personaggi generati:** nome secondo il popolo, soprannome, carattere, frase di presentazione, battute in battaglia.
- **Nemesi:** gli avversari che ti sconfiggono o ti sfuggono tornano più forti e si ricordano di te.

## 5. Bottega

Materiali: gli otto di oggi più otto essenze elementali, quattro catalizzatori rari e due tipi di frammenti. Quattro **mestieri** con livello (fabbro, incantatore, alchimista, gioielliere).
Operazioni: smantellare, raffinare, incantare, temprare (con rischio), riforgiare un affisso, forare, incastonare, estrarre e fondere gemme, lucidare, purificare, corrompere, elevare a mitico, trasmutare tre oggetti in uno, forgiare da un progetto con catalizzatore.

## 6. Mercato

- **Giocatori:** inserzioni a prezzo fisso, aste con rilancio e acquisto immediato, richieste d'acquisto, storico dei prezzi, posta per consegne e ricavi. Commissione del 5%.
- **Mercanti (IA):** otto mercanti con carattere, specialità, scorte che cambiano ogni giorno, fiducia da conquistare, trattativa sul prezzo, commesse. Comprano, vendono e rilanciano anche nel mercato dei giocatori, così resta vivo.

## 7. Effetti grafici

Motore di particelle a pixel interi, sagome per elemento in più tempi (preparazione, volo, impatto, strascico), cerchi d'incantesimo, campi animati, scie, critici, reazioni, scossa e fermo immagine all'impatto, fumetti con le battute. Tutto dentro la palette di 256 colori.

## 8. Traguardi

Categorie nuove: Mercato e mercanti, Collezioni, Reazioni e combinazioni, Maestria, Presagi, Nemesi; più soglie nuove in quelle esistenti.
