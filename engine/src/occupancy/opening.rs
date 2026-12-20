//! §64.3 imports the §60.41 C3721 deployment. Only independent departures
//! to C3821, one whole counter at a time. See fixtures/opening-stack.md.
//! The printed village stack may only shrink. No return, general village
//! capacity, end-of-segment validation or simultaneous exchange is inferred.
//!
//! The host owns this ledger, vehicle facts, clearance and replay records.
//! Only the authenticated Commonwealth view goes to a policy. The host
//! must stage this alongside §48 eligibility, actual first-line assignments,
//! weather, contact, CP, supply and breakdown before committing a move.

use super::{
    AirSite, Clearance, Error, Hex, Member, Occupant, Position, Route, Terrain, Timing, Unit,
    Usage, View,
};
use crate::{
    geography::{EntryCost, Features, Geography},
    halfaya,
    setup::{Placement, Setup},
    Side,
};

const FROM: &str = "C3721";
const TO: &str = "C3821";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Approach {
    Track,
    Bypass,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub expected_revision: u64,
    pub front: String,
    pub approach: Approach,
}

/// Host finding for the whole mover (§8.34). Even empty attached trucks
/// make this a vehicle movement. They add no points (§9.29).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Traffic {
    FootOnly,
    IncludesVehicles,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    /// Base terrain only. BP are a terrain value, not an assessed charge.
    pub base: EntryCost,
    pub destination: Usage,
    pub after: View,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub order: Order,
    pub traffic: Traffic,
    pub clearance: Clearance,
    pub receipt: Receipt,
}

pub struct Opening {
    current: View,
    journal: Vec<Record>,
}

// §8.33–34, §8.37 r01/r14 notes 7–8, §§8.46–47, September 021.
// On this one checked Clear crossing both movement columns agree. Ignore
// unfinished rail. No other Halfaya edge or unassessed bypass is supported.
fn base_cost(approach: Approach) -> Result<EntryCost, Error> {
    let map = Geography::atlas();
    if !matches!(map.hex(FROM).map(|h| h.points()), Ok(Features::Provisional(marks))
        if marks.iter().any(|m| m.kind == "village_bir"))
        || !matches!(map.hex(TO).map(|h| h.points()), Ok(Features::CheckedAbsent))
        || !matches!(map.side(FROM, TO), Ok(Features::Assessed(edge))
            if !edge.uncertain && edge.high_side.is_none() && edge.marks == ["track"])
    {
        return Err(Error::Unsupported);
    }
    // quote verifies board adjacency, both checked fills and the track price.
    let track = halfaya::quote(&[FROM, TO]).map_err(|_| Error::Unsupported)?;
    Ok(match approach {
        Approach::Track => track,
        Approach::Bypass => EntryCost {
            half_cp: 4,
            half_bp: 8,
        },
    })
}

impl Opening {
    /// The trusted snapshot supplies all other friendly traffic at C3821,
    /// empty at printed deployment. Support independent full battalions
    /// and one aggregated convoy only. No other traffic at C3721.
    pub fn new(setup: &Setup, mut destination: Vec<Member>) -> Result<Self, Error> {
        base_cost(Approach::Track)?;
        let mut convoy = false;
        for m in &destination {
            if m.hex != TO || m.occupant.position == Position::UnderConstruction {
                return Err(Error::InvalidSetup);
            }
            match m.occupant.unit {
                Unit::Battalion => {}
                Unit::Convoy(_) if !convoy => convoy = true,
                _ => return Err(Error::InvalidSetup),
            }
        }

        // §§9.21–29 and 9.4 p.97. OA pp.117/122 and p.133. Two full
        // battalion equivalents (6/8 and 3/3), detached from any HQ.
        let owner = setup.seat(Side::Commonwealth);
        let mut origin = Vec::new();
        for r in owner
            .owned()
            .filter(|r| matches!(r.placement, Placement::Hex(FROM | TO)))
        {
            if r.placement != Placement::Hex(FROM) || r.attached_to.is_some() || r.arrives != "D" {
                return Err(Error::InvalidSetup);
            }
            let unit = match (r.label, r.toe, r.formation) {
                (Some("1 RNF"), Some("N"), None) => Unit::Battalion,
                (Some("3 RHA"), Some("6 x 2-pounders"), Some("7Spt/7")) => Unit::Artillery,
                _ => return Err(Error::InvalidSetup),
            };
            origin.push(Member {
                id: r.front().ok_or(Error::InvalidSetup)?.into(),
                hex: FROM.into(),
                // Count both against origin traffic, the conservative case.
                occupant: Occupant {
                    unit,
                    position: Position::OnRoute,
                },
            });
        }
        if origin.len() != 2 || origin[0].occupant.unit == origin[1].occupant.unit {
            return Err(Error::InvalidSetup);
        }
        origin.append(&mut destination);
        let current = View {
            revision: 0,
            members: origin,
            hexes: [(FROM, Terrain::VillageBirOasis), (TO, Terrain::Clear)]
                .map(|(id, terrain)| Hex {
                    id: id.into(),
                    terrain,
                    site: AirSite::None,
                })
                .into(),
        };
        current.validate_inventory()?;
        // chart-8-37/r11-stacking stays disputed. Check road space for
        // the largest departing stack without claiming a village stop.
        current.usage(
            &current.hexes[0],
            Timing::FriendlyTransit,
            Route::MotorizedTrack,
        )?;
        current.usage(&current.hexes[1], Timing::AllStopped, Route::NoClaim)?;
        Ok(Self {
            current,
            journal: Vec::new(),
        })
    }

