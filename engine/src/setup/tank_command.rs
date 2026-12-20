//! §64.3 imports §60.31. One host-selected interpretation of the printed
//! deployment, before optional §59.2 regrouping except the sealed Pescatori
//! choice. Rebuild the assessed OA slice with python -m campaign.tank_command_setup.
//! No movement, counter verification, later transfers or truck duties.

use super::{libyan_deployment::Finalized, FirstLine, Placement, Record, Seat, Setup};
use crate::{
    occupancy::Member,
    stacking::{self, Level, Unit},
    Side,
};

const PANEL: &str = include_str!("../../fixtures/tank-command.tsv");
const ARESCA: &str = "Aresca Regt";
const TRVLI: &str = "Trivoli Regt";
const PESCATORI: &str = "2nd Libyan Infantry HQᴱ";

/// setup/aresca-battalion. Retain this host input even when stacking agrees.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reading {
    /// Read the exception as XXI, following the assigned OA battalion.
    RetainXxi,
    /// Additional detachment from Bardia. XX uses Aresca's one extra
    /// attachment (§19.5, p. 101, September 046). No destination for XXI.
    AttachXx,
    /// §59.2 Det subtracts assigned subordinates only. None matches XX.
    StrictSubtraction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    UnsupportedSetup,
    Unavailable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry<'a> {
    pub row: &'static str,
    pub abbreviation: &'static str,
    /// Sole catalog match, still unverified, including IX(L).
    pub candidate: &'static str,
    /// Immediate OA parent abbreviation, even while serving elsewhere.
    pub assigned_to: Option<&'static str>,
    /// Actual representing parent (§§19.11–14, 19.28, September 045).
    pub attached_to: Option<&'a Record>,
    /// Existing host record where listed separately in Setup. IX(L)
    /// references the sealed Pescatori roster itself, never a new counter.
    pub record: Option<&'a Record>,
    /// None means the opening location is unresolved.
    pub hex: Option<&'static str>,
    pub code: &'static str,
    pub weapon: &'static str,
    /// Whole OA row, never a stacking charge or necessarily local strength.
    pub oa_toe: u16,
    /// Note c sends one company to Maletti, with no specified TOE split.
    /// Neither side of this split can claim the entire battalion.
    pub company_attached_to: Option<&'a Record>,
}

impl Entry<'_> {
    pub fn local_toe(&self) -> Option<u16> {
        (self.hex.is_some() && self.company_attached_to.is_none()).then_some(self.oa_toe)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct View<'a> {
    pub reading: Reading,
    pub entries: Vec<Entry<'a>>,
    /// §9.12 or §§9.26–28, Aresca group only. Excludes optional extras.
    pub aresca_unit: Unit,
    pub aresca_trucks: FirstLine,
    /// §60.31 Bardia also has its own garrison and a shared truck grant.
    /// No truck split or exact Trvli stacking value inferred.
    pub bardia_garrison: &'a Record,
    pub bardia_trucks: FirstLine,
}

impl<'a> View<'a> {
    /// Command rows at this hex, including represented attachments.
    /// Count only independent counters for stacking. The note c company
    /// is described on LX(L), never as a second battalion here.
    pub fn at<'v>(&'v self, hex: &'v str) -> impl Iterator<Item = &'v Entry<'a>> {
        self.entries.iter().filter(move |e| e.hex == Some(hex))
    }
}

/// Trusted host keeps the original reading and compares the reconstructed
/// command on recovery. Only hand out the authenticated owner's view.
#[derive(Eq, PartialEq)]
pub struct TankCommand<'a>(View<'a>);

use Error::UnsupportedSetup;

fn listed<'a>(owner: &Seat<'a>, name: &str, hex: &'static str) -> Result<&'a Record, Error> {
    owner
        .owned()
        .find(|r| {
            r.name == name
                && r.arrives == "D"
                && r.placement == Placement::Hex(hex)
                && r.attached_to.is_none()
        })
        .ok_or(UnsupportedSetup)
}

fn grant(owner: &Seat<'_>, hex: &'static str, medium: u16, heavy: u16) -> Result<FirstLine, Error> {
    owner
        .first_line()
        .find(|g| {
            g.location == Placement::Hex(hex) && (g.light, g.medium, g.heavy) == (0, medium, heavy)
        })
        .copied()
        .ok_or(UnsupportedSetup)
}

