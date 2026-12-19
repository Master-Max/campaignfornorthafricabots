//! One ordinary, independent, motorized combat unit during opposing G.1
//! (§5.2, pp.11–12; §§8.51–56, p.15). Keep one guard per unit for the
//! stage on the reviewed Clear patch (p.70 §8.37, no weather modifiers).
//! Bind the authenticated side, unit, game and turn outside this API.
//! Exclude intervening changes to location, size or Allowance outside this
//! guard. End the fixture on such a change, including external combat CP.
//! Only view, Choice and the submit result cross the seat boundary (§§3.61–62
//! addenda, p.45). Do not forward host eligibility diagnostics or event IDs.
//!
//! Host freezes phasing movement during an offer, supplies the live entry
//! facts on every call and stages fuel, breakdown, stacking and any external
//! ledgers with a copy of this guard. Commit together. No special movers,
//! detachments, changing CPA, stacked nonmotorized cases, or September §27.36
//! raider spotting. September §10.3 imposes no attack on the reacting side.

use crate::allowance::{Action, Allowance};
use crate::clock::{LandClock, Required, Stage, Work};
use crate::contact::{self, Control, Mode, Mover, Progress, Site, Vacancy};
use crate::protocol::{MAX_ID_BYTES, MAX_PATH_HEXES};
use crate::route::Board;
use crate::Side;

/// Current unit-specific marker, after §8.67 releases. Never inherit a
/// marker on entry (§8.68). Exclude Probes (§15.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    None,
    AssaultContact,
    Engaged,
}

/// First ordinary friendly departure when Phase and Segment start agree.
/// §§8.64–66,15.81: still-adjacent assault participants owe Contact even
/// without control. This does not create a ZOC for §10.24. Host handles
/// placement/release and the disputed §8.24 timing for later Segments.
pub fn departure(
    origin: Site,
    marker: Marker,
    vacancy: Vacancy,
    destination: Site,
) -> Result<contact::Step, contact::Error> {
    let mut step = contact::step(
        Mode::Movement(vacancy),
        Mover::Combat,
        Progress::Start {
            origin,
            engaged: marker == Marker::Engaged,
        },
        destination,
    )?;
    if marker == Marker::AssaultContact {
        step.break_off_cp = 2;
    }
    Ok(step)
}

/// Actual size, including any reduction to a shell (§8.54). Host rejects
/// uncertain equivalences before opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Company,
    Battalion,
    Brigade,
    Division,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assault {
    AnnouncedAgainstUnit,
    /// Host explicitly applies both conditions of §8.53(b).
    Unannounced,
    /// §8.53's Recce example omits the announcement. No default ruling.
    Unresolved,
}

