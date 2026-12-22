//! Caratteri e personaggi generati.
//!
//! Il **carattere** (`Temper`) dice come ragiona un'unità mossa dall'IA: i suoi
//! pesi (`Mind`) entrano nella valutazione delle mosse. Il **personaggio** è
//! nome, soprannome, origine e modo di parlare, ricavati da un seme.
//! I soprannomi e le frasi non dichiarano il genere di chi parla.

use crate::class::Class;
use crate::people::People;
use crate::rng::Rng;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Temper {
    /// Va addosso al nemico più vicino e non si ritira mai.
    Furious,
    /// Pesa ogni rischio, combatte da posizioni sicure.
    Careful,
    /// Resta vicino ai compagni feriti e li copre.
    Protector,
    /// Sceglie la preda più debole e la finisce.
    Hunter,
    /// Cerca fianchi, spalle, alture e trappole.
    Cunning,
    /// Il bottino prima di tutto.
    Greedy,
    /// Non viola mai uno statuto, neppure per vincere.
    Lawful,
    /// Scappa appena è ferito e colpisce chi non può rispondere.
    Craven,
    /// Concentra il fuoco sul bersaglio scelto dalla squadra.
    Commander,
    /// Ricorda chi l'ha colpito.
    Vengeful,
    /// Gode a logorare: status, veleni, maledizioni.
    Cruel,
    /// Affronta il più forte, a viso aperto.
    Honorable,
}

/// Pesi delle decisioni (100 = normale).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mind {
    /// Valore dei danni inflitti.
    pub aggression: i32,
    /// Premio per chi abbatte un nemico.
    pub kill: i32,
    /// Peso dei danni che rischia di subire dove si ferma.
    pub caution: i32,
    /// Premio per i bersagli già feriti.
    pub focus: i32,
    /// Valore di cure e aiuti.
    pub support: i32,
    /// Valore degli status negativi e dei campi.
    pub control: i32,
    pub greed: i32,
    /// Premio per fianchi, spalle e altezza.
    pub flank: i32,
    pub vengeance: i32,
    /// Premio per affrontare il più forte.
    pub duel: i32,
    /// Sotto questa % di HP pensa a ritirarsi.
    pub retreat: i32,
    /// Violerebbe uno statuto per un gran colpo?
    pub lawful: bool,
}

const M: Mind = Mind {
    aggression: 100,
    kill: 100,
    caution: 60,
    focus: 40,
    support: 100,
    control: 100,
    greed: 100,
    flank: 60,
    vengeance: 0,
    duel: 0,
    retreat: 25,
    lawful: true,
};

