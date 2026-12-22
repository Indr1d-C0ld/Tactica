//! GDExtension: espone il motore di regole `tactica-core` a Godot.
//!
//! - Online: `from_snapshot` ricostruisce una battaglia di sola consultazione
//!   dallo snapshot del server (caselle raggiungibili, bersagli, anteprime, IA).
//! - Offline: `new_local` crea una battaglia completa per la schermaglia locale.
//!
//! Lo scambio di dati strutturati avviene in JSON (stringhe), così GDScript non
//! dipende dai nomi interni dei tipi Rust.

// Il derive di gdext genera inizializzazioni `base: base`.
#![allow(clippy::redundant_field_names)]
// Le viste in JSON sono oggetti con molti campi.
#![recursion_limit = "256"]

mod fx;
mod paint;
mod spells;
mod stage;

use godot::classes::{Image, image::Format};
use godot::prelude::*;
use serde_json::{Value, json};
use tactica_core::ability::AbilityId;
use tactica_core::ai;
use tactica_core::omen::Omen;
use tactica_core::presets;
use tactica_core::rng::Rng;
use tactica_core::status::Status;
use tactica_core::text::describe_event;
use tactica_core::{Action, Battle, BattleSetup, Dir, Event, Pos, Snapshot, UnitSetup};

struct TacticaExtension;

#[gdextension]
unsafe impl ExtensionLibrary for TacticaExtension {}

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct TacticaEngine {
    battle: Option<Battle>,
    local: bool,
    base: Base<RefCounted>,
}

fn gs(s: impl AsRef<str>) -> GString {
    GString::from(s.as_ref())
}

fn pos(v: Vector2i) -> Pos {
    Pos::new(v.x, v.y)
}

fn vec2i(p: Pos) -> Vector2i {
    Vector2i::new(p.x, p.y)
}

fn ability(key: &GString) -> Option<AbilityId> {
    AbilityId::from_key(&key.to_string())
}

fn action_json(a: Action) -> GString {
    gs(serde_json::to_string(&a).expect("json"))
}

#[godot_api]
impl TacticaEngine {
    /// Battaglia locale completa (schermaglia offline). `units_json`: lista di UnitSetup.
    #[func]
    fn new_local(seed: i64, units_json: GString, statutes: i64) -> Option<Gd<Self>> {
        let units: Vec<UnitSetup> = match serde_json::from_str(&units_json.to_string()) {
            Ok(u) => u,
            Err(e) => {
                godot_error!("squadre non valide: {e}");
                return None;
            }
        };
        let setup = BattleSetup {
            seed: seed as u64,
            map: None,
            units,
            statutes: statutes.max(0) as usize,
            objective: Default::default(),
            omen: Omen::roll(&mut Rng::new(seed as u64 ^ 0x6f6d_656e)),
            // Schermaglia locale: i nemici sconfitti lasciano oggetti (non salvati).
            loot: tactica_core::LootRules {
                chance: [0, 40],
                boost: [0, 1],
                champion: None,
            },
        };
        let (battle, _) = Battle::new(&setup);
        Some(Gd::from_init_fn(|base| Self {
            battle: Some(battle),
            local: true,
            base,
        }))
    }

    /// Battaglia di sola consultazione dallo snapshot JSON del server.
    #[func]
    fn from_snapshot(json: GString) -> Option<Gd<Self>> {
        let snap: Snapshot = serde_json::from_str(&json.to_string())
            .map_err(|e| {
                godot_error!("snapshot non valido: {e}");
            })
            .ok()?;
        let battle = Battle::from_snapshot(snap);
        Some(Gd::from_init_fn(|base| Self {
            battle: Some(battle),
            local: false,
            base,
        }))
    }

