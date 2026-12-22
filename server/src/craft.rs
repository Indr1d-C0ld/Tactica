//! Bottega: materiali, smantellamento, lavorazioni su un pezzo (raffinare,
//! incantare, temprare, incastonare, corrompere...), gemme, trasmutazione,
//! progetti del fabbro e alchimia. Le regole sono in `tactica_core::craft`; qui
//! si paga, si tira il dado e si tiene il conto dell'esperienza di mestiere.

use axum::Json;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;
use tactica_core::ability::Element;
use tactica_core::craft::{
    self, Bundle, Cost, Craft, MAX_BREW_TIER, Material, Op, RECIPES, Verdict,
};
use tactica_core::gear::{BASES, Gear, ItemRef, Rarity, base_index};
use tactica_core::gem::{Gem, RUNE_WORDS};
use tactica_core::rng::Rng;
use tactica_core::sets::SETS;

use crate::AppState;
use crate::armory::{ItemInfo, item_info};
use crate::auth::AuthUser;
use crate::db;
use crate::error::{ApiError, ApiResult};
use crate::goods;

#[derive(Serialize)]
pub struct MaterialView {
    key: &'static str,
    name: &'static str,
    qty: i64,
    price: i32,
}

pub fn material_view(m: Material, qty: i64) -> MaterialView {
    MaterialView {
        key: m.key(),
        name: m.name(),
        qty,
        price: m.price(),
    }
}

pub fn bundle_view(b: &Bundle) -> Vec<MaterialView> {
    b.iter().map(|&(m, n)| material_view(m, n as i64)).collect()
}

#[derive(Serialize)]
pub struct CostView {
    materials: Vec<MaterialView>,
    coins: i32,
}

fn cost_view(c: &Cost) -> CostView {
    CostView {
        materials: bundle_view(&c.materials),
        coins: c.coins,
    }
}

#[derive(Serialize)]
pub struct RecipeView {
    code: &'static str,
    /// Per ogni qualità alla portata dell'alchimista: prodotto e costo.
    tiers: Vec<(ItemInfo, CostView)>,
}

#[derive(Serialize)]
pub struct CraftView {
    key: &'static str,
    name: &'static str,
    perk: &'static str,
    level: i32,
    xp: i64,
    /// Esperienza totale del livello attuale e del prossimo (`None` al massimo).
    from: i32,
    next: Option<i32>,
}

#[derive(Serialize)]
pub struct BlueprintView {
    code: &'static str,
    name: &'static str,
    slot: &'static str,
    classes: Vec<&'static str>,
    /// Nome del materiale per ogni livello possibile.
    tiers: Vec<&'static str>,
}

#[derive(Serialize)]
pub struct Workshop {
    coins: i64,
    materials: Vec<MaterialView>,
    crafts: Vec<CraftView>,
    recipes: Vec<RecipeView>,
    blueprints: Vec<BlueprintView>,
    /// Rarità possibili per i progetti, con il nome.
    blueprint_rarities: Vec<(&'static str, &'static str)>,
    essences: Vec<(&'static str, &'static str)>,
}

pub async fn materials(
    conn: &mut SqliteConnection,
    account: i64,
) -> sqlx::Result<Vec<(Material, i64)>> {
    let rows: Vec<(String, i64)> =
        sqlx::query_as("SELECT material, qty FROM materials WHERE account_id = ?")
            .bind(account)
            .fetch_all(&mut *conn)
            .await?;
    Ok(Material::ALL
        .into_iter()
        .map(|m| {
            let q = rows.iter().find(|r| r.0 == m.key()).map_or(0, |r| r.1);
            (m, q)
        })
        .collect())
}

