//! Completi e maledizioni.
//!
//! Un oggetto raro o superiore può far parte di un **completo**: indossandone
//! 2, 3 o 4 pezzi si accendono premi crescenti. Una **maledizione** dà molto e
//! toglie qualcosa: si può purificare in bottega.

use crate::ability::Element as El;
use crate::class::Stats;
use crate::gear::{Effect as E, ItemRef};
use crate::status::Status;

pub struct Bonus {
    pub stats: Stats,
    pub effects: &'static [E],
}

impl Bonus {
    pub fn describe(&self) -> String {
        let mut v = Vec::new();
        let b = crate::gear::stats_text(&self.stats);
        if !b.is_empty() {
            v.push(b);
        }
        v.extend(self.effects.iter().map(|e| e.describe()));
        v.join(", ")
    }
}

pub struct SetDef {
    pub code: &'static str,
    pub name: &'static str,
    /// Basi degli oggetti che possono farne parte.
    pub bases: &'static [&'static str],
    /// Premi per 2, 3 e 4 pezzi.
    pub bonus: [Bonus; 3],
    pub lore: &'static str,
}

const Z: Stats = Stats::ZERO;
const fn hp(max_hp: i32) -> Stats {
    Stats { max_hp, ..Z }
}
const fn mp(max_mp: i32, mag: i32) -> Stats {
    Stats { max_mp, mag, ..Z }
}
const fn ev(evade: i32) -> Stats {
    Stats { evade, ..Z }
}
const fn dr(def: i32, res: i32) -> Stats {
    Stats { def, res, ..Z }
}
const fn sp(spd: i32) -> Stats {
    Stats { spd, ..Z }
}

macro_rules! set {
    ($code:literal, $name:literal, [$($b:literal),*], ($s2:expr, [$($e2:expr),*]), ($s3:expr, [$($e3:expr),*]), ($s4:expr, [$($e4:expr),*]), $lore:literal) => {
        SetDef { code: $code, name: $name, bases: &[$($b),*], bonus: [
            Bonus { stats: $s2, effects: &[$($e2),*] },
            Bonus { stats: $s3, effects: &[$($e3),*] },
            Bonus { stats: $s4, effects: &[$($e4),*] },
        ], lore: $lore }
    };
}

