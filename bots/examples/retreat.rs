//! One independent foot battalion, §5.2 III.G.3b–d (either player's portion).
//! Earlier slots, fire eligibility, supply and other units' CP are certified
//! host inputs. Two approved shots in a phasing Holding Off barrage on Clear.
//! Only the surviving battalion's ledger continues. No forts, trucks, outside
//! control, opposing marker updates (§8.67), assignment or compulsory retreat.
//! Assume an existing §8.64 marker, ammunition and no previous combat charge.
//! §6.3 p.96 lists undergoing barrage generally. §11.21(c) specifically
//! names Holding Off. This case satisfies both, leaving other incoming fire
//! unresolved. Withdrawal within basic CPA is a policy choice (§13.23).
//! All records except retreat::View and the ordinary order/reply are private.

use cna_engine::{
    allowance::Allowance,
    clock::{Decision, LandClock, Required, Work},
    contact::{self, Access, Attack, Control, Defender, Edge, Source},
    fire::{self, Cover, Shot},
    retreat::{Choice, Combat, Enemy, Marker, Mobility, Proposal, Retreat, Stack, Unit, View},
    secrets::{Announcement, Class, Target},
    Side,
};

pub mod policy {
    use cna_engine::{
        board::CampaignBoard,
        retreat::{Marker, View},
        route::Board,
    };
    use std::collections::{BTreeSet, VecDeque};