pub async fn add_materials(
    conn: &mut SqliteConnection,
    account: i64,
    b: &Bundle,
) -> sqlx::Result<()> {
    for &(m, n) in b {
        sqlx::query(
            "INSERT INTO materials (account_id, material, qty) VALUES (?, ?, ?)
             ON CONFLICT(account_id, material) DO UPDATE SET qty = qty + excluded.qty",
        )
        .bind(account)
        .bind(m.key())
        .bind(n as i64)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Paga un costo (materiali e monete); `false` se non basta.
async fn pay(conn: &mut SqliteConnection, account: i64, c: &Cost) -> sqlx::Result<bool> {
    for &(m, n) in &c.materials {
        if !goods::take(conn, account, goods::Good::Material(m), n as i64).await? {
            return Ok(false);
        }
    }
    goods::spend(conn, account, c.coins as i64).await
}

// ------------------------------------------------------------------ mestieri

async fn craft_xp(conn: &mut SqliteConnection, account: i64, c: Craft) -> sqlx::Result<i64> {
    Ok(
        sqlx::query_scalar("SELECT xp FROM crafts WHERE account_id = ? AND craft = ?")
            .bind(account)
            .bind(c.key())
            .fetch_optional(conn)
            .await?
            .unwrap_or(0),
    )
}

pub async fn craft_level(conn: &mut SqliteConnection, account: i64, c: Craft) -> sqlx::Result<i32> {
    Ok(craft::craft_level(craft_xp(conn, account, c).await? as i32))
}

/// Aggiunge esperienza a un mestiere; restituisce il nuovo livello se è salito.
async fn practice(
    conn: &mut SqliteConnection,
    account: i64,
    c: Craft,
    xp: i32,
) -> sqlx::Result<Option<i32>> {
    let before = craft_level(conn, account, c).await?;
    sqlx::query(
        "INSERT INTO crafts (account_id, craft, xp) VALUES (?, ?, ?)
         ON CONFLICT(account_id, craft) DO UPDATE SET xp = xp + excluded.xp",
    )
    .bind(account)
    .bind(c.key())
    .bind(xp)
    .execute(&mut *conn)
    .await?;
    let after = craft_level(conn, account, c).await?;
    crate::achievements::peak(
        conn,
        account,
        &format!("craft_level:{}", c.key()),
        after as i64,
    )
    .await?;
    crate::achievements::peak(conn, account, "craft_level", after as i64).await?;
    Ok((after > before).then_some(after))
}

async fn workshop(s: &AppState, account: i64) -> ApiResult<Workshop> {
    let mut conn = s.db.acquire().await?;
    let coins = goods::coins(&mut conn, account).await?;
    let mats = materials(&mut conn, account).await?;
    let mut crafts = Vec::new();
    for c in Craft::ALL {
        let xp = craft_xp(&mut conn, account, c).await?;
        let level = craft::craft_level(xp as i32);
        crafts.push(CraftView {
            key: c.key(),
            name: c.name(),
            perk: c.perk(),
            level,
            xp,
            from: craft::craft_xp_for(level),
            next: (level < craft::MAX_CRAFT_LEVEL).then(|| craft::craft_xp_for(level + 1)),
        });
    }
    let level = |c: Craft| {
        crafts
            .iter()
            .find(|x| x.key == c.key())
            .map_or(1, |x| x.level)
    };
    let (smith, alchemist) = (level(Craft::Smith), level(Craft::Alchemist));
    let top = craft::blueprint_tier(smith) as usize;
    Ok(Workshop {
        coins,
        materials: mats.into_iter().map(|(m, q)| material_view(m, q)).collect(),
        recipes: RECIPES
            .iter()
            .map(|r| RecipeView {
                code: r.code,
                tiers: (0..=craft::brew_tier(alchemist))
                    .filter_map(|t| {
                        r.product(t)
                            .map(|p| (item_info(p), cost_view(&r.cost(t).for_level(alchemist))))
                    })
                    .collect(),
            })
            .collect(),
        blueprints: BASES
            .iter()
            .enumerate()
            .map(|(i, b)| BlueprintView {
                code: b.code,
                name: b.noun,
                slot: b.slot.key(),
                classes: craft::wearers(i as u8)
                    .into_iter()
                    .map(|c| c.key())
                    .collect(),
                tiers: b.family.materials()[..=top].to_vec(),
            })
            .collect(),
        blueprint_rarities: Rarity::ALL
            .into_iter()
            .filter(|r| *r <= craft::blueprint_rarity(smith))
            .map(|r| (r.key(), r.name()))
            .collect(),
        essences: Element::ALL
            .into_iter()
            .map(|e| (e.key(), e.name()))
            .collect(),
        crafts,
    })
}

pub async fn view(State(s): State<AppState>, user: AuthUser) -> ApiResult<Json<Workshop>> {
    Ok(Json(workshop(&s, user.id).await?))
}

// ------------------------------------------------------------------ lavorazioni

fn parse(key: &str) -> ApiResult<ItemRef> {
    ItemRef::from_key(key)
        .ok_or_else(|| ApiError::bad_request(format!("oggetto sconosciuto: {key}")))
}

fn parse_gear(key: &str) -> ApiResult<Gear> {
    parse(key)?
        .gear()
        .ok_or_else(|| ApiError::bad_request("questo oggetto non si può lavorare"))
}

/// Lavorazione dal nome e dall'argomento: posizione dell'affisso, chiave della
/// gemma, codice del completo, "brace" per la tempra protetta.
fn parse_op(op: &str, arg: &str) -> Option<Op> {
    Some(match op {
        "refine" => Op::Refine,
        "enchant" => Op::Enchant,
        "temper" => Op::Temper {
            protect: arg == "brace",
        },
        "reforge" => Op::Reforge(arg.parse().ok()?),
        "hone" => Op::Hone(arg.parse().ok()?),
        "drill" => Op::Drill,
        "socket" => Op::Socket(Gem::from_key(arg)?),
        "extract" => Op::Extract,
        "polish" => Op::Polish,
        "purify" => Op::Purify,
        "corrupt" => Op::Corrupt,
        "crest" => Op::Crest(tactica_core::sets::set_index(arg)?),
        "awaken" => Op::Awaken,
        _ => return None,
    })
}

#[derive(Serialize)]
pub struct OpView {
    op: &'static str,
    arg: String,
    name: String,
    desc: String,
    craft: &'static str,
    craft_name: &'static str,
    /// Costo, se si può fare.
    cost: Option<CostView>,
    /// Ho tutto quello che serve.
    affordable: bool,
    /// Perché non si può fare.
    blocked: Option<&'static str>,
    /// Probabilità di riuscita (%), se non è certa.
    chance: Option<i32>,
    /// Com'è l'oggetto dopo, quando il risultato è certo.
    preview: Option<ItemInfo>,
}

#[derive(Serialize)]
pub struct Bench {
    item: ItemInfo,
    ops: Vec<OpView>,
}

#[derive(Deserialize)]
pub struct ItemQuery {
    item: String,
}

/// Tutto quello che si può fare a un oggetto, con costi, rischi e anteprime.
pub async fn bench(
    State(s): State<AppState>,
    user: AuthUser,
    Query(q): Query<ItemQuery>,
) -> ApiResult<Json<Bench>> {
    let g = parse_gear(&q.item)?;
    let mut conn = s.db.acquire().await?;
    let have = materials(&mut conn, user.id).await?;
    let coins = goods::coins(&mut conn, user.id).await?;
    let mut levels = Vec::new();
    for c in Craft::ALL {
        levels.push((c, craft_level(&mut conn, user.id, c).await?));
    }
    let level = |c: Craft| levels.iter().find(|x| x.0 == c).map_or(1, |x| x.1);
    drop(conn);
    let gems: Vec<Gem> = db::inventory(&s.db, user.id)
        .await?
        .iter()
        .filter_map(|(k, _)| Gem::from_key(k))
        .collect();

    let mut list: Vec<(Op, String, Option<String>)> = vec![
        (Op::Temper { protect: false }, String::new(), None),
        (Op::Refine, String::new(), None),
        (Op::Polish, String::new(), None),
        (Op::Enchant, String::new(), None),
    ];
    if g.plus >= 5 {
        list.insert(1, (Op::Temper { protect: true }, "brace".into(), None));
    }
    // Le prime righe della scheda sono gli affissi, nell'ordine delle posizioni.
    let lines = g.details();
    for (i, label) in lines.into_iter().take(g.affix_count()).enumerate() {
        list.push((Op::Hone(i as u8), i.to_string(), Some(label.clone())));
        list.push((Op::Reforge(i as u8), i.to_string(), Some(label)));
    }
    list.push((Op::Drill, String::new(), None));
    if g.gems().len() < g.sockets as usize {
        for x in gems {
            let shine = format!("{}: {}", x.name(), x.shine(g.is_weapon()).describe());
            list.push((Op::Socket(x), x.key(), Some(shine)));
        }
    }
    if !g.gems().is_empty() {
        list.push((Op::Extract, String::new(), None));
    }
    list.push((
        if g.flaw().is_some() {
            Op::Purify
        } else {
            Op::Corrupt
        },
        String::new(),
        None,
    ));
    for (i, set) in SETS.iter().enumerate() {
        if set.bases.contains(&g.base().code) && g.rarity >= Rarity::Rare {
            list.push((
                Op::Crest(i as u8),
                set.code.to_string(),
                Some(set.name.to_string()),
            ));
        }
    }
    if g.rarity >= Rarity::Legendary {
        list.push((Op::Awaken, String::new(), None));
    }

    let ops = list
        .into_iter()
        .map(|(op, arg, label)| {
            let lv = level(op.craft());
            let cost = craft::cost(op, &g).map(|c| c.for_level(lv));
            let affordable = cost.as_ref().is_ok_and(|c| {
                coins >= c.coins as i64
                    && c.materials
                        .iter()
                        .all(|(m, n)| have.iter().any(|(h, q)| h == m && *q >= *n as i64))
            });
            let chance = match op {
                Op::Temper { .. } => Some(craft::temper_chance(g.plus, lv)),
                Op::Extract => Some(craft::extract_chance(lv)),
                Op::Corrupt => Some(100 - craft::corrupt_risk(lv)),
                _ => None,
            }
            .filter(|c| *c < 100);
            // Le lavorazioni a caso non si anticipano: il seme è finto apposta.
            let certain = !matches!(
                op,
                Op::Enchant | Op::Reforge(_) | Op::Corrupt | Op::Extract | Op::Awaken
            );
            let preview = (cost.is_ok() && certain)
                .then(|| match op {
                    Op::Temper { .. } => Some(Gear {
                        plus: g.plus + 1,
                        ..g
                    }),
                    _ => craft::work(op, g, lv, &mut Rng::new(1))
                        .ok()
                        .map(|w| w.gear),
                })
                .flatten()
                .map(|x| item_info(ItemRef::Gen(x)));
            OpView {
                op: op.key(),
                arg,
                name: match &label {
                    Some(l) => format!("{}: {l}", op.name()),
                    None => op.name().to_string(),
                },
                desc: op.describe().to_string(),
                craft: op.craft().key(),
                craft_name: op.craft().name(),
                affordable,
                blocked: cost.as_ref().err().copied(),
                cost: cost.ok().as_ref().map(cost_view),
                chance,
                preview,
            }
        })
        .collect();
    Ok(Json(Bench {
        item: item_info(ItemRef::Gen(g)),
        ops,
    }))
}

/// Un mestiere salito di livello.
#[derive(Serialize)]
pub struct LevelUp {
    craft: &'static str,
    level: i32,
}

#[derive(Serialize)]
pub struct Crafted {
    /// Oggetto prodotto (assente per lo smantellamento).
    item: Option<ItemInfo>,
    /// "done", "failed" o "worse".
    verdict: &'static str,
    message: String,
    /// Materiali ottenuti (smantellamento).
    gained: Vec<MaterialView>,
    /// Gemma recuperata (estrazione).
    gem: Option<ItemInfo>,
    level_up: Option<LevelUp>,
    workshop: Workshop,
}

fn made(item: ItemRef, message: String, level_up: Option<LevelUp>, workshop: Workshop) -> Crafted {
    Crafted {
        item: Some(item_info(item)),
        verdict: "done",
        message,
        gained: Vec::new(),
        gem: None,
        level_up,
        workshop,
    }
}

const POOR: &str = "materiali o monete insufficienti";
const MISSING: &str = "oggetto non posseduto (o equipaggiato)";

#[derive(Deserialize)]
pub struct SalvageReq {
    #[serde(default)]
    item: String,
    /// Più oggetti in una volta (ogni voce, un esemplare).
    #[serde(default)]
    items: Vec<String>,
}

/// Smantella oggetti dell'inventario (non equipaggiati).
pub async fn salvage(
    State(s): State<AppState>,
    user: AuthUser,
    Json(r): Json<SalvageReq>,
) -> ApiResult<Json<Crafted>> {
    let mut keys = r.items;
    if !r.item.is_empty() {
        keys.push(r.item);
    }
    if keys.is_empty() || keys.len() > 200 {
        return Err(ApiError::bad_request("scegli da 1 a 200 oggetti"));
    }
    let mut gained = Bundle::new();
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    for k in &keys {
        let item = parse(k)?;
        if !db::take_item(&mut tx, user.id, item).await? {
            return Err(ApiError::conflict(MISSING));
        }
        for (m, n) in craft::salvage(item) {
            craft::add(&mut gained, m, n);
        }
    }
    add_materials(&mut tx, user.id, &gained).await?;
    let up = practice(&mut tx, user.id, Craft::Smith, keys.len() as i32).await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("craft:salvage", keys.len() as i64)]).await;
    Ok(Json(Crafted {
        item: None,
        verdict: "done",
        message: if keys.len() == 1 {
            "Smantellato".into()
        } else {
            format!("Smantellati {} oggetti", keys.len())
        },
        gained: bundle_view(&gained),
        gem: None,
        level_up: up.map(|level| LevelUp {
            craft: Craft::Smith.name(),
            level,
        }),
        workshop: workshop(&s, user.id).await?,
    }))
}

