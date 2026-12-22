//! Gemme da incastonare e parole runiche.
//!
//! Ogni gemma ha un effetto sulle armi e uno diverso su tutto il resto. Certe
//! sequenze di gemme, nell'ordine giusto, formano una **parola runica** che
//! accende un potere in più.

use crate::ability::Element;
use crate::class::Stats;
use crate::gear::Effect;
use crate::status::Status;

pub const MAX_PURITY: u8 = 5;
const PURITY: [(&str, &str); 5] = [
    ("scheggiato", "scheggiata"),
    ("opaco", "opaca"),
    ("limpido", "limpida"),
    ("splendido", "splendida"),
    ("perfetto", "perfetta"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GemKind {
    Ruby,
    Sapphire,
    Topaz,
    Emerald,
    Amethyst,
    Diamond,
    Onyx,
    Opal,
    Amber,
    TigerEye,
}

impl GemKind {
    pub const ALL: [GemKind; 10] = [
        GemKind::Ruby,
        GemKind::Sapphire,
        GemKind::Topaz,
        GemKind::Emerald,
        GemKind::Amethyst,
        GemKind::Diamond,
        GemKind::Onyx,
        GemKind::Opal,
        GemKind::Amber,
        GemKind::TigerEye,
    ];

    pub fn code(self) -> &'static str {
        match self {
            GemKind::Ruby => "rub",
            GemKind::Sapphire => "zaf",
            GemKind::Topaz => "top",
            GemKind::Emerald => "sme",
            GemKind::Amethyst => "ame",
            GemKind::Diamond => "dia",
            GemKind::Onyx => "oni",
            GemKind::Opal => "opa",
            GemKind::Amber => "amb",
            GemKind::TigerEye => "tig",
        }
    }

    pub fn from_code(c: &str) -> Option<GemKind> {
        Self::ALL.into_iter().find(|k| k.code() == c)
    }

    pub fn name(self) -> &'static str {
        match self {
            GemKind::Ruby => "Rubino",
            GemKind::Sapphire => "Zaffiro",
            GemKind::Topaz => "Topazio",
            GemKind::Emerald => "Smeraldo",
            GemKind::Amethyst => "Ametista",
            GemKind::Diamond => "Diamante",
            GemKind::Onyx => "Onice",
            GemKind::Opal => "Opale",
            GemKind::Amber => "Ambra",
            GemKind::TigerEye => "Occhio di tigre",
        }
    }

    fn fem(self) -> bool {
        matches!(self, GemKind::Amethyst | GemKind::Amber)
    }
}

/// Una gemma: tipo e purezza (1-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Gem {
    pub kind: GemKind,
    pub purity: u8,
}

/// Cosa dà una gemma incastonata.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shine {
    pub stats: Stats,
    pub effect: Option<Effect>,
}

impl Shine {
    pub fn describe(&self) -> String {
        match self.effect {
            Some(e) => e.describe(),
            None => crate::gear::stats_text(&self.stats),
        }
    }
}

impl Gem {
    pub fn new(kind: GemKind, purity: u8) -> Gem {
        Gem {
            kind,
            purity: purity.clamp(1, MAX_PURITY),
        }
    }

    pub fn key(self) -> String {
        format!("j.{}.{}", self.kind.code(), self.purity)
    }

    pub fn from_key(key: &str) -> Option<Gem> {
        let mut p = key.split('.');
        let (Some("j"), Some(k), Some(n), None) = (p.next(), p.next(), p.next(), p.next()) else {
            return None;
        };
        let purity = n.parse().ok().filter(|n| (1..=MAX_PURITY).contains(n))?;
        Some(Gem {
            kind: GemKind::from_code(k)?,
            purity,
        })
    }

    pub fn name(self) -> String {
        let (m, f) = PURITY[self.purity as usize - 1];
        format!(
            "{} {}",
            self.kind.name(),
            if self.kind.fem() { f } else { m }
        )
    }

    pub fn price(self) -> i32 {
        [40, 100, 260, 700, 1900][self.purity as usize - 1]
    }

    /// Effetto su un'arma (`true`) o su una protezione.
    pub fn shine(self, weapon: bool) -> Shine {
        let r = self.purity as i32;
        let fx = |e| Shine {
            stats: Stats::ZERO,
            effect: Some(e),
        };
        let st = |s| Shine {
            stats: s,
            effect: None,
        };
        let z = Stats::ZERO;
        match (self.kind, weapon) {
            (GemKind::Ruby, true) => fx(Effect::Boost(Element::Fire, 4 * r)),
            (GemKind::Ruby, false) => st(Stats { max_hp: 5 * r, ..z }),
            (GemKind::Sapphire, true) => fx(Effect::Boost(Element::Ice, 4 * r)),
            (GemKind::Sapphire, false) => st(Stats { max_mp: 3 * r, ..z }),
            (GemKind::Topaz, true) => fx(Effect::Boost(Element::Thunder, 4 * r)),
            (GemKind::Topaz, false) => fx(Effect::Initiative(4 * r)),
            (GemKind::Emerald, true) => fx(Effect::OnHit(Status::Poison, 5 * r, 3)),
            (GemKind::Emerald, false) => st(Stats { res: r, ..z }),
            (GemKind::Amethyst, true) => fx(Effect::Drain(2 * r)),
            (GemKind::Amethyst, false) => st(Stats { def: r, ..z }),
            (GemKind::Diamond, true) => fx(Effect::Boost(Element::Holy, 4 * r)),
            (GemKind::Diamond, false) => fx(Effect::Tenacity(4 * r)),
            (GemKind::Onyx, true) => fx(Effect::Crit(2 * r)),
            (GemKind::Onyx, false) => fx(Effect::Thorns(3 * r)),
            (GemKind::Opal, true) => fx(Effect::Spell(2 * r)),
            (GemKind::Opal, false) => fx(Effect::ManaRegen((r + 1) / 2)),
            (GemKind::Amber, true) => fx(Effect::Pierce(4 * r)),
            (GemKind::Amber, false) => fx(Effect::Regen((r + 1) / 2)),
            (GemKind::TigerEye, true) => fx(Effect::Might(2 * r)),
            (GemKind::TigerEye, false) => st(Stats { evade: r + 1, ..z }),
        }
    }
}

