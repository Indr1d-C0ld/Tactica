//! Mercato fra giocatori: inserzioni a prezzo fisso, aste, richieste
//! d'acquisto, storico dei prezzi e posta.
//!
//! Regole:
//! - un oggetto in vendita esce subito dall'inventario; torna per posta se non
//!   si vende;
//! - le offerte d'asta e le richieste d'acquisto versano subito le monete: chi
//!   viene superato le riceve indietro per posta;
//! - ogni vendita trattiene una commissione (`FEE_PCT`);
//! - un'offerta negli ultimi due minuti allunga l'asta.
//!
//! Anche i mercanti (`merchants.rs`) comprano, vendono e rilanciano qui.

use axum::Json;
use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqliteConnection};
use tactica_core::gear::{BASES, ItemRef, Rarity, TIERS, base_index};

use crate::AppState;
use crate::auth::AuthUser;
use crate::db::now;
use crate::error::{ApiError, ApiResult};
use crate::goods::{self, Good, GoodInfo};
use crate::merchants;

/// Commissione sulle vendite (%).
pub const FEE_PCT: i64 = 5;
/// Inserzioni aperte per giocatore.
pub const MAX_LISTINGS: i64 = 20;
pub const MAX_ORDERS: i64 = 10;
/// Durate possibili, in ore.
pub const HOURS: [i64; 4] = [6, 24, 48, 72];
/// Rilancio minimo: 5% (almeno 1).
pub const RAISE_PCT: i64 = 5;
const SNIPE_SECS: i64 = 120;
const PAGE: i64 = 30;
const MAX_PRICE: i64 = 10_000_000;

#[derive(FromRow, Clone, Debug)]
pub struct Listing {
    pub id: i64,
    pub seller_id: Option<i64>,
    pub merchant: Option<String>,
    pub good: String,
    pub qty: i64,
    pub price: i64,
    pub auction: bool,
    pub buyout: Option<i64>,
    pub bid: Option<i64>,
    pub bidder_id: Option<i64>,
    pub bidder_ai: Option<String>,
    pub bids: i64,
    pub created_at: i64,
    pub ends_at: i64,
    pub status: String,
}

impl Listing {
    pub fn good(&self) -> Option<Good> {
        Good::from_key(&self.good)
    }

    /// Prossima offerta accettata.
    pub fn next_bid(&self) -> i64 {
        match self.bid {
            None => self.price,
            Some(b) => b + (b * RAISE_PCT / 100).max(1),
        }
    }
}

#[derive(Serialize)]
pub struct ListingView {
    id: i64,
    seller: String,
    /// Chiave del mercante, se vende un mercante.
    merchant: Option<String>,
    mine: bool,
    good: GoodInfo,
    qty: i64,
    price: i64,
    auction: bool,
    buyout: Option<i64>,
    bid: Option<i64>,
    next_bid: i64,
    bids: i64,
    /// L'offerta più alta è la mia.
    leading: bool,
    seconds_left: i64,
}

#[derive(Serialize)]
pub struct OrderView {
    id: i64,
    buyer: String,
    mine: bool,
    want: String,
    /// Descrizione leggibile di cosa si cerca.
    text: String,
    icon: String,
    qty: i64,
    price: i64,
    seconds_left: i64,
    /// Beni che ho e che la soddisfano.
    matches: Vec<GoodInfo>,
}

async fn username(conn: &mut SqliteConnection, id: i64) -> sqlx::Result<String> {
    Ok(
        sqlx::query_scalar("SELECT username FROM accounts WHERE id = ?")
            .bind(id)
            .fetch_optional(conn)
            .await?
            .unwrap_or_else(|| "?".into()),
    )
}

async fn listing_view(
    conn: &mut SqliteConnection,
    l: &Listing,
    me: i64,
) -> sqlx::Result<Option<ListingView>> {
    let Some(good) = l.good() else {
        return Ok(None);
    };
    let seller = match (l.seller_id, &l.merchant) {
        (Some(id), _) => username(conn, id).await?,
        (None, Some(m)) => merchants::find(m)
            .map_or("Mercante", |m| m.name)
            .to_string(),
        _ => "?".into(),
    };
    Ok(Some(ListingView {
        id: l.id,
        seller,
        merchant: l.merchant.clone(),
        mine: l.seller_id == Some(me),
        good: good.info(),
        qty: l.qty,
        price: l.price,
        auction: l.auction,
        buyout: l.buyout,
        bid: l.bid,
        next_bid: l.next_bid(),
        bids: l.bids,
        leading: l.bidder_id == Some(me),
        seconds_left: (l.ends_at - now()).max(0),
    }))
}