/// Host certification of one actual phasing entry, never a static neighbor.
/// Sequence increases per entry across G.1 repeats. prior is the defender's
/// site immediately BEFORE entry (§8.53c), excluding the defender itself.
/// Report ambiguous pre-existing size protection separately from new pinning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub sequence: u64,
    pub clock_revision: u64,
    pub side: Side,
    pub hex: String,
    pub combat: bool,
    pub cpa: u16,
    pub size: Size,
    pub assault: Assault,
    pub prior: Site,
    pub disputed_prior_pin: bool,
    pub marker: Marker,
    pub in_combat: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenError {
    Timing,
    Pending,
    Stale,
    Ineligible,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub revision: u64,
    pub origin: String,
    pub allowance: Allowance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice<'a> {
    Decline,
    /// Origin followed by the entire proposed path. The protocol bound is
    /// a fixture limit, not a Reaction distance or remaining-CPA rule.
    React(&'a [&'a str]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    WrongSide,
    Expired,
    InvalidMove,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaction {
    owner: Side,
    stage: Stage,
    size: Size,
    hex: String,
    allowance: Allowance,
    last_entry: u64,
    revision: u64,
    pending: Option<Entry>,
}

impl Reaction {
    pub fn new(
        owner: Side,
        stage: Stage,
        size: Size,
        hex: &str,
        allowance: Allowance,
    ) -> Result<Self, OpenError> {
        if !Board::route_patch().contains(hex) || allowance.basic_cp() <= 10 {
            return Err(OpenError::Unsupported);
        }
        Ok(Self {
            owner,
            stage,
            size,
            hex: hex.to_owned(),
            allowance,
            last_entry: 0,
            revision: 0,
            pending: None,
        })
    }

    /// Trusted host only, including after closure.
    pub fn state(&self) -> (&str, Allowance) {
        (&self.hex, self.allowance)
    }

    fn eligible(&self, clock: &LandClock, entry: &Entry) -> Result<(), OpenError> {
        use OpenError::*;
        if clock.required() != Required::Host(Work::Movement)
            || clock.stage() != Some(self.stage)
            || clock.phasing() != Some(self.owner.other())
            || entry.side != self.owner.other()
            || entry.clock_revision != clock.revision()
        {
            return Err(Timing);
        }
        if !entry.combat
            || entry.in_combat
            || entry.marker == Marker::Engaged
            || self.allowance.disorganized()
        {
            return Err(Ineligible);
        }
        let board = Board::route_patch();
        if entry.cpa == 0 || !board.contains(&entry.hex) {
            return Err(Unsupported);
        }
        if board.edge_cost(&entry.hex, &self.hex).is_none() {
            return Err(Ineligible);
        }
        if entry.prior.enemy == Control::Controlled {
            if entry.disputed_prior_pin
                || entry.prior.occupancy == contact::Occupancy::FriendlyCombat
            {
                return Err(Unsupported);
            }
            return Err(Ineligible);
        }
        // §8.53(d) says "in combat", not explicitly Contact. Avoid deciding
        // whether post-assault Contact alone bars Reaction without a ZOC.
        if entry.marker == Marker::AssaultContact {
            return Err(Unsupported);
        }
        let protected = matches!(
            (entry.size, self.size),
            (Size::Company, Size::Brigade | Size::Division) | (Size::Battalion, Size::Division)
        );
        if !protected && entry.cpa.saturating_sub(self.allowance.basic_cp()) >= 6 {
            match entry.assault {
                Assault::AnnouncedAgainstUnit => return Err(Ineligible),
                Assault::Unresolved => return Err(Unsupported),
                Assault::Unannounced => (),
            }
        }
        Ok(())
    }

    /// Host opens once per qualifying entry. An unresolved offer blocks
    /// further entries. The owner sees only a local offer revision.
    pub fn open(&mut self, clock: &LandClock, entry: &Entry) -> Result<(), OpenError> {
        if self.pending.is_some() {
            return Err(OpenError::Pending);
        }
        if entry.sequence <= self.last_entry {
            return Err(OpenError::Stale);
        }
        self.eligible(clock, entry)?;
        // At most one revision per strictly increasing positive sequence.
        self.revision += 1;
        self.last_entry = entry.sequence;
        self.pending = Some(entry.clone());
        Ok(())
    }

    fn current(&self, clock: &LandClock, entry: &Entry) -> bool {
        self.pending.as_ref() == Some(entry) && self.eligible(clock, entry).is_ok()
    }

    /// Host retires a superseded offer. Its entry stays consumed.
    pub fn expire(&mut self, clock: &LandClock, live: Option<&Entry>) {
        if !live.is_some_and(|entry| self.current(clock, entry)) {
            self.pending = None;
        }
    }

    pub fn view(&self, clock: &LandClock, entry: &Entry, actor: Side) -> Option<Offer> {
        (actor == self.owner && self.current(clock, entry)).then(|| Offer {
            revision: self.revision,
            origin: self.hex.clone(),
            allowance: self.allowance,
        })
    }

    /// Host lookup, never supplied by the player. Evaluate each prefix
    /// against current facts without side effects. Return None for enemy
    /// occupation, unknown sites, or other disallowed movement. Return raw
    /// control even with friendly combat occupancy (§8.55 vs §10.26).
    /// Success returns half-CP spent (zero for decline).
    pub fn submit(
        &mut self,
        clock: &LandClock,
        entry: &Entry,
        actor: Side,
        revision: u64,
        choice: Choice<'_>,
        site: impl Fn(&[&str]) -> Option<Site>,
    ) -> Result<u32, Reject> {
        if actor != self.owner {
            return Err(Reject::WrongSide);
        }
        if revision != self.revision || !self.current(clock, entry) {
            return Err(Reject::Expired);
        }
        let before = self.allowance.spent_half_cp();
        if let Choice::React(path) = choice {
            if !(2..=MAX_PATH_HEXES).contains(&path.len())
                || path.iter().any(|id| id.len() > MAX_ID_BYTES)
                || path[0] != self.hex
            {
                return Err(Reject::InvalidMove);
            }
            let board = Board::route_patch();
            let mut progress = Progress::Start {
                origin: entry.prior,
                engaged: false,
            };
            let mut next = self.allowance;
            for i in 1..path.len() {
                let cost = board
                    .edge_cost(path[i - 1], path[i])
                    .ok_or(Reject::InvalidMove)?;
                if path[i] == entry.hex {
                    return Err(Reject::InvalidMove);
                }
                let destination = site(&path[..=i]).ok_or(Reject::InvalidMove)?;
                progress = contact::step(Mode::Reaction, Mover::Combat, progress, destination)
                    .map_err(|_| Reject::InvalidMove)?
                    .next;
                // §§8.17 (September 019), 8.52, 8.64: normal movement
                // expenditure per entry, no voluntary cap or Break Off.
                next = next
                    .spend(Action::ExemptMove, cost.into())
                    .map_err(|_| Reject::InvalidMove)?;
            }
            self.hex = path[path.len() - 1].to_owned();
            self.allowance = next;
        }
        self.pending = None;
        Ok(self.allowance.spent_half_cp() - before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::Decision;
    use crate::contact::Occupancy;
    use Side::*;

    const CLEAR: Site = Site {
        enemy: Control::Clear,
        occupancy: Occupancy::Empty,
    };
    const ZOC: Site = Site {
        enemy: Control::Controlled,
        ..CLEAR
    };

    fn movement(phasing: Side) -> LandClock {
        let mut c = LandClock::default();
        c.resolve_initiative(0, Axis).unwrap();
        advance(&mut c, phasing);
        c
    }

    fn advance(c: &mut LandClock, phasing: Side) {
        loop {
            let r = c.revision();
            match c.required() {
                Required::Host(Work::Movement) if c.phasing() == Some(phasing) => break,
                Required::Host(w) => c.complete(r, w).unwrap(),
                Required::ChooseOrder(s) => c.decide(r, s, Decision::First).unwrap(),
                Required::ChooseCycle(s) => c
                    .decide(
                        r,
                        s,
                        if s == phasing {
                            Decision::Repeat
                        } else {
                            Decision::Finish
                        },
                    )
                    .unwrap(),
                _ => panic!("expected movement"),
            }
        }
    }

    fn unit(owner: Side, size: Size) -> Reaction {
        Reaction::new(
            owner,
            Stage::First,
            size,
            "B1220",
            Allowance::new(1, 20, 0).unwrap(),
        )
        .unwrap()
    }

    fn entry(c: &LandClock) -> Entry {
        Entry {
            sequence: 41,
            clock_revision: c.revision(),
            side: c.phasing().unwrap(),
            hex: "B1219".into(),
            combat: true,
            cpa: 25,
            size: Size::Battalion,
            assault: Assault::AnnouncedAgainstUnit,
            prior: CLEAR,
            disputed_prior_pin: false,
            marker: Marker::None,
            in_combat: false,
        }
    }

    #[test]
    fn opposing_only_both_halves_and_private_offers() {
        for mover in [Axis, Commonwealth] {
            let c = movement(mover);
            let e = entry(&c);
            assert_eq!(
                unit(mover, Size::Brigade).open(&c, &e),
                Err(OpenError::Timing)
            );
            let mut g = unit(mover.other(), Size::Brigade);
            g.open(&c, &e).unwrap();
            let before = g.clone();
            assert_eq!(g.view(&c, &e, mover), None);
            assert_eq!(
                g.submit(&c, &e, mover, 1, Choice::Decline, |_| panic!()),
                Err(Reject::WrongSide)
            );
            assert_eq!(g, before);
            let mut hidden = e.clone();
            hidden.cpa = 11;
            hidden.sequence = 90;
            let mut other = unit(mover.other(), Size::Brigade);
            other.open(&c, &hidden).unwrap();
            let offer = g.view(&c, &e, mover.other()).unwrap();
            assert_eq!(offer.revision, 1);
            assert_eq!(other.view(&c, &hidden, mover.other()), Some(offer));
        }
    }

    #[test]
    fn stale_facts_and_clock_cannot_be_used_even_on_repeat() {
        let mut c = movement(Axis);
        let mut e = entry(&c);
        let mut g = unit(Commonwealth, Size::Brigade);
        g.open(&c, &e).unwrap();
        let before = g.clone();
        e.cpa += 1;
        assert_eq!(g.view(&c, &e, Commonwealth), None);
        assert_eq!(
            g.submit(&c, &e, Commonwealth, 1, Choice::Decline, |_| panic!()),
            Err(Reject::Expired)
        );
        assert_eq!(g, before);
        e.cpa -= 1;
        c.complete(c.revision(), Work::Movement).unwrap();
        assert_eq!(g.view(&c, &e, Commonwealth), None);
        g.expire(&c, Some(&e));
        e.sequence += 1;
        e.clock_revision = c.revision();
        assert_eq!(g.open(&c, &e), Err(OpenError::Timing));
        advance(&mut c, Axis);
        assert_eq!(c.cycle(), Some(2));
        assert_eq!(g.open(&c, &e), Err(OpenError::Timing));
        e.clock_revision = c.revision();
        g.open(&c, &e).unwrap();
        assert_eq!(
            g.submit(&c, &e, Commonwealth, 1, Choice::Decline, |_| panic!()),
            Err(Reject::Expired)
        );
        assert_eq!(
            g.submit(&c, &e, Commonwealth, 2, Choice::Decline, |_| panic!()),
            Ok(0)
        );
    }

    #[test]
    fn eligibility_and_size_boundaries() {
        use OpenError::*;
        use Size::*;
        let c = movement(Axis);
        let mut e = entry(&c);
        let check = |size, e: &Entry| unit(Commonwealth, size).open(&c, e);
        assert_eq!(check(Brigade, &e), Ok(())); // 25 - 20 = 5
        e.cpa = 26;
        assert_eq!(check(Brigade, &e), Err(Ineligible));
        assert_eq!(check(Division, &e), Ok(()));
        e.size = Company;
        assert_eq!(check(Brigade, &e), Ok(()));
        assert_eq!(check(Division, &e), Ok(()));
        assert_eq!(check(Battalion, &e), Err(Ineligible));
        e.assault = Assault::Unresolved;
        assert_eq!(check(Battalion, &e), Err(Unsupported));
        e.assault = Assault::Unannounced;
        assert_eq!(check(Battalion, &e), Ok(()));
        for bad in [
            Entry {
                combat: false,
                ..e.clone()
            },
            Entry {
                in_combat: true,
                ..e.clone()
            },
            Entry {
                marker: Marker::Engaged,
                ..e.clone()
            },
            Entry {
                prior: ZOC,
                ..e.clone()
            },
            Entry {
                hex: "B1222".into(),
                ..e.clone()
            },
        ] {
            assert_eq!(check(Battalion, &bad), Err(Ineligible));
        }
        assert_eq!(
            check(
                Division,
                &Entry {
                    prior: ZOC,
                    disputed_prior_pin: true,
                    ..e.clone()
                }
            ),
            Err(Unsupported)
        );
        assert_eq!(
            check(
                Battalion,
                &Entry {
                    marker: Marker::AssaultContact,
                    ..e.clone()
                }
            ),
            Err(Unsupported)
        );
        let mut g = unit(Commonwealth, Battalion);
        g.allowance = Allowance::new(1, 20, -26).unwrap();
        assert_eq!(g.open(&c, &e), Err(Ineligible));
        assert_eq!(
            Reaction::new(
                Commonwealth,
                Stage::First,
                Battalion,
                "B1220",
                Allowance::new(1, 10, 0).unwrap()
            ),
            Err(Unsupported)
        );
    }

    #[test]
    fn atomic_route_then_new_entry_can_move_or_decline() {
        let c = movement(Axis);
        let mut e = entry(&c);
        let mut g = unit(Commonwealth, Size::Brigade);
        g.open(&c, &e).unwrap();
        let before = g.clone();
        assert_eq!(g.open(&c, &e), Err(OpenError::Pending));
        for path in [
            &["B1220"][..],
            &["B1221", "B1222"],
            &["B1220", "B1222"],
            &["B1220", "B1219"],
        ] {
            assert_eq!(
                g.submit(&c, &e, Commonwealth, 1, Choice::React(path), |_| Some(
                    CLEAR
                )),
                Err(Reject::InvalidMove)
            );
            assert_eq!(g, before);
        }
        let order = Choice::React(&["B1220", "B1221", "B1222"]);
        for last in [
            None,
            Some(ZOC),
            Some(Site {
                occupancy: Occupancy::FriendlyCombat,
                ..ZOC
            }),
        ] {
            assert_eq!(
                g.submit(&c, &e, Commonwealth, 1, order, |prefix| {
                    if prefix.len() == 3 {
                        last
                    } else {
                        Some(CLEAR)
                    }
                }),
                Err(Reject::InvalidMove)
            );
            assert_eq!(g, before);
        }
        assert_eq!(
            g.submit(&c, &e, Commonwealth, 1, order, |_| Some(CLEAR)),
            Ok(8)
        );
        assert_eq!(g.state().0, "B1222");
        assert_eq!(g.view(&c, &e, Commonwealth), None);
        assert_eq!(
            g.submit(&c, &e, Commonwealth, 1, order, |_| panic!()),
            Err(Reject::Expired)
        );
        assert_eq!(g.open(&c, &e), Err(OpenError::Stale));
        e.sequence += 1;
        e.hex = "B1221".into();
        g.open(&c, &e).unwrap();
        assert_eq!(
            g.submit(&c, &e, Commonwealth, 2, Choice::Decline, |_| panic!()),
            Ok(0)
        );
        assert_eq!(g.open(&c, &e), Err(OpenError::Stale));
        e.sequence += 1;
        e.hex = "B1122".into();
        g.open(&c, &e).unwrap();
        assert_eq!(
            g.submit(
                &c,
                &e,
                Commonwealth,
                3,
                Choice::React(&["B1222", "B1223"]),
                |_| Some(CLEAR)
            ),
            Ok(4)
        );
        assert_eq!(g.state().1.spent_half_cp(), 12);
    }

    #[test]
    fn crossing_disorganization_prevents_next_entry_without_partial_debit() {
        let c = movement(Axis);
        let e = entry(&c);
        let mut g = unit(Commonwealth, Size::Brigade);
        g.allowance = Allowance::new(1, 20, -24)
            .unwrap()
            .spend(Action::ExemptMove, 40)
            .unwrap();
        g.open(&c, &e).unwrap();
        let before = g.clone();
        assert_eq!(
            g.submit(
                &c,
                &e,
                Commonwealth,
                1,
                Choice::React(&["B1220", "B1221", "B1222"]),
                |_| Some(CLEAR)
            ),
            Err(Reject::InvalidMove)
        );
        assert_eq!(g, before);
        assert_eq!(
            g.submit(
                &c,
                &e,
                Commonwealth,
                1,
                Choice::React(&["B1220", "B1221"]),
                |_| Some(CLEAR)
            ),
            Ok(4)
        );
        assert_eq!(g.state().1.cohesion(), -26);
    }

    #[test]
    fn assault_markers_charge_once_and_do_not_create_control() {
        for (marker, cost) in [
            (Marker::None, 0),
            (Marker::AssaultContact, 2),
            (Marker::Engaged, 4),
        ] {
            let step = departure(CLEAR, marker, Vacancy::None, ZOC).unwrap();
            assert_eq!(step.break_off_cp, cost);
            assert_eq!(step.next, Progress::Stopped);
        }
        assert_eq!(
            departure(ZOC, Marker::AssaultContact, Vacancy::None, CLEAR)
                .unwrap()
                .break_off_cp,
            2
        );
        assert_eq!(
            departure(ZOC, Marker::AssaultContact, Vacancy::None, ZOC),
            Err(contact::Error::DirectTransfer)
        );
    }
}
