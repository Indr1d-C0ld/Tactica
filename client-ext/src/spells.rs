//! Quale effetto grafico e quale suono spetta a ogni abilità.
//!
//! Le abilità più importanti hanno una regia propria (la meteora cade dal
//! cielo, il giudizio è una spada di luce); le altre la ricavano da tipo,
//! elemento e potenza, così anche quelle aggiunte in futuro hanno un effetto.

use crate::fx::{Hue, Missile, Prog};
use tactica_core::ability::{Ability, AbilityId, Element, Kind};
use tactica_core::status::Status;

pub struct Show {
    pub prog: Prog,
    pub hue: Hue,
    /// Grandezza, da 1 a 3.
    pub tier: u8,
    pub missile: Missile,
    /// Cerchio magico sotto chi lancia, con la sua tinta.
    pub circle: Option<Hue>,
    /// Chi agisce si slancia sul bersaglio (colpi in mischia).
    pub lunge: bool,
    /// Chi agisce salta (balzi del dragone).
    pub leap: bool,
    pub sound: &'static str,
}

pub fn hue_of(e: Element) -> Hue {
    match e {
        Element::Fire => Hue::Fire,
        Element::Ice => Hue::Ice,
        Element::Thunder => Hue::Thunder,
        Element::Holy => Hue::Holy,
        Element::Water => Hue::Water,
        Element::Earth => Hue::Earth,
        Element::Wind => Hue::Wind,
        Element::Dark => Hue::Dark,
    }
}

pub fn hue_of_status(s: Status) -> Hue {
    match s {
        Status::Poison => Hue::Poison,
        Status::Sleep => Hue::Arcane,
        Status::Silence => Hue::Steel,
        Status::Slow | Status::Haste => Hue::Time,
        Status::Root => Hue::Life,
        Status::Aegis => Hue::Gold,
        Status::Regen => Hue::Life,
        Status::Burden => Hue::Earth,
        Status::Flight => Hue::Wind,
        Status::Burn => Hue::Fire,
        Status::Wet => Hue::Water,
        Status::Frozen => Hue::Ice,
        Status::Fury => Hue::Blood,
        Status::Weak => Hue::Smoke,
        Status::Broken => Hue::Steel,
        Status::Marked => Hue::Blood,
        Status::Veil => Hue::Arcane,
        Status::Focus => Hue::Arcane,
        Status::Blind => Hue::Dark,
        _ => Hue::Dark,
    }
}