// ------------------------------------------------------------------ cosa si cerca

/// Una richiesta: un bene preciso, o un tipo di equipaggiamento con minimi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Exact(Good),
    Gear { base: u8, tier: u8, rarity: Rarity },
}

impl Want {
    /// `x.<chiave>` oppure `b.<base>.<livello minimo>.<rarità minima>`.
    pub fn parse(s: &str) -> Option<Want> {
        if let Some(k) = s.strip_prefix("x.") {
            return Good::from_key(k).filter(Good::stackable).map(Want::Exact);
        }
        let p: Vec<&str> = s.strip_prefix("b.")?.split('.').collect();
        let [base, tier, rarity] = p.as_slice() else {
            return None;
        };
        Some(Want::Gear {
            base: base_index(base)?,
            tier: tier.parse().ok().filter(|&t: &u8| (t as usize) < TIERS)?,
            rarity: Rarity::from_key(rarity)?,
        })
    }

    pub fn accepts(&self, g: &Good) -> bool {
        match (self, g) {
            (Want::Exact(a), b) => a == b,
            (Want::Gear { base, tier, rarity }, Good::Item(ItemRef::Gen(x))) => {
                x.base == *base && x.tier >= *tier && x.rarity >= *rarity
            }
            _ => false,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Want::Exact(g) => g.name(),
            Want::Gear { base, tier, rarity } => {
                let b = &BASES[*base as usize];
                format!(
                    "{} almeno {}, almeno {}",
                    b.noun,
                    b.family.materials()[*tier as usize],
                    rarity.name()
                )
            }
        }
    }

    pub fn icon(&self) -> String {
        match self {
            Want::Exact(g) => g.info().icon,
            Want::Gear { base, .. } => BASES[*base as usize].code.to_string(),
        }
    }

    /// Valore di riferimento, per i mercanti.
    pub fn value(&self) -> i64 {
        match self {
            Want::Exact(g) => g.price() as i64,
            Want::Gear { base, tier, rarity } => {
                ItemRef::Gen(tactica_core::gear::Gear::plain(*base, *tier, *rarity)).price() as i64
            }
        }
    }
}

// ------------------------------------------------------------------ consultazione

#[derive(Deserialize, Default)]
pub struct Search {
    #[serde(default)]
    q: String,
    /// slot ("weapon", "armor"...), "gem", "bag", "material" o vuoto.
    #[serde(default)]
    slot: String,
    #[serde(default)]
    rarity: String,
    #[serde(default)]
    class: String,
    /// "price", "price_desc", "ending", "new".
    #[serde(default)]
    sort: String,
    #[serde(default)]
    auctions: Option<bool>,
    #[serde(default)]
    page: i64,
}

#[derive(Serialize)]
pub struct Board {
    coins: i64,
    fee_pct: i64,
    hours: Vec<i64>,
    listings: Vec<ListingView>,
    page: i64,
    pages: i64,
    total: i64,
    mail: i64,
}

pub async fn unread(conn: &mut SqliteConnection, account: i64) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM mail WHERE account_id = ? AND claimed_at IS NULL")
        .bind(account)
        .fetch_one(conn)
        .await
}

pub async fn board(
    State(s): State<AppState>,
    user: AuthUser,
    Query(q): Query<Search>,
) -> ApiResult<Json<Board>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    settle(&mut tx).await?;
    let rows: Vec<Listing> =
        sqlx::query_as("SELECT * FROM market_listings WHERE status = 'open' ORDER BY id DESC")
            .fetch_all(&mut *tx)
            .await?;
    let needle = q.q.trim().to_lowercase();
    let mut found: Vec<(Listing, Good)> = rows
        .into_iter()
        .filter_map(|l| l.good().map(|g| (l, g)))
        .filter(|(l, g)| {
            let info_ok = match g {
                Good::Item(i) => {
                    (q.slot.is_empty() || i.slot().key() == q.slot)
                        && (q.class.is_empty()
                            || i.classes().is_empty()
                            || i.classes().iter().any(|c| c.key() == q.class))
                }
                Good::Material(_) => {
                    (q.slot.is_empty() || q.slot == "material") && q.class.is_empty()
                }
            };
            info_ok
                && (q.rarity.is_empty() || g.info().rarity == q.rarity)
                && q.auctions.is_none_or(|a| a == l.auction)
                && (needle.is_empty() || g.name().to_lowercase().contains(&needle))
        })
        .collect();
    let ask = |l: &Listing| l.bid.unwrap_or(l.price);
    match q.sort.as_str() {
        "price" => found.sort_by_key(|(l, _)| (ask(l), l.id)),
        "price_desc" => found.sort_by_key(|(l, _)| (-ask(l), l.id)),
        "ending" => found.sort_by_key(|(l, _)| (l.ends_at, l.id)),
        _ => {}
    }
    let total = found.len() as i64;
    let pages = (total + PAGE - 1).max(PAGE) / PAGE;
    let page = q.page.clamp(0, pages - 1);
    let mut listings = Vec::new();
    for (l, _) in found
        .iter()
        .skip((page * PAGE) as usize)
        .take(PAGE as usize)
    {
        listings.extend(listing_view(&mut tx, l, user.id).await?);
    }
    let out = Board {
        coins: goods::coins(&mut tx, user.id).await?,
        fee_pct: FEE_PCT,
        hours: HOURS.to_vec(),
        listings,
        page,
        pages,
        total,
        mail: unread(&mut tx, user.id).await?,
    };
    tx.commit().await?;
    Ok(Json(out))
}

