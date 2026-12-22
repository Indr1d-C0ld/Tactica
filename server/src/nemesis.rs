//! Nemesi: avversari dell'IA che si ricordano del giocatore.
//!
//! Chi abbatte le tue unità in una battaglia persa può diventare una nemesi:
//! conserva nome, carattere e storia, sale di livello ogni volta che vince e
//! torna, meglio armata, nelle battaglie contro l'IA. Sconfiggerla dà monete e
//! gloria; se scappa, tornerà.

use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection, SqlitePool};
use tactica_core::class::{Class, MAX_LEVEL};
use tactica_core::persona::{self, Temper};
use tactica_core::rng::Rng;
use tactica_core::{Battle, UnitSetup, presets};

use crate::AppState;
use crate::auth::AuthUser;
use crate::db::now;
use crate::error::ApiResult;

/// Nemesi attive per giocatore.
pub const MAX_ACTIVE: i64 = 5;
/// Probabilità (%) che una nemesi si presenti in una battaglia contro l'IA.
pub const SHOWS_UP_PCT: i32 = 35;
/// Probabilità (%) che chi ti ha battuto se la leghi al dito.
pub const BORN_PCT: i32 = 60;

#[derive(FromRow, Clone, Debug)]
pub struct Nemesis {
    pub id: i64,
    pub account_id: i64,
    setup: String,
    pub name: String,
    class: String,
    people: String,
    temper: String,
    story: String,
    level: i64,
    wins: i64,
    losses: i64,
    kills: i64,
    born_at: i64,
    last_at: i64,
    beaten_at: Option<i64>,
}

/// Nemesi presente in una partita.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Presence {
    #[serde(skip)]
    pub id: i64,
    #[serde(skip)]
    pub account: i64,
    /// Indice della sua unità.
    pub unit: usize,
    pub name: String,
    /// Scontri vinti e persi contro il giocatore, e vittime.
    pub wins: i64,
    pub losses: i64,
    pub kills: i64,
    pub text: String,
}

impl Nemesis {
    /// L'unità che scende in campo: cresce con le vittorie e tiene il passo.
    fn unit(&self, avg: i32) -> Option<UnitSetup> {
        let mut u: UnitSetup = serde_json::from_str(&self.setup).ok()?;
        let wins = self.wins.min(4) as i32;
        u.level = (self.level as i32)
            .max(avg + wins)
            .clamp(1, (avg + 5).min(MAX_LEVEL));
        u.xp = 0;
        u.team = 1;
        u.elite = true;
        u.name = self.name.clone();
        let mut rng = Rng::new((self.id as u64) << 8 | (self.wins + self.losses) as u64);
        u.equipment = presets::random_kit(&mut rng, u.class, u.level, 6 + 3 * wins);
        if self.wins >= 2 && !u.legacies.contains(&u.class) {
            u.legacies.push(u.class);
        }
        Some(u)
    }
}

/// Fa entrare una nemesi al posto di un nemico, se è il momento.
/// `slot`: indice dell'unità da sostituire.
pub async fn join(
    db: &SqlitePool,
    accounts: &[i64],
    units: &mut [UnitSetup],
    slot: usize,
    rng: &mut Rng,
) -> sqlx::Result<Option<Presence>> {
    if accounts.is_empty() || !rng.percent(SHOWS_UP_PCT) {
        return Ok(None);
    }
    let account = accounts[rng.below(accounts.len() as u32) as usize];
    let all: Vec<Nemesis> =
        sqlx::query_as("SELECT * FROM nemeses WHERE account_id = ? AND beaten_at IS NULL")
            .bind(account)
            .fetch_all(db)
            .await?;
    if all.is_empty() {
        return Ok(None);
    }
    let n = &all[rng.below(all.len() as u32) as usize];
    let allies: Vec<i32> = units
        .iter()
        .filter(|u| u.team == 0)
        .map(|u| u.level)
        .collect();
    let avg = allies.iter().sum::<i32>() / allies.len().max(1) as i32;
    let Some(u) = n.unit(avg) else {
        return Ok(None);
    };
    units[slot] = u;
    Ok(Some(Presence {
        id: n.id,
        account,
        unit: slot,
        name: n.name.clone(),
        wins: n.wins,
        losses: n.losses,
        kills: n.kills,
        text: intro(n),
    }))
}

fn intro(n: &Nemesis) -> String {
    let past = match (n.wins, n.losses) {
        (1, 0) => "Ti ha già battuto una volta".to_string(),
        (w, 0) => format!("Ti ha già battuto {w} volte"),
        (w, l) => format!("Fra voi: {w} a {l}"),
    };
    format!(
        "{} è qui. {past} e ha messo KO {} delle tue unità.",
        n.name, n.kills
    )
}

/// Monete per aver sconfitto una nemesi.
fn bounty(n: &Nemesis) -> i64 {
    100 + 15 * n.level + 60 * n.wins
}

