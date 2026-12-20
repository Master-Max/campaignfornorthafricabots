//! §64.3, GT1 before expenditure. Host-only certification, air ledger and
//! journal. Authenticate the owner separately and give clients only Seat.
//! §§60.34/44 provide whole real grants, never a fungible pool. §59.45
//! (September 110) truck loads are separate. No §36.17 land access ruling,
//! §54.12 revelation, expenditure, truck placement or control changes here.

use super::air_stocks::{self, AirStocks, Dump, Facility, Points};
use super::{Placement, Setup, Supply, SupplySite};
use crate::board::{CampaignBoard, Cell, Grid, UnverifiedFill};
use crate::Side;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Country {
    Libya,
    Egypt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Terrain {
    MajorCity,
    Village,
    Other,
}

/// Certification of a usable on-map land hex. Neither the atlas fill nor
/// the sheet letter establishes country, control or capacity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Site {
    pub hex: String,
    pub country: Country,
    pub control: Side,
    pub terrain: Terrain,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Facts {
    pub sites: Vec<Site>,
    /// Some certifies *all* additional Commonwealth unit locations relevant
    /// to §60.34, beyond Setup's fixed hexes. None withholds Axis placement.
    pub additional_commonwealth: Option<Vec<String>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    Real(String),
    Dummy,
    Air([u16; 4]),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub revision: usize,
    pub hex: String,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidFacts,
    Stale,
    /// Do not distinguish an enemy, an uncertified site or a failed range check.
    Unavailable,
    Capacity,
    InvalidAir,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Journal {
    pub facts: Facts,
    pub prior_air: Vec<(Side, air_stocks::Order)>,
    pub orders: Vec<(Side, Order)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View {
    pub side: Side,
    pub revision: usize,
    pub remaining_air: Points,
    pub dumps: BTreeMap<&'static str, Dump>,
    pub unlimited: Vec<&'static str>,
    /// Only unplaced grants, the Tripoli box and disputed Benghazi remain.
    pub separate: Vec<Supply>,
    pub real: BTreeMap<&'static str, &'static str>,
    pub dummies: Vec<&'static str>,
    pub dummies_left: usize,
    /// Only movable counter locations, sorted without owner IDs or order.
    /// Printed fixed sites and automatic facilities are already public.
    pub opposing_markers: Vec<&'static str>,
}

#[derive(Default)]
struct Deployment {
    real: BTreeMap<&'static str, &'static str>,
    dummies: Vec<&'static str>,
}

pub struct OpeningDumps {
    air: AirStocks,
    axis: Deployment,
    commonwealth: Deployment,
    sites: BTreeMap<&'static str, (Side, Terrain)>,
    journal: Journal,
}

pub struct Seat<'a> {
    air: air_stocks::Seat<'a>,
    own: &'a mut Deployment,
    opponent: &'a Deployment,
    sites: &'a BTreeMap<&'static str, (Side, Terrain)>,
    orders: &'a mut Vec<(Side, Order)>,
}

fn mainland(hex: &str) -> Result<&'static Cell, Error> {
    CampaignBoard::atlas()
        .resolve(hex)
        .ok()
        .filter(|cell| cell.grid == Grid::Mainland)
        .ok_or(Error::InvalidFacts)
}

// §60.34 counts physical hexes, not movement costs, terrain or sheet labels.
// Include the origin and the fourth ring. Shared centers enter only once.
fn exclusion(setup: &Setup, additional: &[String]) -> Result<BTreeSet<&'static str>, Error> {
    let mut seen = BTreeSet::new();
    for unit in setup.seat(Side::Commonwealth).owned() {
        if let Placement::Hex(hex) = unit.placement {
            seen.insert(hex);
        }
    }
    for hex in additional {
        seen.insert(mainland(hex)?.id);
    }
    let mut frontier = seen.clone();
    for _ in 0..4 {
        let mut next = BTreeSet::new();
        for hex in frontier {
            for (_, cell) in CampaignBoard::atlas().neighbors(hex).unwrap() {
                if seen.insert(cell.id) {
                    next.insert(cell.id);
                }
            }
        }
        frontier = next;
    }
    Ok(seen)
}

