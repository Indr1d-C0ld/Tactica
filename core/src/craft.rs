//! Bottega: materiali, mestieri e lavorazioni.
//!
//! - **Smantellare** un oggetto restituisce materiali della sua famiglia,
//!   polvere arcana, essenze dei suoi elementi e, dai pezzi migliori, frammenti.
//! - **Lavorazioni** (`Op`): raffinare, incantare, temprare, affinare e
//!   riforgiare un affisso, forare, incastonare, estrarre, lucidare, purificare,
//!   corrompere, apporre un blasone, risvegliare.
//! - **Progetti:** forgiare da zero una base scelta, con un'essenza che ne
//!   decide l'elemento.
//! - **Trasmutazione:** tre oggetti della stessa rarità diventano uno superiore.
//! - **Alchimia:** ricette per i consumabili.
//! - **Gemme:** tre uguali si fondono in una più pura.
//!
//! Quattro **mestieri** crescono usando la bottega: il livello migliora riuscite,
//! gradi e fatture, e abbassa i costi.
//!
//! Tutto è deterministico dato il generatore: il server lo inizializza a caso.

use crate::ability::Element;
use crate::class::Class;
use crate::consumable::{CONSUMABLES, Consumable};
use crate::gear::{
    self, AFFIXES, BASES, Effect, Family, Form, Gear, ItemRef, MAKES, MAX_PLUS, Rarity, Roll, TIERS,
};
use crate::gem::{self, Gem};
use crate::item::Slot;
use crate::rng::Rng;
use crate::sets::SETS;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Material {
    Metal,
    Wood,
    Cloth,
    Leather,
    Gems,
    Paper,
    ArcaneDust,
    Herbs,
    // Essenze elementali.
    EssFire,
    EssIce,
    EssThunder,
    EssHoly,
    EssWater,
    EssEarth,
    EssWind,
    EssDark,
    // Catalizzatori.
    Ember,
    MoonTear,
    DragonHeart,
    StarDust,
    // Frammenti.
    LegendShard,
    MythShard,
}

impl Material {
    pub const ALL: [Material; 22] = [
        Material::Metal,
        Material::Wood,
        Material::Cloth,
        Material::Leather,
        Material::Gems,
        Material::Paper,
        Material::ArcaneDust,
        Material::Herbs,
        Material::EssFire,
        Material::EssIce,
        Material::EssThunder,
        Material::EssHoly,
        Material::EssWater,
        Material::EssEarth,
        Material::EssWind,
        Material::EssDark,
        Material::Ember,
        Material::MoonTear,
        Material::DragonHeart,
        Material::StarDust,
        Material::LegendShard,
        Material::MythShard,
    ];
    pub const CATALYSTS: [Material; 4] = [
        Material::Ember,
        Material::MoonTear,
        Material::DragonHeart,
        Material::StarDust,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Material::Metal => "metal",
            Material::Wood => "wood",
            Material::Cloth => "cloth",
            Material::Leather => "leather",
            Material::Gems => "gems",
            Material::Paper => "paper",
            Material::ArcaneDust => "arcane_dust",
            Material::Herbs => "herbs",
            Material::EssFire => "ess_fire",
            Material::EssIce => "ess_ice",
            Material::EssThunder => "ess_thunder",
            Material::EssHoly => "ess_holy",
            Material::EssWater => "ess_water",
            Material::EssEarth => "ess_earth",
            Material::EssWind => "ess_wind",
            Material::EssDark => "ess_dark",
            Material::Ember => "ember",
            Material::MoonTear => "moon_tear",
            Material::DragonHeart => "dragon_heart",
            Material::StarDust => "star_dust",
            Material::LegendShard => "legend_shard",
            Material::MythShard => "myth_shard",
        }
    }

    pub fn from_key(k: &str) -> Option<Material> {
        Material::ALL.into_iter().find(|m| m.key() == k)
    }

    pub fn name(self) -> &'static str {
        match self {
            Material::Metal => "Rottami di metallo",
            Material::Wood => "Legno lavorato",
            Material::Cloth => "Ritagli di stoffa",
            Material::Leather => "Strisce di cuoio",
            Material::Gems => "Schegge di gemma",
            Material::Paper => "Fogli di pergamena",
            Material::ArcaneDust => "Polvere arcana",
            Material::Herbs => "Erbe officinali",
            Material::EssFire => "Essenza di fuoco",
            Material::EssIce => "Essenza di ghiaccio",
            Material::EssThunder => "Essenza di fulmine",
            Material::EssHoly => "Essenza di luce",
            Material::EssWater => "Essenza d'acqua",
            Material::EssEarth => "Essenza di terra",
            Material::EssWind => "Essenza di vento",
            Material::EssDark => "Essenza d'ombra",
            Material::Ember => "Brace eterna",
            Material::MoonTear => "Lacrima lunare",
            Material::DragonHeart => "Cuore di drago",
            Material::StarDust => "Polvere di stella",
            Material::LegendShard => "Frammento leggendario",
            Material::MythShard => "Frammento mitico",
        }
    }

    /// Prezzo di riferimento (mercato e mercanti).
    pub fn price(self) -> i32 {
        match self {
            Material::Metal | Material::Wood | Material::Cloth | Material::Leather => 8,
            Material::Paper | Material::Herbs => 10,
            Material::Gems => 18,
            Material::ArcaneDust => 30,
            Material::Ember | Material::MoonTear => 260,
            Material::DragonHeart | Material::StarDust => 420,
            Material::LegendShard => 600,
            Material::MythShard => 2200,
            _ => 55,
        }
    }

    pub fn essence(e: Element) -> Material {
        match e {
            Element::Fire => Material::EssFire,
            Element::Ice => Material::EssIce,
            Element::Thunder => Material::EssThunder,
            Element::Holy => Material::EssHoly,
            Element::Water => Material::EssWater,
            Element::Earth => Material::EssEarth,
            Element::Wind => Material::EssWind,
            Element::Dark => Material::EssDark,
        }
    }

    pub fn of_family(f: Family) -> Material {
        match f {
            Family::Metal => Material::Metal,
            Family::Wood => Material::Wood,
            Family::Cloth => Material::Cloth,
            Family::Leather => Material::Leather,
            Family::Jewel => Material::Gems,
            Family::Paper => Material::Paper,
        }
    }
}

