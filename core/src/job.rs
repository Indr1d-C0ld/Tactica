//! Mestiere delle armi: maestria di classe, talenti, reazioni ed eredità.
//!
//! - **Maestria:** ogni battaglia dà punti (MP di maestria) alla classe in cui
//!   si gioca; i punti fanno salire di grado, da 1 a 10.
//! - **Talenti:** ai gradi 2, 5 e 8 si sceglie una di due strade. Valgono solo
//!   quando l'unità è in quella classe.
//! - **Seconda scuola:** dal grado 3 di una classe se ne possono usare le
//!   abilità padroneggiate (e l'innata) anche da un'altra classe.
//! - **Reazione:** dal grado 4 si impara la reazione della classe; se ne porta
//!   in battaglia una sola, qualunque sia la classe attuale.
//! - **Eredità:** al grado 10 la classe lascia un piccolo dono permanente.

use crate::ability::Element;
use crate::class::{Class, Stats};
use crate::gear::Effect;
use crate::status::Status;

pub const MAX_RANK: i32 = 10;
/// Punti totali per arrivare a ogni grado (indice 0 = grado 1).
pub const RANK_POINTS: [i32; MAX_RANK as usize] =
    [0, 60, 150, 270, 420, 600, 810, 1050, 1320, 1620];
/// Grado che apre ciascuno dei tre livelli di talenti.
pub const TALENT_RANKS: [i32; 3] = [2, 5, 8];
pub const SECOND_SCHOOL_RANK: i32 = 3;
pub const REFLEX_RANK: i32 = 4;

pub fn rank_of(points: i32) -> i32 {
    RANK_POINTS.iter().filter(|&&p| points >= p).count().max(1) as i32
}

/// Punti mancanti al prossimo grado (`None` al massimo).
pub fn next_rank_at(points: i32) -> Option<i32> {
    RANK_POINTS.iter().copied().find(|&p| p > points)
}

/// Punti di maestria di una battaglia.
pub fn points_award(actions: i32, win: bool) -> i32 {
    20 + if win { 10 } else { 0 } + 2 * actions.min(10)
}

pub struct Talent {
    pub class: Class,
    /// 0, 1, 2: vedi `TALENT_RANKS`.
    pub tier: u8,
    /// Le due strade: 0 o 1.
    pub branch: u8,
    pub name: &'static str,
    pub stats: Stats,
    pub effects: &'static [Effect],
}

impl Talent {
    pub fn describe(&self) -> String {
        let mut v = Vec::new();
        let b = crate::gear::stats_text(&self.stats);
        if !b.is_empty() {
            v.push(b);
        }
        v.extend(self.effects.iter().map(|e| e.describe()));
        v.join("; ")
    }
}

