//! Oggetti generati: rarità, basi, materiali, affissi e leggendari.
//!
//! Un oggetto generato è descritto per intero dalla sua chiave testuale
//! (`g.spa.2.r.aff.lup.-.sweep`), quindi inventario, equipaggiamento e
//! replay lo salvano come una stringa qualsiasi. Gli oggetti del catalogo
//! classico (`ItemId`) convivono con quelli generati tramite `ItemRef`.

use crate::ability::{AbilityId, Element};
use crate::class::{Class, Stats};
use crate::consumable::Consumable;
use crate::gem::{self, Gem, GemKind, RuneWord};
use crate::item::{ItemId, Slot};
use crate::rng::Rng;
use crate::sets::{self, FLAWS, Flaw, SETS, SetDef};
use crate::status::{Status, StatusEffect};

// ------------------------------------------------------------------ rarità

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    /// Un leggendario risvegliato.
    Mythic,
}

impl Rarity {
    pub const ALL: [Rarity; 6] = [
        Rarity::Common,
        Rarity::Uncommon,
        Rarity::Rare,
        Rarity::Epic,
        Rarity::Legendary,
        Rarity::Mythic,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Rarity::Common => "comune",
            Rarity::Uncommon => "non comune",
            Rarity::Rare => "raro",
            Rarity::Epic => "epico",
            Rarity::Legendary => "leggendario",
            Rarity::Mythic => "mitico",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Rarity::Common => "common",
            Rarity::Uncommon => "uncommon",
            Rarity::Rare => "rare",
            Rarity::Epic => "epic",
            Rarity::Legendary => "legendary",
            Rarity::Mythic => "mythic",
        }
    }

    fn code(self) -> char {
        match self {
            Rarity::Common => 'c',
            Rarity::Uncommon => 'n',
            Rarity::Rare => 'r',
            Rarity::Epic => 'e',
            Rarity::Legendary => 'l',
            Rarity::Mythic => 'm',
        }
    }

    /// Rarità successiva (fino al mitico).
    pub fn next(self) -> Option<Rarity> {
        Rarity::ALL.get(self as usize + 1).copied()
    }

    pub fn from_key(k: &str) -> Option<Rarity> {
        Rarity::ALL.into_iter().find(|r| r.key() == k)
    }

    fn from_code(c: &str) -> Option<Rarity> {
        Rarity::ALL
            .into_iter()
            .find(|r| c.len() == 1 && c.starts_with(r.code()))
    }

    /// Moltiplicatore del prezzo (in centesimi).
    fn price_pct(self) -> i32 {
        match self {
            Rarity::Common => 100,
            Rarity::Uncommon => 180,
            Rarity::Rare => 300,
            Rarity::Epic => 520,
            Rarity::Legendary => 1000,
            Rarity::Mythic => 2400,
        }
    }
}

// ------------------------------------------------------------------ effetti

/// Preda contro cui un effetto dà danni in più.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Prey {
    /// Chi indossa una corazza a piastre o ha molta difesa.
    Heavy,
    /// Chi vive di magia.
    Caster,
    /// Chi cura e sostiene.
    Healer,
    /// Chi schiva.
    Swift,
    /// Chi è di livello più alto.
    Elder,
}

impl Prey {
    pub fn name(self) -> &'static str {
        match self {
            Prey::Heavy => "i corazzati",
            Prey::Caster => "gli incantatori",
            Prey::Healer => "i guaritori",
            Prey::Swift => "gli sfuggenti",
            Prey::Elder => "i più esperti",
        }
    }
}

/// Effetto speciale di un oggetto, di un talento o di un completo. I valori
/// sono percentuali, salvo dove detto; negativi nelle maledizioni.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Effect {
    /// Colpi fisici: probabilità di infliggere uno status.
    OnHit(Status, i32, i32),
    /// Colpi fisici: recupera questa % del danno inflitto.
    Drain(i32),
    /// Gli attacchi fisici senza elemento assumono questo elemento.
    Element(Element),
    /// Danni di questo elemento dimezzati.
    Resist(Element),
    /// Recupera questa % degli HP massimi a fine turno.
    Regen(i32),
    /// Immune a questo status.
    Immune(Status),
    /// Probabilità di colpo critico in più.
    Crit(i32),
    /// Danni dei critici in più.
    CritDmg(i32),
    /// Difesa ignorata dai colpi fisici.
    Pierce(i32),
    /// Danni fisici in più.
    Might(i32),
    /// Danni magici in più.
    Spell(i32),
    /// Danni di un elemento in più.
    Boost(Element, i32),
    /// Cure date in più.
    Healing(i32),
    /// Danni restituiti a chi colpisce da vicino.
    Thorns(i32),
    /// MP recuperati a ogni turno (valore, non percentuale).
    ManaRegen(i32),
    /// HP recuperati abbattendo un nemico.
    LifeOnKill(i32),
    /// MP recuperati abbattendo un nemico (valore).
    ManaOnKill(i32),
    /// Entra in battaglia con uno status per tanti turni.
    Opening(Status, i32),
    /// Iniziativa di partenza in più.
    Initiative(i32),
    /// Probabilità in meno di subire status negativi.
    Tenacity(i32),
    /// Probabilità in più di infliggere status.
    Potency(i32),
    /// Probabilità di contrattaccare i colpi ravvicinati.
    Counter(i32),
    /// Probabilità di un secondo colpo a metà potenza.
    Double(i32),
    /// Danni fisici subiti in meno.
    Guard(i32),
    /// Danni magici subiti in meno.
    Ward(i32),
    /// Caselle di portata in più per le abilità a distanza.
    Reach(i32),
    /// Fortuna: bottino più frequente e più raro.
    Fortune(i32),
    /// Danni in più contro una preda.
    Slayer(Prey, i32),
    /// Danni in più sotto un terzo degli HP.
    LastStand(i32),
    /// Una volta per battaglia sopravvive a un colpo mortale con 1 HP.
    Undying,
}

fn signed(v: i32, plus: String, minus: String) -> String {
    if v >= 0 { plus } else { minus }
}

/// "1 turno", "3 turni".
pub fn turns_text(n: i32) -> String {
    format!("{n} {}", if n == 1 { "turno" } else { "turni" })
}

/// Articolo davanti a una percentuale: "il 15%", "l'8%".
fn the_pct(p: i32) -> String {
    match p {
        1 | 8 | 11 | 80..=89 => format!("l'{p}%"),
        _ => format!("il {p}%"),
    }
}

impl Effect {
    pub fn describe(self) -> String {
        match self {
            Effect::OnHit(s, c, d) => format!("{c}% di {} al colpo ({})", s.name(), turns_text(d)),
            Effect::Drain(p) => format!("assorbe {} dei danni inflitti", the_pct(p)),
            Effect::Element(e) => format!("attacchi {}", e.of()),
            Effect::Resist(e) => format!("dimezza i danni {}", e.of()),
            Effect::Regen(p) => signed(
                p,
                format!("rigenera {} degli HP a fine turno", the_pct(p)),
                format!("perde {} degli HP a fine turno", the_pct(-p)),
            ),
            Effect::Immune(s) => format!("immune a {}", s.name()),
            Effect::Crit(p) => format!("critico {p:+}%"),
            Effect::CritDmg(p) => format!("danni dei critici {p:+}%"),
            Effect::Pierce(p) => format!("ignora {} della difesa", the_pct(p)),
            Effect::Might(p) => format!("danni fisici {p:+}%"),
            Effect::Spell(p) => format!("danni magici {p:+}%"),
            Effect::Boost(e, p) => format!("danni {} {p:+}%", e.of()),
            Effect::Healing(p) => format!("cure {p:+}%"),
            Effect::Thorns(p) => format!(
                "restituisce {} dei danni a chi colpisce da vicino",
                the_pct(p)
            ),
            Effect::ManaRegen(n) => format!("{n:+} MP a ogni turno"),
            Effect::LifeOnKill(p) => {
                format!("abbattendo un nemico recupera {} degli HP", the_pct(p))
            }
            Effect::ManaOnKill(n) => format!("abbattendo un nemico recupera {n} MP"),
            Effect::Opening(s, d) => format!("inizia con {} ({})", s.name(), turns_text(d)),
            Effect::Initiative(n) => format!("iniziativa di partenza {n:+}"),
            Effect::Tenacity(p) => signed(
                p,
                format!("subisce status {} in meno", the_pct(p)),
                format!("subisce status {} in più", the_pct(-p)),
            ),
            Effect::Potency(p) => format!("status inflitti {p:+}%"),
            Effect::Counter(p) => format!("{p}% di contrattaccare da vicino"),
            Effect::Double(p) => format!("{p}% di colpire due volte"),
            Effect::Guard(p) => signed(
                p,
                format!("danni fisici subiti -{p}%"),
                format!("danni fisici subiti +{}%", -p),
            ),
            Effect::Ward(p) => signed(
                p,
                format!("danni magici subiti -{p}%"),
                format!("danni magici subiti +{}%", -p),
            ),
            Effect::Reach(n) => format!("portata a distanza {n:+}"),
            Effect::Fortune(p) => format!("fortuna {p:+}%"),
            Effect::Slayer(k, p) => format!("danni contro {} {p:+}%", k.name()),
            Effect::LastStand(p) => format!("sotto un terzo degli HP danni {p:+}%"),
            Effect::Undying => "una volta per battaglia resiste a un colpo mortale".into(),
        }
    }

    /// Valore secondo il livello di qualità dell'oggetto e il grado (in %).
    pub fn scaled(self, tier: u8, pct: i32) -> Effect {
        use Effect::*;
        let t = tier as i32;
        // Percentuali che crescono col materiale.
        let f = |v: i32| {
            let x = v * (100 + 8 * t) / 100 * pct / 100;
            if v > 0 { x.max(1) } else { x.min(0) }
        };
        // Valori quasi fissi: crescono solo col grado.
        let g = |v: i32| {
            let x = v * pct / 100;
            if v > 0 { x.max(1) } else { x }
        };
        match self {
            OnHit(s, c, d) => OnHit(s, (c + 2 * t) * pct / 100, d),
            Drain(p) => Drain((p + t) * pct / 100),
            Regen(p) => Regen(g(p)),
            Crit(p) => Crit(f(p)),
            CritDmg(p) => CritDmg(f(p)),
            Pierce(p) => Pierce(f(p)),
            Might(p) => Might(f(p)),
            Spell(p) => Spell(f(p)),
            Boost(e, p) => Boost(e, f(p)),
            Healing(p) => Healing(f(p)),
            Thorns(p) => Thorns(f(p)),
            ManaRegen(p) => ManaRegen(f(p)),
            LifeOnKill(p) => LifeOnKill(g(p)),
            ManaOnKill(p) => ManaOnKill(f(p)),
            Initiative(p) => Initiative(g(p)),
            Tenacity(p) => Tenacity(f(p)),
            Potency(p) => Potency(f(p)),
            Counter(p) => Counter(f(p)),
            Double(p) => Double(g(p)),
            Guard(p) => Guard(g(p)),
            Ward(p) => Ward(g(p)),
            Fortune(p) => Fortune(f(p)),
            Slayer(k, p) => Slayer(k, f(p)),
            LastStand(p) => LastStand(f(p)),
            e => e,
        }
    }

    /// Due effetti che non possono stare insieme sullo stesso oggetto.
    pub fn same_kind(self, o: Effect) -> bool {
        match (self, o) {
            (Effect::Resist(a), Effect::Resist(b)) => a == b,
            (Effect::Immune(a), Effect::Immune(b)) => a == b,
            (Effect::Boost(a, _), Effect::Boost(b, _)) => a == b,
            (Effect::Slayer(a, _), Effect::Slayer(b, _)) => a == b,
            _ => std::mem::discriminant(&self) == std::mem::discriminant(&o),
        }
    }
}

/// Somma di tutto ciò che un'unità ha addosso o ha imparato: oggetti,
/// completi, gemme, talenti. Si calcola una volta alla creazione dell'unità.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Perks {
    pub on_hit: Vec<StatusEffect>,
    pub drain_pct: i32,
    pub attack_element: Option<Element>,
    pub resist: Vec<Element>,
    pub regen_pct: i32,
    pub immune: Vec<Status>,
    pub crit: i32,
    pub crit_dmg: i32,
    pub pierce: i32,
    pub might: i32,
    pub spell: i32,
    /// Per elemento, nell'ordine di `Element::ALL`.
    pub boost: [i32; 8],
    pub healing: i32,
    pub thorns: i32,
    pub mana_regen: i32,
    pub life_on_kill: i32,
    pub mana_on_kill: i32,
    pub opening: Vec<(Status, i32)>,
    pub initiative: i32,
    pub tenacity: i32,
    pub potency: i32,
    pub counter: i32,
    pub double: i32,
    pub guard: i32,
    pub ward: i32,
    pub reach: i32,
    pub fortune: i32,
    pub slayer: Vec<(Prey, i32)>,
    pub last_stand: i32,
    pub undying: bool,
}

