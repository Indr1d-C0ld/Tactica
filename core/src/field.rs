//! Campi: effetti temporanei sulle caselle (fiamme, ghiaccio, bruma...).
//!
//! Nascono dalle abilità e dalle reazioni fra elementi e terreno, durano
//! alcuni giri e valgono per chiunque ci passi o ci si fermi. Su una casella
//! ce n'è al massimo uno: il nuovo sostituisce il vecchio.

use crate::map::Pos;

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldKind {
    /// Brucia chi termina il turno sulla casella.
    Fire,
    /// Copre l'acqua: ci si cammina come su terreno solido, ma si schiva peggio.
    Ice,
    /// Nasconde: schivata +20.
    Mist,
    /// Avvelena chi termina il turno sulla casella.
    Miasma,
    /// Cura chi termina il turno sulla casella.
    Holy,
    /// Ferisce chi si ferma sulla casella e costa un passo in più.
    Thorns,
}

impl FieldKind {
    pub const ALL: [FieldKind; 6] = [
        FieldKind::Fire,
        FieldKind::Ice,
        FieldKind::Mist,
        FieldKind::Miasma,
        FieldKind::Holy,
        FieldKind::Thorns,
    ];

    pub fn key(self) -> &'static str {
        match self {
            FieldKind::Fire => "fire",
            FieldKind::Ice => "ice",
            FieldKind::Mist => "mist",
            FieldKind::Miasma => "miasma",
            FieldKind::Holy => "holy",
            FieldKind::Thorns => "thorns",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            FieldKind::Fire => "Fiamme",
            FieldKind::Ice => "Lastra di ghiaccio",
            FieldKind::Mist => "Bruma",
            FieldKind::Miasma => "Miasma",
            FieldKind::Holy => "Suolo sacro",
            FieldKind::Thorns => "Rovi",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            FieldKind::Fire => "brucia chi ci finisce il turno (6% HP e Ustione)",
            FieldKind::Ice => "l'acqua gelata si attraversa a piedi; schivata −10",
            FieldKind::Mist => "schivata +20",
            FieldKind::Miasma => "avvelena chi ci finisce il turno",
            FieldKind::Holy => "cura il 6% degli HP a chi ci finisce il turno",
            FieldKind::Thorns => "5% HP a chi ci entra o ci resta; costa un passo in più",
        }
    }

    /// Utile o dannoso per chi ci sta sopra?
    pub fn is_harmful(self) -> bool {
        matches!(
            self,
            FieldKind::Fire | FieldKind::Miasma | FieldKind::Thorns
        )
    }

    pub fn evade(self) -> i32 {
        match self {
            FieldKind::Mist => 20,
            FieldKind::Ice => -10,
            _ => 0,
        }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Field {
    pub pos: Pos,
    pub kind: FieldKind,
    /// Turno della battaglia in cui svanisce.
    pub until: u32,
}