#[derive(Serialize)]
pub struct Mine {
    coins: i64,
    selling: Vec<ListingView>,
    /// Aste in cui ho l'offerta più alta.
    bidding: Vec<ListingView>,
    orders: Vec<OrderView>,
    /// Ultime vendite concluse.
    sold: Vec<SaleView>,
}

pub async fn mine(State(s): State<AppState>, user: AuthUser) -> ApiResult<Json<Mine>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    settle(&mut tx).await?;
    let selling: Vec<Listing> = sqlx::query_as(
        "SELECT * FROM market_listings WHERE status = 'open' AND seller_id = ? ORDER BY ends_at",
    )
    .bind(user.id)
    .fetch_all(&mut *tx)
    .await?;
    let bidding: Vec<Listing> = sqlx::query_as(
        "SELECT * FROM market_listings WHERE status = 'open' AND bidder_id = ? ORDER BY ends_at",
    )
    .bind(user.id)
    .fetch_all(&mut *tx)
    .await?;
    let mut out = Mine {
        coins: goods::coins(&mut tx, user.id).await?,
        selling: Vec::new(),
        bidding: Vec::new(),
        orders: orders_view(&mut tx, user.id, true).await?,
        sold: sales(
            &mut tx,
            "SELECT good, qty, price, buyer, at FROM market_sales WHERE seller_id = ? ORDER BY id DESC LIMIT 20",
            &user.id.to_string(),
        )
        .await?,
    };
    for l in &selling {
        out.selling.extend(listing_view(&mut tx, l, user.id).await?);
    }
    for l in &bidding {
        out.bidding.extend(listing_view(&mut tx, l, user.id).await?);
    }
    tx.commit().await?;
    Ok(Json(out))
}

#[derive(Serialize)]
pub struct SaleView {
    name: String,
    qty: i64,
    price: i64,
    buyer: String,
    at: i64,
}

async fn sales(conn: &mut SqliteConnection, sql: &str, arg: &str) -> sqlx::Result<Vec<SaleView>> {
    let rows: Vec<(String, i64, i64, String, i64)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(arg)
        .fetch_all(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(good, qty, price, buyer, at)| SaleView {
            name: Good::from_key(&good).map_or(good, |g| g.name()),
            qty,
            price,
            buyer,
            at,
        })
        .collect())
}

#[derive(Serialize)]
pub struct PriceCheck {
    good: GoodInfo,
    /// Valore di riferimento.
    value: i64,
    /// Media e forchetta delle ultime vendite simili (30 giorni).
    average: Option<i64>,
    low: Option<i64>,
    high: Option<i64>,
    recent: Vec<SaleView>,
    /// Prezzo più basso oggi in vendita per beni simili.
    lowest_open: Option<i64>,
    /// Prezzo consigliato per vendere.
    suggested: i64,
}

#[derive(Deserialize)]
pub struct GoodQuery {
    good: String,
}

fn parse_good(key: &str) -> ApiResult<Good> {
    Good::from_key(key).ok_or_else(|| ApiError::bad_request(format!("bene sconosciuto: {key}")))
}