impl Temper {
    pub const ALL: [Temper; 12] = [
        Temper::Furious,
        Temper::Careful,
        Temper::Protector,
        Temper::Hunter,
        Temper::Cunning,
        Temper::Greedy,
        Temper::Lawful,
        Temper::Craven,
        Temper::Commander,
        Temper::Vengeful,
        Temper::Cruel,
        Temper::Honorable,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Temper::Furious => "furious",
            Temper::Careful => "careful",
            Temper::Protector => "protector",
            Temper::Hunter => "hunter",
            Temper::Cunning => "cunning",
            Temper::Greedy => "greedy",
            Temper::Lawful => "lawful",
            Temper::Craven => "craven",
            Temper::Commander => "commander",
            Temper::Vengeful => "vengeful",
            Temper::Cruel => "cruel",
            Temper::Honorable => "honorable",
        }
    }

    pub fn from_key(k: &str) -> Option<Temper> {
        Self::ALL.into_iter().find(|t| t.key() == k)
    }

    /// Nome del carattere (sostantivo, senza genere di chi lo porta).
    pub fn name(self) -> &'static str {
        match self {
            Temper::Furious => "Furia",
            Temper::Careful => "Prudenza",
            Temper::Protector => "Protezione",
            Temper::Hunter => "Istinto di caccia",
            Temper::Cunning => "Astuzia",
            Temper::Greedy => "Avidità",
            Temper::Lawful => "Rigore",
            Temper::Craven => "Paura",
            Temper::Commander => "Comando",
            Temper::Vengeful => "Vendetta",
            Temper::Cruel => "Crudeltà",
            Temper::Honorable => "Onore",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Temper::Furious => "va addosso al nemico più vicino e non si ritira",
            Temper::Careful => "evita i rischi e combatte da posizioni sicure",
            Temper::Protector => "resta accanto ai compagni feriti",
            Temper::Hunter => "insegue la preda più debole",
            Temper::Cunning => "cerca fianchi, alture e trappole",
            Temper::Greedy => "il bottino prima di tutto",
            Temper::Lawful => "non viola mai uno statuto",
            Temper::Craven => "scappa appena una ferita si fa seria",
            Temper::Commander => "concentra i colpi di tutta la squadra",
            Temper::Vengeful => "ricorda chi ha colpito, e ricambia",
            Temper::Cruel => "logora con veleni e maledizioni",
            Temper::Honorable => "sfida il più forte a viso aperto",
        }
    }

    pub fn mind(self) -> Mind {
        match self {
            Temper::Furious => Mind {
                aggression: 135,
                kill: 110,
                caution: 0,
                retreat: 0,
                support: 60,
                greed: 40,
                lawful: false,
                ..M
            },
            Temper::Careful => Mind {
                aggression: 90,
                caution: 130,
                retreat: 40,
                flank: 70,
                ..M
            },
            Temper::Protector => Mind {
                aggression: 85,
                support: 165,
                caution: 40,
                retreat: 10,
                ..M
            },
            Temper::Hunter => Mind {
                kill: 170,
                focus: 110,
                caution: 45,
                ..M
            },
            Temper::Cunning => Mind {
                control: 130,
                flank: 160,
                caution: 80,
                ..M
            },
            Temper::Greedy => Mind {
                greed: 320,
                caution: 70,
                support: 80,
                ..M
            },
            Temper::Lawful => Mind {
                support: 115,
                caution: 60,
                ..M
            },
            Temper::Craven => Mind {
                caution: 170,
                retreat: 60,
                kill: 120,
                aggression: 85,
                focus: 80,
                ..M
            },
            Temper::Commander => Mind {
                focus: 170,
                kill: 125,
                support: 115,
                ..M
            },
            Temper::Vengeful => Mind {
                vengeance: 160,
                caution: 30,
                retreat: 10,
                lawful: false,
                ..M
            },
            Temper::Cruel => Mind {
                control: 190,
                kill: 80,
                focus: 20,
                ..M
            },
            Temper::Honorable => Mind {
                duel: 70,
                flank: 25,
                focus: 25,
                caution: 40,
                retreat: 0,
                kill: 120,
                ..M
            },
        }
    }

    /// Carattere più naturale per una classe (unità dei giocatori mosse dall'IA).
    pub fn of_class(class: Class) -> Temper {
        match class {
            Class::Vanguard | Class::Dragoon => Temper::Commander,
            Class::Berserker => Temper::Furious,
            Class::Scout | Class::Shadowblade | Class::Engineer => Temper::Hunter,
            Class::Bladedancer | Class::Geomancer | Class::Chronomancer => Temper::Cunning,
            Class::Mender | Class::Bard | Class::Warden | Class::Oracle => Temper::Protector,
            Class::Necromancer => Temper::Cruel,
            Class::Ascetic | Class::Runeblade => Temper::Honorable,
            _ => Temper::Careful,
        }
    }

    /// Estrae un carattere, con una piega data da popolo e classe.
    pub fn roll(rng: &mut Rng, people: People, class: Class) -> Temper {
        let roll = rng.below(100);
        if roll < 30 {
            return Temper::of_class(class);
        }
        if roll < 50 {
            return match people {
                People::Human => Temper::Commander,
                People::Sylvan => Temper::Cunning,
                People::Stonekin => Temper::Protector,
                People::Winged => Temper::Honorable,
                People::Undine => Temper::Careful,
            };
        }
        Self::ALL[rng.below(12) as usize]
    }
}

/// Quando un personaggio parla.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Moment {
    Start,
    Kill,
    Hurt,
    AllyDown,
    Big,
    Win,
    Return,
}

