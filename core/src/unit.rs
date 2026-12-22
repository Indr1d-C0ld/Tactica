//! Unità in battaglia e contatori statistici (base per le statistiche persistenti).

use crate::ability::AbilityId;
use crate::class::{Class, MAX_LEVEL, Stats};
use crate::gear::{ItemRef, Perks};
use crate::item::sanitize_loadout;
use crate::job::{Picks, Reflex, legacy};
use crate::map::{Dir, Pos, Terrain};
use crate::people::People;
use crate::persona::Temper;
use crate::sets::active_bonuses;
use crate::status::Status;

pub type UnitId = u32;

pub const XP_PER_LEVEL: i32 = 100;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Condition {
    Active,
    Defeated,
    Expelled,
}

/// Contatori per unità: alimentano le statistiche personali e globali sul server.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub damage_dealt: i32,
    pub damage_taken: i32,
    pub healing_done: i32,
    pub kills: i32,
    pub actions: i32,
    pub misses: i32,
    pub violations: i32,
    pub xp_gained: i32,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitSetup {
    pub name: String,
    pub team: u8,
    pub class: Class,
    pub level: i32,
    /// Esperienza accumulata verso il prossimo livello (progressione persistente).
    #[cfg_attr(feature = "serde", serde(default))]
    pub xp: i32,
    /// Equipaggiamento (al massimo un oggetto per slot, adatto alla classe).
    #[cfg_attr(feature = "serde", serde(default))]
    pub equipment: Vec<ItemRef>,
    /// Abilità padroneggiate (di qualsiasi scuola; si usano quelle della classe attuale).
    #[cfg_attr(feature = "serde", serde(default))]
    pub mastered: Vec<AbilityId>,
    /// Borsa di battaglia: consumabili (al massimo `BAG_SLOTS`).
    #[cfg_attr(feature = "serde", serde(default))]
    pub bag: Vec<ItemRef>,
    /// Popolo (statistiche, movimento, terreni).
    #[cfg_attr(feature = "serde", serde(default))]
    pub people: People,
    /// Seconda scuola: se ne usano l'innata e le abilità padroneggiate.
    #[cfg_attr(feature = "serde", serde(default))]
    pub second: Option<Class>,
    /// Reazione portata in battaglia.
    #[cfg_attr(feature = "serde", serde(default))]
    pub reflex: Option<Reflex>,
    /// Talenti scelti nella classe attuale.
    #[cfg_attr(feature = "serde", serde(default))]
    pub talents: Picks,
    /// Classi portate al grado massimo (doni permanenti).
    #[cfg_attr(feature = "serde", serde(default))]
    pub legacies: Vec<Class>,
    /// Carattere, per l'IA e le battute (`None`: quello naturale della classe).
    #[cfg_attr(feature = "serde", serde(default))]
    pub temper: Option<Temper>,
    /// Campione o nemesi: resiste alla Condanna e lascia un bottino migliore.
    #[cfg_attr(feature = "serde", serde(default))]
    pub elite: bool,
}

impl UnitSetup {
    pub fn new(name: impl Into<String>, team: u8, class: Class, level: i32) -> Self {
        UnitSetup {
            name: name.into(),
            team,
            class,
            level,
            xp: 0,
            equipment: Vec::new(),
            mastered: Vec::new(),
            bag: Vec::new(),
            people: People::Human,
            second: None,
            reflex: None,
            talents: Picks::default(),
            legacies: Vec::new(),
            temper: None,
            elite: false,
        }
    }

