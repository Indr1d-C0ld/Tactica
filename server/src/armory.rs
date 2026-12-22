//! Cataloghi, inventario, negozio, equipaggiamento e cambio di classe.

use axum::Json;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};
use tactica_core::ability::AbilityId;
use tactica_core::class::{Class, Stats};
use tactica_core::gear::{ItemRef, stats_text};
use tactica_core::item::{ItemId, validate_loadout};
use tactica_core::job;

use crate::AppState;
use crate::auth::AuthUser;
use crate::db::{self, RosterUnit, items_json};
use crate::error::{ApiError, ApiResult};

#[derive(Serialize)]
pub struct AbilityInfo {
    key: &'static str,
    name: &'static str,
    kind: &'static str,
    element: Option<&'static str>,
    power: i32,
    mp_cost: i32,
    range: (i32, i32),
    aoe: i32,
    master_rp: i32,
    taught_by: Vec<&'static str>,
    /// Descrizione dello status inflitto, es. "Veleno 80% per 4 turni".
    status: Option<String>,
    cleanse: bool,
    /// Che cosa fa, in una riga, e dove arriva.
    text: String,
    reach: String,
}

fn ability_info(a: AbilityId) -> AbilityInfo {
    use tactica_core::ability::Kind;
    let d = a.def();
    AbilityInfo {
        key: d.key,
        name: d.name,
        kind: match d.kind {
            Kind::Physical => "fisica",
            Kind::Magic => "magica",
            Kind::Heal => "cura",
            Kind::Support => "supporto",
        },
        status: d
            .effect
            .map(|e| format!("{} {}% per {} turni", e.status.name(), e.chance, e.duration)),
        cleanse: d.cleanse,
        text: a.describe(),
        reach: a.reach_text(),
        element: d.element.map(|e| e.name()),
        power: d.power,
        mp_cost: d.mp_cost,
        range: (d.range_min, d.range_max),
        aoe: d.aoe,
        master_rp: d.master_rp,
        taught_by: ItemId::ALL
            .into_iter()
            .filter(|i| i.def().teaches == Some(a))
            .map(ItemId::key)
            .collect(),
    }
}

#[derive(Serialize)]
pub struct ClassInfo {
    key: &'static str,
    name: &'static str,
    base: bool,
    requirement: String,
    stats_lv1: Stats,
    innate: Vec<AbilityInfo>,
    learnable: Vec<AbilityInfo>,
    /// Sei talenti: tre livelli, due strade ciascuno.
    talents: Vec<TalentInfo>,
    /// Reazione insegnata al grado 4.
    reflex: crate::db::Named,
    /// Dono permanente del grado 10.
    legacy: String,
}

#[derive(Serialize)]
pub struct TalentInfo {
    /// 1, 2 o 3.
    tier: u8,
    /// 1 o 2.
    branch: u8,
    /// Grado che lo apre.
    rank: i32,
    name: &'static str,
    desc: String,
}

pub async fn classes() -> Json<Vec<ClassInfo>> {
    Json(
        Class::ALL
            .into_iter()
            .map(|c| ClassInfo {
                key: c.key(),
                name: c.name(),
                base: c.is_base(),
                requirement: c.requirement_text(),
                stats_lv1: c.stats_at(1),
                innate: std::iter::once(AbilityId::Strike)
                    .chain(c.innate().iter().copied())
                    .map(ability_info)
                    .collect(),
                learnable: c.learnable().iter().copied().map(ability_info).collect(),
                talents: job::talents_of(c)
                    .iter()
                    .map(|t| TalentInfo {
                        tier: t.tier + 1,
                        branch: t.branch + 1,
                        rank: job::TALENT_RANKS[t.tier as usize],
                        name: t.name,
                        desc: t.describe(),
                    })
                    .collect(),
                reflex: crate::db::Named::reflex(job::Reflex::of(c)),
                legacy: stats_text(&job::legacy(c)),
            })
            .collect(),
    )
}

#[derive(Serialize)]
pub struct ItemInfo {
    key: String,
    name: String,
    /// Nome dello slot in italiano ("arma", "copricapo"...).
    slot: &'static str,
    slot_key: &'static str,
    classes: Vec<&'static str>,
    bonus: Stats,
    teaches: Option<&'static str>,
    price: i32,
    in_shop: bool,
    rarity: &'static str,
    rarity_name: &'static str,
    /// Che cos'è, quando il nome è proprio ("spada di ferro runico").
    kind: Option<String>,
    /// Livello del materiale (0-5).
    tier: u8,
    /// Affissi, gemme, completo, maledizione ed effetti descritti in italiano.
    effects: Vec<String>,
    /// Codice del completo, se ne fa parte.
    set: Option<&'static str>,
    /// Tempra, incavi e gemme montate (icone).
    plus: u8,
    sockets: u8,
    gems: Vec<String>,
    cursed: bool,
    /// Nome dell'icona (base dell'oggetto o leggendario).
    icon: String,
    lore: Option<&'static str>,
}