impl Moment {
    pub fn from_key(k: &str) -> Option<Moment> {
        Some(match k {
            "start" => Moment::Start,
            "kill" => Moment::Kill,
            "hurt" => Moment::Hurt,
            "ally_down" => Moment::AllyDown,
            "big" => Moment::Big,
            "win" => Moment::Win,
            "return" => Moment::Return,
            _ => return None,
        })
    }
}

/// Battuta di un carattere in un momento; `pick` sceglie fra le varianti.
pub fn bark(t: Temper, m: Moment, pick: u32) -> &'static str {
    use Moment::*;
    let lines: &[&'static str] = match (t, m) {
        (Temper::Furious, Start) => &[
            "Basta parole!",
            "Venite avanti, tutti insieme!",
            "Ho aspettato anche troppo.",
        ],
        (Temper::Furious, Kill) => &["Il prossimo!", "Troppo facile!", "Chi altro?"],
        (Temper::Furious, Hurt) => &["Ancora! Più forte!", "Questo mi ha solo fatto arrabbiare."],
        (Temper::Furious, AllyDown) => &["Ve la farò pagare!", "NO!"],
        (Temper::Furious, Big) => &["Sentito questo?", "Crolla!"],
        (Temper::Furious, Win) => &["Già finito?", "Ne voglio ancora."],
        (Temper::Furious, Return) => &[
            "Ancora tu! Stavolta non scappi.",
            "Sogno questo momento da giorni.",
        ],
        (Temper::Careful, Start) => &[
            "Con calma. Guardiamo il terreno.",
            "Nessun passo falso.",
            "Prima si pensa, poi si colpisce.",
        ],
        (Temper::Careful, Kill) => &["Una minaccia in meno.", "Calcolato."],
        (Temper::Careful, Hurt) => &["Troppo esposta, questa posizione.", "Devo arretrare."],
        (Temper::Careful, AllyDown) => &["Lo avevo detto di aspettare.", "Serrate i ranghi."],
        (Temper::Careful, Big) => &["Il momento giusto è tutto.", "Come previsto."],
        (Temper::Careful, Win) => &["Bene. Contiamo i danni.", "Il piano ha retto."],
        (Temper::Careful, Return) => &[
            "Ho studiato ogni tua mossa.",
            "Questa volta conosco i tuoi trucchi.",
        ],
        (Temper::Protector, Start) => &[
            "State dietro di me.",
            "Oggi torniamo tutti a casa.",
            "Io copro, voi colpite.",
        ],
        (Temper::Protector, Kill) => &[
            "Non toccherà più nessuno.",
            "Mi dispiace. Non avevo scelta.",
        ],
        (Temper::Protector, Hurt) => &["Reggo ancora. Pensate agli altri.", "È solo un graffio."],
        (Temper::Protector, AllyDown) => &["Resisti, arrivo!", "Non doveva succedere..."],
        (Temper::Protector, Big) => &["Lontano da loro!", "Questo è il confine."],
        (Temper::Protector, Win) => &["Ci siamo tutti?", "Respirate. È finita."],
        (Temper::Protector, Return) => &[
            "Hai fatto del male ai miei. Non di nuovo.",
            "Stavolta sono qui io.",
        ],
        (Temper::Hunter, Start) => &[
            "Sento odore di preda.",
            "Chi zoppica per primo?",
            "Ho già scelto.",
        ],
        (Temper::Hunter, Kill) => &["Presa.", "La caccia è finita per te."],
        (Temper::Hunter, Hurt) => &["La preda morde.", "Buono. Così è più interessante."],
        (Temper::Hunter, AllyDown) => &[
            "Uno in meno con cui dividere.",
            "Ho visto da dove veniva il colpo.",
        ],
        (Temper::Hunter, Big) => &["Dritto al cuore.", "Non muoverti..."],
        (Temper::Hunter, Win) => &["Bella battuta di caccia.", "Un'altra tacca."],
        (Temper::Hunter, Return) => &[
            "La preda che mi è scappata!",
            "Ho seguito le tue tracce fin qui.",
        ],
        (Temper::Cunning, Start) => &[
            "Sorridete, vi stanno guardando.",
            "Lasciate che vengano loro.",
            "Ho un'idea. Pessima per voi.",
        ],
        (Temper::Cunning, Kill) => &["Guardarsi le spalle, mai?", "Scacco."],
        (Temper::Cunning, Hurt) => &["Faceva parte del piano. Quasi.", "Ahi. Annotato."],
        (Temper::Cunning, AllyDown) => &["Un pezzo sacrificato.", "Cambio di programma!"],
        (Temper::Cunning, Big) => &["Sorpresa.", "Era una trappola, sì."],
        (Temper::Cunning, Win) => &["E voi che credevate di vincere.", "Un piacere fare affari."],
        (Temper::Cunning, Return) => &[
            "Rieccoci. Ti sono mancate le mie sorprese?",
            "Ho portato un trucco nuovo.",
        ],
        (Temper::Greedy, Start) => &[
            "Belle armi. Diventeranno mie.",
            "Quanto vale quella corazza?",
            "Si divide in parti uguali. Più o meno.",
        ],
        (Temper::Greedy, Kill) => &["Vediamo le tasche.", "Un affare!"],
        (Temper::Greedy, Hurt) => &["Questo te lo metto in conto!", "Non mi pagano abbastanza."],
        (Temper::Greedy, AllyDown) => {
            &["La sua parte la tengo io.", "Peccato. Mi doveva dei soldi."]
        }
        (Temper::Greedy, Big) => &["Pagamento anticipato.", "Con gli interessi!"],
        (Temper::Greedy, Win) => &["Raccogliete tutto. Anche i bottoni.", "Ottimo rendimento."],
        (Temper::Greedy, Return) => &[
            "Il mio cliente preferito!",
            "Hai ancora qualcosa che mi interessa.",
        ],
        (Temper::Lawful, Start) => &[
            "Gli statuti valgono per tutti.",
            "Combattiamo secondo le regole.",
            "Che il giudice osservi.",
        ],
        (Temper::Lawful, Kill) => &["Sentenza eseguita.", "Così è scritto."],
        (Temper::Lawful, Hurt) => &[
            "Un colpo regolare. Lo riconosco.",
            "La legge non cade con me.",
        ],
        (Temper::Lawful, AllyDown) => &["Sarà messo a verbale.", "Il suo dovere è compiuto."],
        (Temper::Lawful, Big) => &["In nome del Patto!", "Capitolo e verso."],
        (Temper::Lawful, Win) => &["Il verdetto è chiaro.", "Giustizia è fatta."],
        (Temper::Lawful, Return) => &["Recidività accertata.", "Il tuo fascicolo è ancora aperto."],
        (Temper::Craven, Start) => &[
            "Non possiamo parlarne?",
            "Io starei qui dietro, se va bene.",
            "Sono in tanti... vero che sono in tanti?",
        ],
        (Temper::Craven, Kill) => &["L'ho... l'ho fatto davvero?", "Scusa! Scusa!"],
        (Temper::Craven, Hurt) => &["Basta! Mi arrendo! Quasi!", "Non al viso!"],
        (Temper::Craven, AllyDown) => &["Lo sapevo, moriremo tutti!", "Io me ne vado."],
        (Temper::Craven, Big) => &["Aaah! ...Ha funzionato?", "Occhi chiusi e via!"],
        (Temper::Craven, Win) => &["Siamo vivi? Siamo vivi!", "Non rifacciamolo mai più."],
        (Temper::Craven, Return) => &[
            "Ancora tu?! No, no, no.",
            "Speravo che non ti ricordassi di me.",
        ],
        (Temper::Commander, Start) => &[
            "In formazione!",
            "Un bersaglio alla volta.",
            "Al mio segnale.",
        ],
        (Temper::Commander, Kill) => &[
            "Bersaglio abbattuto. Avanti il prossimo.",
            "Ottimo lavoro, squadra.",
        ],
        (Temper::Commander, Hurt) => &["Tenete la linea!", "Il comando resta a me."],
        (Temper::Commander, AllyDown) => &[
            "Coprite quel varco!",
            "Lo ricorderemo dopo. Ora combattete.",
        ],
        (Temper::Commander, Big) => &["Ora! Tutti insieme!", "Sfondate!"],
        (Temper::Commander, Win) => &["Campo nostro.", "Riposo. Ve lo siete meritato."],
        (Temper::Commander, Return) => &[
            "Squadra, è il nemico di cui vi parlavo.",
            "Ho riscritto la strategia pensando a te.",
        ],
        (Temper::Vengeful, Start) => &[
            "Ho una lista. Ci siete tutti.",
            "Non dimentico niente.",
            "Occhio per occhio.",
        ],
        (Temper::Vengeful, Kill) => &["Un nome in meno.", "Ricambiato."],
        (Temper::Vengeful, Hurt) => &["Me lo segno.", "Questo lo restituisco doppio."],
        (Temper::Vengeful, AllyDown) => &["Il suo nome sarà vendicato.", "So chi è stato."],
        (Temper::Vengeful, Big) => &["Ricordi? Io sì.", "Con gli arretrati!"],
        (Temper::Vengeful, Win) => &["I conti tornano.", "Ora posso dormire."],
        (Temper::Vengeful, Return) => &[
            "Finalmente. Ho contato ogni giorno.",
            "La cicatrice pulsa quando sei vicino.",
        ],
        (Temper::Cruel, Start) => &[
            "Non abbiate fretta di morire.",
            "Che bella giornata per soffrire.",
            "Chi vuole cominciare a urlare?",
        ],
        (Temper::Cruel, Kill) => &["Già rotto?", "Peccato, mi divertivo."],
        (Temper::Cruel, Hurt) => &["Mmh. Quasi piacevole.", "Bel colpo. Peggio per te."],
        (Temper::Cruel, AllyDown) => &["Era noioso.", "Più spazio per me."],
        (Temper::Cruel, Big) => &["Senti come brucia?", "Lentamente..."],
        (Temper::Cruel, Win) => &["Ancora un poco?", "Portatemi i prigionieri."],
        (Temper::Cruel, Return) => &["Il mio giocattolo preferito.", "Hai ancora gli incubi?"],
        (Temper::Honorable, Start) => &[
            "Presento le armi al più forte fra voi.",
            "Che sia uno scontro leale.",
            "Il mio nome lo ricorderete.",
        ],
        (Temper::Honorable, Kill) => &["Hai combattuto bene.", "Riposa con onore."],
        (Temper::Honorable, Hurt) => &["Un colpo degno!", "Finalmente qualcuno alla mia altezza."],
        (Temper::Honorable, AllyDown) => &["Ha finito in piedi.", "Porterò io la sua insegna."],
        (Temper::Honorable, Big) => &["A viso aperto!", "Difenditi!"],
        (Temper::Honorable, Win) => &["Onore ai vinti.", "Aiutateli a rialzarsi."],
        (Temper::Honorable, Return) => &[
            "Speravo in una rivincita.",
            "Ci incontriamo di nuovo. È un privilegio.",
        ],
    };
    lines[pick as usize % lines.len()]
}