/// Quantità di materiali (lista ordinata, senza zeri).
pub type Bundle = Vec<(Material, i32)>;

pub fn add(b: &mut Bundle, m: Material, n: i32) {
    if n <= 0 {
        return;
    }
    match b.iter_mut().find(|(x, _)| *x == m) {
        Some(e) => e.1 += n,
        None => b.push((m, n)),
    }
    b.sort();
}

fn bundle(v: &[(Material, i32)]) -> Bundle {
    let mut b = Bundle::new();
    for &(m, n) in v {
        add(&mut b, m, n);
    }
    b
}

// ------------------------------------------------------------------ mestieri

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Craft {
    Smith,
    Enchanter,
    Alchemist,
    Jeweler,
}

pub const MAX_CRAFT_LEVEL: i32 = 20;

impl Craft {
    pub const ALL: [Craft; 4] = [
        Craft::Smith,
        Craft::Enchanter,
        Craft::Alchemist,
        Craft::Jeweler,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Craft::Smith => "smith",
            Craft::Enchanter => "enchanter",
            Craft::Alchemist => "alchemist",
            Craft::Jeweler => "jeweler",
        }
    }

    pub fn from_key(k: &str) -> Option<Craft> {
        Self::ALL.into_iter().find(|c| c.key() == k)
    }

    pub fn name(self) -> &'static str {
        match self {
            Craft::Smith => "Fabbro",
            Craft::Enchanter => "Incantatore",
            Craft::Alchemist => "Alchimista",
            Craft::Jeweler => "Gioielliere",
        }
    }

    pub fn perk(self) -> &'static str {
        match self {
            Craft::Smith => "tempra più sicura, fatture migliori, progetti di rarità più alta",
            Craft::Enchanter => "affissi di grado più alto, corruzioni meno rischiose",
            Craft::Alchemist => "qualità più alte e, a volte, una dose in più",
            Craft::Jeweler => "gemme estratte intatte e fusioni fortunate",
        }
    }
}

/// Livello di un mestiere dall'esperienza (1-20).
pub fn craft_level(xp: i32) -> i32 {
    (1..MAX_CRAFT_LEVEL)
        .take_while(|&l| xp >= craft_xp_for(l + 1))
        .count() as i32
        + 1
}

/// Esperienza totale per arrivare a un livello.
pub fn craft_xp_for(level: i32) -> i32 {
    15 * (level - 1) * level
}

// ------------------------------------------------------------------ smantellare

/// Materiali ottenuti smantellando un oggetto.
pub fn salvage(item: ItemRef) -> Bundle {
    let mut b = Bundle::new();
    let rarity = item.rarity() as i32;
    match item {
        ItemRef::Gen(g) => {
            add(
                &mut b,
                Material::of_family(g.base().family),
                1 + g.tier as i32,
            );
            add(&mut b, Material::ArcaneDust, rarity - 1 + g.plus as i32 / 2);
            for e in g.effects() {
                if let Effect::Element(x) | Effect::Resist(x) | Effect::Boost(x, _) = e {
                    add(&mut b, Material::essence(x), 1);
                }
            }
            if g.flaw().is_some() {
                add(&mut b, Material::EssDark, 1);
            }
            match g.rarity {
                Rarity::Epic if b.iter().all(|(m, _)| *m < Material::EssFire) => {
                    let e = Element::ALL[g.seed as usize % Element::ALL.len()];
                    add(&mut b, Material::essence(e), 1);
                }
                Rarity::Legendary => {
                    add(&mut b, Material::LegendShard, 1);
                    add(&mut b, catalyst_of(g.base().slot), 1);
                }
                Rarity::Mythic => {
                    add(&mut b, Material::MythShard, 1);
                    add(&mut b, Material::LegendShard, 2);
                    add(&mut b, catalyst_of(g.base().slot), 2);
                }
                _ => {}
            }
        }
        ItemRef::Fixed(f) => {
            let fam = BASES
                .iter()
                .find(|b| b.code == item.icon())
                .map_or(Family::Metal, |b| b.family);
            add(&mut b, Material::of_family(fam), 1 + f.def().price / 200);
            add(&mut b, Material::ArcaneDust, rarity - 1);
        }
        ItemRef::Use(c) => {
            let scroll = c.def().scroll;
            add(
                &mut b,
                if scroll {
                    Material::Paper
                } else {
                    Material::Herbs
                },
                1,
            );
            add(
                &mut b,
                Material::ArcaneDust,
                (rarity - 1).max(0) + c.tier as i32 / 2,
            );
        }
        ItemRef::Gem(g) => {
            add(&mut b, Material::Gems, 2 * g.purity as i32);
            add(&mut b, Material::ArcaneDust, g.purity as i32 - 2);
        }
    }
    b
}