    pub fn view(&self, actor: Side) -> Result<&View, Error> {
        if actor != Side::Commonwealth {
            return Err(Error::WrongSeat);
        }
        Ok(&self.current)
    }

    /// Host preview, with no commitment or permission to move.
    pub fn preview(&self, actor: Side, order: &Order, traffic: Traffic) -> Result<Receipt, Error> {
        let view = self.view(actor)?;
        if view.revision != order.expected_revision {
            return Err(Error::StaleRevision);
        }
        let mut after = view.clone();
        let mover = after
            .members
            .iter_mut()
            .find(|m| m.id == order.front && m.hex == FROM)
            .ok_or(Error::InvalidSelection)?;
        if mover.occupant.unit == Unit::Artillery && traffic == Traffic::FootOnly {
            return Err(Error::Unsupported);
        }
        mover.hex = TO.into();
        // §9.33: every track stop counts for later vehicle claims. Foot
        // arrivals themselves test only the terrain limit.
        let claim = match order.approach {
            Approach::Track => {
                mover.occupant.position = Position::OnRoute;
                match traffic {
                    Traffic::FootOnly => Route::NoClaim,
                    Traffic::IncludesVehicles => Route::MotorizedTrack,
                }
            }
            Approach::Bypass => {
                mover.occupant.position = Position::OffRoute;
                Route::NoClaim
            }
        };
        let destination = after.usage(&after.hexes[1], Timing::AllStopped, claim)?;
        after.revision = after
            .revision
            .checked_add(1)
            .ok_or(Error::RevisionOverflow)?;
        Ok(Receipt {
            base: base_cost(order.approach)?,
            destination,
            after,
        })
    }

    /// Host only, after independently clearing this exact order and profile.
    pub fn apply(
        &mut self,
        actor: Side,
        order: Order,
        traffic: Traffic,
        clearance: Clearance,
    ) -> Result<Receipt, Error> {
        self.view(actor)?;
        if !clearance.geography || !clearance.pricing || !clearance.contact {
            return Err(Error::Unsupported);
        }
        let receipt = self.preview(actor, &order, traffic)?;
        self.current = receipt.after.clone();
        self.journal.push(Record {
            order,
            traffic,
            clearance,
            receipt: receipt.clone(),
        });
        Ok(receipt)
    }

    /// Host only. Accepted Commonwealth departures and private inputs.
    pub fn journal(&self) -> &[Record] {
        &self.journal
    }

    /// Rebuild from trusted original traffic and an independent terminal
    /// revision. An inconsistent receipt is an invalid replay input.
    /// The host authenticates the journal and its movement facts separately.
    pub fn replay(
        setup: &Setup,
        destination: Vec<Member>,
        journal: &[Record],
        terminal: u64,
    ) -> Result<Self, Error> {
        let mut state = Self::new(setup, destination)?;
        for r in journal {
            if state.apply(Side::Commonwealth, r.order.clone(), r.traffic, r.clearance)?
                != r.receipt
            {
                return Err(Error::InvalidSetup);
            }
        }
        if state.current.revision != terminal {
            return Err(Error::StaleRevision);
        }
        Ok(state)
    }
}

#[cfg(test)]
mod tests;