/// Un personaggio generato.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Persona {
    /// Nome e, qualche volta, soprannome.
    pub name: String,
    pub people: People,
    pub temper: Temper,
    /// Una riga di storia.
    pub story: String,
}

/// Nome secondo il popolo.
pub fn given_name(rng: &mut Rng, people: People) -> String {
    let (a, b, c): (&[&str], &[&str], &[&str]) = match people {
        People::Human => (
            &[
                "Al", "Ber", "Cor", "Dav", "El", "Fer", "Gal", "Is", "Lor", "Mar", "Ner", "Or",
                "Per", "Ros", "Ser", "Tav", "Ul", "Val",
            ],
            &["a", "i", "e", "o", "ia", "an", "en", "in"],
            &[
                "ro", "na", "do", "sse", "nte", "rio", "lda", "ck", "ne", "vis", "mo", "ra",
            ],
        ),
        People::Sylvan => (
            &[
                "Ae", "Li", "Sy", "Fae", "Ila", "Nym", "Oe", "Ry", "The", "Vae", "Wi", "Ely",
            ],
            &["l", "r", "th", "nd", "v", "s", "ll"],
            &[
                "ien", "ara", "wyn", "iel", "ora", "eth", "ian", "is", "una", "or",
            ],
        ),
        People::Stonekin => (
            &[
                "Bor", "Dur", "Gro", "Kar", "Mok", "Rag", "Tor", "Und", "Hrun", "Grim", "Bal",
                "Dok",
            ],
            &["", "ga", "do", "ka", "ru", "ba"],
            &["m", "rk", "nn", "g", "d", "rr", "st", "gar", "dun", "mak"],
        ),
        People::Winged => (
            &[
                "Ar", "Cae", "Ik", "Sor", "Zeph", "Kael", "Aqu", "Il", "Per", "Tal", "Hal", "Eri",
            ],
            &["i", "a", "o", "ae", "u"],
            &[
                "ris", "lon", "ne", "ros", "tis", "cyon", "lia", "x", "mene", "dor",
            ],
        ),
        People::Undine => (
            &[
                "Na", "Mae", "Lu", "Sho", "Ondi", "Pel", "Ri", "Cora", "Mur", "Ne", "Tha", "Wa",
            ],
            &["la", "ri", "ma", "li", "sha", "ne", "re"],
            &["", "h", "l", "n", "ssa", "mi", "ra", "lu", "id"],
        ),
    };
    let pick = |rng: &mut Rng, v: &[&'static str]| v[rng.below(v.len() as u32) as usize];
    let s = format!("{}{}{}", pick(rng, a), pick(rng, b), pick(rng, c));
    s
}

const EPITHETS: [&str; 40] = [
    "Mezzaluna",
    "Senzavolto",
    "di Cenere",
    "Tre Dita",
    "Voce Rotta",
    "Passo Lento",
    "Occhio d'Ambra",
    "Lingua d'Argento",
    "delle Spine",
    "Nove Vite",
    "Mano Fredda",
    "Pelledura",
    "della Palude",
    "Cuor di Ruggine",
    "Sette Cicatrici",
    "Senzaterra",
    "del Corvo",
    "Mal di Denti",
    "Piè Veloce",
    "Testa di Ferro",
    "Spaccalegna",
    "Ombra Lunga",
    "di Mezzanotte",
    "Mangiafuoco",
    "Dente d'Oro",
    "della Forca",
    "Barba di Sale",
    "Schiena Dritta",
    "Quattro Venti",
    "Risata Triste",
    "del Ponte Rotto",
    "Pane Secco",
    "Lama Corta",
    "delle Due Tombe",
    "Pozzo Nero",
    "Sangue Blu",
    "Senzascarpe",
    "Notte Bianca",
    "della Quercia Morta",
    "Bussa Due Volte",
];

const ORIGINS: [&str; 24] = [
    "Infanzia fra i mulini di Lunaverde",
    "Ultima voce di una compagnia sciolta a Nebbiaforte",
    "Viene dalle miniere sotto Bocca di Brace",
    "Studi nella Sala dei Custodi, poi la cacciata",
    "Prima culla: una carovana di Sabbiarossa",
    "Un fiume in piena, una cesta, nessun ricordo",
    "Scuola dei battitori dell'altopiano",
    "Fuga da un matrimonio combinato",
    "Tre assedi alle spalle",
    "Due volte in vendita, una in libertà",
    "Anni a copiare libri proibiti",
    "Era a Velmara, quella notte",
    "Un maestro cieco, sette anni di silenzio",
    "Nessun padre, nessuna madre, molta fierezza",
    "Partenza da casa per vendere capre",
    "Dieci anni nella lista dei morti",
    "Una grazia firmata dal giudice di Nebbiaforte",
    "Posta in gioco in una partita a dadi, e persa",
    "Ritorno da un viaggio senza bussola",
    "Gioventù a suonare ai funerali",
    "Un marchio per un furto mai commesso",
    "Arruolamento per errore",
    "Un anno intero sottoterra",
    "Iniziazione a un culto che non esiste più",
];
const MOTIVES: [&str; 24] = [
    "cerca chi bruciò la sua casa",
    "combatte per pagare un debito che cresce",
    "vuole una tomba con il proprio nome",
    "insegue una spada vista in sogno",
    "manda metà della paga a un orfanotrofio",
    "aspetta ancora un avversario degno",
    "ha promesso di non tornare a mani vuote",
    "sta scrivendo un libro sulle proprie sconfitte",
    "aspetta un segno dalle stelle",
    "colleziona i denti di chi osa ridere",
    "vuole comprare un'isola",
    "deve dimostrare qualcosa a sua madre",
    "scappa da una profezia",
    "ha scommesso di vedere la primavera",
    "protegge un segreto cucito nella giacca",
    "cerca il gemello perduto",
    "vuole riscrivere gli statuti",
    "non sa fare altro, e lo fa bene",
    "segue un corvo che gli altri non sentono",
    "vuole sentire il silenzio dopo la battaglia",
    "deve restituire un anello",
    "conta i passi fino a casa",
    "ha venduto la propria ombra e la rivuole",
    "crede di aver già vissuto una volta",
];
const QUIRKS: [&str; 20] = [
    "Porta sempre un guanto solo.",
    "Conta ad alta voce prima di colpire.",
    "Mangia sempre in piedi.",
    "Dà un nome a ogni arma.",
    "Dorme con gli stivali.",
    "Odia la pioggia.",
    "Colleziona bottoni nemici.",
    "Fischietta quando mente.",
    "Bara a carte, ma solo con gli amici.",
    "Saluta gli alberi.",
    "Tiene un topo in tasca.",
    "Non pronuncia mai il proprio nome.",
    "Ha paura delle galline.",
    "Ricorda ogni data.",
    "Scrive lettere che non spedisce.",
    "Lascia sempre una moneta sul campo.",
    "Prega in una lingua morta.",
    "Ride nei momenti sbagliati.",
    "Affila la lama anche quando è affilata.",
    "Chiede scusa prima e dopo.",
];

/// Personaggio per un'unità: stesso seme, stesso personaggio.
pub fn generate(rng: &mut Rng, class: Class) -> Persona {
    let people = People::ALL[rng.below(People::ALL.len() as u32) as usize];
    let mut name = given_name(rng, people);
    if rng.percent(55) {
        name = format!(
            "{name} {}",
            EPITHETS[rng.below(EPITHETS.len() as u32) as usize]
        );
    }
    Persona {
        temper: Temper::roll(rng, people, class),
        story: story(rng),
        name,
        people,
    }
}

/// Un soprannome.
pub fn epithet(rng: &mut Rng) -> &'static str {
    EPITHETS[rng.below(EPITHETS.len() as u32) as usize]
}