    pub fn with_equipment(mut self, items: &[impl Into<ItemRef> + Copy]) -> Self {
        self.equipment = items.iter().map(|&i| i.into()).collect();
        self
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub id: UnitId,
    pub name: String,
    pub team: u8,
    pub class: Class,
    pub level: i32,
    pub xp: i32,
    pub equipment: Vec<ItemRef>,
    pub mastered: Vec<AbilityId>,
    /// Consumabili ancora nella borsa (`None` = già usato).
    #[cfg_attr(feature = "serde", serde(default))]
    pub bag: Vec<Option<ItemRef>>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub people: People,
    pub stats: Stats,
    pub hp: i32,
    pub mp: i32,
    pub pos: Pos,
    pub facing: Dir,
    pub ct: i32,
    pub condition: Condition,
    pub suspended: i32,
    pub penalties: i32,
    pub tally: Tally,
    /// Status attivi con i turni rimanenti (ordine d'arrivo, deterministico).
    #[cfg_attr(feature = "serde", serde(default))]
    pub statuses: Vec<(Status, i32)>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub second: Option<Class>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub reflex: Option<Reflex>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub talents: Picks,
    #[cfg_attr(feature = "serde", serde(default))]
    pub legacies: Vec<Class>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub temper: Option<Temper>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub elite: bool,
    /// Reazione «una volta per battaglia» già spesa.
    #[cfg_attr(feature = "serde", serde(default))]
    pub reflex_spent: bool,
    /// Ultima resistenza degli oggetti già spesa.
    #[cfg_attr(feature = "serde", serde(default))]
    pub undying_spent: bool,
    /// Ultimo nemico che l'ha ferito.
    #[cfg_attr(feature = "serde", serde(default))]
    pub last_hit_by: Option<UnitId>,
    /// Somma di oggetti, completi e talenti: si ricalcola, non si trasmette.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub perks: Perks,
}

impl Unit {
    pub fn new(id: UnitId, setup: &UnitSetup, pos: Pos, facing: Dir) -> Self {
        let level = setup.level.clamp(1, MAX_LEVEL);
        let equipment = sanitize_loadout(setup.class, &setup.equipment);
        let stats = full_stats(setup, level, &equipment);
        let mut u = Unit {
            id,
            name: setup.name.clone(),
            team: setup.team,
            class: setup.class,
            level,
            xp: setup.xp.clamp(0, XP_PER_LEVEL - 1),
            equipment,
            mastered: setup.mastered.clone(),
            bag: setup
                .bag
                .iter()
                .filter(|i| i.consumable().is_some())
                .take(crate::consumable::bag_slots(setup.class))
                .map(|&i| Some(i))
                .collect(),
            people: setup.people,
            stats,
            hp: stats.max_hp,
            mp: stats.max_mp,
            pos,
            facing,
            ct: 0,
            condition: Condition::Active,
            suspended: 0,
            penalties: 0,
            tally: Tally::default(),
            statuses: Vec::new(),
            second: setup.second.filter(|c| *c != setup.class),
            reflex: setup.reflex,
            talents: setup.talents,
            legacies: setup.legacies.clone(),
            temper: setup.temper,
            elite: setup.elite,
            reflex_spent: false,
            undying_spent: false,
            last_hit_by: None,
            perks: Perks::default(),
        };
        u.refresh_perks();
        u
    }

    /// Ricalcola la somma di oggetti, completi e talenti.
    pub fn refresh_perks(&mut self) {
        let mut p = Perks::default();
        for it in &self.equipment {
            for e in it.effects() {
                p.add(e);
            }
        }
        for b in active_bonuses(&self.equipment) {
            for &e in b.effects {
                p.add(e);
            }
        }
        for t in self.talents.talents(self.class) {
            for &e in t.effects {
                p.add(e);
            }
        }
        p.cap();
        self.perks = p;
    }

    /// Carattere con cui ragiona l'IA.
    pub fn temper(&self) -> Temper {
        self.temper.unwrap_or_else(|| Temper::of_class(self.class))
    }

    pub fn has_reflex(&self, r: Reflex) -> bool {
        self.reflex == Some(r) && !(r.once() && self.reflex_spent)
    }

    /// Abilità utilizzabili ora: Colpo, innate della classe, e quelle della
    /// scuola della classe se padroneggiate o insegnate da un oggetto equipaggiato.
    pub fn abilities(&self) -> Vec<AbilityId> {
        let mut v = vec![AbilityId::Strike];
        v.extend_from_slice(self.class.innate());
        for &a in self.class.learnable() {
            let taught = self.equipment.iter().any(|i| i.teaches() == Some(a));
            if taught || self.mastered.contains(&a) {
                v.push(a);
            }
        }
        if let Some(c) = self.second {
            v.extend_from_slice(c.innate());
            v.extend(c.learnable().iter().filter(|a| self.mastered.contains(a)));
        }
        v
    }

    pub fn can_use(&self, a: AbilityId) -> bool {
        self.abilities().contains(&a)
    }

    pub fn has(&self, s: Status) -> bool {
        self.statuses.iter().any(|(x, _)| *x == s)
    }

    /// Aggiunge (o rinnova) uno status; annulla quello opposto. Restituisce
    /// lo status opposto rimosso, se c'era.
    pub fn add_status(&mut self, s: Status, turns: i32) -> Option<Status> {
        let removed = s.opposite().filter(|o| self.remove_status(*o));
        match self.statuses.iter_mut().find(|(x, _)| *x == s) {
            Some(e) => e.1 = e.1.max(turns),
            None => self.statuses.push((s, turns)),
        }
        removed
    }

    pub fn remove_status(&mut self, s: Status) -> bool {
        let before = self.statuses.len();
        self.statuses.retain(|(x, _)| *x != s);
        self.statuses.len() != before
    }

    pub fn negative_statuses(&self) -> Vec<Status> {
        self.statuses
            .iter()
            .map(|(s, _)| *s)
            .filter(|s| s.is_negative())
            .collect()
    }

