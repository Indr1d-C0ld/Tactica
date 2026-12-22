//! IA delle unità non giocate da persone.
//!
//! Ogni unità ragiona secondo il proprio **carattere** (`persona::Temper`): i
//! pesi del carattere (`Mind`) entrano nella valutazione di ogni mossa. L'unità
//! confronta tutte le coppie (casella, abilità, bersaglio) sommando ciò che
//! ottiene (danni, uccisioni, cure, status, reazioni, campi, spinte) e quanto
//! vale la casella in cui resta (minacce nemiche, terreno, altezza, bottino,
//! distanza preferita). Può anche colpire prima e spostarsi dopo.
//!
//! Tutto è deterministico: stessa battaglia, stessa mossa.

use std::collections::VecDeque;

use crate::ability::{Ability as AbilityDef, Element, Kind};
use crate::battle::{Action, Battle, Event, Outcome};
use crate::combo::Combo;
use crate::consumable::Cast;
use crate::field::FieldKind;
use crate::map::{Dir, Pos, Terrain};
use crate::persona::{Mind, Temper};
use crate::status::Status;
use crate::statute::EXPEL_AT;
use crate::unit::{Condition, Unit};

const VIOLATION_SCORE: i32 = -100_000;
/// Costo stimato di un consumabile: l'IA lo usa solo se ne vale la pena.
const ITEM_COST: i32 = 30;
/// Muoversi costa iniziativa.
const MOVE_COST: i32 = 3;

/// Un nemico visto da chi deve decidere.
struct Threat {
    idx: usize,
    pos: Pos,
    /// Distanza a cui può colpire in un turno.
    reach: i32,
    /// Danno atteso del suo colpo migliore.
    damage: i32,
}

/// Ciò che non cambia mentre l'unità valuta le sue mosse.
struct Ctx {
    mind: Mind,
    temper: Temper,
    threats: Vec<Threat>,
    /// Bersaglio su cui la squadra concentra i colpi.
    focus: Option<usize>,
    /// Nemico più forte.
    strongest: Option<usize>,
    /// Punto a cui restare vicini e a che distanza.
    anchor: Option<(Pos, i32)>,
    /// Quanto costa camminare da ogni casella fino al punto (`i32::MAX`: non ci
    /// si arriva a piedi).
    walk: Vec<i32>,
    /// Ferita grave: meglio allontanarsi.
    retreat: bool,
}

impl Ctx {
    fn new(b: &Battle, idx: usize) -> Ctx {
        let u = &b.units[idx];
        let temper = u.temper();
        let mut mind = temper.mind();
        // Con il passare dei giri la pazienza finisce: niente fughe infinite.
        let rounds = b.turn() as i32 / b.units.len().max(1) as i32;
        mind.caution = mind.caution * (100 - (rounds - 4).clamp(0, 10) * 10) / 100;
        if rounds > 9 {
            mind.retreat = 0;
        }
        let enemies: Vec<usize> = (0..b.units.len())
            .filter(|&i| b.units[i].is_active() && b.units[i].team != u.team)
            .collect();
        let threats: Vec<Threat> = enemies.iter().map(|&e| threat(b, e, idx)).collect();
        // Il bersaglio di squadra: il più vicino a cadere fra quelli raggiungibili.
        let focus = enemies.iter().copied().min_by_key(|&e| {
            let t = &b.units[e];
            let near: i32 = b
                .units
                .iter()
                .filter(|a| a.is_active() && a.team == u.team)
                .map(|a| a.pos.dist(t.pos))
                .sum();
            let champion = if t.elite { -20 } else { 0 };
            (t.hp * 100 / t.stats.max_hp + near + champion, t.id)
        });
        let strongest = enemies.iter().copied().max_by_key(|&e| {
            let t = &b.units[e];
            (
                t.level * 10 + t.stats.atk.max(t.stats.mag) * 2 + t.stats.max_hp / 4,
                std::cmp::Reverse(t.id),
            )
        });
        let hp = u.hp * 100 / u.stats.max_hp.max(1);
        let retreat = hp < mind.retreat;
        let mut c = Ctx {
            mind,
            temper,
            threats,
            focus,
            strongest,
            anchor: None,
            walk: Vec::new(),
            retreat,
        };
        c.anchor = c.pick_anchor(b, idx);
        if let Some((p, _)) = c.anchor {
            c.walk = walk_map(b, idx, p);
        }
        c
    }

