//! One host-owned construction order, Logistics §48 V.C.4 (PDF p.66).
//! The host supplies the opening hex stock, friendly roster and site facts,
//! reserves the participants and site across orders, and accounts separately
//! for normal consumption (§24.14). Keep the order, stock and errors private.
//! Only marker() describes the counter face (§3.62 addendum p.45, §26.11).
//!
//! New works only, on unambiguous terrain. No city, rebuild, simultaneous
//! work (p.104 port/flying boat exception vs §24.46), mine clearance,
//! revelation, entry or combat effects. No inference about resuming halted
//! work. The caller adjudicates changes outside this slice before continuing.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Project {
    Fortification,
    RealMinefield,
    DummyMinefield,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stock {
    pub stores: u32,
    pub ammo: u32,
    pub water: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Clear,
    SandGravel,
    Rough,
    SaltMarsh,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    Normal,
    Hot,
    Rainstorm,
    Sandstorm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    EngineerBattalion,
    EngineerCompany,
    CommonwealthEngineerHq,
    AxisEngineerHq,
    InfantryBattalion { toe: u32 },
    // Includes road/RR specialists (§23.13) and Scorpions (§23.15 addendum).
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Worker<'a> {
    pub id: &'a str,
    pub hex: &'a str,
    pub role: Role,
    pub pinned: bool,
    pub committed_elsewhere: bool,
    pub spent_cp: bool,
}

/// Referee snapshot at the initiation step. Apply the road/track stacking
/// exception (§24.12, September clarification 24.15) before setting stacking_ok.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site<'a> {
    pub hex: &'a str,
    pub terrain: Terrain,
    pub major_city: bool,
    pub enemy_controlled_or_zoc: bool,
    pub stacking_ok: bool,
    pub other_construction: bool,
    pub minefield_present: bool,
    /// Undamaged, constructed fortification level, zero for virgin ground.
    pub fort_level: u8,
    pub weather: Weather,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    UnsupportedSite,
    IneligibleCrew,
    InsufficientStock,
    WrongSegment,
    UnsupportedConditions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    UnderConstruction,
    Fortification(u8),
    Minefield,
    Halted,
}

/// Whole elapsed Operations Stage, covering every committed worker.
/// Any CP expenditure (including forced movement) overrides a pause.
/// A pause requires the same crew remaining in place (§§24.22–23).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageReport {
    Uninterrupted,
    StormOrPinInPlace,
    SpentCpOrLeft,
    Ceased,
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Working(u8),
    Complete,
    Halted,
}

/// Private referee record. Stage numbers are consecutive across turns.
pub struct Work<'a> {
    hex: &'a str,
    engineer: &'a str,
    infantry: Option<&'a str>,
    project: Project,
    prior_level: u8,
    hot_start: bool,
    stage: u32,
    status: Status,
}

impl<'a> Work<'a> {
    /// Call once at initiation with stock already in this hex when the
    /// segment began. No debit occurs until every check passes (§24.13).
    pub fn start(
        stage: u32,
        site: Site<'a>,
        project: Project,
        engineer: Worker<'a>,
        infantry: Option<Worker<'a>>,
        stock: &mut Stock,
    ) -> Result<Self, Error> {
        use Project::*;
        use Role::*;
        use Terrain::*;

        // §24.35 says rough, p.104 says salt marsh. Accept only their overlap
        // for mines. Exclude existing mines even for forts (clearance §26.13).
        if site.hex.trim().is_empty()
            || site.major_city
            || site.enemy_controlled_or_zoc
            || !site.stacking_ok
            || site.other_construction
            || site.minefield_present
            || site.fort_level > 2
            || !matches!(
                (project, site.terrain),
                (_, Clear | SandGravel) | (Fortification, Rough)
            )
            || (project == Fortification && site.fort_level == 2)
        {
            return Err(Error::UnsupportedSite);
        }
        let available = |unit: Worker<'_>| {
            !unit.id.trim().is_empty()
                && unit.hex == site.hex
                && !unit.pinned
                && !unit.committed_elsewhere
                && !unit.spent_cp
        };
        // §24.17 key AnyE vs EBn, ECoy or CHQ^E. §§24.31, 24.42.
        if !available(engineer)
            || !matches!(
                (project, engineer.role),
                (
                    _,
                    EngineerBattalion | EngineerCompany | CommonwealthEngineerHq
                ) | (Fortification, AxisEngineerHq)
            )
        {
            return Err(Error::IneligibleCrew);
        }
        let infantry = match (project, infantry) {
            (Fortification, Some(unit))
                if available(unit)
                    && unit.id != engineer.id
                    && matches!(unit.role, InfantryBattalion { toe: 3.. }) =>
            {
                Some(unit.id)
            }
            (RealMinefield | DummyMinefield, None) => None,
            _ => return Err(Error::IneligibleCrew),
        };