fn catalyst_of(slot: Slot) -> Material {
    match slot {
        Slot::Weapon => Material::Ember,
        Slot::Armor => Material::DragonHeart,
        Slot::Head => Material::MoonTear,
        _ => Material::StarDust,
    }
}

/// Costo di un'operazione: materiali e monete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cost {
    pub materials: Bundle,
    pub coins: i32,
}

impl Cost {
    fn new(materials: &[(Material, i32)], coins: i32) -> Cost {
        Cost {
            materials: bundle(materials),
            coins,
        }
    }

    /// Sconto di mestiere: 1% per livello.
    pub fn for_level(mut self, level: i32) -> Cost {
        self.coins = self.coins * (101 - level.clamp(1, MAX_CRAFT_LEVEL)) / 100;
        self
    }
}

// ------------------------------------------------------------------ lavorazioni

/// Una lavorazione su un equipaggiamento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// Materiale di qualità superiore (livello +1).
    Refine,
    /// Rarità +1 e un affisso in più, fino a epico.
    Enchant,
    /// Tempra +1; dal +5 in poi può fallire. Con la brace non si perde nulla.
    Temper { protect: bool },
    /// Cambia un affisso con un altro a caso.
    Reforge(u8),
    /// Grado di un affisso +1.
    Hone(u8),
    /// Un incavo in più.
    Drill,
    /// Monta una gemma nel primo incavo vuoto.
    Socket(Gem),
    /// Toglie l'ultima gemma montata.
    Extract,
    /// Fattura +1.
    Polish,
    /// Toglie la maledizione.
    Purify,
    /// Maledice: gradi degli affissi +1 e un difetto; può costare un affisso.
    Corrupt,
    /// Fa entrare l'oggetto in un completo.
    Crest(u8),
    /// Da leggendario a mitico.
    Awaken,
}

/// Com'è andata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Done,
    /// Nessun effetto, materiali persi.
    Failed,
    /// L'oggetto è peggiorato.
    Worse,
}

/// Risultato di una lavorazione.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Work {
    pub gear: Gear,
    pub verdict: Verdict,
    /// Gemma restituita (estrazione).
    pub gem: Option<Gem>,
}

impl Op {
    pub fn craft(self) -> Craft {
        match self {
            Op::Refine | Op::Temper { .. } | Op::Polish => Craft::Smith,
            Op::Drill | Op::Socket(_) | Op::Extract => Craft::Jeweler,
            _ => Craft::Enchanter,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Op::Refine => "refine",
            Op::Enchant => "enchant",
            Op::Temper { .. } => "temper",
            Op::Reforge(_) => "reforge",
            Op::Hone(_) => "hone",
            Op::Drill => "drill",
            Op::Socket(_) => "socket",
            Op::Extract => "extract",
            Op::Polish => "polish",
            Op::Purify => "purify",
            Op::Corrupt => "corrupt",
            Op::Crest(_) => "crest",
            Op::Awaken => "awaken",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Op::Refine => "Raffina",
            Op::Enchant => "Incanta",
            Op::Temper { protect: false } => "Tempra",
            Op::Temper { protect: true } => "Tempra con brace",
            Op::Reforge(_) => "Riforgia",
            Op::Hone(_) => "Affina",
            Op::Drill => "Fora",
            Op::Socket(_) => "Incastona",
            Op::Extract => "Estrai gemma",
            Op::Polish => "Lucida",
            Op::Purify => "Purifica",
            Op::Corrupt => "Corrompi",
            Op::Crest(_) => "Blasona",
            Op::Awaken => "Risveglia",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Op::Refine => "materiale migliore: tutte le statistiche crescono",
            Op::Enchant => "rarità superiore e un affisso in più",
            Op::Temper { protect: false } => "+5% delle statistiche di base; dal +5 può scendere",
            Op::Temper { protect: true } => "come la tempra, ma un fallimento non fa danni",
            Op::Reforge(_) => "sostituisce l'affisso con un altro a caso",
            Op::Hone(_) => "alza di uno il grado dell'affisso",
            Op::Drill => "aggiunge un incavo per una gemma",
            Op::Socket(_) => "monta la gemma nel primo incavo vuoto",
            Op::Extract => "toglie l'ultima gemma montata",
            Op::Polish => "fattura migliore",
            Op::Purify => "scioglie la maledizione",
            Op::Corrupt => "affissi più forti in cambio di una maledizione",
            Op::Crest(_) => "l'oggetto entra a far parte di un completo",
            Op::Awaken => "da leggendario a mitico",
        }
    }

