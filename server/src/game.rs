//! Esecuzione di una partita: un task per partita possiede la `Battle`,
//! riceve le intenzioni dei giocatori, le valida, fa giocare l'IA quando
//! serve e alla fine salva replay, statistiche, esperienza ed ELO.
//!
//! Ogni unità appartiene a un "giocatore" (umano o IA). Una squadra può avere
//! più giocatori umani (missioni cooperative): il server accetta un'azione solo
//! da chi controlla l'unità di turno.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tactica_core::omen::Omen;
use tactica_core::rng::Rng;
use tactica_core::{
    Action, Battle, BattleSetup, Dir, Event, LootRules, Objective, UnitSetup, ai, presets,
};
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep, timeout_at};

use crate::AppState;
use crate::db::now;
use crate::lobby::{ConnTx, Entrant, ToConn};
use crate::nemesis::{self, Presence};
use crate::protocol::{Mode, ServerMsg};
use crate::stats;
use crate::wars::{self, WarInfo};

/// Partite in corso: account -> canale di input e posto.
pub type LiveSeats = Arc<Mutex<HashMap<i64, (mpsc::Sender<MatchInput>, usize)>>>;

pub struct MatchInput {
    pub seat: usize,
    /// Connessione da cui arriva: dopo un rientro, i messaggi rimasti indietro
    /// dalla connessione vecchia non contano più.
    pub conn_id: u64,
    pub kind: InputKind,
}

pub enum InputKind {
    Action(Action),
    /// Il giocatore abbandona: resa in PvE/PvP, passaggio all'IA in cooperativa.
    Leave,
    Disconnected,
    /// Lo stesso giocatore si è ricollegato: riprende il suo posto.
    Rejoined(ConnTx),
}

/// Presenza di un giocatore in partita.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Link {
    Here,
    /// Connessione persa: il posto lo aspetta (vedi `resume_secs`).
    Away(Instant),
    /// Posto dell'IA, o giocatore che ha abbandonato.
    Gone,
}

pub enum Seat {
    Human(Entrant),
    Ai,
}

/// Chi controlla un gruppo di unità.
pub struct Player {
    pub entrant: Option<Entrant>,
    pub team: u8,
    pub units: Vec<usize>,
    pub link: Link,
}

