//! Oggetti generati a caso, per provare il bottino e riempire un inventario.
//!
//!   cargo run --release -p tactica-core --example loot -- [quanti] [livello] [spinta] [seme]
//!
//! Scrive una chiave e un nome per riga.

use tactica_core::gear::roll_item;
use tactica_core::rng::Rng;

fn main() {
    let a: Vec<i64> = std::env::args()
        .skip(1)
        .filter_map(|x| x.parse().ok())
        .collect();
    let get = |i: usize, d: i64| a.get(i).copied().unwrap_or(d);
    let mut rng = Rng::new(get(3, 7) as u64);
    for _ in 0..get(0, 20) {
        let i = roll_item(&mut rng, get(1, 8) as i32, get(2, 0) as i32);
        println!("{}\t{}\t{}", i.key(), i.rarity().name(), i.name());
    }
}