pub static SETS: [SetDef; 14] = [
    set!(
        "cen",
        "Guardia di Cenere",
        [
            "spa", "sgr", "lan", "asc", "ama", "usb", "cpi", "bri", "elm", "bar", "emt", "sct",
            "cin", "ane"
        ],
        (hp(15), []),
        (dr(3, 0), [E::Resist(El::Fire), E::Guard(8)]),
        (Z, [E::Undying]),
        "Le corazze dei soldati che spensero il vulcano con i propri scudi."
    ),
    set!(
        "fal",
        "Volo del Falco",
        [
            "arc", "arl", "bal", "spf", "giu", "gia", "bri", "cpc", "ben", "emt", "brc", "gua"
        ],
        (ev(6), []),
        (Z, [E::Crit(12)]),
        (Z, [E::Reach(1), E::Double(15)]),
        "Cucito dai battitori dell'altopiano con le penne cadute."
    ),
    set!(
        "not",
        "Veglia della Notte",
        [
            "pug", "sci", "ven", "fac", "spa", "gia", "giu", "csc", "cpc", "mas", "man", "orc"
        ],
        (ev(8), []),
        (Z, [E::Crit(10), E::CritDmg(25)]),
        (Z, [E::Opening(Status::Shadow, 2)]),
        "Nessuno ha mai visto chi lo indossa. Appunto."
    ),
    set!(
        "ast",
        "Cerchio Astrale",
        [
            "bac", "ver", "tom", "sfe", "clx", "ves", "sai", "tun", "cpl", "tia", "ane", "spl"
        ],
        (mp(15, 3), []),
        (Z, [E::Spell(12)]),
        (Z, [E::Reach(1), E::ManaRegen(4)]),
        "Ricamato con mappe di stelle che non ci sono più."
    ),
    set!(
        "sor",
        "Grazia della Sorgente",
        [
            "bas", "maz", "tom", "sfe", "ves", "sai", "cpc", "cpl", "cer", "amu", "tal"
        ],
        (hp(10), []),
        (dr(0, 3), [E::Healing(18)]),
        (Z, [E::Opening(Status::Regen, 4), E::ManaRegen(3)]),
        "L'acqua di Lunaverde non si asciuga mai dalle sue pieghe."
    ),
    set!(
        "tmp",
        "Cuore di Tempesta",
        [
            "tri", "lru", "ver", "ven", "ves", "csc", "bri", "cpc", "elm", "orc", "col", "brc"
        ],
        (Z, [E::Boost(El::Thunder, 15), E::Boost(El::Wind, 15)]),
        (Z, [E::Initiative(25)]),
        (Z, [E::Double(20)]),
        "Si dice che attiri i fulmini. È vero."
    ),
    set!(
        "rad",
        "Radice Antica",
        [
            "bas", "asc", "fla", "tir", "maz", "sai", "usb", "tun", "gre", "cer", "elm", "cin",
            "tal"
        ],
        (Z, [E::Regen(3)]),
        (Z, [E::Thorns(15), E::Resist(El::Earth)]),
        (Z, [E::Guard(12), E::Ward(12)]),
        "Va annaffiato ogni luna nuova."
    ),
    set!(
        "inv",
        "Corte d'Inverno",
        [
            "spa", "sci", "ver", "lru", "arl", "ves", "usb", "giu", "tia", "elm", "col", "ane"
        ],
        (Z, [E::Resist(El::Ice), E::Boost(El::Ice, 15)]),
        (Z, [E::OnHit(Status::Slow, 25, 2)]),
        (Z, [E::Potency(25), E::Ward(10)]),
        "Doni di una regina che non ha mai conosciuto la primavera."
    ),
    set!(
        "san",
        "Patto di Sangue",
        [
            "asc", "ama", "sgr", "fac", "tir", "giu", "cpi", "csc", "mas", "bar", "ane", "gua"
        ],
        (Z, [E::Might(10)]),
        (Z, [E::Drain(10)]),
        (Z, [E::LastStand(40)]),
        "Firmato, controfirmato e mai riscattato."
    ),
    set!(
        "orp",
        "Ore Perdute",
        [
            "clx", "sfe", "ven", "bas", "bac", "ves", "sai", "csc", "tia", "cpc", "col", "amu"
        ],
        (sp(1), []),
        (Z, [E::Initiative(25), E::Tenacity(20)]),
        (Z, [E::Opening(Status::Haste, 3)]),
        "Ogni pezzo segna un'ora diversa, e hanno tutti ragione."
    ),
    set!(
        "car",
        "Carovana d'Oro",
        [
            "spa", "arc", "maz", "bac", "pug", "tun", "giu", "ben", "cer", "cpc", "ane", "cin",
            "col", "brc"
        ],
        (Z, [E::Fortune(15)]),
        (hp(10), [E::Fortune(20)]),
        (Z, [E::LifeOnKill(15), E::ManaOnKill(8)]),
        "Il vestito buono dei mercanti che non hanno mai perso un carico."
    ),
    set!(
        "cus",
        "Eredità dei Custodi",
        [
            "maz", "fla", "lan", "spa", "bas", "cpi", "usb", "sai", "bar", "elm", "amu", "sct"
        ],
        (dr(3, 3), []),
        (Z, [E::Tenacity(30)]),
        (
            Z,
            [
                E::Resist(El::Holy),
                E::Resist(El::Dark),
                E::Boost(El::Holy, 20)
            ]
        ),
        "Restituito dopo ogni guerra, richiesto prima della successiva."
    ),
    set!(
        "off",
        "Officina Ambulante",
        [
            "spf", "bal", "maz", "asc", "gre", "giu", "bri", "emt", "elm", "gua", "cin"
        ],
        (hp(12), []),
        (Z, [E::Pierce(20)]),
        (Z, [E::Boost(El::Fire, 25), E::Double(15)]),
        "Tasche ovunque, tutte piene, nessuna etichettata."
    ),
    set!(
        "dra",
        "Stirpe del Drago",
        [
            "lan", "tri", "sgr", "ama", "cpi", "usb", "bri", "bar", "elm", "sct", "tal", "brc"
        ],
        (Stats { atk: 3, ..Z }, []),
        (Z, [E::Resist(El::Fire), E::Boost(El::Fire, 15)]),
        (
            Stats {
                jump: 1,
                mov: 1,
                ..Z
            },
            [E::Might(12)]
        ),
        "Le scaglie si scaldano quando il nemico è vicino."
    ),
];