    /// Esperienza di mestiere.
    pub fn xp(self, g: &Gear) -> i32 {
        let base = match self {
            Op::Socket(_) | Op::Extract => 4,
            Op::Refine | Op::Polish | Op::Drill => 10,
            Op::Temper { .. } => 6 + g.plus as i32 * 2,
            Op::Awaken => 120,
            Op::Crest(_) => 40,
            _ => 12,
        };
        base + g.tier as i32 * 2 + g.rarity as i32 * 2
    }
}

/// Probabilità (%) che la tempra riesca.
pub fn temper_chance(plus: u8, level: i32) -> i32 {
    const PCT: [i32; MAX_PLUS as usize] = [100, 100, 95, 88, 78, 66, 54, 43, 33, 24];
    match PCT.get(plus as usize) {
        Some(p) => (p + level.clamp(1, MAX_CRAFT_LEVEL)).min(100),
        None => 0,
    }
}

/// Probabilità (%) di estrarre la gemma intatta.
pub fn extract_chance(level: i32) -> i32 {
    (55 + 3 * level.clamp(1, MAX_CRAFT_LEVEL)).min(100)
}

/// Probabilità (%) che la corruzione costi un affisso.
pub fn corrupt_risk(level: i32) -> i32 {
    (30 - level.clamp(1, MAX_CRAFT_LEVEL)).max(8)
}

/// Costo di una lavorazione, o il motivo per cui non si può fare.
pub fn cost(op: Op, g: &Gear) -> Result<Cost, &'static str> {
    use Material::*;
    let t = g.tier as i32 + 1;
    let r = g.rarity as i32 + 1;
    let family = Material::of_family(g.base().family);
    let has_affix = |i: u8| g.affixes.get(i as usize).is_some_and(|a| !a.is_empty());
    match op {
        Op::Refine => {
            if g.tier as usize + 1 >= TIERS {
                return Err("il materiale è già il migliore");
            }
            Ok(Cost::new(&[(family, 3 * t), (ArcaneDust, t / 2)], 60 * t))
        }
        Op::Enchant => {
            if g.legend().is_some() || g.rarity >= Rarity::Epic {
                return Err("la rarità non può salire così");
            }
            Ok(Cost::new(&[(ArcaneDust, 2 * r), (Gems, r)], 120 * r))
        }
        Op::Temper { protect } => {
            if g.plus >= MAX_PLUS {
                return Err("la tempra è già al massimo");
            }
            let p = g.plus as i32 + 1;
            let mut m = vec![(family, 1 + p), (ArcaneDust, (p + 1) / 2)];
            if p > 7 {
                m.push((StarDust, p - 7));
            }
            if protect {
                if g.plus < 5 {
                    return Err("fino al +5 la tempra non fa danni: la brace non serve");
                }
                m.push((Ember, 1));
            }
            Ok(Cost::new(&m, 40 * p * (1 + g.tier as i32 / 2)))
        }
        Op::Reforge(i) => {
            if !has_affix(i) {
                return Err("nessun affisso in quella posizione");
            }
            Ok(Cost::new(&[(ArcaneDust, 1 + r), (Gems, 1)], 70 * r))
        }
        Op::Hone(i) => {
            if !has_affix(i) {
                return Err("nessun affisso in quella posizione");
            }
            let a = g.affixes[i as usize];
            if a.rank >= 5 {
                return Err("l'affisso è già di grado V");
            }
            let k = a.rank as i32;
            let mut m = vec![(ArcaneDust, 1 + k)];
            if let Some(Effect::Element(x) | Effect::Resist(x) | Effect::Boost(x, _)) =
                a.def().effect
            {
                m.push((Material::essence(x), k));
            } else {
                m.push((Gems, k));
            }
            if k == 4 {
                m.push((MoonTear, 1));
            }
            Ok(Cost::new(&m, 90 * k))
        }
        Op::Drill => {
            if g.sockets >= g.max_sockets() {
                return Err("non c'è spazio per altri incavi");
            }
            let n = g.sockets as i32 + 1;
            let mut m = vec![(Gems, 4 * n), (Metal, 3 * n)];
            if n == 3 {
                m.push((StarDust, 1));
            }
            Ok(Cost::new(&m, 150 * n * n))
        }
        Op::Socket(_) => {
            if g.gems().len() >= g.sockets as usize {
                return Err("nessun incavo vuoto");
            }
            Ok(Cost::new(&[], 25 * r))
        }
        Op::Extract => {
            if g.gems().is_empty() {
                return Err("nessuna gemma da estrarre");
            }
            Ok(Cost::new(&[(Metal, 1)], 40 * r))
        }
        Op::Polish => {
            if g.make as usize + 1 >= MAKES.len() {
                return Err("la fattura è già magistrale");
            }
            let k = g.make as i32 + 1;
            let mut m = vec![(family, 2 * k), (ArcaneDust, k / 2)];
            if k == 5 {
                m.push((DragonHeart, 1));
            }
            Ok(Cost::new(&m, 60 * k * k / 2))
        }
        Op::Purify => {
            if g.flaw().is_none() {
                return Err("l'oggetto non è maledetto");
            }
            Ok(Cost::new(&[(EssHoly, 2 + r / 2), (ArcaneDust, 2)], 150 * r))
        }
        Op::Corrupt => {
            if g.flaw().is_some() {
                return Err("l'oggetto è già maledetto");
            }
            if g.affix_count() == 0 {
                return Err("serve almeno un affisso");
            }
            Ok(Cost::new(&[(EssDark, 2 + r / 2), (ArcaneDust, 1)], 80 * r))
        }
        Op::Crest(s) => {
            let Some(set) = SETS.get(s as usize) else {
                return Err("completo sconosciuto");
            };
            if g.rarity < Rarity::Rare {
                return Err("il blasone vuole un oggetto almeno raro");
            }
            if !set.bases.contains(&g.base().code) {
                return Err("questo tipo di oggetto non fa parte del completo");
            }
            if g.set().is_some_and(|x| x.code == set.code) {
                return Err("ne fa già parte");
            }
            Ok(Cost::new(
                &[(LegendShard, 1), (StarDust, 1), (ArcaneDust, 6)],
                800,
            ))
        }
        Op::Awaken => {
            if g.rarity != Rarity::Legendary {
                return Err("solo un leggendario si può risvegliare");
            }
            Ok(Cost::new(
                &[
                    (MythShard, 2),
                    (LegendShard, 3),
                    (catalyst_of(g.base().slot), 2),
                    (ArcaneDust, 20),
                ],
                6000,
            ))
        }
    }
}