impl Perks {
    pub fn add(&mut self, e: Effect) {
        match e {
            Effect::OnHit(status, chance, duration) => self.on_hit.push(StatusEffect {
                status,
                chance,
                duration,
            }),
            Effect::Drain(p) => self.drain_pct += p,
            Effect::Element(el) => {
                self.attack_element.get_or_insert(el);
            }
            Effect::Resist(el) => self.resist.push(el),
            Effect::Regen(p) => self.regen_pct += p,
            Effect::Immune(s) => self.immune.push(s),
            Effect::Crit(p) => self.crit += p,
            Effect::CritDmg(p) => self.crit_dmg += p,
            Effect::Pierce(p) => self.pierce += p,
            Effect::Might(p) => self.might += p,
            Effect::Spell(p) => self.spell += p,
            Effect::Boost(e, p) => self.boost[e as usize] += p,
            Effect::Healing(p) => self.healing += p,
            Effect::Thorns(p) => self.thorns += p,
            Effect::ManaRegen(p) => self.mana_regen += p,
            Effect::LifeOnKill(p) => self.life_on_kill += p,
            Effect::ManaOnKill(p) => self.mana_on_kill += p,
            Effect::Opening(s, d) => self.opening.push((s, d)),
            Effect::Initiative(p) => self.initiative += p,
            Effect::Tenacity(p) => self.tenacity += p,
            Effect::Potency(p) => self.potency += p,
            Effect::Counter(p) => self.counter += p,
            Effect::Double(p) => self.double += p,
            Effect::Guard(p) => self.guard += p,
            Effect::Ward(p) => self.ward += p,
            Effect::Reach(p) => self.reach += p,
            Effect::Fortune(p) => self.fortune += p,
            Effect::Slayer(k, p) => self.slayer.push((k, p)),
            Effect::LastStand(p) => self.last_stand += p,
            Effect::Undying => self.undying = true,
        }
    }

    /// Tetti: nessun accumulo rende un'unità intoccabile.
    pub fn cap(&mut self) {
        let c = |v: &mut i32, lo: i32, hi: i32| *v = (*v).clamp(lo, hi);
        c(&mut self.drain_pct, 0, 40);
        c(&mut self.regen_pct, -10, 12);
        c(&mut self.crit, 0, 60);
        c(&mut self.crit_dmg, 0, 150);
        c(&mut self.pierce, 0, 70);
        c(&mut self.might, -50, 70);
        c(&mut self.spell, -50, 70);
        for b in &mut self.boost {
            c(b, -50, 80);
        }
        c(&mut self.healing, -60, 80);
        c(&mut self.thorns, 0, 50);
        c(&mut self.mana_regen, -5, 15);
        c(&mut self.life_on_kill, 0, 40);
        c(&mut self.initiative, -40, 70);
        c(&mut self.tenacity, -50, 75);
        c(&mut self.potency, 0, 60);
        c(&mut self.counter, 0, 60);
        c(&mut self.double, 0, 50);
        c(&mut self.guard, -30, 35);
        c(&mut self.ward, -30, 35);
        c(&mut self.reach, 0, 2);
        c(&mut self.fortune, -50, 150);
        c(&mut self.last_stand, 0, 80);
    }
}

/// Statistiche non nulle, per i testi ("ATK +3, HP +10").
pub fn stats_text(s: &Stats) -> String {
    [
        ("ATK", s.atk),
        ("DEF", s.def),
        ("MAG", s.mag),
        ("RES", s.res),
        ("HP", s.max_hp),
        ("MP", s.max_mp),
        ("VEL", s.spd),
        ("MOV", s.mov),
        ("salto", s.jump),
        ("schivata", s.evade),
    ]
    .iter()
    .filter(|(_, v)| *v != 0)
    .map(|(n, v)| format!("{n} {v:+}"))
    .collect::<Vec<_>>()
    .join(", ")
}

// ------------------------------------------------------------------ basi

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Metal,
    Wood,
    Cloth,
    Leather,
    Jewel,
    Paper,
}

impl Family {
    /// Materiali dal più comune al più prezioso (uno per livello di qualità).
    pub fn materials(self) -> [&'static str; TIERS] {
        match self {
            Family::Metal => [
                "di bronzo",
                "di ferro",
                "d'acciaio",
                "d'argento runico",
                "d'oricalco",
                "di ferro stellare",
            ],
            Family::Wood => [
                "di frassino",
                "di tasso",
                "di quercia nera",
                "d'ebano",
                "di legno lunare",
                "di radice antica",
            ],
            Family::Cloth => [
                "di lino",
                "di lana",
                "di seta",
                "di seta lunare",
                "di filo d'ombra",
                "di tessuto astrale",
            ],
            Family::Leather => [
                "di cuoio grezzo",
                "di cuoio conciato",
                "di pelle di cervo",
                "di pelle di basilisco",
                "di pelle di viverna",
                "di scaglie di drago",
            ],
            Family::Jewel => [
                "di rame",
                "d'argento",
                "d'oro",
                "di platino",
                "di cristallo",
                "di stellite",
            ],
            Family::Paper => [
                "di papiro",
                "di pergamena",
                "di vello",
                "d'avorio",
                "di giada",
                "di luce fossile",
            ],
        }
    }
}

pub const TIERS: usize = 6;
/// Moltiplicatore delle statistiche per livello di qualità (in centesimi).
const TIER_PCT: [i32; TIERS] = [100, 150, 210, 280, 360, 450];

/// Livello di qualità del materiale per il livello di chi lascia l'oggetto.
pub fn tier_for_level(level: i32) -> u8 {
    match level {
        ..=4 => 0,
        5..=9 => 1,
        10..=17 => 2,
        18..=27 => 3,
        28..=39 => 4,
        _ => 5,
    }
}

pub struct Base {
    pub code: &'static str,
    pub noun: &'static str,
    /// Sostantivo femminile (per l'accordo degli aggettivi).
    pub fem: bool,
    pub slot: Slot,
    /// Classi che possono usarlo (vuoto = tutte).
    pub classes: &'static [Class],
    pub family: Family,
    /// Statistiche al primo livello di qualità.
    pub stats: Stats,
}

#[allow(clippy::too_many_arguments)]
const fn st(
    atk: i32,
    def: i32,
    mag: i32,
    res: i32,
    hp: i32,
    mp: i32,
    spd: i32,
    evade: i32,
) -> Stats {
    Stats {
        max_hp: hp,
        max_mp: mp,
        atk,
        def,
        mag,
        res,
        spd,
        mov: 0,
        jump: 0,
        evade,
    }
}

const fn mj(mov: i32, jump: i32) -> Stats {
    Stats {
        mov,
        jump,
        ..Stats::ZERO
    }
}

use Class::{
    Alchemist as Al, Arcanist as A, Ascetic as As, Bard as Bd, Berserker as Be, Bladedancer as Da,
    Chronomancer as Ch, Dragoon as Dr, Engineer as En, Geomancer as Ge, Mender as M,
    Necromancer as Ne, Oracle as Or, Runeblade as R, Scout as S, Shadowblade as Sh,
    Stormcaller as St, Summoner as Su, Vanguard as V, Warden as W,
};
use Family::*;
use Slot::{Accessory as Acc, Armor as Arm, Head, Weapon as Wpn};

macro_rules! base {
    ($code:literal, $noun:literal, $fem:literal, $slot:ident, [$($c:ident),*], $fam:ident, $stats:expr) => {
        Base { code: $code, noun: $noun, fem: $fem, slot: $slot, classes: &[$($c),*], family: $fam, stats: $stats }
    };
}

pub static BASES: [Base; 54] = [
    // Armi
    base!(
        "spa",
        "Spada",
        true,
        Wpn,
        [V, R, Sh, Da],
        Metal,
        st(3, 0, 0, 0, 0, 0, 0, 0)
    ),
    base!(
        "sgr",
        "Spadone",
        false,
        Wpn,
        [V, Be],
        Metal,
        st(5, 0, 0, 0, 0, 0, -1, 0)
    ),
    base!(
        "lan",
        "Lancia",
        true,
        Wpn,
        [V, W, Dr],
        Metal,
        st(4, 0, 0, 0, 0, 0, 0, 0)
    ),
    base!(
        "asc",
        "Ascia",
        true,
        Wpn,
        [V, W, Dr, Ge, Be, En],
        Metal,
        st(5, 0, 0, 0, 0, 0, 0, -3)
    ),
    base!(
        "maz",
        "Mazza",
        true,
        Wpn,
        [M, W, Ge, Al, As, En],
        Metal,
        st(3, 0, 0, 1, 0, 0, 0, 0)
    ),
    base!(
        "pug",
        "Pugnale",
        false,
        Wpn,
        [S, R, Sh, Bd, Da, Ch],
        Metal,
        st(2, 0, 0, 0, 0, 0, 0, 5)
    ),
    base!(
        "sci",
        "Sciabola",
        true,
        Wpn,
        [R, S, Sh, Da],
        Metal,
        st(3, 0, 1, 0, 0, 0, 0, 0)
    ),
    base!(
        "arc",
        "Arco corto",
        false,
        Wpn,
        [S, Bd, En],
        Wood,
        st(3, 0, 0, 0, 0, 0, 0, 0)
    ),
    base!(
        "arl",
        "Arco lungo",
        false,
        Wpn,
        [S],
        Wood,
        st(4, 0, 0, 0, 0, 0, 0, 0)
    ),
    base!(
        "bal",
        "Balestra",
        true,
        Wpn,
        [S, En],
        Wood,
        st(5, 0, 0, 0, 0, 0, -1, 0)
    ),
    base!(
        "bac",
        "Bacchetta",
        true,
        Wpn,
        [A, Al, Su, Ne, Ch, St, Or],
        Wood,
        st(0, 0, 3, 0, 0, 0, 0, 0)
    ),
    base!(
        "ver",
        "Verga",
        true,
        Wpn,
        [A, Su, Ne, Ch, St],
        Metal,
        st(0, 0, 4, 0, 0, 4, 0, 0)
    ),
    base!(
        "bas",
        "Bastone",
        false,
        Wpn,
        [M, A, W, Al, Ge, Su, Bd, As, Ne, Ch, St, Or],
        Wood,
        st(0, 0, 2, 2, 0, 0, 0, 0)
    ),
    base!(
        "lru",
        "Lama runica",
        true,
        Wpn,
        [R],
        Metal,
        st(3, 0, 2, 0, 0, 0, 0, 0)
    ),
    base!(
        "fla",
        "Flagello",
        false,
        Wpn,
        [W],
        Metal,
        st(4, 0, 1, 0, 0, 0, 0, 0)
    ),
    base!(
        "tom",
        "Tomo",
        false,
        Wpn,
        [A, M, Al, Su, Ne, Ch, St, Or],
        Paper,
        st(0, 0, 3, 1, 0, 6, 0, 0)
    ),
    // Corazze
    base!(
        "tun",
        "Tunica",
        true,
        Arm,
        [],
        Cloth,
        st(0, 0, 0, 0, 8, 0, 0, 0)
    ),
    base!(
        "ves",
        "Veste",
        true,
        Arm,
        [A, M, Bd, Al, Su, Ne, Ch, St, Or],
        Cloth,
        st(0, 0, 0, 2, 0, 5, 0, 0)
    ),
    base!(
        "sai",
        "Saio",
        false,
        Arm,
        [M, W, Ge, Al, Su, As, Ne, Ch, Or],
        Cloth,
        st(0, 0, 0, 2, 5, 0, 0, 0)
    ),
    base!(
        "giu",
        "Giubba",
        true,
        Arm,
        [S, R, V, Sh, Bd, Al, Ge, As, Da, Be, En, St],
        Leather,
        st(0, 1, 0, 0, 5, 0, 0, 0)
    ),
    base!(
        "gia",
        "Giaco",
        false,
        Arm,
        [S, R, Sh, Bd, As, Da, En],
        Leather,
        st(0, 2, 0, 0, 0, 0, 0, 3)
    ),
    base!(
        "usb",
        "Usbergo",
        false,
        Arm,
        [V, R, W, Dr, Ge],
        Metal,
        st(0, 3, 0, 0, 0, 0, 0, 0)
    ),
    base!(
        "bri",
        "Brigantina",
        true,
        Arm,
        [V, S, R, Dr, Sh, Be, En],
        Metal,
        st(0, 3, 0, 0, 4, 0, 0, 0)
    ),
    base!(
        "cpi",
        "Corazza",
        true,
        Arm,
        [V, W, Dr],
        Metal,
        st(0, 5, 0, 0, 0, 0, -1, 0)
    ),
    // Copricapi
    base!(
        "elm",
        "Elmo",
        false,
        Head,
        [V, W, R, Dr, Ge, Be, En],
        Metal,
        st(0, 2, 0, 0, 4, 0, 0, 0)
    ),
    base!(
        "bar",
        "Barbuta",
        true,
        Head,
        [V, W, Dr],
        Metal,
        st(0, 3, 0, 0, 0, 0, 0, -2)
    ),
    base!(
        "cpc",
        "Cappuccio",
        false,
        Head,
        [S, M, A, Sh, Bd, Al, Ge, As, Ne, Ch, Da, St, Or],
        Cloth,
        st(0, 0, 0, 1, 0, 0, 0, 2)
    ),
    base!(
        "cpl",
        "Cappello",
        false,
        Head,
        [A, M, Bd, Al, Su, Ne, Ch, St, Or],
        Cloth,
        st(0, 0, 1, 0, 0, 4, 0, 0)
    ),
    base!(
        "cer",
        "Cerchietto",
        false,
        Head,
        [],
        Jewel,
        st(0, 0, 1, 1, 0, 0, 0, 0)
    ),
    base!(
        "ben",
        "Benda",
        true,
        Head,
        [],
        Cloth,
        st(0, 0, 0, 0, 3, 0, 0, 2)
    ),
    // Accessori
    base!(
        "ane",
        "Anello",
        false,
        Acc,
        [],
        Jewel,
        st(1, 0, 1, 0, 0, 0, 0, 0)
    ),
    base!(
        "amu",
        "Amuleto",
        false,
        Acc,
        [],
        Jewel,
        st(0, 0, 0, 2, 0, 0, 0, 0)
    ),
    base!(
        "cin",
        "Cintura",
        true,
        Acc,
        [],
        Leather,
        st(0, 0, 0, 0, 6, 0, 0, 0)
    ),
    base!(
        "brc",
        "Bracciale",
        false,
        Acc,
        [],
        Jewel,
        st(1, 1, 0, 0, 0, 0, 0, 0)
    ),
    base!(
        "man",
        "Mantello",
        false,
        Acc,
        [],
        Cloth,
        st(0, 0, 0, 1, 0, 0, 0, 3)
    ),
    base!(
        "spl",
        "Spilla",
        true,
        Acc,
        [],
        Jewel,
        st(0, 0, 0, 0, 0, 5, 0, 0)
    ),
    base!(
        "tal",
        "Talismano",
        false,
        Acc,
        [],
        Jewel,
        st(0, 0, 0, 1, 4, 0, 0, 0)
    ),
    // Seconda serie
    base!(
        "tir",
        "Tirapugni",
        false,
        Wpn,
        [As],
        Metal,
        st(3, 0, 0, 0, 0, 0, 0, 3)
    ),
    base!(
        "fac",
        "Falce",
        true,
        Wpn,
        [Ne, Be],
        Metal,
        st(4, 0, 2, 0, 0, 0, 0, -2)
    ),
    base!(
        "clx",
        "Clessidra",
        true,
        Wpn,
        [Ch, Or],
        Jewel,
        st(0, 0, 3, 0, 0, 5, 0, 0)
    ),
    base!(
        "ven",
        "Ventaglio",
        false,
        Wpn,
        [Da, Bd, St],
        Metal,
        st(3, 0, 1, 0, 0, 0, 0, 4)
    ),
    base!(
        "ama",
        "Bipenne",
        true,
        Wpn,
        [Be, V],
        Metal,
        st(6, -1, 0, 0, 0, 0, 0, -4)
    ),
    base!(
        "spf",
        "Sputafuoco",
        false,
        Wpn,
        [En],
        Metal,
        st(5, 0, 0, 0, 0, 0, 0, -2)
    ),
    base!(
        "sfe",
        "Sfera",
        true,
        Wpn,
        [Or, Ne, St, Su],
        Jewel,
        st(0, 0, 3, 2, 0, 0, 0, 0)
    ),
    base!(
        "tri",
        "Tridente",
        false,
        Wpn,
        [St, W, Dr],
        Metal,
        st(2, 0, 3, 0, 0, 0, 0, 0)
    ),
    base!(
        "gre",
        "Grembiule",
        false,
        Arm,
        [En, Al, Ge],
        Leather,
        st(0, 2, 0, 1, 4, 0, 0, 0)
    ),
    base!(
        "csc",
        "Casacca",
        true,
        Arm,
        [As, Da, Sh, St],
        Cloth,
        st(0, 1, 0, 1, 0, 0, 0, 5)
    ),
    base!(
        "mas",
        "Maschera",
        true,
        Head,
        [Ne, Da, Be, Sh],
        Jewel,
        st(1, 0, 1, 0, 0, 0, 0, 2)
    ),
    base!(
        "tia",
        "Diadema",
        false,
        Head,
        [Or, Ch, Su, M, A],
        Jewel,
        st(0, 0, 2, 0, 0, 3, 0, 0)
    ),
    base!(
        "emt",
        "Elmetto",
        false,
        Head,
        [En, As, Be, V],
        Metal,
        st(0, 1, 0, 0, 6, 0, 0, 0)
    ),
    base!(
        "orc",
        "Orecchino",
        false,
        Acc,
        [],
        Jewel,
        st(0, 0, 0, 0, 0, 3, 0, 2)
    ),
    base!(
        "sct",
        "Scudo",
        false,
        Acc,
        [V, W, Dr, Ge],
        Metal,
        st(0, 3, 0, 1, 0, 0, 0, 0)
    ),
    base!(
        "gua",
        "Guanto",
        false,
        Acc,
        [],
        Leather,
        st(2, 0, 0, 0, 0, 0, 0, 0)
    ),
    base!(
        "col",
        "Collana",
        true,
        Acc,
        [],
        Jewel,
        st(0, 0, 1, 0, 3, 0, 0, 0)
    ),
];

