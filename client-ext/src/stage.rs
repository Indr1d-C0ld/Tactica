//! `TacticaFx`: il palcoscenico degli effetti visto da Godot. Tiene la tela,
//! avvia i programmi (`fx.rs`) e la consegna come immagine quando cambia.

use crate::fx::{self, Aura, Hue, P2, Prog, Stage, Weather, p2};
use crate::spells;
use godot::classes::{IRefCounted, Image, ImageTexture, RefCounted, image::Format};
use godot::prelude::*;
use serde_json::Value;
use tactica_core::ability::AbilityId;
use tactica_core::combo::Combo;
use tactica_core::status::Status;

#[derive(GodotClass)]
#[class(base = RefCounted)]
pub struct TacticaFx {
    stage: Stage,
    acc: f32,
    texture: Option<Gd<ImageTexture>>,
    size: (i32, i32),
    base: Base<RefCounted>,
}

fn p(v: Vector2) -> P2 {
    p2(v.x, v.y)
}

fn pts(v: &PackedVector2Array) -> Vec<P2> {
    v.as_slice().iter().map(|v| p(*v)).collect()
}

fn variant<T: serde::de::DeserializeOwned>(s: &GString) -> Option<T> {
    serde_json::from_value(Value::String(s.to_string())).ok()
}

fn prog(name: &str) -> Prog {
    match name {
        "levelup" => Prog::LevelUp,
        "loot" => Prog::Loot,
        "ko" => Prog::Ko,
        "revive" => Prog::Revive,
        "crit" => Prog::Crit,
        "buff" => Prog::Buff,
        "debuff" => Prog::Debuff,
        "heal" => Prog::Heal,
        "hit" => Prog::Hit,
        "blunt" => Prog::Blunt,
        "nova" => Prog::Nova,
        "shield" => Prog::Shield,
        "cloud" => Prog::Cloud,
        "burst" => Prog::Burst,
        "splash" => Prog::Splash,
        "circle" => Prog::Circle,
        "clock" => Prog::Clock,
        "claw" => Prog::Claw,
        "crystals" => Prog::Crystals,
        "bubbles" => Prog::Bubbles,
        "roots" => Prog::Roots,
        "beam" => Prog::Beam,
        "slash" => Prog::Slash,
        "drain" => Prog::Drain,
        _ => Prog::Nova,
    }
}

#[godot_api]
impl IRefCounted for TacticaFx {
    fn init(base: Base<RefCounted>) -> Self {
        TacticaFx {
            stage: Stage::new(960, 540),
            acc: 0.0,
            texture: None,
            size: (0, 0),
            base,
        }
    }
}

#[godot_api]
impl TacticaFx {
    #[func]
    fn resize(&mut self, w: i32, h: i32) {
        self.stage.resize(w, h);
    }

    /// Fa passare `delta` secondi; vero se l'immagine è cambiata.
    #[func]
    fn step(&mut self, delta: f64) -> bool {
        self.acc = (self.acc + delta as f32).min(4.0 / fx::FPS);
        let mut changed = false;
        while self.acc >= 1.0 / fx::FPS {
            self.acc -= 1.0 / fx::FPS;
            changed |= self.stage.step();
        }
        if changed {
            self.upload();
        }
        changed
    }

    fn upload(&mut self) {
        let cv = &self.stage.cv;
        let Some(img) = Image::create_from_data(
            cv.w,
            cv.h,
            false,
            Format::RGBA8,
            &PackedByteArray::from(cv.px.as_slice()),
        ) else {
            return;
        };
        match &mut self.texture {
            Some(t) if self.size == (cv.w, cv.h) => t.update(&img),
            _ => {
                self.texture = ImageTexture::create_from_image(&img);
                self.size = (cv.w, cv.h);
            }
        }
    }

    #[func]
    fn texture(&self) -> Option<Gd<ImageTexture>> {
        self.texture.clone()
    }

    #[func]
    fn shake(&self) -> f64 {
        f64::from(self.stage.shake)
    }

    #[func]
    fn is_busy(&self) -> bool {
        self.stage.is_busy()
    }

    /// La telecamera si è spostata: gli effetti in corso la seguono.
    #[func]
    fn shift(&mut self, d: Vector2) {
        self.stage.shift(d.x, d.y);
    }

    /// Presagio della battaglia (chiave) come clima; vuoto = nessuno.
    #[func]
    fn set_weather(&mut self, omen: GString) {
        self.stage.weather = Weather::from_omen(&omen.to_string());
    }

    /// Aure continue: `[[tipo, tinta, posizione], ...]`; il tipo è la chiave di
    /// uno status oppure `loot0`...`loot5` per gli oggetti a terra.
    #[func]
    fn set_auras(&mut self, list: VarArray) {
        self.stage.auras = list
            .iter_shared()
            .filter_map(|v| {
                let a = v.try_to::<VarArray>().ok()?;
                let kind = a.get(0)?.to::<GString>().to_string();
                let at = p(a.get(1)?.to::<Vector2>());
                let (kind, hue) = aura(&kind)?;
                Some(Aura { kind, hue, p: at })
            })
            .collect();
    }

