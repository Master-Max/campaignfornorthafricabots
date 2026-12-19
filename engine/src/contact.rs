//! Private host calculations for a single on-map edge or target (§§8, 10).
//! No order authorization. The host verifies adjacency, complete simultaneous
//! rosters, current markers, timing, terrain and resource legality separately.
//! Never send inputs, diagnostics or combat arithmetic to an opponent. Only
//! disclosure() implements the narrow §10.16 answer (§3.61–62 addenda, p.45).
//! Use Unsupported for unresolved facts, special movers, scenario overrides,
//! disputed terrain and interactions outside these types. No off-map or air ZOC.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Unsupported,
    MixedThreshold,
    ScreenedOrigin,
    Stopped,
    DirectTransfer,
    ReactionInControl,
    UnprotectedEntry,
    RetreatIntoControl,
    TerrainRetreatConflict,
    Overflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Ordinary,
    AllSea,
    MajorRiver,
    Lake,
    Escarpment,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Enterable,
    Impassable,
    Unsupported,
}

/// One independent counter. Include attached strength exactly once in its
/// parent. Use corrected §9.4 stacking values (p.97), not free site occupancy.
/// Raw defense includes anti-tank up front regardless of actual deployment.
/// Access is directional and terrain-only (§8.37 p.70, §§8.44,10.21c).
/// A tank facing unconnected salt marsh is Impassable. Resolve disputed road
/// exceptions outside this calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Combat {
        stacking: u8,
        raw_defense: u32,
        cohesion: i16,
        access: Access,
    },
    /// Truck convoy, bare HQ, aircraft, ground support, warship, marker,
    /// engineer, desert raider or ammunition-less unit. Use Unsupported
    /// if its contribution to a mixed stack's threshold is unresolved.
    Never,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Clear,
    Controlled,
}

/// §§10.11–15, 10.21 (pp.17–18). One source hex at a time. Do not pool
/// points across hexes. If a blocked or disorganized contributor changes
/// whether eligible units reach a threshold, the mixed case needs a ruling.
pub fn project(edge: Edge, stack: &[Source]) -> Result<Control, Error> {
    match edge {
        Edge::Unsupported => return Err(Error::Unsupported),
        Edge::Ordinary => (),
        _ => return Ok(Control::Clear),
    }
    let mut all = (0u32, 0u32);
    let mut able = (0u32, 0u32);
    let mut candidate = false;
    for &source in stack {
        match source {
            Source::Never => (),
            Source::Unsupported => return Err(Error::Unsupported),
            Source::Combat {
                stacking,
                raw_defense,
                cohesion,
                access,
            } => {
                // Only threshold comparisons matter.
                all.0 = all.0.saturating_add(stacking.into());
                all.1 = all.1.saturating_add(raw_defense);
                if cohesion <= -26 {
                    continue;
                }
                match access {
                    Access::Unsupported => return Err(Error::Unsupported),
                    Access::Impassable => continue,
                    Access::Enterable => candidate = true,
                }
                able.0 = able.0.saturating_add(stacking.into());
                able.1 = able.1.saturating_add(raw_defense);
            }
        }
    }
    if !candidate || all.0 <= 1 || all.1 < 10 {
        Ok(Control::Clear)
    } else if able.0 <= 1 || able.1 < 10 {
        Err(Error::MixedThreshold)
    } else {
        Ok(Control::Controlled)
    }
}

/// §§10.27–28. Call independently for each side. Propagate unknown sources.
pub fn combine(sources: &[Result<Control, Error>]) -> Result<Control, Error> {
    let mut result = Control::Clear;
    for &source in sources {
        if source? == Control::Controlled {
            result = Control::Controlled;
        }
    }
    Ok(result)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    PhasingSegmentStart,
    PhasingEntry,
    Other,
}