    /// Squadra dimostrativa in JSON: quattro unità generate dal seme, con classi,
    /// popoli, caratteri, equipaggiamento e talenti sempre diversi.
    #[func]
    fn demo_party_json(team: i64, level: i64, seed: i64) -> GString {
        use tactica_core::class::Class;
        let mut rng = Rng::new((seed as u64).wrapping_mul(31).wrapping_add(team as u64 + 1));
        let mut units: Vec<UnitSetup> = Vec::new();
        while units.len() < 4 {
            let class = Class::ALL[rng.below(Class::ALL.len() as u32) as usize];
            // Una squadra varia: niente doppioni e almeno uno che cura o aiuta.
            let last = units.len() == 3 && !units.iter().any(|u| u.class.is_support());
            if units.iter().any(|u| u.class == class) || (last && !class.is_support()) {
                continue;
            }
            let u = presets::foe(&mut rng, team as u8, class, level as i32, 55);
            if units.iter().all(|o| o.name != u.name) {
                units.push(u);
            }
        }
        gs(serde_json::to_string(&units).expect("json"))
    }

    #[func]
    fn is_local(&self) -> bool {
        self.local
    }

    #[func]
    fn snapshot_json(&self) -> GString {
        match &self.battle {
            Some(b) => gs(serde_json::to_string(&b.snapshot()).expect("json")),
            None => GString::new(),
        }
    }

    /// Applica un'azione (solo battaglie locali): `{"events":[...]}` o `{"error":"..."}`.
    #[func]
    fn apply_json(&mut self, action_json: GString) -> GString {
        let out = match (&mut self.battle, self.local) {
            (Some(b), true) => match serde_json::from_str::<Action>(&action_json.to_string()) {
                Ok(a) => match b.apply(a) {
                    Ok(ev) => json!({ "events": ev }),
                    Err(e) => json!({ "error": e.to_string() }),
                },
                Err(e) => json!({ "error": format!("azione non valida: {e}") }),
            },
            _ => json!({ "error": "battaglia non locale" }),
        };
        gs(out.to_string())
    }

    #[func]
    fn reachable(&self, unit: i64) -> Array<Vector2i> {
        let mut out = Array::new();
        if let Some(b) = &self.battle
            && (0..b.units.len() as i64).contains(&unit)
        {
            for p in b.reachable(unit as usize) {
                out.push(vec2i(p));
            }
        }
        out
    }

    /// Caselle bersagliabili con l'abilità dalla posizione attuale dell'unità.
    #[func]
    fn targets(&self, unit: i64, ability_key: GString) -> Array<Vector2i> {
        let mut out = Array::new();
        let (Some(b), Some(a)) = (&self.battle, ability(&ability_key)) else {
            return out;
        };
        let Some(u) = b.units.get(unit as usize) else {
            return out;
        };
        for p in b.map.positions() {
            if b.check_target(unit as usize, u.pos, a, p).is_ok() {
                out.push(vec2i(p));
            }
        }
        out
    }

    /// Anteprima: effetti su ogni unità coinvolta e statuti violati.
    #[func]
    fn preview_json(&self, unit: i64, ability_key: GString, target: Vector2i) -> GString {
        match ability(&ability_key) {
            Some(a) => self.preview_cast(unit, a.into(), target, false),
            None => gs("{}"),
        }
    }

    /// Consumabile in `slot` della borsa dell'unità (se c'è).
    fn bag_cast(&self, unit: i64, slot: i64) -> Option<tactica_core::consumable::Cast> {
        let b = self.battle.as_ref()?;
        b.item_cast(unit as usize, slot as u8).map(|(_, cast)| cast)
    }

    /// Caselle bersagliabili con il consumabile in `slot` della borsa.
    #[func]
    fn item_targets(&self, unit: i64, slot: i64) -> Array<Vector2i> {
        let mut out = Array::new();
        let (Some(b), Some(cast)) = (&self.battle, self.bag_cast(unit, slot)) else {
            return out;
        };
        let u = &b.units[unit as usize];
        for p in b.map.positions() {
            if b.check_cast(unit as usize, u.pos, cast, p, true).is_ok() {
                out.push(vec2i(p));
            }
        }
        out
    }