pub fn base_index(code: &str) -> Option<u8> {
    BASES.iter().position(|b| b.code == code).map(|i| i as u8)
}

impl Base {
    pub fn usable_by(&self, class: Class) -> bool {
        self.classes.is_empty() || self.classes.contains(&class)
    }
}

// ------------------------------------------------------------------ affissi

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Aggettivo dopo il materiale (maschile, femminile).
    Prefix(&'static str, &'static str),
    /// Complemento invariabile ("del Lupo").
    Suffix(&'static str),
}

pub struct Affix {
    pub code: &'static str,
    pub form: Form,
    /// Slot su cui può comparire.
    pub slots: &'static [Slot],
    /// Statistiche al primo livello di qualità (HP, MP e statistiche principali crescono col materiale).
    pub stats: Stats,
    pub effect: Option<Effect>,
    /// Rarità minima.
    pub min: Rarity,
}

const ANY: &[Slot] = &[Wpn, Arm, Head, Acc];
const WPN: &[Slot] = &[Wpn];
const DEF: &[Slot] = &[Arm, Head, Acc];
const HA: &[Slot] = &[Head, Acc];
const WA: &[Slot] = &[Wpn, Acc];

macro_rules! affix {
    ($code:literal, pre($m:literal, $f:literal), $slots:expr, $stats:expr, $eff:expr, $min:ident) => {
        Affix {
            code: $code,
            form: Form::Prefix($m, $f),
            slots: $slots,
            stats: $stats,
            effect: $eff,
            min: Rarity::$min,
        }
    };
    ($code:literal, suf($s:literal), $slots:expr, $stats:expr, $eff:expr, $min:ident) => {
        Affix {
            code: $code,
            form: Form::Suffix($s),
            slots: $slots,
            stats: $stats,
            effect: $eff,
            min: Rarity::$min,
        }
    };
}

const Z: Stats = Stats::ZERO;
use Effect as E;
use Element as El;

