//! Classi originali, crescita delle statistiche e requisiti di sblocco.

use crate::ability::AbilityId;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Stats {
    pub max_hp: i32,
    pub max_mp: i32,
    pub atk: i32,
    pub def: i32,
    pub mag: i32,
    pub res: i32,
    pub spd: i32,
    pub mov: i32,
    pub jump: i32,
    pub evade: i32,
}

impl Stats {
    pub const ZERO: Stats = Stats {
        max_hp: 0,
        max_mp: 0,
        atk: 0,
        def: 0,
        mag: 0,
        res: 0,
        spd: 0,
        mov: 0,
        jump: 0,
        evade: 0,
    };

    /// Movimento in più (utile nelle tabelle costanti).
    pub const fn plus_mov(mut self, n: i32) -> Stats {
        self.mov += n;
        self
    }

    pub fn plus(self, o: Stats) -> Stats {
        Stats {
            max_hp: self.max_hp + o.max_hp,
            max_mp: self.max_mp + o.max_mp,
            atk: self.atk + o.atk,
            def: self.def + o.def,
            mag: self.mag + o.mag,
            res: self.res + o.res,
            spd: self.spd + o.spd,
            mov: self.mov + o.mov,
            jump: self.jump + o.jump,
            evade: self.evade + o.evade,
        }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Class {
    Vanguard,
    Scout,
    Arcanist,
    Mender,
    Runeblade,
    Warden,
    Shadowblade,
    Dragoon,
    Bard,
    Alchemist,
    Geomancer,
    Summoner,
    Ascetic,
    Necromancer,
    Chronomancer,
    Bladedancer,
    Berserker,
    Engineer,
    Stormcaller,
    Oracle,
}

pub const MAX_LEVEL: i32 = 50;

/// Condizioni per accedere a una classe avanzata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Requirement {
    pub level: i32,
    /// Per ogni classe, quante abilità della sua scuola vanno padroneggiate.
    pub mastered: &'static [(Class, usize)],
}

impl Class {
    pub const ALL: [Class; 20] = [
        Class::Vanguard,
        Class::Scout,
        Class::Arcanist,
        Class::Mender,
        Class::Runeblade,
        Class::Warden,
        Class::Shadowblade,
        Class::Dragoon,
        Class::Bard,
        Class::Alchemist,
        Class::Geomancer,
        Class::Summoner,
        Class::Ascetic,
        Class::Necromancer,
        Class::Chronomancer,
        Class::Bladedancer,
        Class::Berserker,
        Class::Engineer,
        Class::Stormcaller,
        Class::Oracle,
    ];

    /// Chiave stabile per database e protocollo.
    pub fn key(self) -> &'static str {
        match self {
            Class::Vanguard => "vanguard",
            Class::Scout => "scout",
            Class::Arcanist => "arcanist",
            Class::Mender => "mender",
            Class::Runeblade => "runeblade",
            Class::Warden => "warden",
            Class::Shadowblade => "shadowblade",
            Class::Dragoon => "dragoon",
            Class::Bard => "bard",
            Class::Alchemist => "alchemist",
            Class::Geomancer => "geomancer",
            Class::Summoner => "summoner",
            Class::Ascetic => "ascetic",
            Class::Necromancer => "necromancer",
            Class::Chronomancer => "chronomancer",
            Class::Bladedancer => "bladedancer",
            Class::Berserker => "berserker",
            Class::Engineer => "engineer",
            Class::Stormcaller => "stormcaller",
            Class::Oracle => "oracle",
        }
    }