impl Facts {
    fn eligible(&self, setup: &Setup) -> Result<BTreeMap<&'static str, (Side, Terrain)>, Error> {
        let excluded = self
            .additional_commonwealth
            .as_deref()
            .map(|other| exclusion(setup, other))
            .transpose()?;
        let mut seen = BTreeSet::new();
        let mut sites = BTreeMap::new();
        for site in &self.sites {
            let cell = mainland(&site.hex)?;
            if !seen.insert(cell.id) {
                return Err(Error::InvalidFacts);
            }
            let on = |sheet: char| {
                cell.id.starts_with(sheet)
                    || cell
                        .alias
                        .is_some_and(|(alias, _)| alias.starts_with(sheet))
            };
            let eligible = match site.control {
                Side::Axis => {
                    site.country == Country::Libya
                        && on('C')
                        && excluded.as_ref().is_some_and(|set| !set.contains(cell.id))
                }
                Side::Commonwealth => site.country == Country::Egypt && (on('C') || on('D')),
            };
            if eligible && cell.unverified_fill != UnverifiedFill::Sea {
                sites.insert(cell.id, (site.control, site.terrain));
            }
        }
        Ok(sites)
    }
}

impl OpeningDumps {
    /// On malformed host input return the original ledger intact.
    pub fn opening(
        setup: &Setup,
        mut air: AirStocks,
        facts: Facts,
    ) -> Result<Self, (Error, Box<AirStocks>)> {
        let mut sites = match facts.eligible(setup) {
            Ok(sites) => sites,
            Err(error) => return Err((error, Box::new(air))),
        };
        // A certificate cannot reassign a printed fixed deployment, stock
        // or known enemy facility, even if the host mislabels the owner.
        for side in [Side::Axis, Side::Commonwealth] {
            let fixed = setup
                .seat(side)
                .owned()
                .filter_map(|unit| match unit.placement {
                    Placement::Hex(hex) => Some(hex),
                    _ => None,
                });
            for hex in fixed.chain(air.seat(side).view().dumps.keys().copied()) {
                if sites.get(hex).is_some_and(|&(owner, _)| owner != side) {
                    sites.remove(hex);
                }
            }
        }
        let journal = Journal {
            facts,
            prior_air: air.journal().to_vec(),
            orders: Vec::new(),
        };
        Ok(Self {
            air,
            axis: Deployment::default(),
            commonwealth: Deployment::default(),
            sites,
            journal,
        })
    }

    pub fn seat(&mut self, authenticated: Side) -> Seat<'_> {
        let (own, opponent) = match authenticated {
            Side::Axis => (&mut self.axis, &self.commonwealth),
            Side::Commonwealth => (&mut self.commonwealth, &self.axis),
        };
        Seat {
            air: self.air.seat(authenticated),
            own,
            opponent,
            sites: &self.sites,
            orders: &mut self.journal.orders,
        }
    }

    pub fn journal(&self) -> &Journal {
        &self.journal
    }

    pub fn replay(setup: &Setup, journal: &Journal) -> Result<Self, Error> {
        let air = AirStocks::replay(setup, &journal.prior_air).map_err(|_| Error::InvalidAir)?;
        let mut host = Self::opening(setup, air, journal.facts.clone()).map_err(|(e, _)| e)?;
        for (side, order) in &journal.orders {
            host.seat(*side).submit(order.clone())?;
        }
        Ok(host)
    }
}

// §60.5 p79 C-sheet strips outside AirStocks' confirmed allocation set.
// §59.53 still bars dummies even where ownership was previously unresolved.
// This does not extend the air allocation destinations (setup/axis-strips).
fn extra_strip(hex: &str) -> bool {
    matches!(
        hex,
        "C4108"
            | "C4020"
            | "C4414"
            | "C1014"
            | "C4419"
            | "C4218"
            | "C3618"
            | "C4021"
            | "C0127"
            | "C4119"
    )
}

// §54.13, chart printed §54.12 p109. Keep setup/matruh-stores even
// under a conflicting host classification. An existing excess cannot grow.
fn room(hex: &str, terrain: Terrain, points: Points) -> [u16; 4] {
    let capacity = match (hex, terrain) {
        ("D3714", _) | (_, Terrain::Village) => [2500u16, 8000, 3000, 1000],
        (_, Terrain::Other) => [1500, 5000, 1000, 1000],
        (_, Terrain::MajorCity) => [u16::MAX; 4],
    };
    std::array::from_fn(|i| capacity[i].saturating_sub(points[i].unwrap_or(0)))
}

