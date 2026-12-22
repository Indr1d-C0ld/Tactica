//! Maestria delle unità: talenti, seconda scuola e reazione.

use axum::Json;
use axum::extract::{Path, State};
use serde::Deserialize;
use sqlx::SqliteConnection;
use tactica_core::class::Class;
use tactica_core::job::{self, Picks};

use crate::AppState;
use crate::armory::{ensure_idle, owned_unit};
use crate::auth::AuthUser;
use crate::db::{RosterUnit, parse_picks, picks_text};
use crate::error::{ApiError, ApiResult};

#[derive(Deserialize)]
pub struct SetJob {
    /// Talenti della classe attuale: tre valori, 0 = nessuno, 1 o 2 = strada.
    #[serde(default)]
    talents: Option<[u8; 3]>,
    /// Seconda scuola: chiave di classe, o stringa vuota per nessuna.
    #[serde(default)]
    second: Option<String>,
    /// Reazione: chiave, o stringa vuota per nessuna.
    #[serde(default)]
    reflex: Option<String>,
}

/// Cambia una o più scelte di maestria (i campi assenti restano com'erano).
pub async fn set_job(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(r): Json<SetJob>,
) -> ApiResult<Json<RosterUnit>> {
    ensure_idle(&s, user.id)?;
    let unit = owned_unit(&s, user.id, id).await?;
    let class = unit.class();
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    if let Some(t) = r.talents {
        let picks = Picks(t);
        if picks.allowed(unit.rank_in(class)) != picks {
            return Err(ApiError::bad_request(
                "talento non ancora sbloccato in questa classe",
            ));
        }
        sqlx::query(
            "INSERT INTO roster_jobs (roster_id, class, points, talents) VALUES (?, ?, 0, ?)
             ON CONFLICT(roster_id, class) DO UPDATE SET talents = excluded.talents",
        )
        .bind(id)
        .bind(class.key())
        .bind(picks_text(picks))
        .execute(&mut *tx)
        .await?;
    }
    if let Some(k) = &r.second {
        if !k.is_empty() && !unit.seconds.contains(&k.as_str()) {
            return Err(ApiError::bad_request(format!(
                "la seconda scuola vuole il grado {} in quella classe",
                job::SECOND_SCHOOL_RANK
            )));
        }
        sqlx::query("UPDATE roster SET second = ? WHERE id = ?")
            .bind((!k.is_empty()).then_some(k))
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(k) = &r.reflex {
        if !k.is_empty() && !unit.reflexes.iter().any(|x| x.key == k) {
            return Err(ApiError::bad_request(format!(
                "la reazione si impara al grado {} della sua classe",
                job::REFLEX_RANK
            )));
        }
        sqlx::query("UPDATE roster SET reflex = ? WHERE id = ?")
            .bind((!k.is_empty()).then_some(k))
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Json(owned_unit(&s, user.id, id).await?))
}

/// Maestria guadagnata in una battaglia.
#[derive(Clone, Debug, serde::Serialize, Deserialize)]
pub struct JobGain {
    pub class: String,
    pub name: String,
    pub gained: i64,
    pub points: i64,
    pub rank_before: i32,
    pub rank: i32,
    pub next_at: Option<i32>,
    /// Cosa si è sbloccato con il nuovo grado.
    pub unlocked: Vec<String>,
}

/// Dà punti di maestria alla classe in cui l'unità ha combattuto.
pub async fn award(
    conn: &mut SqliteConnection,
    roster: i64,
    class: Class,
    gained: i64,
) -> sqlx::Result<JobGain> {
    let before: Option<(i64, String)> =
        sqlx::query_as("SELECT points, talents FROM roster_jobs WHERE roster_id = ? AND class = ?")
            .bind(roster)
            .bind(class.key())
            .fetch_optional(&mut *conn)
            .await?;
    let (old, talents) = before.unwrap_or((0, String::new()));
    let points = old + gained;
    sqlx::query(
        "INSERT INTO roster_jobs (roster_id, class, points, talents) VALUES (?, ?, ?, ?)
         ON CONFLICT(roster_id, class) DO UPDATE SET points = excluded.points",
    )
    .bind(roster)
    .bind(class.key())
    .bind(points)
    .bind(picks_text(parse_picks(&talents)))
    .execute(conn)
    .await?;
    let (rank_before, rank) = (job::rank_of(old as i32), job::rank_of(points as i32));
    let mut unlocked = Vec::new();
    for r in rank_before + 1..=rank {
        if let Some(t) = job::TALENT_RANKS.iter().position(|&x| x == r) {
            unlocked.push(format!("talento di {}° livello", t + 1));
        }
        if r == job::SECOND_SCHOOL_RANK {
            unlocked.push("utilizzabile come seconda scuola".into());
        }
        if r == job::REFLEX_RANK {
            unlocked.push(format!("reazione «{}»", job::Reflex::of(class).name()));
        }
        if r == job::MAX_RANK {
            unlocked.push("eredità permanente".into());
        }
    }
    Ok(JobGain {
        class: class.key().to_string(),
        name: class.name().to_string(),
        gained,
        points,
        rank_before,
        rank,
        next_at: job::next_rank_at(points as i32),
        unlocked,
    })
}