    pub fn from_key(key: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.key() == key)
    }

    pub fn name(self) -> &'static str {
        match self {
            Class::Vanguard => "Avanguardia",
            Class::Scout => "Esploratore",
            Class::Arcanist => "Arcanista",
            Class::Mender => "Guaritore",
            Class::Runeblade => "Spadaruna",
            Class::Warden => "Custode",
            Class::Shadowblade => "Lama d'ombra",
            Class::Dragoon => "Dragone",
            Class::Bard => "Bardo",
            Class::Alchemist => "Alchimista",
            Class::Geomancer => "Geomante",
            Class::Summoner => "Invocatore",
            Class::Ascetic => "Asceta",
            Class::Necromancer => "Negromante",
            Class::Chronomancer => "Cronomante",
            Class::Bladedancer => "Danzalame",
            Class::Berserker => "Berserker",
            Class::Engineer => "Artificiere",
            Class::Stormcaller => "Tempestario",
            Class::Oracle => "Oracolo",
        }
    }

    /// Abilità sempre disponibili per la classe (oltre a Colpo, universale).
    pub fn innate(self) -> &'static [AbilityId] {
        use AbilityId::*;
        match self {
            Class::Vanguard => &[HeavyBlow],
            Class::Scout => &[Shot],
            Class::Arcanist => &[Flame],
            Class::Mender => &[Mend],
            Class::Runeblade => &[RuneEdge],
            Class::Warden => &[Rebuke],
            Class::Shadowblade => &[Backstab],
            Class::Dragoon => &[Leap],
            Class::Bard => &[Ballad],
            Class::Alchemist => &[Lob],
            Class::Geomancer => &[Landslide],
            Class::Summoner => &[Spark],
            Class::Ascetic => &[Palm],
            Class::Necromancer => &[ShadowBite],
            Class::Chronomancer => &[Tick],
            Class::Bladedancer => &[BladeStep],
            Class::Berserker => &[RagingBlow],
            Class::Engineer => &[NailShot],
            Class::Stormcaller => &[Gust],
            Class::Oracle => &[Omen],
        }
    }

    /// Abilità della scuola, da imparare tramite equipaggiamento.
    pub fn learnable(self) -> &'static [AbilityId] {
        use AbilityId::*;
        match self {
            Class::Vanguard => &[
                Sweep, Charge, Rally, LegSweep, Bulwark, Cleave, ArmorBreak, Shove,
            ],
            Class::Scout => &[
                AimedShot,
                Volley,
                VenomDart,
                PiercingArrow,
                HushArrow,
                BrambleSnare,
                MarkShot,
                FlameArrow,
            ],
            Class::Arcanist => &[
                Frost,
                Bolt,
                Inferno,
                Torpor,
                Blizzard,
                Thunderstorm,
                ArcaneHush,
                Meteor,
                Torrent,
                StoneSpear,
            ],
            Class::Mender => &[
                Radiance, GreatMend, Aegis, Sprout, Purify, Prayer, HolyRay, Return, LightVeil,
            ],
            Class::Runeblade => &[
                DrainBlade, FrostEdge, FlameEdge, StormEdge, RuneSeal, GaleEdge,
            ],
            Class::Warden => &[
                Sanctuary,
                Judgment,
                Chains,
                ShieldWall,
                LightHammer,
                Vow,
                HallowedGround,
            ],
            Class::Shadowblade => &[
                SleepBlade,
                VenomFang,
                BladeDance,
                ShadowVeil,
                Cloak,
                Assassinate,
            ],
            Class::Dragoon => &[DiveStrike, DragonLance, Roar, DragonWings, DragonBreath],
            Class::Bard => &[WarSong, Lullaby, Dirge, Hymn, Elegy],
            Class::Alchemist => &[Blastmix, ToxicFumes, Panacea, Tonic, Acid],
            Class::Geomancer => &[Quicksand, Earthquake, Stoneskin, Sap, Brambles],
            Class::Summoner => &[
                FireSpirit,
                FrostSpirit,
                ThunderSpirit,
                DawnSpirit,
                AbyssSpirit,
                ShadeSpirit,
            ],
            Class::Ascetic => &[Flurry, Roundhouse, Shockwave, InnerBreath, PressurePoint],
            Class::Necromancer => &[Curse, DoomCall, SoulSiphon, Miasma, BloodPact],
            Class::Chronomancer => &[Quicken, Stasis, TimeTheft, Rewind, TimePush],
            Class::Bladedancer => &[Pirouette, VeilDance, IronDance, Flourish, GrandFinale],
            Class::Berserker => &[WarCry, Groundbreaker, Cleaver, Bloodthirst, BullRush],
            Class::Engineer => &[Snare, SmokeBomb, FireGrenade, Harpoon, ReactivePlate],
            Class::Stormcaller => &[Wave, Cyclone, Rain, BallLightning, SeaMist],
            Class::Oracle => &[Revelation, FallingStar, FateVeil, BlindingLight, Consecrate],
        }
    }

    /// `None` = classe base, sempre disponibile.
    pub fn requirement(self) -> Option<Requirement> {
        match self {
            Class::Runeblade => Some(Requirement {
                level: 5,
                mastered: &[(Class::Vanguard, 1), (Class::Arcanist, 1)],
            }),
            Class::Warden => Some(Requirement {
                level: 5,
                mastered: &[(Class::Mender, 1), (Class::Vanguard, 1)],
            }),
            Class::Shadowblade => Some(Requirement {
                level: 8,
                mastered: &[(Class::Scout, 2), (Class::Runeblade, 1)],
            }),
            Class::Dragoon => Some(Requirement {
                level: 8,
                mastered: &[(Class::Vanguard, 2), (Class::Warden, 1)],
            }),
            Class::Bard => Some(Requirement {
                level: 6,
                mastered: &[(Class::Mender, 2), (Class::Scout, 1)],
            }),
            Class::Alchemist => Some(Requirement {
                level: 6,
                mastered: &[(Class::Mender, 1), (Class::Arcanist, 1)],
            }),
            Class::Geomancer => Some(Requirement {
                level: 8,
                mastered: &[(Class::Warden, 1), (Class::Arcanist, 2)],
            }),
            Class::Summoner => Some(Requirement {
                level: 10,
                mastered: &[(Class::Arcanist, 3), (Class::Mender, 1)],
            }),
            Class::Ascetic => Some(Requirement {
                level: 5,
                mastered: &[(Class::Vanguard, 1), (Class::Scout, 1)],
            }),
            Class::Necromancer => Some(Requirement {
                level: 8,
                mastered: &[(Class::Arcanist, 2), (Class::Mender, 1)],
            }),
            Class::Chronomancer => Some(Requirement {
                level: 10,
                mastered: &[(Class::Arcanist, 2), (Class::Bard, 1)],
            }),
            Class::Bladedancer => Some(Requirement {
                level: 8,
                mastered: &[(Class::Scout, 1), (Class::Bard, 1)],
            }),
            Class::Berserker => Some(Requirement {
                level: 6,
                mastered: &[(Class::Vanguard, 2)],
            }),
            Class::Engineer => Some(Requirement {
                level: 7,
                mastered: &[(Class::Scout, 2), (Class::Alchemist, 1)],
            }),
            Class::Stormcaller => Some(Requirement {
                level: 7,
                mastered: &[(Class::Arcanist, 1), (Class::Scout, 1)],
            }),
            Class::Oracle => Some(Requirement {
                level: 9,
                mastered: &[(Class::Mender, 2), (Class::Arcanist, 1)],
            }),
            _ => None,
        }
    }

    /// Combatte soprattutto in mischia?
    pub fn is_melee(self) -> bool {
        matches!(
            self,
            Class::Vanguard
                | Class::Runeblade
                | Class::Warden
                | Class::Shadowblade
                | Class::Dragoon
                | Class::Ascetic
                | Class::Bladedancer
                | Class::Berserker
        )
    }

    /// Classe che cura e sostiene i compagni.
    pub fn is_support(self) -> bool {
        matches!(
            self,
            Class::Mender | Class::Bard | Class::Alchemist | Class::Oracle
        )
    }

    pub fn is_base(self) -> bool {
        self.requirement().is_none()
    }

    /// Un'unità con questo livello e queste abilità padroneggiate può usare la classe?
    pub fn unlocked_for(self, level: i32, mastered: &[AbilityId]) -> bool {
        let Some(req) = self.requirement() else {
            return true;
        };
        level >= req.level
            && req.mastered.iter().all(|&(school, n)| {
                school
                    .learnable()
                    .iter()
                    .filter(|a| mastered.contains(a))
                    .count()
                    >= n
            })
    }

    pub fn requirement_text(self) -> String {
        match self.requirement() {
            None => "classe base".to_string(),
            Some(r) => {
                let parts: Vec<String> = r
                    .mastered
                    .iter()
                    .map(|(c, n)| {
                        let end = if *n == 1 { "a" } else { "e" };
                        format!("{n} abilità di {} padroneggiat{end}", c.name())
                    })
                    .collect();
                format!("livello {}, {}", r.level, parts.join(", "))
            }
        }
    }

    fn base(self) -> Stats {
        let s = |max_hp, max_mp, atk, def, mag, res, spd, mov, jump, evade| Stats {
            max_hp,
            max_mp,
            atk,
            def,
            mag,
            res,
            spd,
            mov,
            jump,
            evade,
        };
        match self {
            Class::Vanguard => s(112, 12, 17, 12, 6, 8, 9, 4, 2, 5),
            Class::Scout => s(85, 16, 14, 8, 7, 8, 12, 5, 3, 15),
            Class::Arcanist => s(70, 40, 7, 6, 16, 12, 10, 3, 2, 5),
            Class::Mender => s(74, 36, 8, 7, 13, 13, 10, 4, 2, 8),
            Class::Runeblade => s(104, 26, 18, 11, 14, 11, 10, 4, 3, 9),
            Class::Warden => s(126, 28, 15, 15, 13, 14, 10, 4, 2, 4),
            Class::Shadowblade => s(94, 22, 17, 9, 8, 10, 13, 5, 3, 18),
            Class::Dragoon => s(114, 16, 18, 13, 5, 9, 10, 4, 5, 6),
            Class::Bard => s(80, 34, 9, 8, 12, 12, 11, 4, 2, 10),
            Class::Alchemist => s(90, 30, 12, 9, 13, 11, 10, 4, 2, 8),
            Class::Geomancer => s(100, 32, 12, 11, 16, 12, 9, 4, 3, 7),
            Class::Summoner => s(62, 48, 6, 6, 17, 13, 9, 3, 2, 5),
            Class::Ascetic => s(104, 18, 15, 10, 8, 11, 12, 5, 3, 12),
            Class::Necromancer => s(82, 46, 7, 8, 18, 13, 9, 4, 2, 5),
            Class::Chronomancer => s(70, 38, 7, 7, 13, 12, 11, 4, 2, 7),
            Class::Bladedancer => s(84, 22, 14, 8, 9, 10, 13, 5, 3, 16),
            Class::Berserker => s(126, 12, 18, 9, 4, 7, 10, 4, 2, 4),
            Class::Engineer => s(92, 24, 15, 10, 9, 9, 10, 4, 2, 8),
            Class::Stormcaller => s(76, 38, 8, 7, 16, 11, 11, 4, 3, 8),
            Class::Oracle => s(74, 38, 7, 7, 13, 14, 10, 4, 2, 7),
        }
    }

    /// Crescita ogni 10 livelli (virgola fissa: si divide per 10).
    fn growth(self) -> Stats {
        let g = |max_hp, max_mp, atk, def, mag, res, spd| Stats {
            max_hp,
            max_mp,
            atk,
            def,
            mag,
            res,
            spd,
            ..Stats::default()
        };
        match self {
            Class::Vanguard => g(90, 10, 14, 12, 4, 7, 5),
            Class::Scout => g(70, 12, 13, 7, 5, 7, 8),
            Class::Arcanist => g(55, 30, 4, 5, 15, 11, 6),
            Class::Mender => g(60, 28, 5, 6, 12, 12, 6),
            Class::Runeblade => g(80, 18, 12, 9, 11, 9, 6),
            Class::Warden => g(98, 16, 10, 14, 10, 13, 5),
            Class::Shadowblade => g(72, 14, 13, 7, 6, 8, 9),
            Class::Dragoon => g(92, 10, 14, 12, 4, 7, 5),
            Class::Bard => g(65, 26, 7, 7, 10, 11, 7),
            Class::Alchemist => g(68, 22, 8, 8, 10, 10, 6),
            Class::Geomancer => g(80, 22, 9, 10, 14, 11, 5),
            Class::Summoner => g(52, 36, 4, 5, 17, 13, 5),
            Class::Ascetic => g(82, 12, 13, 9, 6, 10, 8),
            Class::Necromancer => g(58, 32, 4, 6, 16, 12, 5),
            Class::Chronomancer => g(56, 30, 4, 6, 13, 12, 8),
            Class::Bladedancer => g(70, 14, 13, 7, 7, 9, 9),
            Class::Berserker => g(96, 6, 16, 8, 3, 5, 6),
            Class::Engineer => g(74, 14, 13, 9, 7, 8, 6),
            Class::Stormcaller => g(60, 28, 5, 6, 15, 10, 7),
            Class::Oracle => g(62, 30, 5, 7, 13, 14, 6),
        }
    }

    pub fn stats_at(self, level: i32) -> Stats {
        let (b, g) = (self.base(), self.growth());
        let l = level.clamp(1, MAX_LEVEL) - 1;
        let f = |base: i32, gr: i32| base + gr * l / 10;
        Stats {
            max_hp: f(b.max_hp, g.max_hp),
            max_mp: f(b.max_mp, g.max_mp),
            atk: f(b.atk, g.atk),
            def: f(b.def, g.def),
            mag: f(b.mag, g.mag),
            res: f(b.res, g.res),
            spd: f(b.spd, g.spd),
            mov: b.mov,
            jump: b.jump,
            evade: b.evade,
        }
    }
}
