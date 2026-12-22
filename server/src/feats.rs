//! Traguardi dell'espansione: maestria, reazioni e combinazioni, presagi,
//! collezioni, mercato e mercanti, nemesi, mestieri. Si aggiungono al catalogo
//! di `achievements.rs`.

use tactica_core::ability::Element;
use tactica_core::class::Class;
use tactica_core::combo::Combo;
use tactica_core::craft::Craft;
use tactica_core::field::FieldKind;
use tactica_core::gear::{BASES, LEGENDS};
use tactica_core::gem::{GemKind, RUNE_WORDS};
use tactica_core::job::Reflex;
use tactica_core::omen::Omen;
use tactica_core::sets::SETS;

use crate::achievements::Def;
use crate::achievements::Tier::{self, *};
use crate::merchants::MERCHANTS;

/// Categorie nuove, dopo quelle di sempre.
pub const CATEGORIES: [(&str, &str); 6] = [
    ("maestria", "Maestria"),
    ("reazioni", "Reazioni e combinazioni"),
    ("presagi", "Presagi"),
    ("collezioni", "Collezioni"),
    ("mercato", "Mercato e mercanti"),
    ("nemesi", "Nemesi"),
];

struct Book(Vec<Def>);

impl Book {
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        cat: &'static str,
        id: impl Into<String>,
        name: impl Into<String>,
        desc: impl Into<String>,
        tier: Tier,
        counter: impl Into<String>,
        target: i64,
    ) {
        self.0.push(Def {
            id: id.into(),
            name: name.into(),
            desc: desc.into(),
            category: cat,
            tier,
            secret: false,
            counter: counter.into(),
            target,
        });
    }

    /// Una scala di soglie sullo stesso contatore; `{}` nella descrizione è il numero.
    fn scale(&mut self, cat: &'static str, counter: &str, desc: &str, steps: &[(i64, Tier, &str)]) {
        for &(n, tier, name) in steps {
            let id = format!("{}_{n}", counter.replace(':', "_"));
            self.add(
                cat,
                id,
                name,
                desc.replace("{}", &dots(n)),
                tier,
                counter,
                n,
            );
        }
    }
}