pub static TALENTS: [Talent; 120] = [
    Talent {
        class: Class::Vanguard,
        tier: 0,
        branch: 0,
        name: "Spalle larghe",
        stats: Stats {
            max_hp: 12,
            def: 2,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Vanguard,
        tier: 0,
        branch: 1,
        name: "Mano pesante",
        stats: Stats::ZERO,
        effects: &[Effect::Might(8)],
    },
    Talent {
        class: Class::Vanguard,
        tier: 1,
        branch: 0,
        name: "Testuggine",
        stats: Stats::ZERO,
        effects: &[Effect::Guard(12)],
    },
    Talent {
        class: Class::Vanguard,
        tier: 1,
        branch: 1,
        name: "Colpo profondo",
        stats: Stats::ZERO,
        effects: &[Effect::Pierce(20)],
    },
    Talent {
        class: Class::Vanguard,
        tier: 2,
        branch: 0,
        name: "Ultimo baluardo",
        stats: Stats::ZERO,
        effects: &[Effect::Undying],
    },
    Talent {
        class: Class::Vanguard,
        tier: 2,
        branch: 1,
        name: "Furia del fronte",
        stats: Stats::ZERO,
        effects: &[Effect::LastStand(30)],
    },
    Talent {
        class: Class::Scout,
        tier: 0,
        branch: 0,
        name: "Passo leggero",
        stats: Stats {
            evade: 6,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Scout,
        tier: 0,
        branch: 1,
        name: "Occhio di lince",
        stats: Stats::ZERO,
        effects: &[Effect::Crit(10)],
    },
    Talent {
        class: Class::Scout,
        tier: 1,
        branch: 0,
        name: "Vista lunga",
        stats: Stats::ZERO,
        effects: &[Effect::Reach(1)],
    },
    Talent {
        class: Class::Scout,
        tier: 1,
        branch: 1,
        name: "Agguato",
        stats: Stats::ZERO,
        effects: &[Effect::Initiative(30)],
    },
    Talent {
        class: Class::Scout,
        tier: 2,
        branch: 0,
        name: "Doppia corda",
        stats: Stats::ZERO,
        effects: &[Effect::Double(25)],
    },
    Talent {
        class: Class::Scout,
        tier: 2,
        branch: 1,
        name: "Freccia letale",
        stats: Stats::ZERO,
        effects: &[Effect::CritDmg(40)],
    },
    Talent {
        class: Class::Arcanist,
        tier: 0,
        branch: 0,
        name: "Mente vasta",
        stats: Stats {
            max_mp: 15,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Arcanist,
        tier: 0,
        branch: 1,
        name: "Scintilla interiore",
        stats: Stats::ZERO,
        effects: &[Effect::Spell(8)],
    },
    Talent {
        class: Class::Arcanist,
        tier: 1,
        branch: 0,
        name: "Flusso",
        stats: Stats::ZERO,
        effects: &[Effect::ManaRegen(3)],
    },
    Talent {
        class: Class::Arcanist,
        tier: 1,
        branch: 1,
        name: "Fuoco greco",
        stats: Stats::ZERO,
        effects: &[
            Effect::Boost(Element::Fire, 15),
            Effect::Boost(Element::Thunder, 15),
        ],
    },
    Talent {
        class: Class::Arcanist,
        tier: 2,
        branch: 0,
        name: "Conduttore",
        stats: Stats::ZERO,
        effects: &[Effect::Potency(20)],
    },
    Talent {
        class: Class::Arcanist,
        tier: 2,
        branch: 1,
        name: "Sovraccarico",
        stats: Stats::ZERO,
        effects: &[Effect::Crit(15)],
    },
    Talent {
        class: Class::Mender,
        tier: 0,
        branch: 0,
        name: "Mani calde",
        stats: Stats::ZERO,
        effects: &[Effect::Healing(12)],
    },
    Talent {
        class: Class::Mender,
        tier: 0,
        branch: 1,
        name: "Pelle benedetta",
        stats: Stats {
            max_hp: 6,
            res: 3,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Mender,
        tier: 1,
        branch: 0,
        name: "Vocazione",
        stats: Stats::ZERO,
        effects: &[Effect::ManaRegen(4)],
    },
    Talent {
        class: Class::Mender,
        tier: 1,
        branch: 1,
        name: "Scudo di fede",
        stats: Stats::ZERO,
        effects: &[Effect::Ward(12)],
    },
    Talent {
        class: Class::Mender,
        tier: 2,
        branch: 0,
        name: "Luce che guida",
        stats: Stats::ZERO,
        effects: &[Effect::Healing(20)],
    },
    Talent {
        class: Class::Mender,
        tier: 2,
        branch: 1,
        name: "Ira dei giusti",
        stats: Stats::ZERO,
        effects: &[Effect::Boost(Element::Holy, 30)],
    },
    Talent {
        class: Class::Runeblade,
        tier: 0,
        branch: 0,
        name: "Filo runico",
        stats: Stats::ZERO,
        effects: &[Effect::Might(5), Effect::Spell(5)],
    },
    Talent {
        class: Class::Runeblade,
        tier: 0,
        branch: 1,
        name: "Sangue freddo",
        stats: Stats {
            max_hp: 5,
            ..Stats::ZERO
        },
        effects: &[Effect::Resist(Element::Ice)],
    },
    Talent {
        class: Class::Runeblade,
        tier: 1,
        branch: 0,
        name: "Lama assetata",
        stats: Stats::ZERO,
        effects: &[Effect::Drain(10)],
    },
    Talent {
        class: Class::Runeblade,
        tier: 1,
        branch: 1,
        name: "Runa di rottura",
        stats: Stats::ZERO,
        effects: &[Effect::Pierce(20)],
    },
    Talent {
        class: Class::Runeblade,
        tier: 2,
        branch: 0,
        name: "Eco della runa",
        stats: Stats::ZERO,
        effects: &[Effect::Double(20)],
    },
    Talent {
        class: Class::Runeblade,
        tier: 2,
        branch: 1,
        name: "Marchio runico",
        stats: Stats::ZERO,
        effects: &[Effect::OnHit(Status::Broken, 20, 2)],
    },
    Talent {
        class: Class::Warden,
        tier: 0,
        branch: 0,
        name: "Giuramento",
        stats: Stats {
            def: 2,
            res: 2,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Warden,
        tier: 0,
        branch: 1,
        name: "Peso della legge",
        stats: Stats::ZERO,
        effects: &[Effect::Might(8)],
    },
    Talent {
        class: Class::Warden,
        tier: 1,
        branch: 0,
        name: "Scudo vivente",
        stats: Stats::ZERO,
        effects: &[Effect::Guard(10), Effect::Ward(6)],
    },
    Talent {
        class: Class::Warden,
        tier: 1,
        branch: 1,
        name: "Penitenza",
        stats: Stats::ZERO,
        effects: &[Effect::Thorns(15)],
    },
    Talent {
        class: Class::Warden,
        tier: 2,
        branch: 0,
        name: "Incrollabile",
        stats: Stats::ZERO,
        effects: &[Effect::Tenacity(40)],
    },
    Talent {
        class: Class::Warden,
        tier: 2,
        branch: 1,
        name: "Sentenza divina",
        stats: Stats::ZERO,
        effects: &[Effect::Boost(Element::Holy, 25)],
    },
    Talent {
        class: Class::Shadowblade,
        tier: 0,
        branch: 0,
        name: "Passo felpato",
        stats: Stats {
            evade: 8,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Shadowblade,
        tier: 0,
        branch: 1,
        name: "Punti vitali",
        stats: Stats::ZERO,
        effects: &[Effect::Crit(10)],
    },
    Talent {
        class: Class::Shadowblade,
        tier: 1,
        branch: 0,
        name: "Veleno lento",
        stats: Stats::ZERO,
        effects: &[Effect::Potency(20)],
    },
    Talent {
        class: Class::Shadowblade,
        tier: 1,
        branch: 1,
        name: "Primo sangue",
        stats: Stats::ZERO,
        effects: &[Effect::Initiative(35)],
    },
    Talent {
        class: Class::Shadowblade,
        tier: 2,
        branch: 0,
        name: "Mietitore",
        stats: Stats::ZERO,
        effects: &[Effect::LifeOnKill(25)],
    },
    Talent {
        class: Class::Shadowblade,
        tier: 2,
        branch: 1,
        name: "Colpo al cuore",
        stats: Stats::ZERO,
        effects: &[Effect::CritDmg(50)],
    },
    Talent {
        class: Class::Dragoon,
        tier: 0,
        branch: 0,
        name: "Gambe d'acciaio",
        stats: Stats {
            max_hp: 6,
            jump: 1,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Dragoon,
        tier: 0,
        branch: 1,
        name: "Punta di drago",
        stats: Stats::ZERO,
        effects: &[Effect::Pierce(15)],
    },
    Talent {
        class: Class::Dragoon,
        tier: 1,
        branch: 0,
        name: "Scaglie",
        stats: Stats::ZERO,
        effects: &[Effect::Guard(8), Effect::Resist(Element::Fire)],
    },
    Talent {
        class: Class::Dragoon,
        tier: 1,
        branch: 1,
        name: "Slancio",
        stats: Stats {
            mov: 1,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Dragoon,
        tier: 2,
        branch: 0,
        name: "Sangue di drago",
        stats: Stats::ZERO,
        effects: &[Effect::Might(15)],
    },
    Talent {
        class: Class::Dragoon,
        tier: 2,
        branch: 1,
        name: "Ruggito antico",
        stats: Stats::ZERO,
        effects: &[Effect::Opening(Status::Fury, 2)],
    },
    Talent {
        class: Class::Bard,
        tier: 0,
        branch: 0,
        name: "Orecchio assoluto",
        stats: Stats {
            max_mp: 8,
            evade: 5,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Bard,
        tier: 0,
        branch: 1,
        name: "Voce piena",
        stats: Stats::ZERO,
        effects: &[Effect::Healing(12)],
    },
    Talent {
        class: Class::Bard,
        tier: 1,
        branch: 0,
        name: "Ritmo",
        stats: Stats {
            spd: 1,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Bard,
        tier: 1,
        branch: 1,
        name: "Tormentone",
        stats: Stats::ZERO,
        effects: &[Effect::Potency(20)],
    },
    Talent {
        class: Class::Bard,
        tier: 2,
        branch: 0,
        name: "Preludio",
        stats: Stats::ZERO,
        effects: &[Effect::Opening(Status::Haste, 2)],
    },
    Talent {
        class: Class::Bard,
        tier: 2,
        branch: 1,
        name: "Applausi",
        stats: Stats::ZERO,
        effects: &[Effect::ManaOnKill(12), Effect::Fortune(10)],
    },
    Talent {
        class: Class::Alchemist,
        tier: 0,
        branch: 0,
        name: "Tasche profonde",
        stats: Stats::ZERO,
        effects: &[Effect::Fortune(12)],
    },
    Talent {
        class: Class::Alchemist,
        tier: 0,
        branch: 1,
        name: "Miscele forti",
        stats: Stats::ZERO,
        effects: &[Effect::Spell(8)],
    },
    Talent {
        class: Class::Alchemist,
        tier: 1,
        branch: 0,
        name: "Anticorpi",
        stats: Stats::ZERO,
        effects: &[Effect::Immune(Status::Poison), Effect::Tenacity(15)],
    },
    Talent {
        class: Class::Alchemist,
        tier: 1,
        branch: 1,
        name: "Catalizzatore",
        stats: Stats::ZERO,
        effects: &[Effect::Boost(Element::Fire, 20)],
    },
    Talent {
        class: Class::Alchemist,
        tier: 2,
        branch: 0,
        name: "Quintessenza",
        stats: Stats::ZERO,
        effects: &[Effect::Healing(20)],
    },
    Talent {
        class: Class::Alchemist,
        tier: 2,
        branch: 1,
        name: "Corrosivo",
        stats: Stats::ZERO,
        effects: &[Effect::OnHit(Status::Broken, 25, 2)],
    },
    Talent {
        class: Class::Geomancer,
        tier: 0,
        branch: 0,
        name: "Radici profonde",
        stats: Stats::ZERO,
        effects: &[Effect::Regen(3)],
    },
    Talent {
        class: Class::Geomancer,
        tier: 0,
        branch: 1,
        name: "Voce della roccia",
        stats: Stats::ZERO,
        effects: &[Effect::Boost(Element::Earth, 15)],
    },
    Talent {
        class: Class::Geomancer,
        tier: 1,
        branch: 0,
        name: "Pelle di granito",
        stats: Stats::ZERO,
        effects: &[Effect::Guard(12)],
    },
    Talent {
        class: Class::Geomancer,
        tier: 1,
        branch: 1,
        name: "Linfa vitale",
        stats: Stats::ZERO,
        effects: &[Effect::ManaRegen(3)],
    },
    Talent {
        class: Class::Geomancer,
        tier: 2,
        branch: 0,
        name: "Passo della montagna",
        stats: Stats {
            mov: 1,
            jump: 1,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Geomancer,
        tier: 2,
        branch: 1,
        name: "Collera della terra",
        stats: Stats::ZERO,
        effects: &[Effect::Spell(15)],
    },
    Talent {
        class: Class::Summoner,
        tier: 0,
        branch: 0,
        name: "Cerchio saldo",
        stats: Stats {
            max_mp: 20,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Summoner,
        tier: 0,
        branch: 1,
        name: "Richiamo",
        stats: Stats::ZERO,
        effects: &[Effect::Spell(8)],
    },
    Talent {
        class: Class::Summoner,
        tier: 1,
        branch: 0,
        name: "Legame",
        stats: Stats::ZERO,
        effects: &[Effect::ManaRegen(5)],
    },
    Talent {
        class: Class::Summoner,
        tier: 1,
        branch: 1,
        name: "Spirito guardiano",
        stats: Stats::ZERO,
        effects: &[Effect::Ward(15)],
    },
    Talent {
        class: Class::Summoner,
        tier: 2,
        branch: 0,
        name: "Patto antico",
        stats: Stats::ZERO,
        effects: &[Effect::Reach(1)],
    },
    Talent {
        class: Class::Summoner,
        tier: 2,
        branch: 1,
        name: "Evocazione piena",
        stats: Stats::ZERO,
        effects: &[Effect::Spell(15)],
    },
    Talent {
        class: Class::Ascetic,
        tier: 0,
        branch: 0,
        name: "Corpo vuoto",
        stats: Stats {
            evade: 6,
            res: 1,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Ascetic,
        tier: 0,
        branch: 1,
        name: "Nocche di ferro",
        stats: Stats::ZERO,
        effects: &[Effect::Might(8)],
    },
    Talent {
        class: Class::Ascetic,
        tier: 1,
        branch: 0,
        name: "Spirito saldo",
        stats: Stats::ZERO,
        effects: &[Effect::Tenacity(30)],
    },
    Talent {
        class: Class::Ascetic,
        tier: 1,
        branch: 1,
        name: "Contrappasso",
        stats: Stats::ZERO,
        effects: &[Effect::Counter(20)],
    },
    Talent {
        class: Class::Ascetic,
        tier: 2,
        branch: 0,
        name: "Mille mani",
        stats: Stats::ZERO,
        effects: &[Effect::Double(25)],
    },
    Talent {
        class: Class::Ascetic,
        tier: 2,
        branch: 1,
        name: "Respiro eterno",
        stats: Stats::ZERO,
        effects: &[Effect::Regen(5)],
    },
    Talent {
        class: Class::Necromancer,
        tier: 0,
        branch: 0,
        name: "Freddo della tomba",
        stats: Stats {
            max_hp: 6,
            ..Stats::ZERO
        },
        effects: &[Effect::Resist(Element::Dark)],
    },
    Talent {
        class: Class::Necromancer,
        tier: 0,
        branch: 1,
        name: "Sussurri",
        stats: Stats::ZERO,
        effects: &[Effect::Boost(Element::Dark, 12)],
    },
    Talent {
        class: Class::Necromancer,
        tier: 1,
        branch: 0,
        name: "Raccolto",
        stats: Stats::ZERO,
        effects: &[Effect::LifeOnKill(20), Effect::ManaOnKill(8)],
    },
    Talent {
        class: Class::Necromancer,
        tier: 1,
        branch: 1,
        name: "Contagio",
        stats: Stats::ZERO,
        effects: &[Effect::Potency(25)],
    },
    Talent {
        class: Class::Necromancer,
        tier: 2,
        branch: 0,
        name: "Oltre la soglia",
        stats: Stats::ZERO,
        effects: &[Effect::Undying],
    },
    Talent {
        class: Class::Necromancer,
        tier: 2,
        branch: 1,
        name: "Notte fonda",
        stats: Stats::ZERO,
        effects: &[Effect::Boost(Element::Dark, 25)],
    },
    Talent {
        class: Class::Chronomancer,
        tier: 0,
        branch: 0,
        name: "Un passo avanti",
        stats: Stats::ZERO,
        effects: &[Effect::Initiative(30)],
    },
    Talent {
        class: Class::Chronomancer,
        tier: 0,
        branch: 1,
        name: "Secondi rubati",
        stats: Stats {
            spd: 1,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Chronomancer,
        tier: 1,
        branch: 0,
        name: "Orologio interno",
        stats: Stats::ZERO,
        effects: &[Effect::Immune(Status::Slow), Effect::ManaRegen(2)],
    },
    Talent {
        class: Class::Chronomancer,
        tier: 1,
        branch: 1,
        name: "Anticipo",
        stats: Stats {
            evade: 10,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Chronomancer,
        tier: 2,
        branch: 0,
        name: "Ora d'oro",
        stats: Stats::ZERO,
        effects: &[Effect::Opening(Status::Haste, 3)],
    },
    Talent {
        class: Class::Chronomancer,
        tier: 2,
        branch: 1,
        name: "Fine dei tempi",
        stats: Stats::ZERO,
        effects: &[Effect::Spell(15)],
    },
    Talent {
        class: Class::Bladedancer,
        tier: 0,
        branch: 0,
        name: "Grazia",
        stats: Stats {
            evade: 7,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Bladedancer,
        tier: 0,
        branch: 1,
        name: "Lame gemelle",
        stats: Stats::ZERO,
        effects: &[Effect::Double(12)],
    },
    Talent {
        class: Class::Bladedancer,
        tier: 1,
        branch: 0,
        name: "Battuta",
        stats: Stats::ZERO,
        effects: &[Effect::Crit(12)],
    },
    Talent {
        class: Class::Bladedancer,
        tier: 1,
        branch: 1,
        name: "Passo doppio",
        stats: Stats {
            mov: 1,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Bladedancer,
        tier: 2,
        branch: 0,
        name: "Estasi",
        stats: Stats::ZERO,
        effects: &[Effect::LastStand(30)],
    },
    Talent {
        class: Class::Bladedancer,
        tier: 2,
        branch: 1,
        name: "Crescendo",
        stats: Stats::ZERO,
        effects: &[Effect::CritDmg(45)],
    },
    Talent {
        class: Class::Berserker,
        tier: 0,
        branch: 0,
        name: "Cicatrici",
        stats: Stats {
            max_hp: 15,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Berserker,
        tier: 0,
        branch: 1,
        name: "Sangue alla testa",
        stats: Stats::ZERO,
        effects: &[Effect::Might(10)],
    },
    Talent {
        class: Class::Berserker,
        tier: 1,
        branch: 0,
        name: "Dolore dolce",
        stats: Stats::ZERO,
        effects: &[Effect::LastStand(25)],
    },
    Talent {
        class: Class::Berserker,
        tier: 1,
        branch: 1,
        name: "Massacro",
        stats: Stats::ZERO,
        effects: &[Effect::LifeOnKill(25)],
    },
    Talent {
        class: Class::Berserker,
        tier: 2,
        branch: 0,
        name: "Indomabile",
        stats: Stats::ZERO,
        effects: &[Effect::Undying],
    },
    Talent {
        class: Class::Berserker,
        tier: 2,
        branch: 1,
        name: "Carneficina",
        stats: Stats::ZERO,
        effects: &[Effect::Crit(20)],
    },
    Talent {
        class: Class::Engineer,
        tier: 0,
        branch: 0,
        name: "Corazza rinforzata",
        stats: Stats {
            def: 3,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Engineer,
        tier: 0,
        branch: 1,
        name: "Canna lunga",
        stats: Stats::ZERO,
        effects: &[Effect::Reach(1)],
    },
    Talent {
        class: Class::Engineer,
        tier: 1,
        branch: 0,
        name: "Punte temprate",
        stats: Stats::ZERO,
        effects: &[Effect::Pierce(20)],
    },
    Talent {
        class: Class::Engineer,
        tier: 1,
        branch: 1,
        name: "Officina da campo",
        stats: Stats::ZERO,
        effects: &[Effect::Fortune(15), Effect::Regen(2)],
    },
    Talent {
        class: Class::Engineer,
        tier: 2,
        branch: 0,
        name: "Caricatore rapido",
        stats: Stats::ZERO,
        effects: &[Effect::Double(25)],
    },
    Talent {
        class: Class::Engineer,
        tier: 2,
        branch: 1,
        name: "Polvere nera",
        stats: Stats::ZERO,
        effects: &[Effect::Boost(Element::Fire, 30)],
    },
    Talent {
        class: Class::Stormcaller,
        tier: 0,
        branch: 0,
        name: "Nuvola bassa",
        stats: Stats {
            evade: 6,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Stormcaller,
        tier: 0,
        branch: 1,
        name: "Carica",
        stats: Stats::ZERO,
        effects: &[
            Effect::Boost(Element::Thunder, 12),
            Effect::Boost(Element::Wind, 12),
        ],
    },
    Talent {
        class: Class::Stormcaller,
        tier: 1,
        branch: 0,
        name: "Occhio del ciclone",
        stats: Stats::ZERO,
        effects: &[Effect::Ward(12)],
    },
    Talent {
        class: Class::Stormcaller,
        tier: 1,
        branch: 1,
        name: "Alta marea",
        stats: Stats::ZERO,
        effects: &[Effect::Boost(Element::Water, 20)],
    },
    Talent {
        class: Class::Stormcaller,
        tier: 2,
        branch: 0,
        name: "Tempesta perfetta",
        stats: Stats::ZERO,
        effects: &[Effect::Potency(25)],
    },
    Talent {
        class: Class::Stormcaller,
        tier: 2,
        branch: 1,
        name: "Fulmine di ritorno",
        stats: Stats::ZERO,
        effects: &[Effect::Crit(18)],
    },
    Talent {
        class: Class::Oracle,
        tier: 0,
        branch: 0,
        name: "Terzo occhio",
        stats: Stats {
            max_mp: 8,
            res: 3,
            ..Stats::ZERO
        },
        effects: &[],
    },
    Talent {
        class: Class::Oracle,
        tier: 0,
        branch: 1,
        name: "Buon auspicio",
        stats: Stats::ZERO,
        effects: &[Effect::Fortune(15)],
    },
    Talent {
        class: Class::Oracle,
        tier: 1,
        branch: 0,
        name: "Fili del destino",
        stats: Stats::ZERO,
        effects: &[Effect::Tenacity(35)],
    },
    Talent {
        class: Class::Oracle,
        tier: 1,
        branch: 1,
        name: "Visione",
        stats: Stats::ZERO,
        effects: &[Effect::Spell(10)],
    },
    Talent {
        class: Class::Oracle,
        tier: 2,
        branch: 0,
        name: "Già visto",
        stats: Stats::ZERO,
        effects: &[Effect::Initiative(40)],
    },
    Talent {
        class: Class::Oracle,
        tier: 2,
        branch: 1,
        name: "Stella polare",
        stats: Stats::ZERO,
        effects: &[Effect::Boost(Element::Holy, 25), Effect::Healing(10)],
    },
];

/// Scelte di una classe: per livello, 0 = nessuna, 1 = prima strada, 2 = seconda.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Picks(pub [u8; 3]);

impl Picks {
    /// Scelte casuali consentite da un grado (avversari generati).
    pub fn random(rng: &mut crate::rng::Rng, rank: i32) -> Picks {
        let mut p = Picks::default();
        for (slot, need) in p.0.iter_mut().zip(TALENT_RANKS) {
            if rank >= need {
                *slot = 1 + rng.below(2) as u8;
            }
        }
        p
    }

    pub fn talents(self, class: Class) -> impl Iterator<Item = &'static Talent> {
        let start = class as usize * 6;
        (0..3).filter_map(move |t| {
            let p = self.0[t];
            (p == 1 || p == 2).then(|| &TALENTS[start + t * 2 + p as usize - 1])
        })
    }

    /// Tiene solo le scelte consentite dal grado.
    pub fn allowed(self, rank: i32) -> Picks {
        let mut p = self;
        for (t, &need) in TALENT_RANKS.iter().enumerate() {
            if rank < need || p.0[t] > 2 {
                p.0[t] = 0;
            }
        }
        p
    }
}

/// Talenti di una classe, in ordine (livello, strada).
pub fn talents_of(class: Class) -> &'static [Talent] {
    let s = class as usize * 6;
    &TALENTS[s..s + 6]
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reflex {
    /// Risponde ai colpi fisici ravvicinati con un attacco al 60%.
    Counter,
    /// I colpi fisici mancano il 12% in più.
    Sidestep,
    /// Il 30% dei danni subiti consuma MP al posto degli HP.
    ManaShield,
    /// Una volta per battaglia, sotto il 35% degli HP ne recupera il 25%.
    FirstAid,
    /// Colpito da una magia, recupera il 10% degli MP.
    SpellEater,
    /// Subisce il 12% di danni in meno.
    Wall,
    /// Una volta per battaglia, sotto metà degli HP entra in Ombra.
    Vanish,
    /// Una volta per battaglia sopravvive a un colpo mortale con 1 HP.
    DragonHeart,
    /// Quando è colpito, lui e gli alleati vicini recuperano il 4% degli HP.
    Refrain,
    /// Resiste a metà degli status negativi.
    Antidote,
    /// Dopo un colpo fisico ottiene Egida per un turno.
    Stoneform,
    /// Recupera 5 MP in più a ogni turno.
    SpiritLink,
    /// Schiva il 6% in più e risponde spesso ai colpi ravvicinati.
    Flow,
    /// Ogni volta che un'unità cade KO recupera il 10% degli HP e 6 MP.
    Harvest,
    /// Chi lo colpisce perde 12 punti di iniziativa.
    TimeSlip,
    /// Quando un colpo la manca guadagna 25 punti di iniziativa.
    Offbeat,
    /// Quando è colpito guadagna 10 punti di iniziativa.
    HotBlood,
    /// Chi lo colpisce da vicino si ritrova dei rovi sotto i piedi.
    Caltrops,
    /// Chi lo colpisce da vicino subisce una scossa.
    StaticCharge,
    /// Il primo colpo subito in ogni battaglia è dimezzato.
    Foresight,
}

impl Reflex {
    pub const ALL: [Reflex; 20] = [
        Reflex::Counter,
        Reflex::Sidestep,
        Reflex::ManaShield,
        Reflex::FirstAid,
        Reflex::SpellEater,
        Reflex::Wall,
        Reflex::Vanish,
        Reflex::DragonHeart,
        Reflex::Refrain,
        Reflex::Antidote,
        Reflex::Stoneform,
        Reflex::SpiritLink,
        Reflex::Flow,
        Reflex::Harvest,
        Reflex::TimeSlip,
        Reflex::Offbeat,
        Reflex::HotBlood,
        Reflex::Caltrops,
        Reflex::StaticCharge,
        Reflex::Foresight,
    ];

    /// Reazione insegnata da una classe.
    pub fn of(class: Class) -> Reflex {
        Self::ALL[class as usize]
    }

    /// Classe che la insegna.
    pub fn school(self) -> Class {
        Class::ALL[self as usize]
    }

    pub fn key(self) -> &'static str {
        match self {
            Reflex::Counter => "counter",
            Reflex::Sidestep => "sidestep",
            Reflex::ManaShield => "mana_shield",
            Reflex::FirstAid => "first_aid",
            Reflex::SpellEater => "spell_eater",
            Reflex::Wall => "wall",
            Reflex::Vanish => "vanish",
            Reflex::DragonHeart => "dragon_heart",
            Reflex::Refrain => "refrain",
            Reflex::Antidote => "antidote",
            Reflex::Stoneform => "stoneform",
            Reflex::SpiritLink => "spirit_link",
            Reflex::Flow => "flow",
            Reflex::Harvest => "harvest",
            Reflex::TimeSlip => "time_slip",
            Reflex::Offbeat => "offbeat",
            Reflex::HotBlood => "hot_blood",
            Reflex::Caltrops => "caltrops",
            Reflex::StaticCharge => "static_charge",
            Reflex::Foresight => "foresight",
        }
    }

    pub fn from_key(k: &str) -> Option<Reflex> {
        Self::ALL.into_iter().find(|r| r.key() == k)
    }

    pub fn name(self) -> &'static str {
        match self {
            Reflex::Counter => "Contrattacco",
            Reflex::Sidestep => "Scarto",
            Reflex::ManaShield => "Scudo di mana",
            Reflex::FirstAid => "Pronto soccorso",
            Reflex::SpellEater => "Divora magie",
            Reflex::Wall => "Muro",
            Reflex::Vanish => "Svanire",
            Reflex::DragonHeart => "Cuore di drago",
            Reflex::Refrain => "Ritornello",
            Reflex::Antidote => "Antidoto",
            Reflex::Stoneform => "Pelle di selce",
            Reflex::SpiritLink => "Vincolo",
            Reflex::Flow => "Flusso",
            Reflex::Harvest => "Mietitura",
            Reflex::TimeSlip => "Balzo nel tempo",
            Reflex::Offbeat => "Controtempo",
            Reflex::HotBlood => "Sangue caldo",
            Reflex::Caltrops => "Tagliola di riserva",
            Reflex::StaticCharge => "Carica statica",
            Reflex::Foresight => "Preveggenza",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Reflex::Counter => "Risponde ai colpi fisici ravvicinati con un attacco al 60%.",
            Reflex::Sidestep => "I colpi fisici mancano il 12% in più.",
            Reflex::ManaShield => "Il 30% dei danni subiti consuma MP al posto degli HP.",
            Reflex::FirstAid => {
                "Una volta per battaglia, sotto il 35% degli HP ne recupera il 25%."
            }
            Reflex::SpellEater => "Colpito da una magia, recupera il 10% degli MP.",
            Reflex::Wall => "Subisce il 12% di danni in meno.",
            Reflex::Vanish => "Una volta per battaglia, sotto metà degli HP entra in Ombra.",
            Reflex::DragonHeart => {
                "Una volta per battaglia sopravvive a un colpo mortale con 1 HP."
            }
            Reflex::Refrain => {
                "Quando è colpito, lui e gli alleati vicini recuperano il 4% degli HP."
            }
            Reflex::Antidote => "Resiste a metà degli status negativi.",
            Reflex::Stoneform => "Dopo un colpo fisico ottiene Egida per un turno.",
            Reflex::SpiritLink => "Recupera 5 MP in più a ogni turno.",
            Reflex::Flow => "Schiva il 6% in più e risponde spesso ai colpi ravvicinati.",
            Reflex::Harvest => "Ogni volta che un'unità cade KO recupera il 10% degli HP e 6 MP.",
            Reflex::TimeSlip => "Chi lo colpisce perde 12 punti di iniziativa.",
            Reflex::Offbeat => "Quando un colpo la manca guadagna 25 punti di iniziativa.",
            Reflex::HotBlood => "Quando è colpito guadagna 10 punti di iniziativa.",
            Reflex::Caltrops => "Chi lo colpisce da vicino si ritrova dei rovi sotto i piedi.",
            Reflex::StaticCharge => "Chi lo colpisce da vicino subisce una scossa.",
            Reflex::Foresight => "Il primo colpo subito in ogni battaglia è dimezzato.",
        }
    }

    /// Vale una volta sola per battaglia?
    pub fn once(self) -> bool {
        matches!(
            self,
            Reflex::FirstAid | Reflex::Vanish | Reflex::DragonHeart | Reflex::Foresight
        )
    }
}

/// Dono permanente di una classe portata al grado 10.
pub fn legacy(class: Class) -> Stats {
    match class {
        Class::Vanguard => Stats {
            atk: 2,
            ..Stats::ZERO
        },
        Class::Scout => Stats {
            evade: 2,
            ..Stats::ZERO
        },
        Class::Arcanist => Stats {
            mag: 2,
            ..Stats::ZERO
        },
        Class::Mender => Stats {
            res: 2,
            ..Stats::ZERO
        },
        Class::Runeblade => Stats {
            atk: 1,
            mag: 1,
            ..Stats::ZERO
        },
        Class::Warden => Stats {
            def: 2,
            ..Stats::ZERO
        },
        Class::Shadowblade => Stats {
            evade: 2,
            ..Stats::ZERO
        },
        Class::Dragoon => Stats {
            max_hp: 8,
            ..Stats::ZERO
        },
        Class::Bard => Stats {
            max_mp: 6,
            ..Stats::ZERO
        },
        Class::Alchemist => Stats {
            max_hp: 4,
            max_mp: 4,
            ..Stats::ZERO
        },
        Class::Geomancer => Stats {
            def: 1,
            res: 1,
            ..Stats::ZERO
        },
        Class::Summoner => Stats {
            max_mp: 8,
            ..Stats::ZERO
        },
        Class::Ascetic => Stats {
            atk: 1,
            evade: 1,
            ..Stats::ZERO
        },
        Class::Necromancer => Stats {
            mag: 2,
            ..Stats::ZERO
        },
        Class::Chronomancer => Stats {
            max_mp: 6,
            ..Stats::ZERO
        },
        Class::Bladedancer => Stats {
            atk: 1,
            evade: 1,
            ..Stats::ZERO
        },
        Class::Berserker => Stats {
            max_hp: 10,
            ..Stats::ZERO
        },
        Class::Engineer => Stats {
            def: 1,
            atk: 1,
            ..Stats::ZERO
        },
        Class::Stormcaller => Stats {
            mag: 1,
            max_mp: 4,
            ..Stats::ZERO
        },
        Class::Oracle => Stats {
            res: 2,
            ..Stats::ZERO
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_follow_class_order() {
        for (i, c) in Class::ALL.into_iter().enumerate() {
            assert_eq!(c as usize, i);
            assert_eq!(Reflex::of(c).school(), c);
            for (k, t) in talents_of(c).iter().enumerate() {
                assert_eq!(
                    (t.class, t.tier, t.branch),
                    (c, (k / 2) as u8, (k % 2) as u8)
                );
                assert!(!t.describe().is_empty(), "{}", t.name);
            }
        }
        for (i, r) in Reflex::ALL.into_iter().enumerate() {
            assert_eq!(r as usize, i);
            assert_eq!(Reflex::from_key(r.key()), Some(r));
        }
    }

    #[test]
    fn ranks_grow_with_points() {
        assert_eq!(rank_of(0), 1);
        assert_eq!(rank_of(59), 1);
        assert_eq!(rank_of(60), 2);
        assert_eq!(rank_of(100_000), MAX_RANK);
        assert_eq!(next_rank_at(0), Some(60));
        assert_eq!(next_rank_at(1620), None);
        assert_eq!(Picks([1, 2, 1]).allowed(5), Picks([1, 2, 0]));
    }
}