#[derive(Deserialize)]
pub struct WorkReq {
    item: String,
    op: String,
    #[serde(default)]
    arg: String,
}

/// Esegue una lavorazione su un oggetto dell'inventario.
pub async fn work(
    State(s): State<AppState>,
    user: AuthUser,
    Json(r): Json<WorkReq>,
) -> ApiResult<Json<Crafted>> {
    let g = parse_gear(&r.item)?;
    let op =
        parse_op(&r.op, &r.arg).ok_or_else(|| ApiError::bad_request("lavorazione sconosciuta"))?;
    let mut rng = Rng::new(crate::game::random_seed());
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let level = craft_level(&mut tx, user.id, op.craft()).await?;
    let cost = craft::cost(op, &g)
        .map_err(ApiError::bad_request)?
        .for_level(level);
    if !db::take_item(&mut tx, user.id, ItemRef::Gen(g)).await? {
        return Err(ApiError::conflict(MISSING));
    }
    if let Op::Socket(x) = op
        && !db::take_item(&mut tx, user.id, ItemRef::Gem(x)).await?
    {
        return Err(ApiError::conflict("non possiedi quella gemma"));
    }
    if !pay(&mut tx, user.id, &cost).await? {
        return Err(ApiError::conflict(POOR));
    }
    let w = craft::work(op, g, level, &mut rng).map_err(ApiError::bad_request)?;
    let result = ItemRef::Gen(w.gear);
    db::add_item(&mut tx, user.id, result, 1).await?;
    if let Some(x) = w.gem {
        db::add_item(&mut tx, user.id, ItemRef::Gem(x), 1).await?;
    }
    let up = practice(&mut tx, user.id, op.craft(), op.xp(&g)).await?;
    // Contatori dei traguardi.
    use crate::achievements::{bump, peak};
    bump(&mut tx, user.id, &format!("craft:{}", op.key()), 1).await?;
    bump(&mut tx, user.id, "craft_works", 1).await?;
    peak(&mut tx, user.id, "best_plus", w.gear.plus as i64).await?;
    if w.verdict != Verdict::Done {
        bump(&mut tx, user.id, "craft_failures", 1).await?;
    }
    if matches!(op, Op::Socket(_)) && w.gear.rune_word().is_some() {
        bump(&mut tx, user.id, "rune_words", 1).await?;
        let word = w.gear.rune_word().unwrap().name;
        if RUNE_WORDS.iter().any(|x| x.name == word) {
            peak(&mut tx, user.id, &format!("rune:{word}"), 1).await?;
        }
    }
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[]).await;
    let message = match (op, w.verdict) {
        (Op::Temper { .. }, Verdict::Done) => format!("La tempra tiene: +{}", w.gear.plus),
        (Op::Temper { .. }, Verdict::Failed) => "La tempra non ha preso".into(),
        (Op::Temper { .. }, Verdict::Worse) => {
            format!("Il metallo ha ceduto: scende a +{}", w.gear.plus)
        }
        (Op::Extract, Verdict::Worse) => "Estratta, ma scheggiata".into(),
        (Op::Extract, Verdict::Failed) => "La gemma è andata in polvere".into(),
        (Op::Corrupt, Verdict::Worse) => "La corruzione si è mangiata un affisso".into(),
        (Op::Socket(_), _) if w.gear.rune_word().is_some() => {
            format!("Parola di rune: {}!", w.gear.rune_word().unwrap().name)
        }
        _ => "Fatto".into(),
    };
    Ok(Json(Crafted {
        item: Some(item_info(result)),
        verdict: match w.verdict {
            Verdict::Done => "done",
            Verdict::Failed => "failed",
            Verdict::Worse => "worse",
        },
        message,
        gained: Vec::new(),
        gem: w.gem.map(|x| item_info(ItemRef::Gem(x))),
        level_up: up.map(|level| LevelUp {
            craft: op.craft().name(),
            level,
        }),
        workshop: workshop(&s, user.id).await?,
    }))
}