pub static AFFIXES: [Affix; 102] = [
    // Aggettivi: statistiche
    affix!(
        "aff",
        pre("affilato", "affilata"),
        WPN,
        st(2, 0, 0, 0, 0, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "pes",
        pre("pesante", "pesante"),
        WPN,
        st(3, 0, 0, 0, 0, 0, -1, 0),
        None,
        Uncommon
    ),
    affix!(
        "arc",
        pre("arcano", "arcana"),
        &[Wpn, Head, Acc],
        st(0, 0, 2, 0, 0, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "rob",
        pre("robusto", "robusta"),
        DEF,
        st(0, 0, 0, 0, 6, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "sal",
        pre("saldo", "salda"),
        &[Arm, Head],
        st(0, 2, 0, 0, 0, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "ben",
        pre("benedetto", "benedetta"),
        DEF,
        st(0, 0, 0, 2, 0, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "mis",
        pre("mistico", "mistica"),
        ANY,
        st(0, 0, 0, 0, 0, 5, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "rap",
        pre("rapido", "rapida"),
        &[Wpn, Head, Acc],
        st(0, 0, 0, 0, 0, 0, 1, 0),
        None,
        Rare
    ),
    affix!(
        "sfu",
        pre("sfuggente", "sfuggente"),
        DEF,
        st(0, 0, 0, 0, 0, 0, 0, 6),
        None,
        Uncommon
    ),
    affix!(
        "equ",
        pre("equilibrato", "equilibrata"),
        WPN,
        st(1, 1, 1, 1, 0, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "ant",
        pre("antico", "antica"),
        ANY,
        st(1, 1, 1, 1, 4, 2, 0, 0),
        None,
        Epic
    ),
    // Aggettivi: effetti
    affix!(
        "ven",
        pre("velenoso", "velenosa"),
        WPN,
        Z,
        Some(E::OnHit(Status::Poison, 20, 3)),
        Uncommon
    ),
    affix!(
        "vam",
        pre("vampirico", "vampirica"),
        WPN,
        Z,
        Some(E::Drain(15)),
        Rare
    ),
    affix!(
        "fia",
        pre("fiammeggiante", "fiammeggiante"),
        WPN,
        Z,
        Some(E::Element(Element::Fire)),
        Uncommon
    ),
    affix!(
        "gel",
        pre("gelido", "gelida"),
        WPN,
        Z,
        Some(E::Element(Element::Ice)),
        Uncommon
    ),
    affix!(
        "fol",
        pre("folgorante", "folgorante"),
        WPN,
        Z,
        Some(E::Element(Element::Thunder)),
        Uncommon
    ),
    affix!(
        "sac",
        pre("sacro", "sacra"),
        WPN,
        Z,
        Some(E::Element(Element::Holy)),
        Rare
    ),
    affix!(
        "rig",
        pre("rigenerante", "rigenerante"),
        DEF,
        Z,
        Some(E::Regen(4)),
        Rare
    ),
    // Complementi: statistiche
    affix!(
        "lup",
        suf("del Lupo"),
        ANY,
        st(2, 0, 0, 0, 4, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "ors",
        suf("dell'Orso"),
        DEF,
        st(0, 1, 0, 0, 8, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "vol",
        suf("della Volpe"),
        ANY,
        st(0, 0, 0, 0, 0, 0, 1, 4),
        None,
        Rare
    ),
    affix!(
        "guf",
        suf("del Gufo"),
        ANY,
        st(0, 0, 2, 0, 0, 4, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "que",
        suf("della Quercia"),
        DEF,
        st(0, 2, 0, 2, 0, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "fal",
        suf("del Falco"),
        &[Wpn, Acc],
        st(1, 0, 0, 0, 0, 0, 1, 0),
        None,
        Rare
    ),
    affix!(
        "ser",
        suf("della Serpe"),
        WPN,
        st(1, 0, 0, 0, 0, 0, 0, 3),
        None,
        Uncommon
    ),
    affix!("via", suf("del Viandante"), HA, mj(1, 0), None, Epic),
    affix!("stm", suf("dello Stambecco"), HA, mj(0, 1), None, Rare),
    affix!(
        "fen",
        suf("della Fenice"),
        DEF,
        st(0, 0, 0, 1, 5, 0, 0, 0),
        Some(E::Regen(3)),
        Epic
    ),
    // Complementi: resistenze e immunità
    affix!(
        "slm",
        suf("della Salamandra"),
        DEF,
        Z,
        Some(E::Resist(Element::Fire)),
        Uncommon
    ),
    affix!(
        "brn",
        suf("della Brina"),
        DEF,
        Z,
        Some(E::Resist(Element::Ice)),
        Uncommon
    ),
    affix!(
        "tmp",
        suf("della Tempesta"),
        DEF,
        Z,
        Some(E::Resist(Element::Thunder)),
        Uncommon
    ),
    affix!(
        "alb",
        suf("dell'Alba"),
        DEF,
        Z,
        Some(E::Resist(Element::Holy)),
        Rare
    ),
    affix!(
        "veg",
        suf("della Veglia"),
        HA,
        Z,
        Some(E::Immune(Status::Sleep)),
        Rare
    ),
    affix!(
        "voc",
        suf("della Voce"),
        HA,
        Z,
        Some(E::Immune(Status::Silence)),
        Rare
    ),
    affix!(
        "pur",
        suf("della Purezza"),
        DEF,
        Z,
        Some(E::Immune(Status::Poison)),
        Rare
    ),
    // Complementi: effetti al colpo
    affix!(
        "rov",
        suf("dei Rovi"),
        WPN,
        Z,
        Some(E::OnHit(Status::Root, 15, 2)),
        Rare
    ),
    affix!(
        "son",
        suf("del Sonno"),
        WPN,
        Z,
        Some(E::OnHit(Status::Sleep, 10, 2)),
        Epic
    ),
    affix!(
        "sil",
        suf("del Silenzio"),
        WPN,
        Z,
        Some(E::OnHit(Status::Silence, 15, 2)),
        Rare
    ),
    affix!(
        "gls",
        suf("del Gelo"),
        WPN,
        Z,
        Some(E::OnHit(Status::Slow, 20, 3)),
        Uncommon
    ),
    // Seconda serie: aggettivi
    affix!(
        "cru",
        pre("crudele", "crudele"),
        WPN,
        Z,
        Some(E::Crit(6)),
        Uncommon
    ),
    affix!(
        "fer",
        pre("feroce", "feroce"),
        WPN,
        Z,
        Some(E::CritDmg(20)),
        Rare
    ),
    affix!(
        "pen",
        pre("penetrante", "penetrante"),
        WPN,
        Z,
        Some(E::Pierce(12)),
        Uncommon
    ),
    affix!(
        "bel",
        pre("bellicoso", "bellicosa"),
        WPN,
        Z,
        Some(E::Might(6)),
        Rare
    ),
    affix!(
        "inc",
        pre("incantato", "incantata"),
        &[Wpn, Head, Acc],
        Z,
        Some(E::Spell(6)),
        Rare
    ),
    affix!(
        "ard",
        pre("ardente", "ardente"),
        WA,
        Z,
        Some(E::Boost(El::Fire, 10)),
        Uncommon
    ),
    affix!(
        "bru",
        pre("brumale", "brumale"),
        WA,
        Z,
        Some(E::Boost(El::Ice, 10)),
        Uncommon
    ),
    affix!(
        "ton",
        pre("tonante", "tonante"),
        WA,
        Z,
        Some(E::Boost(El::Thunder, 10)),
        Uncommon
    ),
    affix!(
        "lum",
        pre("luminoso", "luminosa"),
        WA,
        Z,
        Some(E::Boost(El::Holy, 10)),
        Uncommon
    ),
    affix!(
        "ond",
        pre("ondoso", "ondosa"),
        WA,
        Z,
        Some(E::Boost(El::Water, 10)),
        Uncommon
    ),
    affix!(
        "ter",
        pre("terrestre", "terrestre"),
        WA,
        Z,
        Some(E::Boost(El::Earth, 10)),
        Uncommon
    ),
    affix!(
        "aer",
        pre("arioso", "ariosa"),
        WA,
        Z,
        Some(E::Boost(El::Wind, 10)),
        Uncommon
    ),
    affix!(
        "ten",
        pre("tenebroso", "tenebrosa"),
        WA,
        Z,
        Some(E::Boost(El::Dark, 10)),
        Uncommon
    ),
    affix!(
        "mrn",
        pre("marino", "marina"),
        WPN,
        Z,
        Some(E::Element(El::Water)),
        Uncommon
    ),
    affix!(
        "tel",
        pre("tellurico", "tellurica"),
        WPN,
        Z,
        Some(E::Element(El::Earth)),
        Uncommon
    ),
    affix!(
        "tur",
        pre("turbinante", "turbinante"),
        WPN,
        Z,
        Some(E::Element(El::Wind)),
        Uncommon
    ),
    affix!(
        "not",
        pre("notturno", "notturna"),
        WPN,
        Z,
        Some(E::Element(El::Dark)),
        Rare
    ),
    affix!(
        "pie",
        pre("pietoso", "pietosa"),
        WA,
        Z,
        Some(E::Healing(8)),
        Uncommon
    ),
    affix!(
        "spi",
        pre("spinoso", "spinosa"),
        DEF,
        Z,
        Some(E::Thorns(8)),
        Uncommon
    ),
    affix!(
        "cor",
        pre("corazzato", "corazzata"),
        &[Arm, Head],
        Z,
        Some(E::Guard(5)),
        Rare
    ),
    affix!(
        "sch",
        pre("schermato", "schermata"),
        DEF,
        Z,
        Some(E::Ward(5)),
        Rare
    ),
    affix!(
        "ftn",
        pre("fortunato", "fortunata"),
        HA,
        Z,
        Some(E::Fortune(10)),
        Uncommon
    ),
    affix!(
        "ost",
        pre("ostinato", "ostinata"),
        DEF,
        Z,
        Some(E::Tenacity(12)),
        Uncommon
    ),
    affix!(
        "dis",
        pre("disperato", "disperata"),
        ANY,
        Z,
        Some(E::LastStand(15)),
        Rare
    ),
    affix!(
        "gml",
        pre("gemello", "gemella"),
        WPN,
        Z,
        Some(E::Double(10)),
        Epic
    ),
    affix!(
        "tit",
        pre("titanico", "titanica"),
        &[Arm, Acc],
        st(0, 0, 0, 0, 14, 0, 0, 0),
        None,
        Epic
    ),
    affix!(
        "sap",
        pre("sapiente", "sapiente"),
        &[Head, Acc],
        st(0, 0, 1, 1, 0, 4, 0, 0),
        None,
        Rare
    ),
    // Seconda serie: complementi
    affix!(
        "sor",
        suf("della Sorgente"),
        HA,
        Z,
        Some(E::ManaRegen(2)),
        Rare
    ),
    affix!(
        "car",
        suf("del Carnefice"),
        WPN,
        Z,
        Some(E::LifeOnKill(12)),
        Rare
    ),
    affix!(
        "div",
        suf("del Divoratore"),
        WPN,
        Z,
        Some(E::ManaOnKill(6)),
        Uncommon
    ),
    affix!(
        "rup",
        suf("della Rupe"),
        DEF,
        Z,
        Some(E::Resist(El::Earth)),
        Uncommon
    ),
    affix!(
        "abi",
        suf("dell'Abisso"),
        DEF,
        Z,
        Some(E::Resist(El::Water)),
        Uncommon
    ),
    affix!(
        "cie",
        suf("dei Cieli"),
        DEF,
        Z,
        Some(E::Resist(El::Wind)),
        Uncommon
    ),
    affix!(
        "ecl",
        suf("dell'Eclissi"),
        DEF,
        Z,
        Some(E::Resist(El::Dark)),
        Rare
    ),
    affix!(
        "ris",
        suf("della Risposta"),
        DEF,
        Z,
        Some(E::Counter(12)),
        Rare
    ),
    affix!(
        "lam",
        suf("del Lampo"),
        ANY,
        Z,
        Some(E::Initiative(12)),
        Uncommon
    ),
    affix!("ori", suf("dell'Orizzonte"), WA, Z, Some(E::Reach(1)), Epic),
    affix!("con", suf("del Contagio"), WA, Z, Some(E::Potency(8)), Rare),
    affix!(
        "mar",
        suf("del Marchio"),
        WPN,
        Z,
        Some(E::OnHit(Status::Marked, 15, 2)),
        Rare
    ),
    affix!(
        "bre",
        suf("della Breccia"),
        WPN,
        Z,
        Some(E::OnHit(Status::Broken, 12, 2)),
        Rare
    ),
    affix!(
        "ust",
        suf("della Brace"),
        WPN,
        Z,
        Some(E::OnHit(Status::Burn, 20, 3)),
        Uncommon
    ),
    affix!(
        "cec",
        suf("della Notte Cieca"),
        WPN,
        Z,
        Some(E::OnHit(Status::Blind, 12, 2)),
        Rare
    ),
    affix!(
        "mal",
        suf("del Maleficio"),
        WPN,
        Z,
        Some(E::OnHit(Status::Blight, 15, 3)),
        Rare
    ),
    affix!(
        "plu",
        suf("della Pioggia"),
        WPN,
        Z,
        Some(E::OnHit(Status::Wet, 30, 3)),
        Uncommon
    ),
    affix!(
        "fre",
        suf("della Fretta"),
        HA,
        Z,
        Some(E::Opening(Status::Haste, 1)),
        Epic
    ),
    affix!(
        "egi",
        suf("dell'Egida"),
        DEF,
        Z,
        Some(E::Opening(Status::Aegis, 2)),
        Rare
    ),
    affix!(
        "vel",
        suf("del Velo"),
        DEF,
        Z,
        Some(E::Opening(Status::Veil, 2)),
        Rare
    ),
    affix!(
        "omb",
        suf("dell'Ombra"),
        DEF,
        Z,
        Some(E::Opening(Status::Shadow, 1)),
        Epic
    ),
    affix!(
        "rog",
        suf("del Rogo Spento"),
        DEF,
        Z,
        Some(E::Immune(Status::Burn)),
        Uncommon
    ),
    affix!(
        "vis",
        suf("della Vista Chiara"),
        HA,
        Z,
        Some(E::Immune(Status::Blind)),
        Rare
    ),
    affix!(
        "dsg",
        suf("del Disgelo"),
        DEF,
        Z,
        Some(E::Immune(Status::Frozen)),
        Rare
    ),
    affix!(
        "dom",
        suf("del Domani"),
        HA,
        Z,
        Some(E::Immune(Status::Doom)),
        Epic
    ),
    affix!(
        "pas",
        suf("del Passo Libero"),
        DEF,
        Z,
        Some(E::Immune(Status::Root)),
        Uncommon
    ),
    affix!(
        "les",
        suf("del Passo Lesto"),
        DEF,
        Z,
        Some(E::Immune(Status::Slow)),
        Rare
    ),
    affix!(
        "cct",
        suf("del Cacciatore di Corazze"),
        WA,
        Z,
        Some(E::Slayer(Prey::Heavy, 12)),
        Uncommon
    ),
    affix!(
        "cmg",
        suf("del Cacciatore di Maghi"),
        WA,
        Z,
        Some(E::Slayer(Prey::Caster, 12)),
        Uncommon
    ),
    affix!(
        "csm",
        suf("dell'Eretico"),
        WA,
        Z,
        Some(E::Slayer(Prey::Healer, 14)),
        Rare
    ),
    affix!(
        "cvl",
        suf("dell'Uccellatore"),
        WA,
        Z,
        Some(E::Slayer(Prey::Swift, 12)),
        Rare
    ),
    affix!(
        "cgn",
        suf("dell'Ammazzagiganti"),
        WA,
        Z,
        Some(E::Slayer(Prey::Elder, 14)),
        Rare
    ),
    affix!(
        "cin",
        suf("del Cinghiale"),
        &[Arm, Acc],
        st(1, 1, 0, 0, 6, 0, 0, 0),
        None,
        Uncommon
    ),
    affix!(
        "cig",
        suf("del Cigno"),
        DEF,
        st(0, 0, 1, 1, 0, 3, 0, 2),
        None,
        Uncommon
    ),
    affix!(
        "grf",
        suf("del Grifone"),
        ANY,
        st(2, 0, 2, 0, 0, 0, 0, 0),
        None,
        Rare
    ),
    affix!(
        "drg",
        suf("del Drago"),
        ANY,
        st(2, 2, 0, 0, 8, 0, 0, 0),
        None,
        Epic
    ),
];

fn affix_index(code: &str) -> Option<u8> {
    AFFIXES.iter().position(|a| a.code == code).map(|i| i as u8)
}

// ------------------------------------------------------------------ leggendari

pub struct Legend {
    pub code: &'static str,
    pub name: &'static str,
    pub base: &'static str,
    /// Statistiche in più rispetto alla base (crescono col materiale).
    pub stats: Stats,
    pub effects: &'static [Effect],
    pub teaches: Option<AbilityId>,
    pub lore: &'static str,
}

macro_rules! legend {
    ($code:literal, $name:literal, $base:literal, $stats:expr, [$($e:expr),*], $teach:expr, $lore:literal) => {
        Legend { code: $code, name: $name, base: $base, stats: $stats, effects: &[$($e),*], teaches: $teach, lore: $lore }
    };
}

use AbilityId as Ab;

pub static LEGENDS: [Legend; 41] = [
    legend!(
        "alba",
        "Lama dell'Alba",
        "spa",
        st(4, 0, 0, 2, 0, 0, 0, 0),
        [E::Element(Element::Holy), E::Regen(4)],
        None,
        "Forgiata il giorno in cui fu scritto il Patto."
    ),
    legend!(
        "zanna",
        "Zanna di Velmara",
        "pug",
        st(3, 0, 0, 0, 0, 0, 1, 6),
        [E::OnHit(Status::Poison, 35, 3)],
        Some(Ab::VenomDart),
        "Un dente di serpe incastonato nell'argento."
    ),
    legend!(
        "bastione",
        "Bastione dei Custodi",
        "cpi",
        st(0, 4, 0, 3, 10, 0, 0, 0),
        [E::Immune(Status::Sleep), E::Resist(Element::Holy)],
        None,
        "Ha retto la Sala dei Custodi per tre assedi."
    ),
    legend!(
        "sigillo",
        "Sigillo del Patto",
        "amu",
        st(0, 0, 0, 3, 0, 8, 0, 0),
        [E::Immune(Status::Silence), E::Immune(Status::Sleep)],
        None,
        "Chi lo porta non può essere zittito."
    ),
    legend!(
        "brace",
        "Arco di Brace",
        "arl",
        st(3, 0, 0, 0, 0, 0, 0, 0),
        [E::Element(Element::Fire)],
        Some(Ab::Volley),
        "Le frecce si accendono appena lasciano la corda."
    ),
    legend!(
        "nevi",
        "Verga delle Nevi Eterne",
        "ver",
        st(0, 0, 5, 0, 0, 0, 0, 0),
        [E::Element(Element::Ice), E::OnHit(Status::Slow, 30, 3)],
        Some(Ab::Frost),
        "Non si è mai sciolta, nemmeno a Bocca di Brace."
    ),
    legend!(
        "tuono",
        "Tuono di Nebbiaforte",
        "fla",
        st(4, 0, 1, 0, 0, 0, 0, 0),
        [E::Element(Element::Thunder), E::OnHit(Status::Root, 20, 2)],
        Some(Ab::Chains),
        "Ogni colpo rimbomba come la palude in tempesta."
    ),
    legend!(
        "radici",
        "Corona di Radici",
        "cer",
        st(0, 0, 2, 2, 0, 0, 0, 0),
        [E::Regen(6), E::Immune(Status::Poison)],
        None,
        "Germoglia ancora, a ogni primavera."
    ),
    legend!(
        "grigio",
        "Mantello del Viandante Grigio",
        "man",
        st(0, 0, 0, 0, 0, 0, 1, 8),
        [E::Resist(Element::Ice)],
        None,
        "Appartenne a chi attraversò Velmara senza mai fermarsi."
    ),
    legend!(
        "sorgente",
        "Veste della Sorgente",
        "ves",
        st(0, 0, 2, 3, 0, 10, 0, 0),
        [E::Regen(4)],
        Some(Ab::GreatMend),
        "Tessuta con l'acqua della sorgente di Lunaverde."
    ),
    legend!(
        "fauce",
        "Fauce del Vulcano",
        "asc",
        st(6, 0, 0, 0, 0, 0, 0, 0),
        [E::Element(Element::Fire), E::Drain(20)],
        None,
        "Ancora calda dalle forge della Cenere."
    ),
    legend!(
        "cielo",
        "Elmo del Cielo Spezzato",
        "elm",
        st(0, 3, 0, 0, 8, 0, 0, 0),
        [E::Resist(Element::Thunder)],
        None,
        "Una crepa lo attraversa: il fulmine che lo colpì non l'ha piegato."
    ),
    legend!(
        "eco",
        "Eco di Varen",
        "lru",
        st(3, 0, 3, 0, 0, 0, 0, 0),
        [E::Drain(15), E::OnHit(Status::Silence, 20, 2)],
        Some(Ab::DrainBlade),
        "La lama dell'ultimo Custode caduto."
    ),
    legend!(
        "lunaverde",
        "Anello di Lunaverde",
        "ane",
        st(2, 0, 2, 0, 0, 0, 1, 0),
        [],
        None,
        "Un semplice anello di campagna che non perde mai lucentezza."
    ),
    legend!(
        "sabbie",
        "Cintura delle Sabbie",
        "cin",
        st(0, 0, 0, 0, 10, 0, 0, 0),
        [E::Resist(Element::Fire), E::Immune(Status::Poison)],
        None,
        "Dono dei carovanieri di Sabbiarossa."
    ),
    legend!(
        "cenere",
        "Grimorio della Cenere",
        "tom",
        st(0, 0, 5, 0, 0, 8, 0, 0),
        [E::Element(Element::Fire)],
        Some(Ab::Inferno),
        "Le sue pagine bruciano senza consumarsi."
    ),
    legend!(
        "notte",
        "Falce della Notte Lunga",
        "fac",
        st(4, 0, 3, 0, 0, 0, 0, 0),
        [E::Boost(El::Dark, 25), E::LifeOnKill(15)],
        None,
        "Miete anche le stelle, dicono i Negromanti."
    ),
    legend!(
        "ore",
        "Clessidra delle Ore Perdute",
        "clx",
        st(0, 0, 5, 0, 0, 8, 0, 0),
        [E::Initiative(25), E::ManaRegen(3)],
        Some(Ab::Quicken),
        "La sabbia scorre verso l'alto quando nessuno guarda."
    ),
    legend!(
        "urlo",
        "Urlo di Karrag",
        "ama",
        st(7, 0, 0, 0, 0, 0, 0, 0),
        [E::Might(12), E::LastStand(25)],
        Some(Ab::WarCry),
        "Chi la impugna sente ancora la voce del vecchio capo."
    ),
    legend!(
        "mille",
        "Ventaglio delle Mille Braci",
        "ven",
        st(4, 0, 2, 0, 0, 0, 0, 0),
        [E::Boost(El::Fire, 20), E::Double(15)],
        None,
        "Ogni stecca è una lama, ogni lama una scintilla."
    ),
    legend!(
        "muto",
        "Pugno del Monaco Muto",
        "tir",
        st(4, 0, 0, 0, 0, 0, 0, 4),
        [E::Double(20), E::OnHit(Status::Silence, 20, 2)],
        None,
        "Fece voto di silenzio e lo impose agli altri."
    ),
    legend!(
        "maree",
        "Tridente delle Maree",
        "tri",
        st(2, 0, 4, 0, 0, 0, 0, 0),
        [E::Element(El::Water), E::Boost(El::Water, 25)],
        Some(Ab::Wave),
        "Sa di sale anche a mille leghe dal mare."
    ),
    legend!(
        "sibilla",
        "Occhio di Sibilla",
        "sfe",
        st(0, 0, 4, 3, 0, 0, 0, 0),
        [E::Crit(10), E::Immune(Status::Blind)],
        None,
        "Vede il colpo prima che parta."
    ),
    legend!(
        "voce",
        "Voce di Ferro",
        "spf",
        st(6, 0, 0, 0, 0, 0, 0, 0),
        [E::Pierce(30), E::Reach(1)],
        None,
        "Parla poco, si sente lontano."
    ),
    legend!(
        "specchio",
        "Scudo dello Specchio",
        "sct",
        st(0, 4, 0, 3, 0, 0, 0, 0),
        [E::Ward(12), E::Thorns(15)],
        None,
        "Rimanda al mittente."
    ),
    legend!(
        "senzavolto",
        "Maschera Senzavolto",
        "mas",
        st(2, 0, 2, 0, 0, 0, 0, 5),
        [E::Opening(Status::Shadow, 2), E::Crit(8)],
        None,
        "Ysolde la portò finché dimenticò il proprio viso."
    ),
    legend!(
        "eclissi",
        "Diadema dell'Eclissi",
        "tia",
        st(0, 0, 3, 0, 0, 8, 0, 0),
        [E::Boost(El::Dark, 15), E::Boost(El::Holy, 15)],
        None,
        "Metà luce, metà ombra, nessuna delle due vince."
    ),
    legend!(
        "fermo",
        "Casacca del Vento Fermo",
        "csc",
        st(0, 2, 0, 0, 0, 0, 0, 8),
        [E::Resist(El::Wind), E::Initiative(20)],
        None,
        "Non si muove una piega, neppure nella bufera."
    ),
    legend!(
        "montagna",
        "Cuore di Montagna",
        "amu",
        st(0, 3, 0, 0, 12, 0, 0, 0),
        [E::Resist(El::Earth), E::Guard(8)],
        None,
        "Batte una volta al secolo."
    ),
    legend!(
        "fame",
        "Anello della Fame",
        "ane",
        st(2, 0, 2, 0, 0, 0, 0, 0),
        [E::Drain(12), E::ManaOnKill(8)],
        None,
        "Non è mai sazio."
    ),
    legend!(
        "artefice",
        "Elmetto del Mastro Artefice",
        "emt",
        st(0, 2, 0, 0, 8, 0, 0, 0),
        [E::Fortune(20), E::Pierce(10)],
        None,
        "Pieno di tacche: una per ogni invenzione esplosa."
    ),
    legend!(
        "stelle",
        "Guanto del Ladro di Stelle",
        "gua",
        st(3, 0, 0, 0, 0, 0, 0, 3),
        [E::Fortune(25), E::Crit(6)],
        None,
        "Le dita brillano ancora un poco."
    ),
    legend!(
        "sirena",
        "Orecchino della Sirena",
        "orc",
        st(0, 0, 2, 0, 0, 8, 0, 0),
        [E::Healing(15), E::Immune(Status::Silence)],
        None,
        "Chi lo indossa sente cantare il fondale."
    ),
    legend!(
        "rovi",
        "Usbergo dei Rovi",
        "usb",
        st(0, 3, 0, 0, 8, 0, 0, 0),
        [E::Thorns(25), E::Immune(Status::Root)],
        None,
        "Gli anelli hanno spine, e le spine hanno fiori."
    ),
    legend!(
        "lento",
        "Collana del Fulmine Lento",
        "col",
        st(0, 0, 3, 0, 0, 5, 0, 0),
        [E::Boost(El::Thunder, 25), E::Potency(10)],
        None,
        "Il tuono arriva prima del lampo."
    ),
    legend!(
        "lunanera",
        "Arco della Luna Nera",
        "arc",
        st(3, 0, 0, 0, 0, 0, 0, 3),
        [E::Element(El::Dark), E::OnHit(Status::Blind, 25, 2)],
        None,
        "Le sue frecce si vedono solo dopo."
    ),
    legend!(
        "pietraviva",
        "Mazza di Pietraviva",
        "maz",
        st(4, 0, 0, 2, 0, 0, 0, 0),
        [E::Element(El::Earth), E::OnHit(Status::Broken, 25, 2)],
        None,
        "Scolpita da un Roccioso nel proprio braccio."
    ),
    legend!(
        "maestrale",
        "Sciabola del Maestrale",
        "sci",
        st(3, 0, 1, 0, 0, 0, 1, 0),
        [E::Element(El::Wind), E::Double(12)],
        None,
        "Taglia l'aria e l'aria la ringrazia."
    ),
    legend!(
        "martire",
        "Tunica del Martire",
        "tun",
        st(0, 0, 0, 2, 15, 0, 0, 0),
        [E::Undying],
        None,
        "Rammendata tante volte quante sono le sue morti."
    ),
    legend!(
        "domani",
        "Libro del Domani",
        "tom",
        st(0, 0, 4, 0, 0, 10, 0, 0),
        [E::Immune(Status::Doom), E::Tenacity(25)],
        None,
        "L'ultima pagina cambia ogni notte."
    ),
    legend!(
        "pellegrino",
        "Bastone del Pellegrino",
        "bas",
        st(0, 0, 3, 3, 0, 0, 0, 0).plus_mov(1),
        [E::ManaRegen(3)],
        None,
        "Ha toccato ogni soglia di Velmara."
    ),
];

fn legend_index(code: &str) -> Option<u8> {
    LEGENDS.iter().position(|l| l.code == code).map(|i| i as u8)
}

// ------------------------------------------------------------------ oggetto generato

pub(crate) const NONE: u8 = u8::MAX;
/// Affissi al massimo su un oggetto.
pub const MAX_AFFIXES: usize = 5;
pub const MAX_SOCKETS: usize = 3;
/// Tempra massima (+10) e quanto vale ogni punto sulle statistiche di base.
pub const MAX_PLUS: u8 = 10;
pub const PLUS_PCT: i32 = 5;
/// Fattura: nome (maschile, femminile) e percentuale delle statistiche di base.
pub const MAKES: [(&str, &str, i32); 6] = [
    ("grezzo", "grezza", 85),
    ("modesto", "modesta", 93),
    ("normale", "normale", 100),
    ("pregevole", "pregevole", 107),
    ("eccellente", "eccellente", 115),
    ("magistrale", "magistrale", 125),
];
pub const NORMAL_MAKE: u8 = 2;
/// Grado di un affisso (1-5): percentuale del valore.
pub const RANK_PCT: [i32; 5] = [70, 85, 100, 115, 130];
pub const NORMAL_RANK: u8 = 3;

/// Un affisso su un oggetto: quale e con che grado (1-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Roll {
    pub affix: u8,
    pub rank: u8,
}

impl Roll {
    pub const EMPTY: Roll = Roll {
        affix: NONE,
        rank: NORMAL_RANK,
    };

    pub fn new(affix: u8, rank: u8) -> Roll {
        Roll {
            affix,
            rank: rank.clamp(1, 5),
        }
    }

    pub fn is_empty(self) -> bool {
        self.affix == NONE
    }

    pub fn def(self) -> &'static Affix {
        &AFFIXES[self.affix as usize]
    }

    fn pct(self) -> i32 {
        RANK_PCT[self.rank.clamp(1, 5) as usize - 1]
    }
}

/// Un oggetto generato: tutto ciò che serve a ricostruirlo sta nella chiave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Gear {
    pub base: u8,
    pub tier: u8,
    pub rarity: Rarity,
    pub affixes: [Roll; MAX_AFFIXES],
    pub teaches: Option<AbilityId>,
    /// Indice dell'oggetto unico (leggendari e mitici).
    pub legend: u8,
    /// Fattura (indice di `MAKES`).
    pub make: u8,
    /// Tempra, da 0 a `MAX_PLUS`.
    pub plus: u8,
    pub sockets: u8,
    pub gems: [Option<Gem>; MAX_SOCKETS],
    /// Completo di cui fa parte.
    pub set: u8,
    /// Maledizione.
    pub flaw: u8,
    /// Seme del nome proprio (0 = nessuno).
    pub seed: u16,
}

fn pct_stats(s: Stats, p: i32) -> Stats {
    let f = |v: i32| {
        if v == 0 {
            0
        } else {
            (v * p + 50 * v.signum()) / 100
        }
    };
    Stats {
        max_hp: f(s.max_hp),
        max_mp: f(s.max_mp),
        atk: f(s.atk),
        def: f(s.def),
        mag: f(s.mag),
        res: f(s.res),
        // Velocità, movimento, salto e schivata non crescono col materiale.
        spd: s.spd,
        mov: s.mov,
        jump: s.jump,
        evade: s.evade,
    }
}

impl Gear {
    /// Oggetto semplice, senza nulla di speciale.
    pub fn plain(base: u8, tier: u8, rarity: Rarity) -> Gear {
        Gear {
            base,
            tier,
            rarity,
            affixes: [Roll::EMPTY; MAX_AFFIXES],
            teaches: None,
            legend: NONE,
            make: NORMAL_MAKE,
            plus: 0,
            sockets: 0,
            gems: [None; MAX_SOCKETS],
            set: NONE,
            flaw: NONE,
            seed: 0,
        }
    }

    pub fn base(&self) -> &'static Base {
        &BASES[self.base as usize]
    }

    pub fn legend(&self) -> Option<&'static Legend> {
        (self.legend != NONE).then(|| &LEGENDS[self.legend as usize])
    }

    pub fn set(&self) -> Option<&'static SetDef> {
        (self.set != NONE).then(|| &SETS[self.set as usize])
    }

    pub fn flaw(&self) -> Option<&'static Flaw> {
        (self.flaw != NONE).then(|| &FLAWS[self.flaw as usize])
    }

    pub fn rolls(&self) -> impl Iterator<Item = Roll> + '_ {
        self.affixes.iter().copied().filter(|r| !r.is_empty())
    }

    pub fn affix_count(&self) -> usize {
        self.rolls().count()
    }

    pub fn affixes(&self) -> impl Iterator<Item = &'static Affix> + '_ {
        self.rolls().map(Roll::def)
    }

    pub fn gems(&self) -> Vec<Gem> {
        self.gems.iter().copied().flatten().collect()
    }

    pub fn is_weapon(&self) -> bool {
        self.base().slot == Slot::Weapon
    }

    /// Incavi che la base può avere al massimo.
    pub fn max_sockets(&self) -> u8 {
        match self.base().slot {
            Slot::Weapon | Slot::Armor => 3,
            Slot::Head => 2,
            _ => 1,
        }
    }

    pub fn rune_word(&self) -> Option<&'static RuneWord> {
        gem::rune_word(self.is_weapon(), &self.gems())
    }

    /// Descrivibile con le chiavi della prima serie?
    fn is_classic(&self) -> bool {
        self.make == NORMAL_MAKE
            && self.plus == 0
            && self.sockets == 0
            && self.set == NONE
            && self.flaw == NONE
            && self.seed == 0
            && self.rolls().all(|r| r.rank == NORMAL_RANK)
            && if self.legend != NONE {
                self.rarity == Rarity::Legendary
                    && self.affix_count() == 0
                    && self.teaches == self.legend().unwrap().teaches
            } else {
                self.rarity < Rarity::Legendary && self.affix_count() <= 3
            }
    }

    pub fn key(&self) -> String {
        let tier = self.tier;
        let teach = self.teaches.map_or("-", |a| a.key());
        if self.is_classic() {
            if let Some(l) = self.legend() {
                return format!("u.{}.{tier}", l.code);
            }
            let aff: Vec<&str> = (0..3)
                .map(|i| match self.affixes[i] {
                    r if r.is_empty() => "-",
                    r => r.def().code,
                })
                .collect();
            return format!(
                "g.{}.{tier}.{}.{}.{teach}",
                self.base().code,
                self.rarity.code(),
                aff.join(".")
            );
        }
        let join = |v: Vec<String>| {
            if v.is_empty() {
                "-".to_string()
            } else {
                v.join("_")
            }
        };
        let aff = join(
            self.rolls()
                .map(|r| format!("{}{}", r.def().code, r.rank))
                .collect(),
        );
        let gems = join(
            self.gems()
                .iter()
                .map(|g| format!("{}{}", g.kind.code(), g.purity))
                .collect(),
        );
        let (kind, code) = match self.legend() {
            Some(l) => ("v", l.code),
            None => ("h", self.base().code),
        };
        format!(
            "{kind}.{code}.{tier}.{}.{aff}.{teach}.{}.{}.{}.{gems}.{}.{}.{:x}",
            self.rarity.code(),
            self.make,
            self.plus,
            self.sockets,
            self.set().map_or("-", |x| x.code),
            self.flaw().map_or("-", |x| x.code),
            self.seed
        )
    }

    pub fn from_key(key: &str) -> Option<Gear> {
        let p: Vec<&str> = key.split('.').collect();
        let tier_of = |t: &str| t.parse().ok().filter(|&t: &u8| (t as usize) < TIERS);
        let teach_of = |t: &str| match t {
            "-" => Some(None),
            k => AbilityId::from_key(k).map(Some),
        };
        match p.as_slice() {
            ["u", code, tier] => {
                let li = legend_index(code)?;
                let l = &LEGENDS[li as usize];
                Some(Gear {
                    teaches: l.teaches,
                    legend: li,
                    ..Gear::plain(base_index(l.base)?, tier_of(tier)?, Rarity::Legendary)
                })
            }
            ["g", base, tier, rar, a1, a2, a3, teach] => {
                let rarity = Rarity::from_code(rar).filter(|r| *r < Rarity::Legendary)?;
                let mut g = Gear::plain(base_index(base)?, tier_of(tier)?, rarity);
                for (i, a) in [a1, a2, a3].into_iter().enumerate() {
                    if *a != "-" {
                        g.affixes[i] = Roll::new(affix_index(a)?, NORMAL_RANK);
                    }
                }
                g.teaches = teach_of(teach)?;
                Some(g)
            }
            [
                kind @ ("h" | "v"),
                code,
                tier,
                rar,
                aff,
                teach,
                make,
                plus,
                sockets,
                gems,
                set,
                flaw,
                seed,
            ] => {
                let rarity = Rarity::from_code(rar)?;
                let mut g = if *kind == "v" {
                    let li = legend_index(code)?;
                    Gear {
                        legend: li,
                        ..Gear::plain(
                            base_index(LEGENDS[li as usize].base)?,
                            tier_of(tier)?,
                            rarity,
                        )
                    }
                } else {
                    Gear::plain(base_index(code)?, tier_of(tier)?, rarity)
                };
                if (rarity >= Rarity::Legendary) != (g.legend != NONE) {
                    return None;
                }
                if *aff != "-" {
                    for (i, a) in aff.split('_').enumerate() {
                        let (code, rank) = a.split_at_checked(a.len().checked_sub(1)?)?;
                        let rank = rank.parse().ok().filter(|r| (1..=5).contains(r))?;
                        *g.affixes.get_mut(i)? = Roll::new(affix_index(code)?, rank);
                    }
                }
                g.teaches = teach_of(teach)?;
                g.make = make
                    .parse()
                    .ok()
                    .filter(|&m: &u8| (m as usize) < MAKES.len())?;
                g.plus = plus.parse().ok().filter(|&m| m <= MAX_PLUS)?;
                g.sockets = sockets.parse().ok().filter(|&m| m <= g.max_sockets())?;
                if *gems != "-" {
                    for (i, a) in gems.split('_').enumerate() {
                        let (code, n) = a.split_at_checked(a.len().checked_sub(1)?)?;
                        let n = n
                            .parse()
                            .ok()
                            .filter(|r| (1..=gem::MAX_PURITY).contains(r))?;
                        if i >= g.sockets as usize {
                            return None;
                        }
                        g.gems[i] = Some(Gem::new(GemKind::from_code(code)?, n));
                    }
                }
                if *set != "-" {
                    g.set = sets::set_index(set)?;
                }
                if *flaw != "-" {
                    g.flaw = sets::flaw_index(flaw)?;
                }
                g.seed = u16::from_str_radix(seed, 16).ok()?;
                Some(g)
            }
            _ => None,
        }
    }

    /// Nome comune: cosa è l'oggetto, con materiale, fattura e affissi principali.
    pub fn kind_name(&self) -> String {
        let b = self.base();
        let mut name = format!("{} {}", b.noun, b.family.materials()[self.tier as usize]);
        if self.make != NORMAL_MAKE {
            let (m, f, _) = MAKES[self.make as usize];
            name.push(' ');
            name.push_str(if b.fem { f } else { m });
        }
        // Al massimo due aggettivi e due complementi, dal grado più alto.
        let mut rolls: Vec<Roll> = self.rolls().collect();
        let classic = self.is_classic();
        if !classic {
            rolls.sort_by_key(|r| std::cmp::Reverse(r.rank));
        }
        let (max_adj, max_suf) = if classic { (3, 3) } else { (1, 1) };
        let mut suffixes = Vec::new();
        let mut adj = 0;
        for a in rolls.into_iter().map(Roll::def) {
            match a.form {
                Form::Prefix(m, f) if adj < max_adj => {
                    adj += 1;
                    name.push(' ');
                    name.push_str(if b.fem { f } else { m });
                }
                Form::Suffix(s) if suffixes.len() < max_suf => suffixes.push(s),
                _ => {}
            }
        }
        if !suffixes.is_empty() {
            name.push(' ');
            name.push_str(&suffixes.join(" e "));
        }
        name
    }

    /// Ha un nome proprio (unico o generato)?
    pub fn has_proper_name(&self) -> bool {
        self.legend != NONE || (self.seed != 0 && self.rarity >= Rarity::Rare)
    }

    pub fn name(&self) -> String {
        let mut name = if let Some(l) = self.legend() {
            let mut n = l.name.to_string();
            if self.rarity == Rarity::Mythic {
                n.push_str(", risveglio");
            }
            n
        } else if self.has_proper_name() {
            proper_name(self.base().slot, self.seed)
        } else {
            self.kind_name()
        };
        if self.plus > 0 {
            name.push_str(&format!(" +{}", self.plus));
        }
        name
    }

    /// Percentuale delle statistiche di base: rarità, fattura e tempra.
    fn quality_pct(&self) -> i32 {
        let q = match self.rarity {
            Rarity::Epic => 110,
            Rarity::Legendary => 120,
            Rarity::Mythic => 140,
            _ => 100,
        };
        q * MAKES[self.make as usize].2 / 100 * (100 + PLUS_PCT * self.plus as i32) / 100
    }

    pub fn bonus(&self) -> Stats {
        let mut s = self.base().stats;
        if let Some(l) = self.legend() {
            s = s.plus(l.stats);
        }
        // Gli affissi della prima serie si sommavano prima di scalare: per gli
        // oggetti classici il conto resta quello.
        if self.is_classic() {
            for a in self.affixes() {
                s = s.plus(a.stats);
            }
            let mut s = pct_stats(s, TIER_PCT[self.tier as usize]);
            let q = self.quality_pct();
            for v in [
                &mut s.max_hp,
                &mut s.max_mp,
                &mut s.atk,
                &mut s.def,
                &mut s.mag,
                &mut s.res,
            ] {
                *v = *v * q / 100;
            }
            return s;
        }
        let mut out = pct_stats(s, TIER_PCT[self.tier as usize] * self.quality_pct() / 100);
        for r in self.rolls() {
            out = out.plus(pct_stats(
                r.def().stats,
                TIER_PCT[self.tier as usize] * r.pct() / 100,
            ));
        }
        for g in self.gems() {
            out = out.plus(g.shine(self.is_weapon()).stats);
        }
        if let Some(f) = self.flaw() {
            out = out.plus(f.stats);
        }
        out
    }

    pub fn effects(&self) -> Vec<Effect> {
        let mut v: Vec<Effect> = self
            .rolls()
            .filter_map(|r| r.def().effect.map(|e| e.scaled(self.tier, r.pct())))
            .collect();
        if let Some(l) = self.legend() {
            let pct = if self.rarity == Rarity::Mythic {
                130
            } else {
                100
            };
            v.extend(l.effects.iter().map(|e| e.scaled(self.tier, pct)));
        }
        v.extend(
            self.gems()
                .iter()
                .filter_map(|g| g.shine(self.is_weapon()).effect),
        );
        if let Some(w) = self.rune_word() {
            v.extend_from_slice(w.effects);
        }
        if let Some(f) = self.flaw() {
            v.extend_from_slice(f.effects);
        }
        v
    }

    /// Righe descrittive, con grado degli affissi, gemme, parola e completo.
    pub fn details(&self) -> Vec<String> {
        let mut v = Vec::new();
        let tier_pct = TIER_PCT[self.tier as usize];
        for r in self.rolls() {
            let a = r.def();
            let mut parts = Vec::new();
            let st = stats_text(&pct_stats(a.stats, tier_pct * r.pct() / 100));
            if !st.is_empty() {
                parts.push(st);
            }
            if let Some(e) = a.effect {
                parts.push(e.scaled(self.tier, r.pct()).describe());
            }
            let grade = if self.is_classic() {
                String::new()
            } else {
                format!("{} · ", ["I", "II", "III", "IV", "V"][r.rank as usize - 1])
            };
            v.push(format!("{grade}{}", parts.join(", ")));
        }
        if let Some(l) = self.legend() {
            let pct = if self.rarity == Rarity::Mythic {
                130
            } else {
                100
            };
            v.extend(
                l.effects
                    .iter()
                    .map(|e| format!("★ {}", e.scaled(self.tier, pct).describe())),
            );
        }
        for i in 0..self.sockets as usize {
            v.push(match self.gems[i] {
                Some(g) => format!("◆ {}: {}", g.name(), g.shine(self.is_weapon()).describe()),
                None => "◇ incavo vuoto".to_string(),
            });
        }
        if let Some(w) = self.rune_word() {
            let fx: Vec<String> = w.effects.iter().map(|e| e.describe()).collect();
            v.push(format!("Parola runica «{}»: {}", w.name, fx.join(", ")));
        }
        if let Some(f) = self.flaw() {
            let mut parts: Vec<String> = Vec::new();
            let st = stats_text(&f.stats);
            if !st.is_empty() {
                parts.push(st);
            }
            parts.extend(f.effects.iter().map(|e| e.describe()));
            v.push(format!("Maledizione «{}»: {}", f.name, parts.join(", ")));
        }
        if let Some(s) = self.set() {
            v.push(format!("Completo «{}»", s.name));
            for (i, b) in s.bonus.iter().enumerate() {
                let mut parts: Vec<String> = Vec::new();
                let st = stats_text(&b.stats);
                if !st.is_empty() {
                    parts.push(st);
                }
                parts.extend(b.effects.iter().map(|e| e.describe()));
                v.push(format!("  {} pezzi: {}", i + 2, parts.join(", ")));
            }
        }
        v
    }

    pub fn price(&self) -> i32 {
        let slot = match self.base().slot {
            Slot::Weapon => 120,
            Slot::Armor => 100,
            Slot::Head => 80,
            _ => 90,
        };
        let teach = if self.teaches.is_some() { 150 } else { 100 };
        let base =
            slot * TIER_PCT[self.tier as usize] / 100 * self.rarity.price_pct() / 100 * teach / 100;
        if self.is_classic() {
            return base;
        }
        // Gradi, fattura, tempra, incavi, completo; la maledizione toglie valore.
        let ranks: i32 = self.rolls().map(|r| (r.rank as i32 - 3) * 6).sum();
        let mut pct = 100 + ranks + (MAKES[self.make as usize].2 - 100);
        pct += 9 * self.plus as i32 + 8 * self.sockets as i32;
        if self.set != NONE {
            pct += 30;
        }
        if self.flaw != NONE {
            pct -= 25;
        }
        base * pct.max(30) / 100 + self.gems().iter().map(|g| g.price() * 3 / 4).sum::<i32>()
    }
}

/// Nome proprio generato: una parola forte e un complemento.
pub fn proper_name(slot: Slot, seed: u16) -> String {
    const WPN: [&str; 24] = [
        "Morso",
        "Sussurro",
        "Verdetto",
        "Artiglio",
        "Canto",
        "Rancore",
        "Promessa",
        "Lampo",
        "Ultima Parola",
        "Zanna",
        "Pianto",
        "Giuramento",
        "Sibilo",
        "Rovina",
        "Vendetta",
        "Dito",
        "Riso",
        "Eco",
        "Spina",
        "Fardello",
        "Richiamo",
        "Sorriso",
        "Silenzio",
        "Fiato",
    ];
    const ARM: [&str; 20] = [
        "Guscio",
        "Abbraccio",
        "Rifugio",
        "Pelle",
        "Mura",
        "Veglia",
        "Scorza",
        "Muraglia",
        "Pazienza",
        "Notte",
        "Custodia",
        "Riparo",
        "Costato",
        "Sepolcro",
        "Tregua",
        "Corteccia",
        "Baluardo",
        "Mantello",
        "Sonno",
        "Argine",
    ];
    const HEAD: [&str; 16] = [
        "Sguardo",
        "Corona",
        "Pensiero",
        "Fronte",
        "Memoria",
        "Cresta",
        "Volto",
        "Dubbio",
        "Presagio",
        "Orgoglio",
        "Sogno",
        "Aureola",
        "Cipiglio",
        "Ricordo",
        "Occhio",
        "Consiglio",
    ];
    const ACC: [&str; 18] = [
        "Patto",
        "Nodo",
        "Lacrima",
        "Dono",
        "Debito",
        "Segreto",
        "Cerchio",
        "Legame",
        "Fortuna",
        "Goccia",
        "Scintilla",
        "Destino",
        "Bacio",
        "Pegno",
        "Battito",
        "Filo",
        "Seme",
        "Destrezza",
    ];
    const TAIL: [&str; 48] = [
        "del Crepuscolo",
        "di Velmara",
        "del Re Scalzo",
        "della Vedova",
        "dell'Inverno",
        "del Corvo",
        "delle Ceneri",
        "del Mare Morto",
        "dell'Esule",
        "della Luna Rossa",
        "del Tradimento",
        "dei Sette",
        "del Fabbro Cieco",
        "della Marea",
        "del Lupo Grigio",
        "di Nebbiaforte",
        "del Traghettatore",
        "dell'Alba Fredda",
        "della Regina Muta",
        "del Vulcano",
        "di Sabbiarossa",
        "delle Radici",
        "del Giudice",
        "dell'Orfano",
        "della Cometa",
        "del Pellegrino",
        "dei Senza Nome",
        "di Lunaverde",
        "del Tuono",
        "della Fame",
        "del Vento Nero",
        "dell'Ultimo Custode",
        "della Serpe",
        "del Mietitore",
        "delle Mille Notti",
        "del Sale",
        "della Tregua",
        "del Boia",
        "dell'Aurora",
        "del Gigante",
        "della Palude",
        "del Sogno Infranto",
        "dell'Eremita",
        "della Tempesta",
        "del Patto",
        "delle Ossa",
        "del Falco Bianco",
        "della Brina",
    ];
    let heads: &[&str] = match slot {
        Slot::Weapon => &WPN,
        Slot::Armor => &ARM,
        Slot::Head => &HEAD,
        _ => &ACC,
    };
    let s = seed as usize;
    format!(
        "{} {}",
        heads[s % heads.len()],
        TAIL[(s / heads.len()) % TAIL.len()]
    )
}

// ------------------------------------------------------------------ riferimento a un oggetto

/// Un oggetto qualsiasi: del catalogo classico o generato.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemRef {
    Fixed(ItemId),
    Gen(Gear),
    /// Consumabile da borsa (pergamena, pozione...).
    Use(Consumable),
    /// Gemma da incastonare.
    Gem(Gem),
}

impl From<ItemId> for ItemRef {
    fn from(i: ItemId) -> Self {
        ItemRef::Fixed(i)
    }
}

impl ItemRef {
    pub fn key(&self) -> String {
        match self {
            ItemRef::Fixed(i) => i.key().to_string(),
            ItemRef::Gen(g) => g.key(),
            ItemRef::Use(c) => c.key(),
            ItemRef::Gem(g) => g.key(),
        }
    }

    pub fn from_key(key: &str) -> Option<ItemRef> {
        ItemId::from_key(key)
            .map(ItemRef::Fixed)
            .or_else(|| Gear::from_key(key).map(ItemRef::Gen))
            .or_else(|| Consumable::from_key(key).map(ItemRef::Use))
            .or_else(|| Gem::from_key(key).map(ItemRef::Gem))
    }

    pub fn name(&self) -> String {
        match self {
            ItemRef::Fixed(i) => i.def().name.to_string(),
            ItemRef::Gen(g) => g.name(),
            ItemRef::Use(c) => c.name(),
            ItemRef::Gem(g) => g.name(),
        }
    }

    pub fn slot(&self) -> Slot {
        match self {
            ItemRef::Fixed(i) => i.def().slot,
            ItemRef::Gen(g) => g.base().slot,
            ItemRef::Use(_) => Slot::Bag,
            ItemRef::Gem(_) => Slot::Gem,
        }
    }

    pub fn classes(&self) -> &'static [Class] {
        match self {
            ItemRef::Fixed(i) => i.def().classes,
            ItemRef::Gen(g) => g.base().classes,
            ItemRef::Use(_) | ItemRef::Gem(_) => &[],
        }
    }

    pub fn usable_by(&self, class: Class) -> bool {
        let c = self.classes();
        c.is_empty() || c.contains(&class)
    }

    pub fn bonus(&self) -> Stats {
        match self {
            ItemRef::Fixed(i) => i.def().bonus,
            ItemRef::Gen(g) => g.bonus(),
            ItemRef::Use(_) | ItemRef::Gem(_) => Stats::ZERO,
        }
    }

    pub fn teaches(&self) -> Option<AbilityId> {
        match self {
            ItemRef::Fixed(i) => i.def().teaches,
            ItemRef::Gen(g) => g.teaches,
            ItemRef::Use(_) | ItemRef::Gem(_) => None,
        }
    }

    pub fn effects(&self) -> Vec<Effect> {
        match self {
            ItemRef::Fixed(_) | ItemRef::Use(_) | ItemRef::Gem(_) => Vec::new(),
            ItemRef::Gen(g) => g.effects(),
        }
    }

    pub fn price(&self) -> i32 {
        match self {
            ItemRef::Fixed(i) => i.def().price,
            ItemRef::Gen(g) => g.price(),
            ItemRef::Use(c) => c.price(),
            ItemRef::Gem(g) => g.price(),
        }
    }

    pub fn rarity(&self) -> Rarity {
        match self {
            ItemRef::Fixed(i) => {
                let d = i.def();
                match (d.in_shop, d.price) {
                    (true, _) => Rarity::Common,
                    (false, ..=500) => Rarity::Uncommon,
                    _ => Rarity::Rare,
                }
            }
            ItemRef::Gen(g) => g.rarity,
            ItemRef::Use(c) => c.rarity(),
            ItemRef::Gem(g) => Rarity::ALL[g.purity as usize - 1],
        }
    }

    /// Nome dell'icona: la base per gli oggetti generati, la chiave per gli altri.
    pub fn icon(&self) -> String {
        match self {
            ItemRef::Fixed(i) => fixed_icon(*i).to_string(),
            ItemRef::Gen(g) => match g.legend() {
                Some(l) => format!("legend_{}", l.code),
                None => g.base().code.to_string(),
            },
            ItemRef::Use(c) => format!("use_{}", c.def().code),
            ItemRef::Gem(g) => format!("gem_{}_{}", g.kind.code(), g.purity),
        }
    }

    /// Testo descrittivo per l'interfaccia (lore dei leggendari).
    pub fn lore(&self) -> Option<&'static str> {
        match self {
            ItemRef::Gen(g) => g.legend().map(|l| l.lore).or(g.set().map(|s| s.lore)),
            _ => None,
        }
    }

    /// Righe descrittive degli effetti, per l'interfaccia.
    pub fn details(&self) -> Vec<String> {
        match self {
            ItemRef::Fixed(_) => Vec::new(),
            ItemRef::Gen(g) => g.details(),
            ItemRef::Use(c) => vec![c.describe()],
            ItemRef::Gem(g) => vec![
                format!("Arma: {}", g.shine(true).describe()),
                format!("Protezione: {}", g.shine(false).describe()),
            ],
        }
    }

    /// Che oggetto è, quando ha un nome proprio.
    pub fn kind_name(&self) -> Option<String> {
        match self {
            ItemRef::Gen(g) if g.has_proper_name() => Some(g.kind_name()),
            _ => None,
        }
    }

    pub fn gear(&self) -> Option<Gear> {
        match self {
            ItemRef::Gen(g) => Some(*g),
            _ => None,
        }
    }

    pub fn set(&self) -> Option<&'static SetDef> {
        self.gear().and_then(|g| g.set())
    }

    /// Livello di qualità (0-5); per le gemme la purezza.
    pub fn tier(&self) -> u8 {
        match self {
            ItemRef::Fixed(i) => (i.def().price / 400).clamp(0, 2) as u8,
            ItemRef::Gen(g) => g.tier,
            ItemRef::Use(c) => c.tier,
            ItemRef::Gem(g) => g.purity,
        }
    }

    /// Il consumabile, se lo è.
    pub fn consumable(&self) -> Option<Consumable> {
        match self {
            ItemRef::Use(c) => Some(*c),
            _ => None,
        }
    }
}