impl Player {
    pub fn human(&self) -> Option<&Entrant> {
        self.entrant.as_ref()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MissionInfo {
    pub name: String,
    pub difficulty: u8,
    pub difficulty_name: String,
    pub hunt: bool,
    /// Tappa della campagna (chiave), se è una battaglia di campagna.
    #[serde(default)]
    pub node: Option<String>,
    /// Prima battaglia guidata.
    #[serde(default)]
    pub tutorial: bool,
}

pub const STATUTES_PER_BATTLE: usize = 2;
/// Posti totali della squadra alleata in una missione.
pub const COOP_SLOTS: usize = 6;

/// Probabilità (%) che un'unità sconfitta lasci un oggetto, per modalità.
/// È l'unico modo di trovare bottino: bisogna raggiungere la casella dello sconfitto.
pub const LOOT_PVE: i32 = 45;
pub const LOOT_PVP: i32 = 35;
pub const LOOT_COOP: i32 = 55;
pub const LOOT_CAMPAIGN: i32 = 50;
pub const LOOT_WAR: i32 = 40;
pub fn random_seed() -> u64 {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("sorgente casuale del sistema");
    u64::from_le_bytes(b)
}

/// Condizioni della battaglia, dal seed.
fn omen_for(seed: u64) -> Option<Omen> {
    Omen::roll(&mut Rng::new(seed ^ 0x6f6d_656e))
}

/// Banda dell'IA all'altezza della squadra di un giocatore: stesso numero e
/// stessi livelli, personaggi, classi ed equipaggiamento generati.
fn rivals(rng: &mut Rng, team: u8, units: &[crate::db::RosterUnit]) -> Vec<UnitSetup> {
    use tactica_core::class::Class;
    let worn: Vec<i32> = units
        .iter()
        .flat_map(|u| u.items())
        .map(|i| i.rarity() as i32)
        .collect();
    let avg = units.iter().map(|u| u.level).sum::<i64>() / units.len().max(1) as i64;
    // Rarità media dell'equipaggiamento (0-5) → spinta 0-20.
    let power = 4 * worn.iter().sum::<i32>() / (units.len().max(1) as i32 * 3);
    // All'inizio si incontrano solo le classi semplici.
    let pool: &[Class] = if avg >= 4 {
        &Class::ALL
    } else {
        &Class::ALL[..4]
    };
    units
        .iter()
        .map(|u| {
            let c = pool[rng.below(pool.len() as u32) as usize];
            presets::foe(rng, team, c, u.level as i32, power.min(16))
        })
        .collect()
}

/// PvE (umano contro una banda dell'IA) o PvP (due umani).
pub fn start_match(state: AppState, mode: Mode, seats: [Seat; 2]) {
    let seed = random_seed();
    let mut units = Vec::new();
    let mut roster_ids = Vec::new();
    let mut players = Vec::new();
    for team in 0..2u8 {
        let start = units.len();
        match &seats[team as usize] {
            Seat::Human(e) => {
                for r in &e.units {
                    units.push(r.to_setup(team));
                    roster_ids.push(Some(r.id));
                }
            }
            Seat::Ai => {
                let Seat::Human(other) = &seats[1 - team as usize] else {
                    panic!("almeno un umano");
                };
                for u in rivals(&mut Rng::new(seed ^ 0x7269_7661), team, &other.units) {
                    units.push(u);
                    roster_ids.push(None);
                }
            }
        }
        let entrant = match &seats[team as usize] {
            Seat::Human(e) => Some(e.clone()),
            Seat::Ai => None,
        };
        players.push(Player {
            link: if entrant.is_some() {
                Link::Here
            } else {
                Link::Gone
            },
            entrant,
            team,
            units: (start..units.len()).collect(),
        });
    }
    // PvE: lasciano oggetti i nemici dell'IA; PvP: entrambe le squadre.
    let loot = if mode == Mode::Pvp {
        LootRules {
            chance: [LOOT_PVP, LOOT_PVP],
            boost: [1, 1],
            champion: None,
        }
    } else {
        LootRules {
            chance: [0, LOOT_PVE],
            boost: [0, 0],
            champion: None,
        }
    };
    let setup = BattleSetup {
        seed,
        map: None,
        units,
        statutes: STATUTES_PER_BATTLE,
        objective: Objective::Rout,
        loot,
        omen: omen_for(seed),
    };
    launch(state, mode, setup, players, roster_ids, None, None);
}

/// Missione cooperativa: i membri della stanza (stesso clan) contro l'IA.
pub fn start_mission(state: AppState, members: Vec<Entrant>, difficulty: u8) {
    let seed = random_seed();
    let quota = (COOP_SLOTS / members.len().max(1)).max(1);
    let mut allies: Vec<UnitSetup> = Vec::new();
    let mut roster_ids = Vec::new();
    let mut players = Vec::new();
    for e in members {
        let start = allies.len();
        let mut e = e;
        e.units.truncate(quota);
        for r in &e.units {
            allies.push(r.to_setup(0));
            roster_ids.push(Some(r.id));
        }
        players.push(Player {
            team: 0,
            units: (start..allies.len()).collect(),
            link: Link::Here,
            entrant: Some(e),
        });
    }
    let mission = presets::mission(seed, &allies, difficulty);
    let enemy_start = allies.len();
    let objective = match mission.champion {
        Some(c) => Objective::Champion((enemy_start + c) as u32),
        None => Objective::Rout,
    };
    let mut units = allies;
    units.extend(mission.enemies.iter().cloned());
    roster_ids.extend(std::iter::repeat_n(None, mission.enemies.len()));
    players.push(Player {
        entrant: None,
        team: 1,
        units: (enemy_start..units.len()).collect(),
        link: Link::Gone,
    });
    let info = MissionInfo {
        name: mission.name.clone(),
        difficulty: mission.difficulty,
        difficulty_name: presets::difficulty_name(mission.difficulty).to_string(),
        hunt: mission.champion.is_some(),
        node: None,
        tutorial: false,
    };
    let loot = LootRules {
        chance: [0, LOOT_COOP],
        boost: [0, 2 * (difficulty as i32 - 1)],
        champion: mission.champion.map(|c| (enemy_start + c) as u32),
    };
    let setup = BattleSetup {
        seed,
        map: None,
        units,
        statutes: mission.statutes,
        objective,
        loot,
        omen: mission.omen,
    };
    launch(
        state,
        Mode::Coop,
        setup,
        players,
        roster_ids,
        Some(info),
        None,
    );
}

/// Tappa della campagna: la squadra del giocatore contro nemici generati dal
/// seed, nel bioma della regione e con livelli crescenti lungo la storia.
pub fn start_campaign(state: AppState, entrant: Entrant, key: &str) {
    use tactica_core::MapParams;
    let Some((r, i)) = crate::campaign::find(key) else {
        return;
    };
    let region = &crate::campaign::REGIONS[r];
    let def = &region.nodes[i];
    let seed = random_seed();
    let mut allies: Vec<UnitSetup> = Vec::new();
    let mut roster_ids = Vec::new();
    for u in &entrant.units {
        allies.push(u.to_setup(0));
        roster_ids.push(Some(u.id));
    }
    let avg = allies.iter().map(|u| u.level).sum::<i32>() / allies.len().max(1) as i32;
    let mission = presets::mission(seed, &allies, def.difficulty);
    let mut enemies = mission.enemies.clone();
    if def.tutorial {
        enemies.truncate(2);
    }
    // I livelli relativi della missione (orde, duellanti) restano; la storia
    // decide quello di riferimento.
    let max = tactica_core::class::MAX_LEVEL;
    let shift = avg + def.level_bonus - mission.level;
    for e in &mut enemies {
        e.elite = false;
        e.level = (e.level + shift).clamp(1, max);
    }
    if def.champion {
        let mut rng = Rng::new(seed ^ 0x626f_7373);
        let class = enemies[0].class;
        enemies[0] = presets::elite(&mut rng, 1, class, (avg + def.level_bonus + 1).min(max));
        enemies[0].name = def.name.to_string();
    }
    let enemy_start = allies.len();
    let objective = if def.champion {
        Objective::Champion(enemy_start as u32)
    } else {
        Objective::Rout
    };
    let mut units = allies;
    units.extend(enemies.iter().cloned());
    roster_ids.extend(std::iter::repeat_n(None, enemies.len()));
    let players = vec![
        Player {
            team: 0,
            units: (0..enemy_start).collect(),
            link: Link::Here,
            entrant: Some(entrant),
        },
        Player {
            team: 1,
            units: (enemy_start..units.len()).collect(),
            link: Link::Gone,
            entrant: None,
        },
    ];
    let mut params = MapParams::random(&mut Rng::new(seed ^ 0x006d_6170));
    params.biome = region.biome;
    let info = MissionInfo {
        name: def.name.to_string(),
        difficulty: def.difficulty,
        difficulty_name: presets::difficulty_name(def.difficulty).to_string(),
        hunt: def.champion,
        node: Some(def.key.to_string()),
        tutorial: def.tutorial,
    };
    let loot = LootRules {
        chance: [0, if def.tutorial { 100 } else { LOOT_CAMPAIGN }],
        boost: [0, r as i32 + def.difficulty as i32 - 1],
        champion: def.champion.then_some(enemy_start as u32),
    };
    let setup = BattleSetup {
        seed,
        map: Some(params),
        units,
        statutes: if def.tutorial { 1 } else { mission.statutes },
        objective,
        loot,
        omen: mission.omen.filter(|_| !def.tutorial),
    };
    launch(
        state,
        Mode::Campaign,
        setup,
        players,
        roster_ids,
        Some(info),
        None,
    );
}

/// Guerra fra clan: squadra 0 = sfidante, squadra 1 = sfidato; 6 posti per lato.
pub fn start_war(state: AppState, info: WarInfo, sides: [Vec<Entrant>; 2]) {
    let mut units: Vec<UnitSetup> = Vec::new();
    let mut roster_ids = Vec::new();
    let mut players = Vec::new();
    for (team, side) in sides.into_iter().enumerate() {
        let quota = (COOP_SLOTS / side.len().max(1)).max(1);
        for mut e in side {
            e.units.truncate(quota);
            let start = units.len();
            for r in &e.units {
                units.push(r.to_setup(team as u8));
                roster_ids.push(Some(r.id));
            }
            players.push(Player {
                team: team as u8,
                units: (start..units.len()).collect(),
                link: Link::Here,
                entrant: Some(e),
            });
        }
    }
    let seed = random_seed();
    let setup = BattleSetup {
        seed,
        map: None,
        units,
        statutes: STATUTES_PER_BATTLE,
        objective: Objective::Rout,
        loot: LootRules {
            chance: [LOOT_WAR, LOOT_WAR],
            boost: [2, 2],
            champion: None,
        },
        omen: omen_for(seed),
    };
    let db = state.db.clone();
    let war_id = info.id;
    tokio::spawn(async move {
        if let Err(e) = wars::set_status(&db, war_id, "live").await {
            tracing::error!("stato guerra: {e}");
        }
    });
    tracing::info!(war = war_id, "guerra iniziata");
    launch(
        state,
        Mode::War,
        setup,
        players,
        roster_ids,
        None,
        Some(info),
    );
}

fn launch(
    state: AppState,
    mode: Mode,
    setup: BattleSetup,
    players: Vec<Player>,
    roster_ids: Vec<Option<i64>>,
    mission: Option<MissionInfo>,
    war: Option<WarInfo>,
) {
    let (tx, rx) = mpsc::channel(64);
    {
        let mut busy = state.busy.lock().unwrap();
        let mut live = state.live.lock().unwrap();
        for (seat, p) in players.iter().enumerate() {
            if let Some(e) = p.human() {
                busy.insert(e.account_id);
                live.insert(e.account_id, (tx.clone(), seat));
                let _ = e.conn.send(ToConn::Joined {
                    input: tx.clone(),
                    seat,
                    team: p.team,
                });
            }
        }
    }
    drop(tx);
    tokio::spawn(run(
        state, mode, players, setup, roster_ids, mission, war, rx,
    ));
}

fn broadcast(players: &[Player], msg: &ServerMsg) {
    for e in players.iter().filter_map(Player::human) {
        e.send(msg.clone());
    }
}

fn update(players: &[Player], b: &Battle, events: Vec<Event>) {
    if !events.is_empty() {
        broadcast(
            players,
            &ServerMsg::Update {
                events,
                snapshot: b.snapshot(),
            },
        );
    }
}

/// L'IA completa il turno corrente. Un piano può fermarsi dopo il colpo per
/// guardare com'è andata: si chiede il resto finché il turno non passa.
fn ai_turn(b: &mut Battle, actions: &mut Vec<Action>) -> Vec<Event> {
    let turn = b.turn();
    let mut events = Vec::new();
    for _ in 0..4 {
        for a in ai::plan_turn(b) {
            if b.is_over() || b.turn() != turn {
                return events;
            }
            events.extend(b.apply(a).expect("azione IA non valida"));
            actions.push(a);
        }
    }
    if !b.is_over() && b.turn() == turn {
        let a = Action::EndTurn(Dir::S);
        events.extend(b.apply(a).expect("fine turno"));
        actions.push(a);
    }
    events
}

/// Nelle battaglie contro l'IA una nemesi può prendere il posto dell'ultimo
/// nemico (mai del campione da abbattere, mai nel tutorial).
async fn invite_nemesis(
    state: &AppState,
    mode: Mode,
    players: &[Player],
    setup: &mut BattleSetup,
    mission: Option<&MissionInfo>,
    dice: &mut Rng,
) -> Option<Presence> {
    let against_ai = matches!(mode, Mode::Pve | Mode::Coop | Mode::Campaign);
    if !against_ai || mission.is_some_and(|m| m.tutorial) {
        return None;
    }
    let slot = setup.units.iter().rposition(|u| u.team == 1)?;
    if setup.objective == Objective::Champion(slot as u32) {
        return None;
    }
    let accounts: Vec<i64> = players
        .iter()
        .filter_map(Player::human)
        .map(|e| e.account_id)
        .collect();
    match nemesis::join(&state.db, &accounts, &mut setup.units, slot, dice).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("nemesi: {e}");
            None
        }
    }
}