pub async fn price_check(
    State(s): State<AppState>,
    _user: AuthUser,
    Query(q): Query<GoodQuery>,
) -> ApiResult<Json<PriceCheck>> {
    let good = parse_good(&q.good)?;
    let mut conn = s.db.acquire().await?;
    let grp = good.group();
    let stats: (Option<f64>, Option<i64>, Option<i64>) = sqlx::query_as(
        "SELECT CAST(SUM(price * qty) AS REAL) / SUM(qty), MIN(price), MAX(price)
         FROM market_sales WHERE grp = ? AND at > ?",
    )
    .bind(&grp)
    .bind(now() - 30 * 86_400)
    .fetch_one(&mut *conn)
    .await?;
    let open: Vec<(String, i64)> = sqlx::query_as(
        "SELECT good, price FROM market_listings WHERE status = 'open' AND auction = 0",
    )
    .fetch_all(&mut *conn)
    .await?;
    let lowest_open = open
        .iter()
        .filter(|(g, _)| Good::from_key(g).is_some_and(|g| g.group() == grp))
        .map(|(_, p)| *p)
        .min();
    let value = good.price() as i64;
    let average = stats.0.map(|a| a.round() as i64);
    let base = average.map_or(value, |a| (a + value) / 2);
    let suggested = lowest_open
        .map_or(base, |l| base.min((l * 97 / 100).max(value / 2)))
        .max(1);
    Ok(Json(PriceCheck {
        good: good.info(),
        value,
        average,
        low: stats.1,
        high: stats.2,
        recent: sales(
            &mut conn,
            "SELECT good, qty, price, buyer, at FROM market_sales WHERE grp = ? ORDER BY id DESC LIMIT 12",
            &grp,
        )
        .await?,
        lowest_open,
        suggested,
    }))
}

// ------------------------------------------------------------------ vendere

#[derive(Deserialize)]
pub struct Sell {
    good: String,
    #[serde(default = "one")]
    qty: i64,
    price: i64,
    #[serde(default)]
    auction: bool,
    #[serde(default)]
    buyout: Option<i64>,
    #[serde(default = "day")]
    hours: i64,
}

fn one() -> i64 {
    1
}
fn day() -> i64 {
    24
}

#[derive(Serialize)]
pub struct Done {
    message: String,
    coins: i64,
}

async fn done(conn: &mut SqliteConnection, account: i64, message: String) -> ApiResult<Json<Done>> {
    Ok(Json(Done {
        message,
        coins: goods::coins(conn, account).await?,
    }))
}

pub async fn sell(
    State(s): State<AppState>,
    user: AuthUser,
    Json(r): Json<Sell>,
) -> ApiResult<Json<Done>> {
    let good = parse_good(&r.good)?;
    if !HOURS.contains(&r.hours) {
        return Err(ApiError::bad_request("durata non valida"));
    }
    if !(1..=MAX_PRICE).contains(&r.price) {
        return Err(ApiError::bad_request("prezzo non valido"));
    }
    if !(1..=999).contains(&r.qty) || (r.qty > 1 && !good.stackable()) {
        return Err(ApiError::bad_request("quantità non valida"));
    }
    let buyout = r.buyout.filter(|_| r.auction);
    if buyout.is_some_and(|b| b <= r.price || b > MAX_PRICE) {
        return Err(ApiError::bad_request(
            "l'acquisto immediato deve superare la base d'asta",
        ));
    }
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let open: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM market_listings WHERE seller_id = ? AND status = 'open'",
    )
    .bind(user.id)
    .fetch_one(&mut *tx)
    .await?;
    if open >= MAX_LISTINGS {
        return Err(ApiError::conflict(format!(
            "massimo {MAX_LISTINGS} inserzioni aperte"
        )));
    }
    if !goods::take(&mut tx, user.id, good, r.qty).await? {
        return Err(ApiError::conflict(
            "non possiedi quel bene in quella quantità",
        ));
    }
    list(
        &mut tx,
        Some(user.id),
        None,
        good,
        r.qty,
        r.price,
        r.auction,
        buyout,
        r.hours,
    )
    .await?;
    let out = done(&mut tx, user.id, format!("{} è in vendita", good.name())).await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("market_listed", 1)]).await;
    Ok(out)
}

/// Crea un'inserzione (il bene è già stato tolto a chi vende).
#[allow(clippy::too_many_arguments)]
pub async fn list(
    conn: &mut SqliteConnection,
    seller: Option<i64>,
    merchant: Option<&str>,
    good: Good,
    qty: i64,
    price: i64,
    auction: bool,
    buyout: Option<i64>,
    hours: i64,
) -> sqlx::Result<i64> {
    Ok(sqlx::query(
        "INSERT INTO market_listings (seller_id, merchant, good, qty, price, auction, buyout, created_at, ends_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(seller)
    .bind(merchant)
    .bind(good.key())
    .bind(qty)
    .bind(price)
    .bind(auction)
    .bind(buyout)
    .bind(now())
    .bind(now() + hours * 3600)
    .execute(conn)
    .await?
    .last_insert_rowid())
}

async fn open_listing(conn: &mut SqliteConnection, id: i64) -> ApiResult<Listing> {
    sqlx::query_as("SELECT * FROM market_listings WHERE id = ? AND status = 'open' AND ends_at > ?")
        .bind(id)
        .bind(now())
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| ApiError::not_found("inserzione conclusa o inesistente"))
}

