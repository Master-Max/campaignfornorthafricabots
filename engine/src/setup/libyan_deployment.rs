//! §64.3 imports §60.31 at C3920. The host opens one ledger before play
//! and requires its sealed result before starting §48. A standalone replay
//! establishes the setup choice only, not its timing against a separate clock.
//! No other deployments in this hex, optional Autoblinda, loads (§59.45,
//! September 110), later §19.43 detachments or movement permission here.

use super::{FirstLine, Placement, Record, Setup};
use crate::{
    geography::{Fill, Geography},
    stacking::{self, AirSite, Level, Occupant, Position, Route, Terrain, Timing, Unit, Usage},
    Side,
};

const HEX: &str = "C3920";
const DIVISION: &str = "s02-r03-c05";
const THIRD: &str = "s02-r03-c06";
const FOURTH: &str = "s02-r03-c07";
const VI: &str = "s02-r03-c09";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Choice {
    Intact,
    SeparateViOnFoot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: usize,
    pub choice: Choice,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    UnsupportedSetup,
    Unavailable,
    Stale,
    Finalized,
    ReplayLength,
}

/// §§3.61–62 addenda. Only physical fronts on the map are inspectable.
/// No strength, contents, truck counts, stacking calculation or order history.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapStack {
    pub hex: &'static str,
    pub fronts: Vec<&'static str>,
}

/// Private Axis view. The printed Setup stays the replay source. These
/// records carry the current attachment as well as permanent OA membership.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub roster: Vec<Record>,
    pub stacking: Usage,
    /// One supported allocation under §§59.2, 59.42. The whole grant goes
    /// directly to the combat division represented by its HQ (§§3.31,
    /// 8.95–96, 53.11). Other splits are possible under the rules.
    pub truck_recipient: &'static str,
    pub first_line: FirstLine,
    pub revision: usize,
}

impl View {
    pub fn choices(&self) -> &'static [Choice] {
        if self.revision == 0 {
            &[Choice::Intact, Choice::SeparateViOnFoot]
        } else {
            &[]
        }
    }
}

/// Only the host can obtain this handoff, after an accepted Axis order.
/// A later Position or Retreat step must account for intervening changes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Finalized<'a>(&'a View);

impl<'a> Finalized<'a> {
    pub fn axis(&self) -> &'a View {
        self.0
    }

    /// A separate, unmotorized x battalion (p. 169). No first-line points,
    /// weapon additions or passengers accompany it in this setup.
    pub fn separate_foot(&self) -> Option<&'a Record> {
        self.0
            .roster
            .iter()
            .find(|r| r.front() == Some(VI) && r.attached_to.is_none())
    }

    pub fn map_stack(&self) -> MapStack {
        MapStack {
            hex: HEX,
            fronts: self
                .0
                .roster
                .iter()
                .filter(|r| r.attached_to.is_none())
                .filter_map(Record::front)
                .collect(),
        }
    }
}

pub struct Ledger {
    view: View,
    accepted: Option<(Side, Order)>,
}

pub struct Seat<'a>(&'a mut Ledger);

fn member<'a>(roster: &'a [Record], front: &str) -> Result<&'a Record, Error> {
    roster
        .iter()
        .find(|r| r.front() == Some(front))
        .ok_or(Error::UnsupportedSetup)
}