        // p.104 §24.17 rows 1 Level of Fortification, Real and Fake Minefield,
        // supplies and Nr. Op Stages (§§24.32–34, 24.42–43). Hot surcharge *
        // only for one-stage jobs here. Multi-stage water cadence excluded.
        let (stores, ammo, stages) = match project {
            Fortification => (30, 0, 3),
            RealMinefield => (15, 15, 1),
            DummyMinefield => (3, 0, 1),
        };
        let water = match site.weather {
            Weather::Normal => 0,
            Weather::Hot if stages == 1 => 10,
            _ => return Err(Error::UnsupportedConditions),
        };
        stage
            .checked_add(stages as u32)
            .ok_or(Error::WrongSegment)?;
        if stock.stores < stores || stock.ammo < ammo || stock.water < water {
            return Err(Error::InsufficientStock);
        }
        stock.stores -= stores;
        stock.ammo -= ammo;
        stock.water -= water;
        Ok(Self {
            hex: site.hex,
            engineer: engineer.id,
            infantry,
            project,
            prior_level: site.fort_level,
            hot_start: site.weather == Weather::Hot,
            stage,
            status: Status::Working(stages),
        })
    }

    pub fn hex(&self) -> &str {
        self.hex
    }

    /// Host only, including the concealed minefield reverse.
    pub fn project(&self) -> Project {
        self.project
    }

    /// §48 V.C.4b. Check this before allowing voluntary movement. Release
    /// on completion or halt. This does not itself authorize any movement.
    pub fn blocks_voluntary_movement(&self, unit: &str) -> bool {
        matches!(self.status, Status::Working(_))
            && (unit == self.engineer || self.infantry == Some(unit))
    }

    /// The marker for this project alone. Halted means no completed item.
    pub fn marker(&self) -> Marker {
        match self.status {
            Status::Working(_) => Marker::UnderConstruction,
            Status::Halted => Marker::Halted,
            Status::Complete if self.project == Project::Fortification => {
                Marker::Fortification(self.prior_level + 1)
            }
            Status::Complete => Marker::Minefield,
        }
    }

    /// At the next Construction Completion Step, count the *previous*
    /// stage (§24.11). If still working, continue with unchanged eligible
    /// participants and site. Supply Unsupported for unmodelled changes
    /// (including hot weather on any continuation). No refund (§24.13).
    pub fn next_segment(&mut self, stage: u32, elapsed: StageReport) -> Result<Marker, Error> {
        let Status::Working(left) = self.status else {
            return Err(Error::WrongSegment);
        };
        if self.stage.checked_add(1) != Some(stage) {
            return Err(Error::WrongSegment);
        }
        let next = match elapsed {
            StageReport::Uninterrupted if left == 1 => Status::Complete,
            StageReport::Uninterrupted => Status::Working(left - 1),
            // A hot mine project spanning more than one stage would need
            // a ruling on repeated water expenditure (§24.21).
            StageReport::StormOrPinInPlace if self.hot_start => {
                return Err(Error::UnsupportedConditions)
            }
            StageReport::StormOrPinInPlace => Status::Working(left),
            StageReport::SpentCpOrLeft | StageReport::Ceased => Status::Halted,
            StageReport::Unsupported => return Err(Error::UnsupportedConditions),
        };
        if let Status::Working(remaining) = next {
            stage
                .checked_add(remaining as u32)
                .ok_or(Error::WrongSegment)?;
        }
        self.stage = stage;
        self.status = next;
        Ok(self.marker())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Marker::{Halted, Minefield, UnderConstruction};
    use Project::*;
    use Role::*;
    use StageReport::*;

    // Synthetic host fixture. Boundary costs and durations below are from
    // the first three p.104 rows, not assumptions about this hex or roster.
    const SITE: Site = Site {
        hex: "B1219",
        terrain: Terrain::Clear,
        major_city: false,
        enemy_controlled_or_zoc: false,
        stacking_ok: true,
        other_construction: false,
        minefield_present: false,
        fort_level: 0,
        weather: Weather::Normal,
    };
    const E: Worker = Worker {
        id: "01",
        hex: SITE.hex,
        role: EngineerCompany,
        pinned: false,
        spent_cp: false,
        committed_elsewhere: false,
    };
    const I: Worker = Worker {
        id: "02",
        role: InfantryBattalion { toe: 3 },
        ..E
    };
    const STOCK: Stock = Stock {
        stores: 30,
        ammo: 15,
        water: 10,
    };

    #[test]
    fn one_level_on_fourth_segment_and_never_above_two() {
        for prior in 0..=1 {
            let mut stock = STOCK;
            let mut work = Work::start(
                8,
                Site {
                    fort_level: prior,
                    terrain: Terrain::Rough,
                    ..SITE
                },
                Fortification,
                Worker {
                    role: AxisEngineerHq,
                    ..E
                },
                Some(I),
                &mut stock,
            )
            .unwrap();
            assert_eq!(work.hex(), SITE.hex);
            for stage in 8..=10 {
                if stage > 8 {
                    work.next_segment(stage, Uninterrupted).unwrap();
                }
                assert_eq!(work.marker(), UnderConstruction);
                assert!(work.blocks_voluntary_movement("01"));
                assert!(work.blocks_voluntary_movement("02"));
                assert!(!work.blocks_voluntary_movement("1"));
                assert_eq!(stock, Stock { stores: 0, ..STOCK });
            }
            assert_eq!(
                work.next_segment(11, Uninterrupted),
                Ok(Marker::Fortification(prior + 1))
            );
            for unit in [E, I] {
                assert!(!work.blocks_voluntary_movement(unit.id));
            }
            assert_eq!(
                work.next_segment(12, Uninterrupted),
                Err(Error::WrongSegment)
            );
        }
    }

    #[test]
    fn one_stage_mines_share_the_same_visible_markers() {
        for (project, stores, ammo) in [(RealMinefield, 15, 15), (DummyMinefield, 3, 0)] {
            for (weather, water) in [(Weather::Normal, 0), (Weather::Hot, 10)] {
                for role in [EngineerCompany, EngineerBattalion, CommonwealthEngineerHq] {
                    let mut stock = Stock {
                        stores,
                        ammo,
                        water,
                    };
                    let mut work = Work::start(
                        1,
                        Site {
                            weather,
                            terrain: Terrain::SandGravel,
                            ..SITE
                        },
                        project,
                        Worker { role, ..E },
                        None,
                        &mut stock,
                    )
                    .unwrap();
                    assert_eq!(
                        stock,
                        Stock {
                            stores: 0,
                            ammo: 0,
                            water: 0
                        }
                    );
                    assert_eq!(work.marker(), UnderConstruction);
                    assert!(work.blocks_voluntary_movement(E.id));
                    assert_eq!(work.next_segment(2, Uninterrupted), Ok(Minefield));
                    assert_eq!(work.project(), project);
                    assert!(!work.blocks_voluntary_movement(E.id));
                }
            }
        }
    }

    #[test]
    fn no_inferred_water_charge_for_prolonged_hot_work() {
        let mut stock = STOCK;
        let mut work = Work::start(
            1,
            Site {
                weather: Weather::Hot,
                ..SITE
            },
            DummyMinefield,
            E,
            None,
            &mut stock,
        )
        .unwrap();
        assert_eq!(
            work.next_segment(2, StormOrPinInPlace),
            Err(Error::UnsupportedConditions)
        );
        assert_eq!(work.marker(), UnderConstruction);
        assert_eq!(
            stock,
            Stock {
                stores: 27,
                ammo: 15,
                water: 0
            }
        );
    }

    #[test]
    fn each_shortage_rejects_without_partial_debit() {
        for (project, stock) in [
            (RealMinefield, Stock { ammo: 14, ..STOCK }),
            (
                RealMinefield,
                Stock {
                    stores: 14,
                    ..STOCK
                },
            ),
            (DummyMinefield, Stock { stores: 2, ..STOCK }),
            (DummyMinefield, Stock { water: 9, ..STOCK }),
            (
                Fortification,
                Stock {
                    stores: 29,
                    ..STOCK
                },
            ),
        ] {
            let mut balance = stock;
            let fort = project == Fortification;
            let site = Site {
                weather: if fort { Weather::Normal } else { Weather::Hot },
                ..SITE
            };
            assert_eq!(
                Work::start(1, site, project, E, fort.then_some(I), &mut balance).err(),
                Some(Error::InsufficientStock)
            );
            assert_eq!(balance, stock);
        }
    }

    #[test]
    fn no_credit_for_interrupted_stage_or_replayed_boundary() {
        let mut stock = STOCK;
        let mut work = Work::start(1, SITE, Fortification, E, Some(I), &mut stock).unwrap();
        assert_eq!(work.next_segment(2, Uninterrupted), Ok(UnderConstruction));
        for stage in [1, 2, 4] {
            assert_eq!(
                work.next_segment(stage, Uninterrupted),
                Err(Error::WrongSegment)
            );
        }
        assert_eq!(
            work.next_segment(3, Unsupported),
            Err(Error::UnsupportedConditions)
        );
        assert_eq!(
            work.next_segment(3, StormOrPinInPlace),
            Ok(UnderConstruction)
        );
        assert_eq!(work.next_segment(4, Uninterrupted), Ok(UnderConstruction));
        assert_eq!(
            work.next_segment(5, Uninterrupted),
            Ok(Marker::Fortification(1))
        );
        assert_eq!(stock, Stock { stores: 0, ..STOCK });
    }

    #[test]
    fn cp_or_cessation_halts_without_completion_or_refund() {
        for report in [SpentCpOrLeft, Ceased] {
            let mut stock = STOCK;
            let mut work = Work::start(3, SITE, RealMinefield, E, None, &mut stock).unwrap();
            assert_eq!(work.next_segment(4, report), Ok(Halted));
            assert_eq!(
                work.next_segment(5, Uninterrupted),
                Err(Error::WrongSegment)
            );
            assert_eq!(work.marker(), Halted);
            assert!(!work.blocks_voluntary_movement(E.id));
            assert_eq!(
                stock,
                Stock {
                    stores: 15,
                    ammo: 0,
                    water: 10
                }
            );
        }
    }

    #[test]
    fn excluded_sites_and_crews_do_not_spend() {
        let mut stock = STOCK;
        let mut reject = |site, project, engineer, infantry| {
            assert!(Work::start(1, site, project, engineer, infantry, &mut stock).is_err());
            assert_eq!(stock, STOCK);
        };
        for site in [
            Site {
                major_city: true,
                ..SITE
            },
            Site {
                enemy_controlled_or_zoc: true,
                ..SITE
            },
            Site {
                stacking_ok: false,
                ..SITE
            },
            Site {
                other_construction: true,
                ..SITE
            },
            Site {
                minefield_present: true,
                ..SITE
            },
            Site {
                terrain: Terrain::SaltMarsh,
                ..SITE
            },
            Site {
                terrain: Terrain::Other,
                ..SITE
            },
            Site {
                weather: Weather::Rainstorm,
                ..SITE
            },
            Site {
                weather: Weather::Sandstorm,
                ..SITE
            },
        ] {
            reject(site, Fortification, E, Some(I));
            reject(site, RealMinefield, E, None);
            reject(site, DummyMinefield, E, None);
        }
        reject(
            Site {
                terrain: Terrain::Rough,
                ..SITE
            },
            RealMinefield,
            E,
            None,
        );
        reject(
            Site {
                fort_level: 2,
                ..SITE
            },
            Fortification,
            E,
            Some(I),
        );
        reject(
            Site {
                weather: Weather::Hot,
                ..SITE
            },
            Fortification,
            E,
            Some(I),
        );
        reject(SITE, Fortification, E, None);
        reject(
            SITE,
            RealMinefield,
            Worker {
                role: AxisEngineerHq,
                ..E
            },
            None,
        );
        for unit in [
            Worker { role: Other, ..E },
            Worker { pinned: true, ..E },
            Worker {
                committed_elsewhere: true,
                ..E
            },
            Worker {
                spent_cp: true,
                ..E
            },
            Worker { hex: "B1220", ..E },
            I,
        ] {
            reject(SITE, DummyMinefield, unit, None);
        }
        for unit in [
            Worker {
                role: InfantryBattalion { toe: 2 },
                ..I
            },
            Worker { id: E.id, ..I },
            Worker {
                committed_elsewhere: true,
                ..I
            },
            Worker { hex: "B1220", ..I },
            Worker { pinned: true, ..I },
            Worker {
                spent_cp: true,
                ..I
            },
        ] {
            reject(SITE, Fortification, E, Some(unit));
        }
    }
}
