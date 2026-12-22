//! Mercanti guidati dall'IA: otto personaggi con gusti, carattere, scorte del
//! giorno, borsa, pazienza e memoria di chi li tratta bene.
//!
//! - **Bottega del mercante:** scorte diverse ogni giorno e per ogni giocatore,
//!   secondo il livello della sua squadra e la fiducia guadagnata.
//! - **Trattativa:** si propone un prezzo; ognuno ha un margine segreto, si
//!   sposta poco alla volta, si offende per le offerte ridicole e a un certo
//!   punto smette di trattare.
//! - **Commesse:** ogni giorno chiede qualcosa e lo paga più del valore.
//! - **Mercato:** compra, vende e rilancia anche fra le inserzioni dei
//!   giocatori, con un tetto di spesa giornaliero (`tick`).

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool};
use tactica_core::craft::Material;
use tactica_core::gear::{self, BASES, Gear, ItemRef, LEGENDS, Rarity, TIERS, tier_for_level};
use tactica_core::gem;
use tactica_core::item::Slot;
use tactica_core::persona::Temper;
use tactica_core::rng::Rng;

use crate::AppState;
use crate::auth::AuthUser;
use crate::db::{self, Named, now};
use crate::error::{ApiError, ApiResult};
use crate::goods::{self, Good, GoodInfo};
use crate::market::{self, Want};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trade {
    Weapons,
    Armor,
    Alchemy,
    Scrolls,
    Jewels,
    /// Merce maledetta, senza domande.
    Shady,
    /// Un solo pezzo unico al giorno, e poco altro.
    Antiques,
    /// Materiali e catalizzatori; passa un giorno su tre.
    Caravan,
}