/// Registra una vendita nello storico e paga chi vende (meno la commissione).
pub async fn settle_sale(
    conn: &mut SqliteConnection,
    seller: Option<i64>,
    buyer: &str,
    good: Good,
    qty: i64,
    unit_price: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO market_sales (good, grp, qty, price, seller_id, buyer, at) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(good.key())
    .bind(good.group())
    .bind(qty)
    .bind(unit_price)
    .bind(seller)
    .bind(buyer)
    .bind(now())
    .execute(&mut *conn)
    .await?;
    if let Some(id) = seller {
        let gross = unit_price * qty;
        let net = gross - gross * FEE_PCT / 100;
        let what = if qty > 1 {
            format!("{qty} × {}", good.name())
        } else {
            good.name()
        };
        goods::send_mail(
            conn,
            id,
            &format!("Venduto: {what}"),
            &format!("Comprato da {buyer} per {gross} monete (commissione {FEE_PCT}%)."),
            net,
            &[],
        )
        .await?;
        crate::achievements::bump(conn, id, "market_sold", 1).await?;
        crate::achievements::bump(conn, id, "market_earned", net).await?;
        crate::achievements::peak(conn, id, "market_best_sale", gross).await?;
    }
    Ok(())
}

/// Restituisce le monete a chi aveva l'offerta più alta.
async fn refund_bidder(conn: &mut SqliteConnection, l: &Listing, why: &str) -> sqlx::Result<()> {
    if let (Some(b), Some(amount)) = (l.bidder_id, l.bid) {
        let name = l.good().map_or(l.good.clone(), |g| g.name());
        goods::send_mail(
            conn,
            b,
            &format!("{why}: {name}"),
            "Le tue monete sono tornate.",
            amount,
            &[],
        )
        .await?;
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct Buy {
    #[serde(default = "one")]
    qty: i64,
}

/// Compra a prezzo fisso, o chiude un'asta con l'acquisto immediato.
pub async fn buy(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(r): Json<Buy>,
) -> ApiResult<Json<Done>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let l = open_listing(&mut tx, id).await?;
    if l.seller_id == Some(user.id) {
        return Err(ApiError::bad_request("è una tua inserzione"));
    }
    let good = l
        .good()
        .ok_or_else(|| ApiError::internal("bene illeggibile"))?;
    let (qty, total, unit) = if l.auction {
        let b = l
            .buyout
            .ok_or_else(|| ApiError::bad_request("quest'asta non ha acquisto immediato"))?;
        (l.qty, b, b / l.qty.max(1))
    } else {
        if !(1..=l.qty).contains(&r.qty) {
            return Err(ApiError::conflict("quantità non disponibile"));
        }
        (r.qty, l.price * r.qty, l.price)
    };
    if !goods::spend(&mut tx, user.id, total).await? {
        return Err(ApiError::conflict("monete insufficienti"));
    }
    refund_bidder(&mut tx, &l, "Asta chiusa da un altro").await?;
    let left = l.qty - qty;
    sqlx::query("UPDATE market_listings SET qty = ?, status = ? WHERE id = ?")
        .bind(left)
        .bind(if left == 0 { "sold" } else { "open" })
        .bind(id)
        .execute(&mut *tx)
        .await?;
    goods::give(&mut tx, user.id, good, qty).await?;
    settle_sale(&mut tx, l.seller_id, &user.username, good, qty, unit.max(1)).await?;
    let out = done(&mut tx, user.id, format!("Comprato: {}", good.name())).await?;
    tx.commit().await?;
    crate::achievements::record(
        &s.db,
        user.id,
        &[("market_bought", 1), ("coins_spent", total)],
    )
    .await;
    if let Some(seller) = l.seller_id {
        crate::achievements::record(&s.db, seller, &[]).await;
    }
    Ok(out)
}

#[derive(Deserialize)]
pub struct Bid {
    amount: i64,
}

pub async fn bid(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(r): Json<Bid>,
) -> ApiResult<Json<Done>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let l = open_listing(&mut tx, id).await?;
    if !l.auction {
        return Err(ApiError::bad_request("non è un'asta"));
    }
    if l.seller_id == Some(user.id) {
        return Err(ApiError::bad_request("è una tua asta"));
    }
    if l.bidder_id == Some(user.id) {
        return Err(ApiError::conflict("la tua offerta è già la più alta"));
    }
    if r.amount < l.next_bid() || r.amount > MAX_PRICE {
        return Err(ApiError::conflict(format!(
            "offerta minima: {} monete",
            l.next_bid()
        )));
    }
    if !goods::spend(&mut tx, user.id, r.amount).await? {
        return Err(ApiError::conflict("monete insufficienti"));
    }
    place_bid(&mut tx, &l, Some(user.id), None, r.amount).await?;
    let out = done(&mut tx, user.id, format!("Offerta di {} monete", r.amount)).await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("market_bids", 1)]).await;
    Ok(out)
}

