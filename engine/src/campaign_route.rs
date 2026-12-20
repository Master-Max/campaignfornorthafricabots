//! §48 V.H.1–2, one eligible Commonwealth A10 TOE point's first movement
//! of the stage. Use the reviewed Halfaya opening terrain only. The host
//! certifies unchanged terrain, normal weather, unit identity, OA eligibility,
//! unrestricted departure, no §21.41 origin exception, no other H.1 moves
//! or Reaction and both sides' remaining H.2 work clear. No historical
//! deployment follows from the equipment row (§4.47 p.138 row 2).
//!
//! Give the authenticated owner only Seat, View and submit results. Bind
//! the game and current stock/marker reservations on the host. The host
//! retains Record, including the §48 inputs, and carries the resulting
//! allowance, BP stage, distance and stocks forward. No repeated stops,
//! excess CPA, replenishment, pooled payments, capture or repairs here.

use crate::{
    allowance::{Action, Allowance},
    breakdown,
    equipment::{MovementRatings, Tank},
    fuel,
    full_clock::{FullClock, Input, Required, Stage, Work},
    geography::EntryCost,
    halfaya::{self, Check, Window},
    movement,
    protocol::{self, RepairEntry, MAX_ID_BYTES},
    weather::Weather,
    Side,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unit {
    pub id: String,
    pub owner: Side,
    pub model: Tank,
    pub hex: String,
    pub allowance: Allowance,
    pub onboard: u32,
    pub tank: protocol::Tank,
}

/// One host-authorized, stationary payment source. Its balance stays at
/// the origin, including when the unit spends directly from the source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stock {
    pub id: String,
    pub hex: String,
    pub supply: fuel::Supply,
    pub points: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Setup {
    pub unit: Unit,
    pub stock: Option<Stock>,
    pub weather: Weather,
    pub window: Window,
    pub final_mover: bool,
    pub no_reaction: bool,
    /// Host certification for each side, in seal order. Only this tank's
    /// automatic determination may remain outstanding.
    pub otherwise_clear: [Side; 2],
    pub marker_id: String,
    /// Available only for a required check. Unused below threshold.
    pub dice: Option<[u8; 2]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Source {
    Onboard,
    External(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    pub unit: String,
    /// Origin followed by every entered hex.
    pub path: Vec<String>,
    pub source: Source,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub revision: u64,
    pub unit: Unit,
    pub stock: Option<Stock>,
    pub repair: Option<RepairEntry>,
    pub closed: bool,
}

impl View {
    /// §21.44. The paper balance is retained even when no CP can be used.
    /// This does not entitle the unit to another movement.
    pub fn usable_half_cp(&self) -> u32 {
        if self.unit.tank.mobile == 0 {
            0
        } else {
            self.unit.allowance.remaining_half_cp()
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub cost: EntryCost,
    pub spent_fp: u32,
    pub after: View,
}

/// Host only. Exactly one accepted order, with an independent replay
/// opening required. Keep the original command log in trusted storage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub opening: FullClock,
    pub setup: Setup,
    pub actor: Side,
    pub order: Order,
    pub steps: [(u64, Input); 3],
    pub check: Option<Check>,
    pub stage: breakdown::Stage,
    pub receipt: Receipt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    WrongWindow,
    InvalidSetup,
    ReplayMismatch,
}

/// Generic denial at the seat boundary. Never disclose hidden traffic,
/// the presence of another unit, or an unavailable referee draw.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reject;

pub struct CampaignRoute {
    clock: FullClock,
    setup: Setup,
    // Bound to this opening. Seat issuance checks the complete clock,
    // and replay derives the ratings anew from the trusted inputs.
    ratings: MovementRatings,
    record: Option<Record>,
}

pub struct Seat<'a> {
    route: &'a mut CampaignRoute,
    clock: &'a mut FullClock,
    actor: Side,
}

fn valid_id(id: &str) -> bool {
    !id.trim().is_empty() && id.len() <= MAX_ID_BYTES
}

impl CampaignRoute {
    pub fn open(clock: &FullClock, setup: Setup) -> Result<Self, Error> {
        let v = clock.view();
        let u = &setup.unit;
        if !matches!(v.required, Required::Host(Work::Movement { .. }))
            || v.actor() != Some(u.owner)
        {
            return Err(Error::WrongWindow);
        }
        let ordinal = 3 * u32::from(v.date.turn() - 1)
            + match v.stage.ok_or(Error::WrongWindow)? {
                Stage::First => 1,
                Stage::Second => 2,
                Stage::Third => 3,
            };
        let ratings = u.model.movement(v.date).ok_or(Error::InvalidSetup)?;
        if !setup.final_mover
            || !setup.no_reaction
            || setup.otherwise_clear[0] == setup.otherwise_clear[1]
            || !setup.window.eligible
            || !setup.window.occupancy.contains(&u.hex)
            || !halfaya::supported(&u.hex)
            || setup.weather != Weather::Normal
            || u.owner != Side::Commonwealth
            || u.model != Tank::A10Cruiser
            || !valid_id(&u.id)
            || (u.tank.mobile, u.tank.broken, u.tank.cumulative_half_bp) != (1, 0, 0)
            || u.allowance.stage() != ordinal
            || u32::from(u.allowance.basic_cp()) != ratings.cpa
            || u.allowance.disorganized()
            || !valid_id(&setup.marker_id)
            || !setup.marker_id.bytes().all(|b| b.is_ascii_digit())
            || setup.stock.as_ref().is_some_and(|s| {
                !valid_id(&s.id)
                    || s.hex != u.hex
                    || !matches!(s.supply, fuel::Supply::Dump | fuel::Supply::FirstLineCargo)
            })
        {
            return Err(Error::InvalidSetup);
        }
        tank(u, ratings).map_err(|_| Error::InvalidSetup)?;
        Ok(Self {
            clock: *clock,
            setup,
            ratings,
            record: None,
        })
    }

    pub fn seat<'a>(&'a mut self, clock: &'a mut FullClock, actor: Side) -> Option<Seat<'a>> {
        if actor != self.setup.unit.owner || *clock != self.clock {
            return None;
        }
        Some(Seat {
            route: self,
            clock,
            actor,
        })
    }

    pub fn record(&self) -> Option<&Record> {
        self.record.as_ref()
    }

    /// Recompute the whole transaction against independent host inputs.
    /// Leave the live clock unchanged on any mismatch.
    pub fn replay(clock: &mut FullClock, setup: Setup, record: &Record) -> Result<Self, Error> {
        if *clock != record.opening || setup != record.setup {
            return Err(Error::ReplayMismatch);
        }
        let mut route = Self::open(clock, setup)?;
        let mut draft = *clock;
        route
            .seat(&mut draft, record.actor)
            .ok_or(Error::ReplayMismatch)?
            .submit(record.order.clone())
            .map_err(|_| Error::ReplayMismatch)?;
        if route.record() != Some(record) {
            return Err(Error::ReplayMismatch);
        }
        *clock = draft;
        Ok(route)
    }
}

fn tank(unit: &Unit, ratings: MovementRatings) -> Result<fuel::Tank, fuel::Error> {
    let capacity = fuel::capacity(ratings.cpa, ratings.fuel_rate, unit.tank.mobile)?;
    fuel::Tank::new(capacity, unit.onboard)
}

impl Seat<'_> {
    pub fn view(&self) -> View {
        let setup = &self.route.setup;
        match self.route.record() {
            Some(record) => record.receipt.after.clone(),
            None => View {
                revision: self.clock.view().revision,
                unit: setup.unit.clone(),
                stock: setup.stock.clone(),
                repair: None,
                closed: false,
            },
        }
    }

    pub fn submit(&mut self, order: Order) -> Result<Receipt, Reject> {
        let mut after = self.view();
        let u = &mut after.unit;
        if after.closed
            || order.revision != after.revision
            || order.unit != u.id
            || order.path.first() != Some(&u.hex)
            || order.path.len() > protocol::MAX_PATH_HEXES
        {
            return Err(Reject);
        }
        let setup = &self.route.setup;
        let path: Vec<_> = order.path.iter().map(String::as_str).collect();
        let cost = halfaya::price(&path, |cp| {
            if u32::from(cp) > u.allowance.remaining_half_cp() {
                return Err(halfaya::Error::OverBudget);
            }
            u.allowance = u
                .allowance
                .spend(Action::OwnVoluntaryMove, cp.into())
                .map_err(|_| halfaya::Error::OverBudget)?;
            Ok(())
        })
        .map_err(|_| Reject)?;

        // §§49.13–16, September 097–098. Provisional whole groups once
        // for the entire segment, excluding earlier nonmovement CP.
        let ratings = self.route.ratings;
        let spent_fp = movement::quote(&[cost.half_cp], ratings.fuel_rate, u.tank.mobile)
            .map_err(|_| Reject)?
            .fuel;
        let mut onboard = tank(u, ratings).map_err(|_| Reject)?;
        match &order.source {
            Source::Onboard => onboard
                .pay(&u.hex, spent_fp, fuel::Payment::Onboard)
                .map_err(|_| Reject)?,
            Source::External(id) => {
                let s = after.stock.as_mut().filter(|s| s.id == *id).ok_or(Reject)?;
                let mut stock = fuel::Stock {
                    hex: &s.hex,
                    supply: s.supply,
                    points: s.points,
                };
                onboard
                    .pay(&u.hex, spent_fp, fuel::Payment::External(&mut stock))
                    .map_err(|_| Reject)?;
                s.points = stock.points;
            }
        }
        u.onboard = onboard.points();
        for pair in path.windows(2) {
            setup.window.check(pair[0], pair[1]).map_err(|_| Reject)?;
        }
        u.hex = order.path.last().ok_or(Reject)?.clone();

        // Only the host-certified final order can enter joint H.2.
        let mut draft = *self.clock;
        let Required::Host(work @ Work::Movement { .. }) = draft.view().required else {
            return Err(Reject);
        };
        let movement = (after.revision, Input::Complete(work));
        draft.apply(movement.0, movement.1).map_err(|_| Reject)?;
        let stop = breakdown::Stage::new(ratings.bar, breakdown::Weather::Normal, u.tank.mobile)
            .and_then(|s| s.stop(cost.half_bp))
            .map_err(|_| Reject)?;
        let column = stop.roll_column();
        let dice = column.and(setup.dice);
        let (outcome, raw_percent) = stop.resolve_with_percent(dice).map_err(|_| Reject)?;
        let check = column.zip(dice).map(|(column, dice)| Check {
            column,
            dice,
            raw_percent,
        });
        u.tank = protocol::Tank {
            cumulative_half_bp: outcome.next.half_bp(),
            mobile: outcome.next.mobile(),
            broken: outcome.broken,
        };
        after.repair = (outcome.broken != 0).then(|| RepairEntry {
            marker_id: setup.marker_id.clone(),
            location: u.hex.clone(),
            vehicle_type: "Tank",
            state: "Broken down",
            broken_toe_points: outcome.broken,
        });
        let seals = setup
            .otherwise_clear
            .map(|side| (draft.view().revision, Input::Seal(side, Work::Breakdown)));
        for (revision, input) in seals {
            draft.apply(revision, input).map_err(|_| Reject)?;
        }
        after.revision = draft.view().revision;
        after.closed = true;
        let receipt = Receipt {
            cost,
            spent_fp,
            after,
        };
        self.route.record = Some(Record {
            opening: *self.clock,
            setup: setup.clone(),
            actor: self.actor,
            order,
            steps: [movement, seals[0], seals[1]],
            check,
            stage: outcome.next,
            receipt: receipt.clone(),
        });
        self.route.clock = draft;
        *self.clock = draft;
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::full_clock::{
        AfterPatrol, AxisRail, Decision, Horizon, Landing, OpeningMonth, Planning, Reaction,
        Rulings, Segment, TableDate,
    };
    use Side::{Axis, Commonwealth};

    // Synthetic unit. Actual paired entries in data/map/halfaya-readings/
    // assessment.json, §8.37 and September 021. Road, Track, Clear, Clear.
    const MIXED: [&str; 5] = ["C4120", "C4020", "C4019", "C3919", "C3918"];

    fn clock(first: Decision) -> FullClock {
        clock_at(first, 1)
    }

    fn clock_at(first: Decision, turn: u8) -> FullClock {
        let mut clock = FullClock::new(Rulings {
            landing: Landing::ScheduledStage,
            axis_planning: Planning::Arrival,
            production: Planning::Arrival,
            horizon: Horizon::OneMonth,
            table: TableDate::PlanningMonth,
            opening_production: OpeningMonth::Due,
            opening_pilots: OpeningMonth::Due,
            axis_rail: AxisRail::AxisTruckConvoy,
            reaction: Reaction::NonPhasing,
            after_patrol: AfterPatrol::ExchangeRoles,
        });
        // §64.4, GT1 Italian initiative. Script Axis wins thereafter
        // and certify unrelated work to reach later H.1 checkpoints.
        loop {
            let v = clock.view();
            let input = match v.required {
                Required::DetermineInitiative => Input::Initiative(Axis),
                Required::ChooseOrder(side) => Input::Decide(side, first),
                Required::ChooseCycle(side) => Input::Decide(side, Decision::Finish),
                Required::ArrangeOrganization => Input::Arrange(Segment::PRINTED),
                Required::Joint(work) => {
                    clock.apply(v.revision, Input::Seal(Axis, work)).unwrap();
                    Input::Seal(Commonwealth, work)
                }
                Required::Host(Work::Movement { .. }) if v.date.turn() == turn => return clock,
                Required::Host(work) => Input::Complete(work),
                _ => unreachable!(),
            };
            clock.apply(v.revision, input).unwrap();
        }
    }

    #[test]
    fn a10_order_replays_only_at_its_own_dated_opening() {
        // §4.47 row 2 has no GT31 transition. The German §4.49 BAR*
        // change must not alter this unit's fuel bill or check column.
        let openings = [
            clock_at(Decision::Second, 30),
            clock_at(Decision::Second, 31),
        ];
        for (i, opening) in openings.into_iter().enumerate() {
            let mut clock = opening;
            let mut start = setup();
            let ordinal = [88, 91][i]; // GT30/1, GT31/1
            start.unit.allowance = Allowance::new(ordinal, 15, 0).unwrap();
            let mut route = CampaignRoute::open(&clock, start.clone()).unwrap();
            assert!(route.seat(&mut clock, Axis).is_none());
            let intent = order(&clock);
            let mut seat = route.seat(&mut clock, Commonwealth).unwrap();
            assert_eq!(seat.view().unit.model, Tank::A10Cruiser);
            let receipt = seat.submit(intent).unwrap();
            assert_eq!(receipt.spent_fp, 4);
            assert_eq!(receipt.after.unit.onboard, 2);
            assert_eq!(receipt.after.unit.tank.broken, 1);
            assert_eq!(receipt.after.usable_half_cp(), 0);
            let record = route.record().unwrap();
            assert_eq!(record.check.unwrap().column, 3);
            assert_eq!(record.check.unwrap().raw_percent, 25);

            let mut replay = opening;
            CampaignRoute::replay(&mut replay, start.clone(), record).unwrap();
            assert_eq!(replay, clock);
            let mut other = openings[1 - i];
            assert_eq!(
                CampaignRoute::replay(&mut other, start.clone(), record).err(),
                Some(Error::ReplayMismatch)
            );
            assert_eq!(other, openings[1 - i]);
            for model in [
                Tank::ChurchillII,
                Tank::ValentineMkII,
                Tank::PzIIIE,
                Tank::M13_40,
                Tank::Cv33,
            ] {
                start.unit.model = model;
                let mut live = opening;
                assert_eq!(
                    CampaignRoute::open(&live, start.clone()).err(),
                    Some(Error::InvalidSetup)
                );
                assert_eq!(
                    CampaignRoute::replay(&mut live, start.clone(), record).err(),
                    Some(Error::ReplayMismatch)
                );
                assert_eq!(live, opening);
            }
        }
    }

    fn ids(path: &[&str]) -> Vec<String> {
        path.iter().map(|s| s.to_string()).collect()
    }

    fn setup() -> Setup {
        Setup {
            unit: Unit {
                id: "A10-01".into(),
                owner: Commonwealth,
                model: Tank::A10Cruiser,
                hex: MIXED[0].into(),
                allowance: Allowance::new(1, 15, 0).unwrap(),
                onboard: 6,
                tank: protocol::Tank {
                    cumulative_half_bp: 0,
                    mobile: 1,
                    broken: 0,
                },
            },
            stock: Some(Stock {
                id: "01".into(),
                hex: MIXED[0].into(),
                supply: fuel::Supply::Dump,
                points: 5,
            }),
            window: Window {
                eligible: true,
                occupancy: ids(&MIXED),
                traffic: ids(&MIXED[..3]),
            },
            weather: Weather::Normal,
            final_mover: true,
            no_reaction: true,
            otherwise_clear: [Axis, Commonwealth],
            marker_id: "007".into(),
            dice: Some([5, 6]),
        }
    }

    fn order(clock: &FullClock) -> Order {
        Order {
            revision: clock.view().revision,
            unit: "A10-01".into(),
            path: ids(&MIXED),
            source: Source::Onboard,
        }
    }

    #[test]
    fn mixed_route_breaks_at_h2_and_replays_to_position() {
        let mut clock = clock(Decision::Second);
        let opening = clock;
        let mut route = CampaignRoute::open(&clock, setup()).unwrap();
        assert!(route.seat(&mut clock, Axis).is_none());
        let intent = order(&clock);
        let mut seat = route.seat(&mut clock, Commonwealth).unwrap();
        let receipt = seat.submit(intent.clone()).unwrap();
        // 5½ CP => 2 whole groups at rate 2. 10½ BP rounds to 11 for
        // lookup only, 1R => 21–30. §21.38 row 25% begins at 56.
        assert_eq!(
            receipt.cost,
            EntryCost {
                half_cp: 11,
                half_bp: 21
            }
        );
        assert_eq!(receipt.spent_fp, 4);
        let after = &receipt.after;
        assert_eq!(after.unit.hex, "C3918");
        assert_eq!(after.unit.onboard, 2);
        assert_eq!(after.stock, setup().stock);
        assert_eq!(after.unit.allowance.remaining_half_cp(), 19);
        assert_eq!(after.usable_half_cp(), 0);
        assert!(after.unit.tank.barred_from_combat_by_breakdown());
        assert_eq!(after.unit.tank.cumulative_half_bp, 21);
        let marker = after.repair.as_ref().unwrap();
        assert_eq!(marker.location, "C3918");
        assert_eq!(marker.marker_id, "007");
        assert_eq!(marker.broken_toe_points, 1);
        assert!(after.closed);
        assert_eq!(seat.submit(intent), Err(Reject));
        assert_eq!(seat.view(), *after);
        assert_eq!(clock.view().required, Required::Joint(Work::Position));
        assert_eq!(clock.view().revision, opening.view().revision + 2);
        assert!(route.seat(&mut clock, Axis).is_none());
        let record = route.record().unwrap();
        assert_eq!(
            record.check,
            Some(Check {
                column: 3,
                dice: [5, 6],
                raw_percent: 25
            })
        );
        assert_eq!(record.stage.half_bp(), 21);
        let mut replay_clock = opening;
        for &(revision, input) in &record.steps {
            replay_clock.apply(revision, input).unwrap();
        }
        assert_eq!(replay_clock, clock);
        replay_clock = opening;
        let replay = CampaignRoute::replay(&mut replay_clock, setup(), record).unwrap();
        assert_eq!(replay.record(), Some(record));
        assert_eq!(replay_clock, clock);
        for change in 0..5 {
            let mut altered = record.clone();
            match change {
                0 => altered.receipt.after.unit.onboard += 1,
                1 => altered.check.as_mut().unwrap().dice = [6, 6],
                2 => altered.setup.dice = None,
                3 => altered.actor = Axis,
                _ => altered.steps.swap(1, 2),
            }
            let mut live = opening;
            assert!(CampaignRoute::replay(&mut live, setup(), &altered).is_err());
            assert_eq!(live, opening);
        }
    }

    #[test]
    fn direct_external_payment_singleton_exception_and_no_roll() {
        for supply in [fuel::Supply::Dump, fuel::Supply::FirstLineCargo] {
            for (count, fp, raw) in [(3, 2, None), (5, 4, Some(10))] {
                let mut clock = clock(Decision::Second);
                let mut s = setup();
                s.dice = raw.map(|_| [5, 5]);
                s.stock.as_mut().unwrap().supply = supply;
                s.unit.onboard = 1;
                let mut route = CampaignRoute::open(&clock, s).unwrap();
                let mut intent = order(&clock);
                intent.path.truncate(count);
                intent.source = Source::External("01".into());
                let mut seat = route.seat(&mut clock, Commonwealth).unwrap();
                let receipt = seat.submit(intent).unwrap();
                assert_eq!(receipt.spent_fp, fp);
                let after = receipt.after;
                let stock = after.stock.as_ref().unwrap();
                assert_eq!(stock.hex, MIXED[0]);
                assert_eq!(stock.points, 5 - fp);
                assert_eq!(after.unit.onboard, 1);
                assert_eq!(after.unit.tank.mobile, 1);
                assert_eq!(after.repair, None);
                assert_eq!(after.usable_half_cp(), if count == 3 { 27 } else { 19 });
                assert_eq!(
                    route.record().unwrap().check.map(|check| check.raw_percent),
                    raw
                );
            }
        }
    }

    #[test]
    fn exact_five_cp_after_nonmovement_spending() {
        let mut clock = clock(Decision::Second);
        let mut s = setup();
        s.unit.hex = "C4020".into();
        s.stock = None;
        s.unit.onboard = 2;
        s.unit.allowance = s.unit.allowance.spend_barrage(false).unwrap();
        let mut intent = order(&clock);
        intent.path.remove(0);
        let mut route = CampaignRoute::open(&clock, s).unwrap();
        let receipt = route
            .seat(&mut clock, Commonwealth)
            .unwrap()
            .submit(intent)
            .unwrap();
        assert_eq!(
            receipt.cost,
            EntryCost {
                half_cp: 10,
                half_bp: 20
            }
        );
        assert_eq!(receipt.spent_fp, 2);
        assert_eq!(receipt.after.unit.onboard, 0);
        assert_eq!(receipt.after.unit.allowance.spent_half_cp(), 16);
        assert_eq!(route.record().unwrap().check.unwrap().column, 2);
    }

    #[test]
    fn rejected_paths_debits_and_draws_leave_every_ledger_and_clock_untouched() {
        for case in 0..14 {
            let mut clock = clock(Decision::Second);
            let opening = clock;
            let mut s = setup();
            let mut intent = order(&clock);
            match case {
                0 => intent.revision -= 1,
                1 => intent.unit = "A10-02".into(),
                2 => intent.path[0] = "C4020".into(),
                3 => intent.path = ids(&["C4120", "C4020", "C3920"]),
                4 => intent.path = ids(&["C4120", "C3919"]),
                5 => s.window.occupancy.retain(|id| id != "C3918"),
                6 => s.window.traffic.retain(|id| id != "C4019"),
                7 => s.unit.onboard = 3, // no fallback to stock
                8 => intent.source = Source::External("1".into()),
                9 => {
                    intent.source = Source::External("01".into());
                    s.stock.as_mut().unwrap().points = 3;
                }
                10 => s.dice = None,
                11 => s.dice = Some([0, 1]),
                12 => {
                    s.unit.allowance = s
                        .unit
                        .allowance
                        .spend_barrage(true)
                        .unwrap()
                        .spend(Action::Assault, 10)
                        .unwrap();
                }
                _ => intent.path = vec!["C4120".into(); protocol::MAX_PATH_HEXES + 1],
            }
            let mut route = CampaignRoute::open(&clock, s).unwrap();
            let mut seat = route.seat(&mut clock, Commonwealth).unwrap();
            let before = seat.view();
            assert_eq!(seat.submit(intent), Err(Reject), "case {case}");
            assert_eq!(seat.view(), before);
            assert_eq!(clock, opening);
            assert!(route.record().is_none());
        }
    }

    #[test]
    fn require_live_owner_window_and_positive_certificates() {
        let mut live = clock(Decision::Second);
        let axis = clock(Decision::First);
        assert!(CampaignRoute::open(&axis, setup()).is_err());
        for case in 0..15 {
            let mut s = setup();
            match case {
                0 => s.window.eligible = false,
                1 => s.no_reaction = false,
                2 => s.final_mover = false,
                3 => s.otherwise_clear = [Axis, Axis],
                4 => s.unit.model = Tank::ChurchillII,
                5 => s.unit.allowance = Allowance::new(2, 15, 0).unwrap(),
                6 => s.unit.allowance = Allowance::new(1, 20, 0).unwrap(),
                7 => s.unit.allowance = Allowance::new(1, 15, -26).unwrap(),
                8 => s.unit.tank.mobile = 2,
                9 => s.unit.onboard = 7,
                10 => s.weather = Weather::Hot,
                11 => s.stock.as_mut().unwrap().hex = MIXED[1].into(),
                12 => s.stock.as_mut().unwrap().supply = fuel::Supply::SecondOrThirdLineCargo,
                13 => s.stock.as_mut().unwrap().supply = fuel::Supply::OwnTruckCargo,
                _ => s.unit.tank.cumulative_half_bp = 1,
            }
            assert!(CampaignRoute::open(&live, s).is_err(), "case {case}");
        }
        let mut route = CampaignRoute::open(&live, setup()).unwrap();
        let Required::Host(work) = live.view().required else {
            unreachable!()
        };
        live.apply(live.view().revision, Input::Complete(work))
            .unwrap();
        assert!(route.seat(&mut live, Commonwealth).is_none());
        assert!(CampaignRoute::open(&live, setup()).is_err());
    }
}