    /// Abilità in scena. `from`: piedi di chi agisce; `at`: caselle colpite (la
    /// prima è il centro). Restituisce i secondi fino al colpo.
    #[func]
    fn cast(&mut self, ability: GString, from: Vector2, at: PackedVector2Array, delay: f64) -> f64 {
        let Some(a) = variant::<AbilityId>(&ability) else {
            return delay;
        };
        let s = spells::show(a);
        let d = a.def();
        let from = p(from);
        let at = pts(&at);
        let Some(&c) = at.first() else { return delay };
        let mut t = delay as f32;
        if let Some(h) = s.circle {
            self.stage
                .play(Prog::Circle, h, s.tier.min(2), vec![from], from, 1, t);
            t += 0.34;
        }
        let fly = self
            .stage
            .throw(s.missile, s.hue, from.off(0.0, -17.0), c.off(0.0, -14.0), t);
        let hits = d.hits.max(1);
        f64::from(
            self.stage
                .play(s.prog, s.hue, s.tier, at, from, hits, t + fly),
        )
    }

    /// Effetto singolo per nome (`levelup`, `loot`, `ko`, `crit`...) e tinta.
    #[func]
    fn effect(&mut self, name: GString, hue: GString, tier: i64, at: Vector2, delay: f64) {
        let at = p(at);
        self.stage.play(
            prog(&name.to_string()),
            Hue::from_key(&hue.to_string()),
            tier.clamp(1, 5) as u8,
            vec![at],
            at,
            1,
            delay as f32,
        );
    }

    /// Reazione fra elementi: tinta secondo la reazione.
    #[func]
    fn combo(&mut self, combo: GString, at: Vector2, delay: f64) {
        let hue = variant::<Combo>(&combo).map_or(Hue::Arcane, |c| match c {
            Combo::Conduct => Hue::Thunder,
            Combo::Freeze | Combo::Shatter => Hue::Ice,
            Combo::Steam => Hue::Smoke,
            Combo::Detonate | Combo::Spread => Hue::Fire,
            Combo::Mud => Hue::Earth,
            Combo::Exorcise => Hue::Holy,
            Combo::Wither => Hue::Dark,
        });
        let at = p(at);
        self.stage
            .play(Prog::Combo, hue, 2, vec![at], at, 1, delay as f32);
    }

    /// Status applicato: un bagliore della sua tinta, che sale o scende.
    #[func]
    fn status(&mut self, status: GString, at: Vector2, delay: f64) {
        let Some(s) = variant::<Status>(&status) else {
            return;
        };
        let prog = match s {
            Status::Frozen => Prog::Crystals,
            Status::Root => Prog::Roots,
            Status::Aegis | Status::Veil => Prog::Shield,
            Status::Poison | Status::Blight => Prog::Bubbles,
            Status::Doom => Prog::Eye,
            Status::Shadow => Prog::Cloud,
            Status::Wet => Prog::Splash,
            Status::Burn => Prog::Burst,
            Status::Slow | Status::Haste => Prog::Clock,
            s if s.is_negative() => Prog::Debuff,
            _ => Prog::Buff,
        };
        let at = p(at);
        self.stage.play(
            prog,
            spells::hue_of_status(s),
            1,
            vec![at],
            at,
            1,
            delay as f32,
        );
    }

    /// Atlante animato dei campi: `{"image", "frames", "w", "h"}`.
    #[func]
    fn field_atlas() -> VarDictionary {
        let mut d = VarDictionary::new();
        let (w, h, px) = fx::field_atlas();
        if let Some(i) =
            Image::create_from_data(w, h, false, Format::RGBA8, &PackedByteArray::from(px))
        {
            d.set("image", &i);
        }
        d.set("frames", fx::FIELD_FRAMES);
        d.set("w", fx::FIELD_W);
        d.set("h", fx::FIELD_H);
        d
    }
}

fn aura(kind: &str) -> Option<(u8, Hue)> {
    if let Some(r) = kind.strip_prefix("loot") {
        let r: u8 = r.parse().ok()?;
        let hue = [
            Hue::Steel,
            Hue::Life,
            Hue::Water,
            Hue::Dark,
            Hue::Fire,
            Hue::Blood,
        ][r.min(5) as usize];
        return Some((10 + r.min(5), hue));
    }
    let s = Status::from_key(kind)?;
    let k = match s {
        Status::Burn | Status::Fury => 0,
        Status::Poison | Status::Blight => 1,
        Status::Frozen | Status::Slow => 2,
        Status::Wet => 3,
        Status::Regen | Status::Haste | Status::Focus | Status::Flight => 4,
        Status::Doom | Status::Shadow | Status::Blind | Status::Weak => 5,
        Status::Marked => 6,
        Status::Sleep => 7,
        _ => return None,
    };
    Some((k, spells::hue_of_status(s)))
}