/// Registra un'offerta già pagata e rimborsa quella superata.
pub async fn place_bid(
    conn: &mut SqliteConnection,
    l: &Listing,
    account: Option<i64>,
    ai: Option<&str>,
    amount: i64,
) -> sqlx::Result<()> {
    refund_bidder(conn, l, "Offerta superata").await?;
    let ends = l.ends_at.max(now() + SNIPE_SECS);
    sqlx::query(
        "UPDATE market_listings SET bid = ?, bidder_id = ?, bidder_ai = ?, bids = bids + 1, ends_at = ? WHERE id = ?",
    )
    .bind(amount)
    .bind(account)
    .bind(ai)
    .bind(ends)
    .bind(l.id)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn cancel(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Done>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let l = open_listing(&mut tx, id).await?;
    if l.seller_id != Some(user.id) {
        return Err(ApiError::not_found("non è una tua inserzione"));
    }
    if l.bid.is_some() {
        return Err(ApiError::conflict("c'è già un'offerta: l'asta va avanti"));
    }
    sqlx::query("UPDATE market_listings SET status = 'cancelled' WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if let Some(g) = l.good() {
        goods::give(&mut tx, user.id, g, l.qty).await?;
    }
    let out = done(&mut tx, user.id, "Inserzione ritirata".into()).await?;
    tx.commit().await?;
    Ok(out)
}

/// Chiude aste, inserzioni e richieste scadute.
pub async fn settle(conn: &mut SqliteConnection) -> sqlx::Result<usize> {
    let due: Vec<Listing> =
        sqlx::query_as("SELECT * FROM market_listings WHERE status = 'open' AND ends_at <= ?")
            .bind(now())
            .fetch_all(&mut *conn)
            .await?;
    let mut n = due.len();
    for l in due {
        let Some(good) = l.good() else { continue };
        let sold = l.auction && l.bid.is_some();
        sqlx::query("UPDATE market_listings SET status = ? WHERE id = ?")
            .bind(if sold { "sold" } else { "expired" })
            .bind(l.id)
            .execute(&mut *conn)
            .await?;
        if sold {
            let amount = l.bid.unwrap();
            let buyer = match (l.bidder_id, &l.bidder_ai) {
                (Some(b), _) => {
                    goods::send_mail(
                        conn,
                        b,
                        &format!("Asta vinta: {}", good.name()),
                        &format!("Tuo per {amount} monete."),
                        0,
                        &[(good, l.qty)],
                    )
                    .await?;
                    crate::achievements::bump(conn, b, "auctions_won", 1).await?;
                    crate::achievements::bump(conn, b, "coins_spent", amount).await?;
                    username(conn, b).await?
                }
                (None, Some(m)) => merchants::find(m).map_or("un mercante", |m| m.name).into(),
                _ => "?".into(),
            };
            settle_sale(
                conn,
                l.seller_id,
                &buyer,
                good,
                l.qty,
                (amount / l.qty.max(1)).max(1),
            )
            .await?;
        } else if let Some(id) = l.seller_id {
            goods::send_mail(
                conn,
                id,
                &format!("Non venduto: {}", good.name()),
                "Il tempo è scaduto senza compratori.",
                0,
                &[(good, l.qty)],
            )
            .await?;
        }
    }
    let orders: Vec<(i64, i64, i64, i64, String)> = sqlx::query_as(
        "SELECT id, account_id, qty, price, want FROM market_orders WHERE status = 'open' AND ends_at <= ?",
    )
    .bind(now())
    .fetch_all(&mut *conn)
    .await?;
    n += orders.len();
    for (id, account, qty, price, want) in orders {
        sqlx::query("UPDATE market_orders SET status = 'expired' WHERE id = ?")
            .bind(id)
            .execute(&mut *conn)
            .await?;
        let what = Want::parse(&want).map_or(want, |w| w.text());
        goods::send_mail(
            conn,
            account,
            &format!("Richiesta scaduta: {what}"),
            "Le monete non spese sono tornate.",
            qty * price,
            &[],
        )
        .await?;
    }
    Ok(n)
}

// ------------------------------------------------------------------ richieste d'acquisto

async fn orders_view(
    conn: &mut SqliteConnection,
    me: i64,
    only_mine: bool,
) -> sqlx::Result<Vec<OrderView>> {
    let rows: Vec<(i64, i64, String, i64, i64, i64)> = sqlx::query_as(
        "SELECT id, account_id, want, qty, price, ends_at FROM market_orders
         WHERE status = 'open' ORDER BY id DESC LIMIT 200",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut have: Vec<Good> = sqlx::query_scalar::<_, String>(
        "SELECT item FROM inventory WHERE account_id = ? AND qty > 0",
    )
    .bind(me)
    .fetch_all(&mut *conn)
    .await?
    .iter()
    .filter_map(|k| Good::from_key(k))
    .collect();
    have.extend(
        crate::craft::materials(conn, me)
            .await?
            .into_iter()
            .filter(|(_, n)| *n > 0)
            .map(|(m, _)| Good::Material(m)),
    );
    let mut out = Vec::new();
    for (id, account, want, qty, price, ends) in rows {
        if only_mine != (account == me) {
            continue;
        }
        let Some(w) = Want::parse(&want) else {
            continue;
        };
        out.push(OrderView {
            id,
            buyer: username(conn, account).await?,
            mine: account == me,
            text: w.text(),
            icon: w.icon(),
            qty,
            price,
            seconds_left: (ends - now()).max(0),
            matches: have
                .iter()
                .filter(|g| !only_mine && w.accepts(g))
                .take(8)
                .map(Good::info)
                .collect(),
            want,
        });
    }
    Ok(out)
}

pub async fn orders(State(s): State<AppState>, user: AuthUser) -> ApiResult<Json<Vec<OrderView>>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    settle(&mut tx).await?;
    let v = orders_view(&mut tx, user.id, false).await?;
    tx.commit().await?;
    Ok(Json(v))
}

