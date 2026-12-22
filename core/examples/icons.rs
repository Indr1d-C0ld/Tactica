//! Elenco dei nomi di icona che il gioco può chiedere, con il nome dell'oggetto.
//! Lo usa `tools/pixelart/icons.py --check` per trovare quelle che mancano.
use tactica_core::{consumable, craft::Material, gear, gem};

fn main() {
    for b in gear::BASES.iter() {
        println!("{}\t{}\t{:?}\t{:?}", b.code, b.noun, b.slot, b.family);
    }
    for l in gear::LEGENDS.iter() {
        println!("legend_{}\t{}\t{:?}\t{}", l.code, l.name, l.base, l.lore);
    }
    for k in gem::GemKind::ALL {
        println!("gem_{}\t{:?}", k.code(), k);
    }
    for c in consumable::CONSUMABLES.iter() {
        println!("use_{}\t{}\t{}", c.code, c.name, c.description);
    }
    for m in Material::ALL {
        println!("mat_{}\t{}", m.key(), m.name());
    }
}
