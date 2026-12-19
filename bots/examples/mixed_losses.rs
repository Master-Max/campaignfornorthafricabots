//! Private host rehearsal extending combined_assault through §15.83 and
//! §15.87. Single Clear attack, detailed ammunition, Axis then Commonwealth.
//! Use the engine's provisional player-wide DP reading. No retreat, capture,
//! elimination, advance, subsequent movement or campaign clock changes.

#[allow(dead_code)]
#[path = "combined_assault.rs"]
mod combined;

use cna_engine::{
    assault::losses::{Audit, Error, View, Window},
    Side::{Axis, Commonwealth},
};
pub use combined::{policy::Priority, Host, Record as AssaultRecord};

pub mod policy {
    use cna_engine::{
        assault::losses::{Allocation, View},
        Side,
    };

    #[derive(Clone, Copy, Debug)]
    pub enum Preserve {
        Tanks,
        Infantry,
    }

    pub struct Bot {
        pub owner: Side,
        pub preserve: Preserve,
    }

    impl Bot {
        /// Use only the choices offered to this owner. Break ties by
        /// conserving as many TOE of the other type as possible.
        pub fn choose(&self, view: &View) -> Option<Allocation> {
            if view.side != self.owner || view.result.is_some() || view.raw_due == 0 {
                return None;
            }
            view.choices
                .iter()
                .copied()
                .min_by_key(|a| match self.preserve {
                    Preserve::Tanks => (a.tanks, a.infantry),
                    Preserve::Infantry => (a.infantry, a.tanks),
                })
        }
    }
}

use policy::{Bot, Preserve};

/// The preceding rehearsal binds the trusted setup, armor decisions and
/// host rolls. Never use a replay candidate to supply these inputs.
fn open(original: &AssaultRecord) -> Result<Window, Error> {
    let source = original.audit().map_err(Error::Assault)?;
    let verified = original.verify(source).map_err(Error::Assault)?;
    Window::new(&verified.setup, source)
}

/// Keep the preceding fight available even when settlement stops.
pub fn settle(original: &AssaultRecord, goals: [Preserve; 2]) -> Result<Record<'_>, Error> {
    let mut window = open(original)?;
    let actors = &original.audit().map_err(Error::Assault)?.setup.actors;
    let mut play = |i: usize| -> Result<View, Error> {
        let mut seat = window.seat(&actors[i])?;
        let bot = Bot {
            owner: [Axis, Commonwealth][i],
            preserve: goals[i],
        };
        if let Some(choice) = bot.choose(seat.view()) {
            seat.allocate(choice)?;
        }
        Ok(seat.view().clone())
    };
    let owners = [play(0)?, play(1)?];
    let audit = window.audit().ok_or(Error::InvalidAllocation)?;
    Ok(Record {
        original,
        owners,
        audit,
    })
}

/// Private host record. Only route receipt() to an authenticated actor.
pub struct Record<'a> {
    original: &'a AssaultRecord,
    owners: [View; 2],
    audit: Audit,
}

impl Record<'_> {
    pub fn audit(&self) -> &Audit {
        &self.audit
    }

    pub fn receipt(&self, actor: &str) -> Option<&View> {
        let side = self.original.receipt(actor)?.side;
        self.owners.iter().find(|v| v.side == side)
    }

    /// Reapply recorded allocations without a policy. Compare both owner
    /// receipts so a different legal choice cannot replace the original.
    pub fn verify(&self, candidate: &Audit) -> Result<(), Error> {
        let mut replay = open(self.original)?.replay(candidate)?;
        for (actor, expected) in self.audit.assault.setup.actors.iter().zip(&self.owners) {
            if replay.seat(actor)?.view() != expected {
                return Err(Error::InvalidReplay);
            }
        }
        Ok(())
    }
}

#[cfg(not(test))]
fn main() {
    use Preserve::{Infantry, Tanks};
    use Priority::{KeepAssault, KeepFire};
    println!("Private host trace in TOE points, Axis then Commonwealth");
    for (pairs, priority, goals) in [
        ([[3, 4], [6, 6]], KeepAssault, [Tanks, Tanks]),
        ([[3, 4], [6, 6]], KeepAssault, [Infantry, Tanks]),
        ([[4, 5], [6, 6]], KeepAssault, [Tanks, Tanks]),
        ([[4, 5], [6, 6]], KeepFire, [Tanks, Tanks]),
        ([[6, 6], [6, 6]], KeepAssault, [Infantry, Tanks]),
        ([[1, 2], [2, 1]], KeepAssault, [Tanks, Infantry]),
    ] {
        let assault = Host::with_pairs([18; 2], pairs)
            .play([priority, KeepAssault], [0; 2])
            .unwrap();
        let record = settle(&assault, goals).unwrap();
        record.verify(record.audit()).unwrap();
        println!("{pairs:?} · Axis {priority:?} · preserve {goals:?} · replay matched");
        for actor in &record.audit().assault.setup.actors {
            let view = record.receipt(actor).unwrap();
            let r = view.result.unwrap();
            println!(
                "  {actor} infantry {} (lost {}), tanks {} (lost {}), {:?}, {} DP",
                r.infantry,
                r.lost.infantry,
                r.surviving_tanks(),
                r.lost.tanks,
                r.infantry_marker,
                r.dp
            );
        }
    }
}
