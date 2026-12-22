//! Scrive `docs/CATALOGO.md`: tutto il contenuto del gioco, letto dal motore.
//! Uso: cargo run --release -p tactica-core --example catalogo > docs/CATALOGO.md
use tactica_core::ability::{Ability, AbilityId, Element, Kind};
use tactica_core::class::{Class, Stats};
use tactica_core::combo::Combo;
use tactica_core::consumable::CONSUMABLES;
use tactica_core::craft::{Craft, Material, Op, RECIPES};
use tactica_core::field::FieldKind;
use tactica_core::gear::{
    AFFIXES, BASES, Base, Effect, Form, LEGENDS, MAKES, RANK_PCT, Rarity, TIERS, stats_text,
};
use tactica_core::gem::{Gem, GemKind, MAX_PURITY, RUNE_WORDS};
use tactica_core::item::Slot;
use tactica_core::job::{Reflex, SECOND_SCHOOL_RANK, TALENT_RANKS, legacy, talents_of};
use tactica_core::omen::Omen;
use tactica_core::people::People;
use tactica_core::persona::Temper;
use tactica_core::sets::{FLAWS, SETS};
use tactica_core::status::Status;
use tactica_core::statute::Statute;

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Toglie le spiegazioni fra parentesi degli status: hanno la loro tabella.
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in s.replace(" (", "(").chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

fn both(stats: &Stats, effects: &[Effect]) -> String {
    let mut v = Vec::new();
    let b = stats_text(stats);
    if !b.is_empty() {
        v.push(b);
    }
    v.extend(effects.iter().map(|e| e.describe()));
    v.join(", ")
}

fn table(head: &[&str], rows: impl IntoIterator<Item = Vec<String>>) {
    println!("| {} |", head.join(" | "));
    println!("|{}", "---|".repeat(head.len()));
    for r in rows {
        println!("| {} |", r.join(" | ").replace('\n', " "));
    }
    println!();
}

fn ability_row(id: AbilityId) -> Vec<String> {
    let a: &Ability = id.def();
    let kind = match a.kind {
        Kind::Physical => "fisica",
        Kind::Magic => "magia",
        Kind::Heal => "cura",
        Kind::Support => "supporto",
    };
    vec![
        format!("**{}**", a.name),
        kind.into(),
        a.element.map_or("—".into(), |e| e.name().to_lowercase()),
        if a.mp_cost > 0 {
            a.mp_cost.to_string()
        } else {
            "—".into()
        },
        id.reach_text(),
        plain(&id.describe()),
        if a.master_rp > 0 {
            a.master_rp.to_string()
        } else {
            "innata".into()
        },
    ]
}

/// Quanti epici diversi può lasciare un nemico: affissi (con i limiti del
/// motore), gradi, fattura e materiale. Fuori dal conto: gemme, incavi, tempra,
/// completi, maledizioni, abilità insegnate, nomi e oggetti unici.
fn epics(b: &Base) -> u128 {
    let pool: Vec<_> = AFFIXES
        .iter()
        .filter(|a| a.slots.contains(&b.slot) && a.min <= Rarity::Epic)
        .collect();
    let clash = |i: usize, j: usize| match (pool[i].effect, pool[j].effect) {
        (Some(x), Some(y)) => x.same_kind(y),
        _ => false,
    };
    fn grow(
        from: usize,
        n: usize,
        pick: &mut Vec<usize>,
        pre: &dyn Fn(usize) -> bool,
        clash: &dyn Fn(usize, usize) -> bool,
        len: usize,
    ) -> u128 {
        if n == 0 {
            return 1;
        }
        let adj = pick.iter().filter(|&&i| pre(i)).count();
        let mut tot = 0;
        for i in from..len {
            let full = if pre(i) {
                adj >= 2
            } else {
                pick.len() - adj >= 3
            };
            if full || pick.iter().any(|&j| clash(i, j)) {
                continue;
            }
            pick.push(i);
            tot += grow(i + 1, n - 1, pick, pre, clash, len);
            pick.pop();
        }
        tot
    }
    let pre = |i: usize| matches!(pool[i].form, Form::Prefix(..));
    let count = |n| grow(0, n, &mut Vec::new(), &pre, &clash, pool.len());
    let ranks = RANK_PCT.len() as u128;
    let shapes = (TIERS * MAKES.len()) as u128;
    shapes * (count(3) * ranks.pow(3) + count(4) * ranks.pow(4))
}