// ------------------------------------------------------------------ gemme, trasmutazione, progetti

#[derive(Deserialize)]
pub struct FuseReq {
    gem: String,
}

/// Tre gemme uguali ne fanno una più pura.
pub async fn fuse(
    State(s): State<AppState>,
    user: AuthUser,
    Json(r): Json<FuseReq>,
) -> ApiResult<Json<Crafted>> {
    let g = Gem::from_key(&r.gem).ok_or_else(|| ApiError::bad_request("gemma sconosciuta"))?;
    let mut rng = Rng::new(crate::game::random_seed());
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let level = craft_level(&mut tx, user.id, Craft::Jeweler).await?;
    let cost = craft::fuse_cost(g)
        .ok_or_else(|| ApiError::bad_request("la gemma è già purissima"))?
        .for_level(level);
    if !goods::take(&mut tx, user.id, goods::Good::Item(ItemRef::Gem(g)), 3).await? {
        return Err(ApiError::conflict("servono tre gemme uguali"));
    }
    if !pay(&mut tx, user.id, &cost).await? {
        return Err(ApiError::conflict(POOR));
    }
    let out = craft::fuse(g, level, &mut rng).ok_or_else(|| ApiError::internal("fusione"))?;
    db::add_item(&mut tx, user.id, ItemRef::Gem(out), 1).await?;
    let up = practice(&mut tx, user.id, Craft::Jeweler, 8 * g.purity as i32).await?;
    crate::achievements::peak(&mut tx, user.id, "gem_purity", out.purity as i64).await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("craft:fuse", 1)]).await;
    let message = if out.purity > g.purity + 1 {
        "Fusione perfetta: due gradi in un colpo!".to_string()
    } else {
        format!("Ottenuta: {}", out.name())
    };
    let up = up.map(|level| LevelUp {
        craft: Craft::Jeweler.name(),
        level,
    });
    Ok(Json(made(
        ItemRef::Gem(out),
        message,
        up,
        workshop(&s, user.id).await?,
    )))
}

