//! §14 practice on the Clear patch in engine/fixtures/armor.md. Synthetic
//! turn 31 forces, dedicated detailed dumps, no availability check. Use the
//! engine's provisional broad return fire and minimum sufficient losses.
//! Stop at surviving raw assault strength, before §15 or any assault charge.
//! All paired host inputs and private receipts are Axis, Commonwealth.

use cna_engine::{
    armor::{Audit, Error, Exchange, Status, Tanks},
    calendar::CampaignDate,
    equipment::Tank,
    Side,
};

pub mod policy {
    use cna_engine::{
        ammo::{Assault, Fire},
        armor::{Allocation, Order, Status, View},
        calendar::CampaignDate,
        equipment::Tank,
        Side,
    };

    #[derive(Clone, Copy, Debug)]
    pub enum Priority {
        KeepAssault,
        Split,
        KeepFire,
    }

    #[derive(Clone, Copy, Debug)]
    pub struct Bot {
        pub owner: Side,
        pub priority: Priority,
    }

    impl Bot {
        /// Reserve ammo for up to half the unit (round up) to assault.
        /// Fire with the affordable remainder and withhold any excess.
        pub fn commit(self, view: &View) -> Option<Order> {
            if self.owner != view.side || view.committed.is_some() {
                return None;
            }
            let t = &view.own;
            let ready = if t.status == Status::Ready { t.toe } else { 0 };
            let rate = Fire::CloseAssault(Assault::Armor).rate();
            let assault = (t.dump / rate).min(u32::from(ready.div_ceil(2)));
            let left = t.dump - assault * rate;
            let fire = (left / Fire::AntiArmor.rate()).min(u32::from(ready) - assault);
            Some(Order {
                serial: view.serial,
                fire: fire as u8,
                assault: assault as u8,
            })
        }

        /// §§14.43–44. Defer the split until the owner has a choice.
        /// On an odd split, take the extra loss from the firing group.
        pub fn allocate(self, view: &View) -> Option<Allocation> {
            if self.owner != view.side {
                return None;
            }
            let order = view.committed?;
            let required = view.allocate?;
            let preferred = match self.priority {
                Priority::KeepAssault => required,
                Priority::Split => required.div_ceil(2),
                Priority::KeepFire => 0,
            };
            let fire = preferred.clamp(required.saturating_sub(order.assault), order.fire);
            Some(Allocation {
                serial: view.serial,
                fire,
                assault: required - fire,
            })
        }

        /// An owner can count its surviving contribution before a host
        /// aggregates units under §11.34. Never round this unit in isolation.
        pub fn assault_raw(self, view: &View) -> Option<u16> {
            if self.owner != view.side {
                return None;
            }
            let (report, _) = view.result.as_ref()?;
            let model = match view.own.equipment.as_str() {
                "Pz III E" => Tank::PzIIIE,
                "A10 Cruiser" => Tank::A10Cruiser,
                _ => return None,
            };
            let ratings = model.ratings(CampaignDate::from_turn(31).ok()?);
            let rating = if self.owner == view.phasing {
                ratings.close_offense
            } else {
                ratings.close_defense
            };
            Some(u16::from(report.surviving_assault) * u16::from(rating))
        }
    }
}

use policy::{Bot, Priority};

pub const ACTORS: [&str; 2] = ["axis", "commonwealth"];
pub const ROLLS: [Option<[u8; 2]>; 2] = [Some([6, 3]), Some([6, 1])];

pub fn start(dumps: [u32; 2]) -> Exchange {
    let group = |i: usize, unit: &str, hex: &str, label: &str, model: Tank| {
        let ratings = model.ratings(CampaignDate::from_turn(31).unwrap());
        Tanks {
            unit: unit.into(),
            hex: hex.into(),
            equipment: label.into(),
            anti_armor: ratings.anti_armor,
            protection: ratings.armor_protection,
            toe: 4,
            status: Status::Ready,
            dump: dumps[i],
        }
    };
    Exchange::new(
        7,
        Side::Axis,
        ACTORS,
        [
            group(0, "01", "B1219", "Pz III E", Tank::PzIIIE),
            group(1, "02", "B1220", "A10 Cruiser", Tank::A10Cruiser),
        ],
    )
    .unwrap()
}

fn owners(priorities: [Priority; 2]) -> [Bot; 2] {
    [
        Bot {
            owner: Side::Axis,
            priority: priorities[0],
        },
        Bot {
            owner: Side::Commonwealth,
            priority: priorities[1],
        },
    ]
}

/// Trusted host. Neither policy receives the exchange, dice or audit.
pub fn play(
    host: &mut Exchange,
    priorities: [Priority; 2],
    dice: [Option<[u8; 2]>; 2],
) -> Result<Audit, Error> {
    let bots = owners(priorities);
    for (actor, bot) in ACTORS.into_iter().zip(bots) {
        let mut seat = host.seat(actor)?;
        let order = bot.commit(&seat.view()).ok_or(Error::MissingOrder)?;
        seat.submit(order)?;
    }
    host.resolve(dice)?;
    for (actor, bot) in ACTORS.into_iter().zip(bots) {
        let mut seat = host.seat(actor)?;
        if let Some(loss) = bot.allocate(&seat.view()) {
            seat.allocate(loss)?;
        }
    }
    host.audit().ok_or(Error::InvalidAllocation)
}

#[cfg(not(test))]
fn main() {
    use Priority::*;
    println!("Private host audit — Axis and Commonwealth");
    for (dumps, priorities) in [
        ([10, 10], [KeepAssault, KeepFire]),
        ([10, 10], [Split, Split]),
        ([10, 10], [KeepFire, KeepAssault]),
        ([7, 10], [KeepAssault, Split]),
    ] {
        let mut host = start(dumps);
        let record = play(&mut host, priorities, ROLLS).unwrap();
        let mut replay = start(dumps).replay(&record).unwrap();
        for (i, (actor, bot)) in ACTORS.into_iter().zip(owners(priorities)).enumerate() {
            let view = host.seat(actor).unwrap().view();
            assert_eq!(view, replay.seat(actor).unwrap().view());
            println!(
                "{actor} {:?} — {:?}, losses {:?}, surviving raw assault {}",
                priorities[i],
                record.orders[i],
                record.allocations[i],
                bot.assault_raw(&view).unwrap()
            );
        }
        println!("Replay matched.");
    }
}
