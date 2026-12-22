//! Squadre predefinite (demo, test, bilanciamento).

use crate::class::{Class, MAX_LEVEL};
use crate::gear::{self, BASES, ItemRef, Rarity};
use crate::item::{ItemId, Slot};
use crate::job::{Picks, Reflex};
use crate::omen::Omen;
use crate::persona;
use crate::rng::Rng;
use crate::unit::UnitSetup;

/// Squadra di 4 classi base con equipaggiamento che insegna un'abilità ciascuno.
pub fn demo_party(team: u8, level: i32, names: [&str; 4]) -> Vec<UnitSetup> {
    use ItemId::*;
    let kits: [(Class, [ItemId; 2]); 4] = [
        (Class::Vanguard, [Greatblade, Chainmail]),
        (Class::Scout, [Longbow, Leather]),
        (Class::Arcanist, [StormRod, Robe]),
        (Class::Mender, [SunStaff, Robe]),
    ];
    kits.iter()
        .zip(names)
        .map(|((class, kit), name)| UnitSetup::new(name, team, *class, level).with_equipment(kit))
        .collect()
}

/// Equipaggiamento tipico per classe (nemici e squadre generate).
pub fn class_kit(class: Class) -> Vec<ItemRef> {
    use ItemId::*;
    let fixed = |a: ItemId, b: ItemId| vec![ItemRef::from(a), ItemRef::from(b)];
    let generated = |w: &str, a: &str| -> Vec<ItemRef> {
        [w, a]
            .iter()
            .filter_map(|c| crate::gear::common(c, 1))
            .collect()
    };
    match class {
        Class::Vanguard => fixed(Greatblade, Chainmail),
        Class::Scout => fixed(Longbow, Leather),
        Class::Arcanist => fixed(StormRod, Robe),
        Class::Mender => fixed(SunStaff, Robe),
        Class::Runeblade => fixed(RuneSaber, Chainmail),
        Class::Warden => fixed(VotiveMace, WardenPlate),
        Class::Shadowblade => generated("pug", "gia"),
        Class::Dragoon => generated("lan", "bri"),
        Class::Bard => generated("arc", "giu"),
        Class::Alchemist => generated("bac", "ves"),
        Class::Geomancer => generated("bas", "usb"),
        Class::Summoner => generated("ver", "ves"),
        Class::Ascetic => generated("tir", "csc"),
        Class::Necromancer => generated("fac", "ves"),
        Class::Chronomancer => generated("clx", "ves"),
        Class::Bladedancer => generated("ven", "csc"),
        Class::Berserker => generated("ama", "giu"),
        Class::Engineer => generated("spf", "gre"),
        Class::Stormcaller => generated("tri", "csc"),
        Class::Oracle => generated("sfe", "ves"),
    }
}

/// Equipaggiamento casuale adatto a classe e livello. `power` 0-20: spinta
/// verso le rarità alte. I pezzi crescono col livello: prima arma e armatura,
/// poi copricapo (dal 5) e accessorio (dal 9).
pub fn random_kit(rng: &mut Rng, class: Class, level: i32, power: i32) -> Vec<ItemRef> {
    let slots: &[Slot] = match level {
        ..=4 => &[Slot::Weapon, Slot::Armor],
        5..=8 => &[Slot::Weapon, Slot::Armor, Slot::Head],
        _ => &Slot::ALL,
    };
    slots
        .iter()
        .filter_map(|&slot| {
            let pool: Vec<u8> = (0..BASES.len() as u8)
                .filter(|&i| BASES[i as usize].slot == slot && BASES[i as usize].usable_by(class))
                .collect();
            let base = *pool.get(rng.below(pool.len().max(1) as u32) as usize)?;
            let rarity = gear::roll_rarity(rng, power).min(Rarity::Epic);
            let tier = gear::tier_for_level(level);
            Some(ItemRef::Gen(gear::roll_on_base(rng, base, tier, rarity, 0)))
        })
        .collect()
}