#[derive(Deserialize)]
pub struct TransmuteReq {
    items: Vec<String>,
}

/// Tre oggetti della stessa rarità ne fanno uno di rarità superiore.
pub async fn transmute(
    State(s): State<AppState>,
    user: AuthUser,
    Json(r): Json<TransmuteReq>,
) -> ApiResult<Json<Crafted>> {
    let items = r
        .items
        .iter()
        .map(|k| parse_gear(k))
        .collect::<ApiResult<Vec<_>>>()?;
    let mut rng = Rng::new(crate::game::random_seed());
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let level = craft_level(&mut tx, user.id, Craft::Enchanter).await?;
    let cost = craft::transmute_cost(&items)
        .map_err(ApiError::bad_request)?
        .for_level(level);
    for g in &items {
        if !db::take_item(&mut tx, user.id, ItemRef::Gen(*g)).await? {
            return Err(ApiError::conflict(MISSING));
        }
    }
    if !pay(&mut tx, user.id, &cost).await? {
        return Err(ApiError::conflict(POOR));
    }
    let out = craft::transmute(&items, level, &mut rng).map_err(ApiError::bad_request)?;
    let item = ItemRef::Gen(out);
    db::add_item(&mut tx, user.id, item, 1).await?;
    let up = practice(
        &mut tx,
        user.id,
        Craft::Enchanter,
        15 + 10 * items[0].rarity as i32,
    )
    .await?;
    tx.commit().await?;
    let legendary = (out.rarity == Rarity::Legendary) as i64;
    crate::achievements::record(
        &s.db,
        user.id,
        &[("craft:transmute", 1), ("transmuted_legend", legendary)],
    )
    .await;
    let up = up.map(|level| LevelUp {
        craft: Craft::Enchanter.name(),
        level,
    });
    Ok(Json(made(
        item,
        format!("Trasmutazione: {}", item.name()),
        up,
        workshop(&s, user.id).await?,
    )))
}

