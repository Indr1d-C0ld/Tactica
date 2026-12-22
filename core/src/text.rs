//! Descrizioni testuali (italiano) degli eventi di battaglia, condivise da
//! demo da terminale e client.

use crate::battle::Event;
use crate::unit::UnitId;

/// Descrive un evento; `n` restituisce il nome da mostrare per un'unità.
/// `None` per eventi senza interesse narrativo (inizio turno, movimento nullo).
pub fn describe_event(e: &Event, n: &dyn Fn(UnitId) -> String) -> Option<String> {
    Some(match e {
        Event::TurnStarted { .. } => return None,
        Event::TurnSkipped { unit } => format!("  {} è sospeso e salta il turno", n(*unit)),
        Event::Moved { unit, from, to } if from != to => {
            format!(
                "{} si sposta ({},{}) -> ({},{})",
                n(*unit),
                from.x,
                from.y,
                to.x,
                to.y
            )
        }
        Event::Moved { .. } => return None,
        Event::AbilityUsed {
            unit,
            ability,
            target,
        } => {
            format!(
                "{} usa {} su ({},{})",
                n(*unit),
                ability.def().name,
                target.x,
                target.y
            )
        }
        Event::Damaged {
            unit,
            amount,
            hp,
            crit,
            combo,
            ..
        } => {
            let combo = combo.map_or(String::new(), |c| format!("{}! ", c.name()));
            let crit = if *crit { "Colpo critico! " } else { "" };
            format!(
                "  {combo}{crit}{} subisce {amount} danni (HP {hp})",
                n(*unit)
            )
        }
        Event::Healed { amount: 0, .. } => return None,
        Event::Healed {
            unit, amount, hp, ..
        } => format!("  {} recupera {amount} HP (HP {hp})", n(*unit)),
        Event::Missed { unit, .. } => format!("  mancato {}", n(*unit)),
        Event::Defeated { unit } => format!("  {} è fuori combattimento", n(*unit)),
        Event::ItemUsed { unit, item, .. } => format!("{} usa {}", n(*unit), item.name()),
        Event::Revived { unit, hp, .. } => format!("  {} torna in piedi (HP {hp})", n(*unit)),
        Event::MpRestored {
            unit, amount, mp, ..
        } => {
            format!("  {} recupera {amount} MP (MP {mp})", n(*unit))
        }
        Event::LootDropped { unit, rarity, .. } => {
            format!("  {} lascia cadere un oggetto {}", n(*unit), rarity.name())
        }
        Event::LootPicked { unit, item, .. } => {
            format!(
                "{} raccoglie {} ({})",
                n(*unit),
                item.name(),
                item.rarity().name()
            )
        }
        Event::TerrainDamage {
            unit,
            terrain,
            amount,
            hp,
        } => {
            format!(
                "  {} subisce {amount} danni da {} (HP {hp})",
                n(*unit),
                terrain.name()
            )
        }
        Event::StatuteViolated { unit, statute } => {
            format!("  ! {} viola lo statuto «{}»", n(*unit), statute.name())
        }
        Event::Suspended { unit, turns } => format!("  ! {} sospeso per {turns} turni", n(*unit)),
        Event::Expelled { unit } => format!("  ! {} espulso dalla battaglia", n(*unit)),
        Event::LevelUp { unit, level } => format!("  {} sale al livello {level}", n(*unit)),
        Event::StatusApplied { unit, status } => {
            format!("  {} è colpito da {}", n(*unit), status.name())
        }
        Event::StatusResisted { unit, status } => {
            format!("  {} resiste a {}", n(*unit), status.name())
        }
        Event::StatusCleared { unit, status } => {
            format!("  {} non è più affetto da {}", n(*unit), status.name())
        }
        Event::StatusExpired { unit, status } => {
            format!("  {} svanisce da {}", status.name(), n(*unit))
        }
        Event::StatusDamage {
            unit,
            status,
            amount,
            hp,
        } => {
            format!(
                "  {} subisce {amount} danni da {} (HP {hp})",
                n(*unit),
                status.name()
            )
        }
        Event::Reacted { unit, reflex } => format!("  {}: {}", n(*unit), reflex.name()),
        Event::Pushed { unit, fall: 0, .. } => format!("  {} viene spostato", n(*unit)),
        Event::Pushed { unit, fall, hp, .. } => format!(
            "  {} viene spostato e subisce {fall} danni (HP {hp})",
            n(*unit)
        ),
        Event::CtShifted { amount: 0, .. } => return None,
        Event::CtShifted { unit, amount } if *amount > 0 => {
            format!("  {} guadagna iniziativa", n(*unit))
        }
        Event::CtShifted { unit, .. } => format!("  {} perde iniziativa", n(*unit)),
        Event::MpBurned { unit, amount, .. } => format!("  {} perde {amount} MP", n(*unit)),
        Event::Endured { unit } => format!("  {} resiste con 1 HP!", n(*unit)),
        Event::FieldSet { kind, pos } => {
            format!("  {} su ({},{})", kind.name(), pos.x, pos.y)
        }
        Event::FieldGone { .. } => return None,
        Event::FieldDamage {
            unit,
            kind,
            amount,
            hp,
        } => format!(
            "  {} subisce {amount} danni da {} (HP {hp})",
            n(*unit),
            kind.name()
        ),
        Event::Asleep { unit } => format!("  {} salta il turno", n(*unit)),
        Event::BattleEnded { .. } => "Battaglia conclusa".to_string(),
    })
}