/// Battute: saluto, accordo, controproposta, offesa, pazienza finita, commessa.
struct Lines {
    greet: [&'static str; 3],
    deal: [&'static str; 2],
    counter: [&'static str; 3],
    insult: [&'static str; 2],
    fed_up: &'static str,
    contract: &'static str,
}

pub struct Merchant {
    pub key: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub place: &'static str,
    pub story: &'static str,
    pub trade: Trade,
    pub temper: Temper,
    /// Aspetto del ritratto: classe e popolo.
    pub class: &'static str,
    pub people: &'static str,
    /// Prezzo di vendita in % del valore.
    greed: i32,
    /// Margine segreto nelle trattative (%).
    give: i32,
    /// Proposte sopportate in un giorno.
    patience: i32,
    /// Monete che può spendere in un giorno: dal giocatore e sul mercato.
    purse: i64,
    lines: Lines,
}

pub static MERCHANTS: [Merchant; 8] = [
    Merchant {
        key: "brisca",
        name: "Brisca Nerofumo",
        title: "maestra d'armi",
        place: "Fucina al Crocevia",
        story: "Ha forgiato la sua prima lama a nove anni e la usa ancora per tagliare il pane.",
        trade: Trade::Weapons,
        temper: Temper::Honorable,
        class: "vanguard",
        people: "stonekin",
        greed: 118,
        give: 14,
        patience: 4,
        purse: 1400,
        lines: Lines {
            greet: [
                "Occhio alle dita: quelle sono affilate davvero.",
                "Se cerchi un giocattolo hai sbagliato porta.",
                "Il fuoco è caldo e io sono di buon umore. Approfittane.",
            ],
            deal: [
                "Affare fatto. Trattala bene.",
                "Giusto prezzo, stretta di mano.",
            ],
            counter: [
                "Il ferro costa. Scendo fin qui.",
                "Per te limo qualcosa, non di più.",
                "Hai occhio. Facciamo così.",
            ],
            insult: [
                "Con quella cifra ti vendo il manico.",
                "Ho clienti che offendono meglio di così.",
            ],
            fed_up: "Basta. O la compri o la posi.",
            contract: "Mi serve questo per finire un lavoro. Pago bene chi è puntuale.",
        },
    },
    Merchant {
        key: "odilone",
        name: "Odilone Tresca",
        title: "armaiolo",
        place: "Bottega dei Sette Scudi",
        story: "Ogni corazza che vende l'ha provata addosso, di solito mentre qualcuno la colpiva.",
        trade: Trade::Armor,
        temper: Temper::Protector,
        class: "warden",
        people: "human",
        greed: 115,
        give: 16,
        patience: 5,
        purse: 1300,
        lines: Lines {
            greet: [
                "Prima la testa, poi il petto. Il resto ricresce.",
                "Vieni, ti prendo le misure.",
                "Oggi ho roba che ferma una carica.",
            ],
            deal: ["Ti terrà insieme, vedrai.", "Bene. E allaccia le cinghie."],
            counter: [
                "La tua pelle vale di più, però capisco.",
                "Tolgo il costo della lucidatura.",
                "Un passo verso di te lo faccio.",
            ],
            insult: [
                "Con quei soldi ti fasci di paglia.",
                "Mia nonna in armatura tratta meglio.",
            ],
            fed_up: "Il prezzo è quello. Mi si raffredda la minestra.",
            contract: "Un cavaliere aspetta una consegna. Mi aiuti?",
        },
    },
    Merchant {
        key: "vesna",
        name: "Vesna delle Ampolle",
        title: "alchimista",
        place: "Il Lambicco Storto",
        story: "Assaggia tutto quello che distilla. Per questo ride da sola.",
        trade: Trade::Alchemy,
        temper: Temper::Careful,
        class: "alchemist",
        people: "sylvan",
        greed: 108,
        give: 18,
        patience: 5,
        purse: 900,
        lines: Lines {
            greet: [
                "Non toccare la boccetta verde. Nemmeno guardarla.",
                "Sai di fumo: battaglia o cucina?",
                "Oggi sconto sui rimedi. Quasi tutti funzionano.",
            ],
            deal: ["Agitare prima dell'uso.", "Bevila lontano da casa mia."],
            counter: [
                "Il vetro da solo costa di più... ma via.",
                "Levo il tappo d'argento e scendo.",
                "Mi fai simpatia, purtroppo.",
            ],
            insult: [
                "Per quella cifra ti lascio annusare il tappo.",
                "Questa me la segno sul registro degli avari.",
            ],
            fed_up: "Shh. Sta bollendo, non posso più ascoltarti.",
            contract: "Mi manca un ingrediente e il fuoco è già acceso!",
        },
    },
    Merchant {
        key: "ottavio",
        name: "Ottavio Cartafina",
        title: "copista",
        place: "Lo Scriptorium di Sotto",
        story: "Sostiene di aver copiato ogni pergamena del regno, errori compresi.",
        trade: Trade::Scrolls,
        temper: Temper::Lawful,
        class: "arcanist",
        people: "human",
        greed: 112,
        give: 10,
        patience: 3,
        purse: 900,
        lines: Lines {
            greet: [
                "Mani pulite, voce bassa.",
                "Le pergamene mordono, se lette al contrario.",
                "Ho appena finito di asciugare l'inchiostro.",
            ],
            deal: ["Firmi qui. E qui. E qui.", "Registrato in triplice copia."],
            counter: [
                "Il tariffario prevede un'eccezione: eccola.",
                "Articolo quattro: sconto di cortesia.",
                "Correggo la cifra, una volta sola.",
            ],
            insult: [
                "Un errore di calcolo, spero.",
                "Quella cifra non esiste in nessun registro.",
            ],
            fed_up: "La trattativa è chiusa e archiviata.",
            contract: "Una richiesta ufficiale, timbrata e pagata in anticipo da altri.",
        },
    },
    Merchant {
        key: "opale",
        name: "Madama Opale",
        title: "gioielliera",
        place: "La Vetrina Cieca",
        story: "Riconosce una gemma falsa dal rumore che fa cadendo. E una persona falsa dal passo.",
        trade: Trade::Jewels,
        temper: Temper::Cunning,
        class: "geomancer",
        people: "undine",
        greed: 128,
        give: 24,
        patience: 6,
        purse: 1800,
        lines: Lines {
            greet: [
                "Guardare è gratis. I primi tre minuti.",
                "Che mani interessanti. Vuote, ma interessanti.",
                "Questa pietra ti stava aspettando, gioia.",
            ],
            deal: [
                "Ti dona. Mi donano anche le tue monete.",
                "Un piacere farmi derubare da te.",
            ],
            counter: [
                "Oh, che coraggio. Allora diciamo così.",
                "Sospiro... e scendo.",
                "Mi strappi il cuore e uno sconto.",
            ],
            insult: [
                "Rido. Ecco, ho riso.",
                "Con quello compri il riflesso, tesoro.",
            ],
            fed_up: "Il gioco era bello finché era breve.",
            contract: "Una cliente capricciosa vuole proprio questo. Accontentiamola.",
        },
    },
    Merchant {
        key: "zaffo",
        name: "Zaffo Malacorda",
        title: "ricettatore",
        place: "Dietro la Terza Cassa",
        story: "Giura che è tutto suo. Lo giura spesso, e a persone diverse.",
        trade: Trade::Shady,
        temper: Temper::Greedy,
        class: "shadowblade",
        people: "sylvan",
        greed: 92,
        give: 12,
        patience: 3,
        purse: 1600,
        lines: Lines {
            greet: [
                "Non ci siamo mai visti. Cosa ti serve?",
                "Parla piano. Anzi, indica.",
                "Merce fresca. Il proprietario, un po' meno.",
            ],
            deal: [
                "Sparisci. E buona fortuna, con quella.",
                "Se scotta, è normale.",
            ],
            counter: [
                "Rischio la forca per questo prezzo...",
                "Facciamo in fretta: ultimo ritocco.",
                "Va bene, va bene, non alzare la voce.",
            ],
            insult: [
                "Vuoi anche la mia camicia?",
                "Ti conviene non farti rivedere col buio.",
            ],
            fed_up: "Arrivano le guardie. Prendere o lasciare.",
            contract: "Un amico di un amico cerca questo. Niente domande, monete buone.",
        },
    },
    Merchant {
        key: "anselmo",
        name: "Ser Anselmo Quercianera",
        title: "antiquario",
        place: "Il Museo Privato",
        story: "Conosce la storia di ogni oggetto e la racconta, anche se non gliela si chiede.",
        trade: Trade::Antiques,
        temper: Temper::Honorable,
        class: "runeblade",
        people: "winged",
        greed: 125,
        give: 12,
        patience: 3,
        purse: 4000,
        lines: Lines {
            greet: [
                "Questa lama ha visto tre re. Uno solo da vivo.",
                "Entri, entri. Non si appoggi al trono.",
                "Oggi espongo un pezzo che non dovrei vendere.",
            ],
            deal: [
                "Ne abbia cura più di quanta ne ebbi io.",
                "La storia continua con lei.",
            ],
            counter: [
                "Per un vero intenditore, un ritocco.",
                "Mi duole, ma acconsento.",
                "La passione non ha prezzo. Questo sì: eccolo.",
            ],
            insult: [
                "Fingerò di non avere sentito.",
                "Il fermacarte, forse, a quella cifra.",
            ],
            fed_up: "La visita al museo termina qui.",
            contract: "Alla mia collezione manca un pezzo. Lei saprebbe trovarlo?",
        },
    },
    Merchant {
        key: "mirrun",
        name: "Mirrun Passolungo",
        title: "guida della carovana",
        place: "La Carovana del Sale",
        story: "Attraversa il deserto tre volte l'anno perché, dice, a casa si annoia.",
        trade: Trade::Caravan,
        temper: Temper::Commander,
        class: "scout",
        people: "stonekin",
        greed: 105,
        give: 20,
        patience: 5,
        purse: 2200,
        lines: Lines {
            greet: [
                "Si riparte all'alba: compra adesso o fra tre giorni.",
                "Ho sabbia negli stivali e meraviglie nei sacchi.",
                "Da dove vengo io, questo si scambia con l'acqua.",
            ],
            deal: [
                "Il cammello ringrazia: pesa meno.",
                "Buona strada e acqua fresca!",
            ],
            counter: [
                "Meno peso da portare: scendo.",
                "Nel deserto si tratta così. Guarda.",
                "Tu mi piaci. Il mio cammello meno, ma decido io.",
            ],
            insult: [
                "Il cammello ha sputato per meno.",
                "Con quello ti vendo la sabbia.",
            ],
            fed_up: "Il sole cala. Ultimo prezzo.",
            contract: "Alla prossima oasi aspettano questo carico. Lo riempiamo insieme?",
        },
    },
];

pub fn find(key: &str) -> Option<&'static Merchant> {
    MERCHANTS.iter().find(|m| m.key == key)
}

/// Fiducia: punti per ciascun livello (0-5).
pub const TRUST_AT: [i64; 6] = [0, 20, 60, 140, 280, 500];
/// Prezzi estremi raggiungibili trattando (% del valore): comprare e rivendere
/// allo stesso banco non deve mai rendere.
const LOWEST_BUY_PCT: i64 = 88;
const HIGHEST_SELL_PCT: i64 = 80;
const CONTRACT_TRUST: i64 = 25;

fn trust_level(points: i64) -> i32 {
    TRUST_AT.iter().filter(|&&t| points >= t).count().max(1) as i32 - 1
}

pub fn today() -> i64 {
    now().div_euclid(86_400)
}

impl Merchant {
    fn index(&self) -> u64 {
        MERCHANTS.iter().position(|m| m.key == self.key).unwrap() as u64
    }

    /// Fra quanti giorni riapre (0 = c'è).
    fn away(&self, day: i64) -> i64 {
        if self.trade == Trade::Caravan {
            (3 - day.rem_euclid(3)) % 3
        } else {
            0
        }
    }

    fn rng(&self, day: i64, account: i64, salt: u64) -> Rng {
        Rng::new(
            (day as u64)
                .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                .wrapping_add((account as u64).wrapping_mul(0x0100_0000_01b3))
                .wrapping_add(self.index() * 7919 + salt),
        )
    }

    /// Umore del giorno: da -4 a +4 punti di prezzo.
    fn mood(&self, day: i64) -> i32 {
        self.rng(day, 0, 77).below(9) as i32 - 4
    }

    /// Compra questo genere di cose?
    pub fn likes(&self, g: &Good) -> bool {
        match (self.trade, g) {
            (Trade::Caravan | Trade::Shady, _) => true,
            (Trade::Weapons, Good::Item(i)) => i.slot() == Slot::Weapon,
            (Trade::Weapons, Good::Material(m)) => {
                matches!(m, Material::Metal | Material::Wood | Material::Ember)
            }
            (Trade::Armor, Good::Item(i)) => matches!(i.slot(), Slot::Armor | Slot::Head),
            (Trade::Armor, Good::Material(m)) => {
                matches!(m, Material::Metal | Material::Leather | Material::Cloth)
            }
            (Trade::Alchemy, Good::Item(i)) => i.consumable().is_some_and(|c| !c.def().scroll),
            (Trade::Alchemy, Good::Material(m)) => {
                matches!(m, Material::Herbs) || m.key().starts_with("ess_")
            }
            (Trade::Scrolls, Good::Item(i)) => i.consumable().is_some_and(|c| c.def().scroll),
            (Trade::Scrolls, Good::Material(m)) => {
                matches!(m, Material::Paper | Material::ArcaneDust)
            }
            (Trade::Jewels, Good::Item(i)) => matches!(i.slot(), Slot::Accessory | Slot::Gem),
            (Trade::Jewels, Good::Material(m)) => matches!(m, Material::Gems),
            (Trade::Antiques, Good::Item(i)) => i
                .gear()
                .is_some_and(|g| g.rarity >= Rarity::Epic || g.set().is_some()),
            (Trade::Antiques, Good::Material(m)) => {
                matches!(m, Material::LegendShard | Material::MythShard)
            }
        }
    }

    pub fn taste(&self) -> &'static str {
        match self.trade {
            Trade::Weapons => "armi, metallo e legno",
            Trade::Armor => "armature, copricapi, cuoio e stoffa",
            Trade::Alchemy => "pozioni, erbe ed essenze",
            Trade::Scrolls => "pergamene, carta e polvere arcana",
            Trade::Jewels => "accessori e gemme",
            Trade::Shady => "di tutto, senza domande",
            Trade::Antiques => "pezzi epici, leggendari e di completi",
            Trade::Caravan => "di tutto, purché stia sul cammello",
        }
    }

    /// Un articolo del suo genere.
    fn article(&self, rng: &mut Rng, level: i32, luck: i32) -> (Good, i64) {
        let tier = tier_for_level(level);
        let bump = |rng: &mut Rng| (tier + rng.percent(15) as u8).min(TIERS as u8 - 1);
        let on_slot = |rng: &mut Rng, slots: &[Slot], luck: i32, max: Rarity| {
            let pool: Vec<u8> = (0..BASES.len() as u8)
                .filter(|&i| slots.contains(&BASES[i as usize].slot))
                .collect();
            let base = pool[rng.below(pool.len() as u32) as usize];
            let rarity = gear::roll_rarity(rng, luck).clamp(Rarity::Common, max);
            let t = bump(rng);
            let mut g = gear::roll_on_base(rng, base, t, rarity, luck);
            // Solo il ricettatore vende roba maledetta.
            g.flaw = Gear::plain(0, 0, Rarity::Common).flaw;
            g
        };
        match self.trade {
            Trade::Weapons => (
                Good::Item(ItemRef::Gen(on_slot(
                    rng,
                    &[Slot::Weapon],
                    luck,
                    Rarity::Epic,
                ))),
                1,
            ),
            Trade::Armor => (
                Good::Item(ItemRef::Gen(on_slot(
                    rng,
                    &[Slot::Armor, Slot::Head],
                    luck,
                    Rarity::Epic,
                ))),
                1,
            ),
            Trade::Alchemy | Trade::Scrolls => {
                let scroll = self.trade == Trade::Scrolls;
                if rng.percent(25) {
                    let m = if scroll {
                        [Material::Paper, Material::ArcaneDust][rng.below(2) as usize]
                    } else {
                        Material::Herbs
                    };
                    return (Good::Material(m), 4 + rng.below(9) as i64);
                }
                for _ in 0..40 {
                    let r = gear::roll_rarity(rng, luck);
                    let c = tactica_core::consumable::roll(rng, r, tier);
                    if c.def().scroll == scroll {
                        return (Good::Item(ItemRef::Use(c)), 1 + rng.below(4) as i64);
                    }
                }
                (Good::Material(Material::Herbs), 5)
            }
            Trade::Jewels => {
                if rng.percent(55) {
                    let g = gem::roll(rng, tier, luck * 5);
                    return (Good::Item(ItemRef::Gem(g)), 1 + rng.below(2) as i64);
                }
                (
                    Good::Item(ItemRef::Gen(on_slot(
                        rng,
                        &[Slot::Accessory],
                        luck + 3,
                        Rarity::Epic,
                    ))),
                    1,
                )
            }
            Trade::Shady => {
                let r = gear::roll_rarity(rng, luck + 5).clamp(Rarity::Uncommon, Rarity::Legendary);
                let t = bump(rng);
                let mut g = gear::roll_gear(rng, t, r, luck + 5, None);
                if rng.percent(65) {
                    gear::curse(&mut g, rng);
                }
                (Good::Item(ItemRef::Gen(g)), 1)
            }
            Trade::Antiques => {
                let r = if rng.percent(8) {
                    Rarity::Legendary
                } else {
                    Rarity::Epic
                };
                let t = bump(rng);
                (
                    Good::Item(ItemRef::Gen(gear::roll_gear(rng, t, r, luck + 6, None))),
                    1,
                )
            }
            Trade::Caravan => {
                let m = Material::ALL[rng.below(Material::ALL.len() as u32) as usize];
                let n = match m.price() {
                    ..=20 => 6 + rng.below(12) as i64,
                    21..=60 => 2 + rng.below(4) as i64,
                    61..=300 => 1 + rng.below(2) as i64,
                    _ => 1,
                };
                (Good::Material(m), n)
            }
        }
    }

    /// Scorte del giorno per un giocatore.
    fn stock(&self, day: i64, account: i64, level: i32, trust: i32) -> Vec<Stocked> {
        let mut rng = self.rng(day, account, 1);
        let n = match self.trade {
            Trade::Antiques => 1,
            Trade::Caravan => 8,
            _ => 5,
        } + (trust >= 2) as usize
            + (trust >= 4) as usize;
        let luck = 2 + 2 * trust;
        let mut out: Vec<Stocked> = Vec::new();
        if self.trade == Trade::Antiques {
            // Il pezzo del giorno: un unico, a volte mitico.
            let r = if rng.percent(4 + trust) {
                Rarity::Mythic
            } else {
                Rarity::Legendary
            };
            let li = rng.below(LEGENDS.len() as u32) as u8;
            let g = gear::roll_unique(&mut rng, li, tier_for_level(level), r, luck);
            out.push(self.priced(Good::Item(ItemRef::Gen(g)), 1, day, trust, false));
        }
        for _ in 0..n {
            for _ in 0..6 {
                let (g, qty) = self.article(&mut rng, level, luck);
                if out.iter().all(|s| s.good != g) {
                    out.push(self.priced(g, qty, day, trust, false));
                    break;
                }
            }
        }
        if trust >= 5 {
            // «Per te, sotto il banco»: il meglio della giornata a prezzo onesto.
            let best = (0..6)
                .map(|_| self.article(&mut rng, level + 5, luck + 6))
                .max_by_key(|(g, _)| g.price());
            if let Some((g, qty)) = best {
                out.push(self.priced(g, qty, day, trust, true));
            }
        }
        out
    }

    fn priced(&self, good: Good, qty: i64, day: i64, trust: i32, reserved: bool) -> Stocked {
        let pct = if reserved {
            95
        } else {
            self.greed + self.mood(day) - 2 * trust
        };
        Stocked {
            good,
            qty,
            price: (good.price() as i64 * pct as i64 / 100).max(1),
            reserved,
        }
    }

    /// Prezzo più basso accettabile per una sua merce.
    fn floor(&self, s: &Stocked, day: i64, trust: i32) -> i64 {
        let give = (self.give + trust + self.mood(day + 1) / 2).max(4) as i64;
        (s.price * (100 - give) / 100)
            .max(s.good.price() as i64 * LOWEST_BUY_PCT / 100)
            .min(s.price)
            .max(1)
    }

    /// Prima offerta per un bene del giocatore, se gli interessa.
    fn offer(&self, g: &Good, trust: i32) -> Option<i64> {
        self.likes(g).then(|| {
            let pct = match self.trade {
                Trade::Caravan => 50,
                Trade::Shady => 46,
                _ => 54,
            } + 3 * trust as i64;
            (g.price() as i64 * pct / 100).max(1)
        })
    }

    fn ceiling(&self, g: &Good, trust: i32) -> i64 {
        let give = (self.give + trust) as i64;
        self.offer(g, trust).map_or(0, |o| {
            (o * (100 + give) / 100)
                .min(g.price() as i64 * HIGHEST_SELL_PCT / 100)
                .max(o)
        })
    }

    /// Commessa del giorno: cosa vuole, quanti, quanto paga.
    fn contract(&self, day: i64, account: i64, level: i32) -> (Want, i64, i64) {
        let mut rng = self.rng(day, account, 2);
        let tier = tier_for_level(level);
        let want_gear = |rng: &mut Rng, slots: &[Slot]| {
            let pool: Vec<u8> = (0..BASES.len() as u8)
                .filter(|&i| slots.contains(&BASES[i as usize].slot))
                .collect();
            Want::Gear {
                base: pool[rng.below(pool.len() as u32) as usize],
                tier: tier.saturating_sub(rng.below(2) as u8),
                rarity: if rng.percent(35) {
                    Rarity::Rare
                } else {
                    Rarity::Uncommon
                },
            }
        };
        let some = |rng: &mut Rng, m: Material, lo: i64, spread: u32| {
            (
                Want::Exact(Good::Material(m)),
                lo + rng.below(spread) as i64,
            )
        };
        let use_item = |rng: &mut Rng, codes: &[&str]| {
            let code = codes[rng.below(codes.len() as u32) as usize];
            let t = tier.min(2);
            let key = format!("c.{code}.{}", rng.below(t as u32 + 1));
            Good::from_key(&key).map_or(Want::Exact(Good::Material(Material::Herbs)), Want::Exact)
        };
        let (want, qty) = match self.trade {
            Trade::Weapons if rng.percent(60) => (want_gear(&mut rng, &[Slot::Weapon]), 1),
            Trade::Weapons => some(&mut rng, Material::Metal, 8, 10),
            Trade::Armor if rng.percent(60) => (want_gear(&mut rng, &[Slot::Armor, Slot::Head]), 1),
            Trade::Armor => some(&mut rng, Material::Leather, 8, 10),
            Trade::Alchemy if rng.percent(50) => (
                use_item(
                    &mut rng,
                    &["pozione", "etere", "rimedio", "tossina", "siero"],
                ),
                2 + rng.below(3) as i64,
            ),
            Trade::Alchemy => some(&mut rng, Material::Herbs, 6, 8),
            Trade::Scrolls if rng.percent(50) => (
                use_item(
                    &mut rng,
                    &["p_fiamma", "p_gelo", "p_cura", "p_egida", "p_folgore"],
                ),
                1 + rng.below(3) as i64,
            ),
            Trade::Scrolls => some(&mut rng, Material::Paper, 6, 8),
            Trade::Jewels => some(&mut rng, Material::Gems, 4, 6),
            Trade::Shady => {
                let e = tactica_core::ability::Element::ALL[rng.below(8) as usize];
                some(&mut rng, Material::essence(e), 2, 3)
            }
            Trade::Antiques => (
                Want::Gear {
                    base: rng.below(BASES.len() as u32) as u8,
                    tier: tier.saturating_sub(1),
                    rarity: Rarity::Epic,
                },
                1,
            ),
            Trade::Caravan => some(&mut rng, Material::ArcaneDust, 5, 8),
        };
        let pay = want.value() * qty * (135 + rng.below(40) as i64) / 100;
        (want, qty, pay.max(20))
    }

    fn line(&self, pool: &[&'static str], pick: i64) -> &'static str {
        pool[pick.rem_euclid(pool.len() as i64) as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Stocked {
    good: Good,
    qty: i64,
    price: i64,
    reserved: bool,
}

// ------------------------------------------------------------------ la visita di oggi

#[derive(Serialize, Deserialize, Default)]
struct Visit {
    /// Pezzi già comprati, per posizione.
    #[serde(default)]
    bought: HashMap<usize, i64>,
    /// Prezzi raggiunti trattando: "s<posizione>" o la chiave del bene venduto.
    #[serde(default)]
    agreed: HashMap<String, i64>,
    /// Proposte già fatte (contano doppio le offese).
    #[serde(default)]
    strain: i32,
    /// Monete già spese dal mercante.
    #[serde(default)]
    spent: i64,
    #[serde(default)]
    delivered: bool,
}

struct Desk {
    m: &'static Merchant,
    day: i64,
    level: i32,
    points: i64,
    trust: i32,
    visit: Visit,
    stock: Vec<Stocked>,
}

impl Desk {
    async fn open(conn: &mut SqliteConnection, account: i64, key: &str) -> ApiResult<Desk> {
        let m = find(key).ok_or_else(|| ApiError::not_found("mercante sconosciuto"))?;
        let day = today();
        let away = m.away(day);
        if away > 0 {
            return Err(ApiError::conflict(format!(
                "{} è in viaggio: torna fra {away} {}",
                m.name,
                if away == 1 { "giorno" } else { "giorni" }
            )));
        }
        let level = best_level(conn, account).await?;
        let points = trust_points(conn, account, key).await?;
        let row: Option<(i64, String)> = sqlx::query_as(
            "SELECT day, state FROM merchant_visits WHERE account_id = ? AND merchant = ?",
        )
        .bind(account)
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?;
        let visit: Visit = row
            .filter(|r| r.0 == day)
            .and_then(|r| serde_json::from_str(&r.1).ok())
            .unwrap_or_default();
        // Le scorte restano quelle viste entrando, anche se la fiducia sale.
        let trust = trust_level(points);
        let stock = m.stock(day, account, level, trust);
        Ok(Desk {
            m,
            day,
            level,
            points,
            trust,
            visit,
            stock,
        })
    }

    async fn save(&self, conn: &mut SqliteConnection, account: i64) -> sqlx::Result<()> {
        sqlx::query(
            "INSERT INTO merchant_visits (account_id, merchant, day, state) VALUES (?, ?, ?, ?)
             ON CONFLICT(account_id, merchant) DO UPDATE SET day = excluded.day, state = excluded.state",
        )
        .bind(account)
        .bind(self.m.key)
        .bind(self.day)
        .bind(serde_json::to_string(&self.visit).expect("json"))
        .execute(conn)
        .await?;
        Ok(())
    }

    async fn earn_trust(
        &mut self,
        conn: &mut SqliteConnection,
        account: i64,
        n: i64,
    ) -> sqlx::Result<()> {
        sqlx::query(
            "INSERT INTO merchant_trust (account_id, merchant, points) VALUES (?, ?, ?)
             ON CONFLICT(account_id, merchant) DO UPDATE SET points = points + excluded.points",
        )
        .bind(account)
        .bind(self.m.key)
        .bind(n)
        .execute(&mut *conn)
        .await?;
        self.points += n;
        let level = trust_level(self.points);
        crate::achievements::peak(conn, account, "merchant_trust", level as i64).await?;
        crate::achievements::peak(conn, account, &format!("met:{}", self.m.key), 1).await?;
        if level >= 5 {
            crate::achievements::peak(conn, account, &format!("friend:{}", self.m.key), 1).await?;
        }
        Ok(())
    }

    fn purse(&self) -> i64 {
        let full =
            self.m.purse * (10 + self.level as i64) / 10 * if self.trust >= 4 { 2 } else { 1 };
        (full - self.visit.spent).max(0)
    }

    fn patience(&self) -> i32 {
        (self.m.patience + self.trust / 2 - self.visit.strain).max(0)
    }

    fn left(&self, i: usize) -> i64 {
        self.stock[i].qty - self.visit.bought.get(&i).copied().unwrap_or(0)
    }

    fn price(&self, i: usize) -> i64 {
        self.visit
            .agreed
            .get(&format!("s{i}"))
            .copied()
            .unwrap_or(self.stock[i].price)
    }

    fn pays(&self, g: &Good) -> Option<i64> {
        let first = self.m.offer(g, self.trust)?;
        Some(self.visit.agreed.get(&g.key()).copied().unwrap_or(first))
    }
}

async fn best_level(conn: &mut SqliteConnection, account: i64) -> sqlx::Result<i32> {
    let n: Option<i64> = sqlx::query_scalar("SELECT MAX(level) FROM roster WHERE account_id = ?")
        .bind(account)
        .fetch_one(conn)
        .await?;
    Ok(n.unwrap_or(1).max(1) as i32)
}

async fn trust_points(conn: &mut SqliteConnection, account: i64, key: &str) -> sqlx::Result<i64> {
    Ok(sqlx::query_scalar(
        "SELECT points FROM merchant_trust WHERE account_id = ? AND merchant = ?",
    )
    .bind(account)
    .bind(key)
    .fetch_optional(conn)
    .await?
    .unwrap_or(0))
}

// ------------------------------------------------------------------ API

#[derive(Serialize)]
pub struct Card {
    key: &'static str,
    name: &'static str,
    title: &'static str,
    place: &'static str,
    story: &'static str,
    taste: &'static str,
    temper: Named,
    class: &'static str,
    people: &'static str,
    trust: i32,
    trust_points: i64,
    trust_next: Option<i64>,
    /// Giorni che mancano al ritorno (0 = c'è).
    away: i64,
}

fn card(m: &'static Merchant, points: i64) -> Card {
    let trust = trust_level(points);
    Card {
        key: m.key,
        name: m.name,
        title: m.title,
        place: m.place,
        story: m.story,
        taste: m.taste(),
        temper: Named::temper(m.temper),
        class: m.class,
        people: m.people,
        trust,
        trust_points: points,
        trust_next: TRUST_AT.get(trust as usize + 1).copied(),
        away: m.away(today()),
    }
}

pub async fn list(State(s): State<AppState>, user: AuthUser) -> ApiResult<Json<Vec<Card>>> {
    let mut conn = s.db.acquire().await?;
    let mut out = Vec::new();
    for m in &MERCHANTS {
        out.push(card(m, trust_points(&mut conn, user.id, m.key).await?));
    }
    Ok(Json(out))
}

#[derive(Serialize)]
pub struct StockView {
    index: usize,
    good: GoodInfo,
    qty: i64,
    price: i64,
    /// Prezzo prima di trattare.
    list_price: i64,
    reserved: bool,
}

#[derive(Serialize)]
pub struct OfferView {
    good: GoodInfo,
    qty: i64,
    price: i64,
}

#[derive(Serialize)]
pub struct ContractView {
    line: &'static str,
    text: String,
    icon: String,
    qty: i64,
    reward: i64,
    trust: i64,
    done: bool,
    /// Beni che la soddisfano fra quelli che ho.
    matches: Vec<(GoodInfo, i64)>,
}

#[derive(Serialize)]
pub struct Counter {
    #[serde(flatten)]
    card: Card,
    coins: i64,
    /// Battuta del momento.
    line: String,
    purse: i64,
    patience: i32,
    stock: Vec<StockView>,
    /// Cosa comprerebbe da me, e a quanto.
    offers: Vec<OfferView>,
    contract: ContractView,
    seconds_to_restock: i64,
}

async fn owned_goods(s: &AppState, account: i64) -> ApiResult<Vec<(Good, i64)>> {
    let mut v: Vec<(Good, i64)> = db::inventory(&s.db, account)
        .await?
        .into_iter()
        .filter_map(|(k, n)| Good::from_key(&k).map(|g| (g, n)))
        .collect();
    let mut conn = s.db.acquire().await?;
    v.extend(
        crate::craft::materials(&mut conn, account)
            .await?
            .into_iter()
            .filter(|(_, n)| *n > 0)
            .map(|(m, n)| (Good::Material(m), n)),
    );
    Ok(v)
}

async fn counter(
    s: &AppState,
    account: i64,
    key: &str,
    line: Option<String>,
) -> ApiResult<Counter> {
    let mut conn = s.db.acquire().await?;
    let d = Desk::open(&mut conn, account, key).await?;
    let coins = goods::coins(&mut conn, account).await?;
    drop(conn);
    let have = owned_goods(s, account).await?;
    let (want, qty, reward) = d.m.contract(d.day, account, d.level);
    let mut offers: Vec<OfferView> = have
        .iter()
        .filter_map(|(g, n)| {
            d.pays(g).map(|price| OfferView {
                good: g.info(),
                qty: *n,
                price,
            })
        })
        .collect();
    offers.sort_by_key(|o| -o.price);
    Ok(Counter {
        card: card(d.m, d.points),
        coins,
        line: line.unwrap_or_else(|| d.m.line(&d.m.lines.greet, d.day + account).to_string()),
        purse: d.purse(),
        patience: d.patience(),
        stock: (0..d.stock.len())
            .map(|i| StockView {
                index: i,
                good: d.stock[i].good.info(),
                qty: d.left(i),
                price: d.price(i),
                list_price: d.stock[i].price,
                reserved: d.stock[i].reserved,
            })
            .collect(),
        offers,
        contract: ContractView {
            line: d.m.lines.contract,
            text: want.text(),
            icon: want.icon(),
            qty,
            reward,
            trust: CONTRACT_TRUST,
            done: d.visit.delivered,
            matches: have
                .iter()
                .filter(|(g, n)| want.accepts(g) && *n >= qty)
                .take(8)
                .map(|(g, n)| (g.info(), *n))
                .collect(),
        },
        seconds_to_restock: (d.day + 1) * 86_400 - now(),
    })
}

pub async fn visit(
    State(s): State<AppState>,
    user: AuthUser,
    Path(key): Path<String>,
) -> ApiResult<Json<Counter>> {
    Ok(Json(counter(&s, user.id, &key, None).await?))
}

fn trade_trust(total: i64) -> i64 {
    (total / 60).clamp(1, 12)
}

#[derive(Deserialize)]
pub struct BuyReq {
    index: usize,
    #[serde(default = "one")]
    qty: i64,
}

fn one() -> i64 {
    1
}

pub async fn buy(
    State(s): State<AppState>,
    user: AuthUser,
    Path(key): Path<String>,
    Json(r): Json<BuyReq>,
) -> ApiResult<Json<Counter>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let mut d = Desk::open(&mut tx, user.id, &key).await?;
    if r.index >= d.stock.len() || r.qty < 1 || r.qty > d.left(r.index) {
        return Err(ApiError::conflict("non ce n'è più"));
    }
    let good = d.stock[r.index].good;
    let total = d.price(r.index) * r.qty;
    if !goods::spend(&mut tx, user.id, total).await? {
        return Err(ApiError::conflict("monete insufficienti"));
    }
    goods::give(&mut tx, user.id, good, r.qty).await?;
    *d.visit.bought.entry(r.index).or_default() += r.qty;
    d.save(&mut tx, user.id).await?;
    d.earn_trust(&mut tx, user.id, trade_trust(total)).await?;
    tx.commit().await?;
    crate::achievements::record(
        &s.db,
        user.id,
        &[
            ("bought", r.qty),
            ("coins_spent", total),
            ("merchant_deals", 1),
        ],
    )
    .await;
    let line = d.m.line(&d.m.lines.deal, now()).to_string();
    Ok(Json(counter(&s, user.id, &key, Some(line)).await?))
}

#[derive(Deserialize)]
pub struct SellReq {
    good: String,
    #[serde(default = "one")]
    qty: i64,
}

pub async fn sell(
    State(s): State<AppState>,
    user: AuthUser,
    Path(key): Path<String>,
    Json(r): Json<SellReq>,
) -> ApiResult<Json<Counter>> {
    let good = Good::from_key(&r.good).ok_or_else(|| ApiError::bad_request("bene sconosciuto"))?;
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let mut d = Desk::open(&mut tx, user.id, &key).await?;
    let price = d
        .pays(&good)
        .ok_or_else(|| ApiError::conflict(format!("{} tratta solo {}", d.m.name, d.m.taste())))?;
    if !(1..=999).contains(&r.qty) {
        return Err(ApiError::bad_request("quantità non valida"));
    }
    let total = price * r.qty;
    if total > d.purse() {
        return Err(ApiError::conflict(format!(
            "oggi {} può spendere solo altre {} monete",
            d.m.name,
            d.purse()
        )));
    }
    if !goods::take(&mut tx, user.id, good, r.qty).await? {
        return Err(ApiError::conflict(
            "non possiedi quel bene in quella quantità",
        ));
    }
    goods::earn(&mut tx, user.id, total).await?;
    d.visit.spent += total;
    d.save(&mut tx, user.id).await?;
    d.earn_trust(&mut tx, user.id, trade_trust(total)).await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("sold", r.qty), ("merchant_deals", 1)]).await;
    let line = d.m.line(&d.m.lines.deal, now()).to_string();
    Ok(Json(counter(&s, user.id, &key, Some(line)).await?))
}

#[derive(Deserialize)]
pub struct HaggleReq {
    /// Posizione fra le scorte (comprare)...
    #[serde(default)]
    index: Option<usize>,
    /// ...oppure bene da vendere.
    #[serde(default)]
    good: Option<String>,
    offer: i64,
}

#[derive(Serialize)]
pub struct Haggled {
    /// "deal", "counter", "insult" o "fed_up".
    outcome: &'static str,
    price: i64,
    counter: Counter,
}

/// Esito di una proposta, dal punto di vista di chi compra: `ask` è il prezzo
/// attuale, `limit` quello segreto. Per le vendite si usa allo specchio.
fn haggle_step(
    rng: &mut Rng,
    ask: i64,
    limit: i64,
    offer: i64,
    buying: bool,
) -> (&'static str, i64) {
    let better = |a: i64, b: i64| if buying { a >= b } else { a <= b };
    if better(offer, ask) {
        return ("deal", ask);
    }
    if better(offer, limit) {
        return ("deal", offer);
    }
    let silly = if buying {
        offer * 100 < limit * 65
    } else {
        offer * 100 > limit * 150
    };
    if silly {
        return ("insult", ask);
    }
    let pct = 30 + rng.below(35) as i64;
    let step = (ask - limit).abs() * pct / 100;
    ("counter", if buying { ask - step } else { ask + step })
}

pub async fn haggle(
    State(s): State<AppState>,
    user: AuthUser,
    Path(key): Path<String>,
    Json(r): Json<HaggleReq>,
) -> ApiResult<Json<Haggled>> {
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let mut d = Desk::open(&mut tx, user.id, &key).await?;
    if r.offer < 1 {
        return Err(ApiError::bad_request("proposta non valida"));
    }
    let (token, ask, limit, buying) = match (r.index, r.good.as_deref()) {
        (Some(i), _) if i < d.stock.len() => (
            format!("s{i}"),
            d.price(i),
            d.m.floor(&d.stock[i], d.day, d.trust),
            true,
        ),
        (None, Some(k)) => {
            let g = Good::from_key(k).ok_or_else(|| ApiError::bad_request("bene sconosciuto"))?;
            let ask = d
                .pays(&g)
                .ok_or_else(|| ApiError::conflict("non gli interessa"))?;
            (g.key(), ask, d.m.ceiling(&g, d.trust), false)
        }
        _ => return Err(ApiError::bad_request("su cosa si tratta?")),
    };
    if d.patience() == 0 {
        let line = d.m.lines.fed_up.to_string();
        drop(tx);
        return Ok(Json(Haggled {
            outcome: "fed_up",
            price: ask,
            counter: counter(&s, user.id, &key, Some(line)).await?,
        }));
    }
    let mut rng = Rng::new(crate::game::random_seed());
    let (outcome, price) = haggle_step(&mut rng, ask, limit, r.offer, buying);
    d.visit.strain += match outcome {
        "deal" => 0,
        "insult" => 2,
        _ => 1,
    };
    d.visit.agreed.insert(token, price);
    d.save(&mut tx, user.id).await?;
    if outcome == "deal" && price != ask {
        crate::achievements::bump(&mut tx, user.id, "haggles_won", 1).await?;
        let saved = (price - ask).abs();
        crate::achievements::bump(&mut tx, user.id, "haggle_saved", saved).await?;
    }
    tx.commit().await?;
    let pool: &[&'static str] = match outcome {
        "deal" => &d.m.lines.deal,
        "insult" => &d.m.lines.insult,
        _ => &d.m.lines.counter,
    };
    let line = pool[rng.below(pool.len() as u32) as usize].to_string();
    Ok(Json(Haggled {
        outcome,
        price,
        counter: counter(&s, user.id, &key, Some(line)).await?,
    }))
}

#[derive(Deserialize)]
pub struct DeliverReq {
    good: String,
}

/// Consegna la commessa del giorno.
pub async fn deliver(
    State(s): State<AppState>,
    user: AuthUser,
    Path(key): Path<String>,
    Json(r): Json<DeliverReq>,
) -> ApiResult<Json<Counter>> {
    let good = Good::from_key(&r.good).ok_or_else(|| ApiError::bad_request("bene sconosciuto"))?;
    let mut tx = s.db.begin_with("BEGIN IMMEDIATE").await?;
    let mut d = Desk::open(&mut tx, user.id, &key).await?;
    if d.visit.delivered {
        return Err(ApiError::conflict("la commessa di oggi è già consegnata"));
    }
    let (want, qty, reward) = d.m.contract(d.day, user.id, d.level);
    if !want.accepts(&good) {
        return Err(ApiError::bad_request("non è quello che ha chiesto"));
    }
    if !goods::take(&mut tx, user.id, good, qty).await? {
        return Err(ApiError::conflict("non ne hai abbastanza"));
    }
    goods::earn(&mut tx, user.id, reward).await?;
    d.visit.delivered = true;
    d.save(&mut tx, user.id).await?;
    d.earn_trust(&mut tx, user.id, CONTRACT_TRUST).await?;
    tx.commit().await?;
    crate::achievements::record(&s.db, user.id, &[("contracts", 1)]).await;
    let line = format!("{} Ecco le tue {reward} monete.", d.m.lines.deal[0]);
    Ok(Json(counter(&s, user.id, &key, Some(line)).await?))
}

// ------------------------------------------------------------------ i mercanti al mercato

/// Inserzioni aperte dei mercanti, tutte insieme.
const MERCHANT_LISTINGS: i64 = 16;
/// Un'inserzione di un giocatore resta agli altri giocatori per dieci minuti.
const HEAD_START: i64 = 600;

/// Quanto un mercante valuta un bene (stabile per inserzione), se gli piace.
fn appraisal(m: &Merchant, g: &Good, id: i64) -> Option<i64> {
    if !m.likes(g) {
        return None;
    }
    let mut rng = m.rng(0, id, 9);
    let pct = 62 + rng.below(50) as i64 - if m.trade == Trade::Shady { 10 } else { 0 };
    Some(g.price() as i64 * pct / 100)
}

/// Un giro al mercato: ogni mercante guarda le inserzioni, compra quello che
/// gli conviene, rilancia alle aste, soddisfa le richieste ed espone merce sua.
pub async fn tick(db: &SqlitePool, rng: &mut Rng) -> sqlx::Result<usize> {
    let mut tx = db.begin_with("BEGIN IMMEDIATE").await?;
    market::settle(&mut tx).await?;
    let mut done = 0;
    let day_start = today() * 86_400;
    for m in &MERCHANTS {
        if m.away(today()) > 0 {
            continue;
        }
        let spent: Option<i64> = sqlx::query_scalar(
            "SELECT SUM(qty * price) FROM market_sales WHERE buyer = ? AND at >= ?",
        )
        .bind(m.name)
        .bind(day_start)
        .fetch_one(&mut *tx)
        .await?;
        let held: Option<i64> = sqlx::query_scalar(
            "SELECT SUM(bid) FROM market_listings WHERE status = 'open' AND bidder_ai = ?",
        )
        .bind(m.key)
        .fetch_one(&mut *tx)
        .await?;
        let mut purse = m.purse - spent.unwrap_or(0) - held.unwrap_or(0);

        let open: Vec<market::Listing> = sqlx::query_as(
            "SELECT * FROM market_listings
             WHERE status = 'open' AND seller_id IS NOT NULL AND created_at <= ? AND ends_at > ?",
        )
        .bind(now() - HEAD_START)
        .bind(now())
        .fetch_all(&mut *tx)
        .await?;
        for l in open {
            let Some(good) = l.good() else { continue };
            let Some(worth) = appraisal(m, &good, l.id) else {
                continue;
            };
            if l.auction {
                let bid = l.next_bid();
                let fine = bid <= worth * l.qty
                    && bid <= purse
                    && l.bidder_ai.as_deref() != Some(m.key)
                    && rng.percent(30);
                if fine {
                    market::place_bid(&mut tx, &l, None, Some(m.key), bid).await?;
                    purse -= bid;
                    done += 1;
                }
            } else if l.price <= worth && l.price <= purse && rng.percent(35) {
                let n = (purse / l.price).min(l.qty).min(1 + rng.below(5) as i64);
                sqlx::query("UPDATE market_listings SET qty = qty - ?1, status = CASE WHEN qty = ?1 THEN 'sold' ELSE 'open' END WHERE id = ?2")
                    .bind(n)
                    .bind(l.id)
                    .execute(&mut *tx)
                    .await?;
                market::settle_sale(&mut tx, l.seller_id, m.name, good, n, l.price).await?;
                purse -= n * l.price;
                done += 1;
            }
        }

        // Richieste dei giocatori: le soddisfa se il prezzo è generoso.
        let orders: Vec<(i64, String, i64)> = sqlx::query_as(
            "SELECT id, want, price FROM market_orders
             WHERE status = 'open' AND created_at <= ? AND ends_at > ?",
        )
        .bind(now() - HEAD_START)
        .bind(now())
        .fetch_all(&mut *tx)
        .await?;
        for (id, want, price) in orders {
            let Some(w) = Want::parse(&want) else {
                continue;
            };
            let good = match w {
                Want::Exact(g) => g,
                Want::Gear { base, tier, rarity } if rarity <= Rarity::Epic => {
                    Good::Item(ItemRef::Gen(gear::roll_on_base(rng, base, tier, rarity, 0)))
                }
                Want::Gear { .. } => continue,
            };
            let rare = matches!(good, Good::Material(x) if x.price() > 300);
            if m.likes(&good)
                && !rare
                && price * 100 >= good.price() as i64 * (m.greed as i64 + 5)
                && rng.percent(25)
                && market::deliver(&mut tx, id, good, 1, None).await.is_ok()
            {
                done += 1;
            }
        }

        // Merce propria in vetrina.
        let shown: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM market_listings WHERE status = 'open' AND seller_id IS NULL",
        )
        .fetch_one(&mut *tx)
        .await?;
        if shown < MERCHANT_LISTINGS && rng.percent(45) {
            // Il livello segue quello delle squadre in circolazione.
            let level: Option<i64> =
                sqlx::query_scalar("SELECT level FROM roster ORDER BY RANDOM() LIMIT 1")
                    .fetch_optional(&mut *tx)
                    .await?;
            let level = (level.unwrap_or(1) as i32 + rng.range(-1, 3)).max(1);
            let (good, qty) = m.article(rng, level, 6);
            let value = good.price() as i64;
            let auction = !good.stackable() && rng.percent(45);
            let price = if auction {
                value * (45 + rng.below(25) as i64) / 100
            } else {
                value * (m.greed as i64 - 8 + rng.below(22) as i64) / 100
            }
            .max(1);
            let buyout = auction.then_some((value * 135 / 100).max(price + 1));
            let hours = market::HOURS[rng.below(3) as usize];
            market::list(
                &mut tx,
                None,
                Some(m.key),
                good,
                if auction { 1 } else { qty },
                price,
                auction,
                buyout,
                hours,
            )
            .await?;
            done += 1;
        }
    }
    tx.commit().await?;
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_is_varied_stable_and_never_profitable() {
        let mut names = std::collections::HashSet::new();
        let mut keys = std::collections::HashSet::new();
        for m in &MERCHANTS {
            for day in 0..40 {
                for (trust, level) in [(0, 1), (3, 15), (5, 40)] {
                    let a = m.stock(day, 7, level, trust);
                    assert_eq!(a, m.stock(day, 7, level, trust), "scorte instabili");
                    assert!(a.len() >= 2, "{}: {} articoli", m.key, a.len());
                    for s in &a {
                        assert!(s.price > 0 && s.qty > 0);
                        // Il prezzo minimo per comprare supera quello massimo per vendere.
                        assert!(
                            m.floor(s, day, trust) >= m.ceiling(&s.good, trust),
                            "{}: {} si rivende con guadagno",
                            m.key,
                            s.good.name()
                        );
                        assert!(m.floor(s, day, trust) <= s.price);
                        names.insert(s.good.name());
                        keys.insert(s.good.key());
                    }
                    let (w, n, pay) = m.contract(day, 7, level);
                    assert!(n > 0 && pay as f64 >= w.value() as f64 * n as f64);
                    assert!(!w.text().is_empty());
                }
            }
        }
        let (n, k) = (names.len(), keys.len());
        assert!(n > 600 && k > 1000, "solo {k} articoli e {n} nomi diversi");
    }

    #[test]
    fn haggling_converges_without_crossing_the_limit() {
        let mut rng = Rng::new(3);
        for _ in 0..500 {
            let (mut ask, limit) = (200i64, 160i64);
            for _ in 0..6 {
                let (o, p) = haggle_step(&mut rng, ask, limit, 140, true);
                assert_eq!(o, "counter");
                assert!(p <= ask && p >= limit);
                ask = p;
            }
            assert_eq!(haggle_step(&mut rng, ask, limit, limit, true).0, "deal");
            assert_eq!(haggle_step(&mut rng, ask, limit, 50, true).0, "insult");
            let (o, p) = haggle_step(&mut rng, 100, 120, 130, false);
            assert!(o == "counter" && (100..=120).contains(&p));
            assert_eq!(haggle_step(&mut rng, 100, 120, 400, false).0, "insult");
        }
    }

    #[test]
    fn portraits_and_taste_exist() {
        use tactica_core::{class::Class, people::People};
        for m in &MERCHANTS {
            assert!(Class::from_key(m.class).is_some(), "{}", m.class);
            assert!(People::from_key(m.people).is_some(), "{}", m.people);
            assert!(!m.taste().is_empty());
        }
    }
}
