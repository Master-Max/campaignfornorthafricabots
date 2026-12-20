//! §64.3 GT1 opening, only the §60.41 Commonwealth grant at C3721.
//! The host keeps one ledger and its journal. Setup's §59.42 manifest is
//! immutable evidence, never another spendable balance. Finalizing here
//! exhausts this grant only, not the other 24 pools or deployment itself.
//!
//! §§8.95–96, 53.11 record Truck Points against historical units, not
//! convoy counters (§§59.43–44). No load, motorization, movement, §59.2
//! regrouping or later parent-control ruling follows. §59.45 and September
//! item 110 allow separate opening loads. They are not inferred here.

use super::{FirstLine, Placement, Setup};
use crate::trucks::Truck;
use crate::Side;
use std::collections::{BTreeMap, BTreeSet};

const HEX: &str = "C3721";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Points {
    pub light: u16,
    pub medium: u16,
    pub heavy: u16,
}

impl Points {
    pub fn count(self, size: Truck) -> u16 {
        match size {
            Truck::Light => self.light,
            Truck::Medium => self.medium,
            Truck::Heavy => self.heavy,
        }
    }

    fn take(&mut self, amount: Self) -> Result<(), Error> {
        if amount == Self::default()
            || amount.light > self.light
            || amount.medium > self.medium
            || amount.heavy > self.heavy
        {
            return Err(Error::InvalidAmount);
        }
        self.light -= amount.light;
        self.medium -= amount.medium;
        self.heavy -= amount.heavy;
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Share {
    pub front: String,
    pub points: Points,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    /// One positive increment per recipient in this order. A later
    /// revision may assign additional points from the remaining pool.
    Assign(Vec<Share>),
    Finalize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: usize,
    pub hex: String,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Includes unsupported grants, opposing, unknown and ineligible IDs.
    Unavailable,
    Stale,
    InvalidAmount,
    DuplicateRecipient,
    Incomplete,
    Finalized,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: usize,
    pub grant: FirstLine,
    pub remaining: Points,
    /// All eligible sole fronts, including recipients with zero points.
    pub assigned: BTreeMap<&'static str, Points>,
    pub finalized: bool,
}

pub struct FirstLineLedger {
    view: View,
    journal: Vec<(Side, Order)>,
}

pub struct Seat<'a> {
    ledger: &'a mut FirstLineLedger,
}

impl FirstLineLedger {
    pub fn opening(setup: &Setup) -> Result<Self, Error> {
        let owner = setup.seat(Side::Commonwealth);
        let grant = *owner
            .first_line()
            .find(|pool| pool.location == Placement::Hex(HEX))
            .ok_or(Error::Unavailable)?;
        let remaining = Points {
            light: grant.light,
            medium: grant.medium,
            heavy: grant.heavy,
        };
        // §3.1 addendum distinguishes OA assignment (3 RHA, 7Spt/7)
        // from current attachment. Fail closed if either printed unit
        // ceases to have a separate, deployed front in the grant hex.
        let mut assigned = BTreeMap::new();
        for name in ["1st Royal Northumberland Fusiliers", "3rd RHA"] {
            let front = owner
                .owned()
                .find(|r| {
                    r.name == name
                        && r.arrives == "D"
                        && r.placement == grant.location
                        && r.attached_to.is_none()
                })
                .and_then(|r| r.front())
                .ok_or(Error::Unavailable)?;
            assigned.insert(front, Points::default());
        }
        Ok(Self {
            view: View {
                revision: 0,
                grant,
                remaining,
                assigned,
                finalized: false,
            },
            journal: Vec::new(),
        })
    }

    /// The host authenticates before handing out this handle. §3.61–62
    /// addenda protect even the sizes, totals and progress of assignment.
    pub fn seat(&mut self, authenticated: Side) -> Result<Seat<'_>, Error> {
        if authenticated != self.view.grant.side {
            return Err(Error::Unavailable);
        }
        Ok(Seat { ledger: self })
    }

    /// Host handoff for §9.29 and later transport. Zero entries represent
    /// no trucks. Only a complete and explicitly closed record is released.
    pub fn completed(&self) -> Option<&View> {
        self.view.finalized.then_some(&self.view)
    }

    pub fn journal(&self) -> &[(Side, Order)] {
        &self.journal
    }

    /// Rebuild from the trusted original Setup and accepted commands.
    /// Replaying a prefix restores a draft, with no completed handoff.
    pub fn replay(setup: &Setup, journal: &[(Side, Order)]) -> Result<Self, Error> {
        let mut ledger = Self::opening(setup)?;
        for (side, order) in journal {
            ledger.seat(*side)?.submit(order.clone())?;
        }
        Ok(ledger)
    }
}