/// Un avversario generato: personaggio, equipaggiamento, talenti, reazione e
/// seconda scuola secondo il livello. `power` 0-20.
pub fn foe(rng: &mut Rng, team: u8, class: Class, level: i32, power: i32) -> UnitSetup {
    let level = level.clamp(1, MAX_LEVEL);
    let p = persona::generate(rng, class);
    let mut u = UnitSetup::new(p.name, team, class, level);
    u.people = p.people;
    u.temper = Some(p.temper);
    u.equipment = random_kit(rng, class, level, power);
    // Abilità padroneggiate: circa una ogni quattro livelli.
    let mut school = class.learnable().to_vec();
    for _ in 0..(level / 4 + power / 8).min(school.len() as i32) {
        let i = rng.below(school.len() as u32) as usize;
        u.mastered.push(school.remove(i));
    }
    let rank = 1 + (level + power / 2) / 5;
    u.talents = Picks::random(rng, rank);
    if level >= 8 {
        u.reflex = Some(if rng.percent(60) {
            Reflex::of(class)
        } else {
            Reflex::ALL[rng.below(Reflex::ALL.len() as u32) as usize]
        });
    }
    if level >= 12 && rng.percent(50) {
        let second = Class::ALL[rng.below(Class::ALL.len() as u32) as usize];
        if second != class {
            u.second = Some(second);
            let l = second.learnable();
            u.mastered.push(l[rng.below(l.len() as u32) as usize]);
        }
    }
    u
}

/// Avversario d'eccezione: più esperto, meglio armato, con un'eredità.
pub fn elite(rng: &mut Rng, team: u8, class: Class, level: i32) -> UnitSetup {
    let mut u = foe(rng, team, class, level + 2, 14);
    u.elite = true;
    u.legacies = vec![class];
    u
}

/// Che cosa rende particolare una missione.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissionKind {
    /// Una banda mista.
    Skirmish,
    /// Un campione e la sua scorta: abbatterlo basta.
    Hunt,
    /// Tutti della stessa classe.
    Brotherhood,
    /// Tutti dello stesso popolo.
    Clan,
    /// Pochi, ma eccezionali.
    Duelists,
    /// Tanti, ma deboli.
    Horde,
}

/// Missione cooperativa generata da seed: nemici scalati sulla squadra alleata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mission {
    pub name: String,
    pub difficulty: u8,
    pub kind: MissionKind,
    /// Livello di riferimento dei nemici.
    pub level: i32,
    /// Nemici (squadra 1).
    pub enemies: Vec<UnitSetup>,
    /// Indice del campione dentro `enemies`, se la missione è una caccia.
    pub champion: Option<usize>,
    pub statutes: usize,
    pub omen: Option<Omen>,
}

pub const MAX_DIFFICULTY: u8 = 5;

pub fn difficulty_name(d: u8) -> &'static str {
    match d {
        1 => "Normale",
        2 => "Ardua",
        3 => "Leggendaria",
        4 => "Mitica",
        _ => "Abissale",
    }
}

const PLACES: [&str; 24] = [
    "della gola",
    "del guado",
    "delle rovine",
    "del passo",
    "della torre",
    "del bosco morto",
    "del ponte di corda",
    "della cava",
    "del mulino",
    "della palude",
    "del santuario",
    "delle sette pietre",
    "del relitto",
    "della miniera allagata",
    "del vigneto",
    "della porta nord",
    "del cimitero",
    "della diga",
    "del faro spento",
    "dell'osteria bruciata",
    "del cratere",
    "del giardino d'inverno",
    "della via dei pellegrini",
    "del mercato vuoto",
];

