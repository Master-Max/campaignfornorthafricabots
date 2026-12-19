//! One mobile counter and its stationary friendly infantry. Transit owns the
//! position, mobile strength and BP. Friendly stacking is a preview over
//! those positions, never a second set of mutable coordinates.
use super::*;
use crate::{
    allowance::{Action as Spend, Allowance, StageActivity},
    board::CampaignBoard,
    contact::{self, Control, Progress, Site},
    occupancy::{self, Occupancy},
    protocol::{Move, MAX_PATH_HEXES},
    referee::transit::{self, Event, Transit, Window},
    route::Board,
    stacking::{AirSite, Occupant, Position, Route, Terrain, Unit},
};

pub(super) fn adjacent(from: &str, to: &str) -> bool {
    Board::route_patch().edge_cost(from, to).is_some()
}

fn neighbors(hex: &str) -> impl Iterator<Item = &'static str> + '_ {
    CampaignBoard::atlas()
        .neighbors(hex)
        .expect("validated patch hex")
        .map(|(_, cell)| cell.id)
        .filter(move |id| adjacent(hex, id))
}

// The 3 × 7 reviewed patch is convex for distances of one or two hexes.
fn nearby(here: &str, enemy: &str) -> bool {
    adjacent(here, enemy) || neighbors(here).any(|n| adjacent(n, enemy))
}

pub(super) struct Column {
    pub(super) foot: String,
    pub(super) supply: Option<SupplyUnit>,
    profile: TankProfile,
    pub(super) allowance: Allowance,
    transit: Transit,
    used: usize,
}

const OWNER: &str = "local"; // private inner referee, never a seat credential

impl Column {
    pub(super) fn new(unit: &Deployment) -> Result<Self, SetupError> {
        if !Board::route_patch().contains(&unit.foot) {
            return Err(SetupError::Placement);
        }
        if unit.supply.as_ref().is_some_and(|s| {
            s.hex != unit.foot || s.ammo > 40 || s.fuel > 60 || (s.fuel == 0 && s.ammo == 0)
        }) {
            return Err(SetupError::Supply);
        }
        let allowance = Allowance::new(1, TankProfile::BASIC_CPA as u16, 0).unwrap();
        let transit = Transit::new(transit::Setup {
            owner: OWNER.into(),
            origin: unit.tank.clone(),
            profile: unit.profile,
            remaining_half_cp: allowance.remaining_half_cp(),
            onboard_fuel: 0,
            fuel_policy: FuelPolicy::LandSupply,
            dice: unit.dice.clone(),
        })
        .map_err(|_| SetupError::Tank)?;
        Ok(Self {
            foot: unit.foot.clone(),
            supply: unit.supply.clone(),
            profile: unit.profile,
            allowance,
            transit,
            used: 0,
        })
    }

    pub(super) fn tank(&self) -> StopView {
        self.transit.view(OWNER).unwrap()
    }

    pub(super) fn positions(&self) -> [String; 2] {
        [self.tank().movement.hex, self.foot.clone()]
    }

    pub(super) fn next_stage(&mut self, setup: &Deployment) {
        let last = self.tank();
        // The host halts on breakdown. Never recreate a broken point.
        assert_eq!(last.tank.mobile, 1);
        self.allowance = self
            .allowance
            .next_stage(self.allowance.stage() + 1, StageActivity::Ordinary)
            .unwrap();
        self.transit = Transit::new(transit::Setup {
            owner: OWNER.into(),
            origin: last.movement.hex,
            profile: self.profile,
            remaining_half_cp: self.allowance.remaining_half_cp(),
            onboard_fuel: 0,
            fuel_policy: FuelPolicy::LandSupply,
            dice: setup.dice[self.used..].to_vec(),
        })
        .expect("same profile, valid position and no fuel additions");
    }

    pub(super) fn paid(&self) -> bool {
        self.allowance.spent_half_cp() != 0
    }