// OA pp. 148–149, sheet 2 paired fronts (IX(L) catalog only), pp. 169–170.
// Require the checked opening organization before offering either choice.
// Setup already validates unique fronts, names and same-hex acyclic links.
fn validate(roster: &[Record]) -> Result<(), Error> {
    let division = member(roster, DIVISION)?.name;
    let third = member(roster, THIRD)?.name;
    let fourth = member(roster, FOURTH)?.name;
    if roster.len() != 11 {
        return Err(Error::UnsupportedSetup);
    }
    for r in roster {
        let (code, strength, parent) = match r.front().ok_or(Error::UnsupportedSetup)? {
            DIVISION => ("b", 1, None),
            THIRD | FOURTH => ("h", 1, Some(division)),
            "s02-r03-c08" | VI | "s02-r03-c10" => ("x", 5, Some(third)),
            "s02-r04-c01" | "s02-r04-c02" | "s02-r04-c03" => ("x", 5, Some(fourth)),
            "s02-r04-c04" => ("jj", 12, Some(division)),
            "s02-r06-c10" => ("k", 9, Some(division)),
            _ => return Err(Error::UnsupportedSetup),
        };
        // §3.1 addendum, §§19.11–14, 19.5 p.101 and September 045–046.
        // The one extra tank attachment does not occupy an assignment slot.
        let assigned = if code == "k" {
            Some("Trvli/LTC")
        } else {
            parent
        };
        if r.arrives != "D"
            || r.faction != "Italian"
            || r.formation != assigned
            || r.attached_to != parent
            || r.code != Some(code)
            || r.deployed_toe != Some(strength)
            || (code == "x" && r.toe != Some("N"))
            || (code == "k" && r.toe != Some("9 x CV33"))
        {
            return Err(Error::UnsupportedSetup);
        }
    }
    Ok(())
}

// §§9.21–29, 19.32 p.174. The six x battalions are full (5/5). Count
// actual attachments up through the two regiments. Neither artillery III
// (printed 1) nor IX(L) is a brigade equivalent. Fail closed on a shell.
fn stack(roster: &[Record]) -> Result<Usage, Error> {
    let mut shells = 0;
    for front in [THIRD, FOURTH] {
        let parent = member(roster, front)?.name;
        let attached = roster
            .iter()
            .filter(|r| r.attached_to == Some(parent))
            .count();
        if stacking::is_shell(Level::Brigade, 3, attached as u32, 0)
            .map_err(|_| Error::UnsupportedSetup)?
        {
            shells += 1;
        }
    }
    if stacking::is_shell(Level::Division, 2, 2, shells).map_err(|_| Error::UnsupportedSetup)? {
        return Err(Error::UnsupportedSetup);
    }
    let mut occupants = Vec::new();
    for r in roster.iter().filter(|r| r.attached_to.is_none()) {
        let unit = match r.front() {
            Some(DIVISION) => Unit::Division,
            Some(VI) => Unit::Battalion,
            _ => return Err(Error::UnsupportedSetup),
        };
        // No §9.33 road/track claim or determination of subsequent traffic.
        occupants.push(Occupant {
            unit,
            position: Position::OffRoute,
        });
    }
    stacking::check(
        Terrain::Clear,
        AirSite::None,
        Timing::AllStopped,
        Route::NoClaim,
        &occupants,
    )
    .map_err(|_| Error::UnsupportedSetup)
}

impl Ledger {
    pub fn opening(setup: &Setup) -> Result<Self, Error> {
        let owner = setup.seat(Side::Axis);
        let here = Placement::Hex(HEX);
        let roster: Vec<_> = owner
            .owned()
            .filter(|r| r.placement == here)
            .cloned()
            .collect();
        validate(&roster)?;
        let first_line = *owner
            .first_line()
            .find(|p| p.location == here)
            .ok_or(Error::UnsupportedSetup)?;
        if (first_line.light, first_line.medium, first_line.heavy) != (15, 15, 0)
            || !matches!(Geography::atlas().hex(HEX), Ok(h) if h.fill == Fill::CheckedClear)
        {
            return Err(Error::UnsupportedSetup);
        }
        Ok(Self {
            view: View {
                stacking: stack(&roster)?,
                roster,
                truck_recipient: DIVISION,
                first_line,
                revision: 0,
            },
            accepted: None,
        })
    }

    /// Host binds the owner independently of the order.
    pub fn seat(&mut self, authenticated: Side) -> Result<Seat<'_>, Error> {
        if authenticated != Side::Axis {
            return Err(Error::Unavailable);
        }
        Ok(Seat(self))
    }

    pub fn completed(&self) -> Option<Finalized<'_>> {
        self.accepted.map(|_| Finalized(&self.view))
    }

    pub fn journal(&self) -> &[(Side, Order)] {
        self.accepted.as_slice()
    }

    /// Recompute from the original manifest, accepted orders and independently
    /// retained revision. A prefix at revision zero is still a draft.
    pub fn replay(
        setup: &Setup,
        journal: &[(Side, Order)],
        revision: usize,
    ) -> Result<Self, Error> {
        if journal.len() != revision {
            return Err(Error::ReplayLength);
        }
        let mut ledger = Self::opening(setup)?;
        for &(side, order) in journal {
            ledger.seat(side)?.submit(order)?;
        }
        Ok(ledger)
    }
}