pub fn mission(seed: u64, allies: &[UnitSetup], difficulty: u8) -> Mission {
    let d = difficulty.clamp(1, MAX_DIFFICULTY);
    let mut rng = Rng::new(seed ^ 0x6d69_7373);
    let n = allies.len().max(1);
    let avg = allies.iter().map(|u| u.level).sum::<i32>() / n as i32;
    let level = (avg.max(1) + [0, 1, 2, 3, 3][d as usize - 1]).clamp(1, MAX_LEVEL);
    let power = 3 * (d as i32 - 1);
    let count = (n.max(3) + [0, 0, 0, 0, 1][d as usize - 1]).min(8);
    // Le prime missioni restano fra le classi semplici.
    let pool: &[Class] = if d >= 2 || avg >= 5 {
        &Class::ALL
    } else {
        &Class::ALL[..4]
    };
    let kind = match rng.below(100) {
        ..=29 => MissionKind::Skirmish,
        30..=59 => MissionKind::Hunt,
        60..=69 => MissionKind::Brotherhood,
        70..=79 => MissionKind::Clan,
        80..=89 if avg >= 4 => MissionKind::Duelists,
        90.. if avg >= 4 => MissionKind::Horde,
        _ => MissionKind::Skirmish,
    };
    let place = PLACES[rng.below(PLACES.len() as u32) as usize];
    let class = |rng: &mut Rng| pool[rng.below(pool.len() as u32) as usize];
    let mut champion = None;
    let (name, enemies) = match kind {
        MissionKind::Skirmish => {
            let v = (0..count)
                .map(|_| {
                    let c = class(&mut rng);
                    foe(&mut rng, 1, c, level, power)
                })
                .collect();
            (format!("Assedio {place}"), v)
        }
        MissionKind::Hunt => {
            let c = class(&mut rng);
            let boss = elite(&mut rng, 1, c, level + 1);
            champion = Some(0);
            let name = format!("Caccia a {}", boss.name);
            let mut v = vec![boss];
            for _ in 1..count {
                let c = class(&mut rng);
                v.push(foe(&mut rng, 1, c, level - 1, power));
            }
            (name, v)
        }
        MissionKind::Brotherhood => {
            let c = class(&mut rng);
            let v = (0..count)
                .map(|_| foe(&mut rng, 1, c, level, power))
                .collect();
            (format!("La confraternita {place}: {}", c.name()), v)
        }
        MissionKind::Clan => {
            let mut v: Vec<UnitSetup> = Vec::new();
            for _ in 0..count {
                let c = class(&mut rng);
                let mut u = foe(&mut rng, 1, c, level, power);
                if let Some(first) = v.first() {
                    u.people = first.people;
                    u.name = persona::given_name(&mut rng, first.people);
                }
                v.push(u);
            }
            (format!("Il clan {place}"), v)
        }
        MissionKind::Duelists => {
            let v = (0..(count - 1).max(2))
                .map(|_| {
                    let c = class(&mut rng);
                    foe(&mut rng, 1, c, level + 2, power + 8)
                })
                .collect();
            (format!("I duellanti {place}"), v)
        }
        MissionKind::Horde => {
            let v = (0..(count + 2).min(8))
                .map(|_| {
                    let c = class(&mut rng);
                    foe(&mut rng, 1, c, level - 3, 0)
                })
                .collect();
            (format!("L'orda {place}"), v)
        }
    };
    Mission {
        name,
        difficulty: d,
        kind,
        level,
        enemies,
        champion,
        statutes: if d >= 2 { 2 } else { 1 },
        omen: Omen::roll(&mut rng),
    }
}

/// Squadra che usa le abilità di status (test e bilanciamento).
pub fn status_party(team: u8, level: i32, names: [&str; 4]) -> Vec<UnitSetup> {
    use ItemId::*;
    let kits: [(Class, [ItemId; 2]); 4] = [
        (Class::Vanguard, [Greatblade, WarHorn]),
        (Class::Scout, [SerpentBow, Leather]),
        (Class::Arcanist, [QuietRod, Robe]),
        (Class::Mender, [SproutStaff, WhiteVestment]),
    ];
    kits.iter()
        .zip(names)
        .map(|((class, kit), name)| UnitSetup::new(name, team, *class, level).with_equipment(kit))
        .collect()
}