/// Esegue una lavorazione (il costo si paga comunque).
pub fn work(op: Op, item: Gear, level: i32, rng: &mut Rng) -> Result<Work, &'static str> {
    cost(op, &item)?;
    let mut g = item;
    let mut verdict = Verdict::Done;
    let mut gem = None;
    let luck = level.clamp(1, MAX_CRAFT_LEVEL);
    match op {
        Op::Refine => g.tier += 1,
        Op::Enchant => {
            g.rarity = g.rarity.next().unwrap();
            gear::add_roll(&mut g, rng, luck);
            if g.rarity >= Rarity::Rare && g.seed == 0 {
                g.seed = 1 + rng.below(u16::MAX as u32) as u16;
            }
        }
        Op::Temper { protect } => {
            if rng.percent(temper_chance(g.plus, level)) {
                g.plus += 1;
            } else if g.plus > 5 && !protect {
                g.plus -= 1;
                verdict = Verdict::Worse;
            } else {
                verdict = Verdict::Failed;
            }
        }
        Op::Reforge(i) => {
            let i = i as usize;
            let old = g.affixes[i];
            g.affixes[i] = Roll::EMPTY;
            let pool: Vec<u8> = gear::affix_pool(&g)
                .into_iter()
                .filter(|&a| a != old.affix)
                .collect();
            if pool.is_empty() {
                return Err("nessun altro affisso possibile");
            }
            let a = pool[rng.below(pool.len() as u32) as usize];
            g.affixes[i] = Roll::new(a, gear::roll_rank(rng, luck).max(old.rank.min(3)));
            gear::sort_affixes(&mut g);
        }
        Op::Hone(i) => g.affixes[i as usize].rank += 1,
        Op::Drill => g.sockets += 1,
        Op::Socket(x) => {
            let free = g.gems.iter().position(|s| s.is_none()).unwrap();
            g.gems[free] = Some(x);
        }
        Op::Extract => {
            let last = g.gems.iter().rposition(|s| s.is_some()).unwrap();
            let x = g.gems[last].take().unwrap();
            if rng.percent(extract_chance(level)) {
                gem = Some(x);
            } else if x.purity > 1 {
                gem = Some(Gem::new(x.kind, x.purity - 1));
                verdict = Verdict::Worse;
            } else {
                verdict = Verdict::Failed;
            }
        }
        Op::Polish => g.make += 1,
        Op::Purify => g.flaw = gear::NONE,
        Op::Corrupt => {
            gear::curse(&mut g, rng);
            if g.affix_count() > 1 && rng.percent(corrupt_risk(level)) {
                let i = rng.below(g.affix_count() as u32) as usize;
                g.affixes[i] = Roll::EMPTY;
                gear::sort_affixes(&mut g);
                verdict = Verdict::Worse;
            }
        }
        Op::Crest(s) => g.set = s,
        Op::Awaken => {
            g.rarity = Rarity::Mythic;
            gear::add_roll(&mut g, rng, luck + 10);
            gear::add_roll(&mut g, rng, luck + 10);
        }
    }
    Ok(Work {
        gear: g,
        verdict,
        gem,
    })
}

// ------------------------------------------------------------------ gemme e trasmutazione

/// Fusione: tre gemme uguali ne fanno una più pura; a volte di due gradi.
pub fn fuse_cost(g: Gem) -> Option<Cost> {
    gem::fuse(g)?;
    Some(Cost::new(
        &[(Material::ArcaneDust, g.purity as i32)],
        40 * g.purity as i32 * g.purity as i32,
    ))
}

pub fn fuse(g: Gem, level: i32, rng: &mut Rng) -> Option<Gem> {
    let up = gem::fuse(g)?;
    if rng.percent(level.clamp(1, MAX_CRAFT_LEVEL)) {
        return gem::fuse(up).or(Some(up));
    }
    Some(up)
}

pub const TRANSMUTE_COUNT: usize = 3;