    /// Dove conviene stare quando non si colpisce nessuno.
    fn pick_anchor(&self, b: &Battle, idx: usize) -> Option<(Pos, i32)> {
        let u = &b.units[idx];
        let nearest = nearest_enemy(b, idx, u.pos);
        let wounded = b
            .units
            .iter()
            .filter(|a| {
                a.is_active()
                    && a.team == u.team
                    && a.id != u.id
                    && a.hp * 100 < a.stats.max_hp * 85
            })
            .min_by_key(|a| (a.hp * 100 / a.stats.max_hp, a.id))
            .map(|a| a.pos);
        let distance = if u.class.is_melee() { 1 } else { 3 };
        if self.retreat {
            return nearest.map(|p| (p, 7));
        }
        if u.class.is_support() || self.temper == Temper::Protector {
            if let Some(p) = wounded {
                return Some((p, 1 + !u.class.is_melee() as i32));
            }
            if u.class.is_support() {
                return nearest.map(|p| (p, 4));
            }
        }
        let pos = |i: Option<usize>| i.map(|i| b.units[i].pos);
        match self.temper {
            Temper::Hunter | Temper::Commander => pos(self.focus),
            Temper::Honorable => pos(self.strongest),
            Temper::Vengeful => u
                .last_hit_by
                .and_then(|k| b.units.get(k as usize))
                .filter(|k| k.is_active() && k.team != u.team)
                .map(|k| k.pos),
            _ => None,
        }
        .or(nearest)
        .map(|p| (p, distance))
    }

    /// Danni che ci si può aspettare restando su una casella.
    fn exposure(&self, p: Pos) -> i32 {
        self.threats
            .iter()
            .filter(|t| t.pos.dist(p) <= t.reach)
            .map(|t| t.damage)
            .sum()
    }

    /// Distanza dal punto: in linea d'aria se è già a tiro, altrimenti a piedi
    /// (dietro un muro o un dirupo si è lontani anche se vicini).
    fn distance(&self, b: &Battle, p: Pos, anchor: Pos, preferred: i32) -> i32 {
        let straight = p.dist(anchor);
        if self.retreat || straight <= preferred {
            return straight;
        }
        match self.walk[(p.y * b.map.width + p.x) as usize] {
            i32::MAX => straight + 12,
            w => w.max(straight),
        }
    }

    /// Quanto vale fermarsi su una casella (0 = indifferente).
    fn place(&self, b: &Battle, idx: usize, p: Pos) -> i32 {
        let u = &b.units[idx];
        let mut s = 0;
        // Minacce: pesano di più quando il colpo seguente potrebbe essere fatale.
        let danger = self.exposure(p);
        let mut caution = self.mind.caution;
        if self.retreat {
            caution = caution * 2 + 60;
        }
        if u.has(Status::Shadow) {
            caution /= 2;
        }
        let fatal = if danger >= u.hp { 160 } else { 100 };
        s -= danger.min(u.hp * 3 / 2) * caution / 100 * fatal / 100 / 4;
        if let Some((anchor, preferred)) = self.anchor {
            s -= (self.distance(b, p, anchor, preferred) - preferred).abs()
                * if self.retreat { 5 } else { 4 };
        }
        s += ground(b, u, p) * (60 + caution / 2) / 100;
        s += loot_value(b, u.team, p) * self.mind.greed / 100;
        // Chi protegge resta fra i compagni; chi teme non resta mai solo.
        if matches!(
            self.temper,
            Temper::Protector | Temper::Craven | Temper::Commander
        ) {
            let friends = b
                .units
                .iter()
                .filter(|a| a.is_active() && a.team == u.team && a.id != u.id && a.pos.dist(p) <= 2)
                .count() as i32;
            s += friends.min(3) * 3;
        }
        if p != u.pos {
            s -= MOVE_COST;
        }
        s
    }
}