pub fn item_info(i: ItemRef) -> ItemInfo {
    let gear = i.gear();
    let classes = i.classes();
    ItemInfo {
        key: i.key(),
        name: i.name(),
        slot: i.slot().name(),
        slot_key: i.slot().key(),
        classes: if classes.is_empty() {
            Class::ALL.iter().map(|c| c.key()).collect()
        } else {
            classes.iter().map(|c| c.key()).collect()
        },
        bonus: i.bonus(),
        teaches: i.teaches().map(AbilityId::key),
        price: i.price(),
        in_shop: matches!(i, ItemRef::Fixed(f) if f.def().in_shop)
            || SHOP_CONSUMABLES.contains(&i.key().as_str()),
        rarity: i.rarity().key(),
        rarity_name: i.rarity().name(),
        kind: i.kind_name(),
        tier: i.tier(),
        effects: i.details(),
        set: i.set().map(|s| s.code),
        plus: gear.map_or(0, |g| g.plus),
        sockets: gear.map_or(0, |g| g.sockets),
        gems: gear.map_or(Vec::new(), |g| {
            g.gems().iter().map(|x| ItemRef::Gem(*x).icon()).collect()
        }),
        cursed: gear.is_some_and(|g| g.flaw().is_some()),
        icon: i.icon(),
        lore: i.lore(),
    }
}

/// Consumabili in vendita al negozio (qualità I).
pub const SHOP_CONSUMABLES: [&str; 5] = [
    "c.pozione.0",
    "c.etere.0",
    "c.rimedio.0",
    "c.bomba.0",
    "c.p_cura.0",
];

pub async fn items() -> Json<Vec<ItemInfo>> {
    Json(
        ItemId::ALL
            .into_iter()
            .map(ItemRef::from)
            .chain(SHOP_CONSUMABLES.iter().filter_map(|k| ItemRef::from_key(k)))
            .map(item_info)
            .collect(),
    )
}

#[derive(Serialize)]
pub struct Owned {
    #[serde(flatten)]
    info: ItemInfo,
    qty: i64,
}

#[derive(Serialize)]
pub struct Inventory {
    coins: i64,
    items: Vec<Owned>,
}

async fn load_inventory(s: &AppState, account: i64) -> ApiResult<Inventory> {
    let coins = sqlx::query_scalar("SELECT coins FROM accounts WHERE id = ?")
        .bind(account)
        .fetch_one(&s.db)
        .await?;
    let items = db::inventory(&s.db, account)
        .await?
        .into_iter()
        .filter_map(|(key, qty)| {
            ItemRef::from_key(&key).map(|i| Owned {
                info: item_info(i),
                qty,
            })
        })
        .collect();
    Ok(Inventory { coins, items })
}

pub async fn inventory(State(s): State<AppState>, user: AuthUser) -> ApiResult<Json<Inventory>> {
    Ok(Json(load_inventory(&s, user.id).await?))
}

#[derive(Deserialize)]
pub struct Trade {
    item: String,
}

fn parse_item(key: &str) -> ApiResult<ItemRef> {
    ItemRef::from_key(key)
        .ok_or_else(|| ApiError::bad_request(format!("oggetto sconosciuto: {key}")))
}

pub async fn buy(
    State(s): State<AppState>,
    user: AuthUser,
    Json(t): Json<Trade>,
) -> ApiResult<Json<Inventory>> {
    let item = parse_item(&t.item)?;
    let on_sale = match item {
        ItemRef::Fixed(f) => f.def().in_shop,
        _ => SHOP_CONSUMABLES.contains(&item.key().as_str()),
    };
    if !on_sale {
        return Err(ApiError::bad_request("oggetto non in vendita"));
    }
    let price = item.price();
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let paid = sqlx::query("UPDATE accounts SET coins = coins - ? WHERE id = ? AND coins >= ?")
        .bind(price as i64)
        .bind(user.id)
        .bind(price as i64)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if paid == 0 {
        return Err(ApiError::conflict("monete insufficienti"));
    }
    db::add_item(&mut tx, user.id, item, 1).await?;
    tx.commit().await?;
    crate::achievements::record(
        &s.db,
        user.id,
        &[("bought", 1), ("coins_spent", item.price() as i64)],
    )
    .await;
    Ok(Json(load_inventory(&s, user.id).await?))
}

pub async fn sell(
    State(s): State<AppState>,
    user: AuthUser,
    Json(t): Json<Trade>,
) -> ApiResult<Json<Inventory>> {
    let item = parse_item(&t.item)?;
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    if !db::take_item(&mut tx, user.id, item).await? {
        return Err(ApiError::conflict("oggetto non posseduto (o equipaggiato)"));
    }
    sqlx::query("UPDATE accounts SET coins = coins + ? WHERE id = ?")
        .bind(item.price() as i64 / 2)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("sold", 1)]).await;
    Ok(Json(load_inventory(&s, user.id).await?))
}

