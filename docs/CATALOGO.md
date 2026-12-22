# Catalogo del gioco

Pagina scritta dal motore di regole: non va modificata a mano. Per rifarla dopo una modifica:

```bash
cargo run --release -p tactica-core --example catalogo > docs/CATALOGO.md
```

Le regole che tengono insieme questi pezzi sono in [meccaniche.md](meccaniche.md).

| Contenuto | Quanti |
|---|---|
| Classi | 20 |
| Popoli | 5 |
| Abilità e incantesimi | 160 |
| Talenti | 120 |
| Reazioni di classe | 20 |
| Status | 23 |
| Elementi | 8 |
| Reazioni elementali | 9 |
| Campi | 6 |
| Presagi | 12 |
| Statuti | 14 |
| Caratteri | 12 |
| Basi degli oggetti | 54 |
| Affissi | 102 |
| Leggendari | 41 |
| Completi | 14 |
| Maledizioni | 10 |
| Gemme | 50 |
| Parole runiche | 16 |
| Consumabili | 58 |
| Ricette | 34 |
| Materiali | 22 |

Oggetti **epici** diversi che un nemico può lasciare: circa **325 miliardi**. Il conto comprende base, materiale, fattura, affissi e gradi; restano fuori gemme, incavi, tempra, completi, maledizioni, abilità insegnate e nomi.

## Popoli

| Popolo | Tratti |
|---|---|
| **Umano** | Equilibrati: ATK, DEF, MAG e RES +1. |
| **Silvano** | MOV +1; la boscaglia costa 1 e dà schivata +10; DEF −2, HP −5%. |
| **Roccioso** | MOV −1, salto −1; HP +15%, DEF +3; la lava non li brucia e costa 1. |
| **Alato** | Salto +2; l'acqua costa 1; schivata +5; HP −5%. |
| **Ondino** | L'acqua costa 1 e dà schivata +15; la sabbia costa 3; MAG +2. |

## Classi

Talenti ai gradi 2, 5 e 8: a ogni grado si sceglie una delle due strade. Seconda scuola dal grado 3. Il lascito si ottiene al grado 10 e vale per sempre, in ogni classe.

### Avanguardia