fn main() {
    println!("# Catalogo del gioco\n");
    println!(
        "Pagina scritta dal motore di regole: non va modificata a mano. Per rifarla dopo una modifica:\n"
    );
    println!(
        "```bash\ncargo run --release -p tactica-core --example catalogo > docs/CATALOGO.md\n```\n"
    );
    println!(
        "Le regole che tengono insieme questi pezzi sono in [meccaniche.md](meccaniche.md).\n"
    );
    let epics: u128 = BASES.iter().map(epics).sum();
    table(
        &["Contenuto", "Quanti"],
        [
            ("Classi", Class::ALL.len()),
            ("Popoli", People::ALL.len()),
            ("Abilità e incantesimi", AbilityId::ALL.len()),
            ("Talenti", Class::ALL.len() * 6),
            ("Reazioni di classe", Reflex::ALL.len()),
            ("Status", Status::ALL.len()),
            ("Elementi", Element::ALL.len()),
            ("Reazioni elementali", Combo::ALL.len()),
            ("Campi", FieldKind::ALL.len()),
            ("Presagi", Omen::ALL.len()),
            ("Statuti", Statute::POOL.len()),
            ("Caratteri", Temper::ALL.len()),
            ("Basi degli oggetti", BASES.len()),
            ("Affissi", AFFIXES.len()),
            ("Leggendari", LEGENDS.len()),
            ("Completi", SETS.len()),
            ("Maledizioni", FLAWS.len()),
            ("Gemme", GemKind::ALL.len() * MAX_PURITY as usize),
            ("Parole runiche", RUNE_WORDS.len()),
            ("Consumabili", CONSUMABLES.len()),
            ("Ricette", RECIPES.len()),
            ("Materiali", Material::ALL.len()),
        ]
        .map(|(a, b)| vec![a.to_string(), b.to_string()]),
    );
    println!(
        "Oggetti **epici** diversi che un nemico può lasciare: circa **{} miliardi**. Il conto comprende base, materiale, fattura, affissi e gradi; restano fuori gemme, incavi, tempra, completi, maledizioni, abilità insegnate e nomi.\n",
        epics / 1_000_000_000
    );

    println!("## Popoli\n");
    table(
        &["Popolo", "Tratti"],
        People::ALL.map(|p| vec![format!("**{}**", p.name()), p.traits().into()]),
    );

    println!("## Classi\n");
    println!(
        "Talenti ai gradi {}, {} e {}: a ogni grado si sceglie una delle due strade. Seconda scuola dal grado {}. Il lascito si ottiene al grado 10 e vale per sempre, in ogni classe.\n",
        TALENT_RANKS[0], TALENT_RANKS[1], TALENT_RANKS[2], SECOND_SCHOOL_RANK
    );
    for c in Class::ALL {
        println!("### {}\n", c.name());
        if c.is_base() {
            println!("- **Accesso:** classe di base");
        } else {
            println!("- **Accesso:** {}", c.requirement_text());
        }
        let s = c.stats_at(1);
        println!(
            "- **Livello 1:** HP {}, MP {}, ATK {}, DEF {}, MAG {}, RES {}, VEL {}, schivata {}, MOV {}, salto {}",
            s.max_hp, s.max_mp, s.atk, s.def, s.mag, s.res, s.spd, s.evade, s.mov, s.jump
        );
        let r = Reflex::of(c);
        println!("- **Reazione:** {} — {}", r.name(), r.describe());
        println!("- **Lascito:** {}", stats_text(&legacy(c)));
        for (tier, rank) in TALENT_RANKS.iter().enumerate() {
            let pair: Vec<String> = talents_of(c)
                .iter()
                .filter(|t| t.tier as usize == tier)
                .map(|t| format!("*{}* ({})", t.name, t.describe()))
                .collect();
            println!("- **Talento al grado {rank}:** {}", pair.join(" oppure "));
        }
        println!();
        table(
            &[
                "Abilità", "Tipo", "Elemento", "MP", "Portata", "Effetto", "RP",
            ],
            c.innate()
                .iter()
                .chain(c.learnable())
                .map(|&a| ability_row(a)),
        );
    }

    println!("## Status\n");
    table(
        &["Status", "", "Effetto"],
        Status::ALL.map(|s| {
            vec![
                format!("**{}**", s.name()),
                if s.is_negative() { "malus" } else { "bonus" }.into(),
                s.describe().into(),
            ]
        }),
    );
    println!("## Reazioni elementali\n");
    table(
        &["Reazione", "Come nasce e che cosa fa"],
        Combo::ALL.map(|c| vec![format!("**{}**", c.name()), c.describe().into()]),
    );
    println!("## Campi sulle caselle\n");
    table(
        &["Campo", "Effetto"],
        FieldKind::ALL.map(|f| vec![format!("**{}**", f.name()), f.describe().into()]),
    );
    println!("## Presagi\n");
    table(
        &["Presagio", "Effetto per tutta la battaglia"],
        Omen::ALL.map(|o| vec![format!("**{}**", o.name()), o.describe().into()]),
    );
    println!("## Statuti\n");
    for s in Statute::POOL {
        println!("- {}", s.name());
    }
    println!("\n## Caratteri\n");
    table(
        &["Carattere", "Come combatte"],
        Temper::ALL.map(|t| vec![format!("**{}**", t.name()), t.describe().into()]),
    );

    println!("## Oggetti\n\n### Basi\n");
    for slot in Slot::ALL {
        let v: Vec<String> = BASES
            .iter()
            .filter(|b| b.slot == slot)
            .map(|b| b.noun.to_lowercase())
            .collect();
        println!("- **{}** ({}): {}", cap(slot.name()), v.len(), v.join(", "));
    }
    println!("\n### Fattura\n");
    table(
        &["Fattura", "Statistiche di base"],
        MAKES.map(|(_, f, p)| {
            vec![
                if f.is_empty() { "normale" } else { f }.into(),
                format!("{p}%"),
            ]
        }),
    );
    println!("### Affissi\n");
    println!(
        "I valori sono quelli del grado III; gli altri gradi danno {}. Le statistiche crescono con il materiale.\n",
        RANK_PCT.map(|p| format!("{p}%")).join(", ")
    );
    table(
        &["Affisso", "Dove", "Dalla rarità", "Effetto"],
        AFFIXES.iter().map(|a| {
            vec![
                match a.form {
                    Form::Prefix(m, _) => m.into(),
                    Form::Suffix(s) => s.to_string(),
                },
                a.slots
                    .iter()
                    .map(|s| s.name().to_lowercase())
                    .collect::<Vec<_>>()
                    .join(", "),
                a.min.name().to_lowercase(),
                both(&a.stats, a.effect.as_slice()),
            ]
        }),
    );
    println!("### Leggendari\n");
    table(
        &["Nome", "Effetti", "Insegna", "Storia"],
        LEGENDS.iter().map(|l| {
            vec![
                format!("**{}**", l.name),
                both(&l.stats, l.effects),
                l.teaches.map_or("—".into(), |a| a.def().name.into()),
                format!("*{}*", l.lore),
            ]
        }),
    );
    println!("### Completi\n");
    table(
        &["Completo", "2 pezzi", "3 pezzi", "4 pezzi"],
        SETS.iter().map(|s| {
            let mut v = vec![format!("**{}**", s.name)];
            v.extend(s.bonus.iter().map(|b| b.describe()));
            v
        }),
    );
    println!("### Maledizioni\n");
    table(
        &["Maledizione", "Difetto"],
        FLAWS
            .iter()
            .map(|f| vec![format!("**{}**", f.name), both(&f.stats, f.effects)]),
    );
    println!("### Gemme\n");
    println!("Effetti della purezza più alta, su un'arma e su una protezione.\n");
    table(
        &["Gemma", "Arma", "Protezione"],
        GemKind::ALL.map(|k| {
            let g = Gem::new(k, MAX_PURITY);
            vec![
                format!("**{}**", cap(k.name())),
                g.shine(true).describe(),
                g.shine(false).describe(),
            ]
        }),
    );
    println!("### Parole runiche\n");
    println!("Le gemme vanno montate in quest'ordine, di qualsiasi purezza.\n");
    table(
        &["Parola", "Su", "Gemme", "Potere"],
        RUNE_WORDS.iter().map(|w| {
            vec![
                format!("**{}**", w.name),
                if w.weapon { "arma" } else { "protezione" }.into(),
                w.gems
                    .iter()
                    .map(|g| g.name())
                    .collect::<Vec<_>>()
                    .join(" → "),
                both(&Stats::ZERO, w.effects),
            ]
        }),
    );

    println!("## Consumabili\n");
    table(
        &["Consumabile", "Rarità", "Descrizione"],
        CONSUMABLES.iter().map(|c| {
            vec![
                format!("**{}**", c.name),
                c.rarity.name().to_lowercase(),
                if c.scroll {
                    let a = c.ability.def();
                    format!(
                        "Lancia {} una volta, da qualsiasi classe e senza MP.",
                        a.name
                    )
                } else {
                    c.description.into()
                },
            ]
        }),
    );

    println!("## Bottega\n\n### Mestieri\n");
    table(
        &["Mestiere", "Salendo di livello"],
        Craft::ALL.map(|c| vec![format!("**{}**", c.name()), c.perk().into()]),
    );
    println!("### Lavorazioni al banco\n");
    let g = Gem::new(GemKind::ALL[0], 1);
    table(
        &["Lavorazione", "Mestiere", "Effetto"],
        [
            Op::Refine,
            Op::Enchant,
            Op::Temper { protect: false },
            Op::Temper { protect: true },
            Op::Reforge(0),
            Op::Hone(0),
            Op::Drill,
            Op::Socket(g),
            Op::Extract,
            Op::Polish,
            Op::Purify,
            Op::Corrupt,
            Op::Crest(0),
            Op::Awaken,
        ]
        .map(|o| {
            vec![
                format!("**{}**", o.name()),
                o.craft().name().to_lowercase(),
                o.describe().into(),
            ]
        }),
    );
    println!("### Materiali\n");
    println!(
        "{}.\n",
        Material::ALL.map(|m| m.name().to_lowercase()).join(", ")
    );
    println!("### Ricette di alchimia\n");
    table(
        &["Prodotto", "Materiali (qualità I)", "Monete"],
        RECIPES.iter().map(|r| {
            vec![
                r.product(0).map_or(String::new(), |p| p.name()),
                r.materials
                    .iter()
                    .map(|(m, n)| format!("{} ×{n}", m.name().to_lowercase()))
                    .collect::<Vec<_>>()
                    .join(", "),
                r.coins.to_string(),
            ]
        }),
    );
}
