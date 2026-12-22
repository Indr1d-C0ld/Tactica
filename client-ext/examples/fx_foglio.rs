//! Foglio di prova degli effetti, senza Godot: una riga per effetto, una
//! colonna ogni tanti passi.
//!
//! `cargo run --release -p tactica-godot --example fx_foglio -- uscita.ppm [filtro]`

#[path = "../src/fx.rs"]
#[allow(dead_code)]
mod fx;

use fx::{Hue, Missile, P2, Prog, Stage, Weather, p2};

const W: i32 = 190;
const H: i32 = 170;
const COLS: i32 = 9;
const EVERY: i32 = 4;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "fx.ppm".into());
    let filter = args.next().unwrap_or_default();
    use Prog::*;
    let one = |c: P2| vec![c];
    let area = |c: P2| {
        vec![
            c,
            c.off(16.0, 8.0),
            c.off(-16.0, 8.0),
            c.off(16.0, -8.0),
            c.off(-16.0, -8.0),
        ]
    };
    let rows: Vec<(&str, Prog, Hue, u8, bool, Missile)> = vec![
        ("fiamma", Burst, Hue::Fire, 1, false, Missile::Orb),
        ("inferno", Burst, Hue::Fire, 3, true, Missile::None),
        ("esplosione", Explosion, Hue::Fire, 2, true, Missile::Flask),
        ("gelo", Crystals, Hue::Ice, 1, false, Missile::Lance),
        ("gelo3", Crystals, Hue::Ice, 3, true, Missile::None),
        ("folgore", Bolts, Hue::Thunder, 1, false, Missile::None),
        ("folgore3", Bolts, Hue::Thunder, 3, true, Missile::None),
        ("luce", Beam, Hue::Holy, 2, true, Missile::None),
        ("acqua", Splash, Hue::Water, 2, true, Missile::Orb),
        ("onda", Wave, Hue::Water, 2, true, Missile::None),
        ("roccia", Spikes, Hue::Earth, 2, false, Missile::Boulder),
        ("terremoto", Quake, Hue::Earth, 3, true, Missile::None),
        ("vento", Tornado, Hue::Wind, 2, false, Missile::Blade),
        ("ombra", Void, Hue::Dark, 2, true, Missile::Orb),
        ("arcano", Nova, Hue::Arcane, 2, false, Missile::Orb),
        ("cura", Heal, Hue::Life, 1, false, Missile::None),
        ("buff", Buff, Hue::Gold, 1, false, Missile::None),
        ("debuff", Debuff, Hue::Dark, 1, false, Missile::None),
        ("bolle", Bubbles, Hue::Poison, 1, true, Missile::Flask),
        ("sifone", Drain, Hue::Blood, 1, false, Missile::None),
        ("taglio", Slash, Hue::Steel, 1, false, Missile::None),
        ("taglio3", Slash, Hue::Fire, 3, false, Missile::None),
        ("affondo", Pierce, Hue::Steel, 2, false, Missile::None),
        ("botta", Blunt, Hue::Gold, 2, false, Missile::None),
        ("freccia", Hit, Hue::Steel, 1, false, Missile::Arrow),
        ("musica", Music, Hue::Life, 1, true, Missile::Note),
        ("tempo", Clock, Hue::Time, 1, false, Missile::None),
        ("fumo", Cloud, Hue::Smoke, 1, true, Missile::None),
        ("meteora", Meteor, Hue::Fire, 3, true, Missile::None),
        ("bufera", Blizzard, Hue::Ice, 3, true, Missile::None),
        ("tempesta", Storm, Hue::Thunder, 3, true, Missile::None),
        ("spada", Sword, Hue::Holy, 3, true, Missile::None),
        ("stella", Star, Hue::Holy, 3, true, Missile::None),
        ("rinascita", Revive, Hue::Holy, 1, false, Missile::None),
        ("livello", LevelUp, Hue::Gold, 1, false, Missile::None),
        ("bottino", Loot, Hue::Gold, 4, false, Missile::None),
        ("ko", Ko, Hue::Smoke, 1, false, Missile::None),
        ("critico", Crit, Hue::Gold, 1, false, Missile::None),
        ("reazione", Combo, Hue::Fire, 1, false, Missile::None),
        ("artigli", Claw, Hue::Blood, 1, false, Missile::None),
        ("catene", Chains, Hue::Steel, 1, false, Missile::None),
        ("scudo", Shield, Hue::Ice, 1, false, Missile::None),
        ("rovi", Roots, Hue::Life, 1, true, Missile::None),
        ("occhio", Eye, Hue::Time, 1, false, Missile::None),
        ("spirito", Spirit, Hue::Fire, 3, true, Missile::None),
        ("spirito_gelo", Spirit, Hue::Ice, 3, true, Missile::None),
    ];
    let mut sheet: Vec<u8> = Vec::new();
    let mut n = 0;
    let bg = |x: i32, y: i32| -> [f32; 3] {
        // Prato a rombi 32x16.
        let (a, b) = ((x + 2 * y) / 32, (x - 2 * y + 640) / 32);
        if (a + b) % 2 == 0 {
            [78.0, 112.0, 66.0]
        } else {
            [68.0, 100.0, 60.0]
        }
    };
    let emit = |st: &Stage, buf: &mut Vec<Vec<u8>>, unit: Option<P2>| {
        for y in 0..H {
            for x in 0..W {
                let i = ((y * W + x) * 4) as usize;
                let p = &st.cv.px[i..i + 4];
                let mut b = bg(x, y);
                if let Some(u) = unit {
                    let (dx, dy) = (x as f32 - u.x, u.y - y as f32);
                    if dx.abs() < 6.0 && (0.0..26.0).contains(&dy) {
                        b = [60.0, 70.0, 130.0];
                    }
                }
                let k = 1.0 - p[3] as f32 / 255.0;
                for j in 0..3 {
                    buf[y as usize].push((p[j] as f32 + b[j] * k).min(255.0) as u8);
                }
            }
        }
    };
    for (name, prog, hue, tier, wide, mis) in rows {
        if !name.contains(&filter) {
            continue;
        }
        let mut st = Stage::new(W, H);
        let c = p2(110.0, 128.0);
        let from = p2(30.0, 140.0);
        let d = st.throw(mis, hue, from.off(0.0, -15.0), c.off(0.0, -15.0), 0.0);
        let at = if wide { area(c) } else { one(c) };
        st.play(
            prog,
            hue,
            tier,
            at,
            from,
            if name == "taglio" { 2 } else { 1 },
            d * 0.0,
        );
        let mut buf: Vec<Vec<u8>> = vec![Vec::new(); H as usize];
        for _ in 0..COLS {
            for _ in 0..EVERY {
                st.step();
            }
            emit(&st, &mut buf, Some(c));
        }
        for r in buf {
            sheet.extend(r);
        }
        n += 1;
    }
    if filter == "clima" {
        for w in [
            Weather::Rain,
            Weather::Fog,
            Weather::Snow,
            Weather::Embers,
            Weather::Leaves,
            Weather::Wind,
            Weather::RedMoon,
            Weather::Witch,
            Weather::Gold,
            Weather::Light,
            Weather::Sparks,
            Weather::Rage,
        ] {
            let mut st = Stage::new(W, H);
            st.weather = w;
            for k in 0..6 {
                st.auras.push(fx::Aura {
                    kind: 10 + k,
                    hue: [
                        Hue::Smoke,
                        Hue::Life,
                        Hue::Water,
                        Hue::Dark,
                        Hue::Gold,
                        Hue::Blood,
                    ][k as usize],
                    p: p2(20.0 + 30.0 * k as f32, 130.0),
                });
            }
            let mut buf: Vec<Vec<u8>> = vec![Vec::new(); H as usize];
            for _ in 0..COLS {
                for _ in 0..EVERY {
                    st.step();
                }
                emit(&st, &mut buf, None);
            }
            for r in buf {
                sheet.extend(r);
            }
            n += 1;
        }
    }
    if n > 0 {
        let mut f = format!("P6\n{} {}\n255\n", W * COLS, H * n).into_bytes();
        f.extend(sheet);
        std::fs::write(&out, f).expect("scrittura");
    }
    let (w, h, px) = fx::field_atlas();
    let mut f = format!("P6\n{w} {h}\n255\n").into_bytes();
    for (i, p) in px.as_chunks::<4>().0.iter().enumerate() {
        let k = p[3] as f32 / 255.0;
        let b = if (i as i32 % w / 16 + i as i32 / w / 16) % 2 == 0 {
            60.0
        } else {
            80.0
        };
        for v in &p[..3] {
            f.push((*v as f32 * k + b * (1.0 - k)) as u8);
        }
    }
    std::fs::write(format!("{out}.campi.ppm"), f).expect("scrittura");
    // Quanto costa un passo a schermo intero.
    for (name, w, prog) in [
        ("nebbia", Weather::Fog, None),
        ("pioggia", Weather::Rain, None),
        ("raggi", Weather::Light, None),
        ("spirito", Weather::None, Some(Prog::Spirit)),
        ("meteora", Weather::None, Some(Prog::Meteor)),
        ("bufera", Weather::None, Some(Prog::Blizzard)),
    ] {
        let mut st = Stage::new(960, 540);
        st.weather = w;
        let c = p2(480.0, 300.0);
        if let Some(p) = prog {
            st.play(p, Hue::Fire, 3, area(c), c, 1, 0.0);
        }
        let t = std::time::Instant::now();
        for _ in 0..40 {
            st.step();
        }
        eprintln!("{name}: passo medio {:?}", t.elapsed() / 40);
    }
}
