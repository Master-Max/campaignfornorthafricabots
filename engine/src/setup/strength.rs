//! §64.3, GT1 Stage 1 at C3721 only. The finalized §59.42 split stays
//! fixed. One private §59.45 order gives every point a duty, including
//! empty trucks (§8.95). No supply loads (September 110), transfers,
//! regrouping, movement permission, actual fuel stocks or fuel billing.

use super::first_line::{FirstLineLedger, Points};
use super::{Placement, Setup};
use crate::{equipment::Mark, fuel, trucks::Truck, Side};

const RNF_TOE: u16 = 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Class {
    MachineGunInfantry,
    MobileAntiTankTwoPounder {
        fuel_rate: u32,
        /// §49.14, for the actual six points together.
        fuel_capacity: u32,
        bar: Mark,
        subject_to_breakdown: bool,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Battalion {
    /// Sole candidate on sheet 7. Physical counter matches are provisional.
    pub front: &'static str,
    pub formation: Option<&'static str>,
    pub code: &'static str,
    pub class: Class,
    pub toe: u16,
    pub maximum: u16,
    pub morale: i8,
    pub basic_cpa: u16,
    pub assigned: Points,
    /// Absent until the owner specifies duties. No assumed motorization.
    pub travel: Option<Travel>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Travel {
    pub motorized: bool,
    pub cpa: u16,
    pub carrying: Points,
    pub empty: Points,
}

/// §§8.98, 53.11, 53.22 and §54.2 p109. Even empty trucks accompany
/// their parent with these basic allowances, never the convoy extension.
pub fn first_line_cpa(size: Truck) -> u16 {
    match size {
        Truck::Light => 25,
        Truck::Medium | Truck::Heavy => 20,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Duty {
    Empty,
    /// Only RNF's points can carry it. Every other point stays empty
    /// with its original recipient, including all of 3 RHA's points.
    CarryRnf(Points),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub rnf: Battalion,
    pub rha: Battalion,
}

impl View {
    /// Preview RNF for each available order. §§6.17, 8.91–95 and §54.2 †
    /// pair two Lights per TOE. No partial carriage or surplus claims.
    pub fn choices(&self) -> impl Iterator<Item = (Duty, Travel)> + '_ {
        let assigned = self.rnf.assigned;
        let walking = Travel {
            motorized: false,
            cpa: self.rnf.basic_cpa,
            carrying: Points::default(),
            empty: assigned,
        };
        // Five Lights cannot carry the unit. Every feasible combination
        // has at least one Medium. Apply the slowest carried TOE's CPA
        // to a mixed unit (§§4.46, 6.17, 8.95).
        let motorized = (1..=RNF_TOE).filter_map(move |medium| {
            let light = (RNF_TOE - medium) * 2;
            let empty = Points {
                light: assigned.light.checked_sub(light)?,
                medium: assigned.medium.checked_sub(medium)?,
                heavy: 0,
            };
            let carrying = Points {
                light,
                medium,
                heavy: 0,
            };
            let travel = Travel {
                motorized: true,
                cpa: first_line_cpa(Truck::Medium),
                carrying,
                empty,
            };
            Some((Duty::CarryRnf(carrying), travel))
        });
        std::iter::once((Duty::Empty, walking))
            .chain(motorized)
            .filter(|_| self.rnf.travel.is_none())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Unavailable,
    Incomplete,
    InvalidDuty,
    Finalized,
}

pub struct OpeningStrength {
    view: View,
    journal: Vec<(Side, Duty)>,
}

pub struct Seat<'a>(&'a mut OpeningStrength);

impl OpeningStrength {
    pub fn opening(setup: &Setup, ledger: &FirstLineLedger) -> Result<Self, Error> {
        let split = ledger.completed().ok_or(Error::Incomplete)?;
        let owner = setup.seat(Side::Commonwealth);
        let grant = split.grant;
        if grant.location != Placement::Hex("C3721")
            || (grant.light, grant.medium, grant.heavy) != (5, 5, 0)
            || !owner.first_line().any(|p| *p == grant)
        {
            return Err(Error::Unavailable);
        }

        // §60.41 p78, corrected OA pp122 (note f) and 117. An OA
        // assignment is distinct from attachment (§3.1 addendum).
        let resolve = |front, name, label, formation, toe, source| {
            let r = owner.find(front).map_err(|_| Error::Unavailable)?;
            if r.name != name
                || r.label != Some(label)
                || r.faction != "British"
                || r.arrives != "D"
                || r.placement != grant.location
                || r.attached_to.is_some()
                || r.formation != formation
                || r.toe != Some(toe)
                || r.source != source
            {
                return Err(Error::Unavailable);
            }
            let assigned = *split.assigned.get(front).ok_or(Error::Unavailable)?;
            Ok((r, assigned))
        };
        let (inf, infantry_trucks) = resolve(
            "s07-r06-c15",
            "1st Royal Northumberland Fusiliers",
            "1 RNF",
            None,
            "N",
            "60.41+p122",
        )?;
        let (guns, gun_trucks) = resolve(
            "s07-r04-c08",
            "3rd RHA",
            "3 RHA",
            Some("7Spt/7"),
            "6 x 2-pounders",
            "60.41+p117",
        )?;

        // OA key p116 and ID chart p133: N takes the maximum, while
        // weapon counts are explicit. §6.14 illustrates walking at 8.
        let rnf = Battalion {
            front: inf.front().ok_or(Error::Unavailable)?,
            formation: inf.formation,
            code: "u",
            class: Class::MachineGunInfantry,
            toe: RNF_TOE,
            maximum: RNF_TOE,
            morale: 1,
            basic_cpa: 8,
            assigned: infantry_trucks,
            travel: None,
        };
        // §§4.46–47 p138, 8.94 and 21.11 with addendum. Mobile,
        // non-self-propelled guns need no further motorizing trucks.
        let (toe, basic_cpa, fuel_rate) = (6, 15, 1);
        let rha = Battalion {
            front: guns.front().ok_or(Error::Unavailable)?,
            formation: guns.formation,
            code: "aa",
            class: Class::MobileAntiTankTwoPounder {
                fuel_rate,
                fuel_capacity: fuel::capacity(basic_cpa.into(), fuel_rate, toe.into())
                    .map_err(|_| Error::Unavailable)?,
                bar: Mark::Dash,
                subject_to_breakdown: false,
            },
            toe,
            maximum: 8,
            morale: 2,
            basic_cpa,
            assigned: gun_trucks,
            travel: None,
        };
        Ok(Self {
            view: View { rnf, rha },
            journal: vec![],
        })
    }

    /// Host-authenticated owner only (§§3.61–62 addenda).
    pub fn seat(&mut self, authenticated: Side) -> Result<Seat<'_>, Error> {
        if authenticated != Side::Commonwealth {
            return Err(Error::Unavailable);
        }
        Ok(Seat(self))
    }

    pub fn completed(&self) -> Option<&View> {
        self.view.rnf.travel.map(|_| &self.view)
    }

    pub fn journal(&self) -> &[(Side, Duty)] {
        &self.journal
    }

    pub fn replay(
        setup: &Setup,
        ledger: &FirstLineLedger,
        journal: &[(Side, Duty)],
    ) -> Result<Self, Error> {
        let mut state = Self::opening(setup, ledger)?;
        for &(side, duty) in journal {
            state.seat(side)?.submit(duty)?;
        }
        Ok(state)
    }
}

impl Seat<'_> {
    pub fn view(&self) -> &View {
        &self.0.view
    }

    pub fn submit(&mut self, duty: Duty) -> Result<(), Error> {
        if self.0.completed().is_some() {
            return Err(Error::Finalized);
        }
        let (_, travel) = self
            .view()
            .choices()
            .find(|&(choice, _)| choice == duty)
            .ok_or(Error::InvalidDuty)?;
        let view = &mut self.0.view;
        view.rnf.travel = Some(travel);
        view.rha.travel = Some(Travel {
            motorized: true,
            cpa: view.rha.basic_cpa,
            carrying: Points::default(),
            empty: view.rha.assigned,
        });
        self.0.journal.push((Side::Commonwealth, duty));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::first_line::{Action, Order, Share};
    use super::*;
    use Duty::{CarryRnf, Empty};
    use Side::{Axis, Commonwealth};

    const RNF: &str = "s07-r06-c15";
    const RHA: &str = "s07-r04-c08";

    fn points(light: u16, medium: u16) -> Points {
        Points {
            light,
            medium,
            heavy: 0,
        }
    }

    fn split(setup: &Setup, light: u16, medium: u16) -> FirstLineLedger {
        let mut ledger = FirstLineLedger::opening(setup).unwrap();
        let shares = [
            (RNF, points(light, medium)),
            (RHA, points(5 - light, 5 - medium)),
        ]
        .into_iter()
        .filter(|(_, p)| *p != Points::default())
        .map(|(front, points)| Share {
            front: front.into(),
            points,
        })
        .collect();
        for (revision, action) in [Action::Assign(shares), Action::Finalize]
            .into_iter()
            .enumerate()
        {
            ledger
                .seat(Commonwealth)
                .unwrap()
                .submit(Order {
                    revision,
                    hex: "C3721".into(),
                    action,
                })
                .unwrap();
        }
        ledger
    }

    #[test]
    fn corrected_opening_profiles_require_final_assignment_and_owner_duty() {
        let setup = Setup::opening().unwrap();
        let ledger = split(&setup, 5, 5);
        let draft = FirstLineLedger::replay(&setup, &ledger.journal()[..1]).unwrap();
        assert!(matches!(
            OpeningStrength::opening(&setup, &draft),
            Err(Error::Incomplete)
        ));
        let mut state = OpeningStrength::opening(&setup, &ledger).unwrap();
        assert!(state.completed().is_none());
        assert!(matches!(state.seat(Axis), Err(Error::Unavailable)));
        let mut owner = state.seat(Commonwealth).unwrap();
        let View { rnf, rha } = *owner.view();
        assert_eq!(
            (rnf.front, rnf.code, rnf.formation, rnf.travel),
            (RNF, "u", None, None)
        );
        assert_eq!(
            (rnf.toe, rnf.maximum, rnf.morale, rnf.basic_cpa),
            (3, 3, 1, 8)
        );
        assert_eq!(rnf.class, Class::MachineGunInfantry);
        assert_eq!(
            (rha.front, rha.code, rha.formation, rha.travel),
            (RHA, "aa", Some("7Spt/7"), None)
        );
        assert_eq!(
            (rha.toe, rha.maximum, rha.morale, rha.basic_cpa),
            (6, 8, 2, 15)
        );
        assert_eq!(
            rha.class,
            Class::MobileAntiTankTwoPounder {
                fuel_rate: 1,
                fuel_capacity: 18,
                bar: Mark::Dash,
                subject_to_breakdown: false,
            }
        );
        assert_eq!(first_line_cpa(Truck::Light), 25);
        assert_eq!(first_line_cpa(Truck::Medium), 20);
        owner.submit(CarryRnf(points(0, 3))).unwrap();
        assert!(matches!(state.seat(Axis), Err(Error::Unavailable)));
        assert_eq!(
            state.completed().unwrap().rnf.travel.unwrap().empty,
            points(5, 2)
        );
    }

    #[test]
    fn every_split_preserves_each_parents_empty_trucks_and_replays() {
        let setup = Setup::opening().unwrap();
        for l in 0..=5 {
            for m in 0..=5 {
                let ledger = split(&setup, l, m);
                let initial = OpeningStrength::opening(&setup, &ledger).unwrap();
                let mut expected = vec![Empty];
                for (light, medium) in [(4, 1), (2, 2), (0, 3)] {
                    if light <= l && medium <= m {
                        expected.push(CarryRnf(points(light, medium)));
                    }
                }
                assert_eq!(
                    initial.view.choices().map(|p| p.0).collect::<Vec<_>>(),
                    expected
                );
                for (duty, preview) in initial.view.choices() {
                    let mut state = OpeningStrength::opening(&setup, &ledger).unwrap();
                    state.seat(Commonwealth).unwrap().submit(duty).unwrap();
                    let done = state.completed().unwrap();
                    assert!(done.choices().next().is_none());
                    let inf = done.rnf.travel.unwrap();
                    assert_eq!(inf, preview);
                    assert_eq!(done.rnf.assigned, points(l, m));
                    let carried = match duty {
                        Empty => Points::default(),
                        CarryRnf(p) => p,
                    };
                    assert_eq!(inf.carrying, carried);
                    assert_eq!(inf.empty, points(l - carried.light, m - carried.medium));
                    assert_eq!(
                        (inf.motorized, inf.cpa),
                        if duty == Empty {
                            (false, 8)
                        } else {
                            (true, 20)
                        }
                    );
                    assert_eq!(done.rha.assigned, points(5 - l, 5 - m));
                    assert_eq!(
                        done.rha.travel,
                        Some(Travel {
                            motorized: true,
                            cpa: 15,
                            carrying: Points::default(),
                            empty: done.rha.assigned,
                        })
                    );
                    let replayed = FirstLineLedger::replay(&setup, ledger.journal()).unwrap();
                    let replay =
                        OpeningStrength::replay(&setup, &replayed, state.journal()).unwrap();
                    assert_eq!(replay.completed(), Some(done));
                    assert_eq!(replay.journal(), &[(Commonwealth, duty)]);
                }
            }
        }
    }

    #[test]
    fn no_partial_surplus_foreign_or_repeat_duties() {
        let setup = Setup::opening().unwrap();
        let ledger = split(&setup, 5, 0);
        let mut state = OpeningStrength::opening(&setup, &ledger).unwrap();
        let before = state.view;
        for amount in [
            points(5, 0),
            points(6, 0),
            points(0, 3),
            points(4, 1),
            Points::default(),
            Points {
                heavy: 1,
                ..points(4, 0)
            },
            points(u16::MAX, u16::MAX),
        ] {
            assert_eq!(
                state.seat(Commonwealth).unwrap().submit(CarryRnf(amount)),
                Err(Error::InvalidDuty)
            );
            assert_eq!(state.view, before);
            assert!(state.journal().is_empty());
        }
        state.seat(Commonwealth).unwrap().submit(Empty).unwrap();
        let done = state.view;
        assert_eq!(
            state.seat(Commonwealth).unwrap().submit(Empty),
            Err(Error::Finalized)
        );
        assert_eq!(state.view, done);
        assert_eq!(state.journal(), &[(Commonwealth, Empty)]);
        assert!(matches!(
            OpeningStrength::replay(&setup, &ledger, &[(Axis, Empty)]),
            Err(Error::Unavailable)
        ));
        let full = split(&setup, 5, 5);
        for amount in [points(5, 1), points(0, 4), points(1, 2), points(2, 1)] {
            assert!(matches!(
                OpeningStrength::replay(&setup, &full, &[(Commonwealth, CarryRnf(amount))]),
                Err(Error::InvalidDuty)
            ));
        }
    }

    #[test]
    fn incompatible_records_cannot_inherit_profiles() {
        for change in 0..5 {
            let mut setup = Setup::opening().unwrap();
            let ledger = split(&setup, 0, 0);
            let front = if change <= 1 { RNF } else { RHA };
            let r = setup
                .records
                .iter_mut()
                .find(|r| r.front() == Some(front))
                .unwrap();
            match change {
                0 => r.toe = None,
                1 => r.source = "60.41+p117",
                2 => r.toe = Some("8 x 2-pounders"),
                3 => r.formation = None,
                _ => r.candidates.clear(),
            }
            assert!(matches!(
                OpeningStrength::opening(&setup, &ledger),
                Err(Error::Unavailable)
            ));
        }
    }
}