    /// Anteprima del consumabile in `slot` della borsa sul bersaglio.
    #[func]
    fn item_preview_json(&self, unit: i64, slot: i64, target: Vector2i) -> GString {
        match self.bag_cast(unit, slot) {
            Some(cast) => self.preview_cast(unit, cast, target, true),
            None => gs("{}"),
        }
    }

    fn preview_cast(
        &self,
        unit: i64,
        cast: tactica_core::consumable::Cast,
        target: Vector2i,
        item: bool,
    ) -> GString {
        let a = cast.ability;
        let Some(b) = &self.battle else {
            return gs("{}");
        };
        let Some(u) = b.units.get(unit as usize) else {
            return gs("{}");
        };
        let t = pos(target);
        let outcomes: Vec<Value> = b
            .outcomes_cast(unit as usize, u.pos, cast, t)
            .into_iter()
            .map(|o| {
                let tu = &b.units[o.target];
                json!({
                    "unit": o.target,
                    "name": tu.name,
                    "hit": o.hit_pct,
                    "amount": o.amount,
                    "heal": o.heal,
                    "lethal": !o.heal && o.amount > 0 && o.amount >= tu.hp,
                    "ally": tu.team == u.team,
                    "status": o.status.map(|e| e.status.name()),
                    "status_chance": o.status.map_or(0, |e| e.chance * o.hit_pct / 100),
                    "cleanse": o.cleanse,
                    "crit": o.crit_pct,
                    "hits": o.hits,
                    "combo": o.combo.map(|c| json!({"name": c.name(), "text": c.describe()})),
                    "pincer": o.pincer,
                })
            })
            .collect();
        let violations: Vec<String> = b
            .violations_cast(u.pos, a, t, item)
            .iter()
            .map(|s| s.name())
            .collect();
        let area: Vec<Value> = b
            .map
            .positions()
            .filter(|p| p.dist(t) <= a.def().aoe)
            .map(|p| json!([p.x, p.y]))
            .collect();
        gs(json!({ "outcomes": outcomes, "violations": violations, "area": area }).to_string())
    }

    /// Abilità dell'unità: chiave, nome, costo, utilizzabile ora.
    #[func]
    fn abilities_json(&self, unit: i64) -> GString {
        let Some(u) = self
            .battle
            .as_ref()
            .and_then(|b| b.units.get(unit as usize))
        else {
            return gs("[]");
        };
        let list: Vec<Value> = u
            .abilities()
            .into_iter()
            .map(|a| {
                let d = a.def();
                json!({
                    "key": d.key,
                    "name": d.name,
                    "mp_cost": d.mp_cost,
                    "usable": u.mp >= d.mp_cost
                        && !(u.has(Status::Silence)
                            && d.kind != tactica_core::ability::Kind::Physical),
                    "range": [d.range_min, d.range_max],
                    "text": a.describe(),
                    "reach": a.reach_text(),
                    "element_key": d.element.map(|e| e.key()),
                    "school": a.school().map(|c| c.name()),
                    "aoe": d.aoe,
                    "element": d.element.map(|e| e.name()),
                    "status": d.effect.map(|e| e.status.name()),
                })
            })
            .collect();
        gs(Value::Array(list).to_string())
    }

    /// Prossima azione suggerita dall'IA per l'unità attiva (JSON) o stringa vuota.
    #[func]
    fn ai_next_json(&self) -> GString {
        match self
            .battle
            .as_ref()
            .and_then(|b| ai::plan_turn(b).into_iter().next())
        {
            Some(a) => action_json(a),
            None => GString::new(),
        }
    }

    /// Descrizioni in italiano di una lista di eventi JSON.
    #[func]
    fn describe_events(&self, events_json: GString) -> Array<GString> {
        let mut out = Array::new();
        let Some(b) = &self.battle else { return out };
        let Ok(events) = serde_json::from_str::<Vec<Event>>(&events_json.to_string()) else {
            return out;
        };
        let name = |id: u32| {
            b.units
                .get(id as usize)
                .map_or("?".to_string(), |u| u.name.clone())
        };
        for e in &events {
            if let Some(line) = describe_event(e, &name) {
                out.push(&gs(line.trim_start()));
            }
        }
        out
    }

