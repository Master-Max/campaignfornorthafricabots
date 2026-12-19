//! One Land Barrage Step through the attack announcements. §§5.2 (p. 12),
//! 11.0 (p. 18), 11.32–36 (p. 19), 12.0–12.32 (p. 20) and the example
//! on p. 25. At-press §§3.6–3.62, 12.0 and 12.23 (p. 45) apply.
//!
//! Like the example, A (Commonwealth) is adjacent to B and C (German).
//! Assume one visible parent per hex, all targets attached, no other enemy
//! neighbors, one firing artillery unit per hex. German guns are Forward
//! and combine, Commonwealth guns are Back. Each side fires its full
//! eligible barrage at one blind target. The host establishes positions,
//! adjacency, stacking, eligibility, CP and ammo before opening the step.
//! No known targets, warships, mixed classes, split fire, CRT, expenditure
//! or casualties here. Settlement starts resolution and applies no effects.
//!
//! One authorized player per side. No inference about teammates, POWs,
//! aircraft or reconnaissance. Keep the referee and its inputs on the host.
//! Give policy only a bound Seat. Revisions are local to this single step.

use crate::{protocol::MAX_ID_BYTES, Side};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Armor,
    Gun,
    Infantry,
}

/// Host input and owner's private roster. A single homogeneous weapon
/// rating per firing unit. Other units are targets only in this fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub id: String,
    pub class: Class,
    pub toe: u8,
    pub barrage_rating: Option<u8>,
}