pub fn ensure_idle(s: &AppState, account: i64) -> ApiResult<()> {
    if s.busy.lock().unwrap().contains(&account) {
        return Err(ApiError::conflict("non durante una partita"));
    }
    Ok(())
}

pub async fn owned_unit(s: &AppState, account: i64, id: i64) -> ApiResult<RosterUnit> {
    db::roster_unit(&s.db, account, id)
        .await?
        .ok_or_else(|| ApiError::not_found("unità non trovata"))
}

#[derive(Deserialize)]
pub struct Equip {
    /// Configurazione completa desiderata (chiavi oggetto, max una per slot).
    items: Vec<String>,
}

/// Sostituisce l'equipaggiamento: i vecchi oggetti tornano nell'inventario,
/// i nuovi ne vengono prelevati. Tutto o niente.
pub async fn equip(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(e): Json<Equip>,
) -> ApiResult<Json<RosterUnit>> {
    ensure_idle(&s, user.id)?;
    let unit = owned_unit(&s, user.id, id).await?;
    let wanted = e
        .items
        .iter()
        .map(|k| parse_item(k))
        .collect::<ApiResult<Vec<_>>>()?;
    validate_loadout(unit.class(), &wanted)
        .map_err(|err| ApiError::bad_request(err.to_string()))?;

    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    for old in unit.items() {
        db::add_item(&mut tx, user.id, old, 1).await?;
    }
    for &new in &wanted {
        if !db::take_item(&mut tx, user.id, new).await? {
            return Err(ApiError::conflict(format!("non possiedi {}", new.name())));
        }
    }
    sqlx::query("UPDATE roster SET equipment = ? WHERE id = ? AND account_id = ?")
        .bind(items_json(&wanted))
        .bind(id)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(owned_unit(&s, user.id, id).await?))
}

#[derive(Deserialize)]
pub struct ChangeClass {
    class: String,
}

/// Cambia classe se sbloccata; gli oggetti non adatti tornano nell'inventario.
pub async fn change_class(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(c): Json<ChangeClass>,
) -> ApiResult<Json<RosterUnit>> {
    ensure_idle(&s, user.id)?;
    let unit = owned_unit(&s, user.id, id).await?;
    let class =
        Class::from_key(&c.class).ok_or_else(|| ApiError::bad_request("classe sconosciuta"))?;
    if !class.unlocked_for(unit.level as i32, &unit.mastered()) {
        return Err(ApiError::new(
            axum::http::StatusCode::FORBIDDEN,
            format!("{} richiede: {}", class.name(), class.requirement_text()),
        ));
    }
    let (keep, drop): (Vec<ItemRef>, Vec<ItemRef>) =
        unit.items().into_iter().partition(|i| i.usable_by(class));
    // La borsa si adatta alla nuova classe: i consumabili in più tornano nell'inventario.
    let mut bag = unit.bag_items();
    let extra = bag.split_off(bag.len().min(tactica_core::consumable::bag_slots(class)));
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    for i in drop.into_iter().chain(extra) {
        db::add_item(&mut tx, user.id, i, 1).await?;
    }
    sqlx::query(
        "UPDATE roster SET class = ?, equipment = ?, bag = ? WHERE id = ? AND account_id = ?",
    )
    .bind(class.key())
    .bind(items_json(&keep))
    .bind(items_json(&bag))
    .bind(id)
    .bind(user.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[]).await;
    Ok(Json(owned_unit(&s, user.id, id).await?))
}

#[derive(Deserialize)]
pub struct SetBag {
    /// Consumabili da portare in battaglia (al massimo `BAG_SLOTS`).
    items: Vec<String>,
}

/// Prepara la borsa di battaglia: i consumabili di prima tornano
/// nell'inventario, i nuovi ne vengono prelevati. Tutto o niente.
pub async fn set_bag(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(b): Json<SetBag>,
) -> ApiResult<Json<RosterUnit>> {
    ensure_idle(&s, user.id)?;
    let unit = owned_unit(&s, user.id, id).await?;
    let slots = tactica_core::consumable::bag_slots(unit.class());
    let wanted = b
        .items
        .iter()
        .map(|k| parse_item(k))
        .collect::<ApiResult<Vec<_>>>()?;
    if wanted.len() > slots {
        return Err(ApiError::bad_request(format!(
            "la borsa di questa classe contiene al massimo {slots} consumabili"
        )));
    }
    if let Some(bad) = wanted.iter().find(|i| i.consumable().is_none()) {
        return Err(ApiError::bad_request(format!(
            "{} non è un consumabile",
            bad.name()
        )));
    }
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    for old in unit.bag_items() {
        db::add_item(&mut tx, user.id, old, 1).await?;
    }
    for &new in &wanted {
        if !db::take_item(&mut tx, user.id, new).await? {
            return Err(ApiError::conflict(format!("non possiedi {}", new.name())));
        }
    }
    sqlx::query("UPDATE roster SET bag = ? WHERE id = ? AND account_id = ?")
        .bind(items_json(&wanted))
        .bind(id)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(owned_unit(&s, user.id, id).await?))
}