/// Icona degli oggetti del catalogo classico: la base più simile.
fn fixed_icon(i: ItemId) -> &'static str {
    use ItemId::*;
    match i {
        IronSword => "spa",
        Greatblade => "sgr",
        WarPike => "lan",
        Shortbow | SerpentBow => "arc",
        Longbow => "arl",
        Hailbow => "bal",
        Rod | QuietRod => "bac",
        FrostRod | StormRod => "ver",
        CinderStaff | Staff | SunStaff | GraceStaff | SproutStaff => "bas",
        RuneSaber | FrostSaber => "lru",
        VotiveMace => "maz",
        Leather => "gia",
        Chainmail => "usb",
        Robe | WhiteVestment => "ves",
        WardenPlate => "cpi",
        SwiftBoots => "boots",
        Charm => "tal",
        AegisPendant => "amu",
        WarHorn => "horn",
        Flail => "fla",
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ItemRef {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.key())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ItemRef {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // Compatibile con i vecchi salvataggi, che usavano i nomi delle varianti di ItemId.
        let s = String::deserialize(d)?;
        ItemRef::from_key(&s)
            .or_else(|| {
                ItemId::ALL
                    .into_iter()
                    .find(|i| format!("{i:?}") == s)
                    .map(ItemRef::Fixed)
            })
            .ok_or_else(|| serde::de::Error::custom(format!("oggetto sconosciuto: {s}")))
    }
}