/// Dopo la partita: destino della nemesi presente, o nascita di una nuova.
/// Restituisce le righe da raccontare e le monete della taglia.
pub async fn after_match(
    conn: &mut SqliteConnection,
    account: i64,
    result: &str,
    battle: &Battle,
    mine: &[usize],
    present: Option<&Presence>,
    rng: &mut Rng,
) -> sqlx::Result<(Vec<String>, i64)> {
    let mut news = Vec::new();
    let my_team = mine.first().map_or(0, |&i| battle.units[i].team);
    if let Some(p) = present.filter(|p| p.account == account) {
        let n: Nemesis = sqlx::query_as("SELECT * FROM nemeses WHERE id = ?")
            .bind(p.id)
            .fetch_one(&mut *conn)
            .await?;
        let u = &battle.units[p.unit];
        let fell = !u.is_active();
        let kills = u.tally.kills as i64;
        if result == "win" && fell {
            let coins = bounty(&n);
            sqlx::query(
                "UPDATE nemeses SET beaten_at = ?, last_at = ?, losses = losses + 1, kills = kills + ? WHERE id = ?",
            )
            .bind(now())
            .bind(now())
            .bind(kills)
            .bind(n.id)
            .execute(&mut *conn)
            .await?;
            crate::achievements::bump(conn, account, "nemeses_beaten", 1).await?;
            crate::achievements::peak(conn, account, "nemesis_best_wins", n.wins).await?;
            news.push(format!(
                "Hai sconfitto la tua nemesi, {}: taglia di {coins} monete.",
                n.name
            ));
            return Ok((news, coins));
        }
        if result == "win" {
            sqlx::query("UPDATE nemeses SET losses = losses + 1, last_at = ?, kills = kills + ? WHERE id = ?")
                .bind(now())
                .bind(kills)
                .bind(n.id)
                .execute(&mut *conn)
                .await?;
            news.push(format!(
                "{} ha lasciato il campo in tempo. Tornerà.",
                n.name
            ));
        } else {
            sqlx::query(
                "UPDATE nemeses SET wins = wins + 1, level = MIN(level + 1, ?), last_at = ?, kills = kills + ? WHERE id = ?",
            )
            .bind(MAX_LEVEL)
            .bind(now())
            .bind(kills)
            .bind(n.id)
            .execute(&mut *conn)
            .await?;
            news.push(format!("{} vince ancora e diventa più forte.", n.name));
        }
        return Ok((news, 0));
    }
    if result != "loss" {
        return Ok((news, 0));
    }
    let active: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM nemeses WHERE account_id = ? AND beaten_at IS NULL",
    )
    .bind(account)
    .fetch_one(&mut *conn)
    .await?;
    if active >= MAX_ACTIVE || !rng.percent(BORN_PCT) {
        return Ok((news, 0));
    }
    // Chi ha fatto più danni fra gli avversari con almeno un KO.
    let Some((_, foe)) = battle
        .units
        .iter()
        .enumerate()
        .filter(|(i, u)| u.team != my_team && u.tally.kills > 0 && !mine.contains(i))
        .max_by_key(|(_, u)| (u.tally.kills, u.tally.damage_dealt))
    else {
        return Ok((news, 0));
    };
    let mut setup = UnitSetup::new(foe.name.clone(), 1, foe.class, foe.level);
    setup.people = foe.people;
    setup.mastered = foe.mastered.clone();
    setup.second = foe.second;
    setup.reflex = foe.reflex;
    setup.talents = foe.talents;
    setup.legacies = foe.legacies.clone();
    setup.temper = Some(foe.temper());
    let mut name = foe.name.clone();
    if !name.contains(' ') {
        name = format!("{name} {}", persona::epithet(rng));
    }
    let story = persona::story(rng);
    sqlx::query(
        "INSERT INTO nemeses (account_id, setup, name, class, people, temper, story, level, kills, born_at, last_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(account)
    .bind(serde_json::to_string(&setup).expect("json"))
    .bind(&name)
    .bind(foe.class.key())
    .bind(foe.people.key())
    .bind(foe.temper().key())
    .bind(&story)
    .bind(foe.level as i64 + 1)
    .bind(foe.tally.kills as i64)
    .bind(now())
    .bind(now())
    .execute(&mut *conn)
    .await?;
    crate::achievements::bump(conn, account, "nemeses_met", 1).await?;
    news.push(format!("{name} si ricorderà di te: hai una nuova nemesi."));
    Ok((news, 0))
}

#[derive(Serialize)]
pub struct NemesisView {
    name: String,
    class: String,
    class_name: &'static str,
    people: String,
    temper: &'static str,
    temper_text: &'static str,
    story: String,
    level: i64,
    wins: i64,
    losses: i64,
    kills: i64,
    bounty: i64,
    born_at: i64,
    last_at: i64,
    beaten_at: Option<i64>,
}

/// Le proprie nemesi: prima quelle ancora in giro.
pub async fn list(State(s): State<AppState>, user: AuthUser) -> ApiResult<Json<Vec<NemesisView>>> {
    let rows: Vec<Nemesis> = sqlx::query_as(
        "SELECT * FROM nemeses WHERE account_id = ? ORDER BY beaten_at IS NOT NULL, last_at DESC LIMIT 60",
    )
    .bind(user.id)
    .fetch_all(&s.db)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|n| {
                let t = Temper::from_key(&n.temper).unwrap_or(Temper::Vengeful);
                NemesisView {
                    bounty: bounty(&n),
                    class_name: Class::from_key(&n.class).map_or("?", |c| c.name()),
                    temper: t.name(),
                    temper_text: t.describe(),
                    name: n.name,
                    class: n.class,
                    people: n.people,
                    story: n.story,
                    level: n.level,
                    wins: n.wins,
                    losses: n.losses,
                    kills: n.kills,
                    born_at: n.born_at,
                    last_at: n.last_at,
                    beaten_at: n.beaten_at,
                }
            })
            .collect(),
    ))
}