fn owner_of(players: &[Player], unit: usize) -> usize {
    players
        .iter()
        .position(|p| p.units.contains(&unit))
        .unwrap_or(0)
}

#[allow(clippy::too_many_arguments)]
async fn run(
    state: AppState,
    mode: Mode,
    mut players: Vec<Player>,
    mut setup: BattleSetup,
    roster_ids: Vec<Option<i64>>,
    mission: Option<MissionInfo>,
    war: Option<WarInfo>,
    mut rx: mpsc::Receiver<MatchInput>,
) {
    let started = now();
    let mut dice = Rng::new(random_seed());
    let nemesis = invite_nemesis(
        &state,
        mode,
        &players,
        &mut setup,
        mission.as_ref(),
        &mut dice,
    )
    .await;
    let (mut battle, first) = Battle::new(&setup);
    let mut actions: Vec<Action> = Vec::new();
    let turn_time = Duration::from_secs(state.config.turn_secs);
    let ai_delay = Duration::from_millis(state.config.ai_delay_ms);

    let table = Table {
        mode,
        mission,
        war,
        nemesis,
        live: state.live.clone(),
    };
    for seat in 0..players.len() {
        table.welcome(&players, seat, &battle);
    }
    update(&players, &battle, first);

    while !battle.is_over() {
        let active = battle.active_index().unwrap_or(0);
        let seat = owner_of(&players, active);
        // Il gioco è a turni: chi gioca da solo ha tutto il tempo che vuole.
        // Il limite serve solo quando altri umani aspettano la mossa.
        let humans = players.iter().filter(|p| p.human().is_some()).count();
        let (limit, patience) = if humans > 1 {
            (turn_time, turn_time)
        } else {
            (
                Duration::from_secs(7 * 86_400),
                Duration::from_secs(state.config.resume_secs),
            )
        };
        let ai_plays = match players[seat].link {
            Link::Here => false,
            Link::Away(since) => since.elapsed() >= patience,
            Link::Gone => true,
        };
        if ai_plays {
            if !ai_delay.is_zero() {
                sleep(ai_delay).await;
            }
            // Rientri, rese e disconnessioni arrivati nel frattempo vanno letti comunque.
            while let Ok(input) = rx.try_recv() {
                handle_input(&table, &mut battle, &mut actions, &mut players, None, input);
            }
            if battle.is_over() {
                break;
            }
            if players[seat].link == Link::Here {
                continue; // È appena rientrato: il turno è suo.
            }
            let ev = ai_turn(&mut battle, &mut actions);
            update(&players, &battle, ev);
            continue;
        }

        let turn = battle.turn();
        let turn_end = Instant::now() + limit;
        loop {
            // Chi è assente ha pazienza limitata, ma mai più del suo turno.
            let deadline = match players[seat].link {
                Link::Away(since) => turn_end.min(since + patience),
                _ => turn_end,
            };
            match timeout_at(deadline, rx.recv()).await {
                Err(_) | Ok(None) => {
                    // Tempo scaduto: l'IA conclude il turno al posto del giocatore.
                    let ev = ai_turn(&mut battle, &mut actions);
                    update(&players, &battle, ev);
                    break;
                }
                Ok(Some(input)) => {
                    handle_input(
                        &table,
                        &mut battle,
                        &mut actions,
                        &mut players,
                        Some(seat),
                        input,
                    );
                }
            }
            if battle.is_over() || battle.turn() != turn || players[seat].link == Link::Gone {
                break;
            }
        }
    }

    let accounts: Vec<i64> = players
        .iter()
        .filter_map(Player::human)
        .map(|e| e.account_id)
        .collect();
    let saved = stats::save_match(
        &state.db,
        mode,
        &setup,
        &actions,
        &battle,
        &players,
        &roster_ids,
        started,
        state.config.season_days,
        table.mission.as_ref(),
        table.war.as_ref(),
        table.nemesis.as_ref(),
        {
            let st = state.settings.read().unwrap();
            stats::Rewards {
                coins_pct: st.coins_pct,
                xp_pct: st.xp_pct,
            }
        },
    )
    .await;
    // Da qui non si rientra più; chi ci ha provato durante il salvataggio riceve l'esito.
    {
        let mut live = state.live.lock().unwrap();
        for a in &accounts {
            live.remove(a);
        }
    }
    rx.close();
    while let Ok(input) = rx.try_recv() {
        if let InputKind::Rejoined(_) = input.kind {
            handle_input(&table, &mut battle, &mut actions, &mut players, None, input);
        }
    }
    match saved {
        Ok(saved) => {
            for (i, p) in players.iter().enumerate() {
                if let (Some(e), Some(o)) = (p.human(), &saved.players[i]) {
                    e.send(ServerMsg::Ended {
                        match_id: saved.match_id,
                        winner: battle.winner().flatten(),
                        result: o.result.to_string(),
                        elo_before: o.elo_before,
                        elo_after: o.elo_after,
                        coins: o.coins,
                        season_before: o.season_before,
                        season_after: o.season_after,
                        clan_points: o.clan_points,
                        loot: o
                            .loot
                            .iter()
                            .map(|&i| {
                                serde_json::to_value(crate::armory::item_info(i))
                                    .unwrap_or_default()
                            })
                            .collect(),
                        rewards: o.rewards.clone(),
                        materials: o
                            .materials
                            .iter()
                            .map(|(m, n)| crate::protocol::Pile {
                                key: m.key().to_string(),
                                name: m.name().to_string(),
                                qty: *n as i64,
                            })
                            .collect(),
                        news: o.news.clone(),
                    });
                }
            }
            tracing::info!(
                match_id = saved.match_id,
                mode = mode.key(),
                turns = battle.turn(),
                "partita conclusa"
            );
        }
        Err(e) => {
            tracing::error!("salvataggio partita fallito: {e}");
            broadcast(
                &players,
                &ServerMsg::Error {
                    message: "salvataggio della partita fallito".into(),
                },
            );
        }
    }
    let mut busy = state.busy.lock().unwrap();
    for a in accounts {
        busy.remove(&a);
    }
}

