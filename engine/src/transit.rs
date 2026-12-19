//! Trusted host, one non-HQ tank TOE on Board::route_patch, one Operations Stage.
//! Normal weather, basic CPA or less, no replenishment. The public entry
//! point charges onboard fuel. LandCycle alone stages the §32 Supply Unit debit.
//! The host supplies §8.11 timing and §8.23 eligibility (September 020),
//! accounting for proximity or reserve, and excludes departures needing
//! contact costs. No clock, combat, repair placement, or external ledgers.
//! Give the owner only view/submit results. Windows, dice and history are private.

use crate::breakdown::{self, Stage, Weather};
use crate::movement;
use crate::protocol::{Move, Reject, StopReceipt, StopView, Tank, View, MAX_PATH_HEXES};
use crate::referee::{Record, Scenario, SetupError, TankProfile};
use crate::route::Board;

/// Both detailed modes use the provisional §49.13 whole groups. The
/// separate Land mode records no onboard expenditure under §32.11.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FuelPolicy {
    RequireAgreement,
    ProvisionalPerSegment,
    /// Requires the Land cycle to validate the owner, source and stage.
    LandSupply,
}

#[derive(Clone)]
pub struct Setup {
    pub owner: String,
    pub origin: String,
    pub profile: TankProfile,
    pub remaining_half_cp: u32,
    pub onboard_fuel: u32,
    pub fuel_policy: FuelPolicy,
    /// Ordered independent pairs, indexed by actual checks, not windows.
    pub dice: Vec<[u8; 2]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Window {
    /// Strictly increasing positive host sequence within this stage.
    pub ordinal: u64,
    pub eligible: bool,
    /// Prevalidated §8.13 prohibited entries and §8.14 mandatory stops.
    pub blocked: Vec<String>,
    pub must_stop: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    Opened(Window),
    Closed(u64),
    Moved {
        movement: Record,
        profile: TankProfile,
        fuel_policy: FuelPolicy,
        tank: Tank,
        column: Option<u8>,
        dice: Option<[u8; 2]>,
        raw_percent: u8,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Movement(Reject),
    InvalidWindow,
    Ineligible,
    Blocked,
    UnresolvedFuelSegments,
    Breakdown(breakdown::Error),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReplayError {
    Setup(SetupError),
    HistoryLength,
    WindowMismatch,
    Rejected(Error),
    OutcomeMismatch,
}

pub struct Transit {
    scenario: Scenario,
    policy: FuelPolicy,
    dice: Vec<[u8; 2]>,
    draws: usize,
    stage: Stage,
    current: View,
    last_window: u64,
    history: Vec<Event>,
}

impl Transit {
    pub fn new(setup: Setup) -> Result<Self, SetupError> {
        let scenario = Scenario::with_profile(
            Board::route_patch(),
            &setup.owner,
            &setup.origin,
            setup.remaining_half_cp,
            setup.onboard_fuel,
            setup.profile,
        )?;
        let mut current = scenario.initial.clone();
        current.segment_closed = true;
        Ok(Self {
            scenario,
            policy: setup.fuel_policy,
            dice: setup.dice,
            draws: 0,
            stage: Stage::new(setup.profile.bar(), Weather::Normal, 1)
                .expect("one mobile tank TOE"),
            current,
            last_window: 0,
            history: Vec::new(),
        })
    }

    pub fn view(&self, seat: &str) -> Result<StopView, Reject> {
        self.scenario.authorize(seat)?;
        Ok(StopView {
            movement: self.current.clone(),
            tank: tank(self.stage),
        })
    }

    pub fn history(&self) -> &[Event] {
        &self.history
    }

    /// Every opening, unused closure or move advances revision. A delayed
    /// order cannot accidentally act in a later window at the same hex.
    pub fn open(&mut self, window: Window) -> Result<(), Error> {
        if !self.current.segment_closed || window.ordinal <= self.last_window {
            return Err(Error::InvalidWindow);
        }
        if !window.eligible || self.stage.mobile() == 0 {
            return Err(Error::Ineligible);
        }
        let patch = Board::route_patch();
        if window
            .blocked
            .iter()
            .chain(&window.must_stop)
            .any(|id| !patch.contains(id))
        {
            return Err(Error::InvalidWindow);
        }
        self.last_window = window.ordinal;
        self.current.segment_closed = false;
        self.current.revision += 1;
        self.history.push(Event::Opened(window));
        Ok(())
    }

    /// Expire an unused authorization without a movement or breakdown check.
    pub fn close(&mut self, ordinal: u64) -> Result<(), Error> {
        if self.current.segment_closed || ordinal != self.last_window {
            return Err(Error::InvalidWindow);
        }
        self.current.segment_closed = true;
        self.current.revision += 1;
        self.history.push(Event::Closed(ordinal));
        Ok(())
    }

    pub fn submit(&mut self, seat: &str, order: Move<'_>) -> Result<StopReceipt, Error> {
        if self.policy == FuelPolicy::LandSupply {
            return Err(Error::Ineligible);
        }
        self.adjudicate(seat, order)
    }

    /// Internal only. The caller stages the first-move debit and commits
    /// that Supply Unit with the returned stop. Replay through LandCycle.
    pub(crate) fn submit_land(
        &mut self,
        seat: &str,
        order: Move<'_>,
    ) -> Result<StopReceipt, Error> {
        if self.policy != FuelPolicy::LandSupply || self.current.onboard_fuel != 0 {
            return Err(Error::Ineligible);
        }
        self.adjudicate(seat, order)
    }

    fn adjudicate(&mut self, seat: &str, order: Move<'_>) -> Result<StopReceipt, Error> {
        // Reuse first-stop authorization, path validation, Board::crossing,
        // movement::quote and debit checks. Its fixed revision is local to
        // a single order, so assign the series revision before committing.
        // For an unsettled bill, quote against the original stock first.
        // A segment that exceeds even that cannot fit either total. Check
        // actual remaining stock after comparing the two interpretations.
        let mut before = self.current.clone();
        if self.policy == FuelPolicy::RequireAgreement {
            before.onboard_fuel = self.scenario.initial.onboard_fuel;
        }
        let (mut movement, half_bp) = if self.policy == FuelPolicy::LandSupply {
            self.scenario.prepare_priced(&before, seat, order, None)
        } else {
            self.scenario.prepare(&before, seat, order)
        }
        .map_err(Error::Movement)?;

        // §§49.15–16: without replenishment the alternative is one quote
        // since the start. Compare *total* debits, including earlier stops.
        let receipt = &mut movement.receipt;
        if self.policy == FuelPolicy::RequireAgreement {
            let initial = &self.scenario.initial;
            let spent = initial.remaining_half_cp - receipt.after.remaining_half_cp;
            let accumulated = movement::quote(&[spent as u16], self.scenario.profile.rate(), 1)
                .map_err(|_| Error::Movement(Reject::InvalidCost))?;
            // Rounding up once is a lower bound on rounding each segment.
            // If even this bill fails, neither reading allows the move.
            receipt.after.onboard_fuel = initial
                .onboard_fuel
                .checked_sub(accumulated.fuel)
                .ok_or(Error::Movement(Reject::InsufficientFuel))?;
            let paid = initial.onboard_fuel - self.current.onboard_fuel;
            if accumulated.fuel != paid + receipt.spent_fuel {
                return Err(Error::UnresolvedFuelSegments);
            }
        }

        // Resolve public fuel errors before consulting private route restrictions.
        let Some(Event::Opened(window)) = self.history.last() else {
            return Err(Error::Movement(Reject::SegmentClosed));
        };
        for (i, id) in movement.path.iter().enumerate().skip(1) {
            if window.blocked.contains(id)
                || (i + 1 < movement.path.len() && window.must_stop.contains(id))
            {
                return Err(Error::Blocked);
            }
        }

        // §§21.24–27: add this path once, check at cessation only. Stage
        // retains the last checked band even across a no-roll stop.
        let stop = self.stage.stop(half_bp).map_err(Error::Breakdown)?;
        let column = stop.roll_column();
        let dice = column.and_then(|_| self.dice.get(self.draws).copied());
        let (outcome, raw_percent) = stop.resolve_with_percent(dice).map_err(Error::Breakdown)?;
        receipt.after.revision = self.current.revision + 1;
        let result = StopReceipt {
            movement: receipt.clone(),
            tank: tank(outcome.next),
        };
        self.current = receipt.after.clone();
        self.stage = outcome.next;
        self.draws += usize::from(dice.is_some());
        self.history.push(Event::Moved {
            movement,
            profile: self.scenario.profile,
            fuel_policy: self.policy,
            tank: result.tank,
            column,
            dice,
            raw_percent,
        });
        Ok(result)
    }

    /// Re-adjudicate against independently retained setup, accepted openings
    /// (including any still open) and terminal revision. As in the first-stop
    /// fixture, authenticating a different valid command log is external.
    pub fn replay(
        setup: Setup,
        windows: &[Window],
        history: &[Event],
        terminal_revision: u64,
    ) -> Result<Self, ReplayError> {
        if history.len() as u64 != terminal_revision {
            return Err(ReplayError::HistoryLength);
        }
        let mut replay = Self::new(setup).map_err(ReplayError::Setup)?;
        let mut trusted = windows.iter();
        for event in history {
            match event {
                Event::Opened(window) => {
                    let next = trusted
                        .next()
                        .filter(|w| *w == window)
                        .ok_or(ReplayError::WindowMismatch)?;
                    replay.open(next.clone()).map_err(ReplayError::Rejected)?;
                }
                Event::Closed(id) => replay.close(*id).map_err(ReplayError::Rejected)?,
                Event::Moved { movement, .. } => {
                    if movement.path.len() > MAX_PATH_HEXES {
                        return Err(ReplayError::Rejected(Error::Movement(Reject::InvalidPath)));
                    }
                    let path: Vec<_> = movement.path.iter().map(String::as_str).collect();
                    replay
                        .submit(
                            &movement.seat,
                            Move {
                                expected_revision: movement.expected_revision,
                                path: &path,
                            },
                        )
                        .map_err(ReplayError::Rejected)?;
                }
            }
            if replay.history.last() != Some(event) {
                return Err(ReplayError::OutcomeMismatch);
            }
        }
        if trusted.next().is_some() {
            return Err(ReplayError::WindowMismatch);
        }
        Ok(replay)
    }
}

fn tank(stage: Stage) -> Tank {
    Tank {
        cumulative_half_bp: stage.half_bp(),
        mobile: stage.mobile(),
        broken: 1 - stage.mobile(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Setup {
        Setup {
            owner: "01".into(),
            origin: "B1219".into(),
            profile: TankProfile::ValentineMkII,
            remaining_half_cp: 30,
            onboard_fuel: 9,
            fuel_policy: FuelPolicy::ProvisionalPerSegment,
            dice: vec![[4, 3], [6, 3]],
        }
    }

    fn window(ordinal: u64) -> Window {
        Window {
            ordinal,
            eligible: true,
            blocked: vec![],
            must_stop: vec![],
        }
    }

    fn order<'a>(revision: u64, path: &'a [&'a str]) -> Move<'a> {
        Move {
            expected_revision: revision,
            path,
        }
    }

    const A: &[&str] = &["B1219", "B1220"];
    const B: &[&str] = &["B1220", "B1221"];
    const C: &[&str] = &["B1221", "B1222"];

    #[test]
    fn three_stops_spend_two_pairs_then_immobilize() {
        // p. 102: 43 at 4 BP is singleton 10%, 8 BP skips, 12 BP
        // checks in column 2 and 63 now breaks 25% rounded up.
        let mut host = Transit::new(setup()).unwrap();
        for (i, path) in [A, B, C].into_iter().enumerate() {
            host.open(window(i as u64 + 1)).unwrap();
            let receipt = host.submit("01", order(i as u64 * 2 + 1, path)).unwrap();
            let view = host.view("01").unwrap();
            assert_eq!(receipt.movement.after, view.movement);
            assert_eq!(receipt.tank, view.tank);
            assert!(view.movement.segment_closed);
            assert_eq!(view.movement.hex, path[1]);
            assert_eq!(view.movement.remaining_half_cp, [26, 22, 18][i]);
            assert_eq!(view.movement.onboard_fuel, [6, 3, 0][i]);
            assert_eq!(view.tank.cumulative_half_bp, [8, 16, 24][i]);
            assert_eq!(view.tank.mobile, [1, 1, 0][i]);
            assert_eq!(view.usable_half_cp(), [26, 22, 0][i]);
            assert_eq!(host.draws, [1, 1, 2][i]);
            let Event::Moved {
                column,
                dice,
                raw_percent,
                ..
            } = host.history().last().unwrap()
            else {
                panic!()
            };
            assert_eq!(*column, [Some(1), None, Some(2)][i]);
            assert_eq!(*dice, [Some([4, 3]), None, Some([6, 3])][i]);
            assert_eq!(*raw_percent, [10, 0, 25][i]);
        }
        assert_eq!(host.open(window(4)), Err(Error::Ineligible));
        let replay = Transit::replay(
            setup(),
            &[window(1), window(2), window(3)],
            host.history(),
            6,
        )
        .unwrap();
        assert_eq!(replay.view("01"), host.view("01"));
        assert_eq!(replay.draws, 2);
    }

    #[test]
    fn unused_closure_and_rejections_do_not_spend_a_window_or_roll() {
        let mut host = Transit::new(setup()).unwrap();
        assert_eq!(host.view("1"), Err(Reject::WrongSeat));
        assert_eq!(
            host.submit("01", order(0, A)),
            Err(Error::Movement(Reject::SegmentClosed))
        );
        assert_eq!(
            host.open(Window {
                eligible: false,
                ..window(1)
            }),
            Err(Error::Ineligible)
        );
        assert_eq!(
            host.open(Window {
                blocked: vec!["B1218".into()],
                ..window(1)
            }),
            Err(Error::InvalidWindow)
        );
        host.open(window(1)).unwrap();
        assert_eq!(host.open(window(2)), Err(Error::InvalidWindow));
        assert_eq!(host.close(2), Err(Error::InvalidWindow));
        host.close(1).unwrap();
        assert_eq!(host.close(1), Err(Error::InvalidWindow));
        assert_eq!(host.open(window(1)), Err(Error::InvalidWindow));
        let second = Window {
            blocked: vec!["B1221".into()],
            must_stop: vec!["B1220".into()],
            ..window(2)
        };
        host.open(second.clone()).unwrap();
        let before = host.view("01").unwrap();
        let history = host.history().to_vec();
        for (seat, intent, error) in [
            ("1", order(3, A), Error::Movement(Reject::WrongSeat)),
            ("01", order(1, A), Error::Movement(Reject::StaleRevision)),
            ("01", order(3, B), Error::Movement(Reject::WrongOrigin)),
            (
                "01",
                order(3, &["B1219", "B1221"]),
                Error::Movement(Reject::UnsupportedEdge),
            ),
            ("01", order(3, &["B1219", "B1220", "B1219"]), Error::Blocked),
            (
                "01",
                order(3, &["B1219", "B1319", "B1320", "B1321", "B1221"]),
                Error::Blocked,
            ),
        ] {
            assert_eq!(host.submit(seat, intent), Err(error));
            assert_eq!(host.view("01").unwrap(), before);
            assert_eq!(host.history(), history);
            assert_eq!(host.draws, 0);
        }
        host.submit("01", order(3, A)).unwrap();
        assert_eq!(
            host.submit("01", order(3, A)),
            Err(Error::Movement(Reject::StaleRevision))
        );
        assert_eq!(
            host.submit("01", order(4, B)),
            Err(Error::Movement(Reject::SegmentClosed))
        );
        assert_eq!(host.open(window(2)), Err(Error::InvalidWindow));
        host.open(window(3)).unwrap();
        let mut restored =
            Transit::replay(setup(), &[window(1), second, window(3)], host.history(), 5).unwrap();
        assert_eq!(
            restored.submit("01", order(5, B)),
            host.submit("01", order(5, B))
        );
        assert_eq!(restored.draws, 1);
    }

    #[test]
    fn unresolved_segments_reject_only_when_totals_diverge() {
        let mut host = Transit::new(Setup {
            fuel_policy: FuelPolicy::RequireAgreement,
            ..setup()
        })
        .unwrap();
        host.open(window(1)).unwrap();
        host.submit("01", order(1, A)).unwrap();
        host.open(window(2)).unwrap();
        let before = host.view("01").unwrap();
        // 2+2 CP costs two groups per segment versus one accumulated.
        assert_eq!(
            host.submit("01", order(3, B)),
            Err(Error::UnresolvedFuelSegments)
        );
        assert_eq!(host.view("01").unwrap(), before);
        assert_eq!(host.draws, 1);
        assert_eq!(host.history().len(), 3);
        // 2+4 CP costs two groups either way. Re-entry counts (§21.21).
        let next = host
            .submit("01", order(3, &["B1220", "B1221", "B1220"]))
            .unwrap();
        assert_eq!(next.movement.after.onboard_fuel, 3);
        assert_eq!(next.tank.cumulative_half_bp, 24);
        assert_eq!(next.tank.broken, 1);
    }

    #[test]
    fn agreement_check_distinguishes_disputed_from_unaffordable() {
        let mut host = Transit::new(Setup {
            fuel_policy: FuelPolicy::RequireAgreement,
            onboard_fuel: 3,
            ..setup()
        })
        .unwrap();
        host.open(window(1)).unwrap();
        host.submit("01", order(1, A)).unwrap();
        host.open(window(2)).unwrap();
        let before = host.view("01").unwrap();
        assert_eq!(before.movement.onboard_fuel, 0);
        assert_eq!(
            host.submit("01", order(3, B)),
            Err(Error::UnresolvedFuelSegments)
        );
        assert_eq!(
            host.submit("01", order(3, &["B1220", "B1221", "B1222"])),
            Err(Error::Movement(Reject::InsufficientFuel))
        );
        assert_eq!(host.view("01").unwrap(), before);
        assert_eq!(host.draws, 1);
    }

    #[test]
    fn strict_fuel_errors_do_not_disclose_private_route_restrictions() {
        let path = Board::example_path();
        let blocked = Window {
            blocked: vec!["B1225".into()],
            ..window(2)
        };
        let must_stop = Window {
            must_stop: vec!["B1224".into()],
            ..window(2)
        };
        for (profile, rate) in [
            (TankProfile::ValentineMkII, 3),
            (TankProfile::A10Cruiser, 2),
        ] {
            // All first stops cost two groups. Six entries cost three total,
            // but splitting 3+3 costs four when rounded per segment.
            let insufficient = Error::Movement(Reject::InsufficientFuel);
            for (split, groups, error) in [
                (5, 2, Some(insufficient)),
                (3, 2, Some(insufficient)),
                (3, 3, Some(Error::UnresolvedFuelSegments)),
                (4, 3, None), // 4+2 is affordable under both readings.
            ] {
                let mut windows = vec![window(2), blocked.clone()];
                if split < 5 {
                    // B1224 must be an intermediate entry to force a stop.
                    windows.push(must_stop.clone());
                }
                let mut public_view = None;
                for second in windows {
                    let mut host = Transit::new(Setup {
                        profile,
                        fuel_policy: FuelPolicy::RequireAgreement,
                        onboard_fuel: groups * rate,
                        dice: vec![[1, 1], [1, 1]],
                        ..setup()
                    })
                    .unwrap();
                    host.open(window(1)).unwrap();
                    host.submit("01", order(1, &path[..=split])).unwrap();
                    let restricted = second != window(2);
                    host.open(second).unwrap();
                    let before = host.view("01").unwrap();
                    assert_eq!(before.movement.revision, 3);
                    assert_eq!(before.movement.onboard_fuel, (groups - 2) * rate);
                    assert_eq!(&before, public_view.get_or_insert(before.clone()));
                    // Each private history retains its own opening unchanged.
                    let history = host.history().to_vec();
                    let stage = host.stage;
                    let result = host.submit("01", order(3, &path[split..]));
                    if let Some(expected) = error.or(restricted.then_some(Error::Blocked)) {
                        assert_eq!(result, Err(expected), "{profile:?}, split at {split}");
                        assert_eq!(host.view("01").unwrap(), before);
                        assert_eq!(host.history(), history);
                        assert_eq!(host.stage, stage);
                        assert_eq!(host.draws, 1);
                    } else {
                        assert_eq!(result.unwrap().movement.after.hex, "B1225");
                        assert_eq!(host.draws, 2);
                    }
                }
            }
        }
    }

    #[test]
    fn later_failures_leave_first_debits_and_dice_intact() {
        for (cp, fuel, dice, error) in [
            (10, 9, vec![[1, 1]], Error::Movement(Reject::OverBudget)),
            (
                30,
                3,
                vec![[1, 1]],
                Error::Movement(Reject::InsufficientFuel),
            ),
            (
                30,
                9,
                vec![[1, 1]],
                Error::Breakdown(breakdown::Error::MissingDice),
            ),
            (
                30,
                9,
                vec![[1, 1], [0, 1]],
                Error::Breakdown(breakdown::Error::InvalidDie),
            ),
        ] {
            let mut host = Transit::new(Setup {
                remaining_half_cp: cp,
                onboard_fuel: fuel,
                dice,
                ..setup()
            })
            .unwrap();
            host.open(window(1)).unwrap();
            host.submit("01", order(1, A)).unwrap();
            host.open(window(2)).unwrap();
            let before = host.view("01").unwrap();
            let stage = host.stage;
            assert_eq!(
                host.submit("01", order(3, &["B1220", "B1221", "B1222"])),
                Err(error)
            );
            assert_eq!(host.view("01").unwrap(), before);
            assert_eq!(host.stage, stage);
            assert_eq!(host.draws, 1);
            assert_eq!(host.history().len(), 3);
        }
    }

    #[test]
    fn replay_checks_host_inputs_and_raw_draw_even_with_identical_loss() {
        let original = Setup {
            profile: TankProfile::A10Cruiser,
            onboard_fuel: 6,
            dice: vec![[3, 6]],
            ..setup()
        };
        let mut host = Transit::new(original.clone()).unwrap();
        host.open(window(1)).unwrap();
        let result = host
            .submit("01", order(1, &["B1219", "B1319", "B1320"]))
            .unwrap();
        assert_eq!(result.movement.spent_fuel, 2);
        assert_eq!(result.tank.mobile, 1);
        assert!(matches!(
            host.history().last(),
            Some(Event::Moved {
                column: Some(2),
                raw_percent: 10,
                ..
            })
        ));
        let replay = |s, w: &[Window], h: &[Event]| Transit::replay(s, w, h, 2).err();
        let h = host.history();
        assert_eq!(
            replay(original.clone(), &[window(1)], &h[..1]),
            Some(ReplayError::HistoryLength)
        );
        assert_eq!(
            replay(original.clone(), &[window(2)], h),
            Some(ReplayError::WindowMismatch)
        );
        assert_eq!(
            replay(
                Setup {
                    dice: vec![[3, 5]],
                    ..original.clone()
                },
                &[window(1)],
                h
            ),
            Some(ReplayError::OutcomeMismatch)
        );
        let mut forged = h.to_vec();
        if let Event::Moved { movement, .. } = &mut forged[1] {
            movement.receipt.after.onboard_fuel += 1;
        }
        assert_eq!(
            replay(original, &[window(1)], &forged),
            Some(ReplayError::OutcomeMismatch)
        );
    }
}