/// 12000 → "12.000".
fn dots(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

pub fn build() -> Vec<Def> {
    let mut b = Book(Vec::new());

    // ------------------------------------------------------------ maestria
    b.scale(
        "maestria",
        "job_rank",
        "Porta un'unità al grado {} in una classe.",
        &[
            (2, Bronze, "Primi passi"),
            (4, Bronze, "Riflessi pronti"),
            (6, Silver, "Mano esperta"),
            (8, Gold, "Fuoriclasse"),
            (10, Platinum, "Gran maestria"),
        ],
    );
    b.scale(
        "maestria",
        "jobs_mastered",
        "Lascia l'eredità (grado 10) di {} classi diverse.",
        &[
            (3, Gold, "Tre vite"),
            (10, Platinum, "Dieci maschere"),
            (20, Platinum, "Tutte le strade"),
        ],
    );
    for c in Class::ALL {
        b.add(
            "maestria",
            format!("grado5_{}", c.key()),
            format!("{}: la via", c.name()),
            format!("Raggiungi il grado 5 come {}.", c.name()),
            Silver,
            format!("job_rank:{}", c.key()),
            5,
        );
        b.add(
            "maestria",
            format!("grado10_{}", c.key()),
            format!("{}: l'eredità", c.name()),
            format!("Raggiungi il grado 10 come {}.", c.name()),
            Gold,
            format!("job_rank:{}", c.key()),
            10,
        );
    }

    // ------------------------------------------------------------ reazioni e combinazioni
    b.scale(
        "reazioni",
        "combos",
        "Innesca {} reazioni elementali.",
        &[
            (1, Bronze, "Chimica applicata"),
            (25, Silver, "Due più due"),
            (150, Gold, "Reazione a catena"),
            (600, Platinum, "Laboratorio a cielo aperto"),
        ],
    );
    for c in Combo::ALL {
        b.add(
            "reazioni",
            format!("combo_{}", c.key()),
            c.name(),
            format!("Innesca {}: {}.", c.name(), c.describe()),
            Bronze,
            format!("combo:{}", c.key()),
            1,
        );
    }
    b.add(
        "reazioni",
        "combo_tutte",
        "Tavola degli elementi",
        "Innesca almeno una volta ogni reazione elementale.",
        Gold,
        "combo_kinds",
        Combo::ALL.len() as i64,
    );
    b.scale(
        "reazioni",
        "crits",
        "Metti a segno {} colpi critici.",
        &[
            (5, Bronze, "Punto debole"),
            (50, Silver, "Occhio clinico"),
            (300, Gold, "Sempre al cuore"),
        ],
    );
    b.scale(
        "reazioni",
        "reflexes",
        "Le reazioni delle tue unità scattano {} volte.",
        &[
            (5, Bronze, "Riflesso condizionato"),
            (75, Silver, "Mai senza risposta"),
            (400, Gold, "Prima ancora di pensare"),
        ],
    );
    b.add(
        "reazioni",
        "riflessi_dieci",
        "Repertorio completo",
        "Fai scattare 10 reazioni diverse.",
        Gold,
        "reflex_kinds",
        10,
    );
    for r in [
        Reflex::Counter,
        Reflex::DragonHeart,
        Reflex::Vanish,
        Reflex::TimeSlip,
        Reflex::Caltrops,
        Reflex::Foresight,
    ] {
        b.add(
            "reazioni",
            format!("riflesso_{}", r.key()),
            format!("{}!", r.name()),
            format!("Fai scattare «{}» 10 volte.", r.name()),
            Silver,
            format!("reflex:{}", r.key()),
            10,
        );
    }
    b.scale(
        "reazioni",
        "shoves",
        "Spingi o trascina {} avversari.",
        &[
            (5, Bronze, "Fatti più in là"),
            (60, Silver, "Permesso, scusate"),
        ],
    );
    b.scale(
        "reazioni",
        "cliff_falls",
        "Fai cadere o sbattere {} avversari con una spinta.",
        &[
            (1, Bronze, "Attenzione al gradino"),
            (25, Silver, "Legge di gravità"),
            (100, Gold, "Volo libero"),
        ],
    );
    b.scale(
        "reazioni",
        "endured",
        "Sopravvivi {} volte a un colpo mortale con 1 HP.",
        &[(1, Bronze, "Non oggi"), (15, Gold, "Appeso a un filo")],
    );
    b.scale(
        "reazioni",
        "fields_set",
        "Copri {} caselle di campi (fiamme, ghiaccio, rovi...).",
        &[
            (20, Bronze, "Giardinaggio ostile"),
            (300, Silver, "Architetto del campo"),
            (1500, Gold, "Il paesaggio lo decido io"),
        ],
    );
    b.scale(
        "reazioni",
        "field_damage",
        "Infliggi {} danni con i campi.",
        &[
            (300, Bronze, "Pavimento caldo"),
            (5000, Gold, "Terra bruciata"),
        ],
    );
    for f in FieldKind::ALL {
        b.add(
            "reazioni",
            format!("campo_{}", f.key()),
            format!("Terreno: {}", f.name()),
            format!("Crea 25 caselle di {}.", f.name().to_lowercase()),
            Bronze,
            format!("field:{}", f.key()),
            25,
        );
    }
    for e in Element::ALL {
        b.add(
            "reazioni",
            format!("elemento_{}", e.key()),
            format!("Voce del{}", with_article(e)),
            format!("Usa 100 abilità di {}.", e.name()),
            Silver,
            format!("element:{}", e.key()),
            100,
        );
    }

    // ------------------------------------------------------------ presagi
    for o in Omen::ALL {
        b.add(
            "presagi",
            format!("presagio_{}", o.key()),
            o.name(),
            format!("Vinci sotto il presagio «{}».", o.name()),
            Bronze,
            format!("omen_win:{}", o.key()),
            1,
        );
    }
    b.add(
        "presagi",
        "presagi_tutti",
        "Sotto ogni cielo",
        "Vinci almeno una volta con ogni presagio.",
        Gold,
        "omens_won",
        Omen::ALL.len() as i64,
    );
    b.scale(
        "presagi",
        "omen_wins",
        "Vinci {} battaglie con un presagio in corso.",
        &[
            (10, Bronze, "Il tempo che fa"),
            (75, Silver, "Meteorologia pratica"),
            (300, Gold, "Il cielo obbedisce"),
        ],
    );

    // ------------------------------------------------------------ collezioni
    b.scale(
        "collezioni",
        "bases_seen",
        "Possiedi, prima o poi, {} tipi diversi di equipaggiamento.",
        &[
            (10, Bronze, "Armadio in ordine"),
            (30, Silver, "Armeria personale"),
            (BASES.len() as i64, Platinum, "Un esemplare di tutto"),
        ],
    );
    b.scale(
        "collezioni",
        "legends_seen",
        "Possiedi, prima o poi, {} oggetti unici diversi.",
        &[
            (1, Silver, "Un nome proprio"),
            (5, Gold, "Sala dei trofei"),
            (15, Platinum, "Il museo invidia"),
            (LEGENDS.len() as i64, Platinum, "La collezione impossibile"),
        ],
    );
    b.scale(
        "collezioni",
        "loot:mythic",
        "Raccogli {} oggetti mitici in battaglia.",
        &[
            (1, Gold, "Da non credere"),
            (5, Platinum, "Mito fra i miti"),
        ],
    );
    b.scale(
        "collezioni",
        "gem_kinds",
        "Possiedi, prima o poi, {} tipi diversi di gemma.",
        &[
            (3, Bronze, "Luccichio"),
            (GemKind::ALL.len() as i64, Silver, "Arcobaleno di pietra"),
        ],
    );
    b.scale(
        "collezioni",
        "gem_purity",
        "Ottieni con la fusione una gemma di purezza {}.",
        &[(3, Bronze, "Acqua limpida"), (5, Gold, "Senza un'ombra")],
    );
    b.scale(
        "collezioni",
        "rune_words",
        "Componi {} parole di rune.",
        &[(1, Silver, "La prima parola"), (10, Gold, "Frase compiuta")],
    );
    b.add(
        "collezioni",
        "rune_tutte",
        "Il vocabolario",
        "Componi almeno 8 parole di rune diverse.",
        Platinum,
        "rune_kinds",
        8.min(RUNE_WORDS.len() as i64),
    );
    b.add(
        "collezioni",
        "completo_due",
        "Coordinato",
        "Indossa due pezzi dello stesso completo.",
        Bronze,
        "best_set",
        2,
    );
    b.add(
        "collezioni",
        "completo_quattro",
        "Dalla testa ai piedi",
        "Indossa un completo intero.",
        Gold,
        "best_set",
        4,
    );
    b.add(
        "collezioni",
        "completi_visti",
        "Guardaroba nobile",
        "Possiedi, prima o poi, pezzi di ogni completo.",
        Platinum,
        "sets_seen",
        SETS.len() as i64,
    );
    b.scale(
        "collezioni",
        "cursed_seen",
        "Raccogli {} oggetti maledetti.",
        &[
            (1, Bronze, "Non toccare"),
            (25, Silver, "Attrazione fatale"),
        ],
    );

    // ------------------------------------------------------------ mestieri (nella bottega)
    b.scale(
        "bottega",
        "craft_works",
        "Completa {} lavorazioni al banco.",
        &[
            (10, Bronze, "Trucioli"),
            (100, Silver, "Calli alle mani"),
            (500, Gold, "Il banco non dorme mai"),
        ],
    );
    b.scale(
        "bottega",
        "best_plus",
        "Tempra un oggetto fino a +{}.",
        &[
            (3, Bronze, "Ferro caldo"),
            (5, Silver, "Battuto a dovere"),
            (7, Gold, "Contro ogni prudenza"),
            (10, Platinum, "Oltre il limite del metallo"),
        ],
    );
    b.scale(
        "bottega",
        "craft_failures",
        "Fallisci {} lavorazioni.",
        &[(1, Bronze, "Capita"), (25, Silver, "Sbagliando si impara")],
    );
    for c in Craft::ALL {
        b.scale(
            "bottega",
            &format!("craft_level:{}", c.key()),
            &format!("Porta il mestiere di {} al livello {{}}.", c.name()),
            &[
                (5, Bronze, &format!("{}: apprendistato", c.name())),
                (12, Silver, &format!("{}: bottega propria", c.name())),
                (20, Platinum, &format!("{}: arte pura", c.name())),
            ],
        );
    }
    for (k, name, desc) in [
        (
            "forge",
            "Dal progetto all'opera",
            "Forgia {} oggetti da un progetto.",
        ),
        ("fuse", "Pressione e calore", "Fondi {} terne di gemme."),
        ("transmute", "Tre per uno", "Trasmuta {} terne di oggetti."),
        ("corrupt", "Patto oscuro", "Corrompi {} oggetti."),
        ("crest", "Araldica", "Imprimi {} blasoni."),
    ] {
        b.scale(
            "bottega",
            &format!("craft:{k}"),
            desc,
            &[(1, Bronze, name), (20, Gold, &format!("{name}, ancora"))],
        );
    }
    b.add(
        "bottega",
        "risveglio",
        "Risveglio",
        "Trasforma un leggendario in un mitico.",
        Platinum,
        "craft:awaken",
        1,
    );
    b.add(
        "bottega",
        "trasmuta_leggenda",
        "Oro dal piombo",
        "Ottieni un leggendario con la trasmutazione.",
        Gold,
        "transmuted_legend",
        1,
    );

    // ------------------------------------------------------------ mercato e mercanti
    b.scale(
        "mercato",
        "market_sold",
        "Concludi {} vendite al mercato.",
        &[
            (1, Bronze, "Bancarella"),
            (25, Silver, "Clientela fissa"),
            (200, Gold, "Casa commerciale"),
        ],
    );
    b.scale(
        "mercato",
        "market_earned",
        "Guadagna {} monete al mercato.",
        &[
            (1000, Bronze, "Primo incasso"),
            (20_000, Silver, "Fiuto per gli affari"),
            (200_000, Platinum, "La mano invisibile"),
        ],
    );
    b.scale(
        "mercato",
        "market_best_sale",
        "Vendi qualcosa per almeno {} monete in un colpo solo.",
        &[
            (1000, Silver, "Pezzo forte"),
            (10_000, Gold, "Asta memorabile"),
        ],
    );
    b.scale(
        "mercato",
        "market_bought",
        "Compra {} volte al mercato.",
        &[(1, Bronze, "Buona occasione"), (50, Silver, "Mano lesta")],
    );
    b.scale(
        "mercato",
        "auctions_won",
        "Vinci {} aste.",
        &[
            (1, Bronze, "E tre... aggiudicato!"),
            (20, Gold, "Paletta sempre alzata"),
        ],
    );
    b.scale(
        "mercato",
        "orders_filled",
        "Soddisfa {} richieste di altri giocatori.",
        &[
            (1, Bronze, "Consegna a domicilio"),
            (25, Silver, "Fornitore ufficiale"),
        ],
    );
    b.scale(
        "mercato",
        "merchant_deals",
        "Concludi {} affari con i mercanti.",
        &[
            (5, Bronze, "Due chiacchiere al banco"),
            (100, Silver, "Di casa in ogni bottega"),
        ],
    );
    b.scale(
        "mercato",
        "haggles_won",
        "Spunta un prezzo migliore {} volte.",
        &[
            (1, Bronze, "Troppo caro!"),
            (30, Silver, "Lingua sciolta"),
            (150, Gold, "Venderebbe sabbia nel deserto"),
        ],
    );
    b.scale(
        "mercato",
        "contracts",
        "Consegna {} commesse dei mercanti.",
        &[
            (1, Bronze, "Parola data"),
            (25, Silver, "Mai un ritardo"),
            (100, Gold, "Il corriere del regno"),
        ],
    );
    b.scale(
        "mercato",
        "merchant_trust",
        "Raggiungi il livello di fiducia {} con un mercante.",
        &[
            (2, Bronze, "Il solito, grazie"),
            (5, Gold, "Sotto il banco"),
        ],
    );
    for m in &MERCHANTS {
        b.add(
            "mercato",
            format!("amico_{}", m.key),
            format!("Fiducia di {}", m.name),
            format!("Raggiungi la massima fiducia con {}, {}.", m.name, m.title),
            Gold,
            format!("friend:{}", m.key),
            1,
        );
    }

    // ------------------------------------------------------------ nemesi
    b.scale(
        "nemesi",
        "nemeses_met",
        "Fatti {} nemesi.",
        &[(1, Bronze, "Conto in sospeso"), (10, Silver, "Lista nera")],
    );
    b.scale(
        "nemesi",
        "nemeses_beaten",
        "Sconfiggi {} nemesi.",
        &[
            (1, Silver, "Chi ride ultimo"),
            (10, Gold, "Nessun conto aperto"),
            (40, Platinum, "L'incubo degli incubi"),
        ],
    );
    b.scale(
        "nemesi",
        "nemesis_best_wins",
        "Sconfiggi una nemesi che ti aveva battuto {} volte.",
        &[
            (2, Silver, "La rivincita"),
            (4, Platinum, "Questione personale"),
        ],
    );
    b.0
}

fn with_article(e: Element) -> &'static str {
    match e {
        Element::Fire => " fuoco",
        Element::Ice => " ghiaccio",
        Element::Thunder => " fulmine",
        Element::Holy => "la luce",
        Element::Water => "l'acqua",
        Element::Earth => "la terra",
        Element::Wind => " vento",
        Element::Dark => "l'ombra",
    }
}
