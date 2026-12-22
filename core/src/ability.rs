//! Tabella delle abilità.
//!
//! Ogni classe ha abilità innate e abilità della propria "scuola" che si usano
//! solo finché un oggetto equipaggiato le insegna, oppure per sempre una volta
//! padroneggiate accumulando punti risonanza (vedi `progression`).

use crate::class::Class;
use crate::field::FieldKind;
use crate::status::{Status, StatusEffect};

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Physical,
    Magic,
    Heal,
    /// Nessun danno né cura: applica uno status o ne rimuove.
    Support,
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Element {
    Fire,
    Ice,
    Thunder,
    Holy,
    Water,
    Earth,
    Wind,
    Dark,
}

impl Element {
    pub const ALL: [Element; 8] = [
        Element::Fire,
        Element::Ice,
        Element::Thunder,
        Element::Holy,
        Element::Water,
        Element::Earth,
        Element::Wind,
        Element::Dark,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Element::Fire => "fuoco",
            Element::Ice => "ghiaccio",
            Element::Thunder => "fulmine",
            Element::Holy => "luce",
            Element::Water => "acqua",
            Element::Earth => "terra",
            Element::Wind => "vento",
            Element::Dark => "ombra",
        }
    }

    /// Con la preposizione: "di fuoco", "d'acqua".
    pub fn of(self) -> String {
        match self {
            Element::Water | Element::Dark => format!("d'{}", self.name()),
            _ => format!("di {}", self.name()),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Element::Fire => "fire",
            Element::Ice => "ice",
            Element::Thunder => "thunder",
            Element::Holy => "holy",
            Element::Water => "water",
            Element::Earth => "earth",
            Element::Wind => "wind",
            Element::Dark => "dark",
        }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AbilityId {
    Strike,
    HeavyBlow,
    Sweep,
    Charge,
    Shot,
    AimedShot,
    Volley,
    Flame,
    Frost,
    Bolt,
    Inferno,
    Mend,
    Radiance,
    GreatMend,
    RuneEdge,
    DrainBlade,
    FrostEdge,
    Rebuke,
    Sanctuary,
    Judgment,
    VenomDart,
    Torpor,
    Aegis,
    Sprout,
    Purify,
    Rally,
    Chains,
    // Seconda serie di abilità di scuola.
    LegSweep,
    Bulwark,
    Cleave,
    PiercingArrow,
    HushArrow,
    BrambleSnare,
    Blizzard,
    Thunderstorm,
    ArcaneHush,
    Meteor,
    Prayer,
    HolyRay,
    Return,
    FlameEdge,
    StormEdge,
    RuneSeal,
    ShieldWall,
    LightHammer,
    Vow,
    // Classi avanzate della terza serie.
    Backstab,
    SleepBlade,
    VenomFang,
    BladeDance,
    ShadowVeil,
    Leap,
    DiveStrike,
    DragonLance,
    Roar,
    Ballad,
    WarSong,
    Lullaby,
    Dirge,
    Hymn,
    Lob,
    Blastmix,
    ToxicFumes,
    Panacea,
    Tonic,
    Landslide,
    Quicksand,
    Earthquake,
    Stoneskin,
    Sap,
    Spark,
    FireSpirit,
    FrostSpirit,
    ThunderSpirit,
    DawnSpirit,
    DragonWings,
    // Effetti degli oggetti consumabili (non si imparano).
    Potion,
    Ether,
    Remedy,
    Revive,
    Elixir,
    FireBomb,
    FrostVial,
    ToxinVial,
    SleepPowder,
    LeadVial,
    WindFeather,
    // Quarta serie: scuole classiche con gli elementi e gli status nuovi
    ArmorBreak,
    Shove,
    MarkShot,
    FlameArrow,
    Torrent,
    StoneSpear,
    LightVeil,
    GaleEdge,
    HallowedGround,
    Cloak,
    Assassinate,
    DragonBreath,
    Elegy,
    Acid,
    Brambles,
    AbyssSpirit,
    ShadeSpirit,
    // Asceta
    Palm,
    Flurry,
    Roundhouse,
    Shockwave,
    InnerBreath,
    PressurePoint,
    // Negromante
    ShadowBite,
    Curse,
    DoomCall,
    SoulSiphon,
    Miasma,
    BloodPact,
    // Cronomante
    Tick,
    Quicken,
    Stasis,
    TimeTheft,
    Rewind,
    TimePush,
    // Danzalame
    BladeStep,
    Pirouette,
    VeilDance,
    IronDance,
    Flourish,
    GrandFinale,
    // Berserker
    RagingBlow,
    WarCry,
    Groundbreaker,
    Cleaver,
    Bloodthirst,
    BullRush,
    // Artificiere
    NailShot,
    Snare,
    SmokeBomb,
    FireGrenade,
    Harpoon,
    ReactivePlate,
    // Tempestario
    Gust,
    Wave,
    Cyclone,
    Rain,
    BallLightning,
    SeaMist,
    // Oracolo
    Omen,
    Revelation,
    FallingStar,
    FateVeil,
    BlindingLight,
    Consecrate,
    // Consumabili della seconda serie
    WaterFlask,
    ShockOrb,
    GloomVial,
    SmokeFlask,
    HolyWater,
    RageSerum,
    HourSand,
    ThornSeed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ability {
    pub id: AbilityId,
    /// Chiave stabile per database e protocollo.
    pub key: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    pub power: i32,
    pub mp_cost: i32,
    pub range_min: i32,
    pub range_max: i32,
    /// Raggio dell'area (0 = bersaglio singolo).
    pub aoe: i32,
    /// Dislivello massimo tra chi agisce e la casella bersaglio.
    pub vertical: i32,
    pub element: Option<Element>,
    pub ranged: bool,
    /// Chi colpisce recupera metà dei danni inflitti.
    pub drain: bool,
    /// Punti risonanza per padroneggiarla (0 = innata, non si impara).
    pub master_rp: i32,
    /// Status inflitto (ai nemici se negativo, agli alleati se positivo).
    pub effect: Option<StatusEffect>,
    /// Rimuove gli status negativi dagli alleati colpiti.
    pub cleanse: bool,
    /// Valore fisso (`power`), indipendente dalle statistiche di chi agisce.
    pub fixed: bool,
    /// La cura ripristina MP invece di HP.
    pub restore_mp: bool,
    /// Rianima un alleato sconfitto con `power`% degli HP.
    pub revive: bool,
    /// Caselle di spinta (negativo: attira verso chi agisce).
    pub push: i32,
    /// Campo lasciato sulle caselle dell'area, per tanti giri.
    pub field: Option<(FieldKind, i32)>,
    /// Chi agisce paga questa % dei propri HP massimi.
    pub recoil: i32,
    /// Danni aumentati della metà sui bersagli sotto il 30% degli HP.
    pub execute: bool,
    /// Iniziativa data (o tolta, se negativa) al bersaglio.
    pub ct: i32,
    /// MP bruciati al nemico colpito.
    pub mp_burn: i32,
    /// Status che chi agisce dà a sé stesso.
    pub self_effect: Option<StatusEffect>,
    /// Percentuale di difesa ignorata.
    pub pierce: i32,
    /// Numero di colpi (ognuno con la sua probabilità).
    pub hits: i32,
}

const BASE: Ability = Ability {
    id: AbilityId::Strike,
    key: "",
    name: "",
    kind: Kind::Physical,
    power: 100,
    mp_cost: 0,
    range_min: 1,
    range_max: 1,
    aoe: 0,
    vertical: 2,
    element: None,
    ranged: false,
    drain: false,
    master_rp: 0,
    effect: None,
    cleanse: false,
    fixed: false,
    restore_mp: false,
    revive: false,
    push: 0,
    field: None,
    recoil: 0,
    execute: false,
    ct: 0,
    mp_burn: 0,
    self_effect: None,
    pierce: 0,
    hits: 1,
};

const fn fx(status: Status, chance: i32, duration: i32) -> Option<StatusEffect> {
    Some(StatusEffect {
        status,
        chance,
        duration,
    })
}

macro_rules! ab {
    ($id:ident, $key:literal, $name:literal, $kind:ident, $power:literal, $mp:literal, ($rmin:literal, $rmax:literal) $(, $f:ident: $v:expr)*) => {
        Ability {
            id: AbilityId::$id,
            key: $key,
            name: $name,
            kind: Kind::$kind,
            power: $power,
            mp_cost: $mp,
            range_min: $rmin,
            range_max: $rmax,
            $($f: $v,)*
            ..BASE
        }
    };
}

use Element::*;

/// Indicizzata per `AbilityId as usize`: l'ordine deve coincidere con l'enum.
static TABLE: [Ability; 160] = [
    ab!(Strike, "strike", "Colpo", Physical, 100, 0, (1, 1)),
    ab!(
        HeavyBlow,
        "heavy_blow",
        "Fendente",
        Physical,
        160,
        8,
        (1, 1)
    ),
    ab!(Sweep, "sweep", "Ampio fendente", Physical, 90, 6, (1, 1), aoe: 1, master_rp: 80),
    ab!(Charge, "charge", "Carica", Physical, 130, 6, (1, 2), master_rp: 100),
    ab!(Shot, "shot", "Tiro", Physical, 90, 0, (2, 5), vertical: 5, ranged: true),
    ab!(AimedShot, "aimed_shot", "Tiro mirato", Physical, 140, 8, (2, 6), vertical: 6, ranged: true, master_rp: 80),
    ab!(Volley, "volley", "Raffica", Physical, 70, 10, (3, 5), aoe: 1, vertical: 5, ranged: true, master_rp: 120),
    ab!(Flame, "flame", "Fiamma", Magic, 100, 8, (0, 4), aoe: 1, vertical: 4, element: Some(Fire)),
    ab!(Frost, "frost", "Gelo", Magic, 110, 8, (0, 4), aoe: 1, vertical: 4, element: Some(Ice), master_rp: 80,
        effect: fx(Status::Slow, 30, 3)),
    ab!(Bolt, "bolt", "Folgore", Magic, 160, 14, (1, 4), vertical: 6, element: Some(Thunder), master_rp: 100,
        effect: fx(Status::Root, 25, 2)),
    ab!(Inferno, "inferno", "Vampa", Magic, 150, 18, (2, 4), aoe: 1, vertical: 4, element: Some(Fire), master_rp: 150),
    ab!(Mend, "mend", "Cura", Heal, 100, 6, (0, 3), aoe: 1, vertical: 4),
    ab!(Radiance, "radiance", "Luce", Magic, 90, 6, (1, 3), vertical: 4, element: Some(Holy), master_rp: 80),
    ab!(GreatMend, "great_mend", "Cura maggiore", Heal, 140, 14, (0, 3), aoe: 1, vertical: 4, master_rp: 120),
    ab!(RuneEdge, "rune_edge", "Lama runica", Physical, 120, 4, (1, 1), element: Some(Thunder)),
    ab!(DrainBlade, "drain_blade", "Lama vorace", Physical, 110, 6, (1, 1), drain: true, master_rp: 100),
    ab!(FrostEdge, "frost_edge", "Taglio gelido", Physical, 130, 8, (1, 1), element: Some(Ice), master_rp: 100,
        effect: fx(Status::Slow, 35, 3)),
    ab!(Rebuke, "rebuke", "Ammonimento", Magic, 95, 4, (1, 3), vertical: 4, element: Some(Holy),
        effect: fx(Status::Silence, 40, 3)),
    ab!(Sanctuary, "sanctuary", "Santuario", Heal, 60, 12, (0, 2), aoe: 2, vertical: 4, master_rp: 120),
    ab!(Judgment, "judgment", "Giudizio", Magic, 140, 16, (1, 4), vertical: 6, element: Some(Holy), master_rp: 140),
    ab!(VenomDart, "venom_dart", "Dardo velenoso", Physical, 70, 6, (2, 5), vertical: 5, ranged: true, master_rp: 90,
        effect: fx(Status::Poison, 80, 4)),
    ab!(Torpor, "torpor", "Torpore", Support, 0, 10, (1, 4), aoe: 1, vertical: 4, master_rp: 110,
        effect: fx(Status::Sleep, 70, 2)),
    ab!(Aegis, "aegis", "Egida", Support, 0, 6, (0, 3), vertical: 4, master_rp: 80,
        effect: fx(Status::Aegis, 100, 3)),
    ab!(Sprout, "sprout", "Germoglio", Support, 0, 8, (0, 3), aoe: 1, vertical: 4, master_rp: 100,
        effect: fx(Status::Regen, 100, 3)),
    ab!(Purify, "purify", "Purificazione", Support, 0, 6, (0, 3), aoe: 1, vertical: 4, master_rp: 90, cleanse: true),
    ab!(Rally, "rally", "Slancio", Support, 0, 8, (0, 0), aoe: 1, vertical: 4, master_rp: 110,
        effect: fx(Status::Haste, 100, 3)),
    ab!(Chains, "chains", "Catene", Magic, 50, 8, (1, 3), vertical: 4, master_rp: 100,
        effect: fx(Status::Root, 75, 2)),
    // Seconda serie: Avanguardia
    ab!(LegSweep, "leg_sweep", "Colpo alle gambe", Physical, 90, 6, (1, 1), master_rp: 90,
        effect: fx(Status::Root, 55, 2)),
    ab!(Bulwark, "bulwark", "Baluardo", Support, 0, 8, (0, 0), aoe: 1, vertical: 4, master_rp: 110,
        effect: fx(Status::Aegis, 100, 2)),
    ab!(Cleave, "cleave", "Squarcio", Physical, 170, 9, (1, 1), master_rp: 140),
    // Esploratore
    ab!(PiercingArrow, "piercing_arrow", "Freccia perforante", Physical, 120, 5, (2, 7), vertical: 7,
        ranged: true, master_rp: 100),
    ab!(HushArrow, "hush_arrow", "Freccia del silenzio", Physical, 80, 8, (2, 5), vertical: 5,
        ranged: true, master_rp: 100, effect: fx(Status::Silence, 55, 2)),
    ab!(BrambleSnare, "bramble_snare", "Trappola di rovi", Support, 0, 8, (1, 4), aoe: 1, vertical: 4,
        ranged: true, master_rp: 110, effect: fx(Status::Root, 70, 2)),
    // Arcanista
    ab!(Blizzard, "blizzard", "Bufera", Magic, 115, 20, (2, 5), aoe: 2, vertical: 5, element: Some(Ice),
        master_rp: 150, effect: fx(Status::Slow, 35, 2)),
    ab!(Thunderstorm, "thunderstorm", "Temporale", Magic, 120, 16, (1, 4), aoe: 1, vertical: 6,
        element: Some(Thunder), master_rp: 130),
    ab!(ArcaneHush, "arcane_hush", "Silenzio arcano", Support, 0, 10, (1, 4), aoe: 1, vertical: 4,
        master_rp: 110, effect: fx(Status::Silence, 65, 2)),
    ab!(Meteor, "meteor", "Meteora", Magic, 200, 28, (3, 5), aoe: 1, vertical: 6, element: Some(Fire),
        master_rp: 180),
    // Guaritore
    ab!(Prayer, "prayer", "Preghiera", Heal, 75, 18, (0, 2), aoe: 2, vertical: 4, master_rp: 130),
    ab!(HolyRay, "holy_ray", "Raggio sacro", Magic, 130, 12, (1, 4), vertical: 5, element: Some(Holy),
        master_rp: 110),
    ab!(Return, "return", "Ritorno", Heal, 25, 20, (1, 2), vertical: 4, revive: true, master_rp: 160),
    // Spadaruna
    ab!(FlameEdge, "flame_edge", "Lama di fiamma", Physical, 120, 6, (1, 1), element: Some(Fire),
        master_rp: 90),
    ab!(StormEdge, "storm_edge", "Lama tonante", Physical, 115, 8, (1, 1), element: Some(Thunder),
        master_rp: 110, effect: fx(Status::Root, 30, 2)),
    ab!(RuneSeal, "rune_seal", "Sigillo runico", Magic, 70, 10, (1, 3), vertical: 4, master_rp: 110,
        effect: fx(Status::Silence, 60, 2)),
    // Custode
    ab!(ShieldWall, "shield_wall", "Muro di scudi", Support, 0, 14, (0, 0), aoe: 2, vertical: 4,
        master_rp: 140, effect: fx(Status::Aegis, 100, 2)),
    ab!(LightHammer, "light_hammer", "Martello di luce", Physical, 160, 8, (1, 1), element: Some(Holy),
        master_rp: 110),
    ab!(Vow, "vow", "Voto", Support, 0, 10, (0, 3), aoe: 1, vertical: 4, master_rp: 110,
        effect: fx(Status::Regen, 100, 4)),
    // Lama d'ombra
    ab!(Backstab, "backstab", "Pugnalata", Physical, 125, 4, (1, 1), effect: fx(Status::Poison, 25, 3)),
    ab!(SleepBlade, "sleep_blade", "Lama soporifera", Physical, 80, 8, (1, 1), master_rp: 110,
        effect: fx(Status::Sleep, 45, 2)),
    ab!(VenomFang, "venom_fang", "Zanna velenosa", Physical, 95, 6, (1, 1), master_rp: 90,
        effect: fx(Status::Poison, 65, 4)),
    ab!(BladeDance, "blade_dance", "Danza delle lame", Physical, 85, 10, (1, 1), aoe: 1, master_rp: 130),
    ab!(ShadowVeil, "shadow_veil", "Velo d'ombra", Support, 0, 8, (0, 0), vertical: 4, master_rp: 100,
        effect: fx(Status::Haste, 100, 3)),
    // Dragone
    ab!(Leap, "leap", "Salto", Physical, 135, 6, (2, 3), vertical: 9),
    ab!(DiveStrike, "dive_strike", "Picchiata", Physical, 190, 14, (2, 4), vertical: 10, master_rp: 150),
    ab!(DragonLance, "dragon_lance", "Lancia del drago", Physical, 120, 8, (1, 2), vertical: 4,
        element: Some(Fire), master_rp: 110),
    ab!(Roar, "roar", "Ruggito", Support, 0, 8, (0, 0), aoe: 1, vertical: 4, master_rp: 100,
        effect: fx(Status::Slow, 70, 3)),
    // Bardo
    ab!(Ballad, "ballad", "Ballata", Support, 0, 6, (0, 0), aoe: 2, vertical: 4, effect: fx(Status::Regen, 100, 3)),
    ab!(WarSong, "war_song", "Canto di guerra", Support, 0, 12, (0, 0), aoe: 2, vertical: 4, master_rp: 130,
        effect: fx(Status::Haste, 100, 3)),
    ab!(Lullaby, "lullaby", "Ninna nanna", Support, 0, 12, (1, 4), aoe: 1, vertical: 4, master_rp: 120,
        effect: fx(Status::Sleep, 55, 2)),
    ab!(Dirge, "dirge", "Nenia", Support, 0, 8, (1, 4), aoe: 1, vertical: 4, master_rp: 100,
        effect: fx(Status::Slow, 60, 3)),
    ab!(Hymn, "hymn", "Inno", Heal, 70, 14, (0, 0), aoe: 2, vertical: 4, master_rp: 120),
    // Alchimista
    ab!(Lob, "lob", "Lancio", Physical, 105, 0, (2, 4), vertical: 5, ranged: true),
    ab!(Blastmix, "blastmix", "Miscela esplosiva", Magic, 125, 9, (2, 4), aoe: 1, vertical: 5,
        element: Some(Fire), ranged: true, master_rp: 110),
    ab!(ToxicFumes, "toxic_fumes", "Vapori tossici", Support, 0, 8, (1, 4), aoe: 1, vertical: 4,
        ranged: true, master_rp: 100, effect: fx(Status::Poison, 70, 4)),
    ab!(Panacea, "panacea", "Panacea", Support, 0, 6, (0, 2), aoe: 1, vertical: 4, master_rp: 90, cleanse: true),
    ab!(Tonic, "tonic", "Tonico", Heal, 130, 6, (0, 1), vertical: 4, master_rp: 90),
    // Geomante
    ab!(Landslide, "landslide", "Frana", Magic, 130, 5, (1, 3), vertical: 6, effect: fx(Status::Root, 20, 2)),
    ab!(Quicksand, "quicksand", "Sabbie mobili", Support, 0, 10, (1, 4), aoe: 1, vertical: 4, master_rp: 110,
        effect: fx(Status::Burden, 75, 3)),
    ab!(Earthquake, "earthquake", "Terremoto", Magic, 120, 20, (2, 4), aoe: 2, vertical: 6, master_rp: 160),
    ab!(Stoneskin, "stoneskin", "Pelle di pietra", Support, 0, 8, (0, 2), aoe: 1, vertical: 4, master_rp: 100,
        effect: fx(Status::Aegis, 100, 3)),
    ab!(Sap, "sap", "Linfa", Support, 0, 8, (0, 3), aoe: 1, vertical: 4, master_rp: 90,
        effect: fx(Status::Regen, 100, 3)),
    // Invocatore
    ab!(Spark, "spark", "Scintilla", Magic, 100, 4, (1, 4), vertical: 5, element: Some(Holy)),
    ab!(FireSpirit, "fire_spirit", "Spirito del fuoco", Magic, 150, 30, (2, 5), aoe: 2, vertical: 6,
        element: Some(Fire), master_rp: 180),
    ab!(FrostSpirit, "frost_spirit", "Spirito del gelo", Magic, 140, 28, (2, 5), aoe: 2, vertical: 6,
        element: Some(Ice), master_rp: 170, effect: fx(Status::Slow, 40, 2)),
    ab!(ThunderSpirit, "thunder_spirit", "Spirito del tuono", Magic, 165, 26, (2, 5), aoe: 1, vertical: 7,
        element: Some(Thunder), master_rp: 170, effect: fx(Status::Root, 35, 2)),
    ab!(DawnSpirit, "dawn_spirit", "Spirito dell'alba", Heal, 110, 28, (0, 4), aoe: 2, vertical: 6,
        master_rp: 170),
    ab!(DragonWings, "dragon_wings", "Ali del drago", Support, 0, 8, (0, 0), vertical: 4, master_rp: 110,
        effect: fx(Status::Flight, 100, 3)),
    // Consumabili: valori fissi, portata corta (le bombe si lanciano).
    ab!(Potion, "potion", "Pozione", Heal, 50, 0, (0, 1), vertical: 3, fixed: true),
    ab!(Ether, "ether", "Etere", Heal, 25, 0, (0, 1), vertical: 3, fixed: true, restore_mp: true),
    ab!(Remedy, "remedy", "Rimedio", Support, 0, 0, (0, 1), vertical: 3, cleanse: true),
    ab!(Revive, "revive", "Essenza vitale", Heal, 30, 0, (1, 1), vertical: 3, revive: true),
    ab!(Elixir, "elixir", "Elisir", Heal, 999, 0, (0, 1), vertical: 3, fixed: true),
    ab!(FireBomb, "fire_bomb", "Bomba di brace", Magic, 45, 0, (1, 4), aoe: 1, vertical: 4,
        element: Some(Fire), ranged: true, fixed: true),
    ab!(FrostVial, "frost_vial", "Fiala di gelo", Magic, 35, 0, (1, 4), vertical: 4,
        element: Some(Ice), ranged: true, fixed: true, effect: fx(Status::Slow, 70, 3)),
    ab!(ToxinVial, "toxin_vial", "Fiala tossica", Support, 0, 0, (1, 4), aoe: 1, vertical: 4,
        ranged: true, effect: fx(Status::Poison, 85, 4)),
    ab!(SleepPowder, "sleep_powder", "Polvere del sonno", Support, 0, 0, (1, 3), aoe: 1, vertical: 4,
        ranged: true, effect: fx(Status::Sleep, 55, 2)),
    ab!(LeadVial, "lead_vial", "Fiala di piombo", Support, 0, 0, (1, 4), aoe: 1, vertical: 4,
        ranged: true, effect: fx(Status::Burden, 80, 3)),
    ab!(WindFeather, "wind_feather", "Piuma del vento", Support, 0, 0, (0, 1), vertical: 3,
        effect: fx(Status::Flight, 100, 3)),
    // Quarta serie: scuole classiche con gli elementi e gli status nuovi
    ab!(ArmorBreak, "armor_break", "Breccia", Physical, 100, 7, (1, 1), master_rp: 110, effect: fx(Status::Broken, 65, 3)),
    ab!(Shove, "shove", "Spintone", Physical, 80, 4, (1, 1), master_rp: 80, push: 2),
    ab!(MarkShot, "mark_shot", "Freccia segnaletica", Physical, 70, 6, (2, 6), vertical: 6, ranged: true, master_rp: 90, effect: fx(Status::Marked, 85, 3)),
    ab!(FlameArrow, "flame_arrow", "Freccia incendiaria", Physical, 100, 7, (2, 5), vertical: 5, ranged: true, element: Some(Fire), master_rp: 110, effect: fx(Status::Burn, 60, 3)),
    ab!(Torrent, "torrent", "Torrente", Magic, 120, 12, (1, 4), aoe: 1, vertical: 4, element: Some(Water), master_rp: 120, effect: fx(Status::Wet, 80, 3)),
    ab!(StoneSpear, "stone_spear", "Lancia di pietra", Magic, 155, 12, (1, 4), vertical: 5, element: Some(Earth), master_rp: 120, effect: fx(Status::Broken, 30, 2)),
    ab!(LightVeil, "light_veil", "Velo di luce", Support, 0, 8, (0, 3), aoe: 1, vertical: 4, master_rp: 100, effect: fx(Status::Veil, 100, 3)),
    ab!(GaleEdge, "gale_edge", "Lama del vento", Physical, 120, 7, (1, 1), element: Some(Wind), master_rp: 100, push: 1),
    ab!(HallowedGround, "hallowed_ground", "Suolo consacrato", Heal, 45, 12, (0, 2), aoe: 1, vertical: 4, master_rp: 130, field: Some((FieldKind::Holy, 2))),
    ab!(Cloak, "cloak", "Manto d'ombra", Support, 0, 8, (0, 0), vertical: 4, master_rp: 120, effect: fx(Status::Shadow, 100, 2)),
    ab!(Assassinate, "assassinate", "Colpo di grazia", Physical, 130, 10, (1, 1), master_rp: 150, execute: true),
    ab!(DragonBreath, "dragon_breath", "Soffio del drago", Physical, 95, 12, (1, 3), aoe: 1, vertical: 5, element: Some(Fire), master_rp: 140, effect: fx(Status::Burn, 50, 3)),
    ab!(Elegy, "elegy", "Elegia", Support, 0, 8, (1, 4), aoe: 1, vertical: 4, master_rp: 110, effect: fx(Status::Weak, 65, 3)),
    ab!(Acid, "acid", "Acido", Support, 0, 9, (1, 4), aoe: 1, vertical: 4, ranged: true, master_rp: 110, effect: fx(Status::Broken, 70, 3)),
    ab!(Brambles, "brambles", "Muro di rovi", Support, 0, 10, (1, 4), aoe: 1, vertical: 5, master_rp: 120, effect: fx(Status::Root, 35, 1), field: Some((FieldKind::Thorns, 3))),
    ab!(AbyssSpirit, "abyss_spirit", "Spirito dell'abisso", Magic, 150, 28, (2, 5), aoe: 2, vertical: 6, element: Some(Water), master_rp: 170, effect: fx(Status::Wet, 70, 3)),
    ab!(ShadeSpirit, "shade_spirit", "Spirito dell'ombra", Magic, 155, 26, (2, 5), aoe: 1, vertical: 6, element: Some(Dark), master_rp: 170, effect: fx(Status::Blight, 50, 3)),
    // Asceta
    ab!(Palm, "palm", "Palmo", Physical, 115, 3, (1, 1), push: 1),
    ab!(Flurry, "flurry", "Raffica di pugni", Physical, 52, 8, (1, 1), master_rp: 100, hits: 3),
    ab!(Roundhouse, "roundhouse", "Calcio rotante", Physical, 90, 9, (1, 1), aoe: 1, master_rp: 120, push: 1),
    ab!(Shockwave, "shockwave", "Onda d'urto", Physical, 105, 8, (1, 3), vertical: 4, element: Some(Wind), master_rp: 110),
    ab!(InnerBreath, "inner_breath", "Respiro interiore", Heal, 150, 8, (0, 0), vertical: 4, master_rp: 90, cleanse: true),
    ab!(PressurePoint, "pressure_point", "Punto di pressione", Physical, 90, 8, (1, 1), master_rp: 120, effect: fx(Status::Weak, 70, 3)),
    // Negromante
    ab!(ShadowBite, "shadow_bite", "Morso d'ombra", Magic, 95, 6, (1, 4), vertical: 4, element: Some(Dark), drain: true),
    ab!(Curse, "curse", "Maledizione", Support, 0, 10, (1, 4), aoe: 1, vertical: 4, master_rp: 110, effect: fx(Status::Blight, 75, 3)),
    ab!(DoomCall, "doom_call", "Sentenza", Support, 0, 20, (1, 3), vertical: 4, master_rp: 180, effect: fx(Status::Doom, 45, 3)),
    ab!(SoulSiphon, "soul_siphon", "Risucchio d'anima", Magic, 120, 12, (1, 4), vertical: 5, element: Some(Dark), master_rp: 130, mp_burn: 12),
    ab!(Miasma, "miasma", "Miasma", Magic, 85, 20, (2, 5), aoe: 2, vertical: 5, element: Some(Dark), master_rp: 160, field: Some((FieldKind::Miasma, 3))),
    ab!(BloodPact, "blood_pact", "Patto di sangue", Support, 0, 0, (0, 0), vertical: 4, master_rp: 100, effect: fx(Status::Focus, 100, 4), recoil: 12),
    // Cronomante
    ab!(Tick, "tick", "Rintocco", Magic, 95, 5, (1, 4), vertical: 5, ct: -15),
    ab!(Quicken, "quicken", "Accelerazione", Support, 0, 10, (0, 4), vertical: 5, master_rp: 120, effect: fx(Status::Haste, 100, 3)),
    ab!(Stasis, "stasis", "Stasi", Support, 0, 12, (1, 4), aoe: 1, vertical: 5, master_rp: 120, effect: fx(Status::Slow, 80, 3)),
    ab!(TimeTheft, "time_theft", "Furto di tempo", Magic, 80, 14, (1, 4), vertical: 5, master_rp: 150, ct: -45),
    ab!(Rewind, "rewind", "Riavvolgere", Heal, 120, 13, (0, 4), vertical: 5, master_rp: 130, cleanse: true),
    ab!(TimePush, "time_push", "Istante donato", Support, 0, 16, (1, 4), vertical: 5, master_rp: 160, ct: 45),
    // Danzalame
    ab!(BladeStep, "blade_step", "Passo di lama", Physical, 108, 4, (1, 2), vertical: 3),
    ab!(Pirouette, "pirouette", "Piroetta", Physical, 95, 8, (0, 0), aoe: 1, master_rp: 110),
    ab!(VeilDance, "veil_dance", "Danza del velo", Support, 0, 10, (0, 0), aoe: 1, vertical: 4, master_rp: 100, effect: fx(Status::Veil, 100, 3)),
    ab!(IronDance, "iron_dance", "Danza del ferro", Support, 0, 12, (0, 0), aoe: 1, vertical: 4, master_rp: 130, effect: fx(Status::Fury, 100, 3)),
    ab!(Flourish, "flourish", "Affondo teatrale", Physical, 120, 8, (1, 1), master_rp: 110, effect: fx(Status::Marked, 65, 3)),
    ab!(GrandFinale, "grand_finale", "Gran finale", Physical, 62, 16, (1, 1), master_rp: 170, hits: 3, execute: true),
    // Berserker
    ab!(RagingBlow, "raging_blow", "Colpo furente", Physical, 155, 2, (1, 1), recoil: 6),
    ab!(WarCry, "war_cry", "Urlo di guerra", Support, 0, 4, (0, 0), vertical: 4, master_rp: 80, effect: fx(Status::Fury, 100, 4)),
    ab!(Groundbreaker, "groundbreaker", "Spaccaterra", Physical, 105, 10, (1, 2), aoe: 1, vertical: 3, element: Some(Earth), master_rp: 130),
    ab!(Cleaver, "cleaver", "Mannaia", Physical, 135, 8, (1, 1), master_rp: 130, execute: true),
    ab!(Bloodthirst, "bloodthirst", "Sete di sangue", Physical, 120, 8, (1, 1), drain: true, master_rp: 120),
    ab!(BullRush, "bull_rush", "Carica del toro", Physical, 125, 8, (1, 2), master_rp: 120, push: 2),
    // Artificiere
    ab!(NailShot, "nail_shot", "Sparachiodi", Physical, 98, 0, (2, 5), vertical: 5, ranged: true, pierce: 30),
    ab!(Snare, "snare", "Tagliole", Support, 0, 8, (1, 4), aoe: 1, vertical: 4, ranged: true, master_rp: 100, field: Some((FieldKind::Thorns, 4))),
    ab!(SmokeBomb, "smoke_bomb", "Fumogeno", Support, 0, 8, (1, 4), aoe: 1, vertical: 5, ranged: true, master_rp: 100, effect: fx(Status::Blind, 60, 2), field: Some((FieldKind::Mist, 2))),
    ab!(FireGrenade, "fire_grenade", "Granata incendiaria", Magic, 115, 12, (2, 4), aoe: 1, vertical: 5, element: Some(Fire), ranged: true, master_rp: 130, field: Some((FieldKind::Fire, 2))),
    ab!(Harpoon, "harpoon", "Arpione", Physical, 95, 8, (2, 4), vertical: 5, ranged: true, master_rp: 110, push: -2),
    ab!(ReactivePlate, "reactive_plate", "Corazza reattiva", Support, 0, 8, (0, 3), vertical: 4, master_rp: 100, effect: fx(Status::Aegis, 100, 4)),
    // Tempestario
    ab!(Gust, "gust", "Folata", Magic, 95, 5, (1, 4), vertical: 5, element: Some(Wind), push: 1),
    ab!(Wave, "wave", "Onda", Magic, 110, 10, (1, 4), aoe: 1, vertical: 4, element: Some(Water), master_rp: 110, effect: fx(Status::Wet, 85, 3)),
    ab!(Cyclone, "cyclone", "Ciclone", Magic, 120, 20, (2, 5), aoe: 2, vertical: 6, element: Some(Wind), master_rp: 160, push: 1),
    ab!(Rain, "rain", "Pioggia", Support, 0, 8, (0, 5), aoe: 2, vertical: 7, element: Some(Water), master_rp: 90, effect: fx(Status::Wet, 95, 3)),
    ab!(BallLightning, "ball_lightning", "Fulmine globulare", Magic, 150, 16, (2, 5), vertical: 7, element: Some(Thunder), master_rp: 150),
    ab!(SeaMist, "sea_mist", "Bruma", Support, 0, 9, (0, 3), aoe: 1, vertical: 5, master_rp: 100, effect: fx(Status::Veil, 100, 2), field: Some((FieldKind::Mist, 3))),
    // Oracolo
    ab!(Omen, "omen", "Presagio", Magic, 95, 5, (1, 4), vertical: 5, element: Some(Holy), effect: fx(Status::Marked, 35, 2)),
    ab!(Revelation, "revelation", "Rivelazione", Support, 0, 12, (0, 3), aoe: 1, vertical: 4, master_rp: 130, effect: fx(Status::Focus, 100, 3)),
    ab!(FallingStar, "falling_star", "Stella cadente", Magic, 145, 18, (2, 5), aoe: 1, vertical: 7, element: Some(Holy), master_rp: 160),
    ab!(FateVeil, "fate_veil", "Velo del fato", Support, 0, 8, (0, 3), aoe: 1, vertical: 4, master_rp: 100, effect: fx(Status::Veil, 100, 3)),
    ab!(BlindingLight, "blinding_light", "Bagliore", Support, 0, 8, (1, 4), aoe: 1, vertical: 5, master_rp: 100, effect: fx(Status::Blind, 75, 3)),
    ab!(Consecrate, "consecrate", "Consacrazione", Heal, 70, 16, (0, 3), aoe: 2, vertical: 5, master_rp: 150, field: Some((FieldKind::Holy, 2))),
    // Consumabili della seconda serie
    ab!(WaterFlask, "water_flask", "Otre d'acqua", Magic, 15, 0, (1, 4), aoe: 1, vertical: 4, element: Some(Water), fixed: true, effect: fx(Status::Wet, 100, 3)),
    ab!(ShockOrb, "shock_orb", "Sfera folgorante", Magic, 40, 0, (1, 4), aoe: 1, vertical: 4, element: Some(Thunder), fixed: true),
    ab!(GloomVial, "gloom_vial", "Fiala d'ombra", Magic, 35, 0, (1, 4), vertical: 4, element: Some(Dark), fixed: true, effect: fx(Status::Blight, 100, 3)),
    ab!(SmokeFlask, "smoke_flask", "Fiasca di fumo", Support, 0, 0, (0, 4), aoe: 1, vertical: 4, effect: fx(Status::Blind, 50, 2), field: Some((FieldKind::Mist, 2))),
    ab!(HolyWater, "holy_water", "Acqua benedetta", Heal, 25, 0, (0, 2), aoe: 1, vertical: 3, element: Some(Holy), fixed: true, cleanse: true, field: Some((FieldKind::Holy, 1))),
    ab!(RageSerum, "rage_serum", "Siero di furia", Support, 0, 0, (0, 1), vertical: 3, effect: fx(Status::Fury, 100, 3)),
    ab!(HourSand, "hour_sand", "Sabbia delle ore", Support, 0, 0, (1, 2), vertical: 3, ct: 50),
    ab!(ThornSeed, "thorn_seed", "Semi di rovo", Support, 0, 0, (1, 4), aoe: 1, vertical: 4, element: Some(Earth), field: Some((FieldKind::Thorns, 3))),
];

impl AbilityId {
    pub const ALL: [AbilityId; 160] = {
        let mut out = [AbilityId::Strike; 160];
        let mut i = 0;
        while i < 160 {
            out[i] = TABLE[i].id;
            i += 1;
        }
        out
    };

    pub fn def(self) -> &'static Ability {
        &TABLE[self as usize]
    }

    pub fn key(self) -> &'static str {
        self.def().key
    }

    pub fn from_key(key: &str) -> Option<AbilityId> {
        Self::ALL.into_iter().find(|a| a.key() == key)
    }

    /// Che cosa fa, in una riga: danni, elemento, status, campi, spinte.
    pub fn describe(self) -> String {
        let d = self.def();
        let mut parts: Vec<String> = Vec::new();
        let el = d.element.map_or(String::new(), |e| format!(" {}", e.of()));
        match d.kind {
            Kind::Physical | Kind::Magic => {
                let k = if d.kind == Kind::Physical {
                    "fisico"
                } else {
                    "magico"
                };
                let v = if d.fixed {
                    format!("danno {k}{el} fisso {}", d.power)
                } else {
                    format!("danno {k}{el} {}%", d.power)
                };
                parts.push(if d.hits > 1 {
                    format!("{v}, {} colpi", d.hits)
                } else {
                    v
                });
            }
            Kind::Heal if d.revive => {
                parts.push(format!("rianima un alleato con il {}% degli HP", d.power))
            }
            Kind::Heal => {
                let what = if d.restore_mp { "MP" } else { "HP" };
                parts.push(if d.fixed {
                    format!("ripristina {} {what}", d.power)
                } else {
                    format!("cura {what}, potenza {}%", d.power)
                });
            }
            Kind::Support => {}
        }
        if let Some(e) = d.effect {
            parts.push(format!(
                "{} {}% per {} ({})",
                e.status.name(),
                e.chance,
                crate::gear::turns_text(e.duration),
                e.status.describe()
            ));
        }
        if d.cleanse {
            parts.push("toglie gli status negativi".into());
        }
        if d.drain {
            parts.push("recupera metà dei danni".into());
        }
        if d.pierce > 0 {
            parts.push(format!("ignora il {}% della difesa", d.pierce));
        }
        if d.execute {
            parts.push("danni +50% sotto il 30% degli HP".into());
        }
        if d.push > 0 {
            parts.push(format!("respinge di {}", d.push));
        } else if d.push < 0 {
            parts.push(format!("attira di {}", -d.push));
        }
        if d.ct != 0 {
            parts.push(format!("iniziativa {:+}", d.ct));
        }
        if d.mp_burn > 0 {
            parts.push(format!("brucia {} MP", d.mp_burn));
        }
        if let Some((k, t)) = d.field {
            parts.push(format!(
                "lascia {} per {t} {}",
                k.name().to_lowercase(),
                if t == 1 { "giro" } else { "giri" }
            ));
        }
        if let Some(e) = d.self_effect {
            parts.push(format!(
                "dà {} a chi la usa per {}",
                e.status.name(),
                crate::gear::turns_text(e.duration)
            ));
        }
        if d.recoil > 0 {
            parts.push(format!("costa il {}% dei propri HP", d.recoil));
        }
        parts.join(" · ")
    }

    /// Portata e area, per i suggerimenti.
    pub fn reach_text(self) -> String {
        let d = self.def();
        let mut s = match (d.range_min, d.range_max) {
            (0, 0) => "su di sé".to_string(),
            (a, b) if a == b => format!("portata {a}"),
            (a, b) => format!("portata {a}-{b}"),
        };
        if d.aoe > 0 {
            s += &format!(", area {}", d.aoe);
        }
        s
    }

    /// Classe che insegna l'abilità (`None` per quelle universali).
    pub fn school(self) -> Option<Class> {
        Class::ALL
            .into_iter()
            .find(|c| c.innate().contains(&self) || c.learnable().contains(&self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_enum() {
        for (i, a) in TABLE.iter().enumerate() {
            assert_eq!(a.id as usize, i, "{}", a.name);
            assert_eq!(AbilityId::from_key(a.key), Some(a.id));
            for b in &TABLE[i + 1..] {
                assert_ne!(a.name, b.name);
            }
        }
    }
}