/// Parola runica: una sequenza esatta di gemme, su armi o su protezioni.
pub struct RuneWord {
    pub name: &'static str,
    pub weapon: bool,
    pub gems: &'static [GemKind],
    pub effects: &'static [Effect],
}

macro_rules! word {
    ($name:literal, $w:literal, [$($g:ident),*], [$($e:expr),*]) => {
        RuneWord { name: $name, weapon: $w, gems: &[$(GemKind::$g),*], effects: &[$($e),*] }
    };
}

use Effect as E;
use Element as El;

pub static RUNE_WORDS: [RuneWord; 16] = [
    word!(
        "Alba",
        true,
        [Diamond, Ruby],
        [E::Boost(El::Holy, 20), E::Boost(El::Fire, 20)]
    ),
    word!(
        "Carestia",
        true,
        [Amethyst, Onyx],
        [E::Drain(10), E::Crit(8)]
    ),
    word!(
        "Uragano",
        true,
        [Topaz, Opal, Topaz],
        [
            E::Boost(El::Thunder, 25),
            E::Boost(El::Wind, 25),
            E::Double(15)
        ]
    ),
    word!(
        "Silenzio",
        true,
        [Sapphire, Sapphire],
        [E::OnHit(Status::Silence, 20, 2), E::Boost(El::Ice, 10)]
    ),
    word!(
        "Ghigliottina",
        true,
        [Onyx, TigerEye, Onyx],
        [E::Crit(15), E::CritDmg(40)]
    ),
    word!(
        "Eclissi",
        true,
        [Emerald, Onyx, Opal],
        [E::Boost(El::Dark, 30), E::OnHit(Status::Blight, 25, 3)]
    ),
    word!("Sperone", true, [Amber, TigerEye], [E::Pierce(25)]),
    word!(
        "Abisso",
        true,
        [Sapphire, Opal, Sapphire],
        [E::Boost(El::Water, 30), E::OnHit(Status::Wet, 40, 3)]
    ),
    word!("Bastione", false, [Amethyst, Ruby], [E::Guard(10)]),
    word!(
        "Marea",
        false,
        [Sapphire, Opal],
        [E::Resist(El::Water), E::ManaRegen(3)]
    ),
    word!(
        "Radice",
        false,
        [Amber, Emerald],
        [E::Regen(4), E::Resist(El::Earth)]
    ),
    word!(
        "Specchio",
        false,
        [Diamond, Onyx, Diamond],
        [E::Ward(15), E::Thorns(15)]
    ),
    word!(
        "Fuga",
        false,
        [Topaz, TigerEye],
        [E::Opening(Status::Haste, 1), E::Initiative(15)]
    ),
    word!("Fenice", false, [Ruby, Amber, Ruby], [E::Undying]),
    word!(
        "Destino",
        false,
        [Diamond, Opal, TigerEye],
        [E::Fortune(25), E::Tenacity(20)]
    ),
    word!(
        "Quiete",
        false,
        [Emerald, Emerald],
        [E::Healing(12), E::Immune(Status::Silence)]
    ),
];

/// Parola formata da queste gemme (tutte, nell'ordine), se ce n'è una.
pub fn rune_word(weapon: bool, gems: &[Gem]) -> Option<&'static RuneWord> {
    RUNE_WORDS.iter().find(|w| {
        w.weapon == weapon
            && w.gems.len() == gems.len()
            && w.gems.iter().zip(gems).all(|(a, b)| *a == b.kind)
    })
}

/// Tre gemme uguali si fondono in una più pura.
pub fn fuse(g: Gem) -> Option<Gem> {
    (g.purity < MAX_PURITY).then(|| Gem::new(g.kind, g.purity + 1))
}

/// Gemma del bottino: la purezza cresce col livello.
pub fn roll(rng: &mut crate::rng::Rng, tier: u8, luck: i32) -> Gem {
    let kind = GemKind::ALL[rng.below(GemKind::ALL.len() as u32) as usize];
    let mut purity = 1 + tier as i32 / 2;
    if rng.percent(25 + luck / 4) {
        purity += 1;
    }
    if rng.percent(6 + luck / 10) {
        purity += 1;
    }
    Gem::new(kind, purity.clamp(1, 5) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gem_keys_and_words() {
        for k in GemKind::ALL {
            for p in 1..=MAX_PURITY {
                let g = Gem::new(k, p);
                assert_eq!(Gem::from_key(&g.key()), Some(g));
                assert!(!g.shine(true).describe().is_empty());
                assert!(!g.shine(false).describe().is_empty());
            }
        }
        assert!(Gem::from_key("j.rub.9").is_none());
        let seq = [Gem::new(GemKind::Diamond, 1), Gem::new(GemKind::Ruby, 4)];
        assert_eq!(rune_word(true, &seq).unwrap().name, "Alba");
        assert!(rune_word(false, &seq).is_none());
        // Nessuna parola è ambigua.
        for (i, a) in RUNE_WORDS.iter().enumerate() {
            for b in &RUNE_WORDS[i + 1..] {
                assert!(a.weapon != b.weapon || a.gems != b.gems, "{}", a.name);
            }
        }
    }
}