#[derive(Deserialize)]
pub struct ForgeReq {
    base: String,
    #[serde(default)]
    tier: u8,
    rarity: String,
    /// Elemento che si vuole negli affissi (facoltativo).
    #[serde(default)]
    essence: String,
    /// Solo il costo, senza forgiare.
    #[serde(default)]
    quote: bool,
}

#[derive(Serialize)]
pub struct Forged {
    cost: CostView,
    crafted: Option<Crafted>,
}

/// Forgia un oggetto da un progetto: base, materiale, rarità ed essenza a scelta.
pub async fn forge(
    State(s): State<AppState>,
    user: AuthUser,
    Json(r): Json<ForgeReq>,
) -> ApiResult<Json<Forged>> {
    let base = base_index(&r.base).ok_or_else(|| ApiError::bad_request("progetto sconosciuto"))?;
    let rarity =
        Rarity::from_key(&r.rarity).ok_or_else(|| ApiError::bad_request("rarità sconosciuta"))?;
    let essence = if r.essence.is_empty() {
        None
    } else {
        Some(
            Element::ALL
                .into_iter()
                .find(|e| e.key() == r.essence)
                .ok_or_else(|| ApiError::bad_request("essenza sconosciuta"))?,
        )
    };
    let mut rng = Rng::new(crate::game::random_seed());
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let level = craft_level(&mut tx, user.id, Craft::Smith).await?;
    let cost = craft::forge_cost(base, r.tier, rarity, essence)
        .ok_or_else(|| ApiError::bad_request("progetto impossibile"))?
        .for_level(level);
    let cost_v = cost_view(&cost);
    if r.quote {
        return Ok(Json(Forged {
            cost: cost_v,
            crafted: None,
        }));
    }
    let g = craft::forge(base, r.tier, rarity, essence, level, &mut rng)
        .map_err(ApiError::bad_request)?;
    if !pay(&mut tx, user.id, &cost).await? {
        return Err(ApiError::conflict(POOR));
    }
    let item = ItemRef::Gen(g);
    db::add_item(&mut tx, user.id, item, 1).await?;
    let up = practice(
        &mut tx,
        user.id,
        Craft::Smith,
        12 + 4 * r.tier as i32 + 8 * rarity as i32,
    )
    .await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("craft:forge", 1)]).await;
    let up = up.map(|level| LevelUp {
        craft: Craft::Smith.name(),
        level,
    });
    Ok(Json(Forged {
        cost: cost_v,
        crafted: Some(made(
            item,
            format!("Forgiato: {}", item.name()),
            up,
            workshop(&s, user.id).await?,
        )),
    }))
}