    // §32.16 traces from the current origin, not the destination. Every
    // supported Clear crossing costs a medium truck 2 CP (4 half CP).
    // Half of the tank's 15 CPA permits three such edges, never four.
    fn in_range(&self, origin: &str, target: &str, enemy: &Column) -> bool {
        use std::collections::{BTreeSet, VecDeque};
        let foe = enemy.positions();
        let mut queue = VecDeque::from([(origin, 0u32)]);
        let mut seen = BTreeSet::from([origin]);
        while let Some((here, spent)) = queue.pop_front() {
            if here == target {
                return true;
            }
            for next in neighbors(here) {
                let cost = u32::from(Board::route_patch().edge_cost(here, next).unwrap());
                if spent + cost > u32::from(self.allowance.basic_cp())
                    || !seen.insert(next)
                    || foe.iter().any(|f| f == next)
                    || (next != self.foot && enemy.control(next) == Control::Controlled)
                {
                    continue;
                }
                queue.push_back((next, spent + cost));
            }
        }
        false
    }

    fn stage_payment(&self, origin: &str, enemy: &Column) -> Result<Option<SupplyUnit>, Reject> {
        if self.paid() {
            return Ok(self.supply.clone());
        }
        let mut supply = self.supply.clone().ok_or(Reject::InsufficientSupply)?;
        supply.fuel = supply
            .fuel
            .checked_sub(2)
            .ok_or(Reject::InsufficientSupply)?;
        if !self.in_range(origin, &supply.hex, enemy) {
            return Err(Reject::SupplyOutOfRange);
        }
        Ok((supply.ammo != 0 || supply.fuel != 0).then_some(supply))
    }

    pub(super) fn may_repeat(&self, enemy: &Column) -> bool {
        let tank = self.tank();
        tank.usable_half_cp() >= 4
            && self.paid()
            && enemy
                .positions()
                .iter()
                .any(|id| nearby(&tank.movement.hex, id))
    }

    pub(super) fn open(&mut self, revision: u64, enemy: &Column) {
        let [tank, foot] = enemy.positions();
        // Freeze at a possible Reaction even if §10 does not impose a stop.
        // No route may cross an intervening decision and resume automatically.
        let must_stop = neighbors(&tank)
            .chain(neighbors(&foot))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .filter(|dest| self.step(enemy, dest) == Progress::Stopped || adjacent(dest, &tank))
            .map(str::to_owned)
            .collect();
        self.open_window(revision, [tank, foot], must_stop);
    }

    pub(super) fn open_window(
        &mut self,
        revision: u64,
        blocked: [String; 2],
        must_stop: Vec<String>,
    ) {
        self.transit
            .open(Window {
                ordinal: revision,
                eligible: true,
                blocked: blocked.into(),
                must_stop,
            })
            .expect("fresh movement or Reaction window");
    }

    pub(super) fn pass(&mut self, revision: u64) {
        self.transit.close(revision).expect("current clock window");
    }

    // The only possible enemy ZOC source here is a combined stack. Both
    // counters carry ammunition and are organized. Synthetic raw defense
    // values are scenario inputs, not ratings inferred from a tank model.
    pub(super) fn control(&self, hex: &str) -> Control {
        self.control_from(&self.tank().movement.hex, hex)
    }

    pub(super) fn control_from(&self, tank: &str, hex: &str) -> Control {
        let source = |raw_defense| contact::Source::Combat {
            stacking: 1,
            raw_defense,
            cohesion: 0,
            access: contact::Access::Enterable,
        };
        if tank == self.foot && adjacent(tank, hex) {
            contact::project(contact::Edge::Ordinary, &[source(1), source(10)]).unwrap()
        } else {
            Control::Clear
        }
    }

    pub(super) fn on_entry(&self, enemy: &Column) -> Option<bool> {
        let dest = self.tank().movement.hex;
        contact::disclosure(
            contact::Trigger::PhasingEntry,
            enemy.positions().iter().any(|hex| adjacent(hex, &dest)),
            enemy.control(&dest) == Control::Controlled,
        )
    }

    pub(super) fn site(&self, control: Control, dest: &str) -> Site {
        Site {
            enemy: control,
            occupancy: if dest == self.foot {
                contact::Occupancy::FriendlyCombat
            } else {
                contact::Occupancy::Empty
            },
        }
    }