#[derive(Deserialize)]
pub struct NewOrder {
    want: String,
    #[serde(default = "one")]
    qty: i64,
    price: i64,
    #[serde(default = "day")]
    hours: i64,
}

pub async fn order(
    State(s): State<AppState>,
    user: AuthUser,
    Json(r): Json<NewOrder>,
) -> ApiResult<Json<Done>> {
    let want = Want::parse(&r.want).ok_or_else(|| ApiError::bad_request("richiesta non valida"))?;
    if !HOURS.contains(&r.hours)
        || !(1..=MAX_PRICE).contains(&r.price)
        || !(1..=999).contains(&r.qty)
    {
        return Err(ApiError::bad_request(
            "prezzo, quantità o durata non validi",
        ));
    }
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let open: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM market_orders WHERE account_id = ? AND status = 'open'",
    )
    .bind(user.id)
    .fetch_one(&mut *tx)
    .await?;
    if open >= MAX_ORDERS {
        return Err(ApiError::conflict(format!(
            "massimo {MAX_ORDERS} richieste aperte"
        )));
    }
    if !goods::spend(&mut tx, user.id, r.qty * r.price).await? {
        return Err(ApiError::conflict("monete insufficienti"));
    }
    sqlx::query(
        "INSERT INTO market_orders (account_id, want, qty, price, created_at, ends_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(user.id)
    .bind(&r.want)
    .bind(r.qty)
    .bind(r.price)
    .bind(now())
    .bind(now() + r.hours * 3600)
    .execute(&mut *tx)
    .await?;
    let out = done(
        &mut tx,
        user.id,
        format!("Richiesta aperta: {}", want.text()),
    )
    .await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("market_orders", 1)]).await;
    Ok(out)
}

