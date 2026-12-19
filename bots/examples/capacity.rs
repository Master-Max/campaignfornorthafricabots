//! Private host traces for separate P1–2 and C1–2/C4 exercises.
//! Assume eligible carriers, storage, control and supplied ground crews.
//! One port interval and one independent land maintenance window.
use cna_bots::capacity::{self, manifest, prioritize, Cargo, FieldView, PortView, Shipment};
use cna_engine::{
    airfields::{
        AirSeat, Aircraft, Allocate, Class, Facility, Nation, Period, Plane, Readiness, Slot,
        Squadron,
    },
    ports::{Direction::*, Port, PortStage, Supplies},
    Side,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Harbor {
    pub owner: Side,
    pub stage: PortStage,
    pub inbound: Supplies,
    pub shore: Supplies,
    pub outbound: Supplies,
    pub export_fuel: u32,
}

impl Harbor {
    pub fn new(stage: PortStage, inbound: Supplies, fuel: u32) -> Self {
        Self {
            owner: Side::Commonwealth,
            stage,
            inbound,
            shore: Supplies {
                fuel,
                ..Default::default()
            },
            outbound: Supplies::default(),
            export_fuel: fuel,
        }
    }

    pub fn view(&self, actor: Side) -> Option<PortView> {
        (actor == self.owner).then(|| {
            let Supplies {
                ammo,
                stores,
                fuel,
                water,
            } = self.inbound;
            PortView {
                inbound: Cargo {
                    ammo,
                    stores,
                    fuel,
                    water,
                },
                remaining_24ths: self.stage.remaining_24ths(),
                export_fuel: self.export_fuel.min(self.shore.fuel),
            }
        })
    }

    pub fn submit(&mut self, actor: Side, order: Shipment) -> Result<(), &'static str> {
        let view = self.view(actor).ok_or("unauthorized")?;
        match order {
            Shipment::Unload(Cargo {
                ammo,
                stores,
                fuel,
                water,
            }) => self
                .stage
                .handle(
                    Unload,
                    &mut self.shore,
                    &mut self.inbound,
                    Supplies {
                        ammo,
                        stores,
                        fuel,
                        water,
                    },
                )
                .map_err(|_| "handling rejected")?,
            Shipment::LoadFuel(fuel) => {
                if fuel > view.export_fuel {
                    return Err("outside export stock");
                }
                self.stage
                    .handle(
                        Load,
                        &mut self.shore,
                        &mut self.outbound,
                        Supplies {
                            fuel,
                            ..Default::default()
                        },
                    )
                    .map_err(|_| "handling rejected")?;
                self.export_fuel -= fuel;
            }
        }
        Ok(())
    }

    pub fn run(&mut self) -> Vec<(PortView, Option<Shipment>)> {
        let mut trace = Vec::new();
        loop {
            let view = self.view(self.owner).unwrap();
            let order = manifest(view);
            trace.push((view, order));
            let Some(order) = order else { return trace };
            self.submit(self.owner, order).unwrap();
        }
    }
}

pub fn benghazi(fuel: u32) -> Harbor {
    Harbor::new(
        PortStage::new(Port::Benghazi, 1).unwrap(),
        Supplies {
            ammo: 200,
            stores: 32,
            fuel: 4,
            water: 3,
        },
        fuel,
    )
}

pub fn roster(sizes: &[(usize, usize)]) -> Vec<Squadron> {
    sizes
        .iter()
        .enumerate()
        .map(|(index, &(regular, reserve))| {
            let sgsu = format!("S{index}");
            let nation = Nation::Italian;
            let planes = (0..regular + reserve)
                .map(|i| Plane {
                    id: format!("{sgsu}-{i}"),
                    nation,
                    kind: Aircraft::Fighter,
                    slot: if i < regular {
                        Slot::Ready
                    } else {
                        Slot::Reserve
                    },
                })
                .collect();
            Squadron {
                sgsu,
                nation,
                class: Class::Fighter,
                planes,
            }
        })
        .collect()
}

pub const FIELD: &str = "01";
pub const OWNER: AirSeat = AirSeat::Axis;

pub type AirTrace = Vec<(FieldView, Option<Allocate>)>;

pub fn service(
    facility: Facility,
    roster: Vec<Squadron>,
) -> Result<(Readiness, AirTrace), cna_engine::airfields::Error> {
    let mut state = Readiness::new(
        FIELD.into(),
        OWNER,
        facility,
        Period::From1940ThroughJune1941,
        roster.clone(),
    )?;
    let levels = match facility {
        Facility::Airfield { level } => usize::from(level),
        Facility::LandingStrip { intact } => usize::from(intact),
        Facility::UpgradingStrip => unreachable!("rejected at setup"),
    };
    let mut trace = Vec::new();
    loop {
        let done = state.allocations(OWNER)?;
        let mut view = FieldView {
            free_levels: levels,
            waiting: Vec::new(),
        };
        for s in &roster {
            if s.planes.iter().any(|p| done.contains(&p.id)) {
                // This host only submits complete squadrons.
                view.free_levels -= 1;
                continue;
            }
            let ids = |slot| {
                s.planes
                    .iter()
                    .filter(|p| p.slot == slot)
                    .map(|p| p.id.clone())
                    .collect()
            };
            view.waiting.push(capacity::Squadron {
                sgsu: s.sgsu.clone(),
                regular: ids(Slot::Ready),
                reserve: ids(Slot::Reserve),
            });
        }
        let order = prioritize(&view).map(|s| Allocate {
            facility: FIELD.into(),
            sgsu: s.sgsu.clone(),
            planes: s.regular.iter().chain(&s.reserve).cloned().collect(),
        });
        trace.push((view, order.clone()));
        let Some(order) = order else {
            return Ok((state, trace));
        };
        state.allocate(OWNER, &order)?;
    }
}

#[allow(dead_code)]
fn main() {
    let mut port = benghazi(9);
    for (_, order) in port.run() {
        println!("Port {order:?}");
    }
    let (_, trace) = service(
        Facility::Airfield { level: 3 },
        roster(&[(1, 0), (9, 3), (4, 1), (8, 0), (3, 0), (6, 0)]),
    )
    .unwrap();
    for (_, order) in trace {
        println!("Airfield {order:?}");
    }
}