    fn step(&self, enemy: &Column, dest: &str) -> Progress {
        // A controlled origin would already have suspended this exercise.
        contact::step(
            contact::Mode::Movement(contact::Vacancy::None),
            contact::Mover::Combat,
            Progress::Continuing,
            self.site(enemy.control(dest), dest),
        )
        .expect("ordinary Clear entry")
        .next
    }

    fn check_stack(&self, path: &[String]) -> Result<(), Reject> {
        // Only the visited locations and both friendly positions can affect
        // this order. Include the stationary counter even when never visited.
        let mut hexes = path.to_vec();
        hexes.push(self.foot.clone());
        hexes.sort();
        hexes.dedup();
        let member = |id: &str, hex: String| occupancy::Member {
            id: id.into(),
            hex,
            occupant: Occupant {
                unit: Unit::Battalion,
                position: Position::OffRoute,
            },
        };
        let friendly = Occupancy::new(
            OWNER,
            hexes
                .into_iter()
                .map(|id| occupancy::Hex {
                    id,
                    terrain: Terrain::Clear,
                    site: AirSite::None,
                })
                .collect(),
            vec![
                member("tank", self.tank().movement.hex),
                member("foot", self.foot.clone()),
            ],
        )
        .map_err(|_| Reject::Path)?;
        let view = friendly.view(OWNER).unwrap();
        view.check(&occupancy::Order {
            expected_revision: view.revision,
            members: vec!["tank".into()],
            origin: path[0].clone(),
            entries: path[1..]
                .iter()
                .map(|hex| occupancy::Entry {
                    hex: hex.clone(),
                    route: Route::NoClaim,
                })
                .collect(),
        })
        .map_err(|_| Reject::Path)?;
        Ok(())
    }

    pub(super) fn commit(&mut self, path: &[String], enemy: &Column) -> Result<Stop, Reject> {
        let tank = self.tank();
        if !(2..=MAX_PATH_HEXES).contains(&path.len()) || path[0] != tank.movement.hex {
            return Err(Reject::Path);
        }
        let board = Board::route_patch();
        let mut staged = self.allowance;
        for pair in path.windows(2) {
            let cost = board.edge_cost(&pair[0], &pair[1]).ok_or(Reject::Path)?;
            staged = staged
                .spend(Spend::OwnVoluntaryMove, u32::from(cost))
                .map_err(|_| Reject::Path)?;
        }
        self.commit_stop(path, enemy, staged, true)
    }

    /// Ordinary movement uses OwnVoluntaryMove. Reaction's guard has
    /// already applied ExemptMove to this same allowance for every entry.
    pub(super) fn commit_stop(
        &mut self,
        path: &[String],
        enemy: &Column,
        staged: Allowance,
        phasing: bool,
    ) -> Result<Stop, Reject> {
        let tank = self.tank();
        self.check_stack(path)?;
        let payment = self.stage_payment(&path[0], enemy)?;
        let refs: Vec<_> = path.iter().map(String::as_str).collect();
        // Transit prices the complete path and checks the derived window
        // before drawing dice. Nothing external changes until it accepts.
        let receipt = self
            .transit
            .submit_land(
                OWNER,
                Move {
                    expected_revision: tank.movement.revision,
                    path: &refs,
                },
            )
            .map_err(|err| match err {
                transit::Error::Breakdown(_) => Reject::Referee,
                other => Reject::Transit(other),
            })?;
        self.supply = payment;
        self.allowance = staged;
        debug_assert_eq!(
            staged.remaining_half_cp(),
            receipt.movement.after.remaining_half_cp
        );
        let Some(Event::Moved {
            dice,
            column,
            raw_percent,
            ..
        }) = self.transit.history().last()
        else {
            unreachable!()
        };
        self.used += usize::from(dice.is_some());
        let dest = &receipt.movement.after.hex;
        let controlled = phasing && self.step(enemy, dest) == Progress::Stopped;
        let reaction = phasing && adjacent(dest, &enemy.tank().movement.hex);
        Ok(Stop {
            dice: *dice,
            column: *column,
            raw_percent: *raw_percent,
            controlled,
            reaction,
            broken: receipt.tank.broken != 0,
        })
    }
}
