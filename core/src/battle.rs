//! Stato della battaglia e risoluzione delle azioni.
//!
//! Il modello è "a intenzioni": chi gioca (client umano o IA) propone un'`Action`,
//! `Battle::apply` la valida e la risolve, restituendo gli `Event` prodotti.
//! Tutto è intero e guidato da un solo `Rng`: stesso seed + stesse azioni
//! = stesso stato finale (replay, server autoritativo, anti-cheat).

use std::collections::VecDeque;
use std::fmt;

use crate::ability::{AbilityId, Element, Kind};
use crate::class::Class;
use crate::combo::Combo;
use crate::consumable::Cast;
use crate::field::{Field, FieldKind};
use crate::gear::{self, ItemRef, Rarity};
use crate::job::Reflex;
use crate::map::{Dir, Map, MapParams, Pos, Terrain};
use crate::omen::Omen;
use crate::people::People;
use crate::rng::Rng;
use crate::status::{Status, StatusEffect};
use crate::statute::{EXPEL_AT, SUSPEND_TURNS, Statute, StatuteCtx};
use crate::unit::{Condition, Unit, UnitId, UnitSetup};

pub const MAX_TURNS: u32 = 400;
pub const CT_READY: i32 = 100;
/// Affaticamento: dopo `FATIGUE_ROUNDS` giri (un giro = un turno per ogni unità
/// schierata) le cure perdono `FATIGUE_STEP` punti percentuali a giro, fino a
/// `FATIGUE_MIN`. Senza, due guaritori possono compensare i danni all'infinito.
pub const FATIGUE_ROUNDS: i32 = 8;
pub const FATIGUE_STEP: i32 = 8;
pub const FATIGUE_MIN: i32 = 25;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BattleSetup {
    pub seed: u64,
    /// `None`: parametri della mappa estratti dal seed.
    pub map: Option<MapParams>,
    /// Squadre 0 e 1. L'id di ogni unità è il suo indice in questa lista.
    pub units: Vec<UnitSetup>,
    pub statutes: usize,
    /// Condizione di vittoria (predefinita: sconfiggere tutti i nemici).
    #[cfg_attr(feature = "serde", serde(default))]
    pub objective: Objective,
    /// Bottino lasciato dalle unità sconfitte (predefinito: nessuno).
    #[cfg_attr(feature = "serde", serde(default))]
    pub loot: LootRules,
    /// Presagio: condizione che vale per tutta la battaglia.
    #[cfg_attr(feature = "serde", serde(default))]
    pub omen: Option<Omen>,
}

/// Regole del bottino, per squadra dell'unità sconfitta.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LootRules {
    /// Probabilità (%) che un'unità sconfitta lasci un oggetto.
    pub chance: [i32; 2],
    /// Spinta verso le rarità alte (0-10).
    pub boost: [i32; 2],
    /// Unità che lascia sempre un oggetto, con una spinta in più (il campione).
    pub champion: Option<UnitId>,
}

/// Oggetto a terra, lasciato da un'unità sconfitta: lo raccoglie chi si ferma
/// sulla casella, purché sia della squadra avversaria.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LootDrop {
    pub pos: Pos,
    pub item: ItemRef,
    /// Squadra dell'unità che l'ha lasciato.
    pub team: u8,
    pub from: UnitId,
}

/// Obiettivo della battaglia.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Objective {
    /// Vince chi resta con unità in campo.
    #[default]
    Rout,
    /// La squadra 0 vince anche abbattendo questa unità (il campione nemico).
    Champion(UnitId),
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Move(Pos),
    Act {
        ability: AbilityId,
        target: Pos,
    },
    EndTurn(Dir),
    /// Usa il consumabile nella posizione `slot` della borsa (è l'azione del turno).
    UseItem {
        slot: u8,
        target: Pos,
    },
    /// La squadra indicata si arrende (valida in qualsiasi momento; il server
    /// accetta solo la resa della squadra di chi la invia).
    Concede(u8),
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    TurnStarted {
        unit: UnitId,
        turn: u32,
    },
    TurnSkipped {
        unit: UnitId,
    },
    Moved {
        unit: UnitId,
        from: Pos,
        to: Pos,
    },
    AbilityUsed {
        unit: UnitId,
        ability: AbilityId,
        target: Pos,
    },
    Damaged {
        unit: UnitId,
        by: UnitId,
        amount: i32,
        hp: i32,
        #[cfg_attr(feature = "serde", serde(default))]
        crit: bool,
        /// Reazione elementale che ha accompagnato il colpo.
        #[cfg_attr(feature = "serde", serde(default))]
        combo: Option<Combo>,
    },
    Healed {
        unit: UnitId,
        by: UnitId,
        amount: i32,
        hp: i32,
    },
    Missed {
        unit: UnitId,
        by: UnitId,
    },
    Defeated {
        unit: UnitId,
    },
    /// Un'unità usa un consumabile della borsa.
    ItemUsed {
        unit: UnitId,
        item: ItemRef,
        target: Pos,
    },
    /// Un alleato sconfitto torna in campo.
    Revived {
        unit: UnitId,
        by: UnitId,
        hp: i32,
    },
    /// MP ripristinati (Etere).
    MpRestored {
        unit: UnitId,
        by: UnitId,
        amount: i32,
        mp: i32,
    },
    /// Un'unità sconfitta lascia un oggetto sulla sua casella.
    LootDropped {
        unit: UnitId,
        pos: Pos,
        rarity: Rarity,
    },
    /// Un'unità raccoglie un oggetto fermandosi sulla casella.
    LootPicked {
        unit: UnitId,
        item: ItemRef,
        /// Unità sconfitta che l'aveva lasciato.
        from: UnitId,
    },
    TerrainDamage {
        unit: UnitId,
        terrain: Terrain,
        amount: i32,
        hp: i32,
    },
    StatuteViolated {
        unit: UnitId,
        statute: Statute,
    },
    Suspended {
        unit: UnitId,
        turns: i32,
    },
    Expelled {
        unit: UnitId,
    },
    LevelUp {
        unit: UnitId,
        level: i32,
    },
    StatusApplied {
        unit: UnitId,
        status: Status,
    },
    StatusResisted {
        unit: UnitId,
        status: Status,
    },
    StatusCleared {
        unit: UnitId,
        status: Status,
    },
    StatusExpired {
        unit: UnitId,
        status: Status,
    },
    StatusDamage {
        unit: UnitId,
        status: Status,
        amount: i32,
        hp: i32,
    },
    Asleep {
        unit: UnitId,
    },
    /// Reazione scattata (contrattacco, scudo di mana...).
    Reacted {
        unit: UnitId,
        reflex: Reflex,
    },
    /// Spinta o trascinamento. `fall`: danni da caduta o urto.
    Pushed {
        unit: UnitId,
        from: Pos,
        to: Pos,
        fall: i32,
        hp: i32,
    },
    /// Iniziativa guadagnata o persa.
    CtShifted {
        unit: UnitId,
        amount: i32,
    },
    MpBurned {
        unit: UnitId,
        by: UnitId,
        amount: i32,
    },
    /// Sopravvive a un colpo mortale con 1 HP.
    Endured {
        unit: UnitId,
    },
    /// Un campo compare su una casella.
    FieldSet {
        pos: Pos,
        kind: FieldKind,
    },
    FieldGone {
        pos: Pos,
        kind: FieldKind,
    },
    FieldDamage {
        unit: UnitId,
        kind: FieldKind,
        amount: i32,
        hp: i32,
    },
    BattleEnded {
        winner: Option<u8>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    BattleOver,
    AlreadyMoved,
    AlreadyActed,
    Unreachable,
    UnknownAbility,
    NotEnoughMp,
    OutOfRange,
    Silenced,
    NoItem,
    /// Il bersaglio è nell'ombra: va colpito da vicino o con un'area.
    Hidden,
}

impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ActionError::BattleOver => "la battaglia è finita",
            ActionError::AlreadyMoved => "l'unità si è già mossa",
            ActionError::AlreadyActed => "l'unità ha già agito",
            ActionError::Unreachable => "casella non raggiungibile",
            ActionError::UnknownAbility => "abilità non disponibile per questa classe",
            ActionError::NotEnoughMp => "MP insufficienti",
            ActionError::OutOfRange => "bersaglio fuori portata",
            ActionError::NoItem => "nessun consumabile in quella posizione della borsa",
            ActionError::Hidden => "il bersaglio è nell'ombra: avvicinati o usa un'abilità ad area",
            ActionError::Silenced => "l'unità è ridotta al silenzio",
        };
        f.write_str(s)
    }
}

impl std::error::Error for ActionError {}

/// Effetto previsto su un'unità (senza la variazione casuale).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub target: usize,
    pub hit_pct: i32,
    pub amount: i32,
    pub heal: bool,
    /// Status che l'abilità può applicare a questo bersaglio.
    pub status: Option<StatusEffect>,
    /// Rimuove gli status negativi del bersaglio.
    pub cleanse: bool,
    /// Probabilità di colpo critico.
    pub crit_pct: i32,
    /// Colpi dell'abilità.
    pub hits: i32,
    pub combo: Option<Combo>,
    /// Alleato dalla parte opposta del bersaglio.
    pub pincer: bool,
}

/// Danni in più per la tenaglia (un alleato dalla parte opposta).
pub const PINCER_PCT: i32 = 15;
/// Critico di base dei colpi fisici e danno del critico.
pub const BASE_CRIT: i32 = 5;
pub const CRIT_PCT: i32 = 150;

#[derive(Clone, Debug)]
pub struct Battle {
    pub seed: u64,
    pub map: Map,
    pub units: Vec<Unit>,
    pub statutes: Vec<Statute>,
    rng: Rng,
    turn: u32,
    active: Option<usize>,
    moved: bool,
    acted: bool,
    last_ability: Option<AbilityId>,
    winner: Option<Option<u8>>,
    pub objective: Objective,
    loot_rules: LootRules,
    /// Oggetti a terra.
    pub loot: Vec<LootDrop>,
    /// Oggetti raccolti, con chi li ha raccolti.
    pub picked: Vec<(UnitId, ItemRef)>,
    /// Unità sconfitte per cui il bottino è già stato estratto.
    loot_rolled: Vec<UnitId>,
    /// Consumabili usati, con chi li ha usati (il server li toglie dalla borsa).
    pub consumed: Vec<(UnitId, ItemRef)>,
    /// Campi sulle caselle.
    pub fields: Vec<Field>,
    pub omen: Option<Omen>,
}

