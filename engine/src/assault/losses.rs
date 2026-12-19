//! §§15.71–87, 6.21–22. One ordinary, adjacent, single-hex assault per
//! side after §14. No retreat, capture, elimination, advance or clock step.
//! The host retains the original setup and §15.79 receipt. Give each
//! authenticated actor only its Seat (§§3.61–62 addenda). Both owners can
//! finish independently. Do not publish either reply or pending status.
//!
//! Count surviving §15 participants at the start of Close Assault. Earlier
//! §14 wrecks neither pay §15.83 losses nor count toward §15.87 (§11.0).
//! A tank battalion participates if it contributes at least one assault TOE.
//! Mark that unit even if its remaining TOE after casualties are all firers.
//! This records §15.81 markers only, without determining subsequent ZOCs,
//! breaking off, or the location/recovery of newly destroyed tanks.

use super::{Audit as Assault, Contribution, Loss, Setup, Stop};
use crate::{foot_assault::Ledger, retreat::Marker, Side};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Assault(Stop),
    Retreat,
    DefenderExposure,
    Elimination,
    WrongSeat,
    Stale,
    Closed,
    InvalidAllocation,
    InvalidReplay,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Allocation {
    pub serial: u64,
    pub infantry: u8,
    /// Only surviving TOE assigned to Close Assault can be removed here.
    pub tanks: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Outcome {
    /// §15 casualties only. Keep new tank wrecks separate from §14.
    pub lost: Allocation,
    pub infantry: u8,
    pub assault_tanks: u8,
    pub firing_survivors: u8,
    pub withheld: u8,
    /// Remaining participating Raw points at this assault's ratings.
    pub raw: u32,
    pub dp: u8,
    pub infantry_cp: Ledger,
    pub tank_cp: Ledger,
    pub infantry_marker: Marker,
    pub tank_marker: Marker,
    pub dump_remaining: u32,
}

impl Outcome {
    pub fn surviving_tanks(&self) -> u16 {
        u16::from(self.assault_tanks) + u16::from(self.firing_survivors) + u16::from(self.withheld)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub serial: u64,
    pub side: Side,
    pub infantry: u8,
    pub prior_wrecks: u8,
    pub before: Contribution,
    pub infantry_rating: u8,
    pub tank_rating: u8,
    pub percent: u8,
    pub raw_due: u32,
    pub marker: Marker,
    /// Supported non-eliminating allocations. Empty after this seat settles.
    pub choices: Vec<Allocation>,
    pub result: Option<Outcome>,
}

impl View {
    fn new(assault: &Assault, side: Side, i: usize) -> Result<Self, Error> {
        let s = &assault.setup;
        let f = &s.support[i];
        let before = assault.contributions[i];
        let armor = assault.armor.outcome.reports[i];
        if armor.surviving == 0 {
            return Err(Error::Elimination);
        }
        let attacking = side == s.phasing;
        let r = s.ratings(i).map_err(Error::Assault)?;
        let (percent, infantry_rating, tank_rating) = if attacking {
            (assault.attack.loss_percent, f.offense, r.close_offense)
        } else {
            let Loss::Percent(p) = assault.defense.loss else {
                return Err(Error::Assault(Stop::DefenderLoss(assault.defense.loss)));
            };
            // §§15.16, 15.21, 15.83b,d. Withheld points and surviving
            // anti-armor firers might change the base or eligible payers.
            if p != 0 && (before.firing_survivors != 0 || before.withheld != 0) {
                return Err(Error::DefenderExposure);
            }
            (p, f.defense, r.close_defense)
        };
        let product = before.raw * u32::from(percent);
        let raw_due = if attacking {
            product.div_ceil(100)
        } else {
            product / 100
        };
        let mut view = Self {
            serial: s.serial,
            side,
            infantry: f.toe,
            prior_wrecks: armor.destroyed,
            before,
            infantry_rating,
            tank_rating,
            percent,
            raw_due,
            marker: if assault.attack.engaged_if_no_retreat {
                Marker::Engaged
            } else {
                Marker::Contact
            },
            choices: Vec::new(),
            result: None,
        };
        if raw_due == 0 {
            view.apply(Allocation {
                serial: s.serial,
                infantry: 0,
                tanks: 0,
            });
            return Ok(view);
        }

        // §15.83d: remove enough whole TOE. Allow rounding excess only
        // when returning ANY one casualty leaves the bill unpaid. Do not
        // force the fewest TOE across different ratings. For each tank
        // count only the least sufficient infantry count can qualify.
        let foot = u32::from(infantry_rating);
        let tank = u32::from(tank_rating);
        for tanks in 0..=before.assault_tanks {
            let paid = u32::from(tanks) * tank;
            let infantry = raw_due.saturating_sub(paid).div_ceil(foot);
            if infantry >= u32::from(f.toe) || tanks == armor.surviving {
                continue;
            }
            if tanks > 0 && paid - tank + infantry * foot >= raw_due {
                continue;
            }
            view.choices.push(Allocation {
                serial: s.serial,
                infantry: infantry as u8,
                tanks,
            });
        }
        if view.choices.is_empty() {
            return Err(Error::Elimination);
        }
        Ok(view)
    }

    fn apply(&mut self, lost: Allocation) {
        let c = self.before;
        let committed = u16::from(self.infantry) + u16::from(c.assault_tanks);
        let removed = u16::from(lost.infantry) + u16::from(lost.tanks);
        let dp = if 10 * removed >= 3 * committed { 3 } else { 0 };
        let mut infantry_cp = Ledger::from(c.infantry_cp);
        let mut tank_cp = Ledger::from(c.tank_cp);
        infantry_cp.record_assault_dp(dp);
        let tank_marker = if c.assault_tanks > 0 {
            tank_cp.record_assault_dp(dp);
            self.marker
        } else {
            Marker::None
        };
        self.result = Some(Outcome {
            lost,
            infantry: self.infantry - lost.infantry,
            assault_tanks: c.assault_tanks - lost.tanks,
            firing_survivors: c.firing_survivors,
            withheld: c.withheld,
            raw: c.raw
                - u32::from(lost.infantry) * u32::from(self.infantry_rating)
                - u32::from(lost.tanks) * u32::from(self.tank_rating),
            dp,
            infantry_cp,
            tank_cp,
            infantry_marker: self.marker,
            tank_marker,
            dump_remaining: c.dump_remaining,
        });
        self.choices.clear();
    }
}

pub struct Seat<'a> {
    own: &'a mut View,
}

impl Seat<'_> {
    pub fn view(&self) -> &View {
        self.own
    }

    pub fn allocate(&mut self, lost: Allocation) -> Result<(), Error> {
        if lost.serial != self.own.serial {
            return Err(Error::Stale);
        }
        if self.own.result.is_some() {
            return Err(Error::Closed);
        }
        if !self.own.choices.contains(&lost) {
            return Err(Error::InvalidAllocation);
        }
        self.own.apply(lost);
        Ok(())
    }
}