/// Costo a piedi da ogni casella fino a `goal`, senza contare le altre unità.
fn walk_map(b: &Battle, idx: usize, goal: Pos) -> Vec<i32> {
    let u = &b.units[idx];
    let at = |p: Pos| (p.y * b.map.width + p.x) as usize;
    let mut best = vec![i32::MAX; (b.map.width * b.map.height) as usize];
    best[at(goal)] = 0;
    let mut q = VecDeque::from([goal]);
    while let Some(p) = q.pop_front() {
        let here = b.map.tile(p).unwrap();
        // Il punto d'arrivo è occupato: ci si ferma accanto.
        let enter = if p == goal {
            1
        } else {
            b.step_cost(u, p, here.terrain)
        };
        for nb in p.neighbors() {
            let Some(t) = b.map.tile(nb) else { continue };
            if !u.can_step(t.height, here.height) {
                continue;
            }
            let c = best[at(p)] + enter;
            if c < best[at(nb)] {
                best[at(nb)] = c;
                q.push_back(nb);
            }
        }
    }
    best
}

/// Quanto è buona una casella in sé: terreno, campi, altezza.
fn ground(b: &Battle, u: &Unit, p: Pos) -> i32 {
    let Some(t) = b.map.tile(p) else { return -100 };
    let flying = u.has(Status::Flight);
    let mut s = t.terrain.def_bonus() + t.terrain.evade_bonus() / 2 + t.height;
    if t.terrain == Terrain::Lava && !flying && !u.people.lava_proof() {
        s -= 25;
    }
    if t.terrain == Terrain::Water && !flying {
        s -= 4;
    }
    s += match b.field_at(p) {
        Some(FieldKind::Fire) if !u.people.lava_proof() => -24,
        Some(FieldKind::Miasma) => -20,
        Some(FieldKind::Thorns) if !flying => -14,
        Some(FieldKind::Holy) => {
            if u.hp < u.stats.max_hp {
                16
            } else {
                4
            }
        }
        Some(FieldKind::Mist) => 5,
        _ => 0,
    };
    s
}

/// Quanto può fare male un nemico a questa unità nel suo prossimo turno.
fn threat(b: &Battle, enemy: usize, me: usize) -> Threat {
    let e = &b.units[enemy];
    let mut damage = 0;
    let mut range = 0;
    if !e.has(Status::Sleep) && !e.has(Status::Frozen) {
        for a in e.abilities() {
            let d = a.def();
            if !matches!(d.kind, Kind::Physical | Kind::Magic)
                || e.mp < d.mp_cost
                || (d.kind == Kind::Magic && e.has(Status::Silence))
            {
                continue;
            }
            if let Some(o) = b
                .outcomes(enemy, e.pos, a, b.units[me].pos)
                .into_iter()
                .find(|o| o.target == me)
            {
                let hit = o.amount * o.hits * o.hit_pct.min(95) / 100;
                if hit > damage {
                    damage = hit;
                }
                range = range.max(b.range_of(enemy, a).1 + d.aoe);
            }
        }
    }
    let mov = if e.has(Status::Root) {
        0
    } else {
        e.move_points()
    };
    Threat {
        idx: enemy,
        pos: e.pos,
        reach: mov + range,
        damage,
    }
}