impl Seat<'_> {
    pub fn view(&self) -> View {
        let base = self.air.view();
        let mut dumps = base.dumps.clone();
        let mut separate = Vec::new();
        // The consumed AirStocks is the sole source of air and fixed points.
        // Overlay each placed grant exactly once without another spendable copy.
        for &supply in &base.separate {
            if let SupplySite::MobileDump(id) = supply.site {
                if let Some(&hex) = self.own.real.get(id) {
                    let dump = dumps.entry(hex).or_insert(Dump {
                        facility: extra_strip(hex).then_some(Facility::LandingStrip),
                        points: [None; 4],
                    });
                    for (point, grant) in dump.points.iter_mut().zip(supply.points) {
                        if let Some(amount) = grant {
                            *point.get_or_insert(0) += amount;
                        }
                    }
                    continue;
                }
            }
            separate.push(supply);
        }
        let mut opposing_markers: Vec<_> = self
            .opponent
            .real
            .values()
            .chain(&self.opponent.dummies)
            .copied()
            .collect();
        opposing_markers.sort_unstable();
        let quota = if base.side == Side::Axis { 2 } else { 1 };
        View {
            side: base.side,
            revision: base.revision + self.own.real.len() + self.own.dummies.len(),
            remaining_air: base.remaining,
            dumps,
            unlimited: base.unlimited.clone(),
            separate,
            real: self.own.real.clone(),
            dummies: self.own.dummies.clone(),
            dummies_left: quota - self.own.dummies.len(),
            opposing_markers,
        }
    }

    /// Existing §59.52 allocation policy with the merged stock ceiling.
    pub fn air_limits(&self, hex: &str) -> Option<[u16; 4]> {
        let mut limits = self.air.view().limits(hex)?;
        if self.own.real.values().any(|&placed| placed == hex) {
            let (_, terrain) = self.sites[hex];
            let available = room(hex, terrain, self.view().dumps[hex].points);
            for (limit, free) in limits.iter_mut().zip(available) {
                *limit = (*limit).min(free);
            }
        }
        Some(limits)
    }

    pub fn submit(&mut self, order: Order) -> Result<(), Error> {
        let view = self.view();
        if order.revision != view.revision {
            return Err(Error::Stale);
        }
        let hex = mainland(&order.hex).map_err(|_| Error::Unavailable)?.id;
        match &order.action {
            Action::Air(points) => {
                let limits = self.air_limits(hex).ok_or(Error::Unavailable)?;
                if points.iter().zip(limits).any(|(&n, max)| n > max) {
                    return Err(Error::Capacity);
                }
                self.air
                    .allocate(air_stocks::Order {
                        revision: self.air.view().revision,
                        hex: hex.into(),
                        points: *points,
                    })
                    .map_err(|_| Error::InvalidAir)?;
            }
            action => {
                let &(_, terrain) = self
                    .sites
                    .get(hex)
                    .filter(|(owner, _)| *owner == view.side)
                    .ok_or(Error::Unavailable)?;
                let existing = view.dumps.get(hex);
                if let Action::Real(id) = action {
                    let (name, grant) = view
                        .separate
                        .iter()
                        .find_map(|pool| match pool.site {
                            SupplySite::MobileDump(name) if name == id => Some((name, pool.points)),
                            _ => None,
                        })
                        .ok_or(Error::Unavailable)?;
                    let free = room(hex, terrain, existing.map_or([None; 4], |dump| dump.points));
                    if grant
                        .into_iter()
                        .zip(free)
                        .any(|(n, max)| n.unwrap_or(0) > max)
                    {
                        return Err(Error::Capacity);
                    }
                    self.own.real.insert(name, hex);
                } else {
                    if view.dummies_left == 0
                        || extra_strip(hex)
                        || existing.is_some_and(|dump| dump.facility.is_some())
                    {
                        return Err(Error::Unavailable);
                    }
                    // §54.12 dummies remain separate empty counters. §59.53
                    // forbids sharing a facility, not an ordinary hex.
                    self.own.dummies.push(hex);
                }
            }
        }
        self.orders.push((view.side, order));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;
    use Side::*;
    use Terrain::*;

    // Certification here is a test input, not an atlas classification.
    fn site(hex: &str, control: Side, terrain: Terrain) -> Site {
        Site {
            hex: hex.into(),
            country: if control == Axis {
                Country::Libya
            } else {
                Country::Egypt
            },
            control,
            terrain,
        }
    }

    fn facts() -> Facts {
        Facts {
            sites: vec![
                site("C4507", Axis, Village),
                site("C4807", Axis, MajorCity),
                site("C4414", Axis, Village),
                site("C4413", Axis, Other),
                site("C4412", Axis, Other),
                site("C3918", Axis, Other),
                site("C3917", Axis, Other),
                site("C0716", Axis, Other),
                site("C4131", Commonwealth, Village),
                site("C3926", Commonwealth, Village),
                site("D3416", Commonwealth, Other),
                site("D3714", Commonwealth, Village),
                site("C3134", Commonwealth, Other),
                site("D3612", Commonwealth, Other),
            ],
            additional_commonwealth: Some(vec![]),
        }
    }

    fn host(facts: Facts) -> OpeningDumps {
        let setup = Setup::opening().unwrap();
        OpeningDumps::opening(&setup, AirStocks::opening(&setup), facts)
            .map_err(|(e, _)| e)
            .unwrap()
    }

    fn order(revision: usize, hex: &str, action: Action) -> Order {
        Order {
            revision,
            hex: hex.into(),
            action,
        }
    }

    fn reject(game: &mut OpeningDumps, side: Side, order: Order, error: Error) {
        let before = [Axis, Commonwealth].map(|s| game.seat(s).view());
        let history = game.journal().clone();
        assert_eq!(game.seat(side).submit(order), Err(error));
        assert_eq!([Axis, Commonwealth].map(|s| game.seat(s).view()), before);
        assert_eq!(game.journal(), &history);
    }

    #[test]
    fn full_grants_merge_with_actual_air_and_fixed_balances_and_replay() {
        let setup = Setup::opening().unwrap();
        let mut air = AirStocks::opening(&setup);
        air.seat(Axis)
            .allocate(air_stocks::Order {
                revision: 0,
                hex: "C4507".into(),
                points: [700, 350, 60, 25],
            })
            .unwrap();
        let mut game = OpeningDumps::opening(&setup, air, facts())
            .map_err(|(e, _)| e)
            .unwrap();
        for (side, cmd) in [
            (Axis, order(1, "C4507", Real("Dump 1".into()))),
            (Commonwealth, order(0, "C4131", Real("Dump I".into()))),
            (Axis, order(2, "C4412", Dummy)),
            (Commonwealth, order(1, "C4131", Air([200, 250, 50, 0]))),
            (Commonwealth, order(2, "C3134", Dummy)),
            (Axis, order(3, "C4807", Real("Dump 2".into()))),
            (Axis, order(4, "C4413", Dummy)),
            (Axis, order(5, "C4507", Air([500, 500, 40, 75]))),
        ] {
            game.seat(side).submit(cmd).unwrap();
        }
        let axis = game.seat(Axis).view();
        assert_eq!(
            axis.dumps["C4507"].points,
            [2200, 2350, 1600, 300].map(Some)
        );
        assert_eq!(
            axis.dumps["C4807"].points,
            [1200, 3500, 1500, 200].map(Some)
        );
        assert_eq!(axis.remaining_air, [Some(0); 4]);
        assert_eq!(axis.separate.len(), 2);
        assert_eq!(axis.dummies_left, 0);
        assert_eq!(axis.opposing_markers, ["C4131", "D3101"]);
        assert!(!axis.dumps.contains_key("C4412"));
        let cw = game.seat(Commonwealth).view();
        assert_eq!(
            cw.dumps["C4131"].points,
            [Some(950), Some(1500), Some(650), None]
        );
        assert_eq!(cw.remaining_air, [Some(0), Some(0), Some(0), None]);
        assert_eq!(cw.unlimited, ["Cairo", "Alexandria"]);
        assert!(cw.separate.is_empty());
        assert_eq!(cw.dummies_left, 0);
        assert_eq!(cw.opposing_markers, ["C4412", "C4413", "C4507", "C4807"]);
        let mut replay = OpeningDumps::replay(&setup, game.journal()).unwrap();
        assert_eq!(replay.seat(Axis).view(), axis);
        assert_eq!(replay.seat(Commonwealth).view(), cw);
        assert_eq!(replay.journal(), game.journal());
        let mut forged = game.journal().clone();
        forged.orders[0].1.revision = 0;
        assert!(matches!(
            OpeningDumps::replay(&setup, &forged),
            Err(Error::Stale)
        ));
        reject(
            &mut game,
            Axis,
            order(6, "C4413", Dummy),
            Error::Unavailable,
        );
        reject(
            &mut game,
            Commonwealth,
            order(3, "D3612", Dummy),
            Error::Unavailable,
        );
    }

    #[test]
    fn category_caps_before_and_after_air_and_matruh_exception_are_atomic() {
        let mut game = host(facts());
        reject(
            &mut game,
            Axis,
            order(0, "C4413", Real("Dump 1".into())),
            Error::Capacity,
        );
        // Other terrain: Dump 2 fills Stores exactly, C0716 already has 50.
        reject(
            &mut game,
            Axis,
            order(0, "C0716", Real("Dump 2".into())),
            Error::Capacity,
        );
        game.seat(Axis)
            .submit(order(0, "C4413", Real("Dump 2".into())))
            .unwrap();
        assert_eq!(
            game.seat(Axis).view().dumps["C4413"].points,
            [1000, 1500, 1000, 200].map(Some)
        );
        reject(
            &mut game,
            Axis,
            order(1, "C4507", Real("Dump 2".into())),
            Error::Unavailable,
        );
        reject(
            &mut game,
            Commonwealth,
            order(0, "D3714", Real("Dump I".into())),
            Error::Capacity,
        );
        reject(
            &mut game,
            Commonwealth,
            order(0, "D3714", Air([0, 0, 1, 0])),
            Error::Capacity,
        );
        assert_eq!(
            game.seat(Commonwealth).view().dumps["D3714"].points[2],
            Some(4000)
        );

        let mut game = host(facts());
        game.seat(Axis)
            .submit(order(0, "C4507", Real("Dump 1".into())))
            .unwrap();
        game.seat(Axis)
            .submit(order(1, "C4507", Real("Dump 2".into())))
            .unwrap();
        assert_eq!(
            game.seat(Axis).air_limits("C4507"),
            Some([500, 850, 100, 100])
        );
        reject(
            &mut game,
            Axis,
            order(2, "C4507", Air([501, 100, 0, 0])),
            Error::Capacity,
        );
        game.seat(Axis)
            .submit(order(2, "C4507", Air([500, 0, 0, 0])))
            .unwrap();
        assert_eq!(
            game.seat(Axis).view().dumps["C4507"].points,
            [2500, 3000, 2500, 400].map(Some)
        );
        let mut game = host(facts());
        game.seat(Axis)
            .submit(order(0, "C4507", Air([501, 0, 0, 0])))
            .unwrap();
        game.seat(Axis)
            .submit(order(1, "C4507", Real("Dump 2".into())))
            .unwrap();
        reject(
            &mut game,
            Axis,
            order(2, "C4507", Real("Dump 1".into())),
            Error::Capacity,
        );
    }

    #[test]
    fn range_uses_fixed_units_and_certified_extra_units_across_shared_centers() {
        let mut game = host(facts());
        for action in [Dummy, Real("Dump 2".into())] {
            // C3922 and C3520 exclude C3918. C3917 is five hexes away.
            reject(
                &mut game,
                Axis,
                order(0, "C3918", action),
                Error::Unavailable,
            );
        }
        game.seat(Axis).submit(order(0, "C3917", Dummy)).unwrap();
        let mut input = facts();
        input.additional_commonwealth = None;
        let mut game = host(input);
        reject(
            &mut game,
            Axis,
            order(0, "C4413", Dummy),
            Error::Unavailable,
        );
        game.seat(Commonwealth)
            .submit(order(0, "D3612", Dummy))
            .unwrap();

        let mut input = facts();
        input
            .sites
            .extend([site("C3105", Axis, Other), site("C3106", Axis, Other)]);
        input.additional_commonwealth = Some(vec!["B3134".into()]);
        let mut game = host(input);
        // B3134 and C3101 designate one center.
        reject(
            &mut game,
            Axis,
            order(0, "C3105", Dummy),
            Error::Unavailable,
        );
        game.seat(Axis).submit(order(0, "C3106", Dummy)).unwrap();
    }

    #[test]
    fn facilities_including_unallocated_strips_are_never_dummy_sites() {
        let mut game = host(facts());
        for (side, hex) in [
            (Axis, "C4507"),
            (Axis, "C4807"),
            (Axis, "C4414"),
            (Commonwealth, "C3926"),
            (Commonwealth, "D3416"),
            (Commonwealth, "D3714"),
        ] {
            reject(&mut game, side, order(0, hex, Dummy), Error::Unavailable);
        }
        game.seat(Axis)
            .submit(order(0, "C4414", Real("Dump 1".into())))
            .unwrap();
        assert_eq!(
            game.seat(Axis).view().dumps["C4414"].facility,
            Some(Facility::LandingStrip)
        );
        assert_eq!(game.seat(Axis).air_limits("C4414"), None);
        reject(
            &mut game,
            Axis,
            order(1, "C4807", Air([1, 0, 0, 0])),
            Error::Unavailable,
        );
        reject(
            &mut game,
            Axis,
            order(1, "C4507", Air([0; 4])),
            Error::InvalidAir,
        );
    }

    #[test]
    fn wrong_territory_sheet_grant_or_owner_never_authorizes_a_placement() {
        let mut input = facts();
        input.sites.extend([
            Site {
                country: Country::Egypt,
                ..site("C4411", Axis, Other)
            },
            Site {
                country: Country::Libya,
                ..site("C4410", Commonwealth, Other)
            },
            site("B5504", Axis, Village),
            site("D3516", Axis, Village),
            site("E3512", Commonwealth, Village),
            site("C4707", Commonwealth, Other),
            site("C4023", Commonwealth, Other),
        ]);
        let mut game = host(input);
        for (side, hex) in [
            (Axis, "C4411"),
            (Commonwealth, "C4410"),
            (Axis, "B5504"),
            (Axis, "D3516"),
            (Commonwealth, "E3512"),
            (Axis, "C4707"),
            (Commonwealth, "C4707"),
            (Commonwealth, "C4023"),
            (Axis, "D3612"),
            (Axis, "Tripoli"),
            (Axis, "bad"),
            (Commonwealth, "D3615"),
        ] {
            reject(&mut game, side, order(0, hex, Dummy), Error::Unavailable);
        }
        for id in ["Dump I", "Dump 3", "Tripoli", "AirFacilities"] {
            reject(
                &mut game,
                Axis,
                order(0, "C4507", Real(id.into())),
                Error::Unavailable,
            );
        }
        reject(&mut game, Axis, order(1, "C4413", Dummy), Error::Stale);
    }

    #[test]
    fn identical_visible_locations_hide_identity_air_splits_and_enemy_facts() {
        let mut a = host(facts());
        let mut other = facts();
        other.additional_commonwealth = Some(vec!["C0716".into()]);
        other.sites.pop();
        let mut b = host(other);
        a.seat(Axis)
            .submit(order(0, "C4413", Real("Dump 2".into())))
            .unwrap();
        b.seat(Axis).submit(order(0, "C4413", Dummy)).unwrap();
        b.seat(Axis)
            .submit(order(1, "C4507", Air([500, 0, 0, 0])))
            .unwrap();
        assert_ne!(a.seat(Axis).view(), b.seat(Axis).view());
        assert_eq!(a.seat(Commonwealth).view(), b.seat(Commonwealth).view());
    }

    #[test]
    fn duplicate_alias_or_bad_enemy_input_returns_the_original_air_ledger() {
        let setup = Setup::opening().unwrap();
        let mut air = AirStocks::opening(&setup);
        air.seat(Commonwealth)
            .allocate(air_stocks::Order {
                revision: 0,
                hex: "C4131".into(),
                points: [10, 0, 0, 0],
            })
            .unwrap();
        let before = air.seat(Commonwealth).view().clone();
        let mut input = facts();
        input.sites.push(site("D3101", Commonwealth, Other));
        let (e, mut air) = OpeningDumps::opening(&setup, air, input).err().unwrap();
        assert_eq!(e, Error::InvalidFacts);
        assert_eq!(air.seat(Commonwealth).view(), &before);
        let mut input = facts();
        input.additional_commonwealth = Some(vec!["Tripoli".into()]);
        let (e, mut air) = OpeningDumps::opening(&setup, *air, input).err().unwrap();
        assert_eq!(e, Error::InvalidFacts);
        assert_eq!(air.seat(Commonwealth).view(), &before);
        assert_eq!(air.journal().len(), 1);
    }
}
