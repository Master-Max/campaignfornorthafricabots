//! §§8.33–37, 8.51–56, 9.31–35, 19.44. One connected track stop
//! only. Never fall back to Clear (4 BP and an unresolved §21 check).
use super::*;

impl Window<'_> {
    pub(super) fn departure(&self, timing: Detachment) -> Result<Departure, Error> {
        let fail = Error::Unconfirmed;
        let source = self.axis();
        let audit = self.paid.original.closed.audit();
        let water = audit.opening.users;
        let mut italian = audit.after;
        let mut accounts = self.accounts;
        if !italian.water_distributed
            || water.tanks != 9
            || !matches!(timing, Detachment::BothPay | Detachment::IxOnly)
            || (timing == Detachment::BothPay
                && (water.artillery, water.hq_guns, water.light, water.medium) != (12, 2, 15, 15))
        {
            return Err(fail);
        }
        let mut axis = AxisState {
            roster: source.roster.clone(),
            truck_recipient: source.truck_recipient,
            division_trucks: source.division_trucks,
            aresca_trucks: source.aresca_trucks,
            occupancy: source.occupancy.clone(),
        };
        let ix = self.paid.reaction(self.clock()).ok_or(fail)?.attached_ix;
        let front = ix.front().ok_or(fail)?;
        let record = axis.roster.iter_mut().find(|r| *r == ix).ok_or(fail)?;
        record.attached_to = None;
        record.placement = Placement::Hex(TO);

        let board = &mut axis.occupancy;
        if board.members.iter().any(|m| m.id == front)
            || !matches!(Geography::atlas().side(FROM, TO), Ok(Features::Assessed(s))
                if !s.uncertain && s.high_side.is_none() && s.marks == ["track"])
            || !separated(TARGET, TO)
        {
            return Err(fail);
        }
        // Temporary seventh SP only in transit. Count both ends'
        // on-route users, including a prior VI stop, separately from
        // the final six-SP terrain capacity.
        let occupant = Occupant {
            unit: Unit::Battalion,
            position: Position::OnRoute,
        };
        board.members.push(Member {
            id: front.into(),
            hex: FROM.into(),
            occupant,
        });
        let leaving: Vec<_> = board
            .members
            .iter()
            .filter(|m| m.hex == FROM)
            .map(|m| m.occupant)
            .collect();
        stacking::check(
            Terrain::Clear,
            AirSite::None,
            Instant::FriendlyTransit,
            Route::MotorizedTrack,
            &leaving,
        )
        .map_err(|_| fail)?;
        board
            .check(&occupancy::Order {
                expected_revision: board.revision,
                members: vec![front.into()],
                origin: FROM.into(),
                entries: vec![occupancy::Entry {
                    hex: TO.into(),
                    route: Route::MotorizedTrack,
                }],
            })
            .map_err(|_| fail)?;
        board.members.last_mut().ok_or(fail)?.hex = TO.into();
        board.revision = board.revision.checked_add(1).ok_or(fail)?;

        // §49.13 per tank, whole five-CP movement group. Detachment
        // consumes CP only. No further water draw, fuel source or ammo.
        let cost = halfaya::quote(&[FROM, TO]).map_err(|_| fail)?;
        let bill = movement::quote(&[cost.half_cp], 1, 1).map_err(|_| fail)?;
        for tank in &mut italian.tank_fuel {
            *tank = tank.checked_sub(bill.fuel).ok_or(fail)?;
            accounts.fuel_spent += bill.fuel;
        }
        accounts.ix = accounts
            .ix
            .spend(Spend::ExemptMove, 2)
            .and_then(|a| a.spend(Spend::ExemptMove, bill.half_cp))
            .map_err(|_| fail)?;
        if timing == Detachment::BothPay {
            accounts.division = accounts
                .division
                .spend(Spend::ExemptMove, 2)
                .map_err(|_| fail)?;
        }
        accounts.parent_stopped = true;
        let stop = accounts.stage.stop(cost.half_bp).map_err(|_| fail)?;
        if stop.roll_column().is_some() {
            return Err(Error::DrawRequired);
        }
        accounts.stage = stop.resolve(None).map_err(|_| fail)?.next;
        Ok(Departure {
            axis,
            italian,
            accounts,
        })
    }
}
