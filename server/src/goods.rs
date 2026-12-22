//! Beni scambiabili: equipaggiamento, consumabili e gemme (inventario) oppure
//! materiali (magazzino). Un solo modo di spostarli, prezzarli e spedirli.

use serde::Serialize;
use sqlx::SqliteConnection;
use tactica_core::craft::Material;
use tactica_core::gear::ItemRef;
use tactica_core::item::Slot;

use crate::armory::{ItemInfo, item_info};
use crate::db::{self, now};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Good {
    Item(ItemRef),
    Material(Material),
}

#[derive(Serialize)]
pub struct GoodInfo {
    pub key: String,
    pub name: String,
    /// "item" o "material".
    pub kind: &'static str,
    pub icon: String,
    pub rarity: &'static str,
    pub price: i32,
    /// Scheda completa, per gli oggetti.
    pub item: Option<ItemInfo>,
}

impl Good {
    pub fn key(&self) -> String {
        match self {
            Good::Item(i) => i.key(),
            Good::Material(m) => format!("m.{}", m.key()),
        }
    }

    pub fn from_key(key: &str) -> Option<Good> {
        match key.strip_prefix("m.") {
            Some(m) => Material::from_key(m).map(Good::Material),
            None => ItemRef::from_key(key).map(Good::Item),
        }
    }

    pub fn name(&self) -> String {
        match self {
            Good::Item(i) => i.name(),
            Good::Material(m) => m.name().to_string(),
        }
    }

    /// Valore di riferimento.
    pub fn price(&self) -> i32 {
        match self {
            Good::Item(i) => i.price(),
            Good::Material(m) => m.price(),
        }
    }

    /// Uguale a sé stesso: si vende a pezzi (consumabili, gemme, materiali).
    pub fn stackable(&self) -> bool {
        match self {
            Good::Item(i) => matches!(i.slot(), Slot::Bag | Slot::Gem),
            Good::Material(_) => true,
        }
    }

    /// Gruppo per lo storico dei prezzi: gli equipaggiamenti si confrontano per
    /// base, livello e rarità, il resto per chiave.
    pub fn group(&self) -> String {
        match self {
            Good::Item(ItemRef::Gen(g)) => {
                format!("{}.{}.{}", g.base().code, g.tier, g.rarity.key())
            }
            _ => self.key(),
        }
    }

    pub fn info(&self) -> GoodInfo {
        match self {
            Good::Item(i) => GoodInfo {
                key: i.key(),
                name: i.name(),
                kind: "item",
                icon: i.icon(),
                rarity: i.rarity().key(),
                price: i.price(),
                item: Some(item_info(*i)),
            },
            Good::Material(m) => GoodInfo {
                key: self.key(),
                name: m.name().to_string(),
                kind: "material",
                icon: format!("mat_{}", m.key()),
                rarity: match m.price() {
                    ..=20 => "common",
                    21..=60 => "uncommon",
                    61..=300 => "rare",
                    301..=700 => "epic",
                    _ => "mythic",
                },
                price: m.price(),
                item: None,
            },
        }
    }
}

/// Dà un bene a un account.
pub async fn give(
    conn: &mut SqliteConnection,
    account: i64,
    good: Good,
    n: i64,
) -> sqlx::Result<()> {
    match good {
        Good::Item(i) => db::add_item(conn, account, i, n).await,
        Good::Material(m) => crate::craft::add_materials(conn, account, &vec![(m, n as i32)]).await,
    }
}

/// Toglie `n` pezzi; `false` se non ci sono tutti (e allora non toglie nulla).
pub async fn take(
    conn: &mut SqliteConnection,
    account: i64,
    good: Good,
    n: i64,
) -> sqlx::Result<bool> {
    let sql = match good {
        Good::Item(_) => {
            "UPDATE inventory SET qty = qty - ?1 WHERE account_id = ?2 AND item = ?3 AND qty >= ?1"
        }
        Good::Material(_) => {
            "UPDATE materials SET qty = qty - ?1 WHERE account_id = ?2 AND material = ?3 AND qty >= ?1"
        }
    };
    let key = match good {
        Good::Item(i) => i.key(),
        Good::Material(m) => m.key().to_string(),
    };
    let done = sqlx::query(sql)
        .bind(n)
        .bind(account)
        .bind(key)
        .execute(conn)
        .await?
        .rows_affected();
    Ok(done == 1)
}

/// Aggiunge monete.
pub async fn earn(conn: &mut SqliteConnection, account: i64, coins: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE accounts SET coins = coins + ? WHERE id = ?")
        .bind(coins)
        .bind(account)
        .execute(conn)
        .await?;
    Ok(())
}

/// Spende monete; `false` se non bastano.
pub async fn spend(conn: &mut SqliteConnection, account: i64, coins: i64) -> sqlx::Result<bool> {
    let n = sqlx::query("UPDATE accounts SET coins = coins - ?1 WHERE id = ?2 AND coins >= ?1")
        .bind(coins)
        .bind(account)
        .execute(conn)
        .await?
        .rows_affected();
    Ok(n == 1)
}

pub async fn coins(conn: &mut SqliteConnection, account: i64) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT coins FROM accounts WHERE id = ?")
        .bind(account)
        .fetch_one(conn)
        .await
}

/// Spedisce una lettera, con eventuali monete e beni da ritirare.
pub async fn send_mail(
    conn: &mut SqliteConnection,
    account: i64,
    subject: &str,
    body: &str,
    coins: i64,
    goods: &[(Good, i64)],
) -> sqlx::Result<()> {
    let list: Vec<(String, i64)> = goods.iter().map(|(g, n)| (g.key(), *n)).collect();
    sqlx::query(
        "INSERT INTO mail (account_id, subject, body, coins, goods, created_at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(account)
    .bind(subject)
    .bind(body)
    .bind(coins)
    .bind(serde_json::to_string(&list).expect("json"))
    .bind(now())
    .execute(conn)
    .await?;
    Ok(())
}