/// Tre equipaggiamenti della stessa rarità (fino a epico).
pub fn transmute_cost(items: &[Gear]) -> Result<Cost, &'static str> {
    if items.len() != TRANSMUTE_COUNT {
        return Err("servono tre oggetti");
    }
    let r = items[0].rarity;
    if items.iter().any(|g| g.rarity != r) {
        return Err("devono avere tutti la stessa rarità");
    }
    if r >= Rarity::Legendary {
        return Err("leggendari e mitici non si trasmutano");
    }
    let k = r as i32 + 1;
    let mut m = vec![(Material::ArcaneDust, 2 * k)];
    if r == Rarity::Epic {
        m.push((Material::StarDust, 1));
        m.push((Material::LegendShard, 1));
    }
    Ok(Cost::new(&m, 100 * k * k))
}

/// Il risultato è della rarità superiore, del materiale migliore fra i tre e
/// dello stesso tipo di uno dei tre (per gli epici: un oggetto unico a caso).
pub fn transmute(items: &[Gear], level: i32, rng: &mut Rng) -> Result<Gear, &'static str> {
    transmute_cost(items)?;
    let rarity = items[0].rarity.next().unwrap();
    let tier = items.iter().map(|g| g.tier).max().unwrap();
    let luck = level.clamp(1, MAX_CRAFT_LEVEL);
    if rarity == Rarity::Legendary {
        return Ok(gear::roll_gear(rng, tier, rarity, luck, None));
    }
    let base = items[rng.below(items.len() as u32) as usize].base;
    Ok(gear::roll_on_base(rng, base, tier, rarity, luck))
}

// ------------------------------------------------------------------ progetti

/// Rarità massima dei progetti secondo il livello del fabbro.
pub fn blueprint_rarity(level: i32) -> Rarity {
    match level {
        ..=3 => Rarity::Uncommon,
        4..=9 => Rarity::Rare,
        _ => Rarity::Epic,
    }
}

/// Livello massimo del materiale dei progetti.
pub fn blueprint_tier(level: i32) -> u8 {
    (1 + level / 4).clamp(1, TIERS as i32 - 1) as u8
}

pub fn forge_cost(base: u8, tier: u8, rarity: Rarity, essence: Option<Element>) -> Option<Cost> {
    let b = BASES.get(base as usize)?;
    if tier as usize >= TIERS || rarity > Rarity::Epic {
        return None;
    }
    let (t, r) = (tier as i32 + 1, rarity as i32 + 1);
    let mut m = vec![
        (Material::of_family(b.family), 4 + 3 * t),
        (Material::ArcaneDust, 2 * (r - 1)),
    ];
    if let Some(e) = essence {
        m.push((Material::essence(e), r));
    }
    if rarity == Rarity::Epic {
        m.push((catalyst_of(b.slot), 1));
    }
    Some(Cost::new(&m, 50 * t * r))
}

/// Forgia una base scelta. L'essenza garantisce un affisso di quell'elemento.
pub fn forge(
    base: u8,
    tier: u8,
    rarity: Rarity,
    essence: Option<Element>,
    level: i32,
    rng: &mut Rng,
) -> Result<Gear, &'static str> {
    if forge_cost(base, tier, rarity, essence).is_none() {
        return Err("progetto impossibile");
    }
    if rarity > blueprint_rarity(level) || tier > blueprint_tier(level) {
        return Err("serve un fabbro più esperto");
    }
    let luck = level.clamp(1, MAX_CRAFT_LEVEL);
    let mut g = gear::roll_on_base(rng, base, tier, rarity, luck);
    // Le mani del fabbro non maledicono.
    g.flaw = gear::NONE;
    g.make = g.make.max(gear::NORMAL_MAKE);
    if let Some(e) = essence.filter(|_| rarity > Rarity::Common) {
        let themed = |a: u8| {
            matches!(AFFIXES[a as usize].effect,
                Some(Effect::Element(x) | Effect::Resist(x) | Effect::Boost(x, _)) if x == e)
        };
        if !g.rolls().any(|r| themed(r.affix)) {
            // Il primo affisso cede il posto a uno dell'elemento scelto.
            g.affixes[0] = Roll::EMPTY;
            let pool: Vec<u8> = gear::affix_pool(&g)
                .into_iter()
                .filter(|&a| themed(a))
                .collect();
            if pool.is_empty() {
                gear::add_roll(&mut g, rng, luck);
            } else {
                let a = pool[rng.below(pool.len() as u32) as usize];
                g.affixes[0] = Roll::new(a, gear::roll_rank(rng, luck));
            }
            gear::sort_affixes(&mut g);
        }
    }
    Ok(g)
}

// ------------------------------------------------------------------ alchimia

/// Ricetta di alchimia: un consumabile di una certa qualità.
pub struct Recipe {
    pub code: &'static str,
    /// Codice del consumabile prodotto.
    pub makes: &'static str,
    pub materials: &'static [(Material, i32)],
    pub coins: i32,
}

macro_rules! recipe {
    ($code:literal, [$(($m:ident, $n:literal)),*], $coins:literal) => {
        Recipe { code: $code, makes: $code, materials: &[$((Material::$m, $n)),*], coins: $coins }
    };
}

