//! Presagi: una condizione che vale per tutta la battaglia e per entrambe le
//! squadre. Rende diverse due battaglie sulla stessa mappa.

use crate::ability::Element;
use crate::rng::Rng;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Omen {
    /// Bruma su molte caselle all'inizio.
    Fog,
    /// Ogni giro una casella prende fuoco.
    Wildfire,
    /// Tutti si bagnano di continuo; il fuoco è più debole.
    Rain,
    /// Ombra e critici più forti.
    RedMoon,
    /// Le spinte arrivano più lontano, il vento è più forte.
    Gale,
    /// Terreni sacri sparsi e cure più forti.
    Sanctity,
    /// L'acqua è ghiacciata, il ghiaccio più forte.
    DeepFrost,
    /// Gli status vanno a segno più spesso.
    WitchHour,
    /// Più bottino.
    Fortune,
    /// Si comincia furiosi.
    HotBlood,
    /// Rovi sparsi sul campo.
    Overgrowth,
    /// Il fulmine è più forte e il tempo scorre: tutti cominciano rapidi.
    Static,
}

impl Omen {
    pub const ALL: [Omen; 12] = [
        Omen::Fog,
        Omen::Wildfire,
        Omen::Rain,
        Omen::RedMoon,
        Omen::Gale,
        Omen::Sanctity,
        Omen::DeepFrost,
        Omen::WitchHour,
        Omen::Fortune,
        Omen::HotBlood,
        Omen::Overgrowth,
        Omen::Static,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Omen::Fog => "fog",
            Omen::Wildfire => "wildfire",
            Omen::Rain => "rain",
            Omen::RedMoon => "red_moon",
            Omen::Gale => "gale",
            Omen::Sanctity => "sanctity",
            Omen::DeepFrost => "deep_frost",
            Omen::WitchHour => "witch_hour",
            Omen::Fortune => "fortune",
            Omen::HotBlood => "hot_blood",
            Omen::Overgrowth => "overgrowth",
            Omen::Static => "static",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Omen::Fog => "Nebbia fitta",
            Omen::Wildfire => "Incendi",
            Omen::Rain => "Pioggia battente",
            Omen::RedMoon => "Luna rossa",
            Omen::Gale => "Vento di burrasca",
            Omen::Sanctity => "Terra consacrata",
            Omen::DeepFrost => "Gelata",
            Omen::WitchHour => "Ora delle streghe",
            Omen::Fortune => "Stella dei mercanti",
            Omen::HotBlood => "Sangue caldo",
            Omen::Overgrowth => "Rovi dappertutto",
            Omen::Static => "Aria elettrica",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Omen::Fog => "bruma su molte caselle: chi ci sta dentro è difficile da colpire",
            Omen::Wildfire => "a ogni giro una casella prende fuoco",
            Omen::Rain => "a ogni giro ci si bagna: attenti a fulmini e ghiaccio; fuoco −20%",
            Omen::RedMoon => "ombra +25% e critici +8%",
            Omen::Gale => "spinte di una casella in più, vento +25%",
            Omen::Sanctity => "terreni sacri sul campo, cure +20%",
            Omen::DeepFrost => "l'acqua è ghiacciata, ghiaccio +25%",
            Omen::WitchHour => "status negativi +25% di riuscita",
            Omen::Fortune => "bottino più frequente e più raro",
            Omen::HotBlood => "tutti cominciano sotto Furia",
            Omen::Overgrowth => "rovi sparsi sul campo",
            Omen::Static => "fulmine +25%, tutti cominciano rapidi",
        }
    }

    /// Danni in più (o in meno) di un elemento, in percentuale.
    pub fn element_pct(self, e: Element) -> i32 {
        match (self, e) {
            (Omen::RedMoon, Element::Dark)
            | (Omen::Gale, Element::Wind)
            | (Omen::DeepFrost, Element::Ice)
            | (Omen::Static, Element::Thunder) => 25,
            (Omen::Sanctity, Element::Holy) => 15,
            (Omen::Rain, Element::Fire) => -20,
            _ => 0,
        }
    }

    /// Presagio di una battaglia: circa due su tre ne hanno uno.
    pub fn roll(rng: &mut Rng) -> Option<Omen> {
        rng.percent(65)
            .then(|| Self::ALL[rng.below(Self::ALL.len() as u32) as usize])
    }
}