fn bind_entry<'a>(
    line: &'static str,
    owner: &Seat<'a>,
    deployment: Finalized<'a>,
    reading: Reading,
) -> Result<Entry<'a>, Error> {
    let fields: Vec<_> = line.split('\t').collect();
    let [row, abbreviation, parent, note, code, points, weapon, candidate] = fields[..] else {
        return Err(UnsupportedSetup);
    };
    let oa_toe = super::number(points).map_err(|_| UnsupportedSetup)?;
    // §§4.45, 59.2. Only the three HQs and note b battalions
    // have explicit Setup rows. Resolve the others through their
    // actual HQ, including the extra §19.5 attachment if selected.
    let (name, hex, host) = match (abbreviation, note) {
        ("LTC", "-") => (Some("Libyan Tank Command"), Some("C4807"), None),
        ("Aresca", "-") => (Some(ARESCA), Some("C3919"), None),
        ("Trvli", "-") => (Some(TRVLI), Some("C4321"), None),
        ("LXII(L)", "b") => (
            Some("LXII(L) Tank Bn"),
            Some("C3918"),
            Some("62nd Marmarica Div HQ"),
        ),
        ("LXIII(L)", "b") => (
            Some("LXIII(L) Tank Bn"),
            Some("C4120"),
            Some("63rd Cirene Div HQ"),
        ),
        ("I(M)", "b") => (Some(abbreviation), Some("C4218"), Some("1 CCNN Div")),
        ("II(M)", "b") => (Some(abbreviation), Some("C3617"), Some("Maletti Div")),
        ("IX(L)", "b") => (Some(abbreviation), Some("C3920"), Some(PESCATORI)),
        ("XXI(L)", "-") if reading != Reading::RetainXxi => (None, None, None),
        ("XXI(L)", "-") => (None, Some("C3919"), Some(ARESCA)),
        ("XX(L)", "-") if reading == Reading::AttachXx => (None, Some("C3919"), Some(ARESCA)),
        ("XX(L)" | "LXI(L)", "-") | ("LX(L)", "c") => (None, Some("C4321"), Some(TRVLI)),
        _ => return Err(UnsupportedSetup),
    };
    let formation = match parent {
        "-" => None,
        "LTC" => Some("LTC"),
        "Aresca" => Some("Aresca/LTC"),
        "Trvli" => Some("Trvli/LTC"),
        _ => return Err(UnsupportedSetup),
    };
    let mut attached_to = host
        .map(|h| listed(owner, h, hex.ok_or(UnsupportedSetup)?))
        .transpose()?;
    let mut record = None;
    if let Some(name) = name {
        let r = owner.find(candidate).map_err(|_| UnsupportedSetup)?;
        if r.name != name
            || r.label != Some(abbreviation)
            || r.faction != "Italian"
            || r.arrives != "D"
            || r.placement != Placement::Hex(hex.ok_or(UnsupportedSetup)?)
            || r.formation != formation
            || r.attached_to != host
            || r.code.is_some_and(|v| v != code)
            || r.deployed_toe.is_some_and(|v| v != oa_toe)
            || (matches!(abbreviation, "LXII(L)" | "LXIII(L)" | "IX(L)") && r.toe.is_none())
            || r.toe.is_some_and(|v| v != format!("{points} x {weapon}"))
        {
            return Err(UnsupportedSetup);
        }
        record = Some(r);
        if abbreviation == "IX(L)" {
            let roster = &deployment.axis().roster;
            record = Some(
                roster
                    .iter()
                    .find(|&unit| unit == r)
                    .ok_or(UnsupportedSetup)?,
            );
            attached_to = Some(
                roster
                    .iter()
                    .find(|unit| Some(*unit) == attached_to)
                    .ok_or(UnsupportedSetup)?,
            );
        }
    } else if owner
        .owned()
        .any(|r| r.candidates.contains(&candidate) || r.label == Some(abbreviation))
    {
        return Err(UnsupportedSetup);
    }
    Ok(Entry {
        row,
        abbreviation,
        candidate,
        assigned_to: super::optional(parent),
        attached_to,
        record,
        hex,
        code,
        weapon,
        oa_toe,
        company_attached_to: if note == "c" {
            Some(listed(owner, "Maletti Div", "C3617")?)
        } else {
            None
        },
    })
}

impl<'a> TankCommand<'a> {
    pub fn opening(
        setup: &'a Setup,
        deployment: Finalized<'a>,
        reading: Reading,
    ) -> Result<Self, Error> {
        let owner = setup.seat(Side::Axis);
        let mut entries = Vec::<Entry>::new();
        for line in PANEL.lines().skip(1) {
            let entry = bind_entry(line, &owner, deployment, reading)?;
            if entries
                .iter()
                .any(|e| e.candidate == entry.candidate || e.abbreviation == entry.abbreviation)
            {
                return Err(UnsupportedSetup);
            }
            entries.push(entry);
        }
        if entries.len() != 12
            || owner
                .owned()
                .filter(|r| r.placement == Placement::Hex("C3919"))
                .count()
                != 1
        {
            return Err(UnsupportedSetup);
        }
        let aresca_unit = classify(&entries)?;
        Ok(Self(View {
            reading,
            entries,
            aresca_unit,
            aresca_trucks: grant(&owner, "C3919", 5, 5)?,
            bardia_garrison: listed(&owner, "Bardia Garrison", "C4321")?,
            bardia_trucks: grant(&owner, "C4321", 20, 0)?,
        }))
    }

    pub fn view(&self, authenticated: Side) -> Result<&View<'a>, Error> {
        if authenticated != Side::Axis {
            return Err(Error::Unavailable);
        }
        Ok(&self.0)
    }

    /// Host evidence for reply::Facts::one_retained only. Reject reuse of
    /// any command candidate as a separate extra. The reply still checks
    /// actual extras, capacity, intervening changes and all other facts.
    pub fn one_retained(&self, extras: &[Member]) -> bool {
        self.0.aresca_unit == Unit::BrigadeShell
            && !extras.iter().any(|m| {
                self.0.entries.iter().any(|e| {
                    m.id == e.candidate
                        || m.id == e.abbreviation
                        || e.record.is_some_and(|r| m.id == r.name)
                })
            })
    }
}

// §§9.12, 9.25–28, 19.6. No need to decide between plausible 3, 4 or 5
// battalion maxima for this one shell (fixtures/aresca-occupancy.md).
fn classify(entries: &[Entry<'_>]) -> Result<Unit, Error> {
    let mut attached = entries
        .iter()
        .filter(|e| e.attached_to.is_some_and(|h| h.name == ARESCA));
    let Some(bn) = attached.next() else {
        return Ok(Unit::EmptyHq);
    };
    if attached.next().is_some()
        || bn.hex != Some("C3919")
        || bn.code != "k"
        || bn.weapon != "CV33"
        || bn.local_toe() != Some(9)
        || !(3..=5).all(|max| stacking::is_shell(Level::Brigade, max, 1, 0) == Ok(true))
    {
        return Err(UnsupportedSetup);
    }
    Ok(Unit::BrigadeShell)
}

#[cfg(test)]
mod tests;