/// Private receipt. Paired arrays are always Axis then Commonwealth.
/// Each outcome records its own allocation, including automatic zeros.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Audit {
    pub assault: Assault,
    pub outcomes: [Outcome; 2],
}

pub struct Window {
    assault: Assault,
    owners: [View; 2],
}

impl Window {
    /// Rebuild the live inputs before admitting either decision. No extra
    /// rolls or CP/ammunition charges are made by the casualty step.
    pub fn new(setup: &Setup, source: &Assault) -> Result<Self, Error> {
        let assault = setup.replay(source).map_err(Error::Assault)?;
        if assault.defense.minimum_retreat.is_some() {
            return Err(Error::Retreat);
        }
        let owners = [
            View::new(&assault, Side::Axis, 0)?,
            View::new(&assault, Side::Commonwealth, 1)?,
        ];
        Ok(Self { assault, owners })
    }

    pub fn seat(&mut self, actor: &str) -> Result<Seat<'_>, Error> {
        let i = self
            .assault
            .setup
            .actors
            .iter()
            .position(|a| a == actor)
            .ok_or(Error::WrongSeat)?;
        Ok(Seat {
            own: &mut self.owners[i],
        })
    }

    pub fn audit(&self) -> Option<Audit> {
        let outcomes = [self.owners[0].result?, self.owners[1].result?];
        Some(Audit {
            assault: self.assault.clone(),
            outcomes,
        })
    }

    /// Start from the independently retained setup AND original assault.
    /// Replay both owner replies, refusing a different valid preceding fight.
    pub fn replay(mut self, record: &Audit) -> Result<Self, Error> {
        if self.assault != record.assault {
            return Err(Error::InvalidReplay);
        }
        for (own, outcome) in self.owners.iter_mut().zip(record.outcomes) {
            if own.raw_due > 0 {
                Seat { own }
                    .allocate(outcome.lost)
                    .map_err(|_| Error::InvalidReplay)?;
            }
        }
        if self.audit().as_ref() != Some(record) {
            return Err(Error::InvalidReplay);
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        allowance::Allowance,
        armor::{self, Order, Status, Tanks},
        assault::{Rolls, Support},
        assault_chart::Edition,
        calendar::CampaignDate,
    };

    // engine/fixtures/combined-assault.md. Keep both §14 owner replies live.
    fn setup() -> Setup {
        let tanks = |unit: &str, hex: &str, equipment: &str, anti_armor, protection| Tanks {
            unit: unit.into(),
            hex: hex.into(),
            equipment: equipment.into(),
            anti_armor,
            protection,
            toe: 4,
            status: Status::Ready,
            dump: 20,
        };
        let foot = |id: &str, hex: &str, cpa| Support {
            infantry_id: id.into(),
            hex: hex.into(),
            toe: 8,
            maximum: 8,
            offense: 3,
            defense: 3,
            basic_morale: 0,
            infantry_cp: Allowance::new(91, 8, 0).unwrap(),
            tank_cp: Allowance::new(91, cpa, 0).unwrap(),
        };
        Setup {
            serial: 7,
            phasing: Side::Axis,
            actors: ["x".into(), "y".into()],
            date: CampaignDate::from_turn(31).unwrap(),
            edition: Edition::September1979,
            tanks: [
                tanks("01", "B1219", "Pz III E", 4, 3),
                tanks("02", "B1220", "A10 Cruiser", 3, 2),
            ],
            support: [foot("03", "B1219", 25), foot("04", "B1220", 15)],
        }
    }

    fn fight(s: &Setup, surviving: [u8; 2], rolls: [[u8; 2]; 2]) -> Assault {
        let mut fire = s.exchange().unwrap();
        for actor in &s.actors {
            fire.seat(actor)
                .unwrap()
                .submit(Order {
                    serial: s.serial,
                    fire: 2,
                    assault: 2,
                })
                .unwrap();
        }
        let mut shots = [Some([6, 3]), Some([6, 1])];
        if s.phasing == Side::Commonwealth {
            shots.reverse();
        }
        fire.resolve(shots).unwrap();
        for (actor, kept) in s.actors.iter().zip(surviving) {
            fire.seat(actor)
                .unwrap()
                .allocate(armor::Allocation {
                    serial: s.serial,
                    fire: kept,
                    assault: 2 - kept,
                })
                .unwrap();
        }
        s.resolve(
            fire,
            rolls.map(|assault| Rolls {
                morale: [3, 3],
                assault,
            }),
        )
        .unwrap()
    }

    fn loss(infantry: u8, tanks: u8) -> Allocation {
        Allocation {
            serial: 7,
            infantry,
            tanks,
        }
    }

    #[test]
    fn all_nine_live_splits_conserve_roles_wrecks_and_paid_balances() {
        let s = setup();
        for x in 0..=2 {
            for y in 0..=2 {
                let a = fight(&s, [x, y], [[3, 4], [6, 6]]);
                let mut w = Window::new(&s, &a).unwrap();
                let due = [[3, 3, 3], [2, 3, 3], [2, 4, 4]][x as usize][y as usize];
                let mut seat = w.seat("x").unwrap();
                assert_eq!(seat.view().raw_due, due);
                let infantry = if due == 4 { 2 } else { 1 };
                seat.allocate(loss(infantry, 0)).unwrap();
                let record = w.audit().unwrap();
                for (i, kept) in [x, y].into_iter().enumerate() {
                    let r = record.outcomes[i];
                    assert_eq!(
                        (r.assault_tanks, r.firing_survivors, r.withheld),
                        (kept, 2 - kept, 0)
                    );
                    assert_eq!(r.infantry, if i == 0 { 8 - infantry } else { 8 });
                    assert_eq!((r.dp, r.infantry_marker), (0, Marker::Contact));
                    assert_eq!(
                        r.tank_marker,
                        if kept == 0 {
                            Marker::None
                        } else {
                            Marker::Contact
                        }
                    );
                    assert_eq!(
                        (r.infantry_cp.spent_half_cp(), r.tank_cp.spent_half_cp()),
                        [(10, 10), (6, 6)][i]
                    );
                    assert_eq!(r.dump_remaining, 6 - 2 * u32::from(kept));
                    assert_eq!(record.assault.armor.outcome.reports[i].destroyed, 2);
                    assert_eq!(r.surviving_tanks(), 2);
                }
                assert_eq!(
                    Window::new(&s, &a)
                        .unwrap()
                        .replay(&record)
                        .unwrap()
                        .audit(),
                    Some(record)
                );
            }
        }
    }

    #[test]
    fn independent_owner_alternatives_and_rejections_are_private_and_atomic() {
        let s = setup();
        // Column zero. CW 21 loses 15% of 30, rounded down to four.
        let a = fight(&s, [2, 2], [[3, 4], [2, 1]]);
        let mut w = Window::new(&s, &a).unwrap();
        let enemy = w.seat("y").unwrap().view().clone();
        assert_eq!(enemy.raw_due, 4);
        assert_eq!(enemy.choices, [loss(2, 0), loss(1, 1)]);
        assert_eq!(w.seat("unknown").err(), Some(Error::WrongSeat));
        let mut seat = w.seat("x").unwrap();
        let before = seat.view().clone();
        assert_eq!(before.choices, [loss(2, 0), loss(0, 1)]);
        assert_eq!(
            seat.allocate(Allocation {
                serial: 6,
                ..loss(0, 1)
            }),
            Err(Error::Stale)
        );
        for invalid in [loss(1, 0), loss(0, 2), loss(1, 1), loss(255, 255)] {
            assert_eq!(seat.allocate(invalid), Err(Error::InvalidAllocation));
            assert_eq!(seat.view(), &before);
        }
        seat.allocate(loss(0, 1)).unwrap();
        assert_eq!(seat.allocate(loss(2, 0)), Err(Error::Closed));
        assert!(w.audit().is_none());
        assert_eq!(w.seat("y").unwrap().view(), &enemy);
        w.seat("y").unwrap().allocate(loss(1, 1)).unwrap();
        let record = w.audit().unwrap();
        let [x, y] = record.outcomes;
        assert_eq!((x.infantry, x.surviving_tanks(), x.raw), (8, 1, 28));
        assert_eq!((y.infantry, y.surviving_tanks(), y.raw), (7, 1, 24));
        assert_eq!(
            record.assault.armor.outcome.reports.map(|r| r.destroyed),
            [2, 2]
        );
        let mut alternate = Window::new(&s, &a).unwrap();
        alternate.seat("y").unwrap().allocate(loss(2, 0)).unwrap();
        assert_eq!(alternate.seat("x").unwrap().view(), &before);
        alternate.seat("x").unwrap().allocate(loss(0, 1)).unwrap();
        assert_eq!(
            alternate.seat("x").unwrap().view(),
            w.seat("x").unwrap().view()
        );
        assert_ne!(alternate.audit().unwrap().outcomes[1], y);
    }

    #[test]
    fn engagement_follows_the_original_pair_even_with_no_defender_loss() {
        let s = setup();
        for (kept, expected) in [(2, Marker::Engaged), (0, Marker::Contact)] {
            let a = fight(&s, [kept, 2], [[4, 5], [6, 6]]);
            let mut w = Window::new(&s, &a).unwrap();
            let mut seat = w.seat("x").unwrap();
            assert_eq!(seat.view().raw_due, 2);
            if kept == 0 {
                assert_eq!(seat.allocate(loss(0, 1)), Err(Error::InvalidAllocation));
            }
            seat.allocate(loss(1, 0)).unwrap();
            assert_eq!(
                w.audit().unwrap().outcomes.map(|r| r.infantry_marker),
                [expected; 2]
            );
        }
    }

    #[test]
    fn chosen_toe_not_percent_drives_immediate_dp_on_each_participant() {
        let s = setup();
        // 20% of 32 costs seven. Three infantry or one of each.
        let a = fight(&s, [2, 2], [[1, 2], [6, 6]]);
        for (order, dp) in [(loss(3, 0), 3), (loss(1, 1), 0)] {
            let mut w = Window::new(&s, &a).unwrap();
            w.seat("x").unwrap().allocate(order).unwrap();
            let [x, y] = w.audit().unwrap().outcomes;
            assert_eq!(x.dp, dp);
            assert_eq!(
                (x.infantry_cp.cohesion(), x.tank_cp.cohesion()),
                (-i64::from(dp), -i64::from(dp))
            );
            assert_eq!(
                (x.infantry_cp.spent_half_cp(), x.tank_cp.spent_half_cp()),
                (10, 10)
            );
            assert_eq!(
                (y.dp, y.infantry_cp.cohesion(), y.tank_cp.cohesion()),
                (0, 0, 0)
            );
        }
        let mut s = s;
        s.support[0].toe = 6;
        let a = fight(&s, [0, 2], [[1, 1], [6, 6]]);
        let mut w = Window::new(&s, &a).unwrap();
        w.seat("x").unwrap().allocate(loss(2, 0)).unwrap();
        let x = w.audit().unwrap().outcomes[0];
        assert_eq!(
            (x.dp, x.infantry_cp.cohesion(), x.tank_cp.cohesion()),
            (3, -3, 0)
        );
    }

    #[test]
    fn reversed_phasing_uses_defensive_ratings_and_rounding_for_axis() {
        let mut s = setup();
        s.phasing = Side::Commonwealth;
        s.support[0].offense = 7;
        s.support[1].defense = 5;
        let a = fight(&s, [2, 2], [[2, 1], [3, 4]]);
        let mut w = Window::new(&s, &a).unwrap();
        assert_eq!(w.seat("x").unwrap().view().raw_due, 4);
        assert_eq!(w.seat("y").unwrap().view().raw_due, 3);
        w.seat("y").unwrap().allocate(loss(0, 1)).unwrap();
        w.seat("x").unwrap().allocate(loss(0, 1)).unwrap();
        let [x, y] = w.audit().unwrap().outcomes;
        assert_eq!((x.raw, y.raw), (28, 27));
        assert_eq!(
            (x.tank_cp.spent_half_cp(), y.tank_cp.spent_half_cp()),
            (6, 10)
        );
    }

    #[test]
    fn last_assault_tank_can_be_lost_when_a_firer_survives() {
        let mut s = setup();
        s.tanks[0].toe = 5; // Also withhold one Axis TOE.
        let a = fight(&s, [1, 2], [[4, 5], [6, 6]]);
        let mut w = Window::new(&s, &a).unwrap();
        w.seat("x").unwrap().allocate(loss(0, 1)).unwrap();
        let x = w.audit().unwrap().outcomes[0];
        assert_eq!((x.assault_tanks, x.firing_survivors, x.withheld), (0, 1, 1));
        assert_eq!((x.tank_marker, x.raw), (Marker::Engaged, 24));
        assert_eq!(x.dump_remaining, 4);
    }

    #[test]
    fn no_supported_choice_when_every_payment_eliminates_a_battalion() {
        let mut s = setup();
        for i in 0..2 {
            s.support[i].toe = 1;
            s.support[i].maximum = 1;
            s.tanks[i].toe = 1;
        }
        let mut fire = s.exchange().unwrap();
        for actor in &s.actors {
            fire.seat(actor)
                .unwrap()
                .submit(Order {
                    serial: 7,
                    fire: 0,
                    assault: 1,
                })
                .unwrap();
        }
        fire.resolve([None; 2]).unwrap();
        let a = s
            .resolve(
                fire,
                [[3, 4], [6, 6]].map(|assault| Rolls {
                    morale: [3, 3],
                    assault,
                }),
            )
            .unwrap();
        assert_eq!(Window::new(&s, &a).err(), Some(Error::Elimination));
    }

    #[test]
    fn stop_before_retreat_or_uncertain_defender_exposure() {
        let mut s = setup();
        let a = fight(&s, [2, 2], [[3, 4], [3, 2]]);
        assert_eq!(Window::new(&s, &a).err(), Some(Error::Retreat));
        for withheld in [0, 1] {
            s.tanks[1].toe = 4 + withheld;
            let a = fight(&s, [2, 1 + withheld], [[3, 4], [2, 1]]);
            assert_eq!(Window::new(&s, &a).err(), Some(Error::DefenderExposure));
        }
    }

    #[test]
    fn replay_binds_original_fight_and_rebuilds_both_owner_outcomes() {
        let s = setup();
        let a = fight(&s, [2, 2], [[3, 4], [6, 6]]);
        let new = || Window::new(&s, &a).unwrap();
        let mut w = new();
        w.seat("x").unwrap().allocate(loss(0, 1)).unwrap();
        let record = w.audit().unwrap();
        let mut other = s.clone();
        other.tanks[1].dump += 1;
        assert!(Window::new(&other, &a).is_err());
        let mut forged = a.clone();
        forged.contributions[0].assault_tanks = 255;
        assert!(Window::new(&s, &forged).is_err());
        let different = fight(&s, [2, 2], [[3, 5], [6, 6]]);
        assert_eq!(
            Window::new(&s, &different).unwrap().replay(&record).err(),
            Some(Error::InvalidReplay)
        );
        let reject = |edit: fn(&mut Audit)| {
            let mut bad = record.clone();
            edit(&mut bad);
            assert_eq!(new().replay(&bad).err(), Some(Error::InvalidReplay));
        };
        reject(|r| r.assault.armor.outcome.reports[1].destroyed = 3);
        reject(|r| r.assault.rolls[0].assault = [0, 7]);
        reject(|r| r.outcomes[0].lost = loss(2, 0));
        reject(|r| r.outcomes[0].lost = loss(255, 255));
        reject(|r| r.outcomes[1].lost.serial += 1);
        reject(|r| r.outcomes[1].dump_remaining += 1);
        reject(|r| r.outcomes[0].tank_marker = Marker::Engaged);
        reject(|r| r.outcomes[0].tank_cp.record_assault_dp(3));
        assert_eq!(new().replay(&record).unwrap().audit(), Some(record));
    }
}
