//! Private, single-friendly-hex snapshots under §§9.1–9.4 (PDF 16–17, 97)
//! and §8.37 (70). Never expose counts/errors to opponents (§3.62 addendum).
//!
//! The host supplies the complete simultaneous occupancy, each independent
//! counter once, including the mover. Collapse assigned AND attached children
//! with their present parent (§9.21), keep detached counters separate. Trust
//! corrected counter identities/values (including p.46 4B, 4D, 7C), TOE,
//! assignment, site, free AA choice and actual route occupancy. Use Unsupported
//! for ambiguous parentage, exceptional HQs, special scenarios or other cases
//! outside these types. No map, roster, attachment or order-history validation.
//!
//! A successful check confers no battle participation, ZOC, movement permission
//! or permission to bypass prohibited terrain. In particular §8.37 note 2's
//! salt-marsh combat restriction is independent. The host must check every
//! relevant instant, retain stopped road users and adjudicate retreat splitting,
//! Stand/losses, and legal alternative paths separately. No simplified rules.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Clear,
    Gravel,
    SaltMarsh,
    HeavyVegetation,
    Rough,
    Mountain,
    Delta,
    Desert,
    MajorCity,
    Swamp,
    /// §8.37 rows 11–12 have unresolved stacking column spans.
    VillageBirOasis,
    Railroad,
}