/// Una riga di storia, senza dichiarare il genere.
pub fn story(rng: &mut Rng) -> String {
    let p = |rng: &mut Rng, n: usize| rng.below(n as u32) as usize;
    format!(
        "{}, {}. {}",
        ORIGINS[p(rng, ORIGINS.len())],
        MOTIVES[p(rng, MOTIVES.len())],
        QUIRKS[p(rng, QUIRKS.len())]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personas_are_varied_and_stable() {
        let mut names = std::collections::HashSet::new();
        let mut stories = std::collections::HashSet::new();
        for i in 0..3000u64 {
            let c = Class::ALL[i as usize % 20];
            let p = generate(&mut Rng::new(i), c);
            assert_eq!(p, generate(&mut Rng::new(i), c));
            assert!(p.name.chars().count() <= 34, "{}", p.name);
            names.insert(p.name);
            stories.insert(p.story);
        }
        assert!(names.len() > 2500, "{}", names.len());
        assert!(stories.len() > 2500, "{}", stories.len());
    }

    #[test]
    fn every_temper_talks() {
        use Moment::*;
        for t in Temper::ALL {
            assert_eq!(Temper::from_key(t.key()), Some(t));
            for m in [Start, Kill, Hurt, AllyDown, Big, Win, Return] {
                assert_ne!(bark(t, m, 0), bark(t, m, 1));
            }
        }
    }
}
