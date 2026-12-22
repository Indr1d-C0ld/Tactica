//! Status alterati. Le durate si contano nei turni dell'unità che li subisce
//! (diminuiscono alla fine di ogni suo turno, anche se lo salta dormendo).

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    /// Perde l'8% degli HP massimi a fine turno.
    Poison,
    /// Salta i turni; si sveglia se subisce danni. I colpi fisici vanno sempre a segno.
    Sleep,
    /// Non può usare magie, cure e incantesimi di supporto.
    Silence,
    /// Accumula iniziativa a metà velocità.
    Slow,
    /// Non può muoversi.
    Root,
    /// Accumula iniziativa una volta e mezza più in fretta.
    Haste,
    /// Riduce di un terzo i danni fisici subiti.
    Aegis,
    /// Recupera l'8% degli HP massimi a fine turno.
    Regen,
    /// Appesantito: −2 movimento e −1 salto.
    Burden,
    /// In volo: ignora dislivelli e costi del terreno.
    Flight,
    /// Perde il 6% degli HP massimi a fine turno e infligge il 10% di danni fisici in meno.
    Burn,
    /// Il fulmine lo colpisce più forte, il ghiaccio lo congela, la terra lo impantana.
    Wet,
    /// Salta il turno; un colpo fisico o di terra lo frantuma.
    Frozen,
    /// I suoi colpi fisici mancano molto più spesso.
    Blind,
    /// Infligge il 25% di danni in più e ne subisce il 10% in più.
    Fury,
    /// Infligge il 25% di danni in meno.
    Weak,
    /// Subisce il 25% di danni fisici in più.
    Broken,
    /// Subisce il 15% di danni in più e colpi critici più spesso.
    Marked,
    /// Riduce di un terzo i danni magici subiti.
    Veil,
    /// Magie e cure più forti del 25%.
    Focus,
    /// Allo scadere cade KO (i campioni perdono metà degli HP).
    Doom,
    /// Le cure ricevute valgono la metà.
    Blight,
    /// Non può essere preso di mira da lontano; svanisce quando attacca.
    Shadow,
}

/// Effetto di un'abilità: status, probabilità (%) e durata (turni).
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StatusEffect {
    pub status: Status,
    pub chance: i32,
    pub duration: i32,
}

pub const TICK_PCT: i32 = 8;
pub const BURN_PCT: i32 = 6;

impl Status {
    pub const ALL: [Status; 23] = [
        Status::Poison,
        Status::Sleep,
        Status::Silence,
        Status::Slow,
        Status::Root,
        Status::Haste,
        Status::Aegis,
        Status::Regen,
        Status::Burden,
        Status::Flight,
        Status::Burn,
        Status::Wet,
        Status::Frozen,
        Status::Blind,
        Status::Fury,
        Status::Weak,
        Status::Broken,
        Status::Marked,
        Status::Veil,
        Status::Focus,
        Status::Doom,
        Status::Blight,
        Status::Shadow,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Status::Poison => "Veleno",
            Status::Sleep => "Sonno",
            Status::Silence => "Silenzio",
            Status::Slow => "Lentezza",
            Status::Root => "Radici",
            Status::Haste => "Rapidità",
            Status::Aegis => "Egida",
            Status::Regen => "Rigenerazione",
            Status::Burden => "Zavorra",
            Status::Flight => "Volo",
            Status::Burn => "Ustione",
            Status::Wet => "Bagnato",
            Status::Frozen => "Congelato",
            Status::Blind => "Cecità",
            Status::Fury => "Furia",
            Status::Weak => "Debolezza",
            Status::Broken => "Breccia",
            Status::Marked => "Marchio",
            Status::Veil => "Velo",
            Status::Focus => "Concentrazione",
            Status::Doom => "Condanna",
            Status::Blight => "Maleficio",
            Status::Shadow => "Ombra",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Status::Poison => "poison",
            Status::Sleep => "sleep",
            Status::Silence => "silence",
            Status::Slow => "slow",
            Status::Root => "root",
            Status::Haste => "haste",
            Status::Aegis => "aegis",
            Status::Regen => "regen",
            Status::Burden => "burden",
            Status::Flight => "flight",
            Status::Burn => "burn",
            Status::Wet => "wet",
            Status::Frozen => "frozen",
            Status::Blind => "blind",
            Status::Fury => "fury",
            Status::Weak => "weak",
            Status::Broken => "broken",
            Status::Marked => "marked",
            Status::Veil => "veil",
            Status::Focus => "focus",
            Status::Doom => "doom",
            Status::Blight => "blight",
            Status::Shadow => "shadow",
        }
    }

    /// Spiegazione per l'interfaccia.
    pub fn describe(self) -> &'static str {
        match self {
            Status::Poison => "Perde l'8% degli HP massimi a fine turno.",
            Status::Sleep => "Salta i turni; si sveglia se subisce danni.",
            Status::Silence => "Non può usare magie, cure e incantesimi di supporto.",
            Status::Slow => "Accumula iniziativa a metà velocità; MOV −1.",
            Status::Root => "Non può muoversi.",
            Status::Haste => "Accumula iniziativa una volta e mezza più in fretta; MOV +1.",
            Status::Aegis => "Riduce di un terzo i danni fisici subiti.",
            Status::Regen => "Recupera l'8% degli HP massimi a fine turno.",
            Status::Burden => "Appesantito: MOV −2 e salto −1.",
            Status::Flight => "Ignora dislivelli e costi del terreno.",
            Status::Burn => {
                "Perde il 6% degli HP massimi a fine turno e infligge il 10% di danni fisici in meno."
            }
            Status::Wet => {
                "Il fulmine lo colpisce più forte, il ghiaccio lo congela, la terra lo impantana."
            }
            Status::Frozen => "Salta il turno; un colpo fisico o di terra lo frantuma.",
            Status::Blind => "I suoi colpi fisici mancano molto più spesso.",
            Status::Fury => "Infligge il 25% di danni in più e ne subisce il 10% in più.",
            Status::Weak => "Infligge il 25% di danni in meno.",
            Status::Broken => "Subisce il 25% di danni fisici in più.",
            Status::Marked => "Subisce il 15% di danni in più e colpi critici più spesso.",
            Status::Veil => "Riduce di un terzo i danni magici subiti.",
            Status::Focus => "Magie e cure più forti del 25%.",
            Status::Doom => "Allo scadere cade KO (i campioni perdono metà degli HP).",
            Status::Blight => "Le cure ricevute valgono la metà.",
            Status::Shadow => "Non può essere preso di mira da lontano; svanisce quando attacca.",
        }
    }

    pub fn from_key(k: &str) -> Option<Status> {
        Status::ALL.into_iter().find(|s| s.key() == k)
    }

    pub fn is_negative(self) -> bool {
        matches!(
            self,
            Status::Poison
                | Status::Sleep
                | Status::Silence
                | Status::Slow
                | Status::Root
                | Status::Burden
                | Status::Burn
                | Status::Wet
                | Status::Frozen
                | Status::Blind
                | Status::Weak
                | Status::Broken
                | Status::Marked
                | Status::Doom
                | Status::Blight
        )
    }

    /// Status che si annullano a vicenda.
    pub fn opposite(self) -> Option<Status> {
        match self {
            Status::Haste => Some(Status::Slow),
            Status::Slow => Some(Status::Haste),
            Status::Flight => Some(Status::Burden),
            Status::Burden => Some(Status::Flight),
            Status::Fury => Some(Status::Weak),
            Status::Weak => Some(Status::Fury),
            _ => None,
        }
    }
}
