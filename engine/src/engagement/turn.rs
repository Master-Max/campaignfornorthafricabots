//! Finish §5.2 IV–V from the live practice encounter. Axis retains §7.12
//! initiative. The first stage's ordinary weather and absence of additional
//! assets continue. Each portion has one G cycle, no optional combat or
//! patrol, and a choice to hold or take one Clear step as a stack.
//! Exclude renewed adjacency, capture, splitting and repeat movement.
//!
//! The trusted host binds a Seat to one authenticated side and turn.
//! Only hand that Seat to a policy. Both input logs are host-private.

pub mod rollover;

use super::{
    index, Board, Decision, Engagement, Event, Force, LandClock, Reject, Required,
    Side::{self, Axis, Commonwealth},
    Source, Spend, Stage, StageActivity, Work, STORES,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    First,
    Second,
    Hold,
    Move(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: u64,
    pub side: Side,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Step {
    pub to: &'static str,
    /// Per battalion. Only the gun needs fuel.
    pub half_cp: u16,
    pub fuel: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Prompt {
    Order,
    /// Hold is always available here.
    Movement(Vec<Step>),
    Wait,
    Done,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitView {
    pub id: String,
    pub toe: u8,
    pub basic_cp: u16,
    pub spent_half_cp: u32,
    pub cohesion: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub side: Side,
    pub revision: u64,
    pub stage: Option<Stage>,
    pub phasing: Option<Side>,
    pub prompt: Prompt,
    pub hex: &'static str,
    pub foot: UnitView,
    pub gun: UnitView,
    pub supply: Option<Source>,
    pub enemy_hex: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Turn {
    game: Engagement,
    orders: Vec<Order>,
}

pub struct Seat<'a> {
    turn: &'a mut Turn,
    side: Side,
}

impl Seat<'_> {
    pub fn view(&self) -> View {
        let g = &self.turn.game;
        let i = index(self.side);
        let own = &g.forces[i];
        let prompt = match g.clock.required() {
            Required::ChooseOrder(owner) if owner == self.side => Prompt::Order,
            Required::Host(Work::Movement) if g.clock.phasing() == Some(self.side) => {
                Prompt::Movement(
                    corridor()
                        .iter()
                        .filter_map(|&to| self.turn.step(i, to).ok().map(|(step, _)| step))
                        .collect(),
                )
            }
            Required::TurnEnd => Prompt::Done,
            _ => Prompt::Wait,
        };
        let unit = |b: &super::Battalion| {
            let a = b.allowance;
            // §6.24.1 is also due at the end of V. Project only closing
            // cohesion from the frozen ledger. Retain V's actual CP spend
            // and never install another allowance or open another stage.
            let cohesion = if g.clock.required() == Required::TurnEnd {
                a.next_stage(4, StageActivity::Ordinary)
                    .expect("final ledger belongs to Operations Stage three")
                    .cohesion()
            } else {
                a.cohesion()
            };
            UnitView {
                id: b.id.clone(),
                toe: b.toe,
                basic_cp: a.basic_cp(),
                spent_half_cp: a.spent_half_cp(),
                cohesion,
            }
        };
        View {
            side: self.side,
            revision: g.clock.revision(),
            stage: g.clock.stage(),
            phasing: g.clock.phasing(),
            prompt,
            hex: own.hex,
            foot: unit(&own.foot),
            gun: unit(&own.gun),
            supply: own.supply.clone(),
            enemy_hex: g.forces[1 - i].hex,
        }
    }

    pub fn submit(&mut self, revision: u64, action: Action) -> Result<(), Reject> {
        self.turn.apply(Order {
            revision,
            side: self.side,
            action,
        })
    }
}

// Reviewed straight line B1219–B1223 (fixtures/route.md).
fn corridor() -> &'static [&'static str] {
    &Board::example_path()[..5]
}

impl Turn {
    pub fn from_stage(game: Engagement) -> Result<Self, Reject> {
        if game.clock.stage() != Some(Stage::Second)
            || game.clock.required() != Required::ChooseOrder(Axis)
        {
            return Err(Reject::OutsideWindow);
        }
        Ok(Self {
            game,
            orders: vec![],
        })
    }

    pub fn seat(&mut self, side: Side) -> Seat<'_> {
        Seat { turn: self, side }
    }

    pub fn clock(&self) -> LandClock {
        self.game.clock
    }

    pub fn events(&self) -> &[Event] {
        self.game.events()
    }

    pub fn orders(&self) -> &[Order] {
        &self.orders
    }

    /// The first log includes both private plots and authoritative rolls.
    /// Reject a partial stage, a truncated continuation or any trailing input.
    pub fn replay_complete(events: &[Event], orders: &[Order]) -> Result<Self, Reject> {
        let mut turn = Self::from_stage(Engagement::replay(events)?)?;
        for &order in orders {
            turn.apply(order)?;
        }
        if turn.clock().required() != Required::TurnEnd {
            return Err(Reject::OutsideWindow);
        }
        Ok(turn)
    }

    fn apply(&mut self, order: Order) -> Result<(), Reject> {
        if order.revision != self.clock().revision() {
            return Err(Reject::Stale);
        }
        let mut next = self.clone();
        match (self.clock().required(), order.action) {
            (Required::ChooseOrder(owner), Action::First | Action::Second)
                if owner == order.side =>
            {
                let choice = if order.action == Action::First {
                    Decision::First
                } else {
                    Decision::Second
                };
                next.game
                    .clock
                    .decide(order.revision, owner, choice)
                    .map_err(|_| Reject::OutsideWindow)?;
                use Work::*;
                next.game.complete(&[
                    Weather,
                    Organization,
                    ConvoyArrival,
                    FleetAssignment,
                    FleetRepair,
                    ReserveDesignation,
                ])?;
            }
            (Required::Host(Work::Movement), Action::Hold | Action::Move(_))
                if self.clock().phasing() == Some(order.side) =>
            {
                if let Action::Move(to) = order.action {
                    let i = index(order.side);
                    next.game.forces[i] = self.step(i, to)?.1;
                }
                next.finish_portion(order.side)?;
            }
            _ => return Err(Reject::OutsideWindow),
        }
        next.orders.push(order);
        *self = next;
        Ok(())
    }

    // Use the same tentative settlement for the authorized menu and execution.
    fn step(&self, i: usize, to: &'static str) -> Result<(Step, Force), Reject> {
        let mut own = self.game.forces[i].clone();
        let enemy = self.game.forces[1 - i].hex;
        let board = Board::example();
        // §§8.13–15, 10.16. Bound by public positions alone, without
        // probing the other side's concealed ZOC eligibility or stocks.
        let safe = |hex: &str| hex != enemy && board.edge_cost(enemy, hex).is_none();
        if !corridor().contains(&to) || !safe(own.hex) || !safe(to) || to == STORES[1 - i] {
            return Err(Reject::Unsupported);
        }
        // §8.37 Clear r01: foot and Mot each pay 2 CP. Two stacking
        // points plus a possible friendly §32.14 store fit the limit of 6.
        let half_cp = board.edge_cost(own.hex, to).ok_or(Reject::Unsupported)?;
        for b in [&mut own.foot, &mut own.gun] {
            if b.toe == 0 || b.pinned || b.allowance.spent_half_cp() != 0 {
                return Err(Reject::Unsupported);
            }
            b.allowance = b
                .allowance
                .spend(Spend::OwnVoluntaryMove, half_cp.into())
                .map_err(|_| Reject::Unsupported)?;
        }
        // §§32.15–16. Trace from the current origin down the line as a
        // medium truck. Half CPA expressed in half CP equals basic CPA.
        let store = &mut own.supply.as_mut().ok_or(Reject::Unsupported)?.unit;
        if store.hex != STORES[i] || own.gun.allowance.excess_half_cp() != 0 {
            return Err(Reject::Unsupported);
        }
        let offset = |hex: &str| {
            corridor()
                .iter()
                .position(|&h| h == hex)
                .ok_or(Reject::Unsupported)
        };
        let mut at = offset(own.hex)?;
        let end = offset(&store.hex)?;
        let mut range = own.gun.allowance.basic_cp();
        while at != end {
            let next = if at < end { at + 1 } else { at - 1 };
            let hex = corridor()[next];
            if !safe(hex) {
                return Err(Reject::Unsupported);
            }
            let cost = board
                .edge_cost(corridor()[at], hex)
                .ok_or(Reject::Unsupported)?;
            range = range.checked_sub(cost).ok_or(Reject::Unsupported)?;
            at = next;
        }
        // §§32.23–24: first and only land move this stage, one gun Bn-Eq.
        let step = Step {
            to,
            half_cp,
            fuel: 1,
        };
        store.fuel = store
            .fuel
            .checked_sub(step.fuel)
            .ok_or(Reject::Unsupported)?;
        if store.fuel == 0 && store.ammo == 0 {
            own.supply = None;
        }
        own.hex = to;
        Ok((step, own))
    }

    fn finish_portion(&mut self, side: Side) -> Result<(), Reject> {
        use Work::*;
        let g = &mut self.game;
        // §21.11 foot and built-in gun transport are exempt. No contact,
        // no §10.3 obligation. Decline optional attacks and further cycles.
        g.complete(&[
            Movement,
            Breakdown,
            Position,
            Barrage,
            RetreatBeforeAssault,
            ForceAssignment,
            AntiArmor,
            CloseAssault,
            ReserveRelease,
        ])?;
        g.clock
            .decide(g.clock.revision(), side, Decision::Finish)
            .map_err(|_| Reject::OutsideWindow)?;
        g.complete(&[TruckConvoy])?;
        if side == Commonwealth {
            g.complete(&[CommonwealthRail])?;
        }
        g.complete(&[Towing, Maintenance, PatrolEligibilityAndPatrol])?;
        if g.clock.first() == Some(side) {
            return g.complete(&[ReserveDesignation]);
        }
        g.complete(&[StageEnd])?;
        if g.clock.stage() == Some(Stage::Third) {
            for f in &mut g.forces {
                for b in [&mut f.foot, &mut f.gun] {
                    b.allowance = b
                        .allowance
                        .next_stage(3, StageActivity::Ordinary)
                        .map_err(|_| Reject::Unsupported)?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Action::*, *};
    use crate::engagement::{Action as Opening, Class};

    fn opening(repeat: bool) -> Engagement {
        fn submit(g: &mut Engagement, side: Side, action: Opening) {
            let revision = g.clock().revision();
            g.seat(side).submit(revision, action).unwrap();
        }
        let mut g = Engagement::practice();
        submit(&mut g, Axis, Opening::Move("B1220"));
        let fire = |g: &mut Engagement, dice| {
            for side in [Commonwealth, Axis] {
                submit(g, side, Opening::Forward);
            }
            for side in [Axis, Commonwealth] {
                let target = g
                    .seat(side)
                    .view()
                    .targets
                    .into_iter()
                    .find(|t| t.class == Class::Gun)
                    .unwrap();
                submit(g, side, Opening::Plot(target));
            }
            g.draw(g.clock().revision(), dice).unwrap();
        };
        fire(&mut g, [[6, 5], [2, 3]]);
        if repeat {
            submit(&mut g, Axis, Opening::Repeat);
            fire(&mut g, [[2, 6], [3, 6]]);
        }
        submit(&mut g, Axis, Opening::Finish);
        submit(&mut g, Commonwealth, Opening::Move("B1222"));
        submit(&mut g, Commonwealth, Opening::Finish);
        g
    }

    fn play(turn: &mut Turn, side: Side, action: Action) {
        let mut seat = turn.seat(side);
        seat.submit(seat.view().revision, action).unwrap();
    }

    fn deny(turn: &mut Turn, side: Side, action: Action, reason: Reject) {
        let before = turn.clone();
        let revision = turn.clock().revision();
        assert_eq!(turn.seat(side).submit(revision, action), Err(reason));
        assert_eq!(*turn, before);
    }

    fn menu(turn: &mut Turn, side: Side, hexes: &[&'static str]) {
        assert_eq!(
            turn.seat(side).view().prompt,
            Prompt::Movement(
                hexes
                    .iter()
                    .map(|&to| Step {
                        to,
                        half_cp: 4,
                        fuel: 1
                    })
                    .collect()
            )
        );
        assert_eq!(turn.seat(side.other()).view().prompt, Prompt::Wait);
    }

    #[test]
    fn both_branches_preserve_survivors_stores_and_clock_through_reversed_order() {
        for repeat in [false, true] {
            let opening = opening(repeat);
            let mut turn = Turn::from_stage(opening.clone()).unwrap();
            assert_eq!(turn.clock(), opening.clock());
            let debt = if repeat { -2 } else { 0 };
            let ammo = if repeat { [0, 4] } else { [4, 6] };
            assert_eq!(turn.seat(Axis).view().prompt, Prompt::Order);
            assert_eq!(turn.seat(Commonwealth).view().prompt, Prompt::Wait);
            play(&mut turn, Axis, Second);
            menu(&mut turn, Commonwealth, &["B1223"]);
            play(&mut turn, Commonwealth, Move("B1223"));
            let b = turn.seat(Commonwealth).view();
            assert_eq!((b.gun.spent_half_cp, b.foot.spent_half_cp), (4, 4));
            assert_eq!(b.supply.unwrap().unit.fuel, 2);
            menu(&mut turn, Axis, &["B1219", "B1221"]);
            play(&mut turn, Axis, Move("B1221"));
            let a = turn.seat(Axis).view();
            assert_eq!(a.stage, Some(Stage::Third));
            assert_eq!(
                (a.foot.spent_half_cp, a.gun.spent_half_cp, a.foot.cohesion),
                (0, 0, debt)
            );
            play(&mut turn, Axis, First);
            menu(&mut turn, Axis, &["B1220"]);
            play(&mut turn, Axis, Move("B1220"));
            menu(&mut turn, Commonwealth, &["B1222"]);
            play(&mut turn, Commonwealth, Move("B1222"));
            assert_eq!(turn.clock().required(), Required::TurnEnd);
            assert_eq!(turn.game.settlements(), opening.settlements());
            assert_eq!(turn.events(), opening.events());
            for (side, hex, toe, cohesion) in
                [(Axis, "B1220", 5, debt), (Commonwealth, "B1222", 4, 0)]
            {
                let view = turn.seat(side).view();
                assert_eq!(
                    (view.prompt, view.stage, view.phasing),
                    (Prompt::Done, None, None)
                );
                assert_eq!((view.hex, view.gun.toe, view.foot.toe), (hex, toe, 6));
                assert_eq!((view.foot.cohesion, view.gun.cohesion), (cohesion, 0));
                assert_eq!((view.foot.spent_half_cp, view.gun.spent_half_cp), (4, 4));
                let s = view.supply.unwrap().unit;
                assert_eq!(
                    (s.hex.as_str(), s.ammo, s.fuel),
                    (STORES[index(side)], ammo[index(side)], 1)
                );
            }
            assert_eq!(
                Turn::replay_complete(turn.events(), turn.orders()),
                Ok(turn)
            );
        }
    }

    #[test]
    fn replay_reads_authoritative_rolls_and_keeps_opponent_losses_private() {
        let mut t = Turn::from_stage(opening(false)).unwrap();
        for choice in [First, Second] {
            play(&mut t, Axis, choice);
            let first = t.clock().first().unwrap();
            play(&mut t, first, Hold);
            play(&mut t, first.other(), Hold);
        }
        let mut events = t.events().to_vec();
        for event in &mut events {
            if let Event::Draw { dice, .. } = event {
                dice[0] = [1, 1];
            }
        }
        let mut alternate = Turn::replay_complete(&events, t.orders()).unwrap();
        assert_eq!(t.seat(Commonwealth).view().gun.toe, 4);
        assert_eq!(alternate.seat(Commonwealth).view().gun.toe, 6);
        assert_eq!(t.seat(Axis).view(), alternate.seat(Axis).view());
    }

    #[test]
    fn rest_requires_both_portions_and_applies_even_at_turn_end() {
        for rest_first in [false, true] {
            let mut turn = Turn::from_stage(opening(true)).unwrap();
            for rest in [rest_first, !rest_first] {
                play(&mut turn, Axis, First);
                play(&mut turn, Axis, if rest { Hold } else { Move("B1219") });
                let a = turn.seat(Axis).view();
                if rest {
                    assert_eq!(a.foot.cohesion, -2);
                    assert_eq!(a.foot.spent_half_cp, 0);
                }
                menu(
                    &mut turn,
                    Commonwealth,
                    if a.hex == "B1219" {
                        &["B1221", "B1223"]
                    } else {
                        &["B1223"]
                    },
                );
                play(&mut turn, Commonwealth, Hold);
                if rest {
                    assert_eq!(turn.seat(Axis).view().foot.cohesion, 0);
                }
            }
            assert_eq!(turn.seat(Axis).view().supply.unwrap().unit.fuel, 2);
            assert_eq!(turn.seat(Commonwealth).view().supply.unwrap().unit.fuel, 3);
            assert_eq!(
                Turn::replay_complete(turn.events(), turn.orders()),
                Ok(turn)
            );
        }
    }

    #[test]
    fn wrong_owner_stale_contact_and_bad_replay_are_atomic() {
        assert_eq!(
            Turn::from_stage(Engagement::practice()),
            Err(Reject::OutsideWindow)
        );
        let mut t = Turn::from_stage(opening(false)).unwrap();
        deny(&mut t, Commonwealth, First, Reject::OutsideWindow);
        deny(&mut t, Axis, Hold, Reject::OutsideWindow);
        let old = t.clock().revision();
        play(&mut t, Axis, First);
        let saved = t.clone();
        assert_eq!(t.seat(Axis).submit(old, Hold), Err(Reject::Stale));
        assert_eq!(t, saved);
        deny(&mut t, Commonwealth, Hold, Reject::OutsideWindow);
        deny(&mut t, Axis, Second, Reject::OutsideWindow);
        for hex in ["B1220", "B1221", "B1222", "B1120", "B1225", ""] {
            deny(&mut t, Axis, Move(hex), Reject::Unsupported);
        }
        menu(&mut t, Axis, &["B1219"]);
        play(&mut t, Axis, Hold);
        play(&mut t, Commonwealth, Hold);
        play(&mut t, Axis, Second);
        play(&mut t, Commonwealth, Hold);
        play(&mut t, Axis, Hold);
        deny(&mut t, Axis, First, Reject::OutsideWindow);
        for n in 0..t.orders().len() {
            assert!(Turn::replay_complete(t.events(), &t.orders()[..n]).is_err());
        }
        assert!(Turn::replay_complete(&t.events()[..t.events().len() - 1], t.orders()).is_err());
        let mut extra = t.orders().to_vec();
        extra.push(Order {
            side: Axis,
            revision: t.clock().revision(),
            action: Hold,
        });
        assert!(Turn::replay_complete(t.events(), &extra).is_err());
        let mut events = t.events().to_vec();
        let draw = events
            .iter_mut()
            .find(|e| matches!(e, Event::Draw { .. }))
            .unwrap();
        if let Event::Draw { dice, .. } = draw {
            dice[0][0] = 0;
        }
        assert_eq!(
            Turn::replay_complete(&events, t.orders()),
            Err(Reject::InvalidDraw)
        );
    }

    #[test]
    fn private_enemy_changes_do_not_change_menu_and_unfunded_moves_are_hidden() {
        let mut t = Turn::from_stage(opening(true)).unwrap();
        play(&mut t, Axis, First);
        let view = t.seat(Axis).view();
        let mut hidden = t.clone();
        hidden.game.forces[1].gun.toe = 1;
        hidden.game.forces[1].supply = None;
        hidden.game.events.clear();
        hidden.game.settlements.clear();
        assert_eq!(hidden.seat(Axis).view(), view);
        for mutate in [
            |f: &mut Force| f.supply = None,
            |f: &mut Force| f.supply.as_mut().unwrap().unit.fuel = 0,
            |f: &mut Force| f.supply.as_mut().unwrap().unit.hex = "B1225".into(),
            |f: &mut Force| f.gun.toe = 0,
            |f: &mut Force| f.foot.pinned = true,
            |f: &mut Force| f.foot.allowance = super::super::Allowance::new(2, 10, -26).unwrap(),
        ] {
            let mut blocked = t.clone();
            mutate(&mut blocked.game.forces[0]);
            menu(&mut blocked, Axis, &[]);
            deny(&mut blocked, Axis, Move("B1219"), Reject::Unsupported);
        }
        t.game.forces[0].supply.as_mut().unwrap().unit.fuel = 1;
        play(&mut t, Axis, Move("B1219"));
        assert_eq!(t.seat(Axis).view().supply, None);
        play(&mut t, Commonwealth, Hold);
        play(&mut t, Axis, First);
        menu(&mut t, Axis, &[]);
        deny(&mut t, Axis, Move("B1220"), Reject::Unsupported);
    }
}