    /// Aggiorna la battaglia di consultazione dal testo grezzo di un messaggio
    /// del server che contiene `snapshot` (evita conversioni numeriche di GDScript).
    #[func]
    fn set_snapshot_from_message(&mut self, raw: GString) -> bool {
        let Ok(v) = serde_json::from_str::<Value>(&raw.to_string()) else {
            return false;
        };
        let Some(snap) = v.get("snapshot").cloned() else {
            return false;
        };
        match serde_json::from_value::<Snapshot>(snap) {
            Ok(s) => {
                self.battle = Some(Battle::from_snapshot(s));
                self.local = false;
                true
            }
            Err(e) => {
                godot_error!("snapshot non valido: {e}");
                false
            }
        }
    }

    /// Descrive il campo `events` di un messaggio JSON (server o `apply_json`).
    #[func]
    fn describe_message_events(&self, raw: GString) -> Array<GString> {
        let events = serde_json::from_str::<Value>(&raw.to_string())
            .ok()
            .and_then(|v| v.get("events").cloned())
            .unwrap_or(Value::Array(vec![]));
        self.describe_events(gs(events.to_string()))
    }

    /// Vista delle unità per l'interfaccia (nomi italiani, valori interi).
    #[func]
    fn units_view_json(&self) -> GString {
        let Some(b) = &self.battle else {
            return gs("[]");
        };
        let list: Vec<Value> = b
            .units
            .iter()
            .enumerate()
            .map(|(i, u)| {
                json!({
                    "index": i,
                    "name": u.name,
                    "team": u.team,
                    "class": u.class.key(),
                    "class_name": u.class.name(),
                    "level": u.level,
                    "hp": u.hp,
                    "max_hp": u.stats.max_hp,
                    "mp": u.mp,
                    "max_mp": u.stats.max_mp,
                    "x": u.pos.x,
                    "y": u.pos.y,
                    "facing": format!("{:?}", u.facing),
                    "active": u.is_active(),
                    "condition": format!("{:?}", u.condition),
                    "suspended": u.suspended,
                    "penalties": u.penalties,
                    "statuses": u.statuses.iter().map(|(s, t)| json!({
                        "key": s.key(), "name": s.name(), "turns": t, "negative": s.is_negative(),
                        "text": s.describe(),
                    })).collect::<Vec<_>>(),
                    "elite": u.elite,
                    "temper": u.temper().name(),
                    "temper_text": u.temper().describe(),
                    "reflex": u.reflex.map(|r| r.name()),
                    "reflex_text": u.reflex.map(|r| r.describe()),
                    "reflex_ready": !(u.reflex_spent && u.reflex.is_some_and(|r| r.once())),
                    "second": u.second.map(|c| c.name()),
                    "talents": u.talents.talents(u.class).map(|t| t.name).collect::<Vec<_>>(),
                    "equipment": u.equipment.iter().map(|i| i.key()).collect::<Vec<_>>(),
                    "ct": u.ct,
                    "bag": u.bag.iter().map(|i| i.map(|i| json!({
                        "key": i.key(), "name": i.name(),
                    }))).collect::<Vec<_>>(),
                    "people": u.people.key(),
                    "people_name": u.people.name(),
                    // Movimento e salto effettivi (status, popolo, classe, armatura).
                    "stats": {
                        "atk": u.stats.atk, "def": u.stats.def, "mag": u.stats.mag,
                        "res": u.stats.res, "spd": u.stats.spd, "mov": u.move_points(),
                        "jump": u.jump_points(), "evade": u.stats.evade,
                        "base_mov": u.stats.mov, "base_jump": u.stats.jump,
                    },
                })
            })
            .collect();
        gs(Value::Array(list).to_string())
    }

    #[func]
    fn statute_names(&self) -> Array<GString> {
        let mut out = Array::new();
        if let Some(b) = &self.battle {
            for s in &b.statutes {
                out.push(&gs(s.name()));
            }
        }
        out
    }