// ------------------------------------------------------------------ generazione

/// Oggetto comune di una base (per i kit delle classi senza oggetti del catalogo).
pub fn common(base_code: &str, tier: u8) -> Option<ItemRef> {
    Some(ItemRef::Gen(Gear::plain(
        base_index(base_code)?,
        tier.min(TIERS as u8 - 1),
        Rarity::Common,
    )))
}

/// Rarità estratta: `boost` (0-20) sposta il peso verso le rarità alte.
pub fn roll_rarity(rng: &mut Rng, boost: i32) -> Rarity {
    let b = boost.clamp(0, 20);
    let weights = [
        (590 - 40 * b).max(90),
        (262 + 6 * b).min(330),
        102 + 13 * b,
        34 + 8 * b,
        9 + 3 * b,
        1 + b / 2,
    ];
    let total: i32 = weights.iter().sum();
    let mut roll = rng.below(total as u32) as i32;
    for (i, w) in weights.iter().enumerate() {
        if roll < *w {
            return Rarity::ALL[i];
        }
        roll -= w;
    }
    Rarity::Common
}

/// Probabilità (%) che un oggetto del bottino sia un consumabile o una gemma.
pub const CONSUMABLE_PCT: i32 = 26;
pub const GEM_PCT: i32 = 10;