pub fn plan_turn(b: &Battle) -> Vec<Action> {
    let Some(idx) = b.active_index() else {
        return Vec::new();
    };
    let u = &b.units[idx];
    let c = Ctx::new(b, idx);
    let froms = if b.has_moved() {
        vec![u.pos]
    } else {
        b.reachable(idx)
    };
    let places: Vec<(Pos, i32)> = froms.iter().map(|&p| (p, c.place(b, idx, p))).collect();
    // Il posto migliore dove finire il turno se si agisce prima di muoversi.
    let best_place = places
        .iter()
        .copied()
        .max_by_key(|&(p, s)| (s, -p.dist(u.pos), -p.y, -p.x))
        .unwrap_or((u.pos, 0));

    let mut best: Option<(i32, Pos, Action)> = None;
    if !b.has_acted() {
        let abilities: Vec<_> = u
            .abilities()
            .into_iter()
            .filter(|&a| u.mp >= a.def().mp_cost)
            .collect();
        let bag: Vec<(u8, Cast)> = (0..u.bag.len() as u8)
            .filter_map(|s| b.item_cast(idx, s).map(|(_, cast)| (s, cast)))
            .collect();
        for &(from, place) in &places {
            let stay = if from == u.pos { best_place.1 } else { place };
            for &ability in &abilities {
                let range = b.range_of(idx, ability).1;
                for target in targets(b, idx, from, ability.def(), range) {
                    if b.check_target(idx, from, ability, target).is_err() {
                        continue;
                    }
                    let s = score(b, &c, idx, from, ability.into(), target, false);
                    if s > 0 && best.as_ref().is_none_or(|(bs, ..)| s + stay > *bs) {
                        best = Some((s + stay, from, Action::Act { ability, target }));
                    }
                }
            }
            for &(slot, cast) in &bag {
                let d = cast.ability.def();
                for target in targets(b, idx, from, d, d.range_max) {
                    if b.check_cast(idx, from, cast, target, true).is_err() {
                        continue;
                    }
                    let s = score(b, &c, idx, from, cast, target, true) - ITEM_COST;
                    if s > 0 && best.as_ref().is_none_or(|(bs, ..)| s + stay > *bs) {
                        best = Some((s + stay, from, Action::UseItem { slot, target }));
                    }
                }
            }
        }
    }

    match best {
        // Si colpisce da qui: la posizione si sceglie dopo, a cose fatte.
        Some((_, from, act)) if from == u.pos && !b.has_moved() && best_place.0 != u.pos => {
            vec![act]
        }
        Some((_, from, act)) => {
            let mut plan = Vec::new();
            if from != u.pos {
                plan.push(Action::Move(from));
            }
            plan.push(act);
            plan.push(Action::EndTurn(face(b, idx, &c, from)));
            plan
        }
        None => {
            let mut plan = Vec::new();
            let dest = if b.has_moved() { u.pos } else { best_place.0 };
            if dest != u.pos {
                plan.push(Action::Move(dest));
            }
            plan.push(Action::EndTurn(face(b, idx, &c, dest)));
            plan
        }
    }
}

/// Lato da mostrare a fine turno: verso la minaccia più pesante a portata.
fn face(b: &Battle, idx: usize, c: &Ctx, from: Pos) -> Dir {
    c.threats
        .iter()
        .filter(|t| t.pos != from)
        .max_by_key(|t| {
            let near = 20 - t.pos.dist(from).min(20);
            (near * 4 + t.damage / 4, std::cmp::Reverse(t.idx))
        })
        .map_or(b.units[idx].facing, |t| Dir::toward(from, t.pos))
}