impl Terrain {
    pub fn limit(self) -> Result<u32, Error> {
        use Terrain::*;
        match self {
            Clear | Gravel | SaltMarsh | HeavyVegetation | Rough | Delta | Desert | Swamp => Ok(6),
            Mountain => Ok(3),
            MajorCity => Ok(8),
            VillageBirOasis | Railroad => Err(Error::DisputedTerrain),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AirSite {
    None,
    LandingStrip,
    Airfield,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timing {
    FriendlyTransit,
    /// One mover has ceased movement while other units are still moving.
    IndividualStop,
    AllStopped,
    FriendlySegmentEnd,
    OperationsStageEnd,
    InvoluntaryRetreatThrough,
    InvoluntaryRetreatStop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// No motorized Road/Track CP benefit being sought at this instant.
    NoClaim,
    MotorizedRoad,
    MotorizedTrack,
    /// Host detected a split to pass and recombine (§9.34).
    SplitToEvade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    OffRoute,
    /// On the particular route being tested, including the claimant.
    OnRoute,
    /// §24.12, September 1979 clarification to §24.15.
    UnderConstruction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Division,
    Brigade,
    ArtilleryBattalion,
    Battalion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidStrength,
    Unsupported,
    DisputedTerrain,
    DisputedShell,
    DisputedZeroPlus,
    MixedAntiAircraft,
    InvalidFreeChoice,
    EmptyRoute,
    MultipleConvoys,
    MultipleReplacementPools,
    Overflow,
    TransitCompanyTiming,
    IndividualStopTiming,
    CompanyLimit,
    TerrainLimit,
    RouteBenefitDenied,
    SplitToEvade,
}

/// §§9.26–27. For divisions and brigades supply eligible attached children
/// and the subset that are shells. For battalions supply TOE points and zero
/// shell children. Empty headquarters must be classified separately.
pub fn is_shell(level: Level, maximum: u32, present: u32, shells: u32) -> Result<bool, Error> {
    if maximum == 0
        || present > maximum
        || shells > present
        || (matches!(level, Level::Battalion | Level::ArtilleryBattalion) && shells != 0)
    {
        return Err(Error::InvalidStrength);
    }
    let effective = u64::from(present - shells);
    let max = u64::from(maximum);
    Ok(match level {
        Level::Division => 2 * effective <= max,
        Level::Brigade if maximum == 2 && present == 2 => effective == 0,
        Level::Brigade => 3 * effective < 2 * max,
        Level::Battalion => 2 * effective < max,
        Level::ArtilleryBattalion => 4 * effective < max,
    })
}

/// Full equivalents use corrected printed class, never the unit's name.
/// Formations represent the whole organization, not a separate HQ charge.
/// Use EmptyHq only with no combat attachments. A shell HQ whose value
/// depends on the missing connector in §9.4 is Unsupported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Division,
    DivisionShell,
    SuperBrigade,
    StandardBrigade,
    BattleGroup,
    Battalion,
    Artillery,
    EmptyHq,
    Marker,
    Air,
    FirstLineTrucks,
    /// An independent battalion shell is company-equivalent (§9.28).
    BattalionShell {
        assigned: bool,
    },
    ZeroCompanyOrBattery {
        assigned_or_attached: bool,
    },
    /// §9.16a, §8.37 note 1. Elsewhere use the ordinary class.
    AssignedGarrison,
    /// AA symbol AND only AA points (§46.17), full one-point unit.
    /// Host nominates free counters so input order cannot select exemptions.
    PureAa {
        free: bool,
    },
    MixedAa,
    /// September 1979 §9.16 corrects only the letter, leaving scope unclear.
    ZeroPlus,
    /// §9.24 vs §9.28.
    ArtilleryShell,
    BrigadeShell,
    BattleGroupShell,
    Convoy(u32),
    Replacements(u32),
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Occupant {
    pub unit: Unit,
    pub position: Position,
}

/// Ground occupancy and independent §9.25 count, even when only passing.
/// Route use is measured in half points and only computed for a claim.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub points: u32,
    pub independent_companies_or_batteries: u32,
    pub route_halves: Option<u32>,
}

fn add(total: &mut u32, amount: u32) -> Result<(), Error> {
    *total = total.checked_add(amount).ok_or(Error::Overflow)?;
    Ok(())
}

pub fn check(
    terrain: Terrain,
    site: AirSite,
    timing: Timing,
    route: Route,
    occupants: &[Occupant],
) -> Result<Usage, Error> {
    use Unit::*;
    let city = terrain == Terrain::MajorCity;
    let mut free_aa = match site {
        AirSite::None => 0,
        AirSite::LandingStrip => 1,
        AirSite::Airfield => 3,
    };
    let mut usage = Usage::default();
    let mut convoy_seen = false;
    let mut replacements_seen = false;
    let mut on_route = false;
    match route {
        Route::SplitToEvade => return Err(Error::SplitToEvade),
        Route::MotorizedRoad | Route::MotorizedTrack => usage.route_halves = Some(0),
        Route::NoClaim => {}
    }
    for occupant in occupants {
        let using_route = occupant.position == Position::OnRoute && usage.route_halves.is_some();
        on_route |= using_route;
        let points = match occupant.unit {
            Division => 5,
            SuperBrigade | DivisionShell => 3,
            StandardBrigade | BattleGroup => 2,
            // §9.4 (p. 97) places both shells on the Battalion row (§9.28).
            Battalion | Artillery | BrigadeShell | BattleGroupShell => 1,
            EmptyHq | Marker | Air | FirstLineTrucks | AssignedGarrison => 0,
            ZeroCompanyOrBattery {
                assigned_or_attached: assigned,
            }
            | BattalionShell { assigned } => {
                if !assigned {
                    add(&mut usage.independent_companies_or_batteries, 1)?;
                }
                0
            }
            PureAa { free } => {
                if city {
                    0
                } else if free {
                    if free_aa == 0 {
                        return Err(Error::InvalidFreeChoice);
                    }
                    free_aa -= 1;
                    0
                } else {
                    1
                }
            }
            MixedAa => return Err(Error::MixedAntiAircraft),
            ZeroPlus => return Err(Error::DisputedZeroPlus),
            ArtilleryShell => return Err(Error::DisputedShell),
            Unsupported => return Err(Error::Unsupported),
            Convoy(0) | Replacements(0) => return Err(Error::InvalidStrength),
            Convoy(trucks) => {
                if using_route {
                    if convoy_seen {
                        return Err(Error::MultipleConvoys);
                    }
                    convoy_seen = true;
                    if let Some(halves) = &mut usage.route_halves {
                        add(halves, trucks.div_ceil(5))?;
                    }
                }
                0
            }
            Replacements(count) => {
                if replacements_seen {
                    return Err(Error::MultipleReplacementPools);
                }
                replacements_seen = true;
                count.div_ceil(5)
            }
        };
        add(&mut usage.points, points)?;
        if using_route {
            if let Some(halves) = &mut usage.route_halves {
                add(halves, points.checked_mul(2).ok_or(Error::Overflow)?)?;
            }
        }
    }
    // §§9.29, 9.33, §8.37 note 7. Recalculate without the benefit
    // only if the host can legally enter off-road.
    if let Some(halves) = usage.route_halves {
        if !on_route {
            return Err(Error::EmptyRoute);
        }
        if halves > 10 {
            return Err(Error::RouteBenefitDenied);
        }
    }
    let too_many = !city && usage.independent_companies_or_batteries > 5;
    if timing == Timing::FriendlyTransit {
        return if too_many {
            Err(Error::TransitCompanyTiming)
        } else {
            Ok(usage)
        };
    }
    let over = usage.points > terrain.limit()?;
    if timing == Timing::IndividualStop && (over || too_many) {
        return Err(Error::IndividualStopTiming);
    }
    if too_many {
        return Err(Error::CompanyLimit);
    }
    if over {
        return Err(Error::TerrainLimit);
    }
    Ok(usage)
}

#[cfg(test)]
mod tests {
    use super::*;
    use AirSite::*;
    use Position::*;
    use Route::*;
    use Terrain::*;
    use Timing::*;
    use Unit::*;

    fn ground(units: &[Unit]) -> Vec<Occupant> {
        units
            .iter()
            .map(|&unit| Occupant {
                unit,
                position: OffRoute,
            })
            .collect()
    }
    fn stop(terrain: Terrain, units: &[Unit]) -> Result<Usage, Error> {
        check(terrain, None, AllStopped, NoClaim, &ground(units))
    }
    fn road(units: &[Unit]) -> Result<Usage, Error> {
        let occupants = units
            .iter()
            .map(|&unit| Occupant {
                unit,
                position: OnRoute,
            })
            .collect::<Vec<_>>();
        check(Clear, None, FriendlyTransit, MotorizedRoad, &occupants)
    }

    #[test]
    fn chart_cells_and_full_equivalents() {
        for terrain in [
            Clear,
            Gravel,
            SaltMarsh,
            HeavyVegetation,
            Rough,
            Delta,
            Desert,
            Swamp,
        ] {
            assert_eq!(stop(terrain, &[Division, Battalion]).unwrap().points, 6);
            assert_eq!(
                stop(terrain, &[Division, StandardBrigade]),
                Err(Error::TerrainLimit)
            );
        }
        assert_eq!(stop(Mountain, &[DivisionShell]).unwrap().points, 3);
        assert_eq!(
            stop(Mountain, &[SuperBrigade, Artillery]),
            Err(Error::TerrainLimit)
        );
        assert_eq!(
            stop(MajorCity, &[Division, BattleGroup, Artillery])
                .unwrap()
                .points,
            8
        );
        assert_eq!(
            stop(MajorCity, &[Division, StandardBrigade, BattleGroup]),
            Err(Error::TerrainLimit)
        );
        for terrain in [VillageBirOasis, Railroad] {
            assert_eq!(stop(terrain, &[Battalion]), Err(Error::DisputedTerrain));
        }
    }

    #[test]
    fn timing_and_retreat_are_distinct() {
        let stack = ground(&[Division, StandardBrigade]);
        let at = |time| check(Clear, None, time, NoClaim, &stack);
        assert_eq!(at(FriendlyTransit).unwrap().points, 7);
        assert_eq!(at(IndividualStop), Err(Error::IndividualStopTiming));
        for time in [
            AllStopped,
            FriendlySegmentEnd,
            OperationsStageEnd,
            InvoluntaryRetreatThrough,
            InvoluntaryRetreatStop,
        ] {
            assert_eq!(at(time), Err(Error::TerrainLimit));
        }
    }

    #[test]
    fn independent_zero_counters_have_a_separate_cap() {
        let company = ZeroCompanyOrBattery {
            assigned_or_attached: false,
        };
        let mut units = vec![company; 5];
        units.extend([
            EmptyHq,
            Air,
            Marker,
            AssignedGarrison,
            FirstLineTrucks,
            Convoy(99),
            Division,
            Battalion,
            ZeroCompanyOrBattery {
                assigned_or_attached: true,
            },
        ]);
        let usage = stop(Clear, &units).unwrap();
        assert_eq!(
            (usage.points, usage.independent_companies_or_batteries),
            (6, 5)
        );
        units.push(company);
        assert_eq!(stop(Clear, &units), Err(Error::CompanyLimit));
        assert!(stop(MajorCity, &units).is_ok());
        assert_eq!(
            check(Clear, None, FriendlyTransit, NoClaim, &ground(&units)),
            Err(Error::TransitCompanyTiming)
        );
        assert_eq!(
            stop(Clear, &[BattalionShell { assigned: false }])
                .unwrap()
                .points,
            0
        );
    }

    #[test]
    fn aa_choices_and_garrison_location() {
        let free = PureAa { free: true };
        let paid = PureAa { free: false };
        let at = |site, units: &[Unit]| check(Clear, site, AllStopped, NoClaim, &ground(units));
        assert_eq!(at(None, &[free]), Err(Error::InvalidFreeChoice));
        assert_eq!(at(LandingStrip, &[free, paid]).unwrap().points, 1);
        assert_eq!(at(LandingStrip, &[free; 2]), Err(Error::InvalidFreeChoice));
        assert_eq!(at(Airfield, &[free, free, paid, free]).unwrap().points, 1);
        assert_eq!(at(Airfield, &[free; 4]), Err(Error::InvalidFreeChoice));
        assert_eq!(stop(MajorCity, &[free; 12]).unwrap().points, 0);
        assert_eq!(stop(MajorCity, &[AssignedGarrison]).unwrap().points, 0);
        assert_eq!(stop(Clear, &[Battalion]).unwrap().points, 1);
    }

    #[test]
    fn shell_thresholds_and_excluded_children() {
        use Level as L;
        for (level, max, present, shells, expected) in [
            (L::Division, 2, 1, 0, true),
            (L::Division, 3, 3, 2, true),
            (L::Division, 3, 2, 0, false),
            (L::Brigade, 3, 2, 0, false),
            (L::Brigade, 3, 2, 1, true),
            (L::Brigade, 2, 2, 1, false),
            (L::Brigade, 2, 2, 2, true),
            (L::Brigade, 2, 1, 0, true),
            (L::Battalion, 10, 5, 0, false),
            (L::Battalion, 10, 4, 0, true),
            (L::ArtilleryBattalion, 8, 2, 0, false),
            (L::ArtilleryBattalion, 8, 1, 0, true),
            (L::ArtilleryBattalion, u32::MAX, u32::MAX, 0, false),
        ] {
            assert_eq!(is_shell(level, max, present, shells), Ok(expected));
        }
        for args in [(0, 0, 0), (1, 2, 0), (2, 1, 2)] {
            assert_eq!(
                is_shell(L::Division, args.0, args.1, args.2),
                Err(Error::InvalidStrength)
            );
        }
        assert_eq!(is_shell(L::Battalion, 2, 1, 1), Err(Error::InvalidStrength));
    }

    #[test]
    fn brigade_and_battle_group_shells_count_as_battalions() {
        for shell in [BrigadeShell, BattleGroupShell] {
            let ground = stop(Clear, &[Division, shell]).unwrap();
            assert_eq!(ground.points, 6);
            assert_eq!(ground.independent_companies_or_batteries, 0);
            assert_eq!(
                stop(Clear, &[Division, shell, Battalion]),
                Err(Error::TerrainLimit)
            );

            let route = road(&[StandardBrigade, BattleGroup, shell]).unwrap();
            assert_eq!((route.points, route.route_halves), (5, Some(10)));
            assert_eq!(road(&[Division, shell]), Err(Error::RouteBenefitDenied));
        }
    }

    #[test]
    fn route_instant_includes_stopped_users_and_ignores_off_route() {
        let mut stack = [
            Occupant {
                unit: Division,
                position: OnRoute,
            },
            Occupant {
                unit: Battalion,
                position: OffRoute,
            },
        ];
        for route in [MotorizedRoad, MotorizedTrack] {
            for position in [UnderConstruction, OffRoute] {
                stack[1].position = position;
                let use_now = check(Clear, None, AllStopped, route, &stack).unwrap();
                assert_eq!((use_now.points, use_now.route_halves), (6, Some(10)));
            }
            stack[1].position = OnRoute;
            for time in [FriendlyTransit, AllStopped] {
                assert_eq!(
                    check(Clear, None, time, route, &stack),
                    Err(Error::RouteBenefitDenied)
                );
            }
            assert!(check(Clear, None, AllStopped, NoClaim, &stack).is_ok());
        }
        assert_eq!(
            check(Clear, None, FriendlyTransit, SplitToEvade, &stack),
            Err(Error::SplitToEvade)
        );
        assert_eq!(road(&[]), Err(Error::EmptyRoute));
    }

    #[test]
    fn convoy_fractions_never_consume_ground_space() {
        for (trucks, halves) in [(1, 1), (5, 1), (6, 2), (50, 10)] {
            let usage = road(&[Convoy(trucks), FirstLineTrucks]).unwrap();
            assert_eq!((usage.points, usage.route_halves), (0, Some(halves)));
        }
        assert_eq!(road(&[Convoy(51)]), Err(Error::RouteBenefitDenied));
        assert_eq!(road(&[Division, Convoy(1)]), Err(Error::RouteBenefitDenied));
        assert_eq!(road(&[Convoy(1), Convoy(2)]), Err(Error::MultipleConvoys));
        assert_eq!(stop(Clear, &[Convoy(1), Convoy(2)]).unwrap().points, 0);
    }

    #[test]
    fn replacements_round_up_and_count_on_ground() {
        for (count, points) in [(1, 1), (5, 1), (6, 2), (30, 6)] {
            assert_eq!(stop(Clear, &[Replacements(count)]).unwrap().points, points);
        }
        assert_eq!(stop(Clear, &[Replacements(31)]), Err(Error::TerrainLimit));
        assert_eq!(road(&[Replacements(6)]).unwrap().route_halves, Some(4));
        assert_eq!(
            road(&[Replacements(u32::MAX)]),
            Err(Error::RouteBenefitDenied)
        );
        assert_eq!(
            stop(Clear, &[Replacements(1); 2]),
            Err(Error::MultipleReplacementPools)
        );
    }

    #[test]
    fn unresolved_inputs_do_not_default_to_zero() {
        for (unit, error) in [
            (MixedAa, Error::MixedAntiAircraft),
            (ZeroPlus, Error::DisputedZeroPlus),
            (ArtilleryShell, Error::DisputedShell),
            (Unsupported, Error::Unsupported),
            (Convoy(0), Error::InvalidStrength),
            (Replacements(0), Error::InvalidStrength),
        ] {
            assert_eq!(stop(MajorCity, &[unit]), Err(error));
        }
    }
}
