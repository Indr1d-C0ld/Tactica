//! Reazioni elementali: cosa succede quando un elemento incontra uno status.

use crate::ability::{Element, Kind};
use crate::status::Status;
use crate::unit::Unit;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Combo {
    /// Fulmine su Bagnato: +40%, la scossa passa ai vicini bagnati.
    Conduct,
    /// Ghiaccio su Bagnato: il bersaglio si congela.
    Freeze,
    /// Acqua o ghiaccio su Ustione, fuoco su Congelato: +20% e bruma.
    Steam,
    /// Fuoco su Veleno: +45%, consuma il veleno.
    Detonate,
    /// Vento su Ustione: le fiamme passano ai vicini.
    Spread,
    /// Terra su Bagnato: +15% e Zavorra.
    Mud,
    /// Colpo fisico o terra su Congelato: +50% e Breccia.
    Shatter,
    /// Luce su Maleficio o Condanna: +40% e li dissolve.
    Exorcise,
    /// Ombra su Rigenerazione: +25%, la rigenerazione passa a chi colpisce.
    Wither,
}

impl Combo {
    pub const ALL: [Combo; 9] = [
        Combo::Conduct,
        Combo::Freeze,
        Combo::Steam,
        Combo::Detonate,
        Combo::Spread,
        Combo::Mud,
        Combo::Shatter,
        Combo::Exorcise,
        Combo::Wither,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Combo::Conduct => "conduct",
            Combo::Freeze => "freeze",
            Combo::Steam => "steam",
            Combo::Detonate => "detonate",
            Combo::Spread => "spread",
            Combo::Mud => "mud",
            Combo::Shatter => "shatter",
            Combo::Exorcise => "exorcise",
            Combo::Wither => "wither",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Combo::Conduct => "Conduzione",
            Combo::Freeze => "Congelamento",
            Combo::Steam => "Vapore",
            Combo::Detonate => "Detonazione",
            Combo::Spread => "Propagazione",
            Combo::Mud => "Fango",
            Combo::Shatter => "Frattura",
            Combo::Exorcise => "Esorcismo",
            Combo::Wither => "Appassimento",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Combo::Conduct => "fulmine su Bagnato: +40%, la scossa passa ai vicini bagnati",
            Combo::Freeze => "ghiaccio su Bagnato: congela",
            Combo::Steam => "acqua o ghiaccio su Ustione, fuoco su Congelato: +20% e bruma",
            Combo::Detonate => "fuoco su Veleno: +45%",
            Combo::Spread => "vento su Ustione: le fiamme passano ai vicini",
            Combo::Mud => "terra su Bagnato: +15% e Zavorra",
            Combo::Shatter => "colpo fisico o terra su Congelato: +50% e Breccia",
            Combo::Exorcise => "luce su Maleficio o Condanna: +40% e li dissolve",
            Combo::Wither => "ombra su Rigenerazione: +25% e la ruba",
        }
    }

    pub fn damage_pct(self) -> i32 {
        match self {
            Combo::Conduct | Combo::Exorcise => 140,
            Combo::Freeze => 110,
            Combo::Steam => 120,
            Combo::Detonate => 145,
            Combo::Spread | Combo::Mud => 115,
            Combo::Shatter => 150,
            Combo::Wither => 125,
        }
    }

    /// Reazione prodotta da un colpo su un bersaglio.
    pub fn of(element: Option<Element>, kind: Kind, t: &Unit) -> Option<Combo> {
        use Element::*;
        if !matches!(kind, Kind::Physical | Kind::Magic) {
            return None;
        }
        let has = |s| t.has(s);
        match element {
            Some(Thunder) if has(Status::Wet) => Some(Combo::Conduct),
            Some(Ice) if has(Status::Wet) => Some(Combo::Freeze),
            Some(Ice | Water) if has(Status::Burn) => Some(Combo::Steam),
            Some(Fire) if has(Status::Frozen) => Some(Combo::Steam),
            Some(Fire) if has(Status::Poison) => Some(Combo::Detonate),
            Some(Wind) if has(Status::Burn) => Some(Combo::Spread),
            Some(Earth) if has(Status::Frozen) => Some(Combo::Shatter),
            Some(Earth) if has(Status::Wet) => Some(Combo::Mud),
            Some(Holy) if has(Status::Blight) || has(Status::Doom) => Some(Combo::Exorcise),
            Some(Dark) if has(Status::Regen) => Some(Combo::Wither),
            Some(Ice) => None,
            _ if kind == Kind::Physical && has(Status::Frozen) => Some(Combo::Shatter),
            _ => None,
        }
    }
}