- **Accesso:** classe di base
- **Livello 1:** HP 112, MP 12, ATK 17, DEF 12, MAG 6, RES 8, VEL 9, schivata 5, MOV 4, salto 2
- **Reazione:** Contrattacco — Risponde ai colpi fisici ravvicinati con un attacco al 60%.
- **Lascito:** ATK +2
- **Talento al grado 2:** *Spalle larghe* (DEF +2, HP +12) oppure *Mano pesante* (danni fisici +8%)
- **Talento al grado 5:** *Testuggine* (danni fisici subiti -12%) oppure *Colpo profondo* (ignora il 20% della difesa)
- **Talento al grado 8:** *Ultimo baluardo* (una volta per battaglia resiste a un colpo mortale) oppure *Furia del fronte* (sotto un terzo degli HP danni +30%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Fendente** | fisica | — | 8 | portata 1 | danno fisico 160% | innata |
| **Ampio fendente** | fisica | — | 6 | portata 1, area 1 | danno fisico 90% | 80 |
| **Carica** | fisica | — | 6 | portata 1-2 | danno fisico 130% | 100 |
| **Slancio** | supporto | — | 8 | su di sé, area 1 | Rapidità 100% per 3 turni | 110 |
| **Colpo alle gambe** | fisica | — | 6 | portata 1 | danno fisico 90% · Radici 55% per 2 turni | 90 |
| **Baluardo** | supporto | — | 8 | su di sé, area 1 | Egida 100% per 2 turni | 110 |
| **Squarcio** | fisica | — | 9 | portata 1 | danno fisico 170% | 140 |
| **Breccia** | fisica | — | 7 | portata 1 | danno fisico 100% · Breccia 65% per 3 turni | 110 |
| **Spintone** | fisica | — | 4 | portata 1 | danno fisico 80% · respinge di 2 | 80 |

### Esploratore

- **Accesso:** classe di base
- **Livello 1:** HP 85, MP 16, ATK 14, DEF 8, MAG 7, RES 8, VEL 12, schivata 15, MOV 5, salto 3
- **Reazione:** Scarto — I colpi fisici mancano il 12% in più.
- **Lascito:** schivata +2
- **Talento al grado 2:** *Passo leggero* (schivata +6) oppure *Occhio di lince* (critico +10%)
- **Talento al grado 5:** *Vista lunga* (portata a distanza +1) oppure *Agguato* (iniziativa di partenza +30)
- **Talento al grado 8:** *Doppia corda* (25% di colpire due volte) oppure *Freccia letale* (danni dei critici +40%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Tiro** | fisica | — | — | portata 2-5 | danno fisico 90% | innata |
| **Tiro mirato** | fisica | — | 8 | portata 2-6 | danno fisico 140% | 80 |
| **Raffica** | fisica | — | 10 | portata 3-5, area 1 | danno fisico 70% | 120 |
| **Dardo velenoso** | fisica | — | 6 | portata 2-5 | danno fisico 70% · Veleno 80% per 4 turni | 90 |
| **Freccia perforante** | fisica | — | 5 | portata 2-7 | danno fisico 120% | 100 |
| **Freccia del silenzio** | fisica | — | 8 | portata 2-5 | danno fisico 80% · Silenzio 55% per 2 turni | 100 |
| **Trappola di rovi** | supporto | — | 8 | portata 1-4, area 1 | Radici 70% per 2 turni | 110 |
| **Freccia segnaletica** | fisica | — | 6 | portata 2-6 | danno fisico 70% · Marchio 85% per 3 turni | 90 |
| **Freccia incendiaria** | fisica | fuoco | 7 | portata 2-5 | danno fisico di fuoco 100% · Ustione 60% per 3 turni | 110 |

### Arcanista

- **Accesso:** classe di base
- **Livello 1:** HP 70, MP 40, ATK 7, DEF 6, MAG 16, RES 12, VEL 10, schivata 5, MOV 3, salto 2
- **Reazione:** Scudo di mana — Il 30% dei danni subiti consuma MP al posto degli HP.
- **Lascito:** MAG +2
- **Talento al grado 2:** *Mente vasta* (MP +15) oppure *Scintilla interiore* (danni magici +8%)
- **Talento al grado 5:** *Flusso* (+3 MP a ogni turno) oppure *Fuoco greco* (danni di fuoco +15%; danni di fulmine +15%)
- **Talento al grado 8:** *Conduttore* (status inflitti +20%) oppure *Sovraccarico* (critico +15%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Fiamma** | magia | fuoco | 8 | portata 0-4, area 1 | danno magico di fuoco 100% | innata |
| **Gelo** | magia | ghiaccio | 8 | portata 0-4, area 1 | danno magico di ghiaccio 110% · Lentezza 30% per 3 turni | 80 |
| **Folgore** | magia | fulmine | 14 | portata 1-4 | danno magico di fulmine 160% · Radici 25% per 2 turni | 100 |
| **Vampa** | magia | fuoco | 18 | portata 2-4, area 1 | danno magico di fuoco 150% | 150 |
| **Torpore** | supporto | — | 10 | portata 1-4, area 1 | Sonno 70% per 2 turni | 110 |
| **Bufera** | magia | ghiaccio | 20 | portata 2-5, area 2 | danno magico di ghiaccio 115% · Lentezza 35% per 2 turni | 150 |
| **Temporale** | magia | fulmine | 16 | portata 1-4, area 1 | danno magico di fulmine 120% | 130 |
| **Silenzio arcano** | supporto | — | 10 | portata 1-4, area 1 | Silenzio 65% per 2 turni | 110 |
| **Meteora** | magia | fuoco | 28 | portata 3-5, area 1 | danno magico di fuoco 200% | 180 |
| **Torrente** | magia | acqua | 12 | portata 1-4, area 1 | danno magico d'acqua 120% · Bagnato 80% per 3 turni | 120 |
| **Lancia di pietra** | magia | terra | 12 | portata 1-4 | danno magico di terra 155% · Breccia 30% per 2 turni | 120 |

### Guaritore

- **Accesso:** classe di base
- **Livello 1:** HP 74, MP 36, ATK 8, DEF 7, MAG 13, RES 13, VEL 10, schivata 8, MOV 4, salto 2
- **Reazione:** Pronto soccorso — Una volta per battaglia, sotto il 35% degli HP ne recupera il 25%.
- **Lascito:** RES +2
- **Talento al grado 2:** *Mani calde* (cure +12%) oppure *Pelle benedetta* (RES +3, HP +6)
- **Talento al grado 5:** *Vocazione* (+4 MP a ogni turno) oppure *Scudo di fede* (danni magici subiti -12%)
- **Talento al grado 8:** *Luce che guida* (cure +20%) oppure *Ira dei giusti* (danni di luce +30%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Cura** | cura | — | 6 | portata 0-3, area 1 | cura HP, potenza 100% | innata |
| **Luce** | magia | luce | 6 | portata 1-3 | danno magico di luce 90% | 80 |
| **Cura maggiore** | cura | — | 14 | portata 0-3, area 1 | cura HP, potenza 140% | 120 |
| **Egida** | supporto | — | 6 | portata 0-3 | Egida 100% per 3 turni | 80 |
| **Germoglio** | supporto | — | 8 | portata 0-3, area 1 | Rigenerazione 100% per 3 turni | 100 |
| **Purificazione** | supporto | — | 6 | portata 0-3, area 1 | toglie gli status negativi | 90 |
| **Preghiera** | cura | — | 18 | portata 0-2, area 2 | cura HP, potenza 75% | 130 |
| **Raggio sacro** | magia | luce | 12 | portata 1-4 | danno magico di luce 130% | 110 |
| **Ritorno** | cura | — | 20 | portata 1-2 | rianima un alleato con il 25% degli HP | 160 |
| **Velo di luce** | supporto | — | 8 | portata 0-3, area 1 | Velo 100% per 3 turni | 100 |

### Spadaruna

- **Accesso:** livello 5, 1 abilità di Avanguardia padroneggiata, 1 abilità di Arcanista padroneggiata
- **Livello 1:** HP 104, MP 26, ATK 18, DEF 11, MAG 14, RES 11, VEL 10, schivata 9, MOV 4, salto 3
- **Reazione:** Divora magie — Colpito da una magia, recupera il 10% degli MP.
- **Lascito:** ATK +1, MAG +1
- **Talento al grado 2:** *Filo runico* (danni fisici +5%; danni magici +5%) oppure *Sangue freddo* (HP +5; dimezza i danni di ghiaccio)
- **Talento al grado 5:** *Lama assetata* (assorbe il 10% dei danni inflitti) oppure *Runa di rottura* (ignora il 20% della difesa)
- **Talento al grado 8:** *Eco della runa* (20% di colpire due volte) oppure *Marchio runico* (20% di Breccia al colpo (2 turni))

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Lama runica** | fisica | fulmine | 4 | portata 1 | danno fisico di fulmine 120% | innata |
| **Lama vorace** | fisica | — | 6 | portata 1 | danno fisico 110% · recupera metà dei danni | 100 |
| **Taglio gelido** | fisica | ghiaccio | 8 | portata 1 | danno fisico di ghiaccio 130% · Lentezza 35% per 3 turni | 100 |
| **Lama di fiamma** | fisica | fuoco | 6 | portata 1 | danno fisico di fuoco 120% | 90 |
| **Lama tonante** | fisica | fulmine | 8 | portata 1 | danno fisico di fulmine 115% · Radici 30% per 2 turni | 110 |
| **Sigillo runico** | magia | — | 10 | portata 1-3 | danno magico 70% · Silenzio 60% per 2 turni | 110 |
| **Lama del vento** | fisica | vento | 7 | portata 1 | danno fisico di vento 120% · respinge di 1 | 100 |

### Custode

- **Accesso:** livello 5, 1 abilità di Guaritore padroneggiata, 1 abilità di Avanguardia padroneggiata
- **Livello 1:** HP 126, MP 28, ATK 15, DEF 15, MAG 13, RES 14, VEL 10, schivata 4, MOV 4, salto 2
- **Reazione:** Muro — Subisce il 12% di danni in meno.
- **Lascito:** DEF +2
- **Talento al grado 2:** *Giuramento* (DEF +2, RES +2) oppure *Peso della legge* (danni fisici +8%)
- **Talento al grado 5:** *Scudo vivente* (danni fisici subiti -10%; danni magici subiti -6%) oppure *Penitenza* (restituisce il 15% dei danni a chi colpisce da vicino)
- **Talento al grado 8:** *Incrollabile* (subisce status il 40% in meno) oppure *Sentenza divina* (danni di luce +25%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Ammonimento** | magia | luce | 4 | portata 1-3 | danno magico di luce 95% · Silenzio 40% per 3 turni | innata |
| **Santuario** | cura | — | 12 | portata 0-2, area 2 | cura HP, potenza 60% | 120 |
| **Giudizio** | magia | luce | 16 | portata 1-4 | danno magico di luce 140% | 140 |
| **Catene** | magia | — | 8 | portata 1-3 | danno magico 50% · Radici 75% per 2 turni | 100 |
| **Muro di scudi** | supporto | — | 14 | su di sé, area 2 | Egida 100% per 2 turni | 140 |
| **Martello di luce** | fisica | luce | 8 | portata 1 | danno fisico di luce 160% | 110 |
| **Voto** | supporto | — | 10 | portata 0-3, area 1 | Rigenerazione 100% per 4 turni | 110 |
| **Suolo consacrato** | cura | — | 12 | portata 0-2, area 1 | cura HP, potenza 45% · lascia suolo sacro per 2 giri | 130 |

### Lama d'ombra

- **Accesso:** livello 8, 2 abilità di Esploratore padroneggiate, 1 abilità di Spadaruna padroneggiata
- **Livello 1:** HP 94, MP 22, ATK 17, DEF 9, MAG 8, RES 10, VEL 13, schivata 18, MOV 5, salto 3
- **Reazione:** Svanire — Una volta per battaglia, sotto metà degli HP entra in Ombra.
- **Lascito:** schivata +2
- **Talento al grado 2:** *Passo felpato* (schivata +8) oppure *Punti vitali* (critico +10%)
- **Talento al grado 5:** *Veleno lento* (status inflitti +20%) oppure *Primo sangue* (iniziativa di partenza +35)
- **Talento al grado 8:** *Mietitore* (abbattendo un nemico recupera il 25% degli HP) oppure *Colpo al cuore* (danni dei critici +50%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Pugnalata** | fisica | — | 4 | portata 1 | danno fisico 125% · Veleno 25% per 3 turni | innata |
| **Lama soporifera** | fisica | — | 8 | portata 1 | danno fisico 80% · Sonno 45% per 2 turni | 110 |
| **Zanna velenosa** | fisica | — | 6 | portata 1 | danno fisico 95% · Veleno 65% per 4 turni | 90 |
| **Danza delle lame** | fisica | — | 10 | portata 1, area 1 | danno fisico 85% | 130 |
| **Velo d'ombra** | supporto | — | 8 | su di sé | Rapidità 100% per 3 turni | 100 |
| **Manto d'ombra** | supporto | — | 8 | su di sé | Ombra 100% per 2 turni | 120 |
| **Colpo di grazia** | fisica | — | 10 | portata 1 | danno fisico 130% · danni +50% sotto il 30% degli HP | 150 |

### Dragone

- **Accesso:** livello 8, 2 abilità di Avanguardia padroneggiate, 1 abilità di Custode padroneggiata
- **Livello 1:** HP 114, MP 16, ATK 18, DEF 13, MAG 5, RES 9, VEL 10, schivata 6, MOV 4, salto 5
- **Reazione:** Cuore di drago — Una volta per battaglia sopravvive a un colpo mortale con 1 HP.
- **Lascito:** HP +8
- **Talento al grado 2:** *Gambe d'acciaio* (HP +6, salto +1) oppure *Punta di drago* (ignora il 15% della difesa)
- **Talento al grado 5:** *Scaglie* (danni fisici subiti -8%; dimezza i danni di fuoco) oppure *Slancio* (MOV +1)
- **Talento al grado 8:** *Sangue di drago* (danni fisici +15%) oppure *Ruggito antico* (inizia con Furia (2 turni))

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Salto** | fisica | — | 6 | portata 2-3 | danno fisico 135% | innata |
| **Picchiata** | fisica | — | 14 | portata 2-4 | danno fisico 190% | 150 |
| **Lancia del drago** | fisica | fuoco | 8 | portata 1-2 | danno fisico di fuoco 120% | 110 |
| **Ruggito** | supporto | — | 8 | su di sé, area 1 | Lentezza 70% per 3 turni | 100 |
| **Ali del drago** | supporto | — | 8 | su di sé | Volo 100% per 3 turni | 110 |
| **Soffio del drago** | fisica | fuoco | 12 | portata 1-3, area 1 | danno fisico di fuoco 95% · Ustione 50% per 3 turni | 140 |

### Bardo

- **Accesso:** livello 6, 2 abilità di Guaritore padroneggiate, 1 abilità di Esploratore padroneggiata
- **Livello 1:** HP 80, MP 34, ATK 9, DEF 8, MAG 12, RES 12, VEL 11, schivata 10, MOV 4, salto 2
- **Reazione:** Ritornello — Quando è colpito, lui e gli alleati vicini recuperano il 4% degli HP.
- **Lascito:** MP +6
- **Talento al grado 2:** *Orecchio assoluto* (MP +8, schivata +5) oppure *Voce piena* (cure +12%)
- **Talento al grado 5:** *Ritmo* (VEL +1) oppure *Tormentone* (status inflitti +20%)
- **Talento al grado 8:** *Preludio* (inizia con Rapidità (2 turni)) oppure *Applausi* (abbattendo un nemico recupera 12 MP; fortuna +10%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Ballata** | supporto | — | 6 | su di sé, area 2 | Rigenerazione 100% per 3 turni | innata |
| **Canto di guerra** | supporto | — | 12 | su di sé, area 2 | Rapidità 100% per 3 turni | 130 |
| **Ninna nanna** | supporto | — | 12 | portata 1-4, area 1 | Sonno 55% per 2 turni | 120 |
| **Nenia** | supporto | — | 8 | portata 1-4, area 1 | Lentezza 60% per 3 turni | 100 |
| **Inno** | cura | — | 14 | su di sé, area 2 | cura HP, potenza 70% | 120 |
| **Elegia** | supporto | — | 8 | portata 1-4, area 1 | Debolezza 65% per 3 turni | 110 |

### Alchimista

- **Accesso:** livello 6, 1 abilità di Guaritore padroneggiata, 1 abilità di Arcanista padroneggiata
- **Livello 1:** HP 90, MP 30, ATK 12, DEF 9, MAG 13, RES 11, VEL 10, schivata 8, MOV 4, salto 2
- **Reazione:** Antidoto — Resiste a metà degli status negativi.
- **Lascito:** HP +4, MP +4
- **Talento al grado 2:** *Tasche profonde* (fortuna +12%) oppure *Miscele forti* (danni magici +8%)
- **Talento al grado 5:** *Anticorpi* (immune a Veleno; subisce status il 15% in meno) oppure *Catalizzatore* (danni di fuoco +20%)
- **Talento al grado 8:** *Quintessenza* (cure +20%) oppure *Corrosivo* (25% di Breccia al colpo (2 turni))

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Lancio** | fisica | — | — | portata 2-4 | danno fisico 105% | innata |
| **Miscela esplosiva** | magia | fuoco | 9 | portata 2-4, area 1 | danno magico di fuoco 125% | 110 |
| **Vapori tossici** | supporto | — | 8 | portata 1-4, area 1 | Veleno 70% per 4 turni | 100 |
| **Panacea** | supporto | — | 6 | portata 0-2, area 1 | toglie gli status negativi | 90 |
| **Tonico** | cura | — | 6 | portata 0-1 | cura HP, potenza 130% | 90 |
| **Acido** | supporto | — | 9 | portata 1-4, area 1 | Breccia 70% per 3 turni | 110 |

### Geomante

- **Accesso:** livello 8, 1 abilità di Custode padroneggiata, 2 abilità di Arcanista padroneggiate
- **Livello 1:** HP 100, MP 32, ATK 12, DEF 11, MAG 16, RES 12, VEL 9, schivata 7, MOV 4, salto 3
- **Reazione:** Pelle di selce — Dopo un colpo fisico ottiene Egida per un turno.
- **Lascito:** DEF +1, RES +1
- **Talento al grado 2:** *Radici profonde* (rigenera il 3% degli HP a fine turno) oppure *Voce della roccia* (danni di terra +15%)
- **Talento al grado 5:** *Pelle di granito* (danni fisici subiti -12%) oppure *Linfa vitale* (+3 MP a ogni turno)
- **Talento al grado 8:** *Passo della montagna* (MOV +1, salto +1) oppure *Collera della terra* (danni magici +15%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Frana** | magia | — | 5 | portata 1-3 | danno magico 130% · Radici 20% per 2 turni | innata |
| **Sabbie mobili** | supporto | — | 10 | portata 1-4, area 1 | Zavorra 75% per 3 turni | 110 |
| **Terremoto** | magia | — | 20 | portata 2-4, area 2 | danno magico 120% | 160 |
| **Pelle di pietra** | supporto | — | 8 | portata 0-2, area 1 | Egida 100% per 3 turni | 100 |
| **Linfa** | supporto | — | 8 | portata 0-3, area 1 | Rigenerazione 100% per 3 turni | 90 |
| **Muro di rovi** | supporto | — | 10 | portata 1-4, area 1 | Radici 35% per 1 turno · lascia rovi per 3 giri | 120 |

### Invocatore

- **Accesso:** livello 10, 3 abilità di Arcanista padroneggiate, 1 abilità di Guaritore padroneggiata
- **Livello 1:** HP 62, MP 48, ATK 6, DEF 6, MAG 17, RES 13, VEL 9, schivata 5, MOV 3, salto 2
- **Reazione:** Vincolo — Recupera 5 MP in più a ogni turno.
- **Lascito:** MP +8
- **Talento al grado 2:** *Cerchio saldo* (MP +20) oppure *Richiamo* (danni magici +8%)
- **Talento al grado 5:** *Legame* (+5 MP a ogni turno) oppure *Spirito guardiano* (danni magici subiti -15%)
- **Talento al grado 8:** *Patto antico* (portata a distanza +1) oppure *Evocazione piena* (danni magici +15%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Scintilla** | magia | luce | 4 | portata 1-4 | danno magico di luce 100% | innata |
| **Spirito del fuoco** | magia | fuoco | 30 | portata 2-5, area 2 | danno magico di fuoco 150% | 180 |
| **Spirito del gelo** | magia | ghiaccio | 28 | portata 2-5, area 2 | danno magico di ghiaccio 140% · Lentezza 40% per 2 turni | 170 |
| **Spirito del tuono** | magia | fulmine | 26 | portata 2-5, area 1 | danno magico di fulmine 165% · Radici 35% per 2 turni | 170 |
| **Spirito dell'alba** | cura | — | 28 | portata 0-4, area 2 | cura HP, potenza 110% | 170 |
| **Spirito dell'abisso** | magia | acqua | 28 | portata 2-5, area 2 | danno magico d'acqua 150% · Bagnato 70% per 3 turni | 170 |
| **Spirito dell'ombra** | magia | ombra | 26 | portata 2-5, area 1 | danno magico d'ombra 155% · Maleficio 50% per 3 turni | 170 |

### Asceta

- **Accesso:** livello 5, 1 abilità di Avanguardia padroneggiata, 1 abilità di Esploratore padroneggiata
- **Livello 1:** HP 104, MP 18, ATK 15, DEF 10, MAG 8, RES 11, VEL 12, schivata 12, MOV 5, salto 3
- **Reazione:** Flusso — Schiva il 6% in più e risponde spesso ai colpi ravvicinati.
- **Lascito:** ATK +1, schivata +1
- **Talento al grado 2:** *Corpo vuoto* (RES +1, schivata +6) oppure *Nocche di ferro* (danni fisici +8%)
- **Talento al grado 5:** *Spirito saldo* (subisce status il 30% in meno) oppure *Contrappasso* (20% di contrattaccare da vicino)
- **Talento al grado 8:** *Mille mani* (25% di colpire due volte) oppure *Respiro eterno* (rigenera il 5% degli HP a fine turno)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Palmo** | fisica | — | 3 | portata 1 | danno fisico 115% · respinge di 1 | innata |
| **Raffica di pugni** | fisica | — | 8 | portata 1 | danno fisico 52%, 3 colpi | 100 |
| **Calcio rotante** | fisica | — | 9 | portata 1, area 1 | danno fisico 90% · respinge di 1 | 120 |
| **Onda d'urto** | fisica | vento | 8 | portata 1-3 | danno fisico di vento 105% | 110 |
| **Respiro interiore** | cura | — | 8 | su di sé | cura HP, potenza 150% · toglie gli status negativi | 90 |
| **Punto di pressione** | fisica | — | 8 | portata 1 | danno fisico 90% · Debolezza 70% per 3 turni | 120 |

### Negromante

- **Accesso:** livello 8, 2 abilità di Arcanista padroneggiate, 1 abilità di Guaritore padroneggiata
- **Livello 1:** HP 82, MP 46, ATK 7, DEF 8, MAG 18, RES 13, VEL 9, schivata 5, MOV 4, salto 2
- **Reazione:** Mietitura — Ogni volta che un'unità cade KO recupera il 10% degli HP e 6 MP.
- **Lascito:** MAG +2
- **Talento al grado 2:** *Freddo della tomba* (HP +6; dimezza i danni d'ombra) oppure *Sussurri* (danni d'ombra +12%)
- **Talento al grado 5:** *Raccolto* (abbattendo un nemico recupera il 20% degli HP; abbattendo un nemico recupera 8 MP) oppure *Contagio* (status inflitti +25%)
- **Talento al grado 8:** *Oltre la soglia* (una volta per battaglia resiste a un colpo mortale) oppure *Notte fonda* (danni d'ombra +25%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Morso d'ombra** | magia | ombra | 6 | portata 1-4 | danno magico d'ombra 95% · recupera metà dei danni | innata |
| **Maledizione** | supporto | — | 10 | portata 1-4, area 1 | Maleficio 75% per 3 turni | 110 |
| **Sentenza** | supporto | — | 20 | portata 1-3 | Condanna 45% per 3 turni | 180 |
| **Risucchio d'anima** | magia | ombra | 12 | portata 1-4 | danno magico d'ombra 120% · brucia 12 MP | 130 |
| **Miasma** | magia | ombra | 20 | portata 2-5, area 2 | danno magico d'ombra 85% · lascia miasma per 3 giri | 160 |
| **Patto di sangue** | supporto | — | — | su di sé | Concentrazione 100% per 4 turni · costa il 12% dei propri HP | 100 |

### Cronomante

- **Accesso:** livello 10, 2 abilità di Arcanista padroneggiate, 1 abilità di Bardo padroneggiata
- **Livello 1:** HP 70, MP 38, ATK 7, DEF 7, MAG 13, RES 12, VEL 11, schivata 7, MOV 4, salto 2
- **Reazione:** Balzo nel tempo — Chi lo colpisce perde 12 punti di iniziativa.
- **Lascito:** MP +6
- **Talento al grado 2:** *Un passo avanti* (iniziativa di partenza +30) oppure *Secondi rubati* (VEL +1)
- **Talento al grado 5:** *Orologio interno* (immune a Lentezza; +2 MP a ogni turno) oppure *Anticipo* (schivata +10)
- **Talento al grado 8:** *Ora d'oro* (inizia con Rapidità (3 turni)) oppure *Fine dei tempi* (danni magici +15%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Rintocco** | magia | — | 5 | portata 1-4 | danno magico 95% · iniziativa -15 | innata |
| **Accelerazione** | supporto | — | 10 | portata 0-4 | Rapidità 100% per 3 turni | 120 |
| **Stasi** | supporto | — | 12 | portata 1-4, area 1 | Lentezza 80% per 3 turni | 120 |
| **Furto di tempo** | magia | — | 14 | portata 1-4 | danno magico 80% · iniziativa -45 | 150 |
| **Riavvolgere** | cura | — | 13 | portata 0-4 | cura HP, potenza 120% · toglie gli status negativi | 130 |
| **Istante donato** | supporto | — | 16 | portata 1-4 | iniziativa +45 | 160 |

### Danzalame

- **Accesso:** livello 8, 1 abilità di Esploratore padroneggiata, 1 abilità di Bardo padroneggiata
- **Livello 1:** HP 84, MP 22, ATK 14, DEF 8, MAG 9, RES 10, VEL 13, schivata 16, MOV 5, salto 3
- **Reazione:** Controtempo — Quando un colpo la manca guadagna 25 punti di iniziativa.
- **Lascito:** ATK +1, schivata +1
- **Talento al grado 2:** *Grazia* (schivata +7) oppure *Lame gemelle* (12% di colpire due volte)
- **Talento al grado 5:** *Battuta* (critico +12%) oppure *Passo doppio* (MOV +1)
- **Talento al grado 8:** *Estasi* (sotto un terzo degli HP danni +30%) oppure *Crescendo* (danni dei critici +45%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Passo di lama** | fisica | — | 4 | portata 1-2 | danno fisico 108% | innata |
| **Piroetta** | fisica | — | 8 | su di sé, area 1 | danno fisico 95% | 110 |
| **Danza del velo** | supporto | — | 10 | su di sé, area 1 | Velo 100% per 3 turni | 100 |
| **Danza del ferro** | supporto | — | 12 | su di sé, area 1 | Furia 100% per 3 turni | 130 |
| **Affondo teatrale** | fisica | — | 8 | portata 1 | danno fisico 120% · Marchio 65% per 3 turni | 110 |
| **Gran finale** | fisica | — | 16 | portata 1 | danno fisico 62%, 3 colpi · danni +50% sotto il 30% degli HP | 170 |

### Berserker

- **Accesso:** livello 6, 2 abilità di Avanguardia padroneggiate
- **Livello 1:** HP 126, MP 12, ATK 18, DEF 9, MAG 4, RES 7, VEL 10, schivata 4, MOV 4, salto 2
- **Reazione:** Sangue caldo — Quando è colpito guadagna 10 punti di iniziativa.
- **Lascito:** HP +10
- **Talento al grado 2:** *Cicatrici* (HP +15) oppure *Sangue alla testa* (danni fisici +10%)
- **Talento al grado 5:** *Dolore dolce* (sotto un terzo degli HP danni +25%) oppure *Massacro* (abbattendo un nemico recupera il 25% degli HP)
- **Talento al grado 8:** *Indomabile* (una volta per battaglia resiste a un colpo mortale) oppure *Carneficina* (critico +20%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Colpo furente** | fisica | — | 2 | portata 1 | danno fisico 155% · costa il 6% dei propri HP | innata |
| **Urlo di guerra** | supporto | — | 4 | su di sé | Furia 100% per 4 turni | 80 |
| **Spaccaterra** | fisica | terra | 10 | portata 1-2, area 1 | danno fisico di terra 105% | 130 |
| **Mannaia** | fisica | — | 8 | portata 1 | danno fisico 135% · danni +50% sotto il 30% degli HP | 130 |
| **Sete di sangue** | fisica | — | 8 | portata 1 | danno fisico 120% · recupera metà dei danni | 120 |
| **Carica del toro** | fisica | — | 8 | portata 1-2 | danno fisico 125% · respinge di 2 | 120 |

### Artificiere

- **Accesso:** livello 7, 2 abilità di Esploratore padroneggiate, 1 abilità di Alchimista padroneggiata
- **Livello 1:** HP 92, MP 24, ATK 15, DEF 10, MAG 9, RES 9, VEL 10, schivata 8, MOV 4, salto 2
- **Reazione:** Tagliola di riserva — Chi lo colpisce da vicino si ritrova dei rovi sotto i piedi.
- **Lascito:** ATK +1, DEF +1
- **Talento al grado 2:** *Corazza rinforzata* (DEF +3) oppure *Canna lunga* (portata a distanza +1)
- **Talento al grado 5:** *Punte temprate* (ignora il 20% della difesa) oppure *Officina da campo* (fortuna +15%; rigenera il 2% degli HP a fine turno)
- **Talento al grado 8:** *Caricatore rapido* (25% di colpire due volte) oppure *Polvere nera* (danni di fuoco +30%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Sparachiodi** | fisica | — | — | portata 2-5 | danno fisico 98% · ignora il 30% della difesa | innata |
| **Tagliole** | supporto | — | 8 | portata 1-4, area 1 | lascia rovi per 4 giri | 100 |
| **Fumogeno** | supporto | — | 8 | portata 1-4, area 1 | Cecità 60% per 2 turni · lascia bruma per 2 giri | 100 |
| **Granata incendiaria** | magia | fuoco | 12 | portata 2-4, area 1 | danno magico di fuoco 115% · lascia fiamme per 2 giri | 130 |
| **Arpione** | fisica | — | 8 | portata 2-4 | danno fisico 95% · attira di 2 | 110 |
| **Corazza reattiva** | supporto | — | 8 | portata 0-3 | Egida 100% per 4 turni | 100 |

### Tempestario

- **Accesso:** livello 7, 1 abilità di Arcanista padroneggiata, 1 abilità di Esploratore padroneggiata
- **Livello 1:** HP 76, MP 38, ATK 8, DEF 7, MAG 16, RES 11, VEL 11, schivata 8, MOV 4, salto 3
- **Reazione:** Carica statica — Chi lo colpisce da vicino subisce una scossa.
- **Lascito:** MAG +1, MP +4
- **Talento al grado 2:** *Nuvola bassa* (schivata +6) oppure *Carica* (danni di fulmine +12%; danni di vento +12%)
- **Talento al grado 5:** *Occhio del ciclone* (danni magici subiti -12%) oppure *Alta marea* (danni d'acqua +20%)
- **Talento al grado 8:** *Tempesta perfetta* (status inflitti +25%) oppure *Fulmine di ritorno* (critico +18%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Folata** | magia | vento | 5 | portata 1-4 | danno magico di vento 95% · respinge di 1 | innata |
| **Onda** | magia | acqua | 10 | portata 1-4, area 1 | danno magico d'acqua 110% · Bagnato 85% per 3 turni | 110 |
| **Ciclone** | magia | vento | 20 | portata 2-5, area 2 | danno magico di vento 120% · respinge di 1 | 160 |
| **Pioggia** | supporto | acqua | 8 | portata 0-5, area 2 | Bagnato 95% per 3 turni | 90 |
| **Fulmine globulare** | magia | fulmine | 16 | portata 2-5 | danno magico di fulmine 150% | 150 |
| **Bruma** | supporto | — | 9 | portata 0-3, area 1 | Velo 100% per 2 turni · lascia bruma per 3 giri | 100 |

### Oracolo

- **Accesso:** livello 9, 2 abilità di Guaritore padroneggiate, 1 abilità di Arcanista padroneggiata
- **Livello 1:** HP 74, MP 38, ATK 7, DEF 7, MAG 13, RES 14, VEL 10, schivata 7, MOV 4, salto 2
- **Reazione:** Preveggenza — Il primo colpo subito in ogni battaglia è dimezzato.
- **Lascito:** RES +2
- **Talento al grado 2:** *Terzo occhio* (RES +3, MP +8) oppure *Buon auspicio* (fortuna +15%)
- **Talento al grado 5:** *Fili del destino* (subisce status il 35% in meno) oppure *Visione* (danni magici +10%)
- **Talento al grado 8:** *Già visto* (iniziativa di partenza +40) oppure *Stella polare* (danni di luce +25%; cure +10%)

| Abilità | Tipo | Elemento | MP | Portata | Effetto | RP |
|---|---|---|---|---|---|---|
| **Presagio** | magia | luce | 5 | portata 1-4 | danno magico di luce 95% · Marchio 35% per 2 turni | innata |
| **Rivelazione** | supporto | — | 12 | portata 0-3, area 1 | Concentrazione 100% per 3 turni | 130 |
| **Stella cadente** | magia | luce | 18 | portata 2-5, area 1 | danno magico di luce 145% | 160 |
| **Velo del fato** | supporto | — | 8 | portata 0-3, area 1 | Velo 100% per 3 turni | 100 |
| **Bagliore** | supporto | — | 8 | portata 1-4, area 1 | Cecità 75% per 3 turni | 100 |
| **Consacrazione** | cura | — | 16 | portata 0-3, area 2 | cura HP, potenza 70% · lascia suolo sacro per 2 giri | 150 |

## Status

| Status |  | Effetto |
|---|---|---|
| **Veleno** | malus | Perde l'8% degli HP massimi a fine turno. |
| **Sonno** | malus | Salta i turni; si sveglia se subisce danni. |
| **Silenzio** | malus | Non può usare magie, cure e incantesimi di supporto. |
| **Lentezza** | malus | Accumula iniziativa a metà velocità; MOV −1. |
| **Radici** | malus | Non può muoversi. |
| **Rapidità** | bonus | Accumula iniziativa una volta e mezza più in fretta; MOV +1. |
| **Egida** | bonus | Riduce di un terzo i danni fisici subiti. |
| **Rigenerazione** | bonus | Recupera l'8% degli HP massimi a fine turno. |
| **Zavorra** | malus | Appesantito: MOV −2 e salto −1. |
| **Volo** | bonus | Ignora dislivelli e costi del terreno. |
| **Ustione** | malus | Perde il 6% degli HP massimi a fine turno e infligge il 10% di danni fisici in meno. |
| **Bagnato** | malus | Il fulmine lo colpisce più forte, il ghiaccio lo congela, la terra lo impantana. |
| **Congelato** | malus | Salta il turno; un colpo fisico o di terra lo frantuma. |
| **Cecità** | malus | I suoi colpi fisici mancano molto più spesso. |
| **Furia** | bonus | Infligge il 25% di danni in più e ne subisce il 10% in più. |
| **Debolezza** | malus | Infligge il 25% di danni in meno. |
| **Breccia** | malus | Subisce il 25% di danni fisici in più. |
| **Marchio** | malus | Subisce il 15% di danni in più e colpi critici più spesso. |
| **Velo** | bonus | Riduce di un terzo i danni magici subiti. |
| **Concentrazione** | bonus | Magie e cure più forti del 25%. |
| **Condanna** | malus | Allo scadere cade KO (i campioni perdono metà degli HP). |
| **Maleficio** | malus | Le cure ricevute valgono la metà. |
| **Ombra** | bonus | Non può essere preso di mira da lontano; svanisce quando attacca. |

## Reazioni elementali

| Reazione | Come nasce e che cosa fa |
|---|---|
| **Conduzione** | fulmine su Bagnato: +40%, la scossa passa ai vicini bagnati |
| **Congelamento** | ghiaccio su Bagnato: congela |
| **Vapore** | acqua o ghiaccio su Ustione, fuoco su Congelato: +20% e bruma |
| **Detonazione** | fuoco su Veleno: +45% |
| **Propagazione** | vento su Ustione: le fiamme passano ai vicini |
| **Fango** | terra su Bagnato: +15% e Zavorra |
| **Frattura** | colpo fisico o terra su Congelato: +50% e Breccia |
| **Esorcismo** | luce su Maleficio o Condanna: +40% e li dissolve |
| **Appassimento** | ombra su Rigenerazione: +25% e la ruba |

## Campi sulle caselle

| Campo | Effetto |
|---|---|
| **Fiamme** | brucia chi ci finisce il turno (6% HP e Ustione) |
| **Lastra di ghiaccio** | l'acqua gelata si attraversa a piedi; schivata −10 |
| **Bruma** | schivata +20 |
| **Miasma** | avvelena chi ci finisce il turno |
| **Suolo sacro** | cura il 6% degli HP a chi ci finisce il turno |
| **Rovi** | 5% HP a chi ci entra o ci resta; costa un passo in più |

## Presagi

| Presagio | Effetto per tutta la battaglia |
|---|---|
| **Nebbia fitta** | bruma su molte caselle: chi ci sta dentro è difficile da colpire |
| **Incendi** | a ogni giro una casella prende fuoco |
| **Pioggia battente** | a ogni giro ci si bagna: attenti a fulmini e ghiaccio; fuoco −20% |
| **Luna rossa** | ombra +25% e critici +8% |
| **Vento di burrasca** | spinte di una casella in più, vento +25% |
| **Terra consacrata** | terreni sacri sul campo, cure +20% |
| **Gelata** | l'acqua è ghiacciata, ghiaccio +25% |
| **Ora delle streghe** | status negativi +25% di riuscita |
| **Stella dei mercanti** | bottino più frequente e più raro |
| **Sangue caldo** | tutti cominciano sotto Furia |
| **Rovi dappertutto** | rovi sparsi sul campo |
| **Aria elettrica** | fulmine +25%, tutti cominciano rapidi |

## Statuti

- Niente cure
- Niente fuoco
- Niente ghiaccio
- Niente fulmine
- Niente armi a distanza
- Niente magia offensiva
- Divieto d'eco
- Divieto di colpire dall'alto
- Niente alterazioni
- Niente ombra
- Niente acqua
- Divieto di colpire alle spalle
- Niente consumabili
- Vietato spingere

## Caratteri

| Carattere | Come combatte |
|---|---|
| **Furia** | va addosso al nemico più vicino e non si ritira |
| **Prudenza** | evita i rischi e combatte da posizioni sicure |
| **Protezione** | resta accanto ai compagni feriti |
| **Istinto di caccia** | insegue la preda più debole |
| **Astuzia** | cerca fianchi, alture e trappole |
| **Avidità** | il bottino prima di tutto |
| **Rigore** | non viola mai uno statuto |
| **Paura** | scappa appena una ferita si fa seria |
| **Comando** | concentra i colpi di tutta la squadra |
| **Vendetta** | ricorda chi ha colpito, e ricambia |
| **Crudeltà** | logora con veleni e maledizioni |
| **Onore** | sfida il più forte a viso aperto |

## Oggetti

### Basi

- **Arma** (24): spada, spadone, lancia, ascia, mazza, pugnale, sciabola, arco corto, arco lungo, balestra, bacchetta, verga, bastone, lama runica, flagello, tomo, tirapugni, falce, clessidra, ventaglio, bipenne, sputafuoco, sfera, tridente
- **Armatura** (10): tunica, veste, saio, giubba, giaco, usbergo, brigantina, corazza, grembiule, casacca
- **Copricapo** (9): elmo, barbuta, cappuccio, cappello, cerchietto, benda, maschera, diadema, elmetto
- **Accessorio** (11): anello, amuleto, cintura, bracciale, mantello, spilla, talismano, orecchino, scudo, guanto, collana

### Fattura

| Fattura | Statistiche di base |
|---|---|
| grezza | 85% |
| modesta | 93% |
| normale | 100% |
| pregevole | 107% |
| eccellente | 115% |
| magistrale | 125% |

### Affissi

I valori sono quelli del grado III; gli altri gradi danno 70%, 85%, 100%, 115%, 130%. Le statistiche crescono con il materiale.

| Affisso | Dove | Dalla rarità | Effetto |
|---|---|---|---|
| affilato | arma | non comune | ATK +2 |
| pesante | arma | non comune | ATK +3, VEL -1 |
| arcano | arma, copricapo, accessorio | non comune | MAG +2 |
| robusto | armatura, copricapo, accessorio | non comune | HP +6 |
| saldo | armatura, copricapo | non comune | DEF +2 |
| benedetto | armatura, copricapo, accessorio | non comune | RES +2 |
| mistico | arma, armatura, copricapo, accessorio | non comune | MP +5 |
| rapido | arma, copricapo, accessorio | raro | VEL +1 |
| sfuggente | armatura, copricapo, accessorio | non comune | schivata +6 |
| equilibrato | arma | non comune | ATK +1, DEF +1, MAG +1, RES +1 |
| antico | arma, armatura, copricapo, accessorio | epico | ATK +1, DEF +1, MAG +1, RES +1, HP +4, MP +2 |
| velenoso | arma | non comune | 20% di Veleno al colpo (3 turni) |
| vampirico | arma | raro | assorbe il 15% dei danni inflitti |
| fiammeggiante | arma | non comune | attacchi di fuoco |
| gelido | arma | non comune | attacchi di ghiaccio |
| folgorante | arma | non comune | attacchi di fulmine |
| sacro | arma | raro | attacchi di luce |
| rigenerante | armatura, copricapo, accessorio | raro | rigenera il 4% degli HP a fine turno |
| del Lupo | arma, armatura, copricapo, accessorio | non comune | ATK +2, HP +4 |
| dell'Orso | armatura, copricapo, accessorio | non comune | DEF +1, HP +8 |
| della Volpe | arma, armatura, copricapo, accessorio | raro | VEL +1, schivata +4 |
| del Gufo | arma, armatura, copricapo, accessorio | non comune | MAG +2, MP +4 |
| della Quercia | armatura, copricapo, accessorio | non comune | DEF +2, RES +2 |
| del Falco | arma, accessorio | raro | ATK +1, VEL +1 |
| della Serpe | arma | non comune | ATK +1, schivata +3 |
| del Viandante | copricapo, accessorio | epico | MOV +1 |
| dello Stambecco | copricapo, accessorio | raro | salto +1 |
| della Fenice | armatura, copricapo, accessorio | epico | RES +1, HP +5, rigenera il 3% degli HP a fine turno |
| della Salamandra | armatura, copricapo, accessorio | non comune | dimezza i danni di fuoco |
| della Brina | armatura, copricapo, accessorio | non comune | dimezza i danni di ghiaccio |
| della Tempesta | armatura, copricapo, accessorio | non comune | dimezza i danni di fulmine |
| dell'Alba | armatura, copricapo, accessorio | raro | dimezza i danni di luce |
| della Veglia | copricapo, accessorio | raro | immune a Sonno |
| della Voce | copricapo, accessorio | raro | immune a Silenzio |
| della Purezza | armatura, copricapo, accessorio | raro | immune a Veleno |
| dei Rovi | arma | raro | 15% di Radici al colpo (2 turni) |
| del Sonno | arma | epico | 10% di Sonno al colpo (2 turni) |
| del Silenzio | arma | raro | 15% di Silenzio al colpo (2 turni) |
| del Gelo | arma | non comune | 20% di Lentezza al colpo (3 turni) |
| crudele | arma | non comune | critico +6% |
| feroce | arma | raro | danni dei critici +20% |
| penetrante | arma | non comune | ignora il 12% della difesa |
| bellicoso | arma | raro | danni fisici +6% |
| incantato | arma, copricapo, accessorio | raro | danni magici +6% |
| ardente | arma, accessorio | non comune | danni di fuoco +10% |
| brumale | arma, accessorio | non comune | danni di ghiaccio +10% |
| tonante | arma, accessorio | non comune | danni di fulmine +10% |
| luminoso | arma, accessorio | non comune | danni di luce +10% |
| ondoso | arma, accessorio | non comune | danni d'acqua +10% |
| terrestre | arma, accessorio | non comune | danni di terra +10% |
| arioso | arma, accessorio | non comune | danni di vento +10% |
| tenebroso | arma, accessorio | non comune | danni d'ombra +10% |
| marino | arma | non comune | attacchi d'acqua |
| tellurico | arma | non comune | attacchi di terra |
| turbinante | arma | non comune | attacchi di vento |
| notturno | arma | raro | attacchi d'ombra |
| pietoso | arma, accessorio | non comune | cure +8% |
| spinoso | armatura, copricapo, accessorio | non comune | restituisce l'8% dei danni a chi colpisce da vicino |
| corazzato | armatura, copricapo | raro | danni fisici subiti -5% |
| schermato | armatura, copricapo, accessorio | raro | danni magici subiti -5% |
| fortunato | copricapo, accessorio | non comune | fortuna +10% |
| ostinato | armatura, copricapo, accessorio | non comune | subisce status il 12% in meno |
| disperato | arma, armatura, copricapo, accessorio | raro | sotto un terzo degli HP danni +15% |
| gemello | arma | epico | 10% di colpire due volte |
| titanico | armatura, accessorio | epico | HP +14 |
| sapiente | copricapo, accessorio | raro | MAG +1, RES +1, MP +4 |
| della Sorgente | copricapo, accessorio | raro | +2 MP a ogni turno |
| del Carnefice | arma | raro | abbattendo un nemico recupera il 12% degli HP |
| del Divoratore | arma | non comune | abbattendo un nemico recupera 6 MP |
| della Rupe | armatura, copricapo, accessorio | non comune | dimezza i danni di terra |
| dell'Abisso | armatura, copricapo, accessorio | non comune | dimezza i danni d'acqua |
| dei Cieli | armatura, copricapo, accessorio | non comune | dimezza i danni di vento |
| dell'Eclissi | armatura, copricapo, accessorio | raro | dimezza i danni d'ombra |
| della Risposta | armatura, copricapo, accessorio | raro | 12% di contrattaccare da vicino |
| del Lampo | arma, armatura, copricapo, accessorio | non comune | iniziativa di partenza +12 |
| dell'Orizzonte | arma, accessorio | epico | portata a distanza +1 |
| del Contagio | arma, accessorio | raro | status inflitti +8% |
| del Marchio | arma | raro | 15% di Marchio al colpo (2 turni) |
| della Breccia | arma | raro | 12% di Breccia al colpo (2 turni) |
| della Brace | arma | non comune | 20% di Ustione al colpo (3 turni) |
| della Notte Cieca | arma | raro | 12% di Cecità al colpo (2 turni) |
| del Maleficio | arma | raro | 15% di Maleficio al colpo (3 turni) |
| della Pioggia | arma | non comune | 30% di Bagnato al colpo (3 turni) |
| della Fretta | copricapo, accessorio | epico | inizia con Rapidità (1 turno) |
| dell'Egida | armatura, copricapo, accessorio | raro | inizia con Egida (2 turni) |
| del Velo | armatura, copricapo, accessorio | raro | inizia con Velo (2 turni) |
| dell'Ombra | armatura, copricapo, accessorio | epico | inizia con Ombra (1 turno) |
| del Rogo Spento | armatura, copricapo, accessorio | non comune | immune a Ustione |
| della Vista Chiara | copricapo, accessorio | raro | immune a Cecità |
| del Disgelo | armatura, copricapo, accessorio | raro | immune a Congelato |
| del Domani | copricapo, accessorio | epico | immune a Condanna |
| del Passo Libero | armatura, copricapo, accessorio | non comune | immune a Radici |
| del Passo Lesto | armatura, copricapo, accessorio | raro | immune a Lentezza |
| del Cacciatore di Corazze | arma, accessorio | non comune | danni contro i corazzati +12% |
| del Cacciatore di Maghi | arma, accessorio | non comune | danni contro gli incantatori +12% |
| dell'Eretico | arma, accessorio | raro | danni contro i guaritori +14% |
| dell'Uccellatore | arma, accessorio | raro | danni contro gli sfuggenti +12% |
| dell'Ammazzagiganti | arma, accessorio | raro | danni contro i più esperti +14% |
| del Cinghiale | armatura, accessorio | non comune | ATK +1, DEF +1, HP +6 |
| del Cigno | armatura, copricapo, accessorio | non comune | MAG +1, RES +1, MP +3, schivata +2 |
| del Grifone | arma, armatura, copricapo, accessorio | raro | ATK +2, MAG +2 |
| del Drago | arma, armatura, copricapo, accessorio | epico | ATK +2, DEF +2, HP +8 |

### Leggendari

| Nome | Effetti | Insegna | Storia |
|---|---|---|---|
| **Lama dell'Alba** | ATK +4, RES +2, attacchi di luce, rigenera il 4% degli HP a fine turno | — | *Forgiata il giorno in cui fu scritto il Patto.* |
| **Zanna di Velmara** | ATK +3, VEL +1, schivata +6, 35% di Veleno al colpo (3 turni) | Dardo velenoso | *Un dente di serpe incastonato nell'argento.* |
| **Bastione dei Custodi** | DEF +4, RES +3, HP +10, immune a Sonno, dimezza i danni di luce | — | *Ha retto la Sala dei Custodi per tre assedi.* |
| **Sigillo del Patto** | RES +3, MP +8, immune a Silenzio, immune a Sonno | — | *Chi lo porta non può essere zittito.* |
| **Arco di Brace** | ATK +3, attacchi di fuoco | Raffica | *Le frecce si accendono appena lasciano la corda.* |
| **Verga delle Nevi Eterne** | MAG +5, attacchi di ghiaccio, 30% di Lentezza al colpo (3 turni) | Gelo | *Non si è mai sciolta, nemmeno a Bocca di Brace.* |
| **Tuono di Nebbiaforte** | ATK +4, MAG +1, attacchi di fulmine, 20% di Radici al colpo (2 turni) | Catene | *Ogni colpo rimbomba come la palude in tempesta.* |
| **Corona di Radici** | MAG +2, RES +2, rigenera il 6% degli HP a fine turno, immune a Veleno | — | *Germoglia ancora, a ogni primavera.* |
| **Mantello del Viandante Grigio** | VEL +1, schivata +8, dimezza i danni di ghiaccio | — | *Appartenne a chi attraversò Velmara senza mai fermarsi.* |
| **Veste della Sorgente** | MAG +2, RES +3, MP +10, rigenera il 4% degli HP a fine turno | Cura maggiore | *Tessuta con l'acqua della sorgente di Lunaverde.* |
| **Fauce del Vulcano** | ATK +6, attacchi di fuoco, assorbe il 20% dei danni inflitti | — | *Ancora calda dalle forge della Cenere.* |
| **Elmo del Cielo Spezzato** | DEF +3, HP +8, dimezza i danni di fulmine | — | *Una crepa lo attraversa: il fulmine che lo colpì non l'ha piegato.* |
| **Eco di Varen** | ATK +3, MAG +3, assorbe il 15% dei danni inflitti, 20% di Silenzio al colpo (2 turni) | Lama vorace | *La lama dell'ultimo Custode caduto.* |
| **Anello di Lunaverde** | ATK +2, MAG +2, VEL +1 | — | *Un semplice anello di campagna che non perde mai lucentezza.* |
| **Cintura delle Sabbie** | HP +10, dimezza i danni di fuoco, immune a Veleno | — | *Dono dei carovanieri di Sabbiarossa.* |
| **Grimorio della Cenere** | MAG +5, MP +8, attacchi di fuoco | Vampa | *Le sue pagine bruciano senza consumarsi.* |
| **Falce della Notte Lunga** | ATK +4, MAG +3, danni d'ombra +25%, abbattendo un nemico recupera il 15% degli HP | — | *Miete anche le stelle, dicono i Negromanti.* |
| **Clessidra delle Ore Perdute** | MAG +5, MP +8, iniziativa di partenza +25, +3 MP a ogni turno | Accelerazione | *La sabbia scorre verso l'alto quando nessuno guarda.* |
| **Urlo di Karrag** | ATK +7, danni fisici +12%, sotto un terzo degli HP danni +25% | Urlo di guerra | *Chi la impugna sente ancora la voce del vecchio capo.* |
| **Ventaglio delle Mille Braci** | ATK +4, MAG +2, danni di fuoco +20%, 15% di colpire due volte | — | *Ogni stecca è una lama, ogni lama una scintilla.* |
| **Pugno del Monaco Muto** | ATK +4, schivata +4, 20% di colpire due volte, 20% di Silenzio al colpo (2 turni) | — | *Fece voto di silenzio e lo impose agli altri.* |
| **Tridente delle Maree** | ATK +2, MAG +4, attacchi d'acqua, danni d'acqua +25% | Onda | *Sa di sale anche a mille leghe dal mare.* |
| **Occhio di Sibilla** | MAG +4, RES +3, critico +10%, immune a Cecità | — | *Vede il colpo prima che parta.* |
| **Voce di Ferro** | ATK +6, ignora il 30% della difesa, portata a distanza +1 | — | *Parla poco, si sente lontano.* |
| **Scudo dello Specchio** | DEF +4, RES +3, danni magici subiti -12%, restituisce il 15% dei danni a chi colpisce da vicino | — | *Rimanda al mittente.* |
| **Maschera Senzavolto** | ATK +2, MAG +2, schivata +5, inizia con Ombra (2 turni), critico +8% | — | *Ysolde la portò finché dimenticò il proprio viso.* |
| **Diadema dell'Eclissi** | MAG +3, MP +8, danni d'ombra +15%, danni di luce +15% | — | *Metà luce, metà ombra, nessuna delle due vince.* |
| **Casacca del Vento Fermo** | DEF +2, schivata +8, dimezza i danni di vento, iniziativa di partenza +20 | — | *Non si muove una piega, neppure nella bufera.* |
| **Cuore di Montagna** | DEF +3, HP +12, dimezza i danni di terra, danni fisici subiti -8% | — | *Batte una volta al secolo.* |
| **Anello della Fame** | ATK +2, MAG +2, assorbe il 12% dei danni inflitti, abbattendo un nemico recupera 8 MP | — | *Non è mai sazio.* |
| **Elmetto del Mastro Artefice** | DEF +2, HP +8, fortuna +20%, ignora il 10% della difesa | — | *Pieno di tacche: una per ogni invenzione esplosa.* |
| **Guanto del Ladro di Stelle** | ATK +3, schivata +3, fortuna +25%, critico +6% | — | *Le dita brillano ancora un poco.* |
| **Orecchino della Sirena** | MAG +2, MP +8, cure +15%, immune a Silenzio | — | *Chi lo indossa sente cantare il fondale.* |
| **Usbergo dei Rovi** | DEF +3, HP +8, restituisce il 25% dei danni a chi colpisce da vicino, immune a Radici | — | *Gli anelli hanno spine, e le spine hanno fiori.* |
| **Collana del Fulmine Lento** | MAG +3, MP +5, danni di fulmine +25%, status inflitti +10% | — | *Il tuono arriva prima del lampo.* |
| **Arco della Luna Nera** | ATK +3, schivata +3, attacchi d'ombra, 25% di Cecità al colpo (2 turni) | — | *Le sue frecce si vedono solo dopo.* |
| **Mazza di Pietraviva** | ATK +4, RES +2, attacchi di terra, 25% di Breccia al colpo (2 turni) | — | *Scolpita da un Roccioso nel proprio braccio.* |
| **Sciabola del Maestrale** | ATK +3, MAG +1, VEL +1, attacchi di vento, 12% di colpire due volte | — | *Taglia l'aria e l'aria la ringrazia.* |
| **Tunica del Martire** | RES +2, HP +15, una volta per battaglia resiste a un colpo mortale | — | *Rammendata tante volte quante sono le sue morti.* |
| **Libro del Domani** | MAG +4, MP +10, immune a Condanna, subisce status il 25% in meno | — | *L'ultima pagina cambia ogni notte.* |
| **Bastone del Pellegrino** | MAG +3, RES +3, MOV +1, +3 MP a ogni turno | — | *Ha toccato ogni soglia di Velmara.* |

### Completi

| Completo | 2 pezzi | 3 pezzi | 4 pezzi |
|---|---|---|---|
| **Guardia di Cenere** | HP +15 | DEF +3, dimezza i danni di fuoco, danni fisici subiti -8% | una volta per battaglia resiste a un colpo mortale |
| **Volo del Falco** | schivata +6 | critico +12% | portata a distanza +1, 15% di colpire due volte |
| **Veglia della Notte** | schivata +8 | critico +10%, danni dei critici +25% | inizia con Ombra (2 turni) |
| **Cerchio Astrale** | MAG +3, MP +15 | danni magici +12% | portata a distanza +1, +4 MP a ogni turno |
| **Grazia della Sorgente** | HP +10 | RES +3, cure +18% | inizia con Rigenerazione (4 turni), +3 MP a ogni turno |
| **Cuore di Tempesta** | danni di fulmine +15%, danni di vento +15% | iniziativa di partenza +25 | 20% di colpire due volte |
| **Radice Antica** | rigenera il 3% degli HP a fine turno | restituisce il 15% dei danni a chi colpisce da vicino, dimezza i danni di terra | danni fisici subiti -12%, danni magici subiti -12% |
| **Corte d'Inverno** | dimezza i danni di ghiaccio, danni di ghiaccio +15% | 25% di Lentezza al colpo (2 turni) | status inflitti +25%, danni magici subiti -10% |
| **Patto di Sangue** | danni fisici +10% | assorbe il 10% dei danni inflitti | sotto un terzo degli HP danni +40% |
| **Ore Perdute** | VEL +1 | iniziativa di partenza +25, subisce status il 20% in meno | inizia con Rapidità (3 turni) |
| **Carovana d'Oro** | fortuna +15% | HP +10, fortuna +20% | abbattendo un nemico recupera il 15% degli HP, abbattendo un nemico recupera 8 MP |
| **Eredità dei Custodi** | DEF +3, RES +3 | subisce status il 30% in meno | dimezza i danni di luce, dimezza i danni d'ombra, danni di luce +20% |
| **Officina Ambulante** | HP +12 | ignora il 20% della difesa | danni di fuoco +25%, 15% di colpire due volte |
| **Stirpe del Drago** | ATK +3 | dimezza i danni di fuoco, danni di fuoco +15% | MOV +1, salto +1, danni fisici +12% |

### Maledizioni

| Maledizione | Difetto |
|---|---|
| **Brama di sangue** | danni fisici +15%, danni magici +15%, perde il 4% degli HP a fine turno |
| **Fragilità di vetro** | critico +10%, danni dei critici +50%, danni fisici subiti +12% |
| **Avidità** | fortuna +40%, cure -30% |
| **Peso della colpa** | DEF +4, HP +15, VEL -1 |
| **Mente sorda** | danni magici subiti -15%, -3 MP a ogni turno |
| **Furore cieco** | inizia con Furia (4 turni), subisce status il 25% in più |
| **Specchio incrinato** | restituisce il 20% dei danni a chi colpisce da vicino, danni magici subiti +12% |
| **Fame del vuoto** | MP -15, danni d'ombra +30%, assorbe l'8% dei danni inflitti |
| **Ansia del domani** | HP -12, iniziativa di partenza +35 |
| **Ospite indesiderato** | 20% di colpire due volte, inizia con Marchio (2 turni) |

### Gemme

Effetti della purezza più alta, su un'arma e su una protezione.

| Gemma | Arma | Protezione |
|---|---|---|
| **Rubino** | danni di fuoco +20% | HP +25 |
| **Zaffiro** | danni di ghiaccio +20% | MP +15 |
| **Topazio** | danni di fulmine +20% | iniziativa di partenza +20 |
| **Smeraldo** | 25% di Veleno al colpo (3 turni) | RES +5 |
| **Ametista** | assorbe il 10% dei danni inflitti | DEF +5 |
| **Diamante** | danni di luce +20% | subisce status il 20% in meno |
| **Onice** | critico +10% | restituisce il 15% dei danni a chi colpisce da vicino |
| **Opale** | danni magici +10% | +3 MP a ogni turno |
| **Ambra** | ignora il 20% della difesa | rigenera il 3% degli HP a fine turno |
| **Occhio di tigre** | danni fisici +10% | schivata +6 |

### Parole runiche

Le gemme vanno montate in quest'ordine, di qualsiasi purezza.

| Parola | Su | Gemme | Potere |
|---|---|---|---|
| **Alba** | arma | Diamante → Rubino | danni di luce +20%, danni di fuoco +20% |
| **Carestia** | arma | Ametista → Onice | assorbe il 10% dei danni inflitti, critico +8% |
| **Uragano** | arma | Topazio → Opale → Topazio | danni di fulmine +25%, danni di vento +25%, 15% di colpire due volte |
| **Silenzio** | arma | Zaffiro → Zaffiro | 20% di Silenzio al colpo (2 turni), danni di ghiaccio +10% |
| **Ghigliottina** | arma | Onice → Occhio di tigre → Onice | critico +15%, danni dei critici +40% |
| **Eclissi** | arma | Smeraldo → Onice → Opale | danni d'ombra +30%, 25% di Maleficio al colpo (3 turni) |
| **Sperone** | arma | Ambra → Occhio di tigre | ignora il 25% della difesa |
| **Abisso** | arma | Zaffiro → Opale → Zaffiro | danni d'acqua +30%, 40% di Bagnato al colpo (3 turni) |
| **Bastione** | protezione | Ametista → Rubino | danni fisici subiti -10% |
| **Marea** | protezione | Zaffiro → Opale | dimezza i danni d'acqua, +3 MP a ogni turno |
| **Radice** | protezione | Ambra → Smeraldo | rigenera il 4% degli HP a fine turno, dimezza i danni di terra |
| **Specchio** | protezione | Diamante → Onice → Diamante | danni magici subiti -15%, restituisce il 15% dei danni a chi colpisce da vicino |
| **Fuga** | protezione | Topazio → Occhio di tigre | inizia con Rapidità (1 turno), iniziativa di partenza +15 |
| **Fenice** | protezione | Rubino → Ambra → Rubino | una volta per battaglia resiste a un colpo mortale |
| **Destino** | protezione | Diamante → Opale → Occhio di tigre | fortuna +25%, subisce status il 20% in meno |
| **Quiete** | protezione | Smeraldo → Smeraldo | cure +12%, immune a Silenzio |

## Consumabili

| Consumabile | Rarità | Descrizione |
|---|---|---|
| **Pozione** | comune | Cura gli HP di sé o di un alleato vicino. |
| **Etere** | non comune | Ripristina gli MP di sé o di un alleato vicino. |
| **Rimedio** | comune | Toglie gli status negativi. |
| **Essenza vitale** | raro | Rianima un alleato sconfitto accanto, se la sua casella è libera. |
| **Elisir** | epico | Riporta gli HP al massimo. |
| **Bomba di brace** | non comune | Si lancia: fuoco su un'area. |
| **Fiala di gelo** | non comune | Si lancia: ghiaccio e Lentezza. |
| **Fiala tossica** | non comune | Si lancia: Veleno su un'area. |
| **Polvere del sonno** | raro | Si lancia: Sonno su un'area. |
| **Fiala di piombo** | non comune | Si lancia: Zavorra su un'area (−2 movimento, −1 salto). |
| **Piuma del vento** | raro | Volo a sé o a un alleato vicino: ignora dislivelli e terreno. |
| **Pergamena di Fiamma** | non comune | Lancia Fiamma una volta, da qualsiasi classe e senza MP. |
| **Pergamena di Gelo** | non comune | Lancia Gelo una volta, da qualsiasi classe e senza MP. |
| **Pergamena di Folgore** | raro | Lancia Folgore una volta, da qualsiasi classe e senza MP. |
| **Pergamena di Vampa** | epico | Lancia Vampa una volta, da qualsiasi classe e senza MP. |
| **Pergamena di Luce** | non comune | Lancia Luce una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Giudizio** | epico | Lancia Giudizio una volta, da qualsiasi classe e senza MP. |
| **Pergamena delle Catene** | raro | Lancia Catene una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Torpore** | raro | Lancia Torpore una volta, da qualsiasi classe e senza MP. |
| **Pergamena di Cura** | comune | Lancia Cura una volta, da qualsiasi classe e senza MP. |
| **Pergamena di Cura maggiore** | raro | Lancia Cura maggiore una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Santuario** | raro | Lancia Santuario una volta, da qualsiasi classe e senza MP. |
| **Pergamena dell'Egida** | non comune | Lancia Egida una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Germoglio** | non comune | Lancia Germoglio una volta, da qualsiasi classe e senza MP. |
| **Pergamena di Purificazione** | non comune | Lancia Purificazione una volta, da qualsiasi classe e senza MP. |
| **Pergamena dello Slancio** | raro | Lancia Slancio una volta, da qualsiasi classe e senza MP. |
| **Pergamena della Bufera** | epico | Lancia Bufera una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Temporale** | raro | Lancia Temporale una volta, da qualsiasi classe e senza MP. |
| **Pergamena della Meteora** | epico | Lancia Meteora una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Silenzio arcano** | raro | Lancia Silenzio arcano una volta, da qualsiasi classe e senza MP. |
| **Pergamena della Preghiera** | raro | Lancia Preghiera una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Raggio sacro** | non comune | Lancia Raggio sacro una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Ritorno** | epico | Lancia Ritorno una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Voto** | non comune | Lancia Voto una volta, da qualsiasi classe e senza MP. |
| **Otre d'acqua** | comune | Si lancia: bagna un'area. Il fulmine e il ghiaccio fanno il resto. |
| **Sfera folgorante** | non comune | Si lancia: fulmine su un'area. |
| **Fiala d'ombra** | raro | Si lancia: ombra e Maleficio (cure dimezzate). |
| **Fiasca di fumo** | non comune | Si lancia: bruma che nasconde e Cecità. |
| **Acqua benedetta** | raro | Cura e purifica un'area, e lascia terreno sacro. |
| **Siero di furia** | non comune | Furia: più danni dati e un po' di più subiti. |
| **Sabbia delle ore** | epico | Un alleato vicino agisce molto prima. |
| **Semi di rovo** | comune | Si lancia: rovi che pungono chi li attraversa. |
| **Pergamena del Torrente** | non comune | Lancia Torrente una volta, da qualsiasi classe e senza MP. |
| **Pergamena della Pioggia** | comune | Lancia Pioggia una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Ciclone** | epico | Lancia Ciclone una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Fulmine globulare** | raro | Lancia Fulmine globulare una volta, da qualsiasi classe e senza MP. |
| **Pergamena della Stella cadente** | raro | Lancia Stella cadente una volta, da qualsiasi classe e senza MP. |
| **Pergamena della Consacrazione** | raro | Lancia Consacrazione una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Velo** | non comune | Lancia Velo del fato una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Bagliore** | non comune | Lancia Bagliore una volta, da qualsiasi classe e senza MP. |
| **Pergamena della Malia** | non comune | Lancia Maledizione una volta, da qualsiasi classe e senza MP. |
| **Pergamena della Condanna** | epico | Lancia Sentenza una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Miasma** | raro | Lancia Miasma una volta, da qualsiasi classe e senza MP. |
| **Pergamena delle Ore rubate** | raro | Lancia Furto di tempo una volta, da qualsiasi classe e senza MP. |
| **Pergamena della Frana** | non comune | Lancia Frana una volta, da qualsiasi classe e senza MP. |
| **Pergamena del Terremoto** | epico | Lancia Terremoto una volta, da qualsiasi classe e senza MP. |
| **Pergamena dei Rovi** | comune | Lancia Muro di rovi una volta, da qualsiasi classe e senza MP. |
| **Pergamena dello Spirito dell'abisso** | epico | Lancia Spirito dell'abisso una volta, da qualsiasi classe e senza MP. |

## Bottega

### Mestieri

| Mestiere | Salendo di livello |
|---|---|
| **Fabbro** | tempra più sicura, fatture migliori, progetti di rarità più alta |
| **Incantatore** | affissi di grado più alto, corruzioni meno rischiose |
| **Alchimista** | qualità più alte e, a volte, una dose in più |
| **Gioielliere** | gemme estratte intatte e fusioni fortunate |

### Lavorazioni al banco

| Lavorazione | Mestiere | Effetto |
|---|---|---|
| **Raffina** | fabbro | materiale migliore: tutte le statistiche crescono |
| **Incanta** | incantatore | rarità superiore e un affisso in più |
| **Tempra** | fabbro | +5% delle statistiche di base; dal +5 può scendere |
| **Tempra con brace** | fabbro | come la tempra, ma un fallimento non fa danni |
| **Riforgia** | incantatore | sostituisce l'affisso con un altro a caso |
| **Affina** | incantatore | alza di uno il grado dell'affisso |
| **Fora** | gioielliere | aggiunge un incavo per una gemma |
| **Incastona** | gioielliere | monta la gemma nel primo incavo vuoto |
| **Estrai gemma** | gioielliere | toglie l'ultima gemma montata |
| **Lucida** | fabbro | fattura migliore |
| **Purifica** | incantatore | scioglie la maledizione |
| **Corrompi** | incantatore | affissi più forti in cambio di una maledizione |
| **Blasona** | incantatore | l'oggetto entra a far parte di un completo |
| **Risveglia** | incantatore | da leggendario a mitico |

### Materiali

rottami di metallo, legno lavorato, ritagli di stoffa, strisce di cuoio, schegge di gemma, fogli di pergamena, polvere arcana, erbe officinali, essenza di fuoco, essenza di ghiaccio, essenza di fulmine, essenza di luce, essenza d'acqua, essenza di terra, essenza di vento, essenza d'ombra, brace eterna, lacrima lunare, cuore di drago, polvere di stella, frammento leggendario, frammento mitico.

### Ricette di alchimia

| Prodotto | Materiali (qualità I) | Monete |
|---|---|---|
| Pozione I | erbe officinali ×2 | 10 |
| Etere I | erbe officinali ×2, polvere arcana ×1 | 20 |
| Rimedio I | erbe officinali ×3 | 15 |
| Essenza vitale I | erbe officinali ×3, polvere arcana ×3, schegge di gemma ×1 | 80 |
| Elisir I | erbe officinali ×5, polvere arcana ×5, schegge di gemma ×2 | 150 |
| Bomba di brace I | rottami di metallo ×2, polvere arcana ×1 | 25 |
| Fiala di gelo I | erbe officinali ×1, schegge di gemma ×1, polvere arcana ×1 | 25 |
| Fiala tossica I | erbe officinali ×3, strisce di cuoio ×1 | 20 |
| Polvere del sonno I | erbe officinali ×2, ritagli di stoffa ×2, polvere arcana ×1 | 40 |
| Otre d'acqua I | strisce di cuoio ×2 | 10 |
| Sfera folgorante I | rottami di metallo ×2, essenza di fulmine ×1 | 35 |
| Fiala d'ombra I | erbe officinali ×2, essenza d'ombra ×1 | 45 |
| Fiasca di fumo I | ritagli di stoffa ×2, erbe officinali ×1 | 25 |
| Acqua benedetta I | erbe officinali ×2, essenza di luce ×1 | 45 |
| Siero di furia I | erbe officinali ×3, polvere arcana ×1 | 30 |
| Sabbia delle ore I | schegge di gemma ×3, polvere arcana ×4, essenza di vento ×1 | 120 |
| Semi di rovo I | erbe officinali ×2, legno lavorato ×2 | 15 |
| Pergamena di Fiamma I | fogli di pergamena ×2, polvere arcana ×1 | 30 |
| Pergamena di Gelo I | fogli di pergamena ×2, polvere arcana ×1 | 30 |
| Pergamena di Cura I | fogli di pergamena ×2, erbe officinali ×1 | 25 |
| Pergamena di Folgore I | fogli di pergamena ×3, polvere arcana ×2 | 60 |
| Pergamena dell'Egida I | fogli di pergamena ×2, rottami di metallo ×1, polvere arcana ×1 | 35 |
| Pergamena del Ritorno I | fogli di pergamena ×4, polvere arcana ×4, erbe officinali ×3 | 160 |
| Pergamena della Meteora I | fogli di pergamena ×5, polvere arcana ×6, schegge di gemma ×2 | 220 |
| Pergamena del Torrente I | fogli di pergamena ×2, essenza d'acqua ×1 | 40 |
| Pergamena della Pioggia I | fogli di pergamena ×2, erbe officinali ×1 | 20 |
| Pergamena del Ciclone I | fogli di pergamena ×4, essenza di vento ×3 | 150 |
| Pergamena del Fulmine globulare I | fogli di pergamena ×3, essenza di fulmine ×2 | 90 |
| Pergamena della Stella cadente I | fogli di pergamena ×3, essenza di luce ×2 | 100 |
| Pergamena della Consacrazione I | fogli di pergamena ×3, essenza di luce ×1, erbe officinali ×2 | 90 |
| Pergamena della Condanna I | fogli di pergamena ×4, essenza d'ombra ×3 | 170 |
| Pergamena del Miasma I | fogli di pergamena ×3, essenza d'ombra ×1, erbe officinali ×3 | 80 |
| Pergamena della Frana I | fogli di pergamena ×2, essenza di terra ×1 | 40 |
| Pergamena del Terremoto I | fogli di pergamena ×4, essenza di terra ×3 | 150 |