    /// Variante dell'abilità che un consumabile lancia ("" se non è un consumabile).
    #[func]
    fn item_cast(&self, key: GString) -> GString {
        let cast = tactica_core::gear::ItemRef::from_key(&key.to_string())
            .and_then(|i| i.consumable())
            .and_then(|c| serde_json::to_value(c.cast().ability).ok());
        match cast {
            Some(Value::String(s)) => gs(s),
            _ => GString::new(),
        }
    }

    /// Presagio della battaglia: `{"key","name","text"}` o `{}`.
    #[func]
    fn omen_json(&self) -> GString {
        match self.battle.as_ref().and_then(|b| b.snapshot().omen) {
            Some(o) => {
                gs(json!({"key": o.key(), "name": o.name(), "text": o.describe()}).to_string())
            }
            None => gs("{}"),
        }
    }

    /// Battuta di un'unità in un momento (`start`, `kill`, `hurt`, `ally_down`,
    /// `big`, `win`, `return`), secondo il suo carattere.
    #[func]
    fn bark(&self, unit: i64, moment: GString, pick: i64) -> GString {
        use tactica_core::persona::{Moment, bark};
        let (Some(b), Some(m)) = (&self.battle, Moment::from_key(&moment.to_string())) else {
            return GString::new();
        };
        b.units
            .get(unit as usize)
            .map_or(GString::new(), |u| gs(bark(u.temper(), m, pick as u32)))
    }

