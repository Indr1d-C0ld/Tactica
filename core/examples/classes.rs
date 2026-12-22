//! Bilanciamento delle classi: squadre casuali di 4 fra tutte le classi,
//! livello 12, scuole padroneggiate. Per ogni classe: % di vittorie delle
//! squadre che la schierano, danni e cure medi.
//! Uso: cargo run --release -p tactica-core --example classes [N]

use std::collections::BTreeMap;

use tactica_core::class::Class;
use tactica_core::people::People;
use tactica_core::persona::Temper;
use tactica_core::rng::Rng;
use tactica_core::{Battle, BattleSetup, UnitSetup, ai, presets};

fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(600);
    // Le battaglie sono indipendenti: si dividono fra i processori.
    let threads = std::thread::available_parallelism().map_or(2, |p| (p.get() / 2).max(1)) as u64;
    let parts: Vec<Tally> = (0..threads)
        .map(|k| std::thread::spawn(move || simulate((k..n).step_by(threads as usize))))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect();
    let mut stats: BTreeMap<&str, [i64; 5]> = BTreeMap::new();
    let mut by_people: BTreeMap<&str, [i64; 2]> = BTreeMap::new();
    let mut by_temper: BTreeMap<&str, [i64; 2]> = BTreeMap::new();
    let mut draws = 0;
    for t in parts {
        draws += t.draws;
        merge(&mut stats, t.stats);
        merge(&mut by_people, t.people);
        merge(&mut by_temper, t.temper);
    }
    println!("Battaglie: {n}  pareggi: {draws}");
    println!(
        "{:<14} {:>8} {:>9} {:>9} {:>8}",
        "Classe", "Vitt. %", "Danni", "Cure", "KO"
    );
    let mut rows: Vec<_> = stats.into_iter().collect();
    rows.sort_by_key(|(_, e)| -(e[1] * 1000 / e[0].max(1)));
    for (name, e) in rows {
        let p = e[0].max(1);
        println!(
            "{name:<14} {:>7.1}% {:>9} {:>9} {:>8.2}",
            e[1] as f64 * 100.0 / p as f64,
            e[2] / p,
            e[3] / p,
            e[4] as f64 / p as f64
        );
    }
    for (title, map) in [("Popolo", by_people), ("Carattere", by_temper)] {
        println!("\n{title:<18} {:>8}", "Vitt. %");
        for (name, e) in map {
            println!(
                "{name:<18} {:>7.1}%",
                e[1] as f64 * 100.0 / e[0].max(1) as f64
            );
        }
    }
}

#[derive(Default)]
struct Tally {
    /// classe -> [presenze, vittorie, danni, cure, ko]
    stats: BTreeMap<&'static str, [i64; 5]>,
    people: BTreeMap<&'static str, [i64; 2]>,
    temper: BTreeMap<&'static str, [i64; 2]>,
    draws: i64,
}

fn merge<const N: usize>(
    into: &mut BTreeMap<&'static str, [i64; N]>,
    from: BTreeMap<&'static str, [i64; N]>,
) {
    for (k, v) in from {
        let e = into.entry(k).or_insert([0; N]);
        for (a, b) in e.iter_mut().zip(v) {
            *a += b;
        }
    }
}

fn simulate(seeds: impl Iterator<Item = u64>) -> Tally {
    let mut t = Tally::default();
    for seed in seeds {
        let mut rng = Rng::new(seed ^ 0xc1a5);
        let mut units = Vec::new();
        for team in 0..2u8 {
            for k in 0..4 {
                let c = Class::ALL[rng.below(Class::ALL.len() as u32) as usize];
                let mut u = UnitSetup::new(format!("{team}{k}"), team, c, 12)
                    .with_equipment(&presets::class_kit(c));
                u.mastered = c.learnable().to_vec();
                u.people = People::ALL[rng.below(People::ALL.len() as u32) as usize];
                u.temper = Some(Temper::roll(&mut rng, u.people, c));
                units.push(u);
            }
        }
        let (mut b, _) = Battle::new(&BattleSetup {
            seed,
            map: None,
            units,
            statutes: 2,
            objective: Default::default(),
            loot: Default::default(),
            omen: None,
        });
        ai::autoplay(&mut b, 30_000);
        let winner = b.winner().flatten();
        t.draws += winner.is_none() as i64;
        for u in &b.units {
            let won = (winner == Some(u.team)) as i64;
            let e = t.stats.entry(u.class.name()).or_default();
            e[0] += 1;
            e[1] += won;
            e[2] += u.tally.damage_dealt as i64;
            e[3] += u.tally.healing_done as i64;
            e[4] += u.tally.kills as i64;
            for e in [
                t.people.entry(u.people.name()).or_default(),
                t.temper.entry(u.temper().name()).or_default(),
            ] {
                e[0] += 1;
                e[1] += won;
            }
        }
    }
    t
}