impl Seat<'_> {
    pub fn view(&self) -> &View {
        &self.0.view
    }

    /// The single §59.2 setup order accepts the §4.25 default or separates
    /// only VI/3L in place. No assignment slot opens (§§19.28, 19.45).
    pub fn submit(&mut self, order: Order) -> Result<(), Error> {
        if order.revision != self.0.view.revision {
            return Err(Error::Stale);
        }
        if self.0.accepted.is_some() {
            return Err(Error::Finalized);
        }
        let mut next = self.0.view.clone();
        if order.choice == Choice::SeparateViOnFoot {
            let vi = next
                .roster
                .iter_mut()
                .find(|r| r.front() == Some(VI))
                .ok_or(Error::UnsupportedSetup)?;
            vi.attached_to = None;
            next.stacking = stack(&next.roster)?;
        }
        next.revision += 1;
        self.0.accepted = Some((Side::Axis, order));
        self.0.view = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Choice::{Intact, SeparateViOnFoot};
    use Side::{Axis, Commonwealth};

    fn order(choice: Choice) -> Order {
        Order {
            revision: 0,
            choice,
        }
    }

    #[test]
    fn both_choices_conserve_the_actual_roster_and_publish_only_deployed_fronts() {
        // §60.31 and Pescatori pp.148–149. At the §9.26 boundary the
        // two remaining battalions still qualify 3 Libyan (p.174).
        for (choice, expected, points, third_attached) in [
            (Intact, vec!["s02-r03-c05"], 5, 3),
            (SeparateViOnFoot, vec!["s02-r03-c05", "s02-r03-c09"], 6, 2),
        ] {
            let setup = Setup::opening().unwrap();
            let mut ledger = Ledger::opening(&setup).unwrap();
            assert_eq!(ledger.completed(), None);
            let mut axis = ledger.seat(Axis).unwrap();
            assert_eq!(axis.view().choices(), &[Intact, SeparateViOnFoot]);
            assert_eq!(axis.view().stacking.points, 5);
            axis.submit(order(choice)).unwrap();
            assert!(axis.view().choices().is_empty());
            let result = ledger.completed().unwrap();
            assert_eq!(
                result.map_stack(),
                MapStack {
                    hex: "C3920",
                    fronts: expected
                }
            );
            let view = result.axis();
            assert_eq!(view.revision, 1);
            assert_eq!(
                view.stacking,
                Usage {
                    points,
                    ..Usage::default()
                }
            );
            assert_eq!(view.truck_recipient, "s02-r03-c05");
            assert_eq!(
                view.first_line,
                FirstLine {
                    side: Axis,
                    location: Placement::Hex("C3920"),
                    light: 15,
                    medium: 15,
                    heavy: 0
                }
            );
            let owner = setup.seat(Axis);
            let mut original: Vec<_> = owner
                .owned()
                .filter(|r| r.placement == Placement::Hex("C3920"))
                .cloned()
                .collect();
            assert_eq!(original.len(), 11);
            let vi = original
                .iter_mut()
                .find(|r| r.front() == Some("s02-r03-c09"))
                .unwrap();
            assert_eq!(vi.formation, Some("3rd Libyan Regt HQ"));
            assert_eq!(vi.attached_to, vi.formation);
            if choice == SeparateViOnFoot {
                vi.attached_to = None;
                assert_eq!(result.separate_foot(), Some(&*vi));
            } else {
                assert_eq!(result.separate_foot(), None);
            }
            assert_eq!(view.roster, original);
            let count = |parent, assigned| {
                view.roster
                    .iter()
                    .filter(|r| {
                        (if assigned { r.formation } else { r.attached_to }) == Some(parent)
                    })
                    .count()
            };
            assert_eq!(count("3rd Libyan Regt HQ", true), 3);
            assert_eq!(count("3rd Libyan Regt HQ", false), third_attached);
            assert_eq!(count("4th Libyan Regt HQ", false), 3);
            let tank = member(&view.roster, "s02-r06-c10").unwrap();
            assert_eq!(
                (tank.formation, tank.attached_to, tank.deployed_toe),
                (Some("Trvli/LTC"), Some("2nd Libyan Infantry HQᴱ"), Some(9))
            );
            let infantry: u16 = view
                .roster
                .iter()
                .filter(|r| r.code == Some("x"))
                .map(|r| r.deployed_toe.unwrap())
                .sum();
            assert_eq!(infantry, 30);
            let fresh = Setup::opening().unwrap();
            let replay = Ledger::replay(&fresh, ledger.journal(), view.revision).unwrap();
            assert_eq!(replay.completed(), Some(result));
            assert_eq!(replay.journal(), &[(Axis, order(choice))]);
        }
    }

    #[test]
    fn wrong_side_stale_and_post_setup_orders_leave_everything_unchanged() {
        let setup = Setup::opening().unwrap();
        for choice in [Intact, SeparateViOnFoot] {
            let mut ledger = Ledger::opening(&setup).unwrap();
            for revision in [0, 1] {
                let before = ledger.seat(Axis).unwrap().view().clone();
                let journal = ledger.journal().to_vec();
                assert!(matches!(ledger.seat(Commonwealth), Err(Error::Unavailable)));
                for attempt in [Intact, SeparateViOnFoot] {
                    let mut seat = ledger.seat(Axis).unwrap();
                    assert_eq!(
                        seat.submit(Order {
                            revision: 1 - revision,
                            choice: attempt
                        }),
                        Err(Error::Stale)
                    );
                    if revision == 1 {
                        assert_eq!(
                            seat.submit(Order {
                                revision,
                                choice: attempt
                            }),
                            Err(Error::Finalized)
                        );
                    }
                }
                assert_eq!(ledger.seat(Axis).unwrap().view(), &before);
                assert_eq!(ledger.journal(), journal);
                assert_eq!(ledger.completed().is_some(), revision == 1);
                if revision == 0 {
                    ledger.seat(Axis).unwrap().submit(order(choice)).unwrap();
                }
            }
        }
    }

    #[test]
    fn replay_rechecks_owner_revision_and_seal() {
        let setup = Setup::opening().unwrap();
        assert!(Ledger::replay(&setup, &[], 0)
            .unwrap()
            .completed()
            .is_none());
        let split = order(SeparateViOnFoot);
        let late = Order {
            revision: 1,
            choice: Intact,
        };
        for (entries, revision, error) in [
            (vec![], 1, Error::ReplayLength),
            (vec![(Commonwealth, split)], 1, Error::Unavailable),
            (vec![(Axis, late)], 1, Error::Stale),
            (vec![(Axis, split), (Axis, late)], 2, Error::Finalized),
        ] {
            assert_eq!(
                Ledger::replay(&setup, &entries, revision).err(),
                Some(error)
            );
        }
    }

    #[test]
    fn changes_to_the_qualified_setup_cannot_silently_reuse_the_result() {
        for change in 0..5 {
            let mut setup = Setup::opening().unwrap();
            let vi = setup
                .records
                .iter_mut()
                .find(|r| r.front() == Some(VI))
                .unwrap();
            match change {
                0 => vi.formation = None,
                1 => vi.attached_to = None,
                2 => vi.deployed_toe = Some(2),
                3 => setup.records.retain(|r| r.front() != Some("s02-r06-c10")),
                _ => {
                    setup
                        .trucks
                        .iter_mut()
                        .find(|p| p.location == Placement::Hex(HEX))
                        .unwrap()
                        .light -= 1
                }
            }
            assert_eq!(Ledger::opening(&setup).err(), Some(Error::UnsupportedSetup));
        }
    }
}