    /// Ordine dei prossimi turni (indici delle unità), stimato dall'iniziativa.
    #[func]
    fn turn_order(&self, n: i64) -> PackedInt32Array {
        let mut out = PackedInt32Array::new();
        let Some(b) = &self.battle else { return out };
        let mut ct: Vec<(usize, i32, i32)> = b
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.is_active() && u.suspended == 0)
            .map(|(i, u)| (i, u.ct, u.effective_speed().max(1)))
            .collect();
        if let Some(a) = b.active_index() {
            out.push(a as i32);
            if let Some(c) = ct.iter_mut().find(|c| c.0 == a) {
                c.1 -= 100;
            }
        }
        while !ct.is_empty() && out.len() < n.max(0) as usize {
            // Passi che mancano al primo che arriva a 100.
            let wait = ct
                .iter()
                .map(|(_, c, s)| ((100 - c).max(0) + s - 1) / s)
                .min()
                .unwrap_or(0);
            for c in &mut ct {
                c.1 += c.2 * wait;
            }
            let best = (0..ct.len()).max_by_key(|&i| (ct[i].1, std::cmp::Reverse(ct[i].0)));
            let Some(best) = best else { break };
            out.push(ct[best].0 as i32);
            ct[best].1 -= 100;
        }
        out
    }

    /// Casella: terreno, altezza, effetti del terreno e unità presente.
    #[func]
    fn tile_info_json(&self, target: Vector2i) -> GString {
        let Some(b) = &self.battle else {
            return gs("{}");
        };
        let p = pos(target);
        let Some(t) = b.map.tile(p) else {
            return gs("{}");
        };
        let unit = b.unit_at(p).map(|i| b.units[i].name.clone());
        let loot: Vec<String> = b.loot_at(p).map(|d| d.item.key()).collect();
        gs(json!({
            "terrain": t.terrain.name(),
            "height": t.height,
            "effects": t.terrain.effects(),
            "unit": unit,
            "loot": loot,
            "field": b.field_at(p).map(|f| json!({"name": f.name(), "text": f.describe()})),
        })
        .to_string())
    }

    /// Nome del bioma della mappa.
    #[func]
    fn biome_name(&self) -> GString {
        self.battle
            .as_ref()
            .map_or(GString::new(), |b| gs(b.map.biome.name()))
    }

    /// Terreno della mappa dipinto in pixel art dalla rotazione `q` (0-3):
    /// immagini e triangoli pronti per la scena. Vedi `paint.rs`.
    #[func]
    fn paint_terrain(&self, q: i64, level: f64) -> VarDictionary {
        let mut d = VarDictionary::new();
        let Some(b) = &self.battle else { return d };
        let map = &b.map;
        let cells: Vec<paint::Cell> = (0..map.height)
            .flat_map(|y| (0..map.width).map(move |x| Pos::new(x, y)))
            .filter_map(|p| map.tile(p))
            .map(|t| paint::Cell {
                height: t.height,
                terrain: t.terrain,
            })
            .collect();
        let salt = cells.iter().fold(17u32, |a, c| {
            a.wrapping_mul(31)
                .wrapping_add(c.height as u32 * 7 + c.terrain as u32)
        });
        let p = paint::paint(
            map.width,
            map.height,
            &cells,
            map.biome,
            q as i32,
            salt % 100_000,
            level as f32,
        );
        let image = |(w, h): (i32, i32), px: &[u8]| {
            Image::create_from_data(w, h, false, Format::RGBA8, &PackedByteArray::from(px))
        };
        let v3 = |v: &[[f32; 3]]| {
            v.iter()
                .map(|a| Vector3::new(a[0], a[1], a[2]))
                .collect::<PackedVector3Array>()
        };
        let v2 = |v: &[[f32; 2]]| {
            v.iter()
                .map(|a| Vector2::new(a[0], a[1]))
                .collect::<PackedVector2Array>()
        };
        if let Some(i) = image(p.size, &p.pixels) {
            d.set("image", &i);
        }
        if let Some(i) = image(p.anim_size, &p.anim_pixels) {
            d.set("anim_image", &i);
        }
        d.set("verts", &v3(&p.verts));
        d.set("uvs", &v2(&p.uvs));
        d.set("anim_verts", &v3(&p.anim_verts));
        d.set("anim_uvs", &v2(&p.anim_uvs));
        d.set("frames", paint::FRAMES);
        d.set("biome", format!("{:?}", map.biome).to_lowercase().as_str());
        d
    }

    /// Efficacia percentuale delle cure (cala nelle battaglie lunghe).
    #[func]
    fn healing_pct(&self) -> i64 {
        self.battle
            .as_ref()
            .map_or(100, |b| i64::from(b.healing_pct()))
    }

    /// Versione di compatibilità con il server (regole.protocollo).
    #[func]
    fn compat_version() -> GString {
        gs(tactica_core::compat_version())
    }

    /// Popoli giocabili: `[{"key","name","traits"}]`.
    #[func]
    fn peoples_json() -> GString {
        use tactica_core::people::People;
        let v: Vec<Value> = People::ALL
            .iter()
            .map(|p| json!({"key": p.key(), "name": p.name(), "traits": p.traits()}))
            .collect();
        gs(Value::Array(v).to_string())
    }

    /// Scheda di un oggetto qualsiasi (del catalogo o generato) dalla sua chiave,
    /// nello stesso formato di `GET /api/items`; `{}` se la chiave non è valida.
    #[func]
    fn item_info_json(key: GString) -> GString {
        use tactica_core::class::Class;
        use tactica_core::gear::ItemRef;
        let Some(i) = ItemRef::from_key(&key.to_string()) else {
            return gs("{}");
        };
        let gear = i.gear();
        let classes: Vec<&str> = if i.classes().is_empty() {
            Class::ALL.iter().map(|c| c.key()).collect()
        } else {
            i.classes().iter().map(|c| c.key()).collect()
        };
        gs(json!({
            "key": i.key(),
            "name": i.name(),
            "slot": i.slot().name(),
            "slot_key": i.slot().key(),
            "classes": classes,
            "bonus": serde_json::to_value(i.bonus()).unwrap_or_default(),
            "teaches": i.teaches().map(AbilityId::key),
            "price": i.price(),
            "in_shop": matches!(i, ItemRef::Fixed(f) if f.def().in_shop),
            "rarity": i.rarity().key(),
            "rarity_name": i.rarity().name(),
            "kind": i.kind_name(),
            "tier": i.tier(),
            "effects": i.details(),
            "set": i.set().map(|s| s.code),
            "plus": gear.map_or(0, |g| g.plus),
            "sockets": gear.map_or(0, |g| g.sockets),
            "gems": gear.map_or(Vec::new(), |g| {
                g.gems().iter().map(|x| ItemRef::Gem(*x).icon()).collect::<Vec<_>>()
            }),
            "cursed": gear.is_some_and(|g| g.flaw().is_some()),
            "icon": i.icon(),
            "lore": i.lore(),
        })
        .to_string())
    }

    /// Regia di un'abilità (nome della variante, es. "Flame") per la scena:
    /// suono, slancio e tempi. Gli effetti li disegna `TacticaFx.cast`.
    #[func]
    fn ability_fx(variant: GString) -> GString {
        let Ok(a) = serde_json::from_value::<AbilityId>(Value::String(variant.to_string())) else {
            return gs("{}");
        };
        let d = a.def();
        let s = spells::show(a);
        gs(json!({
            "key": d.key,
            "name": d.name,
            "aoe": d.aoe,
            "hits": d.hits.max(1),
            "sound": s.sound,
            "launch": match s.missile {
                fx::Missile::Arrow | fx::Missile::Lance => "arrow",
                fx::Missile::Flask | fx::Missile::Boulder => "throw",
                _ => "",
            },
            "power": d.power,
            "lunge": s.lunge,
            "leap": s.leap,
            "magic": s.circle.is_some(),
            "tier": s.tier,
        })
        .to_string())
    }

    /// Nome e spiegazione di un termine delle regole dal nome della variante:
    /// `kind` è `status`, `reflex`, `combo` o `field`.
    #[func]
    fn term(kind: GString, variant: GString) -> GString {
        use tactica_core::combo::Combo;
        use tactica_core::field::FieldKind;
        use tactica_core::job::Reflex;
        let v = Value::String(variant.to_string());
        let out = match kind.to_string().as_str() {
            "status" => serde_json::from_value::<Status>(v).ok().map(|s| {
                json!({"key": s.key(), "name": s.name(), "text": s.describe(), "negative": s.is_negative()})
            }),
            "reflex" => serde_json::from_value::<Reflex>(v)
                .ok()
                .map(|r| json!({"key": r.key(), "name": r.name(), "text": r.describe()})),
            "combo" => serde_json::from_value::<Combo>(v)
                .ok()
                .map(|c| json!({"key": c.key(), "name": c.name(), "text": c.describe()})),
            "field" => serde_json::from_value::<FieldKind>(v)
                .ok()
                .map(|f| json!({"key": f.key(), "name": f.name(), "text": f.describe()})),
            _ => None,
        };
        gs(out
            .unwrap_or_else(|| json!({"key": "", "name": variant.to_string(), "text": ""}))
            .to_string())
    }

    #[func]
    fn state_hash(&self) -> i64 {
        self.battle.as_ref().map_or(0, |b| b.state_hash() as i64)
    }

    #[func]
    fn make_move(x: i64, y: i64) -> GString {
        action_json(Action::Move(Pos::new(x as i32, y as i32)))
    }

    #[func]
    fn make_act(ability_key: GString, x: i64, y: i64) -> GString {
        match ability(&ability_key) {
            Some(a) => action_json(Action::Act {
                ability: a,
                target: Pos::new(x as i32, y as i32),
            }),
            None => GString::new(),
        }
    }

    /// Azione: usa il consumabile in `slot` della borsa sulla casella (x, y).
    #[func]
    fn make_use_item(slot: i64, x: i64, y: i64) -> GString {
        action_json(Action::UseItem {
            slot: slot as u8,
            target: Pos::new(x as i32, y as i32),
        })
    }

    /// `dir`: "N", "E", "S" o "W".
    #[func]
    fn make_end_turn(dir: GString) -> GString {
        let d = match dir.to_string().as_str() {
            "N" => Dir::N,
            "S" => Dir::S,
            "W" => Dir::W,
            _ => Dir::E,
        };
        action_json(Action::EndTurn(d))
    }

    #[func]
    fn make_concede(team: i64) -> GString {
        action_json(Action::Concede(team as u8))
    }
}