pub struct Stack {
    /// Only the parent counter face is public under §3.62 (Map).
    pub counter: String,
    /// Host assigns blind numbers by order *within* each class for this
    /// step. Do not use a public roster order or reuse historical numbers.
    pub units: Vec<Unit>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub hex: &'static str,
    pub class: Class,
    pub number: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub expected_revision: u64,
    pub target: Target,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Announcement {
    pub firing_side: Side,
    pub target: Target,
    pub actual_points: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub side: Side,
    pub revision: u64,
    pub map: [(&'static str, String); 3],
    pub own: Vec<(Target, Unit)>,
    /// Only after §12.23 declarations. Each side sees the other's origins
    /// and permitted blind targets, never their private numbering key.
    pub enemy_firing_hexes: &'static [&'static str],
    pub targets: Vec<Target>,
    pub own_plot: Option<Target>,
    /// Axis, Commonwealth. Both released at the same public boundary.
    pub announcements: Option<[Announcement; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidSetup,
    WrongSeat,
    StaleRevision,
    WrongPhase,
    AlreadyPlotted,
    InvalidTarget,
    MissingPlot,
}

/// Private pre-loss commitments shared by the detailed and Land-only hosts.
pub(crate) struct Player {
    actor: String,
    roster: Vec<(Target, Unit)>,
    actual_points: u16,
    plot: Option<Target>,
}

impl Player {
    pub(crate) fn new(actor: &str, stacks: &[(&'static str, &Stack)]) -> Result<Self, Error> {
        // Fixture bound (the largest group in the example has five targets).
        const NUMBERS: [&str; 5] = ["1", "2", "3", "4", "5"];
        let valid = |id: &str| !id.is_empty() && id.len() <= MAX_ID_BYTES;
        if !valid(actor) {
            return Err(Error::InvalidSetup);
        }
        let mut roster: Vec<(Target, Unit)> = Vec::new();
        let mut raw = 0u32;
        for &(hex, stack) in stacks {
            if !valid(&stack.counter) || stack.units.len() > NUMBERS.len() {
                return Err(Error::InvalidSetup);
            }
            let mut firing = false;
            // Group before projecting. Interleaving of the private roster
            // across classes is not part of the §12.23 report.
            for class in [Class::Armor, Class::Gun, Class::Infantry] {
                for (number, unit) in stack.units.iter().filter(|u| u.class == class).enumerate() {
                    if !valid(&unit.id)
                        || unit.toe == 0
                        || roster.iter().any(|(_, u)| u.id == unit.id)
                    {
                        return Err(Error::InvalidSetup);
                    }
                    if let Some(rating) = unit.barrage_rating {
                        if firing || class != Class::Gun || rating == 0 {
                            return Err(Error::InvalidSetup);
                        }
                        firing = true;
                        raw += u32::from(rating) * u32::from(unit.toe);
                    }
                    roster.push((
                        Target {
                            hex,
                            class,
                            number: NUMBERS[number],
                        },
                        unit.clone(),
                    ));
                }
            }
            if !firing {
                return Err(Error::InvalidSetup);
            }
        }
        // §§11.32–34, 12.13. At most two u8 × u8 products. Round once.
        let actual_points = ((raw + 5) / 10) as u16;
        if actual_points == 0 {
            return Err(Error::InvalidSetup);
        }
        Ok(Self {
            actor: actor.into(),
            roster,
            actual_points,
            plot: None,
        })
    }

    pub(crate) fn owns(&self, actor: &str) -> bool {
        self.actor == actor
    }

    pub(crate) fn targets(&self) -> Vec<Target> {
        self.roster.iter().map(|(target, _)| *target).collect()
    }

    pub(crate) fn plot(&self) -> Option<Target> {
        self.plot
    }

    pub(crate) fn announce(&self, firing_side: Side) -> Result<Announcement, Error> {
        Ok(Announcement {
            firing_side,
            target: self.plot.ok_or(Error::MissingPlot)?,
            actual_points: self.actual_points,
        })
    }

    pub(crate) fn submit(
        &mut self,
        order: Order,
        revision: u64,
        plotting: bool,
        targets: &[Target],
    ) -> Result<(), Error> {
        if order.expected_revision != revision {
            return Err(Error::StaleRevision);
        }
        if !plotting {
            return Err(Error::WrongPhase);
        }
        if self.plot.is_some() {
            return Err(Error::AlreadyPlotted);
        }
        let target = targets
            .iter()
            .find(|&&t| t == order.target)
            .ok_or(Error::InvalidTarget)?;
        self.plot = Some(*target);
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Map,
    Plotting,
    Settled([Announcement; 2]),
}

pub struct Referee {
    map: [(&'static str, String); 3],
    axis: Player,
    commonwealth: Player,
    phase: Phase,
}

pub struct Seat<'a> {
    side: Side,
    player: &'a mut Player,
    map: &'a [(&'static str, String); 3],
    phase: Phase,
    // Projected handles only. No reference to the opposing player.
    targets: Vec<Target>,
}

impl Referee {
    pub fn new(
        axis: &str,
        commonwealth: &str,
        a: Stack,
        b: Stack,
        c: Stack,
    ) -> Result<Self, Error> {
        if axis == commonwealth {
            return Err(Error::InvalidSetup);
        }
        Ok(Self {
            axis: Player::new(axis, &[("B", &b), ("C", &c)])?,
            commonwealth: Player::new(commonwealth, &[("A", &a)])?,
            map: [("A", a.counter), ("B", b.counter), ("C", c.counter)],
            phase: Phase::Map,
        })
    }

    /// Host confirms the fixed firing origins on both sides (§12.23).
    pub fn declare_origins(&mut self) -> Result<(), Error> {
        if self.phase != Phase::Map {
            return Err(Error::WrongPhase);
        }
        self.phase = Phase::Plotting;
        Ok(())
    }

    pub fn seat(&mut self, authenticated_actor: &str) -> Result<Seat<'_>, Error> {
        let (side, player, enemy) = if self.axis.owns(authenticated_actor) {
            (Side::Axis, &mut self.axis, &self.commonwealth)
        } else if self.commonwealth.owns(authenticated_actor) {
            (Side::Commonwealth, &mut self.commonwealth, &self.axis)
        } else {
            return Err(Error::WrongSeat);
        };
        let targets = match self.phase {
            Phase::Map => Vec::new(),
            _ => enemy.targets(),
        };
        Ok(Seat {
            side,
            player,
            map: &self.map,
            phase: self.phase,
            targets,
        })
    }

    /// Host only. Neither submission reveals readiness or advances the
    /// public clock. Announce only the §12.0 target and Actual total.
    pub fn settle(&mut self) -> Result<[Announcement; 2], Error> {
        if self.phase != Phase::Plotting {
            return Err(Error::WrongPhase);
        }
        let reports = [
            self.axis.announce(Side::Axis)?,
            self.commonwealth.announce(Side::Commonwealth)?,
        ];
        self.phase = Phase::Settled(reports);
        Ok(reports)
    }
}

impl Seat<'_> {
    fn revision(&self) -> u64 {
        match self.phase {
            Phase::Map => 0,
            Phase::Plotting => 1,
            Phase::Settled(_) => 2,
        }
    }

    pub fn view(&self) -> View {
        View {
            side: self.side,
            revision: self.revision(),
            map: self.map.clone(),
            own: self.player.roster.clone(),
            enemy_firing_hexes: match (self.phase, self.side) {
                (Phase::Map, _) => &[],
                (_, Side::Axis) => &["A"],
                (_, Side::Commonwealth) => &["B", "C"],
            },
            targets: self.targets.clone(),
            own_plot: self.player.plot(),
            announcements: match self.phase {
                Phase::Settled(reports) => Some(reports),
                _ => None,
            },
        }
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Error> {
        self.player.submit(
            order,
            self.revision(),
            self.phase == Phase::Plotting,
            &self.targets,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Class::*;
    use super::*;

    fn unit(id: &str, class: Class, toe: u8, barrage_rating: Option<u8>) -> Unit {
        Unit {
            id: id.into(),
            class,
            toe,
            barrage_rating,
        }
    }

    // p. 25, An Example of Combat. Fixture-only face labels, IDs and
    // within-class numbers. The example does not prescribe their ordering.
    fn example() -> [Stack; 3] {
        [
            Stack {
                counter: "Armored Brigade Group".into(),
                units: vec![
                    unit("Stuarts", Armor, 8, None),
                    unit("Crusader II", Armor, 7, None),
                    unit("Motorized infantry", Infantry, 5, None),
                    unit("2-pounders", Gun, 6, None),
                    unit("25-pounders", Gun, 6, Some(8)),
                ],
            },
            Stack {
                counter: "Kampfgruppe".into(),
                units: vec![
                    unit("PzIII Specials", Armor, 8, None),
                    unit("Infantry I", Infantry, 7, None),
                    unit("Infantry II", Infantry, 7, None),
                    unit("105mm regiment", Gun, 6, Some(9)),
                ],
            },
            Stack {
                counter: "Group C".into(),
                units: vec![
                    unit("Infantry III", Infantry, 7, None),
                    unit("105mm battery", Gun, 4, Some(9)),
                ],
            },
        ]
    }

    fn start([a, b, c]: [Stack; 3]) -> Referee {
        Referee::new("ax", "cw", a, b, c).unwrap()
    }

    fn both(r: &mut Referee) -> [View; 2] {
        ["ax", "cw"].map(|actor| r.seat(actor).unwrap().view())
    }

    const AX: Order = Order {
        expected_revision: 1,
        target: Target {
            hex: "A",
            class: Armor,
            number: "1",
        },
    };
    const CW: Order = Order {
        expected_revision: 1,
        target: Target {
            hex: "B",
            class: Infantry,
            number: "2",
        },
    };

    #[test]
    fn map_then_class_reports_then_attack_totals_in_either_arrival_order() {
        for actors in [[("ax", AX), ("cw", CW)], [("cw", CW), ("ax", AX)]] {
            let mut r = start(example());
            let [axis, cw] = both(&mut r);
            assert_eq!(axis.map, cw.map);
            assert_eq!(
                axis.map,
                [
                    ("A", "Armored Brigade Group".into()),
                    ("B", "Kampfgruppe".into()),
                    ("C", "Group C".into())
                ]
            );
            assert_eq!(axis.own.len(), 6);
            assert_eq!(cw.own.len(), 5);
            assert_eq!(cw.own[0].0, AX.target);
            assert_eq!(cw.own[0].1.id, "Stuarts");
            for v in [axis, cw] {
                assert_eq!(v.revision, 0);
                assert!(v.targets.is_empty() && v.enemy_firing_hexes.is_empty());
                assert_eq!(v.announcements, None);
            }
            r.declare_origins().unwrap();
            let [axis, cw] = both(&mut r);
            assert_eq!(axis.enemy_firing_hexes, ["A"]);
            assert_eq!(cw.enemy_firing_hexes, ["B", "C"]);
            assert_eq!(
                axis.targets
                    .iter()
                    .map(|t| (t.class, t.number))
                    .collect::<Vec<_>>(),
                [
                    (Armor, "1"),
                    (Armor, "2"),
                    (Gun, "1"),
                    (Gun, "2"),
                    (Infantry, "1")
                ]
            );
            assert_eq!(
                cw.targets
                    .iter()
                    .map(|t| (t.hex, t.class, t.number))
                    .collect::<Vec<_>>(),
                [
                    ("B", Armor, "1"),
                    ("B", Gun, "1"),
                    ("B", Infantry, "1"),
                    ("B", Infantry, "2"),
                    ("C", Gun, "1"),
                    ("C", Infantry, "1")
                ]
            );
            for (actor, intent) in actors {
                let mut seat = r.seat(actor).unwrap();
                seat.submit(intent).unwrap();
                assert_eq!(seat.view().own_plot, Some(intent.target));
                for v in both(&mut r) {
                    assert_eq!(v.revision, 1);
                    assert_eq!(v.announcements, None);
                }
            }
            let expected = [
                Announcement {
                    firing_side: Side::Axis,
                    target: AX.target,
                    actual_points: 9,
                },
                Announcement {
                    firing_side: Side::Commonwealth,
                    target: CW.target,
                    actual_points: 5,
                },
            ];
            assert_eq!(r.settle(), Ok(expected));
            for v in both(&mut r) {
                assert_eq!(v.revision, 2);
                assert_eq!(v.announcements, Some(expected));
            }
        }
    }

    #[test]
    fn map_inspection_cannot_probe_an_attached_target_before_declaration() {
        let mut fewer = example();
        fewer[0].units.remove(1);
        let mut full = start(example());
        let mut reduced = start(fewer);
        let axis = |r: &mut Referee| r.seat("ax").unwrap().view();
        assert_eq!(axis(&mut full), axis(&mut reduced));
        let probe = Order {
            expected_revision: 0,
            target: Target {
                number: "2",
                ..AX.target
            },
        };
        for r in [&mut full, &mut reduced] {
            assert_eq!(r.seat("ax").unwrap().submit(probe), Err(Error::WrongPhase));
            r.declare_origins().unwrap();
        }
        let mut expected = axis(&mut full);
        assert_eq!(expected.targets.remove(1), probe.target);
        assert_eq!(axis(&mut reduced), expected);
    }

    #[test]
    fn private_numbering_strengths_and_contributors_never_enter_enemy_view() {
        for observer in ["ax", "cw"] {
            let mut changed = example();
            if observer == "ax" {
                changed[0].units.swap(0, 1);
                changed[0].units[2].toe = 2;
                changed[0].units[4].id = "private battery".into();
            } else {
                changed[1].units.swap(1, 2);
                // Same total. Rounding each contribution would give 5 + 5.
                changed[1].units[3].toe = 5;
                changed[2].units[1].toe = 5;
                changed[1].units[0].id = "private tanks".into();
            }
            let mut left = start(example());
            let mut right = start(changed);
            let compare = |left: &mut Referee, right: &mut Referee| {
                let l = left.seat(observer).unwrap().view();
                let r = right.seat(observer).unwrap().view();
                assert_eq!(l, r);
                assert_eq!(format!("{l:?}"), format!("{r:?}"));
                assert_ne!(both(left), both(right));
            };
            compare(&mut left, &mut right);
            left.declare_origins().unwrap();
            right.declare_origins().unwrap();
            compare(&mut left, &mut right);
            for (actor, plot) in [("ax", AX), ("cw", CW)] {
                left.seat(actor).unwrap().submit(plot).unwrap();
                right.seat(actor).unwrap().submit(plot).unwrap();
                compare(&mut left, &mut right);
            }
            assert_eq!(left.settle().unwrap(), right.settle().unwrap());
            compare(&mut left, &mut right);
        }
    }

    #[test]
    fn hidden_plot_readiness_and_total_do_not_change_denials_or_acknowledgment() {
        let mut changed = example();
        changed[0].units[4].toe = 4;
        let mut left = start(example());
        let mut right = start(changed);
        left.declare_origins().unwrap();
        right.declare_origins().unwrap();
        left.seat("cw").unwrap().submit(CW).unwrap();
        let axis = |r: &mut Referee| r.seat("ax").unwrap().view();
        assert_eq!(axis(&mut left), axis(&mut right));
        for r in [&mut left, &mut right] {
            let mut seat = r.seat("ax").unwrap();
            assert_eq!(seat.submit(CW), Err(Error::InvalidTarget));
            assert_eq!(seat.submit(AX), Ok(()));
        }
        assert_eq!(axis(&mut left), axis(&mut right));
        let other = Target {
            number: "1",
            ..CW.target
        };
        right
            .seat("cw")
            .unwrap()
            .submit(Order {
                target: other,
                ..CW
            })
            .unwrap();
        assert_eq!(axis(&mut left), axis(&mut right));
        left.settle().unwrap();
        right.settle().unwrap();
        let l = axis(&mut left).announcements.unwrap()[1];
        let r = axis(&mut right).announcements.unwrap()[1];
        assert_eq!((l.target, l.actual_points), (CW.target, 5));
        assert_eq!((r.target, r.actual_points), (other, 3));
    }

    #[test]
    fn denied_or_incomplete_actions_leave_both_views_unchanged() {
        let mut r = start(example());
        let map = both(&mut r);
        assert!(matches!(r.seat("ax-helper"), Err(Error::WrongSeat)));
        assert_eq!(
            r.seat("ax").unwrap().submit(Order {
                expected_revision: 0,
                ..AX
            }),
            Err(Error::WrongPhase)
        );
        assert_eq!(r.settle(), Err(Error::WrongPhase));
        assert_eq!(both(&mut r), map);
        r.declare_origins().unwrap();
        let open = both(&mut r);
        assert_eq!(r.settle(), Err(Error::MissingPlot));
        let mut seat = r.seat("ax").unwrap();
        assert_eq!(
            seat.submit(Order {
                expected_revision: 0,
                ..AX
            }),
            Err(Error::StaleRevision)
        );
        assert_eq!(
            seat.submit(Order {
                target: Target {
                    number: "Stuarts",
                    ..AX.target
                },
                ..AX
            }),
            Err(Error::InvalidTarget)
        );
        assert_eq!(seat.submit(CW), Err(Error::InvalidTarget));
        assert_eq!(both(&mut r), open);
        r.seat("ax").unwrap().submit(AX).unwrap();
        let pending = both(&mut r);
        assert_eq!(pending[1], open[1]);
        assert_eq!(r.declare_origins(), Err(Error::WrongPhase));
        assert_eq!(r.settle(), Err(Error::MissingPlot));
        assert_eq!(r.seat("ax").unwrap().submit(AX), Err(Error::AlreadyPlotted));
        assert_eq!(
            r.seat("ax").unwrap().submit(Order {
                target: Target {
                    number: "2",
                    ..AX.target
                },
                ..AX
            }),
            Err(Error::AlreadyPlotted)
        );
        assert_eq!(both(&mut r), pending);
        r.seat("cw").unwrap().submit(CW).unwrap();
        assert_eq!(r.settle().unwrap()[0].target, AX.target);
        let settled = both(&mut r);
        assert_eq!(r.settle(), Err(Error::WrongPhase));
        assert_eq!(r.seat("cw").unwrap().submit(CW), Err(Error::StaleRevision));
        assert_eq!(
            r.seat("cw").unwrap().submit(Order {
                expected_revision: 2,
                ..CW
            }),
            Err(Error::WrongPhase)
        );
        assert_eq!(both(&mut r), settled);
    }

    #[test]
    fn reject_ambiguous_owner_and_unsupported_fire_setup() {
        let [a, b, c] = example();
        assert!(matches!(
            Referee::new("same", "same", a, b, c),
            Err(Error::InvalidSetup)
        ));
        let [mut a, b, c] = example();
        a.units[3].barrage_rating = Some(8);
        assert!(matches!(
            Referee::new("ax", "cw", a, b, c),
            Err(Error::InvalidSetup)
        ));
        let [a, b, mut c] = example();
        c.units.clear();
        assert!(matches!(
            Referee::new("ax", "cw", a, b, c),
            Err(Error::InvalidSetup)
        ));
    }
}