pub async fn cancel_order(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Done>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let row: Option<(i64, i64)> = sqlx::query_as(
        "SELECT qty, price FROM market_orders WHERE id = ? AND account_id = ? AND status = 'open'",
    )
    .bind(id)
    .bind(user.id)
    .fetch_optional(&mut *tx)
    .await?;
    let (qty, price) = row.ok_or_else(|| ApiError::not_found("richiesta non trovata"))?;
    sqlx::query("UPDATE market_orders SET status = 'cancelled' WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    goods::earn(&mut tx, user.id, qty * price).await?;
    let out = done(&mut tx, user.id, "Richiesta ritirata".into()).await?;
    tx.commit().await?;
    Ok(out)
}

/// Un bene consegnato a una richiesta: lo riceve chi l'ha aperta.
pub async fn deliver(
    conn: &mut SqliteConnection,
    id: i64,
    good: Good,
    qty: i64,
    seller: Option<i64>,
) -> ApiResult<i64> {
    let row: Option<(i64, String, i64, i64)> = sqlx::query_as(
        "SELECT account_id, want, qty, price FROM market_orders
         WHERE id = ? AND status = 'open' AND ends_at > ?",
    )
    .bind(id)
    .bind(now())
    .fetch_optional(&mut *conn)
    .await?;
    let (buyer, want, left, price) =
        row.ok_or_else(|| ApiError::not_found("richiesta conclusa o inesistente"))?;
    if Some(buyer) == seller {
        return Err(ApiError::bad_request("è una tua richiesta"));
    }
    let want = Want::parse(&want).ok_or_else(|| ApiError::internal("richiesta illeggibile"))?;
    if !want.accepts(&good) || qty < 1 || qty > left {
        return Err(ApiError::bad_request("il bene non soddisfa la richiesta"));
    }
    sqlx::query("UPDATE market_orders SET qty = ?, status = ? WHERE id = ?")
        .bind(left - qty)
        .bind(if left == qty { "filled" } else { "open" })
        .bind(id)
        .execute(&mut *conn)
        .await?;
    goods::send_mail(
        conn,
        buyer,
        &format!("Consegna: {}", good.name()),
        "La tua richiesta d'acquisto ha trovato un venditore.",
        0,
        &[(good, qty)],
    )
    .await?;
    let name = username(conn, buyer).await?;
    settle_sale(conn, seller, &name, good, qty, price).await?;
    Ok(price * qty)
}

#[derive(Deserialize)]
pub struct Fill {
    good: String,
    #[serde(default = "one")]
    qty: i64,
}

pub async fn fill_order(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(r): Json<Fill>,
) -> ApiResult<Json<Done>> {
    let good = parse_good(&r.good)?;
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    deliver(&mut tx, id, good, r.qty, Some(user.id)).await?;
    if !goods::take(&mut tx, user.id, good, r.qty).await? {
        return Err(ApiError::conflict("non possiedi quel bene"));
    }
    let out = done(
        &mut tx,
        user.id,
        format!("{} consegnato: il pagamento è nella posta", good.name()),
    )
    .await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("orders_filled", 1)]).await;
    Ok(out)
}

// ------------------------------------------------------------------ posta

#[derive(Serialize)]
pub struct MailView {
    id: i64,
    subject: String,
    body: String,
    coins: i64,
    goods: Vec<(GoodInfo, i64)>,
    at: i64,
}

fn mail_goods(json: &str) -> Vec<(Good, i64)> {
    serde_json::from_str::<Vec<(String, i64)>>(json)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(k, n)| Good::from_key(&k).map(|g| (g, n)))
        .collect()
}

pub async fn mail(State(s): State<AppState>, user: AuthUser) -> ApiResult<Json<Vec<MailView>>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    settle(&mut tx).await?;
    let rows: Vec<(i64, String, String, i64, String, i64)> = sqlx::query_as(
        "SELECT id, subject, body, coins, goods, created_at FROM mail
         WHERE account_id = ? AND claimed_at IS NULL ORDER BY id DESC LIMIT 100",
    )
    .bind(user.id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(
        rows.into_iter()
            .map(|(id, subject, body, coins, goods, at)| MailView {
                id,
                subject,
                body,
                coins,
                goods: mail_goods(&goods)
                    .into_iter()
                    .map(|(g, n)| (g.info(), n))
                    .collect(),
                at,
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct Claim {
    /// Lettere da ritirare; vuoto = tutte.
    #[serde(default)]
    ids: Vec<i64>,
}

pub async fn claim(
    State(s): State<AppState>,
    user: AuthUser,
    Json(r): Json<Claim>,
) -> ApiResult<Json<Done>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let rows: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT id, coins, goods FROM mail WHERE account_id = ? AND claimed_at IS NULL",
    )
    .bind(user.id)
    .fetch_all(&mut *tx)
    .await?;
    let (mut n, mut money) = (0, 0);
    for (id, coins, goods_json) in rows {
        if !r.ids.is_empty() && !r.ids.contains(&id) {
            continue;
        }
        sqlx::query("UPDATE mail SET claimed_at = ? WHERE id = ?")
            .bind(now())
            .bind(id)
            .execute(&mut *tx)
            .await?;
        goods::earn(&mut tx, user.id, coins).await?;
        for (g, k) in mail_goods(&goods_json) {
            goods::give(&mut tx, user.id, g, k).await?;
        }
        n += 1;
        money += coins;
    }
    let text = match (n, money) {
        (0, _) => "Niente da ritirare".to_string(),
        (_, 0) => format!("Ritirate {n} lettere"),
        _ => format!("Ritirate {n} lettere e {money} monete"),
    };
    let out = done(&mut tx, user.id, text).await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[]).await;
    Ok(out)
}