pub fn set_index(code: &str) -> Option<u8> {
    SETS.iter().position(|s| s.code == code).map(|i| i as u8)
}

/// Completi indossati con il numero di pezzi.
pub fn worn(equipment: &[ItemRef]) -> Vec<(&'static SetDef, usize)> {
    let mut out: Vec<(&'static SetDef, usize)> = Vec::new();
    for s in equipment.iter().filter_map(ItemRef::set) {
        match out.iter_mut().find(|(d, _)| d.code == s.code) {
            Some(e) => e.1 += 1,
            None => out.push((s, 1)),
        }
    }
    out
}

/// Premi accesi dall'equipaggiamento.
pub fn active_bonuses(equipment: &[ItemRef]) -> Vec<&'static Bonus> {
    worn(equipment)
        .into_iter()
        .flat_map(|(s, n)| s.bonus.iter().take(n.saturating_sub(1)))
        .collect()
}

pub struct Flaw {
    pub code: &'static str,
    pub name: &'static str,
    pub stats: Stats,
    pub effects: &'static [E],
}

macro_rules! flaw {
    ($code:literal, $name:literal, $s:expr, [$($e:expr),*]) => {
        Flaw { code: $code, name: $name, stats: $s, effects: &[$($e),*] }
    };
}

pub static FLAWS: [Flaw; 10] = [
    flaw!(
        "san",
        "Brama di sangue",
        Z,
        [E::Might(15), E::Spell(15), E::Regen(-4)]
    ),
    flaw!(
        "vet",
        "Fragilità di vetro",
        Z,
        [E::Crit(10), E::CritDmg(50), E::Guard(-12)]
    ),
    flaw!("ava", "Avidità", Z, [E::Fortune(40), E::Healing(-30)]),
    flaw!(
        "col",
        "Peso della colpa",
        Stats {
            def: 4,
            max_hp: 15,
            spd: -1,
            ..Z
        },
        []
    ),
    flaw!("sor", "Mente sorda", Z, [E::Ward(15), E::ManaRegen(-3)]),
    flaw!(
        "fur",
        "Furore cieco",
        Z,
        [E::Opening(Status::Fury, 4), E::Tenacity(-25)]
    ),
    flaw!(
        "spe",
        "Specchio incrinato",
        Z,
        [E::Thorns(20), E::Ward(-12)]
    ),
    flaw!(
        "vuo",
        "Fame del vuoto",
        Stats { max_mp: -15, ..Z },
        [E::Boost(El::Dark, 30), E::Drain(8)]
    ),
    flaw!(
        "fre",
        "Ansia del domani",
        Stats { max_hp: -12, ..Z },
        [E::Initiative(35)]
    ),
    flaw!(
        "osp",
        "Ospite indesiderato",
        Z,
        [E::Double(20), E::Opening(Status::Marked, 2)]
    ),
];

pub fn flaw_index(code: &str) -> Option<u8> {
    FLAWS.iter().position(|s| s.code == code).map(|i| i as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_can_be_completed() {
        use crate::item::Slot;
        for s in &SETS {
            assert_eq!(
                set_index(s.code).map(|i| SETS[i as usize].name),
                Some(s.name)
            );
            for slot in Slot::ALL {
                let n = s
                    .bases
                    .iter()
                    .map(|b| crate::gear::base_index(b).unwrap_or_else(|| panic!("base {b}")))
                    .filter(|&i| crate::gear::BASES[i as usize].slot == slot)
                    .count();
                assert!(n >= 1, "{}: manca un pezzo per {}", s.name, slot.name());
            }
            // Esiste almeno una classe che può indossarlo tutto.
            let ok = crate::class::Class::ALL.into_iter().any(|c| {
                Slot::ALL.into_iter().all(|slot| {
                    s.bases.iter().any(|b| {
                        let d = &crate::gear::BASES[crate::gear::base_index(b).unwrap() as usize];
                        d.slot == slot && d.usable_by(c)
                    })
                })
            });
            assert!(ok, "{}: nessuna classe può completarlo", s.name);
        }
    }
}
