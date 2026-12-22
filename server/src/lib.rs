//! Server autoritativo: account, roster persistente, partite PvE/PvP via
//! WebSocket, replay e statistiche personali/globali su SQLite (WAL).

pub mod account;
pub mod achievements;
pub mod admin;
pub mod api;
pub mod armory;
pub mod auth;
pub mod campaign;
pub mod clans;
pub mod config;
pub mod craft;
pub mod db;
pub mod error;
pub mod feats;
pub mod game;
pub mod goods;
pub mod history;
pub mod jobs;
pub mod lobby;
pub mod market;
pub mod merchants;
pub mod nemesis;
pub mod protocol;
pub mod ratelimit;
pub mod seasons;
pub mod settings;
pub mod stats;
pub mod tournaments;
pub mod version;
pub mod wars;
pub mod ws;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex, RwLock};

use axum::Router;
use sqlx::SqlitePool;

pub use config::Config;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub config: Arc<Config>,
    pub lobby: Arc<Mutex<lobby::Lobby>>,
    /// Account attualmente in partita (un roster non può giocare due partite insieme).
    pub busy: Arc<Mutex<HashSet<i64>>>,
    /// Posto di ogni giocatore nella partita in corso, per rientrare dopo aver
    /// perso la connessione (chi abbandona ne esce).
    pub live: game::LiveSeats,
    pub next_conn: Arc<AtomicU64>,
    pub limiter: Arc<ratelimit::Limiter>,
    /// Impostazioni di gioco modificabili dal pannello admin.
    pub settings: Arc<RwLock<settings::Settings>>,
    /// Connessioni WebSocket aperte, per il pannello admin.
    pub online: Arc<Mutex<HashMap<u64, Online>>>,
}

/// Una connessione WebSocket aperta.
#[derive(Clone)]
pub struct Online {
    pub account_id: i64,
    pub username: String,
    pub since: i64,
    pub tx: lobby::ConnTx,
}

impl AppState {
    pub async fn new(config: Config) -> anyhow::Result<Self> {
        let db = db::connect(&config.db_url).await?;
        wars::recover(&db).await?;
        for name in &config.admins {
            let n = sqlx::query("UPDATE accounts SET is_admin = 1 WHERE username = ?")
                .bind(name)
                .execute(&db)
                .await?
                .rows_affected();
            if n == 0 {
                tracing::warn!(user = %name, "TACTICA_ADMINS: account non trovato (diventerà admin alla registrazione)");
            }
        }
        let mut settings = settings::Settings::load(&db).await?;
        if !config.achievement_coins && settings.achievement_coins {
            settings.achievement_coins = false;
            settings.save(&db).await?;
        }
        let state = AppState {
            db,
            config: Arc::new(config),
            lobby: Arc::default(),
            busy: Arc::default(),
            live: Arc::default(),
            next_conn: Arc::new(AtomicU64::new(1)),
            limiter: Arc::default(),
            settings: Arc::new(RwLock::new(settings)),
            online: Arc::default(),
        };
        state.spawn_matchmaker();
        state.spawn_tournament_deadlines();
        state.spawn_merchants();
        Ok(state)
    }

    /// Ogni dieci minuti i mercanti fanno un giro al mercato.
    fn spawn_merchants(&self) {
        let weak = Arc::downgrade(&self.lobby);
        let db = self.db.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_secs(600));
            loop {
                tick.tick().await;
                if weak.upgrade().is_none() {
                    break;
                }
                let mut rng = tactica_core::rng::Rng::new(game::random_seed());
                if let Err(e) = merchants::tick(&db, &mut rng).await {
                    tracing::error!("mercanti: {e}");
                }
            }
        });
    }

    /// Ogni minuto assegna a tavolino gli incontri di torneo scaduti.
    fn spawn_tournament_deadlines(&self) {
        let weak = Arc::downgrade(&self.lobby);
        let state = self.clone();
        let AppState {
            db,
            config,
            busy,
            live,
            next_conn,
            limiter,
            settings,
            online,
            ..
        } = state;
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_secs(60));
            loop {
                tick.tick().await;
                let Some(lobby) = weak.upgrade() else { break };
                let st = AppState {
                    db: db.clone(),
                    config: config.clone(),
                    lobby,
                    busy: busy.clone(),
                    live: live.clone(),
                    next_conn: next_conn.clone(),
                    limiter: limiter.clone(),
                    settings: settings.clone(),
                    online: online.clone(),
                };
                if let Err(e) = tournaments::expire_due(&st).await {
                    tracing::error!("scadenze dei tornei: {e}");
                }
            }
        });
    }

    /// Ogni 2 secondi riesamina la coda PvP: lo scarto di ELO accettato cresce
    /// con l'attesa, quindi coppie prima incompatibili possono diventarlo.
    fn spawn_matchmaker(&self) {
        let weak = Arc::downgrade(&self.lobby);
        let state = self.clone();
        // Il compito tiene solo un riferimento debole alla lobby per non
        // tenere in vita lo stato; per avviare le partite gli serve lo stato
        // completo, che ricostruisce finché la lobby esiste.
        let AppState {
            db,
            config,
            busy,
            live,
            next_conn,
            limiter,
            settings,
            online,
            ..
        } = state;
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_secs(2));
            loop {
                tick.tick().await;
                let Some(lobby) = weak.upgrade() else { break };
                let pairs = lobby.lock().unwrap().match_pvp(std::time::Instant::now());
                if pairs.is_empty() {
                    continue;
                }
                let st = AppState {
                    db: db.clone(),
                    config: config.clone(),
                    lobby,
                    busy: busy.clone(),
                    live: live.clone(),
                    next_conn: next_conn.clone(),
                    limiter: limiter.clone(),
                    settings: settings.clone(),
                    online: online.clone(),
                };
                for (a, b) in pairs {
                    game::start_match(
                        st.clone(),
                        protocol::Mode::Pvp,
                        [game::Seat::Human(a), game::Seat::Human(b)],
                    );
                }
            }
        });
    }
}

pub fn router(state: AppState) -> Router {
    api::routes()
        .layer(axum::middleware::from_fn(version::layer))
        .with_state(state)
}