/// Quel che della partita non cambia, e serve per (ri)presentarla a un giocatore.
struct Table {
    mode: Mode,
    mission: Option<MissionInfo>,
    war: Option<WarInfo>,
    nemesis: Option<Presence>,
    live: LiveSeats,
}

impl Table {
    /// Manda a un giocatore la presentazione della partita con lo stato attuale.
    fn welcome(&self, players: &[Player], seat: usize, battle: &Battle) {
        let p = &players[seat];
        let Some(e) = p.human() else { return };
        let names = |same: bool| -> Vec<String> {
            players
                .iter()
                .filter(|o| (o.team == p.team) == same)
                .filter_map(|o| o.human().map(|h| h.username.clone()))
                .filter(|n| n != &e.username)
                .collect()
        };
        let opponents = names(false);
        e.send(ServerMsg::Matched {
            mode: self.mode,
            team: p.team,
            opponent: if opponents.is_empty() {
                "IA".to_string()
            } else {
                opponents.join(", ")
            },
            allies: names(true),
            mine: p.units.clone(),
            mission: self.mission.clone(),
            war: self.war.clone(),
            nemesis: self.nemesis.clone(),
            snapshot: battle.snapshot(),
        });
    }
}

/// Gestisce un input. `on_turn`: il giocatore che controlla l'unità di turno
/// (se si sta aspettando un umano).
fn handle_input(
    table: &Table,
    battle: &mut Battle,
    actions: &mut Vec<Action>,
    players: &mut [Player],
    on_turn: Option<usize>,
    input: MatchInput,
) {
    let seat = input.seat;
    let Some(team) = players.get(seat).map(|p| p.team) else {
        return;
    };
    // Riprende il posto: la connessione nuova sostituisce la vecchia.
    if let InputKind::Rejoined(tx) = input.kind {
        let p = &mut players[seat];
        let gone = p.link == Link::Gone;
        let Some(e) = p.entrant.as_mut() else { return };
        if gone {
            // Aveva abbandonato: non c'è più nulla da riprendere.
            let _ = tx.send(ToConn::Msg(ServerMsg::Welcome {
                username: e.username.clone(),
                in_match: false,
            }));
            return;
        }
        if p.link == Link::Here {
            e.send(ServerMsg::Replaced);
        }
        e.conn = tx;
        e.conn_id = input.conn_id;
        p.link = Link::Here;
        if let Some((input, seat)) = table.live.lock().unwrap().get(&e.account_id) {
            let _ = e.conn.send(ToConn::Joined {
                input: input.clone(),
                seat: *seat,
                team,
            });
        }
        table.welcome(players, seat, battle);
        return;
    }
    if players[seat]
        .human()
        .is_none_or(|e| e.conn_id != input.conn_id)
    {
        return;
    }
    let error = |players: &[Player], m: &str| {
        if let Some(e) = players[seat].human() {
            e.send(ServerMsg::Error {
                message: m.to_string(),
            });
        }
    };
    match input.kind {
        InputKind::Rejoined(_) => {}
        InputKind::Disconnected => players[seat].link = Link::Away(Instant::now()),
        InputKind::Leave => {
            players[seat].link = Link::Gone;
            if let Some(e) = players[seat].human() {
                table.live.lock().unwrap().remove(&e.account_id);
            }
            let humans_left = players
                .iter()
                .any(|p| p.team == team && p.link != Link::Gone);
            // In cooperativa e in guerra le unità passano all'IA; la squadra si
            // arrende solo quando non resta nessun umano. Altrove abbandonare è una resa.
            if !matches!(table.mode, Mode::Coop | Mode::War) || !humans_left {
                let a = Action::Concede(team);
                if let Ok(ev) = battle.apply(a) {
                    actions.push(a);
                    update(players, battle, ev);
                }
            }
        }
        InputKind::Action(Action::Concede(_)) => {
            // La resa passa sempre da `Leave`, così vale la regola della cooperativa.
            error(players, "per arrenderti abbandona la partita");
        }
        InputKind::Action(a) => {
            if on_turn != Some(seat) {
                error(players, "non è il turno di una tua unità");
                return;
            }
            match battle.apply(a) {
                Ok(ev) => {
                    actions.push(a);
                    update(players, battle, ev);
                }
                Err(e) => error(players, &e.to_string()),
            }
        }
    }
}