/// Stato pubblico della battaglia, senza il generatore casuale: è ciò che il
/// server invia ai client. Ricostruendo una `Battle` da qui si ottengono
/// anteprime e IA, ma non la risoluzione (i tiri restano segreti al server).
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub map: Map,
    pub units: Vec<Unit>,
    pub statutes: Vec<Statute>,
    pub turn: u32,
    pub active: Option<usize>,
    pub moved: bool,
    pub acted: bool,
    pub last_ability: Option<AbilityId>,
    pub finished: bool,
    /// Significativo solo se `finished`: `None` = pareggio.
    pub winner: Option<u8>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub objective: Objective,
    #[cfg_attr(feature = "serde", serde(default))]
    pub loot: Vec<LootDrop>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub picked: Vec<(UnitId, ItemRef)>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub fields: Vec<Field>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub omen: Option<Omen>,
}

impl Battle {
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            map: self.map.clone(),
            units: self.units.clone(),
            statutes: self.statutes.clone(),
            turn: self.turn,
            active: self.active,
            moved: self.moved,
            acted: self.acted,
            last_ability: self.last_ability,
            finished: self.winner.is_some(),
            winner: self.winner.flatten(),
            objective: self.objective,
            loot: self.loot.clone(),
            picked: self.picked.clone(),
            fields: self.fields.clone(),
            omen: self.omen,
        }
    }

    /// Battaglia "di sola consultazione" da uno snapshot: generatore casuale
    /// fittizio, quindi da usare per anteprime e IA lato client, non per giocare.
    pub fn from_snapshot(mut s: Snapshot) -> Battle {
        for u in &mut s.units {
            u.refresh_perks();
        }
        let loot_rolled = s
            .units
            .iter()
            .filter(|u| u.condition == Condition::Defeated)
            .map(|u| u.id)
            .collect();
        Battle {
            seed: 0,
            map: s.map,
            units: s.units,
            statutes: s.statutes,
            rng: Rng::new(0),
            turn: s.turn,
            active: s.active,
            moved: s.moved,
            acted: s.acted,
            last_ability: s.last_ability,
            winner: s.finished.then_some(s.winner),
            objective: s.objective,
            loot_rules: LootRules::default(),
            loot_rolled,
            loot: s.loot,
            picked: s.picked,
            consumed: Vec::new(),
            fields: s.fields,
            omen: s.omen,
        }
    }

    pub fn new(setup: &BattleSetup) -> (Self, Vec<Event>) {
        let mut rng = Rng::new(setup.seed);
        let mut map_rng = rng.fork();
        let mut params = setup
            .map
            .clone()
            .unwrap_or_else(|| MapParams::random(&mut map_rng));
        let per_team = (0..2u8)
            .map(|t| setup.units.iter().filter(|u| u.team == t).count())
            .max()
            .unwrap_or(0);
        params.spawns_per_team = params.spawns_per_team.max(per_team);
        let map = Map::generate(&params, &mut map_rng);
        let statutes = Statute::draw(&mut rng.fork(), setup.statutes);

        let mut next = [0usize; 2];
        let mut init_rng = rng.fork();
        let units: Vec<Unit> = setup
            .units
            .iter()
            .enumerate()
            .map(|(i, s)| {
                assert!(s.team < 2, "squadre ammesse: 0 e 1");
                let team = s.team as usize;
                let spawns = &map.spawns[team];
                let pos = spawns[next[team] % spawns.len()];
                next[team] += 1;
                let facing = if team == 0 { Dir::E } else { Dir::W };
                let mut u = Unit::new(i as UnitId, s, pos, facing);
                // Iniziativa casuale: nessuna squadra parte sempre per prima.
                u.ct = init_rng.range(0, 30) + u.perks.initiative;
                for (s, turns) in u.perks.opening.clone() {
                    u.add_status(s, turns);
                }
                u
            })
            .collect();

        let mut b = Battle {
            objective: setup.objective,
            seed: setup.seed,
            map,
            units,
            statutes,
            rng,
            turn: 0,
            active: None,
            moved: false,
            acted: false,
            last_ability: None,
            winner: None,
            loot_rules: setup.loot,
            loot: Vec::new(),
            picked: Vec::new(),
            loot_rolled: Vec::new(),
            consumed: Vec::new(),
            fields: Vec::new(),
            omen: setup.omen,
        };
        let mut ev = Vec::new();
        b.omen_start();
        b.check_victory(&mut ev);
        if b.winner.is_none() {
            b.advance(&mut ev);
        }
        (b, ev)
    }

    fn is_omen(&self, o: Omen) -> bool {
        self.omen == Some(o)
    }

    /// Prepara il campo e le unità secondo il presagio.
    fn omen_start(&mut self) {
        let Some(omen) = self.omen else { return };
        let (kind, pct, rounds) = match omen {
            Omen::Fog => (FieldKind::Mist, 28, 7),
            Omen::Sanctity => (FieldKind::Holy, 6, 40),
            Omen::Overgrowth => (FieldKind::Thorns, 10, 40),
            Omen::DeepFrost => (FieldKind::Ice, 100, 40),
            Omen::HotBlood | Omen::Static => {
                let (status, turns) = if omen == Omen::Static {
                    (Status::Haste, 2)
                } else {
                    (Status::Fury, 3)
                };
                for u in &mut self.units {
                    u.add_status(status, turns);
                }
                return;
            }
            _ => return,
        };
        let spots: Vec<Pos> = self.map.positions().collect();
        let mut quiet = Vec::new();
        for p in spots {
            if self.unit_at(p).is_some() {
                continue;
            }
            let water = self.map.tile(p).unwrap().terrain == Terrain::Water;
            if (omen == Omen::DeepFrost && !water) || !self.rng.percent(pct) {
                continue;
            }
            self.set_field(p, kind, rounds, &mut quiet);
        }
    }

    /// Cosa fa il presagio all'inizio di ogni giro.
    fn omen_round(&mut self, ev: &mut Vec<Event>) {
        let alive = self.units.iter().filter(|u| u.is_active()).count().max(1) as u32;
        if !self.turn.is_multiple_of(alive) {
            return;
        }
        match self.omen {
            Some(Omen::Wildfire) => {
                let n = (self.map.width * self.map.height) as u32;
                let k = self.rng.below(n) as i32;
                let p = Pos::new(k % self.map.width, k / self.map.width);
                self.set_field(p, FieldKind::Fire, 2, ev);
            }
            Some(Omen::Rain) => {
                let i = self.rng.below(self.units.len() as u32) as usize;
                if self.units[i].is_active() && !self.units[i].has(Status::Wet) {
                    let e = StatusEffect {
                        status: Status::Wet,
                        chance: 100,
                        duration: 3,
                    };
                    self.try_status(None, i, e, ev);
                }
            }
            _ => {}
        }
    }

    pub fn turn(&self) -> u32 {
        self.turn
    }

    pub fn active_index(&self) -> Option<usize> {
        self.active
    }

    pub fn active_unit(&self) -> Option<&Unit> {
        self.active.map(|i| &self.units[i])
    }

    pub fn has_moved(&self) -> bool {
        self.moved
    }

    pub fn has_acted(&self) -> bool {
        self.acted
    }

    pub fn is_over(&self) -> bool {
        self.winner.is_some()
    }

    /// `None` = in corso, `Some(None)` = pareggio, `Some(Some(t))` = vince la squadra `t`.
    pub fn winner(&self) -> Option<Option<u8>> {
        self.winner
    }

    pub fn last_ability(&self) -> Option<AbilityId> {
        self.last_ability
    }

    pub fn unit_at(&self, p: Pos) -> Option<usize> {
        self.units.iter().position(|u| u.is_active() && u.pos == p)
    }

    /// Caselle in cui l'unità può terminare il movimento (inclusa quella attuale).
    pub fn reachable(&self, idx: usize) -> Vec<Pos> {
        let u = &self.units[idx];
        if u.has(Status::Root) {
            return vec![u.pos];
        }
        let (best, _) = self.move_costs(idx);
        let at = |p: Pos| (p.y * self.map.width + p.x) as usize;
        let mov = u.move_points();
        self.map
            .positions()
            .filter(|&p| best[at(p)] <= mov && (p == u.pos || self.unit_at(p).is_none()))
            .collect()
    }

    /// Percorso (caselle successive, esclusa la partenza) verso `dest`, se raggiungibile.
    pub fn path(&self, idx: usize, dest: Pos) -> Option<Vec<Pos>> {
        if !self.reachable(idx).contains(&dest) {
            return None;
        }
        let (_, parent) = self.move_costs(idx);
        let at = |p: Pos| (p.y * self.map.width + p.x) as usize;
        let start = self.units[idx].pos;
        let mut out = Vec::new();
        let mut p = dest;
        while p != start {
            out.push(p);
            p = parent[at(p)]?;
        }
        out.reverse();
        Some(out)
    }

    /// Costi minimi di movimento (Dijkstra su griglia) e predecessori.
    fn move_costs(&self, idx: usize) -> (Vec<i32>, Vec<Option<Pos>>) {
        let u = &self.units[idx];
        let mov = u.move_points();
        let w = self.map.width;
        let at = |p: Pos| (p.y * w + p.x) as usize;
        let n = (w * self.map.height) as usize;
        let mut best = vec![i32::MAX; n];
        let mut parent = vec![None; n];
        best[at(u.pos)] = 0;
        let mut q = VecDeque::from([u.pos]);
        while let Some(p) = q.pop_front() {
            let cost = best[at(p)];
            let h = self.map.tile(p).unwrap().height;
            for nb in p.neighbors() {
                let Some(t) = self.map.tile(nb) else { continue };
                if !u.can_step(h, t.height) {
                    continue;
                }
                // Ogni unità in piedi occupa la sua casella: non si attraversano
                // né i nemici né gli alleati.
                if self.unit_at(nb).is_some() {
                    continue;
                }
                let c = cost + self.step_cost(u, nb, t.terrain);
                if c <= mov && c < best[at(nb)] {
                    best[at(nb)] = c;
                    parent[at(nb)] = Some(p);
                    q.push_back(nb);
                }
            }
        }
        (best, parent)
    }

    /// Costo per entrare in una casella, campi compresi.
    pub(crate) fn step_cost(&self, u: &Unit, p: Pos, t: Terrain) -> i32 {
        if u.has(Status::Flight) {
            return 1;
        }
        match self.field_at(p) {
            Some(FieldKind::Ice) => 1,
            Some(FieldKind::Thorns) => u.terrain_cost(t) + 1,
            _ => u.terrain_cost(t),
        }
    }

    pub fn field_at(&self, p: Pos) -> Option<FieldKind> {
        self.fields.iter().find(|f| f.pos == p).map(|f| f.kind)
    }

    /// Portata di un'abilità per questa unità (minima, massima).
    pub fn range_of(&self, idx: usize, ability: AbilityId) -> (i32, i32) {
        let ab = ability.def();
        let extra = if ab.range_max >= 3 {
            self.units[idx].perks.reach
        } else {
            0
        };
        (ab.range_min, ab.range_max + extra)
    }

    /// L'unità, trovandosi in `from`, può usare `ability` sulla casella `target`?
    pub fn check_target(
        &self,
        idx: usize,
        from: Pos,
        ability: AbilityId,
        target: Pos,
    ) -> Result<(), ActionError> {
        self.check_cast(idx, from, ability.into(), target, false)
    }

    /// Come `check_target`; `item`: lanciata da un consumabile (niente MP e
    /// nessun bisogno di conoscerla).
    pub fn check_cast(
        &self,
        idx: usize,
        from: Pos,
        cast: Cast,
        target: Pos,
        item: bool,
    ) -> Result<(), ActionError> {
        let u = &self.units[idx];
        let ab = cast.ability.def();
        if !item {
            if !u.can_use(cast.ability) {
                return Err(ActionError::UnknownAbility);
            }
            if u.mp < ab.mp_cost {
                return Err(ActionError::NotEnoughMp);
            }
        }
        self.check_range(idx, from, cast, target, item)
    }

    /// Solo portata, silenzio e ombra: per chi ha già verificato abilità e MP.
    pub fn check_range(
        &self,
        idx: usize,
        from: Pos,
        cast: Cast,
        target: Pos,
        item: bool,
    ) -> Result<(), ActionError> {
        let u = &self.units[idx];
        let ab = cast.ability.def();
        if cast.silenceable
            && u.has(Status::Silence)
            && matches!(ab.kind, Kind::Magic | Kind::Heal | Kind::Support)
        {
            return Err(ActionError::Silenced);
        }
        let (Some(tt), Some(ft)) = (self.map.tile(target), self.map.tile(from)) else {
            return Err(ActionError::OutOfRange);
        };
        let (min, max) = if item {
            (ab.range_min, ab.range_max)
        } else {
            self.range_of(idx, cast.ability)
        };
        let d = from.dist(target);
        if d < min || d > max || (tt.height - ft.height).abs() > ab.vertical {
            return Err(ActionError::OutOfRange);
        }
        if ab.aoe == 0
            && d > 1
            && self
                .unit_at(target)
                .is_some_and(|t| self.units[t].team != u.team && self.units[t].has(Status::Shadow))
        {
            return Err(ActionError::Hidden);
        }
        Ok(())
    }

    /// Statuti che verrebbero violati.
    pub fn violations(&self, from: Pos, ability: AbilityId, target: Pos) -> Vec<Statute> {
        self.violations_cast(from, ability, target, false)
    }

    /// Come `violations`; `item`: l'azione è un consumabile.
    pub fn violations_cast(
        &self,
        from: Pos,
        ability: AbilityId,
        target: Pos,
        item: bool,
    ) -> Vec<Statute> {
        let from_behind = self
            .unit_at(target)
            .is_some_and(|t| facing_bonus(self.units[t].facing, target, from) == 30);
        let ctx = StatuteCtx {
            user_height: self.map.tile(from).map_or(0, |t| t.height),
            target_height: self.map.tile(target).map_or(0, |t| t.height),
            previous_ability: self.last_ability,
            from_behind,
            item,
        };
        let ab = ability.def();
        self.statutes
            .iter()
            .copied()
            .filter(|s| s.is_violated(ab, &ctx))
            .collect()
    }

    /// Efficacia percentuale delle cure in questo turno (100 = piena).
    pub fn healing_pct(&self) -> i32 {
        let n = self.units.len().max(1) as i32;
        let over = (self.turn as i32 - FATIGUE_ROUNDS * n).max(0);
        let omen = if self.is_omen(Omen::Sanctity) { 20 } else { 0 };
        (100 - over * FATIGUE_STEP / n).max(FATIGUE_MIN) + omen
    }

    /// Effetti previsti (deterministici, senza variazione) dell'abilità.
    pub fn outcomes(&self, idx: usize, from: Pos, ability: AbilityId, target: Pos) -> Vec<Outcome> {
        self.outcomes_cast(idx, from, ability.into(), target)
    }

    /// Alleato in piedi dalla parte opposta di `tpos` rispetto a `from`.
    fn pincer(&self, idx: usize, from: Pos, ti: usize, tpos: Pos) -> bool {
        if from.dist(tpos) != 1 {
            return false;
        }
        let opposite = Pos::new(2 * tpos.x - from.x, 2 * tpos.y - from.y);
        self.unit_at(opposite)
            .is_some_and(|a| a != idx && a != ti && self.units[a].team == self.units[idx].team)
    }

    /// Danno fisico prima delle variazioni: attacco, difesa, terreno, altezza.
    fn physical_damage(&self, idx: usize, from: Pos, ti: usize, power: i32, pierce: i32) -> i32 {
        let (u, t) = (&self.units[idx], &self.units[ti]);
        let from_h = self.map.tile(from).map_or(0, |t| t.height);
        let tile = self.map.tile(t.pos).unwrap();
        let raw = u.stats.atk * power / 100 * 21 / 10;
        let def = (t.stats.def + tile.terrain.def_bonus()).max(0);
        let def = def * (100 - (pierce + u.perks.pierce).min(90)) / 100;
        let dh = (from_h - tile.height).clamp(-3, 3);
        raw * 100 / (100 + 5 * def) * (100 + 10 * dh) / 100
    }

    /// Modifiche al danno: chi colpisce, chi subisce, elemento, reazione.
    #[allow(clippy::too_many_arguments)]
    fn modify_damage(
        &self,
        idx: usize,
        ti: usize,
        amount: i32,
        physical: bool,
        element: Option<Element>,
        combo: Option<Combo>,
        pincer: bool,
        execute: bool,
    ) -> i32 {
        let (u, t) = (&self.units[idx], &self.units[ti]);
        let mut add = if physical {
            u.perks.might
        } else {
            u.perks.spell
        };
        if let Some(e) = element {
            add += u.perks.boost[e as usize];
            add += self.omen.map_or(0, |o| o.element_pct(e));
        }
        if u.has(Status::Fury) {
            add += 25;
        }
        if u.has(Status::Weak) {
            add -= 25;
        }
        if !physical && u.has(Status::Focus) {
            add += 25;
        }
        if physical && u.has(Status::Burn) {
            add -= 10;
        }
        if u.hp * 3 < u.stats.max_hp {
            add += u.perks.last_stand;
        }
        if pincer {
            add += PINCER_PCT;
        }
        for &(prey, p) in &u.perks.slayer {
            if is_prey(prey, u, t) {
                add += p;
            }
        }
        let mut dmg = amount * (100 + add).max(20) / 100;
        let mut cut = if physical {
            t.perks.guard
        } else {
            t.perks.ward
        };
        if t.reflex == Some(Reflex::Wall) {
            cut += 12;
        }
        dmg = dmg * (100 - cut) / 100;
        if physical && t.has(Status::Aegis) || !physical && t.has(Status::Veil) {
            dmg = dmg * 2 / 3;
        }
        if physical && t.has(Status::Broken) {
            dmg = dmg * 125 / 100;
        }
        if t.has(Status::Marked) {
            dmg = dmg * 115 / 100;
        }
        if t.has(Status::Fury) {
            dmg = dmg * 110 / 100;
        }
        if execute && t.hp * 100 < t.stats.max_hp * 30 {
            dmg = dmg * 3 / 2;
        }
        if t.has_reflex(Reflex::Foresight) {
            dmg /= 2;
        }
        let terrain = self.map.tile(t.pos).unwrap().terrain;
        dmg = match (element, terrain) {
            (Some(Element::Thunder), Terrain::Water) => dmg * 5 / 4,
            (Some(Element::Ice), Terrain::Lava) => dmg / 2,
            (Some(Element::Fire), Terrain::Water) => dmg / 2,
            _ => dmg,
        };
        if let Some(c) = combo {
            dmg = dmg * c.damage_pct() / 100;
        }
        if element.is_some_and(|e| t.perks.resist.contains(&e)) {
            dmg /= 2;
        }
        dmg.max(1)
    }

    /// Effetti previsti di un'abilità lanciata anche da un consumabile.
    pub fn outcomes_cast(&self, idx: usize, from: Pos, cast: Cast, target: Pos) -> Vec<Outcome> {
        let ab = cast.ability.def();
        let u = &self.units[idx];
        let mag = u.stats.mag.max(cast.min_mag);
        let fixed = ab.power * cast.power_pct / 100;
        // Gli attacchi fisici senza elemento prendono quello dell'arma.
        let element = ab.element.or(if ab.kind == Kind::Physical {
            u.perks.attack_element
        } else {
            None
        });
        let mut out = Vec::new();
        for (ti, t) in self.units.iter().enumerate() {
            let mut o = Outcome {
                target: ti,
                hit_pct: 100,
                amount: 0,
                heal: false,
                status: None,
                cleanse: false,
                crit_pct: 0,
                hits: ab.hits,
                combo: None,
                pincer: false,
            };
            // La rianimazione cerca solo alleati sconfitti, su caselle libere.
            if ab.revive {
                if t.condition != Condition::Defeated
                    || t.team != u.team
                    || t.pos.dist(target) > ab.aoe
                    || self.unit_at(t.pos).is_some()
                {
                    continue;
                }
                o.amount = (t.stats.max_hp * ab.power / 100).max(1);
                o.heal = true;
                out.push(o);
                continue;
            }
            if !t.is_active() {
                continue;
            }
            let tpos = if ti == idx { from } else { t.pos };
            if tpos.dist(target) > ab.aoe {
                continue;
            }
            // Le armi non feriscono chi le impugna.
            if ti == idx && ab.kind == Kind::Physical {
                continue;
            }
            let tile = self.map.tile(tpos).unwrap();
            let ally = t.team == u.team;
            // Gli status negativi colpiscono i nemici, quelli positivi gli alleati.
            o.status = ab
                .effect
                .filter(|e| e.status.is_negative() != ally)
                .or_else(|| {
                    // Effetti al colpo dell'arma: solo colpi fisici sui nemici.
                    (ab.kind == Kind::Physical && !ally && ti != idx)
                        .then(|| u.perks.on_hit.first().copied())
                        .flatten()
                });
            o.cleanse = ab.cleanse && ally;
            match ab.kind {
                Kind::Support => {
                    let shifts = ab.ct != 0 && ti != idx && (ab.ct > 0) == ally;
                    if o.status.is_none() && !o.cleanse && !shifts {
                        continue;
                    }
                }
                Kind::Heal => {
                    let mut full = if ab.fixed {
                        fixed
                    } else {
                        let focus = if u.has(Status::Focus) { 25 } else { 0 };
                        mag * ab.power / 100 * 2 * (100 + u.perks.healing + focus) / 100
                    };
                    if t.has(Status::Blight) && !ab.restore_mp {
                        full /= 2;
                    }
                    o.amount = (full * self.healing_pct() / 100).max(1);
                    o.heal = true;
                }
                Kind::Physical => {
                    o.combo = Combo::of(element, ab.kind, t);
                    o.pincer = self.pincer(idx, from, ti, tpos);
                    let base = self.physical_damage(idx, from, ti, ab.power, ab.pierce);
                    o.amount = self
                        .modify_damage(idx, ti, base, true, element, o.combo, o.pincer, ab.execute);
                    let side = facing_bonus(t.facing, tpos, from);
                    o.hit_pct = if t.has(Status::Sleep) || t.has(Status::Frozen) {
                        100
                    } else {
                        let field = self.field_at(tpos).map_or(0, FieldKind::evade);
                        let reflex = match t.reflex {
                            Some(Reflex::Sidestep) => 12,
                            Some(Reflex::Flow) => 6,
                            _ => 0,
                        };
                        let blind = if u.has(Status::Blind) { 35 } else { 0 };
                        (90 + side
                            - t.stats.evade
                            - tile.terrain.evade_bonus()
                            - t.people.terrain_evade(tile.terrain)
                            - field
                            - reflex
                            - blind)
                            .clamp(5, 100)
                    };
                    o.crit_pct = (BASE_CRIT
                        + if self.is_omen(Omen::RedMoon) { 8 } else { 0 }
                        + u.perks.crit
                        + if side == 30 { 10 } else { 0 }
                        + if t.has(Status::Marked) { 10 } else { 0 })
                    .clamp(0, 75);
                }
                Kind::Magic if ab.fixed => {
                    o.combo = Combo::of(element, ab.kind, t);
                    o.amount = fixed * o.combo.map_or(100, Combo::damage_pct) / 100;
                    if element.is_some_and(|e| t.perks.resist.contains(&e)) {
                        o.amount /= 2;
                    }
                    o.amount = o.amount.max(1);
                }
                Kind::Magic => {
                    o.combo = Combo::of(element, ab.kind, t);
                    let res = t.stats.res.max(0) * (100 - ab.pierce) / 100;
                    let base = mag * ab.power / 100 * 2 * 100 / (100 + 5 * res);
                    o.amount = self
                        .modify_damage(idx, ti, base, false, element, o.combo, false, ab.execute);
                    o.crit_pct =
                        (u.perks.crit / 2 + if t.has(Status::Marked) { 5 } else { 0 }).clamp(0, 50);
                }
            }
            out.push(o);
        }
        out
    }

    pub fn apply(&mut self, action: Action) -> Result<Vec<Event>, ActionError> {
        if self.winner.is_some() {
            return Err(ActionError::BattleOver);
        }
        let mut ev = Vec::new();
        if let Action::Concede(team) = action {
            for u in self
                .units
                .iter_mut()
                .filter(|u| u.team == team && u.is_active())
            {
                u.condition = Condition::Expelled;
                ev.push(Event::Expelled { unit: u.id });
            }
            self.check_victory(&mut ev);
            return Ok(ev);
        }
        let idx = self.active.ok_or(ActionError::BattleOver)?;
        match action {
            Action::Concede(_) => unreachable!(),
            Action::Move(dest) => {
                if self.moved {
                    return Err(ActionError::AlreadyMoved);
                }
                if !self.reachable(idx).contains(&dest) {
                    return Err(ActionError::Unreachable);
                }
                let u = &mut self.units[idx];
                let from = u.pos;
                u.pos = dest;
                if dest != from {
                    u.facing = Dir::toward(from, dest);
                }
                self.moved = true;
                let (uid, team) = (u.id, u.team);
                ev.push(Event::Moved {
                    unit: uid,
                    from,
                    to: dest,
                });
                self.pick_up(uid, team, dest, &mut ev);
                if dest != from {
                    self.step_on(idx, &mut ev);
                    self.check_victory(&mut ev);
                    if self.winner.is_none() && !self.units[idx].is_active() {
                        self.finish_turn(idx, &mut ev);
                    }
                }
            }
            Action::Act { ability, target } => {
                if self.acted {
                    return Err(ActionError::AlreadyActed);
                }
                self.act(idx, ability, target, &mut ev)?;
                self.check_victory(&mut ev);
                if self.winner.is_none() && !self.units[idx].is_active() {
                    self.finish_turn(idx, &mut ev);
                }
            }
            Action::EndTurn(dir) => {
                self.units[idx].facing = dir;
                self.finish_turn(idx, &mut ev);
            }
            Action::UseItem { slot, target } => {
                if self.acted {
                    return Err(ActionError::AlreadyActed);
                }
                self.use_item(idx, slot, target, &mut ev)?;
                self.check_victory(&mut ev);
                if self.winner.is_none() && !self.units[idx].is_active() {
                    self.finish_turn(idx, &mut ev);
                }
            }
        }
        self.roll_drops(&mut ev);
        Ok(ev)
    }

    fn act(
        &mut self,
        idx: usize,
        ability: AbilityId,
        target: Pos,
        ev: &mut Vec<Event>,
    ) -> Result<(), ActionError> {
        self.act_cast(idx, ability.into(), target, false, ev)
    }

    /// Consumabile in `slot` della borsa dell'unità e come si lancia
    /// (l'Alchimista ne aumenta valori fissi e MAG minima).
    pub fn item_cast(&self, idx: usize, slot: u8) -> Option<(ItemRef, Cast)> {
        let u = self.units.get(idx)?;
        let item = u.bag.get(slot as usize).copied().flatten()?;
        let mut cast = item.consumable()?.cast();
        if u.class == crate::class::Class::Alchemist {
            cast.power_pct = cast.power_pct * crate::consumable::ALCHEMIST_POWER_PCT / 100;
            cast.min_mag = cast.min_mag * crate::consumable::ALCHEMIST_POWER_PCT / 100;
        }
        Some((item, cast))
    }

    /// Usa il consumabile in `slot` della borsa dell'unità attiva.
    fn use_item(
        &mut self,
        idx: usize,
        slot: u8,
        target: Pos,
        ev: &mut Vec<Event>,
    ) -> Result<(), ActionError> {
        let (item, cast) = self.item_cast(idx, slot).ok_or(ActionError::NoItem)?;
        let from = self.units[idx].pos;
        self.check_cast(idx, from, cast, target, true)?;
        let uid = self.units[idx].id;
        self.units[idx].bag[slot as usize] = None;
        self.consumed.push((uid, item));
        ev.push(Event::ItemUsed {
            unit: uid,
            item,
            target,
        });
        self.act_cast(idx, cast, target, true, ev)
    }

    fn act_cast(
        &mut self,
        idx: usize,
        cast: Cast,
        target: Pos,
        item: bool,
        ev: &mut Vec<Event>,
    ) -> Result<(), ActionError> {
        let ability = cast.ability;
        let from = self.units[idx].pos;
        self.check_cast(idx, from, cast, target, item)?;
        let ab = ability.def();
        let violated = self.violations_cast(from, ability, target, item);
        let outcomes = self.outcomes_cast(idx, from, cast, target);

        self.acted = true;
        self.last_ability = Some(ability);
        let (uid, uteam, ulevel) = {
            let u = &mut self.units[idx];
            if !item {
                u.mp -= ab.mp_cost;
            }
            if target != u.pos {
                u.facing = Dir::toward(u.pos, target);
            }
            u.tally.actions += 1;
            (u.id, u.team, u.level)
        };
        ev.push(Event::AbilityUsed {
            unit: uid,
            ability,
            target,
        });
        if ab.recoil > 0 {
            // Il prezzo in sangue non uccide mai chi lo paga.
            let u = &mut self.units[idx];
            let amount = (u.stats.max_hp * ab.recoil / 100).min(u.hp - 1).max(0);
            u.hp -= amount;
            u.tally.damage_taken += amount;
            ev.push(Event::Damaged {
                unit: uid,
                by: uid,
                amount,
                hp: u.hp,
                crit: false,
                combo: None,
            });
        }

        let mut xp = 0;
        let offensive = matches!(ab.kind, Kind::Physical | Kind::Magic);
        for o in outcomes {
            if ab.revive {
                let t = &mut self.units[o.target];
                if t.condition == Condition::Defeated {
                    t.condition = Condition::Active;
                    t.hp = o.amount.min(t.stats.max_hp);
                    t.statuses.clear();
                    t.ct = 0;
                    ev.push(Event::Revived {
                        unit: t.id,
                        by: uid,
                        hp: t.hp,
                    });
                    xp += 20;
                }
                continue;
            }
            if !self.units[o.target].is_active() {
                continue;
            }
            if ab.restore_mp {
                let t = &mut self.units[o.target];
                let amount = o.amount.min(t.stats.max_mp - t.mp).max(0);
                t.mp += amount;
                ev.push(Event::MpRestored {
                    unit: t.id,
                    by: uid,
                    amount,
                    mp: t.mp,
                });
                continue;
            }
            if ab.kind == Kind::Support {
                xp += self.apply_support(idx, o, ev);
                if ab.ct != 0 && o.target != idx && self.units[o.target].is_active() {
                    self.shift_ct(o.target, ab.ct, ev);
                    xp += 6;
                }
                continue;
            }
            if o.heal {
                let amount = self.vary(o.amount);
                if self.heal(o.target, uid, amount, ev) > 0 {
                    xp += 8;
                }
                if o.cleanse {
                    xp += self.cleanse(o.target, ev);
                }
                if let Some(e) = o.status {
                    self.try_status(Some(idx), o.target, e, ev);
                }
                continue;
            }
            xp += self.strike(idx, from, cast, o, ulevel, uteam, ev);
        }

        // Campi: quello dell'abilità e quelli che nascono dagli elementi.
        self.paint_fields(ability, target, ev);

        let u = &mut self.units[idx];
        if u.is_active() {
            if offensive {
                u.remove_status(Status::Shadow);
            }
            if let Some(e) = ab.self_effect {
                self.try_status(Some(idx), idx, e, ev);
            }
        }

        for s in violated {
            self.penalize(idx, s, ev);
        }

        let u = &mut self.units[idx];
        if u.is_active() && xp > 0 && u.gain_xp(xp) > 0 {
            u.refresh_perks();
            ev.push(Event::LevelUp {
                unit: u.id,
                level: u.level,
            });
        }
        Ok(())
    }

    /// Un attacco (uno o più colpi) contro un bersaglio. Restituisce l'esperienza.
    #[allow(clippy::too_many_arguments)]
    fn strike(
        &mut self,
        idx: usize,
        from: Pos,
        cast: Cast,
        o: Outcome,
        ulevel: i32,
        uteam: u8,
        ev: &mut Vec<Event>,
    ) -> i32 {
        let ab = cast.ability.def();
        let physical = ab.kind == Kind::Physical;
        let uid = self.units[idx].id;
        let enemy = self.units[o.target].team != uteam;
        let tlevel = self.units[o.target].level;
        let mut xp = 0;
        let mut total = 0;
        let mut combo = o.combo;
        // Colpo doppio: solo attacchi fisici su un bersaglio solo.
        let mut hits = vec![100; o.hits.max(1) as usize];
        let double = self.units[idx].perks.double;
        if physical && enemy && ab.aoe == 0 && double > 0 && self.rng.percent(double) {
            hits.push(50);
        }
        for pct in hits {
            if !self.units[o.target].is_active() || !self.units[idx].is_active() {
                break;
            }
            if !self.rng.percent(o.hit_pct) {
                self.units[idx].tally.misses += 1;
                ev.push(Event::Missed {
                    unit: self.units[o.target].id,
                    by: uid,
                });
                if enemy && self.units[o.target].reflex == Some(Reflex::Offbeat) {
                    ev.push(Event::Reacted {
                        unit: self.units[o.target].id,
                        reflex: Reflex::Offbeat,
                    });
                    self.shift_ct(o.target, 25, ev);
                }
                continue;
            }
            let crit = o.crit_pct > 0 && self.rng.percent(o.crit_pct);
            let mut amount = self.vary(o.amount) * pct / 100;
            if crit {
                amount = amount * (CRIT_PCT + self.units[idx].perks.crit_dmg) / 100;
            }
            let dealt = self.hurt(o.target, Some(idx), amount.max(1), crit, combo, ev);
            total += dealt;
            if enemy {
                self.units[idx].tally.damage_dealt += dealt;
            }
            if let Some(c) = combo.take() {
                self.apply_combo(idx, o.target, c, dealt, ev);
            }
            let down = !self.units[o.target].is_active();
            if down {
                if enemy {
                    xp += 20;
                    self.on_kill(idx, ev);
                }
                break;
            }
            // Il dolore sveglia; poi gli status dell'abilità e dell'arma.
            if self.units[o.target].remove_status(Status::Sleep) {
                ev.push(Event::StatusCleared {
                    unit: self.units[o.target].id,
                    status: Status::Sleep,
                });
            }
            let mut effects: Vec<StatusEffect> = o.status.into_iter().collect();
            if physical && enemy {
                let gear = &self.units[idx].perks.on_hit;
                effects.extend(gear.iter().filter(|e| Some(**e) != o.status));
            }
            for e in effects {
                self.try_status(Some(idx), o.target, e, ev);
            }
        }
        if total == 0 {
            return xp;
        }
        if enemy {
            xp += (10 + 2 * (tlevel - ulevel)).clamp(1, 40);
        }
        let gear_drain = if physical && enemy {
            self.units[idx].perks.drain_pct
        } else {
            0
        };
        let drain_pct = if ab.drain { 50 } else { 0 } + gear_drain;
        if drain_pct > 0 && o.target != idx && self.units[idx].is_active() {
            let gain = total * drain_pct / 100;
            self.recover(idx, gain, ev);
        }
        let t = &mut self.units[o.target];
        if t.is_active() {
            if ab.mp_burn > 0 && enemy {
                let amount = ab.mp_burn.min(t.mp);
                t.mp -= amount;
                if amount > 0 {
                    ev.push(Event::MpBurned {
                        unit: t.id,
                        by: uid,
                        amount,
                    });
                }
            }
            if ab.ct != 0 && enemy {
                self.shift_ct(o.target, ab.ct, ev);
            }
            if ab.push != 0 && o.target != idx {
                self.push(idx, from, o.target, ab.push, ev);
            }
            if enemy {
                self.react(idx, o.target, physical, total, ev);
            }
        }
        xp
    }

    /// Toglie HP (tenendo conto di scudo di mana e resistenze estreme).
    /// Restituisce il danno agli HP.
    fn hurt(
        &mut self,
        ti: usize,
        by: Option<usize>,
        amount: i32,
        crit: bool,
        combo: Option<Combo>,
        ev: &mut Vec<Event>,
    ) -> i32 {
        let by_id = by.map(|b| self.units[b].id);
        let foe = by.is_some_and(|b| self.units[b].team != self.units[ti].team);
        let t = &mut self.units[ti];
        let id = t.id;
        let mut amount = amount;
        if foe {
            t.last_hit_by = by_id;
            if t.has_reflex(Reflex::Foresight) {
                t.reflex_spent = true;
                ev.push(Event::Reacted {
                    unit: id,
                    reflex: Reflex::Foresight,
                });
            }
            if t.reflex == Some(Reflex::ManaShield) && t.mp > 0 {
                let soak = (amount * 30 / 100).min(t.mp);
                if soak > 0 {
                    t.mp -= soak;
                    amount -= soak;
                    ev.push(Event::Reacted {
                        unit: id,
                        reflex: Reflex::ManaShield,
                    });
                }
            }
        }
        let mut amount = amount.min(t.hp);
        let mut endured = false;
        if amount >= t.hp && t.hp > 1 {
            if t.has_reflex(Reflex::DragonHeart) {
                t.reflex_spent = true;
                endured = true;
            } else if t.perks.undying && !t.undying_spent {
                t.undying_spent = true;
                endured = true;
            }
            if endured {
                amount = t.hp - 1;
            }
        }
        t.hp -= amount;
        t.tally.damage_taken += amount;
        ev.push(Event::Damaged {
            unit: id,
            by: by_id.unwrap_or(id),
            amount,
            hp: t.hp,
            crit,
            combo,
        });
        if endured {
            ev.push(Event::Endured { unit: id });
        }
        if t.hp == 0 {
            self.defeat(ti, ev);
        }
        amount
    }

    /// Un'unità cade KO.
    fn defeat(&mut self, ti: usize, ev: &mut Vec<Event>) {
        let t = &mut self.units[ti];
        t.hp = 0;
        t.condition = Condition::Defeated;
        t.statuses.clear();
        ev.push(Event::Defeated { unit: t.id });
        for i in 0..self.units.len() {
            if i != ti && self.units[i].is_active() && self.units[i].reflex == Some(Reflex::Harvest)
            {
                let u = &mut self.units[i];
                ev.push(Event::Reacted {
                    unit: u.id,
                    reflex: Reflex::Harvest,
                });
                u.mp = (u.mp + 6).min(u.stats.max_mp);
                let gain = u.stats.max_hp / 10;
                self.recover(i, gain, ev);
            }
        }
    }

    /// Chi abbatte un nemico raccoglie i premi dei suoi oggetti e talenti.
    fn on_kill(&mut self, idx: usize, ev: &mut Vec<Event>) {
        let u = &mut self.units[idx];
        u.tally.kills += 1;
        if !u.is_active() {
            return;
        }
        u.mp = (u.mp + u.perks.mana_on_kill).min(u.stats.max_mp);
        let gain = u.stats.max_hp * u.perks.life_on_kill / 100;
        self.recover(idx, gain, ev);
    }

    /// Recupero su sé stessi (assorbimento, premi): non è una cura lanciata.
    fn recover(&mut self, idx: usize, amount: i32, ev: &mut Vec<Event>) {
        let u = &mut self.units[idx];
        let amount = if u.has(Status::Blight) {
            amount / 2
        } else {
            amount
        };
        let gain = amount.min(u.stats.max_hp - u.hp);
        if gain > 0 && u.is_active() {
            u.hp += gain;
            ev.push(Event::Healed {
                unit: u.id,
                by: u.id,
                amount: gain,
                hp: u.hp,
            });
        }
    }

    fn heal(&mut self, ti: usize, by: UnitId, amount: i32, ev: &mut Vec<Event>) -> i32 {
        let t = &mut self.units[ti];
        let amount = amount.min(t.stats.max_hp - t.hp).max(0);
        t.hp += amount;
        ev.push(Event::Healed {
            unit: t.id,
            by,
            amount,
            hp: t.hp,
        });
        if let Some(u) = self.units.get_mut(by as usize) {
            u.tally.healing_done += amount;
        }
        amount
    }

    fn shift_ct(&mut self, ti: usize, amount: i32, ev: &mut Vec<Event>) {
        let t = &mut self.units[ti];
        let before = t.ct;
        t.ct = (t.ct + amount).max(-40);
        ev.push(Event::CtShifted {
            unit: t.id,
            amount: t.ct - before,
        });
    }

    /// Conseguenze di una reazione elementale.
    fn apply_combo(&mut self, idx: usize, ti: usize, c: Combo, dealt: i32, ev: &mut Vec<Event>) {
        let tid = self.units[ti].id;
        let pos = self.units[ti].pos;
        let uteam = self.units[idx].team;
        let clear = |b: &mut Battle, s: Status, ev: &mut Vec<Event>| {
            if b.units[ti].remove_status(s) {
                ev.push(Event::StatusCleared {
                    unit: tid,
                    status: s,
                });
            }
        };
        let sure = |status, duration| StatusEffect {
            status,
            chance: 100,
            duration,
        };
        match c {
            Combo::Conduct => {
                clear(self, Status::Wet, ev);
                for i in 0..self.units.len() {
                    let v = &self.units[i];
                    if i != ti
                        && i != idx
                        && v.is_active()
                        && v.team != uteam
                        && v.pos.dist(pos) <= 2
                        && v.has(Status::Wet)
                    {
                        let shock = (dealt * 35 / 100).max(1);
                        let d = self.hurt(i, Some(idx), shock, false, Some(Combo::Conduct), ev);
                        self.units[idx].tally.damage_dealt += d;
                        if !self.units[i].is_active() {
                            self.on_kill(idx, ev);
                        }
                    }
                }
            }
            Combo::Freeze => {
                clear(self, Status::Wet, ev);
                if self.units[ti].is_active() {
                    let e = StatusEffect {
                        status: Status::Frozen,
                        chance: 80,
                        duration: 1,
                    };
                    self.try_status(Some(idx), ti, e, ev);
                }
            }
            Combo::Steam => {
                clear(self, Status::Burn, ev);
                clear(self, Status::Frozen, ev);
                self.set_field(pos, FieldKind::Mist, 1, ev);
            }
            Combo::Detonate => clear(self, Status::Poison, ev),
            Combo::Spread => {
                for i in 0..self.units.len() {
                    let v = &self.units[i];
                    if i != ti && v.is_active() && v.team != uteam && v.pos.dist(pos) == 1 {
                        self.try_status(Some(idx), i, sure(Status::Burn, 2), ev);
                    }
                }
            }
            Combo::Mud => {
                clear(self, Status::Wet, ev);
                if self.units[ti].is_active() {
                    self.try_status(Some(idx), ti, sure(Status::Burden, 2), ev);
                }
            }
            Combo::Shatter => {
                clear(self, Status::Frozen, ev);
                if self.units[ti].is_active() {
                    self.try_status(Some(idx), ti, sure(Status::Broken, 2), ev);
                }
            }
            Combo::Exorcise => {
                clear(self, Status::Blight, ev);
                clear(self, Status::Doom, ev);
            }
            Combo::Wither => {
                clear(self, Status::Regen, ev);
                if self.units[idx].is_active() {
                    self.try_status(Some(idx), idx, sure(Status::Regen, 2), ev);
                }
            }
        }
    }

    /// Reazioni di chi ha subito un attacco nemico ed è ancora in piedi.
    fn react(&mut self, idx: usize, ti: usize, physical: bool, total: i32, ev: &mut Vec<Event>) {
        let t = &self.units[ti];
        if t.has(Status::Sleep) || t.has(Status::Frozen) {
            return;
        }
        let (tid, tpos) = (t.id, t.pos);
        let close = self.units[idx].pos.dist(tpos) == 1;
        let low = |pct: i32| t.hp * 100 < t.stats.max_hp * pct;
        let reflex = t.reflex;
        let fires = match reflex {
            Some(Reflex::Counter | Reflex::StaticCharge) => physical && close,
            Some(Reflex::Caltrops) => close,
            Some(Reflex::Stoneform) => physical && !t.has(Status::Aegis),
            Some(Reflex::SpellEater) => !physical,
            Some(Reflex::FirstAid) => !t.reflex_spent && low(35),
            Some(Reflex::Vanish) => !t.reflex_spent && low(50),
            Some(Reflex::Refrain | Reflex::TimeSlip | Reflex::HotBlood) => true,
            _ => false,
        };
        let chance = t.perks.counter + if reflex == Some(Reflex::Flow) { 40 } else { 0 };
        let thorns = t.perks.thorns;
        if fires {
            let r = reflex.unwrap();
            ev.push(Event::Reacted {
                unit: tid,
                reflex: r,
            });
            if r.once() {
                self.units[ti].reflex_spent = true;
            }
            let max_hp = self.units[ti].stats.max_hp;
            match r {
                Reflex::Counter => self.riposte(ti, idx, 60, ev),
                Reflex::StaticCharge => {
                    let shock = (self.units[idx].stats.max_hp * 6 / 100).max(1);
                    self.retaliate(ti, idx, shock, ev);
                }
                Reflex::Caltrops => {
                    let at = self.units[idx].pos;
                    self.set_field(at, FieldKind::Thorns, 2, ev);
                }
                Reflex::Stoneform => {
                    self.units[ti].add_status(Status::Aegis, 1);
                    ev.push(Event::StatusApplied {
                        unit: tid,
                        status: Status::Aegis,
                    });
                }
                Reflex::SpellEater => {
                    let u = &mut self.units[ti];
                    let amount = (u.stats.max_mp / 10).max(2).min(u.stats.max_mp - u.mp);
                    u.mp += amount;
                    ev.push(Event::MpRestored {
                        unit: tid,
                        by: tid,
                        amount,
                        mp: u.mp,
                    });
                }
                Reflex::FirstAid => self.recover(ti, max_hp / 4, ev),
                Reflex::Vanish => {
                    self.units[ti].add_status(Status::Shadow, 2);
                    ev.push(Event::StatusApplied {
                        unit: tid,
                        status: Status::Shadow,
                    });
                }
                Reflex::Refrain => {
                    let team = self.units[ti].team;
                    for i in 0..self.units.len() {
                        let v = &self.units[i];
                        if v.is_active() && v.team == team && v.pos.dist(tpos) <= 1 {
                            let gain = v.stats.max_hp * 4 / 100;
                            self.recover(i, gain, ev);
                        }
                    }
                }
                Reflex::TimeSlip => self.shift_ct(idx, -12, ev),
                Reflex::HotBlood => self.shift_ct(ti, 10, ev),
                _ => {}
            }
        }
        if physical && close && self.units[idx].is_active() && self.units[ti].is_active() {
            if thorns > 0 {
                self.retaliate(ti, idx, (total * thorns / 100).max(1), ev);
            }
            if chance > 0 && self.units[idx].is_active() && self.rng.percent(chance) {
                self.riposte(ti, idx, 70, ev);
            }
        }
    }

    /// Colpo di risposta: attacco semplice a potenza ridotta.
    fn riposte(&mut self, ti: usize, idx: usize, power: i32, ev: &mut Vec<Event>) {
        if !self.units[idx].is_active() || !self.units[ti].is_active() {
            return;
        }
        let from = self.units[ti].pos;
        let element = self.units[ti].perks.attack_element;
        let base = self.physical_damage(ti, from, idx, power, 0);
        let amount = self.modify_damage(ti, idx, base, true, element, None, false, false);
        let amount = self.vary(amount);
        self.retaliate(ti, idx, amount, ev);
    }

    /// Danno di risposta: non provoca altre reazioni.
    fn retaliate(&mut self, ti: usize, idx: usize, amount: i32, ev: &mut Vec<Event>) {
        let d = self.hurt(idx, Some(ti), amount, false, None, ev);
        self.units[ti].tally.damage_dealt += d;
        if !self.units[idx].is_active() {
            self.on_kill(ti, ev);
        }
    }

    /// Spinge (o attira) un'unità: urti, cadute, acqua e rovi fanno male.
    fn push(&mut self, idx: usize, from: Pos, ti: usize, force: i32, ev: &mut Vec<Event>) {
        let t = &self.units[ti];
        if t.has(Status::Root) || t.pos == from {
            return;
        }
        let mut steps = force.abs() + self.is_omen(Omen::Gale) as i32;
        if t.people == People::Stonekin {
            steps -= 1;
        }
        let dir = if force > 0 {
            Dir::toward(from, t.pos)
        } else {
            Dir::toward(t.pos, from)
        };
        let (dx, dy) = dir.vec();
        let start = t.pos;
        let mut pos = start;
        let mut pct = 0;
        let soft = t.has(Status::Flight) || t.people == People::Winged || t.class == Class::Dragoon;
        let mut bumped = None;
        for _ in 0..steps {
            let next = Pos::new(pos.x + dx, pos.y + dy);
            let Some(tile) = self.map.tile(next) else {
                break;
            };
            let here = self.map.tile(pos).unwrap().height;
            if let Some(other) = self.unit_at(next) {
                pct += 5;
                bumped = Some(other);
                break;
            }
            if tile.height > here + 1 {
                pct += 6;
                break;
            }
            pos = next;
            let drop = here - tile.height;
            if drop > 1 && !soft {
                pct += 6 * (drop - 1);
            }
        }
        if pos == start && pct == 0 {
            return;
        }
        let t = &mut self.units[ti];
        t.pos = pos;
        let fall = (t.stats.max_hp * pct.min(40) / 100).min(t.hp);
        t.hp -= fall;
        t.tally.damage_taken += fall;
        let enemy = self.units[idx].team != self.units[ti].team;
        if enemy {
            self.units[idx].tally.damage_dealt += fall;
        }
        let t = &self.units[ti];
        ev.push(Event::Pushed {
            unit: t.id,
            from: start,
            to: pos,
            fall,
            hp: t.hp,
        });
        if t.hp == 0 {
            self.defeat(ti, ev);
            if enemy {
                self.on_kill(idx, ev);
            }
        } else if pos != start {
            self.step_on(ti, ev);
        }
        if let Some(o) = bumped {
            let v = &self.units[o];
            let amount = (v.stats.max_hp * 5 / 100).max(1).min(v.hp - 1);
            if amount > 0 && o != idx {
                self.hurt(o, None, amount, false, None, ev);
            }
        }
    }

    /// Conseguenze immediate della casella su cui ci si ferma.
    fn step_on(&mut self, idx: usize, ev: &mut Vec<Event>) {
        let u = &self.units[idx];
        if !u.is_active() || u.has(Status::Flight) {
            return;
        }
        if self.field_at(u.pos) == Some(FieldKind::Thorns) {
            let amount = (u.stats.max_hp * 5 / 100).max(1);
            self.field_damage(idx, FieldKind::Thorns, amount, ev);
        }
    }

    fn field_damage(&mut self, idx: usize, kind: FieldKind, amount: i32, ev: &mut Vec<Event>) {
        let u = &mut self.units[idx];
        let amount = amount.min(u.hp);
        u.hp -= amount;
        u.tally.damage_taken += amount;
        ev.push(Event::FieldDamage {
            unit: u.id,
            kind,
            amount,
            hp: u.hp,
        });
        if u.hp == 0 {
            self.defeat(idx, ev);
        }
    }

    /// Mette un campo su una casella per tanti giri (un giro = un turno per
    /// ogni unità in piedi).
    fn set_field(&mut self, pos: Pos, kind: FieldKind, rounds: i32, ev: &mut Vec<Event>) {
        let Some(tile) = self.map.tile(pos) else {
            return;
        };
        // Niente fuoco sull'acqua, niente ghiaccio sulla lava, niente rovi nella lava.
        let ok = match (kind, tile.terrain) {
            (FieldKind::Fire, Terrain::Water) => self.field_at(pos) == Some(FieldKind::Ice),
            (FieldKind::Ice | FieldKind::Thorns, Terrain::Lava) => false,
            _ => true,
        };
        if !ok {
            return;
        }
        let alive = self.units.iter().filter(|u| u.is_active()).count().max(2) as i32;
        let until = self.turn + (rounds * alive) as u32;
        self.fields.retain(|f| f.pos != pos);
        self.fields.push(Field { pos, kind, until });
        ev.push(Event::FieldSet { pos, kind });
    }

    fn clear_field(&mut self, pos: Pos, ev: &mut Vec<Event>) {
        if let Some(i) = self.fields.iter().position(|f| f.pos == pos) {
            let f = self.fields.remove(i);
            ev.push(Event::FieldGone { pos, kind: f.kind });
        }
    }

    fn expire_fields(&mut self, ev: &mut Vec<Event>) {
        let turn = self.turn;
        for f in self.fields.iter().filter(|f| f.until <= turn) {
            ev.push(Event::FieldGone {
                pos: f.pos,
                kind: f.kind,
            });
        }
        self.fields.retain(|f| f.until > turn);
    }

    /// Campi creati, trasformati o spenti da un'abilità sulla sua area.
    fn paint_fields(&mut self, ability: AbilityId, target: Pos, ev: &mut Vec<Event>) {
        let ab = ability.def();
        let element = ab.element;
        if ab.field.is_none() && element.is_none() {
            return;
        }
        let area: Vec<Pos> = self
            .map
            .positions()
            .filter(|p| p.dist(target) <= ab.aoe)
            .collect();
        for p in area {
            if let Some((kind, rounds)) = ab.field {
                self.set_field(p, kind, rounds, ev);
                continue;
            }
            let here = self.field_at(p);
            let terrain = self.map.tile(p).unwrap().terrain;
            match (element, here) {
                (Some(Element::Water | Element::Ice), Some(FieldKind::Fire)) => {
                    self.set_field(p, FieldKind::Mist, 1, ev);
                }
                (Some(Element::Fire), Some(FieldKind::Ice)) => self.clear_field(p, ev),
                (Some(Element::Fire), Some(FieldKind::Miasma | FieldKind::Thorns)) => {
                    self.set_field(p, FieldKind::Fire, 1, ev);
                }
                (Some(Element::Wind), Some(FieldKind::Mist | FieldKind::Miasma)) => {
                    self.clear_field(p, ev);
                }
                (Some(Element::Holy), Some(FieldKind::Miasma)) => self.clear_field(p, ev),
                (Some(Element::Fire), None) if terrain == Terrain::Thicket => {
                    self.set_field(p, FieldKind::Fire, 2, ev);
                }
                (Some(Element::Ice), None) if terrain == Terrain::Water => {
                    self.set_field(p, FieldKind::Ice, 3, ev);
                }
                _ => {}
            }
        }
    }

    /// Effetti del campo (e dell'acqua) su chi termina il turno sulla casella.
    fn field_effects(&mut self, idx: usize, ev: &mut Vec<Event>) {
        let u = &self.units[idx];
        if !u.is_active() {
            return;
        }
        let max = u.stats.max_hp;
        let flying = u.has(Status::Flight);
        let sure = |status, duration| StatusEffect {
            status,
            chance: 100,
            duration,
        };
        match self.field_at(u.pos) {
            Some(FieldKind::Fire) if !u.people.lava_proof() => {
                let half = u.perks.resist.contains(&Element::Fire);
                let amount = (max * if half { 3 } else { 6 } / 100).max(1);
                self.field_damage(idx, FieldKind::Fire, amount, ev);
                if self.units[idx].is_active() {
                    self.try_status(None, idx, sure(Status::Burn, 2), ev);
                }
            }
            Some(FieldKind::Miasma) => {
                self.try_status(None, idx, sure(Status::Poison, 3), ev);
            }
            Some(FieldKind::Thorns) if !flying => {
                self.field_damage(idx, FieldKind::Thorns, (max * 5 / 100).max(1), ev);
            }
            Some(FieldKind::Holy) => {
                let gain = max * 6 / 100 * self.healing_pct() / 100;
                self.recover(idx, gain, ev);
            }
            None => {
                let terrain = self.map.tile(u.pos).unwrap().terrain;
                if terrain == Terrain::Water && !flying && !u.has(Status::Wet) {
                    self.try_status(None, idx, sure(Status::Wet, 2), ev);
                }
            }
            _ => {}
        }
    }

    /// Tira la probabilità e applica uno status; restituisce se è riuscito.
    fn try_status(
        &mut self,
        by: Option<usize>,
        target: usize,
        e: StatusEffect,
        ev: &mut Vec<Event>,
    ) -> bool {
        let mut chance = e.chance;
        let foe = by.is_some_and(|b| self.units[b].team != self.units[target].team);
        let t = &self.units[target];
        let id = t.id;
        if e.status.is_negative() {
            if let Some(b) = by.filter(|_| foe) {
                chance = chance * (100 + self.units[b].perks.potency) / 100;
            }
            if foe && self.is_omen(Omen::WitchHour) {
                chance = chance * 125 / 100;
            }
            chance = chance * (100 - t.perks.tenacity) / 100;
            if t.reflex == Some(Reflex::Antidote) {
                chance /= 2;
            }
            if t.elite && matches!(e.status, Status::Sleep | Status::Frozen | Status::Doom) {
                chance /= 2;
            }
        }
        if t.perks.immune.contains(&e.status) || !self.rng.percent(chance) {
            ev.push(Event::StatusResisted {
                unit: id,
                status: e.status,
            });
            return false;
        }
        if let Some(gone) = self.units[target].add_status(e.status, e.duration) {
            ev.push(Event::StatusCleared {
                unit: id,
                status: gone,
            });
        }
        ev.push(Event::StatusApplied {
            unit: id,
            status: e.status,
        });
        true
    }

    /// Toglie gli status negativi. Restituisce l'esperienza.
    fn cleanse(&mut self, ti: usize, ev: &mut Vec<Event>) -> i32 {
        let mut xp = 0;
        let id = self.units[ti].id;
        for s in self.units[ti].negative_statuses() {
            self.units[ti].remove_status(s);
            ev.push(Event::StatusCleared {
                unit: id,
                status: s,
            });
            xp += 6;
        }
        xp
    }

    /// Abilità di supporto: purificazione e/o status. Restituisce l'esperienza.
    fn apply_support(&mut self, idx: usize, o: Outcome, ev: &mut Vec<Event>) -> i32 {
        let mut xp = 0;
        if o.cleanse {
            xp += self.cleanse(o.target, ev);
        }
        if let Some(e) = o.status
            && self.try_status(Some(idx), o.target, e, ev)
        {
            xp += 6;
        }
        xp
    }

    /// Effetti di fine turno dell'unità: veleno, ustione, rigenerazione, durate.
    fn end_of_turn_effects(&mut self, idx: usize, ev: &mut Vec<Event>) {
        let healing = self.healing_pct();
        if !self.units[idx].is_active() {
            return;
        }
        let max = self.units[idx].stats.max_hp;
        let id = self.units[idx].id;
        for (status, pct) in [
            (Status::Poison, crate::status::TICK_PCT),
            (Status::Burn, crate::status::BURN_PCT),
        ] {
            let u = &mut self.units[idx];
            if !u.has(status) {
                continue;
            }
            let amount = (max * pct / 100).max(1).min(u.hp);
            u.hp -= amount;
            u.tally.damage_taken += amount;
            ev.push(Event::StatusDamage {
                unit: id,
                status,
                amount,
                hp: u.hp,
            });
            if u.hp == 0 {
                self.defeat(idx, ev);
                return;
            }
        }
        let u = &mut self.units[idx];
        let gear_regen = u.perks.regen_pct;
        if gear_regen < 0 {
            // Oggetti maledetti: tolgono HP ma non uccidono.
            let amount = (max * -gear_regen / 100).max(1).min(u.hp - 1);
            if amount > 0 {
                u.hp -= amount;
                ev.push(Event::Damaged {
                    unit: id,
                    by: id,
                    amount,
                    hp: u.hp,
                    crit: false,
                    combo: None,
                });
            }
        } else if u.has(Status::Regen) {
            let amount =
                (max * crate::status::TICK_PCT.max(gear_regen) / 100 * healing / 100).max(1);
            self.recover(idx, amount, ev);
        } else if gear_regen > 0 {
            let amount = (max * gear_regen / 100 * healing / 100).max(1);
            self.recover(idx, amount, ev);
        }
        let u = &mut self.units[idx];
        let mut expired = Vec::new();
        for (s, turns) in u.statuses.iter_mut() {
            *turns -= 1;
            if *turns <= 0 {
                expired.push(*s);
            }
        }
        for s in expired {
            self.units[idx].remove_status(s);
            ev.push(Event::StatusExpired {
                unit: id,
                status: s,
            });
            if s == Status::Doom {
                let u = &mut self.units[idx];
                let amount = if u.elite { u.hp / 2 } else { u.hp };
                u.hp -= amount;
                u.tally.damage_taken += amount;
                ev.push(Event::StatusDamage {
                    unit: id,
                    status: s,
                    amount,
                    hp: u.hp,
                });
                if u.hp == 0 {
                    self.defeat(idx, ev);
                    return;
                }
            }
        }
    }

    fn penalize(&mut self, idx: usize, statute: Statute, ev: &mut Vec<Event>) {
        let u = &mut self.units[idx];
        u.penalties += 1;
        u.tally.violations += 1;
        ev.push(Event::StatuteViolated {
            unit: u.id,
            statute,
        });
        if !u.is_active() {
            return;
        }
        if u.penalties >= EXPEL_AT {
            u.condition = Condition::Expelled;
            ev.push(Event::Expelled { unit: u.id });
        } else {
            u.suspended += SUSPEND_TURNS;
            ev.push(Event::Suspended {
                unit: u.id,
                turns: SUSPEND_TURNS,
            });
        }
    }

    /// Estrae il bottino delle unità appena sconfitte (una volta sola per unità).
    fn roll_drops(&mut self, ev: &mut Vec<Event>) {
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if u.condition != Condition::Defeated || self.loot_rolled.contains(&u.id) {
                continue;
            }
            let (id, team, pos, level) = (u.id, u.team as usize, u.pos, u.level);
            self.loot_rolled.push(id);
            // La fortuna di chi ha dato l'ultimo colpo conta.
            let luck = u
                .last_hit_by
                .and_then(|k| self.units.get(k as usize))
                .map_or(0, |k| k.perks.fortune)
                + if self.is_omen(Omen::Fortune) { 45 } else { 0 };
            let base = self.loot_rules.chance[team];
            let special = base > 0 && (self.loot_rules.champion == Some(id) || u.elite);
            let chance = if special {
                100
            } else {
                base * (100 + luck) / 100
            };
            if chance <= 0 || !self.rng.percent(chance) {
                continue;
            }
            let boost = self.loot_rules.boost[team] + luck / 15 + if special { 4 } else { 0 };
            // Campioni e nemesi lasciano due oggetti.
            for _ in 0..1 + special as usize {
                // Metà delle volte il bottino si adatta a chi può raccoglierlo.
                let foes: Vec<Class> = self
                    .units
                    .iter()
                    .filter(|o| o.team as usize != team)
                    .map(|o| o.class)
                    .collect();
                let wearer =
                    (!foes.is_empty()).then(|| foes[self.rng.below(foes.len() as u32) as usize]);
                let item = gear::roll_item_for(&mut self.rng, level, boost, wearer);
                self.loot.push(LootDrop {
                    pos,
                    item,
                    team: team as u8,
                    from: id,
                });
                ev.push(Event::LootDropped {
                    unit: id,
                    pos,
                    rarity: item.rarity(),
                });
            }
        }
    }

    /// Raccoglie gli oggetti avversari sulla casella in cui l'unità si è fermata.
    fn pick_up(&mut self, unit: UnitId, team: u8, at: Pos, ev: &mut Vec<Event>) {
        let mut i = 0;
        while i < self.loot.len() {
            if self.loot[i].pos == at && self.loot[i].team != team {
                let d = self.loot.remove(i);
                self.picked.push((unit, d.item));
                ev.push(Event::LootPicked {
                    unit,
                    item: d.item,
                    from: d.from,
                });
            } else {
                i += 1;
            }
        }
    }

    /// Oggetti a terra su una casella.
    pub fn loot_at(&self, p: Pos) -> impl Iterator<Item = &LootDrop> {
        self.loot.iter().filter(move |d| d.pos == p)
    }

    fn vary(&mut self, amount: i32) -> i32 {
        (amount * self.rng.range(90, 110) / 100).max(1)
    }

    fn finish_turn(&mut self, idx: usize, ev: &mut Vec<Event>) {
        let terrain = self.map.tile(self.units[idx].pos).unwrap().terrain;
        let u = &mut self.units[idx];
        if u.is_active() {
            let pct = if u.people.lava_proof() {
                0
            } else {
                terrain.end_turn_damage_pct()
            };
            if pct > 0 {
                let amount = (u.stats.max_hp * pct / 100).max(1).min(u.hp);
                u.hp -= amount;
                u.tally.damage_taken += amount;
                ev.push(Event::TerrainDamage {
                    unit: u.id,
                    terrain,
                    amount,
                    hp: u.hp,
                });
                if u.hp == 0 {
                    u.condition = Condition::Defeated;
                    ev.push(Event::Defeated { unit: u.id });
                }
            }
        }
        self.field_effects(idx, ev);
        self.end_of_turn_effects(idx, ev);
        let u = &mut self.units[idx];
        u.ct -= 60 + 20 * self.moved as i32 + 20 * self.acted as i32;
        self.active = None;
        self.check_victory(ev);
        if self.winner.is_none() {
            self.advance(ev);
        }
    }

    /// Fa scorrere il tempo (CT) fino al prossimo turno giocabile.
    fn advance(&mut self, ev: &mut Vec<Event>) {
        loop {
            if self.turn >= MAX_TURNS {
                self.winner = Some(None);
                ev.push(Event::BattleEnded { winner: None });
                return;
            }
            while !self.units.iter().any(|u| u.is_active() && u.ct >= CT_READY) {
                for u in self.units.iter_mut().filter(|u| u.is_active()) {
                    u.ct += u.effective_speed();
                }
            }
            let mut pick: Option<usize> = None;
            for (i, u) in self.units.iter().enumerate() {
                if u.is_active() && u.ct >= CT_READY && pick.is_none_or(|p| u.ct > self.units[p].ct)
                {
                    pick = Some(i);
                }
            }
            let idx = pick.expect("almeno un'unità pronta");
            self.turn += 1;
            self.expire_fields(ev);
            self.omen_round(ev);
            let u = &mut self.units[idx];
            if u.suspended > 0 {
                u.suspended -= 1;
                u.ct -= 60;
                ev.push(Event::TurnSkipped { unit: u.id });
                continue;
            }
            if u.has(Status::Sleep) || u.has(Status::Frozen) {
                u.ct -= 60;
                let id = u.id;
                ev.push(Event::Asleep { unit: id });
                self.end_of_turn_effects(idx, ev);
                self.check_victory(ev);
                if self.winner.is_some() {
                    return;
                }
                continue;
            }
            let u = &mut self.units[idx];
            let link = if u.reflex == Some(Reflex::SpiritLink) {
                5
            } else {
                0
            };
            let flow = (u.stats.max_mp / 10).max(2) + u.perks.mana_regen + link;
            u.mp = (u.mp + flow).clamp(0, u.stats.max_mp);
            self.active = Some(idx);
            self.moved = false;
            self.acted = false;
            ev.push(Event::TurnStarted {
                unit: u.id,
                turn: self.turn,
            });
            return;
        }
    }

    fn check_victory(&mut self, ev: &mut Vec<Event>) {
        if self.winner.is_some() {
            return;
        }
        let alive = |t: u8| self.units.iter().any(|u| u.team == t && u.is_active());
        let champion_down = match self.objective {
            Objective::Champion(id) => self.units.get(id as usize).is_some_and(|u| !u.is_active()),
            Objective::Rout => false,
        };
        let w = match (alive(0), alive(1)) {
            (true, true) if champion_down => Some(0),
            (true, true) => return,
            (true, false) => Some(0),
            (false, true) => Some(1),
            (false, false) => None,
        };
        self.winner = Some(w);
        self.active = None;
        ev.push(Event::BattleEnded { winner: w });
    }

    /// Impronta dello stato: due simulazioni concordano se e solo se (in pratica) coincide.
    pub fn state_hash(&self) -> u64 {
        let mut h = Fnv::default();
        h.u64(self.rng.state());
        h.i32(self.turn as i32);
        h.i32(self.active.map_or(-1, |i| i as i32));
        h.i32(self.moved as i32 * 2 + self.acted as i32);
        h.i32(match self.winner {
            None => -2,
            Some(None) => -1,
            Some(Some(t)) => t as i32,
        });
        for u in &self.units {
            for v in [
                u.id as i32,
                u.hp,
                u.mp,
                u.pos.x,
                u.pos.y,
                u.facing as i32,
                u.ct,
                u.level,
                u.xp,
                u.condition as i32,
                u.suspended,
                u.penalties,
            ] {
                h.i32(v);
            }
            for (st, turns) in &u.statuses {
                h.i32(*st as i32 * 1000 + turns);
            }
            h.i32(u.reflex_spent as i32 * 2 + u.undying_spent as i32);
        }
        for f in &self.fields {
            for v in [f.pos.x, f.pos.y, f.kind as i32, f.until as i32] {
                h.i32(v);
            }
        }
        h.0
    }
}

/// Il bersaglio è una preda di questo tipo?
fn is_prey(p: gear::Prey, u: &Unit, t: &Unit) -> bool {
    use gear::Prey;
    match p {
        Prey::Heavy => t.heavy_armor() || t.stats.def >= t.stats.atk,
        Prey::Caster => t.stats.mag > t.stats.atk,
        Prey::Healer => t.class.is_support(),
        Prey::Swift => t.stats.evade >= 12,
        Prey::Elder => t.level > u.level,
    }
}

/// Bonus al colpire in base al lato da cui arriva l'attacco.
pub(crate) fn facing_bonus(target_facing: Dir, target: Pos, attacker: Pos) -> i32 {
    if target == attacker {
        return 0;
    }
    let toward = Dir::toward(target, attacker);
    let (fx, fy) = target_facing.vec();
    let (ax, ay) = toward.vec();
    match fx * ax + fy * ay {
        1 => 0,   // di fronte
        -1 => 30, // alle spalle
        _ => 15,  // di fianco
    }
}

struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    fn u64(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }

    fn i32(&mut self, v: i32) {
        self.u64(v as u32 as u64);
    }
}