fn element_sound(e: Element) -> &'static str {
    match e {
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

/// Regie particolari: programma, tinta, grandezza, proiettile, suono.
fn special(key: &str) -> Option<(Prog, Hue, u8, Missile, &'static str)> {
    use Missile as M;
    use Prog::*;
    Some(match key {
        // Grandi magie
        "meteor" => (Meteor, Hue::Fire, 3, M::None, "meteor"),
        "inferno" => (Explosion, Hue::Fire, 3, M::Orb, "meteor"),
        "blizzard" => (Blizzard, Hue::Ice, 3, M::None, "blizzard"),
        "thunderstorm" => (Storm, Hue::Thunder, 3, M::None, "storm"),
        "judgment" => (Sword, Hue::Holy, 3, M::None, "holy_big"),
        "earthquake" => (Quake, Hue::Earth, 3, M::None, "quake"),
        "falling_star" => (Star, Hue::Holy, 3, M::None, "meteor"),
        "cyclone" => (Tornado, Hue::Wind, 3, M::None, "wind_big"),
        "torrent" | "wave" => (Wave, Hue::Water, 2, M::None, "water_big"),
        "fire_spirit" => (Spirit, Hue::Fire, 3, M::None, "summon"),
        "frost_spirit" => (Spirit, Hue::Ice, 3, M::None, "summon"),
        "thunder_spirit" => (Spirit, Hue::Thunder, 3, M::None, "summon"),
        "dawn_spirit" => (Spirit, Hue::Life, 3, M::None, "summon"),
        "abyss_spirit" => (Spirit, Hue::Water, 3, M::None, "summon"),
        "shade_spirit" => (Spirit, Hue::Dark, 3, M::None, "summon"),
        "doom_call" => (Eye, Hue::Dark, 3, M::None, "doom"),
        "omen" | "revelation" => (Eye, Hue::Time, 2, M::None, "doom"),
        "ball_lightning" | "shock_orb" => (Nova, Hue::Thunder, 2, M::Orb, "thunder"),
        "dragon_breath" => (Burst, Hue::Fire, 3, M::Orb, "fire"),
        "consecrate" | "hallowed_ground" | "sanctuary" => (Beam, Hue::Holy, 2, M::None, "holy_big"),
        "blinding_light" => (Nova, Hue::Holy, 3, M::None, "holy"),
        // Mischia
        "strike" => (Slash, Hue::Steel, 1, M::None, "slash"),
        "heavy_blow" | "cleaver" | "raging_blow" => (Slash, Hue::Steel, 3, M::None, "slash_heavy"),
        "sweep" | "cleave" | "blade_dance" | "pirouette" | "iron_dance" => {
            (Slash, Hue::Steel, 2, M::None, "slash_heavy")
        }
        "grand_finale" => (Slash, Hue::Gold, 3, M::None, "slash_heavy"),
        "flourish" | "blade_step" => (Slash, Hue::Arcane, 1, M::None, "slash"),
        "charge" | "bull_rush" => (Blunt, Hue::Steel, 2, M::None, "blunt"),
        "shove" | "leg_sweep" => (Blunt, Hue::Dust, 1, M::None, "blunt"),
        "palm" | "roundhouse" => (Blunt, Hue::Gold, 2, M::None, "blunt"),
        "flurry" => (Blunt, Hue::Gold, 1, M::None, "blunt"),
        "shockwave" | "groundbreaker" => (Quake, Hue::Earth, 2, M::None, "quake"),
        "pressure_point" => (Pierce, Hue::Arcane, 1, M::None, "pierce"),
        "armor_break" => (Blunt, Hue::Steel, 3, M::None, "armor_break"),
        "backstab" | "assassinate" => (Pierce, Hue::Blood, 3, M::None, "pierce"),
        "sleep_blade" => (Slash, Hue::Arcane, 1, M::None, "slash"),
        "venom_fang" => (Pierce, Hue::Poison, 1, M::None, "pierce"),
        "shadow_bite" => (Claw, Hue::Dark, 2, M::None, "dark"),
        "leap" | "dive_strike" => (Pierce, Hue::Steel, 3, M::None, "pierce"),
        "dragon_lance" => (Pierce, Hue::Fire, 2, M::None, "pierce"),
        "drain_blade" | "bloodthirst" | "soul_siphon" => (Drain, Hue::Blood, 2, M::None, "drain"),
        "light_hammer" => (Blunt, Hue::Holy, 3, M::None, "blunt"),
        // A distanza
        "shot" | "aimed_shot" => (Hit, Hue::Steel, 1, M::Arrow, "arrow"),
        "piercing_arrow" => (Pierce, Hue::Steel, 2, M::Arrow, "arrow"),
        "volley" => (Hit, Hue::Steel, 2, M::Arrow, "arrow"),
        "flame_arrow" => (Burst, Hue::Fire, 1, M::Arrow, "arrow"),
        "hush_arrow" => (Hit, Hue::Arcane, 1, M::Arrow, "arrow"),
        "mark_shot" => (Hit, Hue::Blood, 1, M::Arrow, "arrow"),
        "venom_dart" => (Bubbles, Hue::Poison, 1, M::Arrow, "arrow"),
        "nail_shot" => (Hit, Hue::Gold, 1, M::Arrow, "arrow"),
        "harpoon" => (Pierce, Hue::Steel, 2, M::Lance, "chain"),
        "lob" => (Blunt, Hue::Dust, 1, M::Flask, "throw"),
        "fire_grenade" | "blastmix" | "fire_bomb" => (Explosion, Hue::Fire, 2, M::Flask, "meteor"),
        "acid" => (Bubbles, Hue::Poison, 2, M::Flask, "throw"),
        "toxic_fumes" | "toxin_vial" | "miasma" => (Bubbles, Hue::Poison, 2, M::Flask, "poison"),
        "frost_vial" => (Crystals, Hue::Ice, 1, M::Flask, "ice"),
        "sleep_powder" => (Cloud, Hue::Arcane, 1, M::Flask, "throw"),
        "lead_vial" => (Blunt, Hue::Smoke, 1, M::Flask, "throw"),
        "water_flask" => (Splash, Hue::Water, 1, M::Flask, "water"),
        "gloom_vial" => (Cloud, Hue::Dark, 2, M::Flask, "dark"),
        "smoke_bomb" | "smoke_flask" => (Cloud, Hue::Smoke, 2, M::Flask, "smoke"),
        "thorn_seed" => (Roots, Hue::Life, 1, M::Flask, "root"),
        "holy_water" => (Splash, Hue::Holy, 1, M::Flask, "holy"),
        "stone_spear" | "landslide" => (Spikes, Hue::Earth, 2, M::Boulder, "earth"),
        // Supporto
        "bramble_snare" | "brambles" | "snare" => (Roots, Hue::Life, 1, M::None, "root"),
        "chains" => (Chains, Hue::Steel, 1, M::None, "chain"),
        "quicksand" => (Cloud, Hue::Dust, 2, M::None, "earth"),
        "aegis" | "shield_wall" | "bulwark" => (Shield, Hue::Gold, 1, M::None, "aegis"),
        "stoneskin" => (Shield, Hue::Earth, 1, M::None, "aegis"),
        "reactive_plate" => (Shield, Hue::Steel, 1, M::None, "aegis"),
        "light_veil" => (Shield, Hue::Holy, 1, M::None, "aegis"),
        "fate_veil" => (Shield, Hue::Arcane, 1, M::None, "aegis"),
        "ballad" | "war_song" | "hymn" => (Music, Hue::Life, 1, M::None, "song"),
        "lullaby" => (Music, Hue::Arcane, 1, M::Note, "song"),
        "dirge" | "elegy" => (Music, Hue::Dark, 1, M::Note, "song"),
        "rally" | "war_cry" | "roar" => (Buff, Hue::Blood, 2, M::None, "shout"),
        "tick" | "quicken" | "stasis" | "time_theft" | "rewind" | "time_push" | "hour_sand" => {
            (Clock, Hue::Time, 1, M::None, "clock")
        }
        "return" | "revive" => (Revive, Hue::Holy, 1, M::None, "revive"),
        "rain" => (Splash, Hue::Water, 1, M::None, "water"),
        "sea_mist" => (Cloud, Hue::Smoke, 1, M::None, "water"),
        "cloak" | "shadow_veil" => (Cloud, Hue::Dark, 1, M::None, "dark"),
        "curse" | "blood_pact" => (Debuff, Hue::Blood, 2, M::None, "doom"),
        "dragon_wings" | "wind_feather" => (Buff, Hue::Wind, 1, M::None, "flight"),
        "rage_serum" => (Buff, Hue::Blood, 1, M::None, "shout"),
        "inner_breath" => (Heal, Hue::Gold, 1, M::None, "heal"),
        "ether" | "sap" => (Heal, Hue::Water, 1, M::None, "mp"),
        "elixir" => (Heal, Hue::Gold, 2, M::None, "heal"),
        _ => return None,
    })
}

/// Magie che meritano il cerchio sotto chi le lancia.
fn needs_circle(d: &Ability) -> bool {
    match d.kind {
        Kind::Magic => !matches!(d.key, "blastmix"),
        Kind::Heal => d.mp_cost > 0,
        Kind::Support => {
            d.mp_cost > 0
                && !matches!(
                    d.key,
                    "roar" | "war_cry" | "rally" | "smoke_bomb" | "snare" | "reactive_plate"
                )
        }
        Kind::Physical => false,
    }
}

pub fn show(a: AbilityId) -> Show {
    let d = a.def();
    let power = d.power + if d.aoe >= 2 { 40 } else { 0 };
    let tier = if power >= 165 {
        3
    } else if power >= 120 || d.aoe >= 1 {
        2
    } else {
        1
    };
    let element = d.element.map(hue_of);
    let (prog, hue, tier, missile, sound) = special(d.key).unwrap_or_else(|| {
        let sound = d.element.map_or("magic", element_sound);
        match d.kind {
            Kind::Heal if d.revive => (Prog::Revive, Hue::Holy, 1, Missile::None, "revive"),
            Kind::Heal if d.restore_mp => (Prog::Heal, Hue::Water, 1, Missile::None, "mp"),
            Kind::Heal => (Prog::Heal, Hue::Life, tier, Missile::None, "heal"),
            Kind::Support if d.cleanse => (Prog::Heal, Hue::Holy, 1, Missile::None, "cleanse"),
            Kind::Support => {
                let e = d.effect.or(d.self_effect);
                let hue = element
                    .or(e.map(|e| hue_of_status(e.status)))
                    .unwrap_or(Hue::Arcane);
                let bad = e.is_some_and(|e| e.status.is_negative()) || d.ct < 0;
                (
                    if bad { Prog::Debuff } else { Prog::Buff },
                    hue,
                    1,
                    Missile::None,
                    "magic",
                )
            }
            Kind::Physical if d.ranged => (
                Prog::Hit,
                element.unwrap_or(Hue::Steel),
                tier,
                Missile::Arrow,
                "arrow",
            ),
            Kind::Physical => (
                Prog::Slash,
                element.unwrap_or(Hue::Steel),
                tier,
                Missile::None,
                if tier == 3 { "slash_heavy" } else { "slash" },
            ),
            Kind::Magic => {
                let (prog, orb) = match d.element {
                    Some(Element::Fire) => (Prog::Burst, Missile::Orb),
                    Some(Element::Ice) => (Prog::Crystals, Missile::Lance),
                    Some(Element::Thunder) => (Prog::Bolts, Missile::None),
                    Some(Element::Holy) => (Prog::Beam, Missile::None),
                    Some(Element::Water) => (Prog::Splash, Missile::Orb),
                    Some(Element::Earth) => (Prog::Spikes, Missile::Boulder),
                    Some(Element::Wind) => (
                        if d.aoe > 0 { Prog::Tornado } else { Prog::Nova },
                        Missile::Blade,
                    ),
                    Some(Element::Dark) => (Prog::Void, Missile::Orb),
                    None => (Prog::Nova, Missile::Orb),
                };
                (prog, element.unwrap_or(Hue::Arcane), tier, orb, sound)
            }
        }
    });
    let melee = d.kind == Kind::Physical && !d.ranged;
    let leap = matches!(d.key, "leap" | "dive_strike");
    Show {
        prog,
        hue,
        tier,
        // I proiettili non servono a chi agisce su di sé.
        missile: if d.range_max == 0 {
            Missile::None
        } else {
            missile
        },
        circle: needs_circle(d).then_some(hue),
        lunge: melee && !leap,
        leap,
        sound,
    }
}