    #[derive(Clone, Copy, Debug)]
    pub enum Goal {
        Hold,
        Reach(&'static str),
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Order {
        Stay,
        Withdraw(Vec<&'static str>),
    }

    /// Try once to reach the objective without overspending basic CP. On
    /// ordinary rejection, stay without probing the reason or other routes.
    pub fn choose(view: &View, goal: Goal, rejected: bool) -> Order {
        let Goal::Reach(target) = goal else {
            return Order::Stay;
        };
        if rejected || view.pinned || view.allowance.disorganized() || view.hex == target {
            return Order::Stay;
        }
        let charge = match view.marker {
            Marker::Engaged => 4,
            Marker::Contact => 2,
            Marker::None => 0,
        };
        let budget = view
            .allowance
            .remaining_half_cp()
            .saturating_sub(2 * charge);
        // Uniform Clear entries. Use the atlas's clockwise order for ties
        // and restrict every crossing to the published sheet B patch.
        let atlas = CampaignBoard::atlas();
        let patch = Board::route_patch();
        let mut seen = BTreeSet::from([view.hex.as_str()]);
        let mut queue = VecDeque::from([(view.hex.as_str(), vec![], budget)]);
        while let Some((from, path, left)) = queue.pop_front() {
            for (_, cell) in atlas.neighbors(from).expect("known patch cell") {
                let Some(cost) = patch.edge_cost(from, cell.id).map(u32::from) else {
                    continue;
                };
                if cost > left || !seen.insert(cell.id) {
                    continue;
                }
                let mut next = path.clone();
                next.push(cell.id);
                if cell.id == target {
                    return Order::Withdraw(next);
                }
                queue.push_back((cell.id, next, left - cost));
            }
        }
        Order::Stay
    }
}

use policy::{Goal, Order};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub phasing: Side,
    pub basic_cp: u16,
    pub engaged: bool,
    pub dice: [u8; 2],
}

pub struct Host {
    pub clock: LandClock,
    pub game: Retreat,
    pub shot: Shot,
    pub second_shot: Shot,
    pub survivors: u8,
}

impl Setup {
    pub fn open(self) -> Option<Host> {
        let mut clock = LandClock::default();
        loop {
            let r = clock.revision();
            match clock.required() {
                Required::DetermineInitiative => clock.resolve_initiative(r, Side::Axis).unwrap(),
                Required::ChooseOrder(s) => clock.decide(r, s, Decision::First).unwrap(),
                Required::ChooseCycle(s) => clock.decide(r, s, Decision::Finish).unwrap(),
                Required::Host(Work::Barrage) if clock.phasing() == Some(self.phasing) => break,
                Required::Host(w) => clock.complete(r, w).unwrap(),
                Required::TurnEnd => unreachable!(),
            }
        }
        let announcement = Announcement {
            firing_side: self.phasing,
            target: Target {
                hex: "B1221",
                class: Class::Infantry,
                number: "1",
            },
            actual_points: 5,
        };
        let second = Announcement {
            target: Target {
                number: "2",
                ..announcement.target
            },
            actual_points: 13,
            ..announcement
        };
        // §§9.26–28, 10.11–15. Before fire, B1221 has two non-shell
        // battalions (8/8 and 2/4 TOE, defensive rating 1). Together they
        // control B1220, which contains unpinned infantry and Forward guns.
        let source = |raw_defense| Source::Combat {
            stacking: 1,
            raw_defense,
            cohesion: 0,
            access: Access::Enterable,
        };
        let control = contact::project(Edge::Ordinary, &[source(8), source(2)]).ok()?;
        // §§10.31–34, September 028. The phasing side designated Holding
        // Off before these two distinct targets were resolved (§§12.15, 12.24).
        let attack = Attack::HoldingOff {
            actual_points: u64::from(announcement.actual_points) + u64::from(second.actual_points),
        };
        if control != Control::Controlled
            || !contact::satisfies(attack, &[Defender::NonGunBattalion; 2]).ok()?
        {
            return None;
        }
        // §§11.21(c), 11.24–25. Charge once, even on a miss. No assault
        // adjustment or refund (§11.27, p.96 *). Carry this ledger into §13.
        let allowance = Allowance::new(1, self.basic_cp, 0)
            .ok()?
            .spend_barrage(false)
            .ok()?;
        let shot = fire::lookup(announcement, Cover::Clear, self.dice).ok()?;
        // Frozen simultaneous shot, p.97 Infantry 13–14, 66. Both remaining
        // TOE lost. No friendly screen survives at the retreat origin.
        let second_shot = fire::lookup(second, Cover::Clear, [6, 6]).ok()?;
        if second_shot.lost != 2 {
            return None;
        }
        // §§12.44–45 and September 030. Only the target loses TOE and
        // carries the pin. Five points can never destroy this 8-TOE unit.
        let survivors = 8 - shot.lost;
        let unit = Unit {
            id: "foot-1".into(),
            hex: announcement.target.hex.into(),
            allowance,
            marker: if self.engaged {
                Marker::Engaged
            } else {
                Marker::Contact
            },
            pinned: shot.pinned,
            mobility: Mobility::Foot,
        };
        let enemy = Stack {
            hex: "B1220".into(),
            friendly: 0,
            // Two infantry battalions and the Forward gun battalion.
            enemies: vec![
                Enemy {
                    raw_defense: 5,
                    cohesion: 0,
                },
                Enemy {
                    raw_defense: 5,
                    cohesion: 0,
                },
                Enemy {
                    raw_defense: 0,
                    cohesion: 0,
                },
            ],
        };
        clock.complete(clock.revision(), Work::Barrage).unwrap();
        // One owner-local request in each independent rehearsal.
        let game = Retreat::open(&clock, self.phasing.other(), 1, unit, vec![enemy]).ok()?;
        Some(Host {
            clock,
            game,
            shot,
            second_shot,
            survivors,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub setup: Setup,
    pub shot: Shot,
    pub second_shot: Shot,
    pub survivors: u8,
    pub before: View,
    pub orders: Vec<Order>,
    pub after: View,
    pub assignment: LandClock,
    pub combat: Option<Combat>,
}

fn run(setup: Setup, mut next: impl FnMut(&View, bool) -> Option<Order>) -> Option<Record> {
    let Host {
        mut clock,
        mut game,
        shot,
        second_shot,
        survivors,
    } = setup.open()?;
    let actor = setup.phasing.other();
    let before = game.view(&clock, actor)?;
    let mut orders = vec![];
    let after = loop {
        let view = game.view(&clock, actor)?;
        let order = next(&view, !orders.is_empty())?;
        let proposal = Proposal {
            serial: view.serial,
            unit: &view.unit,
            choice: match &order {
                Order::Stay => Choice::Stay,
                Order::Withdraw(path) => Choice::Move(path),
            },
        };
        let result = game.submit(&clock, actor, proposal, None);
        orders.push(order);
        match result {
            Ok(receipt) => break receipt,
            Err(_) if orders.len() == 1 => assert_eq!(game.view(&clock, actor)?, before),
            Err(_) => return None,
        }
    };
    clock
        .complete(clock.revision(), Work::RetreatBeforeAssault)
        .unwrap();
    assert_eq!(clock.required(), Required::Host(Work::ForceAssignment));
    let combat = game.combat_at(&after.hex);
    Some(Record {
        setup,
        shot,
        second_shot,
        survivors,
        before,
        orders,
        after,
        assignment: clock,
        combat,
    })
}

pub fn play(setup: Setup, goal: Goal) -> Option<Record> {
    run(setup, |view, rejected| {
        Some(policy::choose(view, goal, rejected))
    })
}

/// Rebuild from recorded host inputs and decisions, without invoking a policy.
pub fn replay(record: &Record) -> Option<Record> {
    let mut orders = record.orders.iter().cloned();
    run(record.setup, |_, _| orders.next()).filter(|actual| actual == record)
}

#[cfg(not(test))]
fn main() {
    for phasing in [Side::Axis, Side::Commonwealth] {
        for (goal, basic_cp, engaged, dice) in [
            (Goal::Hold, 8, false, [4, 1]),
            (Goal::Reach("B1224"), 8, false, [4, 1]),
            (Goal::Reach("B1224"), 8, true, [4, 1]),
            (Goal::Reach("B1123"), 8, true, [4, 1]),
            (Goal::Reach("B1222"), 8, false, [4, 1]),
            (Goal::Reach("B1222"), 10, true, [4, 1]),
            (Goal::Reach("B1121"), 8, false, [4, 1]),
            (Goal::Reach("B1224"), 8, false, [4, 2]),
            (Goal::Reach("B1224"), 8, false, [6, 6]),
        ] {
            let record = play(
                Setup {
                    phasing,
                    basic_cp,
                    engaged,
                    dice,
                },
                goal,
            )
            .unwrap();
            assert_eq!(replay(&record).as_ref(), Some(&record));
            println!("{phasing:?} phasing, CPA {basic_cp}, {goal:?}, {:?}, {} TOE, pinned {}. {:?} end at {} for {} CP including barrage. Replay matched.",
                record.before.marker, record.survivors, record.before.pinned, record.orders, record.after.hex,
                record.after.allowance.spent_half_cp()/2);
        }
    }
}
