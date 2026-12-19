//! Allocate readiness work at one on-map land facility during one maintenance
//! window. The host supplies the complete grounded roster, current level after
//! damage, eligible own SGSUs and authenticated air seat. Start with no work
//! allocated. Keep this state across orders in the same window.
//!
//! This reserves capacity only. It does not establish fuel, stores, ammunition,
//! repair/refit success, pilots or mission eligibility. Reserve planes may be
//! serviced without gaining a regular flight slot (§35.26). Excludes transfers,
//! visiting aircraft, US SGSUs, captured aircraft, off-map and water facilities,
//! damage during allocation, scenario placement and changes of window.
//! §§34–36, PDF pp. 51–54. September 1979 print p. 2 column 2 (§34.72)
//! distinguishes the SGSU location from the individual planes on the sheet.

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AirSeat {
    Axis,
    Commonwealth,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Nation {
    Italian,
    German,
    Commonwealth,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Period {
    From1940ThroughJune1941,
    JulyToDecember1941,
    Years1942To1943,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Facility {
    Airfield { level: u8 },
    LandingStrip { intact: bool },
    UpgradingStrip,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Class {
    Fighter,
    Bomber,
    Transport,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Aircraft {
    Fighter,
    FighterBomber,
    Bomber,
    DiveBomber,
    Transport,
    PureRecon,
    FlyingBoat,
}

impl Class {
    // §§34.21, 34.31, 34.4, 35.21. A secondary recon or transport
    // capability alone does not change the aircraft's class.
    fn accepts(self, kind: Aircraft) -> bool {
        matches!(
            (self, kind),
            (_, Aircraft::PureRecon)
                | (Self::Fighter, Aircraft::Fighter | Aircraft::FighterBomber)
                | (
                    Self::Bomber,
                    Aircraft::Bomber | Aircraft::DiveBomber | Aircraft::FighterBomber
                )
                | (Self::Transport, Aircraft::Transport)
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Slot {
    Ready,
    Reserve,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plane {
    pub id: String,
    pub nation: Nation,
    pub kind: Aircraft,
    pub slot: Slot,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Squadron {
    pub sgsu: String,
    pub nation: Nation,
    pub class: Class,
    pub planes: Vec<Plane>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Allocate {
    pub facility: String,
    pub sgsu: String,
    pub planes: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidId,
    DuplicateId,
    InvalidLevel,
    UnavailableDuringUpgrade,
    TooManySgsus,
    UnsupportedStripOccupancy,
    DisputedCommonwealthPeriod,
    WrongOwner,
    InvalidNationality,
    WrongClass,
    ReadyLimit,
    ReserveLimit,
    Unauthorized,
    WrongFacility,
    UnknownSgsu,
    EmptyOrder,
    UnassignedPlane,
    AlreadyAllocated,
    Destroyed,
    NoCapacity,
}

impl Nation {
    // §35.23 p. 105 Ready / Reserve. September print p. 2 col. 2
    // corrects initial British 15/5 to 12/4 and endorses the chart.
    // Isolate p. 53's July increase vs. the chart's 1940–41 row.
    fn limits(self, period: Period) -> Result<(usize, usize), Error> {
        match (self, period) {
            (Self::Italian, _) => Ok((9, 3)),
            (Self::German, _) => Ok((12, 4)),
            (Self::Commonwealth, Period::From1940ThroughJune1941) => Ok((12, 4)),
            (Self::Commonwealth, Period::JulyToDecember1941) => {
                Err(Error::DisputedCommonwealthPeriod)
            }
            (Self::Commonwealth, Period::Years1942To1943) => Ok((18, 6)),
        }
    }
}

impl Squadron {
    fn validate(&self, owner: AirSeat, period: Period) -> Result<(), Error> {
        if (self.nation == Nation::Commonwealth) != (owner == AirSeat::Commonwealth) {
            return Err(Error::WrongOwner);
        }
        let (ready, reserve) = self.nation.limits(period)?;
        let mut regular = 0;
        for plane in &self.planes {
            // §35.28 permits an entirely German complement under Italian
            // support. §35.23 limits still follow the squadron.
            if plane.nation != self.planes[0].nation
                || !(plane.nation == self.nation
                    || (self.nation == Nation::Italian && plane.nation == Nation::German))
            {
                return Err(Error::InvalidNationality);
            }
            if !self.class.accepts(plane.kind) {
                return Err(Error::WrongClass);
            }
            regular += usize::from(plane.slot == Slot::Ready);
        }
        if regular > ready {
            return Err(Error::ReadyLimit);
        }
        if self.planes.len() - regular > reserve {
            return Err(Error::ReserveLimit);
        }
        Ok(())
    }
}

/// Referee state. Each active SGSU occupies one level regardless of size.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Readiness {
    id: String,
    owner: AirSeat,
    level: usize,
    roster: Vec<Squadron>,
    active: BTreeSet<String>,
    allocated: BTreeSet<String>,
}

impl Readiness {
    pub fn new(
        id: String,
        owner: AirSeat,
        facility: Facility,
        period: Period,
        roster: Vec<Squadron>,
    ) -> Result<Self, Error> {
        // §§36.12–14 distinguish physical occupancy from usable levels.
        // §36.2 sets strip operating capacity to one. Extra idle SGSUs
        // there are outside this slice.
        let level = match facility {
            // At-press §24.79 bars all use during the upgrade.
            Facility::UpgradingStrip => return Err(Error::UnavailableDuringUpgrade),
            Facility::Airfield { level } if level > 6 => return Err(Error::InvalidLevel),
            Facility::Airfield { .. } if roster.len() > 6 => return Err(Error::TooManySgsus),
            Facility::Airfield { level } => usize::from(level),
            Facility::LandingStrip { .. } if roster.len() > 1 => {
                return Err(Error::UnsupportedStripOccupancy)
            }
            Facility::LandingStrip { intact } => usize::from(intact),
        };
        if id.trim().is_empty() {
            return Err(Error::InvalidId);
        }
        let mut units = BTreeSet::new();
        let mut planes = BTreeSet::new();
        for squadron in &roster {
            if squadron.sgsu.trim().is_empty()
                || squadron.planes.iter().any(|p| p.id.trim().is_empty())
            {
                return Err(Error::InvalidId);
            }
            if !units.insert(&squadron.sgsu)
                || squadron.planes.iter().any(|p| !planes.insert(&p.id))
            {
                return Err(Error::DuplicateId);
            }
            squadron.validate(owner, period)?;
        }
        Ok(Self {
            id,
            owner,
            level,
            roster,
            active: BTreeSet::new(),
            allocated: BTreeSet::new(),
        })
    }

    /// The host supplies the authenticated actor independently of the order.
    pub fn allocate(&mut self, actor: AirSeat, order: &Allocate) -> Result<(), Error> {
        if actor != self.owner {
            return Err(Error::Unauthorized);
        }
        if self.id != order.facility {
            return Err(Error::WrongFacility);
        }
        if self.level == 0 {
            return Err(Error::Destroyed);
        }
        let squadron = self
            .roster
            .iter()
            .find(|s| s.sgsu == order.sgsu)
            .ok_or(Error::UnknownSgsu)?;
        if order.planes.is_empty() {
            return Err(Error::EmptyOrder);
        }
        if !self.active.contains(&order.sgsu) && self.active.len() >= self.level {
            return Err(Error::NoCapacity);
        }
        let mut requested = BTreeSet::new();
        for id in &order.planes {
            if !squadron.planes.iter().any(|p| p.id == *id) {
                return Err(Error::UnassignedPlane);
            }
            if self.allocated.contains(id) || !requested.insert(id) {
                return Err(Error::AlreadyAllocated);
            }
        }
        self.active.insert(order.sgsu.clone());
        self.allocated.extend(requested.into_iter().cloned());
        Ok(())
    }

    /// Private to the owning air seat. IDs refer to the original roster slots.
    pub fn allocations(&self, actor: AirSeat) -> Result<&BTreeSet<String>, Error> {
        if actor != self.owner {
            return Err(Error::Unauthorized);
        }
        Ok(&self.allocated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use AirSeat::Axis;
    use Nation::*;
    use Period::*;

    fn unit(id: &str, nation: Nation, ready: usize, reserve: usize) -> Squadron {
        Squadron {
            sgsu: id.into(),
            nation,
            class: Class::Fighter,
            planes: (0..ready + reserve)
                .map(|i| Plane {
                    id: format!("{id}-{i}"),
                    nation,
                    kind: Aircraft::Fighter,
                    slot: if i < ready {
                        Slot::Ready
                    } else {
                        Slot::Reserve
                    },
                })
                .collect(),
        }
    }

    fn field(level: u8, count: usize) -> Result<Readiness, Error> {
        Readiness::new(
            "01".into(),
            Axis,
            Facility::Airfield { level },
            JulyToDecember1941,
            (0..count)
                .map(|i| unit(&i.to_string(), German, 2, 0))
                .collect(),
        )
    }

    fn order(id: &str, planes: &[&str]) -> Allocate {
        Allocate {
            facility: "01".into(),
            sgsu: id.into(),
            planes: planes.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn chart_35_23_each_slot_limit_and_full_allocation() {
        for (nation, period, ready, reserve) in [
            (Italian, JulyToDecember1941, 9, 3),
            (German, JulyToDecember1941, 12, 4),
            (Commonwealth, From1940ThroughJune1941, 12, 4),
            (Commonwealth, Years1942To1943, 18, 6),
        ] {
            let owner = if nation == Commonwealth {
                AirSeat::Commonwealth
            } else {
                Axis
            };
            let setup = |r, b| {
                Readiness::new(
                    "01".into(),
                    owner,
                    Facility::LandingStrip { intact: true },
                    period,
                    vec![unit("00", nation, r, b)],
                )
            };
            let mut state = setup(ready, reserve).unwrap();
            let mut all = order("00", &[]);
            all.planes = (0..ready + reserve).map(|i| format!("00-{i}")).collect();
            state.allocate(owner, &all).unwrap();
            assert_eq!(state.allocations(owner).unwrap().len(), ready + reserve);
            assert_eq!(setup(ready + 1, reserve - 1), Err(Error::ReadyLimit));
            assert_eq!(setup(ready - 1, reserve + 1), Err(Error::ReserveLimit));
            assert_eq!(setup(ready, reserve + 1), Err(Error::ReserveLimit));
        }
        assert_eq!(
            Commonwealth.limits(JulyToDecember1941),
            Err(Error::DisputedCommonwealthPeriod)
        );
    }

    #[test]
    fn class_matrix_34_and_35_21_including_reserves() {
        use Aircraft::*;
        for (class, allowed) in [
            (Class::Fighter, vec![Fighter, FighterBomber, PureRecon]),
            (
                Class::Bomber,
                vec![Bomber, DiveBomber, FighterBomber, PureRecon],
            ),
            (Class::Transport, vec![Transport, PureRecon]),
        ] {
            for kind in [
                Fighter,
                FighterBomber,
                Bomber,
                DiveBomber,
                Transport,
                PureRecon,
                FlyingBoat,
            ] {
                let mut s = unit("1", Italian, 1, 1);
                s.class = class;
                s.planes[0].kind = allowed[0];
                s.planes[1].kind = kind;
                assert_eq!(
                    s.validate(Axis, Years1942To1943),
                    if allowed.contains(&kind) {
                        Ok(())
                    } else {
                        Err(Error::WrongClass)
                    }
                );
            }
        }
    }

    #[test]
    fn italian_support_for_german_aircraft_35_28() {
        let mut s = unit("1", German, 9, 3);
        s.nation = Italian;
        assert_eq!(s.validate(Axis, Years1942To1943), Ok(()));
        s.planes[11].slot = Slot::Ready;
        assert_eq!(s.validate(Axis, Years1942To1943), Err(Error::ReadyLimit));
        s.planes[11].nation = Italian;
        assert_eq!(
            s.validate(Axis, Years1942To1943),
            Err(Error::InvalidNationality)
        );
        let mut reverse = unit("1", Italian, 1, 0);
        reverse.nation = German;
        assert_eq!(
            reverse.validate(Axis, Years1942To1943),
            Err(Error::InvalidNationality)
        );
        assert_eq!(
            unit("1", Commonwealth, 1, 0).validate(Axis, Years1942To1943),
            Err(Error::WrongOwner)
        );
    }

    #[test]
    fn damaged_airfield_36_14_six_present_three_operating_and_other_levels() {
        for level in 0..=6 {
            let mut state = field(level, 6).unwrap();
            for i in 0..6 {
                let before = state.clone();
                let result = state.allocate(Axis, &order(&i.to_string(), &[&format!("{i}-0")]));
                if i < level {
                    assert_eq!(result, Ok(()));
                } else {
                    assert_eq!(
                        result,
                        Err(if level == 0 {
                            Error::Destroyed
                        } else {
                            Error::NoCapacity
                        })
                    );
                    assert_eq!(state, before);
                }
            }
            if level > 0 {
                state.allocate(Axis, &order("0", &["0-1"])).unwrap();
                assert_eq!(state.active.len(), usize::from(level));
            }
        }
        assert_eq!(field(6, 7), Err(Error::TooManySgsus));
        assert_eq!(field(7, 1), Err(Error::InvalidLevel));
    }

    #[test]
    fn strip_36_2_destroyed_or_extra_occupancy() {
        assert_eq!(
            Readiness::new(
                "01".into(),
                Axis,
                Facility::UpgradingStrip,
                Years1942To1943,
                vec![unit("0", German, 1, 0)]
            ),
            Err(Error::UnavailableDuringUpgrade)
        );
        let setup = |intact, roster| {
            Readiness::new(
                "01".into(),
                Axis,
                Facility::LandingStrip { intact },
                Years1942To1943,
                roster,
            )
        };
        let mut strip = setup(false, vec![unit("0", German, 1, 0)]).unwrap();
        assert_eq!(
            strip.allocate(Axis, &order("0", &["0-0"])),
            Err(Error::Destroyed)
        );
        assert_eq!(
            setup(
                true,
                vec![unit("0", German, 1, 0), unit("1", Italian, 1, 0)]
            ),
            Err(Error::UnsupportedStripOccupancy)
        );
    }

    #[test]
    fn roster_identifiers_unique_even_across_squadrons() {
        let setup = |s| {
            Readiness::new(
                "01".into(),
                Axis,
                Facility::Airfield { level: 2 },
                Years1942To1943,
                vec![unit("0", German, 1, 0), s],
            )
        };
        let mut s = unit("1", Italian, 1, 0);
        s.planes[0].id = "0-0".into();
        assert_eq!(setup(s), Err(Error::DuplicateId));
        assert_eq!(setup(unit("0", German, 0, 0)), Err(Error::DuplicateId));
        assert_eq!(setup(unit(" ", German, 1, 0)), Err(Error::InvalidId));
    }

    #[test]
    fn atomic_rejection_privacy_and_split_order_replay() {
        let mut state = field(1, 2).unwrap();
        let all = order("0", &["0-0", "0-1"]);
        let mut wrong = all.clone();
        wrong.facility = "1".into();
        let other = AirSeat::Commonwealth;
        assert_eq!(state.allocations(other), Err(Error::Unauthorized));
        for (actor, request, error) in [
            (other, wrong.clone(), Error::Unauthorized),
            (Axis, wrong, Error::WrongFacility),
            (Axis, order("9", &["0-0"]), Error::UnknownSgsu),
            (Axis, order("0", &[]), Error::EmptyOrder),
            (Axis, order("0", &["0-0", "1-1"]), Error::UnassignedPlane),
            (Axis, order("0", &["0-0", "0-0"]), Error::AlreadyAllocated),
        ] {
            let before = state.clone();
            assert_eq!(state.allocate(actor, &request), Err(error));
            assert_eq!(state, before);
        }
        let mut replay = state.clone();
        state.allocate(Axis, &order("0", &["0-0"])).unwrap();
        let before = state.clone();
        assert_eq!(state.allocate(Axis, &all), Err(Error::AlreadyAllocated));
        assert_eq!(state, before);
        state.allocate(Axis, &order("0", &["0-1"])).unwrap();
        replay.allocate(Axis, &all).unwrap();
        assert_eq!(state, replay);
    }
}