pub static RECIPES: [Recipe; 34] = [
    recipe!("pozione", [(Herbs, 2)], 10),
    recipe!("etere", [(Herbs, 2), (ArcaneDust, 1)], 20),
    recipe!("rimedio", [(Herbs, 3)], 15),
    recipe!("essenza", [(Herbs, 3), (ArcaneDust, 3), (Gems, 1)], 80),
    recipe!("elisir", [(Herbs, 5), (ArcaneDust, 5), (Gems, 2)], 150),
    recipe!("bomba", [(Metal, 2), (ArcaneDust, 1)], 25),
    recipe!("gelo", [(Herbs, 1), (Gems, 1), (ArcaneDust, 1)], 25),
    recipe!("tossina", [(Herbs, 3), (Leather, 1)], 20),
    recipe!("sonno", [(Herbs, 2), (Cloth, 2), (ArcaneDust, 1)], 40),
    recipe!("otre", [(Leather, 2)], 10),
    recipe!("sfera", [(Metal, 2), (EssThunder, 1)], 35),
    recipe!("ombra", [(Herbs, 2), (EssDark, 1)], 45),
    recipe!("fumo", [(Cloth, 2), (Herbs, 1)], 25),
    recipe!("benedetta", [(Herbs, 2), (EssHoly, 1)], 45),
    recipe!("siero", [(Herbs, 3), (ArcaneDust, 1)], 30),
    recipe!("sabbia", [(Gems, 3), (ArcaneDust, 4), (EssWind, 1)], 120),
    recipe!("rovo", [(Herbs, 2), (Wood, 2)], 15),
    recipe!("p_fiamma", [(Paper, 2), (ArcaneDust, 1)], 30),
    recipe!("p_gelo", [(Paper, 2), (ArcaneDust, 1)], 30),
    recipe!("p_cura", [(Paper, 2), (Herbs, 1)], 25),
    recipe!("p_folgore", [(Paper, 3), (ArcaneDust, 2)], 60),
    recipe!("p_egida", [(Paper, 2), (Metal, 1), (ArcaneDust, 1)], 35),
    recipe!("p_ritorno", [(Paper, 4), (ArcaneDust, 4), (Herbs, 3)], 160),
    recipe!("p_meteora", [(Paper, 5), (ArcaneDust, 6), (Gems, 2)], 220),
    recipe!("p_torrente", [(Paper, 2), (EssWater, 1)], 40),
    recipe!("p_pioggia", [(Paper, 2), (Herbs, 1)], 20),
    recipe!("p_ciclone", [(Paper, 4), (EssWind, 3)], 150),
    recipe!("p_globo", [(Paper, 3), (EssThunder, 2)], 90),
    recipe!("p_stella", [(Paper, 3), (EssHoly, 2)], 100),
    recipe!("p_consacra", [(Paper, 3), (EssHoly, 1), (Herbs, 2)], 90),
    recipe!("p_condanna", [(Paper, 4), (EssDark, 3)], 170),
    recipe!("p_miasma", [(Paper, 3), (EssDark, 1), (Herbs, 3)], 80),
    recipe!("p_frana", [(Paper, 2), (EssEarth, 1)], 40),
    recipe!("p_terremoto", [(Paper, 4), (EssEarth, 3)], 150),
];

/// Qualità massima producibile da un alchimista alle prime armi (I-III).
pub const MAX_BREW_TIER: u8 = 2;

/// Qualità massima per livello del mestiere: IV dal 6, V dal 12, VI dal 18.
pub fn brew_tier(level: i32) -> u8 {
    MAX_BREW_TIER + (level >= 6) as u8 + (level >= 12) as u8 + (level >= 18) as u8
}

/// Probabilità (%) di ottenere una dose in più.
pub fn bonus_brew_chance(level: i32) -> i32 {
    5 + 2 * level.clamp(1, MAX_CRAFT_LEVEL)
}

impl Recipe {
    pub fn find(code: &str) -> Option<&'static Recipe> {
        RECIPES.iter().find(|r| r.code == code)
    }

    /// Costo per la qualità `tier` (0 = I): materiali e monete crescono con la qualità.
    pub fn cost(&self, tier: u8) -> Cost {
        let k = tier as i32 + 1;
        Cost {
            materials: self.materials.iter().map(|&(m, n)| (m, n * k)).collect(),
            coins: self.coins * k,
        }
    }

    pub fn product(&self, tier: u8) -> Option<ItemRef> {
        let kind = CONSUMABLES.iter().position(|c| c.code == self.makes)? as u8;
        Some(ItemRef::Use(Consumable {
            kind,
            tier: tier.min(TIERS as u8 - 1),
        }))
    }
}

// ------------------------------------------------------------------ bottino di battaglia

/// Erbe a fine partita: 1, più 1 se si vince.
pub fn herbs_reward(win: bool) -> i32 {
    1 + win as i32
}