/// Caselle che vale la pena mirare: quelle da cui l'area tocca qualcuno.
fn targets(b: &Battle, idx: usize, from: Pos, d: &AbilityDef, range: i32) -> Vec<Pos> {
    let mut out: Vec<Pos> = Vec::new();
    for (i, t) in b.units.iter().enumerate() {
        let ok = if d.revive {
            t.condition == Condition::Defeated && t.team == b.units[idx].team
        } else {
            t.is_active()
        };
        if !ok {
            continue;
        }
        let at = if i == idx { from } else { t.pos };
        if at.dist(from) > range + d.aoe {
            continue;
        }
        for dy in -d.aoe..=d.aoe {
            for dx in -d.aoe..=d.aoe {
                let p = Pos::new(at.x + dx, at.y + dy);
                if dx.abs() + dy.abs() <= d.aoe && p.dist(from) <= range && !out.contains(&p) {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// Gioca automaticamente finché la battaglia non finisce o si superano `max_actions`.
/// Restituisce le azioni (il "replay") e gli eventi.
pub fn autoplay(b: &mut Battle, max_actions: usize) -> (Vec<Action>, Vec<Event>) {
    let mut actions = Vec::new();
    let mut events = Vec::new();
    while !b.is_over() && actions.len() < max_actions {
        let turn = b.turn();
        let plan = plan_turn(b);
        if plan.is_empty() {
            break;
        }
        for a in plan {
            if b.is_over() || b.turn() != turn {
                break;
            }
            let ev = b.apply(a).expect("l'IA ha proposto un'azione non valida");
            actions.push(a);
            events.extend(ev);
        }
    }
    (actions, events)
}

/// Valore del bottino avversario su una casella (cresce con la rarità).
fn loot_value(b: &Battle, team: u8, p: Pos) -> i32 {
    b.loot_at(p)
        .filter(|d| d.team != team)
        .map(|d| 20 + 15 * d.item.rarity() as i32)
        .sum()
}

fn score(b: &Battle, c: &Ctx, idx: usize, from: Pos, cast: Cast, target: Pos, item: bool) -> i32 {
    let ability = cast.ability;
    let d = ability.def();
    let m = &c.mind;
    let u = &b.units[idx];
    let broken = b.violations_cast(from, ability, target, item).len() as i32;
    let mut s = 0;
    if broken > 0 {
        // Solo chi non rispetta le regole ci pensa, e mai se rischia l'espulsione.
        if m.lawful || u.penalties + broken >= EXPEL_AT {
            return VIOLATION_SCORE;
        }
        s -= 130 * broken;
    }
    let mut kills = 0;
    for o in b.outcomes_cast(idx, from, cast, target) {
        let t = &b.units[o.target];
        let ally = t.team == u.team;
        if d.revive {
            // Rimettere in campo un alleato vale moltissimo.
            s += (90 + o.amount) * m.support / 100;
            continue;
        }
        if d.restore_mp {
            let missing = t.stats.max_mp - t.mp;
            s += o.amount.min(missing) * if missing * 2 > t.stats.max_mp { 2 } else { 0 };
            continue;
        }
        if let Some(e) = o.status {
            let chance = if e.status.is_negative() {
                (e.chance * (100 - t.perks.tenacity) / 100).clamp(0, 100)
            } else {
                e.chance
            };
            if !t.perks.immune.contains(&e.status) {
                let weight = if ally { m.support } else { m.control };
                s += status_value(t, e.status) * chance / 100 * o.hit_pct / 100 * weight / 100;
            }
        }
        if o.cleanse {
            s += 20 * t.negative_statuses().len() as i32 * m.support / 100;
        }
        if d.ct != 0 && ally == (d.ct > 0) && o.target != idx {
            s += d.ct.abs() * if ally { m.support } else { m.control } / 200;
        }
        if o.amount == 0 && !o.heal {
            continue;
        }
        if o.heal {
            let eff = o.amount.min(t.stats.max_hp - t.hp);
            if ally {
                let urgent = t.hp * 100 < t.stats.max_hp * 35 && eff > 0;
                s += (eff * 3 / 2 + if urgent { 25 } else { 0 }) * m.support / 100;
            } else {
                s -= eff;
            }
        } else {
            s += strike_value(b, c, idx, from, d, &o, &mut kills);
        }
    }
    s += field_value(b, u.team, idx, from, d, target) * m.control / 100;
    if let Some(e) = d.self_effect {
        let v = status_value(u, e.status) * e.chance / 100;
        s += if e.status.is_negative() { -v } else { v };
    }
    if d.recoil > 0 {
        let price = u.stats.max_hp * d.recoil / 100;
        s -= if u.hp - price < u.stats.max_hp / 4 {
            price * 3
        } else {
            price
        };
    }
    // Chi ha pochi MP li tiene per le cose importanti.
    let mp = if item { 0 } else { d.mp_cost };
    let scarce = u.mp - mp < u.stats.max_mp / 4 && kills == 0;
    s - if scarce { mp } else { mp / 2 }
}

/// Valore di un colpo (danni, uccisione, preferenze del carattere).
fn strike_value(
    b: &Battle,
    c: &Ctx,
    idx: usize,
    from: Pos,
    d: &AbilityDef,
    o: &Outcome,
    kills: &mut i32,
) -> i32 {
    let m = &c.mind;
    let u = &b.units[idx];
    let t = &b.units[o.target];
    let full = o.amount * o.hits;
    let expected = full * o.hit_pct / 100 * (200 + o.crit_pct) / 200;
    let lethal = full * 9 / 10 >= t.hp;
    if t.team == u.team {
        return -(expected * 2 + if lethal { 100 } else { 0 });
    }
    let useful = expected.min(t.hp + t.hp / 4);
    let mut s = useful * m.aggression / 100;
    if lethal {
        s += 40 * o.hit_pct / 100 * m.kill / 100;
        *kills += 1;
    }
    let hurt = 100 - (t.hp - useful).max(0) * 100 / t.stats.max_hp.max(1);
    s += hurt * m.focus / 500;
    if c.focus == Some(o.target) {
        s += 10 * m.focus / 100;
    }
    if c.strongest == Some(o.target) {
        s += 18 * m.duel / 100;
    }
    if u.last_hit_by == Some(t.id) {
        s += 22 * m.vengeance / 100;
    }
    if t.class.is_support() {
        s += 6;
    }
    // Fianchi, spalle, tenaglia.
    let side = crate::battle::facing_bonus(t.facing, t.pos, from);
    s += side * m.flank / 300 + if o.pincer { 4 } else { 0 };
    if d.kind == Kind::Physical && side == 30 && m.duel > 0 {
        // Chi tiene all'onore non colpisce alle spalle se può evitarlo.
        s -= 15;
    }
    s += o.combo.map_or(0, |x| combo_value(b, t, x)) * m.control / 100;
    let drain = if d.drain { 50 } else { 0 }
        + if d.kind == Kind::Physical {
            u.perks.drain_pct
        } else {
            0
        };
    s += (expected * drain / 100).min(u.stats.max_hp - u.hp);
    s += d.mp_burn.min(t.mp) / 2;
    if d.push != 0 {
        s += push_value(b, from, t, d.push);
    }
    // Colpire da vicino chi contrattacca ha un prezzo.
    if d.kind == Kind::Physical && from.dist(t.pos) == 1 && !lethal {
        let price = t.perks.thorns + t.perks.counter / 3;
        s -= expected * price / 100;
    }
    s
}

fn combo_value(b: &Battle, t: &Unit, c: Combo) -> i32 {
    match c {
        Combo::Freeze => 22,
        Combo::Conduct => {
            12 * b
                .units
                .iter()
                .filter(|o| {
                    o.is_active()
                        && o.team == t.team
                        && o.id != t.id
                        && o.has(Status::Wet)
                        && o.pos.dist(t.pos) <= 2
                })
                .count() as i32
        }
        Combo::Spread | Combo::Shatter => 10,
        Combo::Mud | Combo::Wither => 7,
        // Dissolvere una maledizione fa anche un favore al nemico.
        Combo::Exorcise => -10,
        _ => 0,
    }
}

/// Dove finirebbe chi viene spinto: lava, salti, muri.
fn push_value(b: &Battle, from: Pos, t: &Unit, force: i32) -> i32 {
    if t.has(Status::Root) || t.pos == from {
        return 0;
    }
    let dir = if force > 0 {
        Dir::toward(from, t.pos)
    } else {
        Dir::toward(t.pos, from)
    };
    let (dx, dy) = dir.vec();
    let next = Pos::new(t.pos.x + dx, t.pos.y + dy);
    let (Some(here), Some(there)) = (b.map.tile(t.pos), b.map.tile(next)) else {
        return 0;
    };
    let mut s = 3;
    if b.unit_at(next).is_some() || there.height > here.height + 1 {
        return s + t.stats.max_hp / 20;
    }
    if there.terrain == Terrain::Lava {
        s += 20;
    }
    if matches!(b.field_at(next), Some(f) if f.is_harmful()) {
        s += 12;
    }
    let drop = here.height - there.height;
    if drop > 1 {
        s += t.stats.max_hp * 6 * (drop - 1) / 100;
    }
    s
}

/// Valore del campo creato da un'abilità, per chi ci si trova sopra.
fn field_value(b: &Battle, team: u8, idx: usize, from: Pos, d: &AbilityDef, target: Pos) -> i32 {
    let kind = match (d.field, d.element) {
        (Some((k, _)), _) => k,
        // Il fuoco sulla vegetazione la incendia.
        (None, Some(Element::Fire))
            if b.map
                .tile(target)
                .is_some_and(|t| t.terrain == Terrain::Thicket) =>
        {
            FieldKind::Fire
        }
        _ => return 0,
    };
    b.units
        .iter()
        .enumerate()
        .filter(|(_, u)| u.is_active())
        .map(|(i, u)| {
            let at = if i == idx { from } else { u.pos };
            if at.dist(target) > d.aoe || b.field_at(at) == Some(kind) {
                return 0;
            }
            let (good, v) = match kind {
                FieldKind::Fire => (false, 14),
                FieldKind::Miasma => (false, 13),
                FieldKind::Thorns => (false, 9),
                FieldKind::Ice => (false, 2),
                FieldKind::Holy => (true, 10),
                FieldKind::Mist => (true, 7),
            };
            if good == (u.team == team) { v } else { -v }
        })
        .sum()
}

/// Valore stimato di uno status sul bersaglio (positivo: utile a chi agisce,
/// perché gli status negativi vanno ai nemici e quelli positivi agli alleati).
fn status_value(t: &Unit, s: Status) -> i32 {
    let caster = || {
        t.abilities().iter().any(|a| {
            let d = a.def();
            d.mp_cost > 0 && matches!(d.kind, Kind::Magic | Kind::Heal | Kind::Support)
        })
    };
    let physical = t.stats.atk >= t.stats.mag;
    let base = match s {
        Status::Poison => 24,
        Status::Sleep => 35,
        Status::Silence => {
            if caster() {
                30
            } else {
                4
            }
        }
        Status::Slow => 18,
        Status::Root => {
            if t.class.is_melee() {
                18
            } else {
                9
            }
        }
        Status::Haste => 26,
        Status::Aegis => 20,
        Status::Burden => 16,
        Status::Flight => 10,
        Status::Regen => {
            if t.hp < t.stats.max_hp {
                18
            } else {
                6
            }
        }
        Status::Burn => {
            if physical {
                22
            } else {
                17
            }
        }
        Status::Wet => 9,
        Status::Frozen => 32,
        Status::Blind => {
            if physical {
                26
            } else {
                3
            }
        }
        Status::Fury => 20,
        Status::Weak => 20,
        Status::Broken => 18,
        Status::Marked => 15,
        Status::Veil => 15,
        Status::Focus => {
            if physical {
                2
            } else {
                20
            }
        }
        Status::Doom => 45,
        Status::Blight => 12,
        Status::Shadow => 18,
    };
    if t.has(s) { base / 5 } else { base }
}

fn nearest_enemy(b: &Battle, idx: usize, from: Pos) -> Option<Pos> {
    let team = b.units[idx].team;
    b.units
        .iter()
        .filter(|e| e.is_active() && e.team != team)
        .min_by_key(|e| (from.dist(e.pos), e.id))
        .map(|e| e.pos)
}