// ------------------------------------------------------------------ alchimia

#[derive(Deserialize)]
pub struct BrewReq {
    recipe: String,
    /// Qualità: 0 = I; la massima dipende dal livello dell'alchimista.
    #[serde(default)]
    tier: u8,
    #[serde(default = "one")]
    qty: i64,
}

fn one() -> i64 {
    1
}

/// Alchimia: produce consumabili da una ricetta.
pub async fn brew(
    State(s): State<AppState>,
    user: AuthUser,
    Json(r): Json<BrewReq>,
) -> ApiResult<Json<Crafted>> {
    let recipe = craft::Recipe::find(&r.recipe)
        .ok_or_else(|| ApiError::bad_request("ricetta sconosciuta"))?;
    if !(1..=20).contains(&r.qty) {
        return Err(ApiError::bad_request("da 1 a 20 dosi per volta"));
    }
    let mut rng = Rng::new(crate::game::random_seed());
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let level = craft_level(&mut tx, user.id, Craft::Alchemist).await?;
    let max = craft::brew_tier(level);
    if r.tier > max {
        return Err(ApiError::bad_request(if max == MAX_BREW_TIER {
            "qualità troppo alta per l'alchimia: serve più esperienza"
        } else {
            "qualità troppo alta per il tuo livello di alchimista"
        }));
    }
    let product = recipe
        .product(r.tier)
        .ok_or_else(|| ApiError::internal("ricetta senza prodotto"))?;
    let cost = recipe.cost(r.tier).for_level(level);
    let mut n = r.qty;
    for _ in 0..r.qty {
        if !pay(&mut tx, user.id, &cost).await? {
            return Err(ApiError::conflict(POOR));
        }
        n += rng.percent(craft::bonus_brew_chance(level)) as i64;
    }
    db::add_item(&mut tx, user.id, product, n).await?;
    let up = practice(
        &mut tx,
        user.id,
        Craft::Alchemist,
        r.qty as i32 * (5 + 3 * r.tier as i32),
    )
    .await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("craft:brew", n)]).await;
    let up = up.map(|level| LevelUp {
        craft: Craft::Alchemist.name(),
        level,
    });
    let message = if n > r.qty {
        format!("{n} × {}: {} in più!", product.name(), n - r.qty)
    } else if n > 1 {
        format!("{n} × {}", product.name())
    } else {
        format!("Distillato: {}", product.name())
    };
    Ok(Json(made(
        product,
        message,
        up,
        workshop(&s, user.id).await?,
    )))
}