/// Oggetto casuale per chi lascia il bottino a questo livello.
pub fn roll_item(rng: &mut Rng, level: i32, boost: i32) -> ItemRef {
    roll_item_for(rng, level, boost, None)
}

/// Come `roll_item`; metà delle volte l'equipaggiamento si adatta a `wearer`.
pub fn roll_item_for(rng: &mut Rng, level: i32, boost: i32, wearer: Option<Class>) -> ItemRef {
    let rarity = roll_rarity(rng, boost);
    let mut tier = tier_for_level(level) as i32;
    if rng.percent(12) {
        tier += 1;
    }
    let tier = tier.clamp(0, TIERS as i32 - 1) as u8;
    let kind = rng.below(100) as i32;
    if kind < CONSUMABLE_PCT {
        return ItemRef::Use(crate::consumable::roll(rng, rarity, tier));
    }
    if kind < CONSUMABLE_PCT + GEM_PCT {
        return ItemRef::Gem(gem::roll(rng, tier, boost * 5));
    }
    ItemRef::Gen(roll_gear(rng, tier, rarity, boost, wearer))
}

/// Equipaggiamento di una rarità data.
pub fn roll_gear(
    rng: &mut Rng,
    tier: u8,
    rarity: Rarity,
    boost: i32,
    wearer: Option<Class>,
) -> Gear {
    let wearer = wearer.filter(|_| rng.percent(50));
    if rarity >= Rarity::Legendary {
        let pool: Vec<u8> = (0..LEGENDS.len() as u8)
            .filter(|&i| {
                let b = base_index(LEGENDS[i as usize].base).unwrap();
                wearer.is_none_or(|c| BASES[b as usize].usable_by(c))
            })
            .collect();
        let li = pool[rng.below(pool.len() as u32) as usize];
        return roll_unique(rng, li, tier, rarity, boost);
    }
    let pool: Vec<u8> = (0..BASES.len() as u8)
        .filter(|&i| wearer.is_none_or(|c| BASES[i as usize].usable_by(c)))
        .collect();
    let base = pool[rng.below(pool.len() as u32) as usize];
    roll_on_base(rng, base, tier, rarity, boost)
}