    /// Velocità effettiva per l'iniziativa.
    /// Movimento effettivo: Rapidità +1, Lentezza −1, Zavorra −2; Radici blocca.
    pub fn move_points(&self) -> i32 {
        if self.has(Status::Root) {
            return 0;
        }
        let mut m = self.stats.mov;
        if self.has(Status::Haste) {
            m += 1;
        }
        if self.has(Status::Slow) {
            m -= 1;
        }
        if self.has(Status::Burden) {
            m -= 2;
        }
        m.max(1)
    }

    /// Salto effettivo: armatura a piastre −1. Non scende sotto 2, lo scalino
    /// che il generatore di mappe garantisce sempre percorribile; solo la
    /// Zavorra (temporanea) può portarlo a 1.
    pub fn jump_points(&self) -> i32 {
        let mut j = self.stats.jump;
        if self.heavy_armor() {
            j -= 1;
        }
        j = j.max(2);
        if self.has(Status::Burden) {
            j -= 1;
        }
        j
    }

    /// Indossa una corazza a piastre?
    pub fn heavy_armor(&self) -> bool {
        use crate::gear::ItemRef as I;
        use crate::item::ItemId;
        self.equipment.iter().any(|i| match i {
            I::Fixed(f) => matches!(f, ItemId::WardenPlate),
            I::Gen(g) => g.base().code == "cpi",
            I::Use(_) | I::Gem(_) => false,
        })
    }

    /// Costo per entrare in una casella di questo terreno.
    pub fn terrain_cost(&self, t: Terrain) -> i32 {
        if self.has(Status::Flight) {
            return 1;
        }
        // Il Geomante conosce ogni terreno; Esploratore e Lama d'ombra non affondano nella sabbia.
        if self.class == Class::Geomancer {
            return 1;
        }
        if t == Terrain::Sand && matches!(self.class, Class::Scout | Class::Shadowblade) {
            return 1;
        }
        self.people.terrain_cost(t).unwrap_or_else(|| t.move_cost())
    }

    /// Può passare da una casella alta `from` a una alta `to`?
    pub fn can_step(&self, from: i32, to: i32) -> bool {
        if self.has(Status::Flight) {
            return true;
        }
        // Il Dragone si lascia cadere da qualsiasi altezza.
        if self.class == Class::Dragoon && to < from {
            return true;
        }
        (to - from).abs() <= self.jump_points()
    }

    pub fn effective_speed(&self) -> i32 {
        let mut spd = self.stats.spd.max(1);
        if self.has(Status::Haste) {
            spd = spd * 3 / 2;
        }
        if self.has(Status::Slow) {
            spd /= 2;
        }
        spd.max(1)
    }

    pub fn is_active(&self) -> bool {
        self.condition == Condition::Active
    }

    /// Aggiunge esperienza; restituisce i livelli guadagnati.
    pub fn gain_xp(&mut self, xp: i32) -> i32 {
        if self.level >= MAX_LEVEL {
            return 0;
        }
        self.xp += xp;
        self.tally.xp_gained += xp;
        let mut gained = 0;
        while self.xp >= XP_PER_LEVEL && self.level < MAX_LEVEL {
            self.xp -= XP_PER_LEVEL;
            self.level += 1;
            gained += 1;
            let new = self.people.apply(
                stats_with(self.class, self.level, &self.equipment).plus(extra_stats(
                    self.class,
                    self.talents,
                    &self.legacies,
                )),
            );
            self.hp += new.max_hp - self.stats.max_hp;
            self.mp += new.max_mp - self.stats.max_mp;
            self.stats = new;
        }
        gained
    }
}

/// Statistiche di classe e livello più i bonus dell'equipaggiamento.
pub fn stats_with(class: Class, level: i32, equipment: &[ItemRef]) -> Stats {
    let mut s = equipment
        .iter()
        .fold(class.stats_at(level), |acc, i| acc.plus(i.bonus()));
    for b in active_bonuses(equipment) {
        s = s.plus(b.stats);
    }
    s.max_hp = s.max_hp.max(1);
    s.max_mp = s.max_mp.max(0);
    s.spd = s.spd.max(1);
    s.mov = s.mov.max(1);
    s.evade = s.evade.max(0);
    s
}

/// Statistiche dei talenti della classe e delle eredità.
pub fn extra_stats(class: Class, talents: Picks, legacies: &[Class]) -> Stats {
    let mut s = Stats::ZERO;
    for t in talents.talents(class) {
        s = s.plus(t.stats);
    }
    for &c in legacies {
        s = s.plus(legacy(c));
    }
    s
}

fn full_stats(setup: &UnitSetup, level: i32, equipment: &[ItemRef]) -> Stats {
    setup
        .people
        .apply(stats_with(setup.class, level, equipment).plus(extra_stats(
            setup.class,
            setup.talents,
            &setup.legacies,
        )))
}