/// For one particular non-phasing unit, never the aggregate hex answer.
/// The host establishes potential reach independently of hidden strength.
pub fn disclosure(trigger: Trigger, could_reach: bool, unit_exerts: bool) -> Option<bool> {
    (could_reach && trigger != Trigger::Other).then_some(unit_exerts)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occupancy {
    Empty,
    FriendlyNoncombatOnly,
    FriendlyCombat,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site {
    pub enemy: Control,
    /// Prior occupants, excluding the mover. Enemy occupation is out of scope.
    pub occupancy: Occupancy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mover {
    Combat,
    Noncombat,
    Convoy,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vacancy {
    None,
    /// Host confirms this exact adjacent hex in the ensuing Movement Segment.
    Combat,
    RetreatBeforeAssault,
    Reaction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Movement(Vacancy),
    ConvoyPhase,
    /// Host has checked §§8.53–54 including pinning and size exceptions.
    Reaction,
    RetreatBeforeAssault,
    /// Ordinary involuntary retreat, excluding §10.36 and special retreats.
    Retreat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    /// Current unit's own status, never a marker inherited on entry (§8.68).
    Start {
        origin: Site,
        engaged: bool,
    },
    Continuing,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// Additional CP only. Normal entry costs still apply, even on advance.
    pub break_off_cp: u8,
    pub next: Progress,
}

/// §§8.14–15,8.24,8.52–55,8.61–68 (pp.14–15),10.22–29 (p.18),
/// 13.22,13.26 (p.21). Feed next into the next edge of the same movement.
/// Refresh at segment boundaries. Host resolves changes during movement,
/// prior assault/probe status, §8.67 release and §8.64 truck attachment.
/// No capture, reaction eligibility, retreat distance or payment execution.
pub fn step(
    mode: Mode,
    mover: Mover,
    progress: Progress,
    destination: Site,
) -> Result<Step, Error> {
    use Control::Controlled;
    use Mode::*;
    match (mode, mover) {
        (_, Mover::Unsupported) | (Movement(_), Mover::Convoy) => return Err(Error::Unsupported),
        (ConvoyPhase, m) if m != Mover::Convoy => return Err(Error::Unsupported),
        _ => (),
    }
    let (from, engaged) = match progress {
        Progress::Start { origin, engaged } => {
            if origin.enemy == Controlled && origin.occupancy == Occupancy::FriendlyCombat {
                // §10.26 vs mandatory break-off (§§8.15,8.24,8.62).
                return Err(Error::ScreenedOrigin);
            }
            (origin.enemy == Controlled, engaged)
        }
        Progress::Continuing => (false, false),
        Progress::Stopped => return Err(Error::Stopped),
    };
    let into =
        destination.enemy == Controlled && destination.occupancy != Occupancy::FriendlyCombat;
    if mode == Reaction && (from || engaged || destination.enemy == Controlled) {
        // §8.55 "never" vs §10.26.
        if !from && !engaged && !into {
            return Err(Error::Unsupported);
        }
        return Err(Error::ReactionInControl);
    }
    if mode == Retreat && into {
        return Err(Error::RetreatIntoControl);
    }
    if into
        && (mover == Mover::Convoy
            || (mover == Mover::Noncombat && destination.occupancy == Occupancy::Empty))
    {
        return Err(Error::UnprotectedEntry);
    }
    if from
        && into
        && !matches!(
            mode,
            Movement(Vacancy::Combat | Vacancy::RetreatBeforeAssault | Vacancy::Reaction)
        )
    {
        return Err(Error::DirectTransfer);
    }
    if (from || engaged) && mode != Retreat && mover != Mover::Combat {
        return Err(Error::Unsupported);
    }
    let break_off_cp = if mode == Retreat {
        0
    } else if engaged {
        4
    } else if from {
        2
    } else {
        0
    };
    Ok(Step {
        break_off_cp,
        next: if into {
            Progress::Stopped
        } else {
            Progress::Continuing
        },
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoncombatStatus {
    AloneWithoutStrength,
    HasStrength,
    Accompanied,
    Unsupported,
}

/// §10.29 last sentence. Check continuously during the enemy Movement/Combat
/// Phase, not merely upon entry. False says nothing about other capture rules
/// (e.g. bare HQs), elimination or surrender. For ordinary noncombat units only.
pub fn captured_under_10_29(
    enemy_movement_combat_phase: bool,
    enemy: Control,
    status: NoncombatStatus,
) -> Result<bool, Error> {
    if !enemy_movement_combat_phase || enemy == Control::Clear {
        return Ok(false);
    }
    match status {
        NoncombatStatus::AloneWithoutStrength => Ok(true),
        NoncombatStatus::HasStrength | NoncombatStatus::Accompanied => Ok(false),
        NoncombatStatus::Unsupported => Err(Error::Unsupported),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exposed {
    UnpinnedCombat,
    PinnedCombat,
    Artillery,
    AntiTank,
    AntiAircraft,
    Noncombat,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Phasing,
    NonPhasing,
}

/// Once per enemy source hex, over all friendlies it actually controls.
/// Use raw projection, even if §10.26 negated movement effects. §§10.31–32,
/// September 1979 printed p.1 col.2 §10.3 (sep1979-028).
pub fn attack_required(side: Side, exposed: &[Exposed]) -> Result<bool, Error> {
    if side == Side::NonPhasing {
        return Ok(false);
    }
    if exposed.contains(&Exposed::Unsupported) {
        return Err(Error::Unsupported);
    }
    Ok(exposed.contains(&Exposed::UnpinnedCombat))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Defender {
    /// Count individual constituent battalion equivalents, not the formation's
    /// stacking value (§10.34 division example).
    NonGunBattalion,
    BelowOneStackingPoint,
    Gun,
    Noncombat,
    Unsupported,
}

pub fn holding_minimum(target: &[Defender]) -> Result<usize, Error> {
    if target.contains(&Defender::Unsupported) {
        return Err(Error::Unsupported);
    }
    Ok(target
        .iter()
        .filter(|&&d| d == Defender::NonGunBattalion)
        .count())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    pub rating: u32,
    pub toe_used: u32,
}

/// §§11.32–35 (p.19), §11.4 (p.97), September §11.32 multiplication
/// correction. One target, unmodified fire only. Sum before rounding.
pub fn actual_barrage(fire: &[Battery]) -> Result<u64, Error> {
    let raw = fire.iter().try_fold(0u64, |sum, b| {
        sum.checked_add(u64::from(b.rating) * u64::from(b.toe_used))
            .ok_or(Error::Overflow)
    })?;
    Ok(raw / 10 + u64::from(raw % 10 >= 5))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attack {
    /// Host has validated the attack and classified it under §§15.25,15.91.
    FullAssault,
    Probe {
        basic_differential: i16,
    },
    /// A legal, designated Holding Off barrage after applicable adjustments.
    HoldingOff {
        actual_points: u64,
    },
    None,
    Unsupported,
}

/// Test an actual response to a required attack. A failed proposal does not
/// establish inability to try another attack (§§10.31,10.33–36).
pub fn satisfies(attack: Attack, target: &[Defender]) -> Result<bool, Error> {
    match attack {
        Attack::FullAssault => Ok(true),
        Attack::Probe { basic_differential } => Ok(basic_differential >= -4),
        Attack::HoldingOff { actual_points } => {
            let minimum = holding_minimum(target)?;
            if minimum == 0 && actual_points == 0 {
                return Err(Error::Unsupported);
            }
            Ok(actual_points >= minimum as u64)
        }
        Attack::None => Ok(false),
        Attack::Unsupported => Err(Error::Unsupported),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fallback {
    MustCloseAssault,
    /// Host must pay all movement CP and assess normal retreat penalties too.
    Retreat {
        hexes: u8,
        final_distance: u8,
        additional_disorganization: u8,
    },
    SurrenderEntireUnit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssaultAvailability {
    Possible,
    ImpossibleWithLegalRetreat,
    ImpossibleForcedIntoEnemyControl,
    TerrainProhibition,
    Unsupported,
}

/// Only after establishing a required target cannot be held off. The host
/// checks every retreat hex for enemy control, no doubling back, distance
/// and alternatives. Do not infer surrender merely from one bad path.
pub fn cannot_hold_off(state: AssaultAvailability) -> Result<Fallback, Error> {
    use AssaultAvailability::*;
    match state {
        Possible => Ok(Fallback::MustCloseAssault),
        ImpossibleWithLegalRetreat => Ok(Fallback::Retreat {
            hexes: 3,
            final_distance: 3,
            additional_disorganization: 3,
        }),
        ImpossibleForcedIntoEnemyControl => Ok(Fallback::SurrenderEntireUnit),
        TerrainProhibition => Err(Error::TerrainRetreatConflict), // §15.34 p.23 vs §10.36
        Unsupported => Err(Error::Unsupported),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Control::*;
    use Mode::*;
    use Occupancy::*;
    use Progress::*;

    fn unit(stacking: u8, raw_defense: u32, cohesion: i16, access: Access) -> Source {
        Source::Combat {
            stacking,
            raw_defense,
            cohesion,
            access,
        }
    }
    const OPEN: Site = Site {
        enemy: Clear,
        occupancy: Empty,
    };
    const ZONE: Site = Site {
        enemy: Controlled,
        occupancy: Empty,
    };
    const SCREEN: Site = Site {
        enemy: Controlled,
        occupancy: FriendlyCombat,
    };
    const NORMAL: Mode = Movement(Vacancy::None);
    fn start(origin: Site) -> Progress {
        Start {
            origin,
            engaged: false,
        }
    }

    #[test]
    fn size_raw_strength_and_cohesion_are_separate_gates() {
        let check = |s: &[Source]| project(Edge::Ordinary, s);
        let one = unit(1, 10, -25, Access::Enterable);
        assert_eq!(check(&[one, Source::Never]), Ok(Clear));
        assert_eq!(check(&[one, one]), Ok(Controlled));
        assert_eq!(check(&[unit(2, 9, 0, Access::Enterable)]), Ok(Clear));
        assert_eq!(
            check(&[unit(2, 10, -25, Access::Enterable)]),
            Ok(Controlled)
        );
        assert_eq!(check(&[unit(2, 10, -26, Access::Enterable)]), Ok(Clear));
        assert_eq!(check(&[Source::Unsupported]), Err(Error::Unsupported));
    }

    #[test]
    fn directional_access_and_edges() {
        let brigade = unit(2, 10, 0, Access::Enterable);
        for edge in [Edge::AllSea, Edge::Lake, Edge::MajorRiver, Edge::Escarpment] {
            assert_eq!(project(edge, &[brigade]), Ok(Clear));
        }
        let tank = unit(1, 5, 0, Access::Impassable);
        assert_eq!(project(Edge::Ordinary, &[tank, tank]), Ok(Clear));
        assert_eq!(
            project(Edge::Ordinary, &[tank, unit(1, 5, 0, Access::Enterable)]),
            Err(Error::MixedThreshold)
        );
        assert_eq!(project(Edge::Ordinary, &[brigade, tank]), Ok(Controlled));
        assert_eq!(combine(&[Ok(Controlled), Ok(Controlled)]), Ok(Controlled));
        assert_eq!(
            combine(&[Ok(Controlled), Err(Error::Unsupported)]),
            Err(Error::Unsupported)
        );
    }

    #[test]
    fn only_disclose_particular_unit_on_trigger() {
        for trigger in [Trigger::PhasingSegmentStart, Trigger::PhasingEntry] {
            for answer in [false, true] {
                assert_eq!(disclosure(trigger, true, answer), Some(answer));
                assert_eq!(disclosure(trigger, false, answer), None);
            }
        }
        assert_eq!(disclosure(Trigger::Other, true, true), None);
    }

    #[test]
    fn stop_then_break_off_once_next_segment() {
        let move_to = |p, d| step(NORMAL, Mover::Combat, p, d);
        let entry = move_to(start(OPEN), ZONE).unwrap();
        assert_eq!(
            entry,
            Step {
                break_off_cp: 0,
                next: Stopped
            }
        );
        assert_eq!(move_to(entry.next, OPEN), Err(Error::Stopped));
        let exit = move_to(start(ZONE), OPEN).unwrap();
        assert_eq!(
            exit,
            Step {
                break_off_cp: 2,
                next: Continuing
            }
        );
        assert_eq!(move_to(exit.next, ZONE), Ok(entry));
        for origin in [OPEN, ZONE] {
            assert_eq!(
                move_to(
                    Start {
                        origin,
                        engaged: true
                    },
                    OPEN
                )
                .unwrap()
                .break_off_cp,
                4
            );
        }
        assert_eq!(move_to(start(SCREEN), OPEN), Err(Error::ScreenedOrigin));
    }

    #[test]
    fn ensuing_advance_still_costs_and_stops() {
        assert_eq!(
            step(NORMAL, Mover::Combat, start(ZONE), ZONE),
            Err(Error::DirectTransfer)
        );
        for cause in [
            Vacancy::Combat,
            Vacancy::Reaction,
            Vacancy::RetreatBeforeAssault,
        ] {
            assert_eq!(
                step(Movement(cause), Mover::Combat, start(ZONE), ZONE),
                Ok(Step {
                    break_off_cp: 2,
                    next: Stopped
                })
            );
        }
    }

    #[test]
    fn movement_screen_does_not_cancel_combat() {
        for (mode, mover) in [
            (NORMAL, Mover::Combat),
            (NORMAL, Mover::Noncombat),
            (ConvoyPhase, Mover::Convoy),
        ] {
            assert_eq!(
                step(mode, mover, start(OPEN), SCREEN).unwrap().next,
                Continuing
            );
            if mover != Mover::Combat {
                assert_eq!(
                    step(mode, mover, start(OPEN), ZONE),
                    Err(Error::UnprotectedEntry)
                );
            }
        }
        let occupied = Site {
            occupancy: FriendlyNoncombatOnly,
            ..ZONE
        };
        assert_eq!(
            step(ConvoyPhase, Mover::Convoy, start(OPEN), occupied),
            Err(Error::UnprotectedEntry)
        );
        assert_eq!(
            step(NORMAL, Mover::Noncombat, start(OPEN), occupied)
                .unwrap()
                .next,
            Stopped
        );
        assert_eq!(
            attack_required(Side::Phasing, &[Exposed::UnpinnedCombat]),
            Ok(true)
        );
    }

    #[test]
    fn distinct_reaction_and_retreat_limits() {
        let test = |mode, origin, d| step(mode, Mover::Combat, start(origin), d);
        assert_eq!(test(Reaction, OPEN, ZONE), Err(Error::ReactionInControl));
        assert_eq!(test(Reaction, ZONE, OPEN), Err(Error::ReactionInControl));
        assert_eq!(test(Reaction, OPEN, SCREEN), Err(Error::Unsupported));
        assert_eq!(test(Retreat, OPEN, ZONE), Err(Error::RetreatIntoControl));
        assert_eq!(test(Retreat, OPEN, SCREEN).unwrap().next, Continuing);
        assert_eq!(
            test(RetreatBeforeAssault, ZONE, ZONE),
            Err(Error::DirectTransfer)
        );
        assert_eq!(
            test(RetreatBeforeAssault, ZONE, OPEN).unwrap().break_off_cp,
            2
        );
        assert_eq!(
            test(RetreatBeforeAssault, OPEN, ZONE).unwrap().next,
            Stopped
        );
    }

    #[test]
    fn phasing_only_and_exceptions() {
        use Exposed::*;
        let mut friends = vec![Artillery, AntiTank, AntiAircraft, Noncombat, PinnedCombat];
        assert_eq!(attack_required(Side::Phasing, &friends), Ok(false));
        friends.push(UnpinnedCombat);
        assert_eq!(attack_required(Side::Phasing, &friends), Ok(true));
        assert_eq!(attack_required(Side::NonPhasing, &friends), Ok(false));
        assert_eq!(
            satisfies(
                Attack::Probe {
                    basic_differential: -4
                },
                &[]
            ),
            Ok(true)
        );
        assert_eq!(
            satisfies(
                Attack::Probe {
                    basic_differential: -5
                },
                &[]
            ),
            Ok(false)
        );
        assert_eq!(satisfies(Attack::FullAssault, &[]), Ok(true));
    }

    #[test]
    fn printed_division_and_barrage_examples() {
        // §11.35 p.19: 27+54+27 raw. §10.34 p.18: eleven equivalents.
        // Pairing these independent examples is a test fixture.
        let nine = Battery {
            rating: 9,
            toe_used: 3,
        };
        let fire = [
            nine,
            Battery {
                rating: 18,
                toe_used: 3,
            },
            nine,
        ];
        let actual_points = actual_barrage(&fire).unwrap();
        assert_eq!(actual_points, 11);
        let mut target = vec![Defender::NonGunBattalion; 11];
        target.extend([
            Defender::Gun,
            Defender::BelowOneStackingPoint,
            Defender::Noncombat,
        ]);
        assert_eq!(holding_minimum(&target), Ok(11));
        assert_eq!(
            satisfies(Attack::HoldingOff { actual_points }, &target),
            Ok(true)
        );
        assert_eq!(
            satisfies(Attack::HoldingOff { actual_points: 10 }, &target),
            Ok(false)
        );
        assert_eq!(satisfies(Attack::None, &[Defender::Gun]), Ok(false));
        assert_eq!(
            satisfies(Attack::HoldingOff { actual_points: 0 }, &[Defender::Gun]),
            Err(Error::Unsupported)
        );
    }

    #[test]
    fn total_before_rounding_and_checked_sum() {
        let b = |rating| Battery {
            rating,
            toe_used: 1,
        };
        assert_eq!(actual_barrage(&[b(4)]), Ok(0));
        assert_eq!(actual_barrage(&[b(2), b(3)]), Ok(1));
        assert_eq!(actual_barrage(&[b(5), b(5)]), Ok(1));
        assert_eq!(
            actual_barrage(
                &[Battery {
                    rating: u32::MAX,
                    toe_used: u32::MAX
                }; 2]
            ),
            Err(Error::Overflow)
        );
    }

    #[test]
    fn fallback_requires_established_inability() {
        use AssaultAvailability::*;
        assert_eq!(cannot_hold_off(Possible), Ok(Fallback::MustCloseAssault));
        assert_eq!(
            cannot_hold_off(ImpossibleWithLegalRetreat),
            Ok(Fallback::Retreat {
                hexes: 3,
                final_distance: 3,
                additional_disorganization: 3
            })
        );
        assert_eq!(
            cannot_hold_off(ImpossibleForcedIntoEnemyControl),
            Ok(Fallback::SurrenderEntireUnit)
        );
        assert_eq!(
            cannot_hold_off(TerrainProhibition),
            Err(Error::TerrainRetreatConflict)
        );
    }

    #[test]
    fn capture_depends_on_phase_isolation_and_strength() {
        use NoncombatStatus::*;
        assert_eq!(
            captured_under_10_29(true, Controlled, AloneWithoutStrength),
            Ok(true)
        );
        assert_eq!(
            captured_under_10_29(false, Controlled, AloneWithoutStrength),
            Ok(false)
        );
        assert_eq!(
            captured_under_10_29(true, Clear, AloneWithoutStrength),
            Ok(false)
        );
        for status in [HasStrength, Accompanied] {
            assert_eq!(captured_under_10_29(true, Controlled, status), Ok(false));
        }
    }
}