impl Seat<'_> {
    pub fn view(&self) -> &View {
        &self.ledger.view
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Error> {
        let view = self.view();
        if order.hex != HEX {
            return Err(Error::Unavailable);
        }
        if order.revision != view.revision {
            return Err(Error::Stale);
        }
        if view.finalized {
            return Err(Error::Finalized);
        }
        // Stage the whole split so a bad last recipient or size cannot
        // consume points, change the revision or leave a journal entry.
        let mut next = view.clone();
        match &order.action {
            Action::Assign(shares) => {
                if shares.is_empty() {
                    return Err(Error::InvalidAmount);
                }
                let mut seen = BTreeSet::new();
                for share in shares {
                    let target = next
                        .assigned
                        .get_mut(share.front.as_str())
                        .ok_or(Error::Unavailable)?;
                    if !seen.insert(&share.front) {
                        return Err(Error::DuplicateRecipient);
                    }
                    next.remaining.take(share.points)?;
                    // Each cumulative credit is bounded by the original
                    // grant of that size, itself a u16.
                    target.light += share.points.light;
                    target.medium += share.points.medium;
                    target.heavy += share.points.heavy;
                }
            }
            Action::Finalize => {
                if next.remaining != Points::default() {
                    return Err(Error::Incomplete);
                }
                next.finalized = true;
            }
        }
        next.revision += 1;
        self.ledger.journal.push((next.grant.side, order));
        self.ledger.view = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Side::{Axis, Commonwealth};

    // §60.41 p78, OA pp117/122, sheet 7 front candidates (p185).
    const RNF: &str = "s07-r06-c15";
    const RHA: &str = "s07-r04-c08";

    fn points(light: u16, medium: u16) -> Points {
        Points {
            light,
            medium,
            heavy: 0,
        }
    }

    fn share(front: &str, points: Points) -> Share {
        Share {
            front: front.into(),
            points,
        }
    }

    fn order(revision: usize, action: Action) -> Order {
        Order {
            revision,
            hex: HEX.into(),
            action,
        }
    }

    fn reject(ledger: &mut FirstLineLedger, order: Order, error: Error) {
        let before = ledger.view.clone();
        let history = ledger.journal().to_vec();
        assert_eq!(ledger.seat(Commonwealth).unwrap().submit(order), Err(error));
        assert_eq!(ledger.view, before);
        assert_eq!(ledger.journal(), history);
    }

    #[test]
    fn every_59_42_split_including_both_single_recipients() {
        let setup = Setup::opening().unwrap();
        for light in 0..=5 {
            for medium in 0..=5 {
                let mut ledger = FirstLineLedger::opening(&setup).unwrap();
                let mut owner = ledger.seat(Commonwealth).unwrap();
                assert_eq!(owner.view().remaining, points(5, 5));
                assert_eq!(
                    owner.view().assigned,
                    BTreeMap::from([(RNF, points(0, 0)), (RHA, points(0, 0))])
                );
                let rnf = points(light, medium);
                let rha = points(5 - light, 5 - medium);
                let shares = [share(RNF, rnf), share(RHA, rha)]
                    .into_iter()
                    .filter(|s| s.points != Points::default())
                    .collect();
                owner.submit(order(0, Action::Assign(shares))).unwrap();
                assert_eq!(owner.view().remaining, Points::default());
                assert!(ledger.completed().is_none());
                ledger
                    .seat(Commonwealth)
                    .unwrap()
                    .submit(order(1, Action::Finalize))
                    .unwrap();
                let record = ledger.completed().unwrap();
                assert_eq!(record.assigned[RNF], rnf);
                assert_eq!(record.assigned[RHA], rha);
                assert_eq!(
                    record.grant,
                    FirstLine {
                        side: Commonwealth,
                        location: Placement::Hex("C3721"),
                        light: 5,
                        medium: 5,
                        heavy: 0,
                    }
                );
                assert_eq!(record.revision, 2);
                let replay = FirstLineLedger::replay(&setup, ledger.journal()).unwrap();
                assert_eq!(replay.completed(), Some(record));
                assert_eq!(replay.journal(), ledger.journal());
            }
        }
    }

    #[test]
    fn incremental_debits_are_private_atomic_and_closed_once() {
        let setup = Setup::opening().unwrap();
        let mut ledger = FirstLineLedger::opening(&setup).unwrap();
        assert!(matches!(ledger.seat(Axis), Err(Error::Unavailable)));
        reject(&mut ledger, order(0, Action::Finalize), Error::Incomplete);
        let first = order(0, Action::Assign(vec![share(RHA, points(2, 5))]));
        ledger
            .seat(Commonwealth)
            .unwrap()
            .submit(first.clone())
            .unwrap();
        reject(&mut ledger, first, Error::Stale);
        reject(&mut ledger, order(1, Action::Finalize), Error::Incomplete);
        reject(
            &mut ledger,
            order(1, Action::Assign(vec![])),
            Error::InvalidAmount,
        );
        for bad in [
            points(0, 0),
            points(3, 0),
            points(1, 1),
            points(u16::MAX, 0),
            Points {
                light: 1,
                medium: 0,
                heavy: 1,
            },
        ] {
            reject(
                &mut ledger,
                order(
                    1,
                    Action::Assign(vec![share(RNF, points(1, 0)), share(RHA, bad)]),
                ),
                Error::InvalidAmount,
            );
        }
        reject(
            &mut ledger,
            order(1, Action::Assign(vec![share(RNF, points(1, 0)); 2])),
            Error::DuplicateRecipient,
        );
        let mut owner = ledger.seat(Commonwealth).unwrap();
        assert_eq!(owner.view().remaining, points(3, 0));
        owner
            .submit(order(
                1,
                Action::Assign(vec![share(RNF, points(1, 0)), share(RHA, points(2, 0))]),
            ))
            .unwrap();
        reject(
            &mut ledger,
            order(2, Action::Assign(vec![share(RNF, points(1, 0))])),
            Error::InvalidAmount,
        );
        ledger
            .seat(Commonwealth)
            .unwrap()
            .submit(order(2, Action::Finalize))
            .unwrap();
        assert!(matches!(ledger.seat(Axis), Err(Error::Unavailable)));
        reject(&mut ledger, order(3, Action::Finalize), Error::Finalized);
        reject(
            &mut ledger,
            order(3, Action::Assign(vec![share(RHA, points(1, 0))])),
            Error::Finalized,
        );
        let record = ledger.completed().unwrap();
        assert_eq!(record.assigned[RHA].count(Truck::Light), 4);
        assert_eq!(record.assigned[RHA].count(Truck::Medium), 5);
        assert_eq!(record.assigned[RHA].count(Truck::Heavy), 0);
        assert_eq!(record.assigned[RNF], points(1, 0));
        let fresh = Setup::opening().unwrap();
        let journal = ledger.journal();
        assert_eq!(journal.len(), 3);
        let draft = FirstLineLedger::replay(&fresh, &journal[..1]).unwrap();
        assert!(draft.completed().is_none());
        assert_eq!(draft.view.remaining, points(3, 0));
        let replay = FirstLineLedger::replay(&fresh, journal).unwrap();
        assert_eq!(replay.completed(), Some(record));
        let mut forged = journal.to_vec();
        forged[0].0 = Axis;
        assert!(matches!(
            FirstLineLedger::replay(&fresh, &forged),
            Err(Error::Unavailable)
        ));
        assert!(matches!(
            FirstLineLedger::replay(&fresh, &journal[1..]),
            Err(Error::Stale)
        ));
    }

    #[test]
    fn unsupported_grants_and_fronts_never_credit_a_partial_split() {
        let setup = Setup::opening().unwrap();
        let mut ledger = FirstLineLedger::opening(&setup).unwrap();
        for front in [
            "s03-r05-c07", // opposing
            "s07-r04-c03", // 1 RTR, C3520
            "s07-r04-c11", // attached to Matruh Garrison
            "s05-r07-c18", // deferred Polish Brigade
            "s07-r03-c06", // ambiguous 7th
            "1 RNF",
            "",
            "unknown",
        ] {
            reject(
                &mut ledger,
                order(
                    0,
                    Action::Assign(vec![share(RNF, points(1, 0)), share(front, points(1, 0))]),
                ),
                Error::Unavailable,
            );
        }
        for hex in ["C3520", "C4218", "E3613,E3714", "C3721 ", ""] {
            let mut request = order(0, Action::Assign(vec![share(RNF, points(5, 5))]));
            request.hex = hex.into();
            reject(&mut ledger, request, Error::Unavailable);
        }
    }

    #[test]
    fn replay_requires_the_original_pool_and_independent_deployed_fronts() {
        for change in 0..5 {
            let mut setup = Setup::opening().unwrap();
            let rha = setup
                .records
                .iter_mut()
                .find(|r| r.front() == Some(RHA))
                .unwrap();
            match change {
                0 => rha.attached_to = Some("1st Royal Northumberland Fusiliers"),
                1 => rha.arrives = "3/1",
                2 => rha.placement = Placement::Hex("C3520"),
                3 => rha.candidates.clear(),
                _ => setup.trucks.retain(|p| p.location != Placement::Hex(HEX)),
            }
            assert!(matches!(
                FirstLineLedger::replay(&setup, &[]),
                Err(Error::Unavailable)
            ));
        }
    }
}