/// Materiali di fine partita: erbe, essenze e, di rado, un catalizzatore.
/// `elite`: era in campo una nemesi o un campione abbattuto.
pub fn battle_materials(rng: &mut Rng, win: bool, level: i32, elite: bool) -> Bundle {
    let mut b = Bundle::new();
    add(&mut b, Material::Herbs, herbs_reward(win));
    let essence = |rng: &mut Rng| {
        Material::essence(Element::ALL[rng.below(Element::ALL.len() as u32) as usize])
    };
    if rng.percent(if win { 60 } else { 25 }) {
        let m = essence(rng);
        add(&mut b, m, 1 + (level >= 20) as i32);
    }
    if win && rng.percent(6 + level / 5 + if elite { 25 } else { 0 }) {
        let m = Material::CATALYSTS[rng.below(4) as usize];
        add(&mut b, m, 1);
    }
    if win && elite {
        if rng.percent(20) {
            add(&mut b, Material::LegendShard, 1);
        }
        if rng.percent(4) {
            add(&mut b, Material::MythShard, 1);
        }
    }
    b
}

/// Classi che possono usare una base (per il catalogo dei progetti).
pub fn wearers(base: u8) -> Vec<Class> {
    Class::ALL
        .into_iter()
        .filter(|c| BASES[base as usize].usable_by(*c))
        .collect()
}

/// Un affisso è un aggettivo (altrimenti è un complemento).
pub fn is_prefix(affix: u8) -> bool {
    matches!(AFFIXES[affix as usize].form, Form::Prefix(..))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gear::roll_item;

    #[test]
    fn every_recipe_makes_a_real_consumable() {
        for r in &RECIPES {
            for t in 0..TIERS as u8 {
                assert!(r.product(t).is_some(), "{}", r.code);
            }
            assert!(!r.cost(0).materials.is_empty());
            // Produrre costa meno che comprare.
            let c = r.cost(0);
            let value: i32 = c.materials.iter().map(|(m, n)| m.price() * n).sum::<i32>() + c.coins;
            let price = r.product(0).unwrap().price();
            assert!(value < price * 2, "{}: {value} contro {price}", r.code);
        }
        assert_eq!(brew_tier(1), 2);
        assert_eq!(brew_tier(20), 5);
        assert_eq!(craft_level(0), 1);
        assert_eq!(craft_level(craft_xp_for(20)), 20);
        assert_eq!(craft_level(craft_xp_for(7) - 1), 6);
    }

    /// Ogni lavorazione permessa dà un oggetto valido, con chiave stabile.
    #[test]
    fn all_operations_keep_items_valid() {
        let mut rng = Rng::new(9);
        let mut done = std::collections::HashMap::new();
        for i in 0..4000 {
            let ItemRef::Gen(g) = roll_item(&mut rng, 1 + i % 50, 12) else {
                continue;
            };
            assert!(!salvage(ItemRef::Gen(g)).is_empty());
            let gem = gem::roll(&mut rng, 3, 0);
            let mut ops = vec![
                Op::Refine,
                Op::Enchant,
                Op::Temper { protect: false },
                Op::Temper { protect: true },
                Op::Reforge(0),
                Op::Hone(0),
                Op::Drill,
                Op::Socket(gem),
                Op::Extract,
                Op::Polish,
                Op::Purify,
                Op::Corrupt,
                Op::Awaken,
            ];
            ops.extend((0..SETS.len() as u8).map(Op::Crest));
            for op in ops {
                let Ok(w) = work(op, g, 5, &mut rng) else {
                    continue;
                };
                *done.entry(op.key()).or_insert(0) += 1;
                let it = ItemRef::Gen(w.gear);
                assert_eq!(
                    ItemRef::from_key(&it.key()),
                    Some(it),
                    "{op:?} {}",
                    it.key()
                );
                if w.verdict == Verdict::Done && op != Op::Corrupt {
                    match op {
                        Op::Refine | Op::Polish | Op::Temper { .. } => {
                            let (a, b) = (g.bonus(), w.gear.bonus());
                            // Le penalità di base (corazze pesanti) crescono anch'esse.
                            let power = |s: &crate::class::Stats| {
                                s.atk.max(0) + s.mag.max(0) + s.def.max(0) + s.max_hp.max(0)
                            };
                            assert!(power(&b) >= power(&a), "{op:?} {}", it.key());
                            assert!(it.price() >= ItemRef::Gen(g).price());
                        }
                        Op::Enchant | Op::Awaken => {
                            assert_eq!(it.rarity() as i32, g.rarity as i32 + 1);
                        }
                        _ => {}
                    }
                }
            }
        }
        assert!(done.len() >= 12, "{done:?}");
    }

    #[test]
    fn forging_and_transmuting() {
        let mut rng = Rng::new(4);
        for base in 0..BASES.len() as u8 {
            assert!(!wearers(base).is_empty());
            for e in Element::ALL {
                let g = forge(base, 2, Rarity::Rare, Some(e), 8, &mut rng).unwrap();
                assert_eq!(g.base, base);
                assert!(g.flaw().is_none());
                let it = ItemRef::Gen(g);
                assert_eq!(ItemRef::from_key(&it.key()), Some(it));
            }
        }
        assert!(forge(0, 5, Rarity::Epic, None, 1, &mut rng).is_err());
        for r in [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic] {
            let v: Vec<Gear> = (0..3)
                .map(|_| gear::roll_gear(&mut rng, 2, r, 0, None))
                .collect();
            assert_eq!(
                transmute(&v, 3, &mut rng).unwrap().rarity as i32,
                r as i32 + 1
            );
        }
    }
}