/// Oggetto unico: leggendario (un affisso) o mitico (tre, di grado alto).
pub fn roll_unique(rng: &mut Rng, legend: u8, tier: u8, rarity: Rarity, boost: i32) -> Gear {
    let l = &LEGENDS[legend as usize];
    let mut g = Gear {
        legend,
        teaches: l.teaches,
        seed: roll_seed(rng),
        make: roll_make(rng, boost + 4),
        ..Gear::plain(base_index(l.base).unwrap(), tier, rarity)
    };
    let (n, extra) = if rarity == Rarity::Mythic {
        (3, 2)
    } else {
        (1, 0)
    };
    for _ in 0..n {
        add_roll(&mut g, rng, boost + 4 * extra);
    }
    roll_sockets(&mut g, rng);
    g
}

/// Oggetto generato su una base precisa.
pub fn roll_on_base(rng: &mut Rng, base: u8, tier: u8, rarity: Rarity, boost: i32) -> Gear {
    let mut g = Gear {
        make: roll_make(rng, boost),
        ..Gear::plain(base, tier, rarity)
    };
    let count = match rarity {
        Rarity::Common => 0,
        Rarity::Uncommon => 1 + rng.percent(35) as usize,
        Rarity::Rare => 2 + rng.percent(40) as usize,
        _ => 3 + rng.percent(45) as usize,
    };
    for _ in 0..count {
        add_roll(&mut g, rng, boost);
    }
    roll_sockets(&mut g, rng);
    if rarity >= Rarity::Rare {
        g.seed = roll_seed(rng);
        if rng.percent(14) {
            let pool: Vec<u8> = (0..SETS.len() as u8)
                .filter(|&i| SETS[i as usize].bases.contains(&g.base().code))
                .collect();
            if !pool.is_empty() {
                g.set = pool[rng.below(pool.len() as u32) as usize];
            }
        }
    }
    if rarity >= Rarity::Uncommon && rng.percent(6) {
        curse(&mut g, rng);
    }
    let teach_pct = match rarity {
        Rarity::Uncommon => 10,
        Rarity::Rare => 32,
        Rarity::Epic => 65,
        _ => 0,
    };
    if rng.percent(teach_pct) {
        let b = g.base();
        let pool: Vec<AbilityId> = Class::ALL
            .into_iter()
            .filter(|c| b.usable_by(*c))
            .flat_map(|c| c.learnable().iter().copied())
            .collect();
        if !pool.is_empty() {
            g.teaches = Some(pool[rng.below(pool.len() as u32) as usize]);
        }
    }
    g
}

/// Maledice un oggetto: un difetto, e tutti gli affissi salgono di un grado.
pub fn curse(g: &mut Gear, rng: &mut Rng) {
    g.flaw = rng.below(FLAWS.len() as u32) as u8;
    for r in g.affixes.iter_mut().filter(|r| !r.is_empty()) {
        r.rank = (r.rank + 1).min(5);
    }
}

fn roll_seed(rng: &mut Rng) -> u16 {
    1 + rng.below(u16::MAX as u32) as u16
}

/// Fattura: quasi sempre normale; la fortuna sposta verso l'alto.
pub fn roll_make(rng: &mut Rng, luck: i32) -> u8 {
    let l = luck.clamp(0, 30);
    let w = [
        (10 - l).max(1),
        (20 - l).max(3),
        40,
        18 + l,
        8 + l,
        2 + l / 2,
    ];
    weighted(rng, &w) as u8
}

/// Grado di un affisso, da 1 a 5.
pub fn roll_rank(rng: &mut Rng, luck: i32) -> u8 {
    let l = luck.clamp(0, 30);
    let w = [(18 - l).max(2), (26 - l).max(4), 30, 18 + l, 8 + l];
    weighted(rng, &w) as u8 + 1
}

fn weighted(rng: &mut Rng, w: &[i32]) -> usize {
    let total: i32 = w.iter().sum();
    let mut roll = rng.below(total as u32) as i32;
    for (i, x) in w.iter().enumerate() {
        if roll < *x {
            return i;
        }
        roll -= x;
    }
    0
}

fn roll_sockets(g: &mut Gear, rng: &mut Rng) {
    let pct = match g.rarity {
        Rarity::Common => 12,
        Rarity::Uncommon => 20,
        Rarity::Rare => 32,
        Rarity::Epic => 45,
        Rarity::Legendary => 55,
        Rarity::Mythic => 80,
    };
    while g.sockets < g.max_sockets() && rng.percent(pct) {
        g.sockets += 1;
    }
}

/// Affissi che si possono ancora aggiungere a un oggetto.
pub fn affix_pool(g: &Gear) -> Vec<u8> {
    let slot = g.base().slot;
    let count = |pre: bool| {
        g.affixes()
            .filter(|a| matches!(a.form, Form::Prefix(..)) == pre)
            .count()
    };
    let (adj, suf) = (count(true), count(false));
    // Effetti già presenti: anche quelli dell'oggetto unico.
    let mut present: Vec<Effect> = g.affixes().filter_map(|a| a.effect).collect();
    if let Some(l) = g.legend() {
        present.extend_from_slice(l.effects);
    }
    (0..AFFIXES.len() as u8)
        .filter(|&i| {
            let d = &AFFIXES[i as usize];
            let is_adj = matches!(d.form, Form::Prefix(..));
            d.slots.contains(&slot)
                && d.min <= g.rarity
                && (if is_adj { adj < 2 } else { suf < 3 })
                && !g.rolls().any(|r| r.affix == i)
                && !d
                    .effect
                    .is_some_and(|e| present.iter().any(|&p| p.same_kind(e)))
        })
        .collect()
}

/// Aggiunge un affisso casuale (se c'è posto); dice se ci è riuscito.
pub fn add_roll(g: &mut Gear, rng: &mut Rng, luck: i32) -> bool {
    let Some(free) = g.affixes.iter().position(|r| r.is_empty()) else {
        return false;
    };
    let pool = affix_pool(g);
    if pool.is_empty() {
        return false;
    }
    let affix = pool[rng.below(pool.len() as u32) as usize];
    g.affixes[free] = Roll::new(affix, roll_rank(rng, luck));
    sort_affixes(g);
    true
}

/// Prima gli aggettivi, poi i complementi, in ordine stabile.
pub fn sort_affixes(g: &mut Gear) {
    g.affixes.sort_by_key(|r| {
        if r.is_empty() {
            (2, 0)
        } else {
            (matches!(r.def().form, Form::Suffix(_)) as u8, r.affix)
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_roundtrip_and_names_read_well() {
        let mut rng = Rng::new(7);
        let mut seen = std::collections::HashSet::new();
        for i in 0..5000 {
            let it = roll_item(&mut rng, (i % 50) + 1, i % 11);
            let key = it.key();
            assert_eq!(ItemRef::from_key(&key), Some(it), "{key}");
            assert!(!it.name().contains("  "));
            if let Some(a) = it.teaches() {
                let school = a.school().unwrap();
                assert!(
                    it.usable_by(school),
                    "{key}: insegna {a:?} a chi non può usarlo"
                );
            }
            seen.insert(key);
        }
        // Varietà: migliaia di oggetti diversi anche in poche estrazioni
        // (i comuni si ripetono spesso, come è giusto).
        assert!(seen.len() > 2000, "solo {} oggetti diversi", seen.len());
    }

    #[test]
    fn tables_are_consistent() {
        for (i, b) in BASES.iter().enumerate() {
            assert_eq!(base_index(b.code), Some(i as u8));
        }
        for (i, a) in AFFIXES.iter().enumerate() {
            assert_eq!(affix_index(a.code), Some(i as u8));
        }
        for l in &LEGENDS {
            let b = &BASES[base_index(l.base).expect("base del leggendario") as usize];
            if let Some(a) = l.teaches {
                assert!(b.usable_by(a.school().unwrap()), "{}", l.name);
            }
        }
    }

    /// Gli oggetti trovati prima della versione 6 restano identici: stessa
    /// chiave, stesso nome, stesse statistiche.
    #[test]
    fn classic_keys_are_stable() {
        for (key, name) in [
            (
                "g.spa.2.r.aff.lup.-.sweep",
                "Spada d'acciaio affilata del Lupo",
            ),
            ("g.cpc.0.c.-.-.-.-", "Cappuccio di lino"),
            ("u.alba.3", "Lama dell'Alba"),
        ] {
            let i = ItemRef::from_key(key).unwrap();
            assert_eq!(i.key(), key);
            assert_eq!(i.name(), name);
        }
        let i = ItemRef::from_key("g.spa.2.r.aff.lup.-.sweep").unwrap();
        // (3 + 2 + 2) × 210%.
        assert_eq!(i.bonus().atk, 15);
        assert!(ItemRef::from_key("h.spa.2.l.-.-.2.0.0.-.-.-.1").is_none());
        assert!(ItemRef::from_key("h.spa.2.r.-.-.2.0.0.rub3.-.-.1").is_none());
        assert!(ItemRef::from_key("h.spa.9.r.-.-.2.0.0.-.-.-.1").is_none());
    }

    #[test]
    fn special_items_show_up() {
        let mut rng = Rng::new(3);
        let (mut sets, mut flaws, mut sockets, mut mythic) = (0, 0, 0, 0);
        for _ in 0..20_000 {
            if let ItemRef::Gen(g) = roll_item(&mut rng, 30, 6) {
                sets += g.set().is_some() as i32;
                flaws += g.flaw().is_some() as i32;
                sockets += (g.sockets > 0) as i32;
                mythic += (g.rarity == Rarity::Mythic) as i32;
                assert!(g.price() > 0);
                assert!(!g.name().is_empty());
            }
        }
        assert!(
            sets > 100 && flaws > 100 && sockets > 1000 && mythic > 10,
            "{sets} {flaws} {sockets} {mythic}"
        );
    }

    #[test]
    fn rarity_boost_shifts_toward_rare() {
        let count = |boost| {
            let mut rng = Rng::new(1);
            (0..4000)
                .filter(|_| roll_rarity(&mut rng, boost) >= Rarity::Rare)
                .count()
        };
        assert!(count(8) > count(0) * 2);
    }

    #[test]
    fn higher_tiers_are_stronger() {
        let g = |tier| Gear::plain(base_index("spa").unwrap(), tier, Rarity::Common);
        assert!(g(5).bonus().atk > g(0).bonus().atk * 3);
        assert_eq!(g(2).name(), "Spada d'acciaio");
    }
}
