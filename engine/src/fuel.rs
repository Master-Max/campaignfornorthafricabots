//! Referee-only whole Fuel Points for one ordinary land consumer (PDF p. 67).
//! The host establishes eligibility (§49.12), control/access (§49.19 permits
//! captured fuel), movement legality, current origin, cargo identity and
//! completed off-loading. Use one payment per segment before moving. The host
//! tracks distance since replenishment (§49.15) and commits movement and fuel
//! together. No player-visible ledger or authority to inspect enemy stocks.
//!
//! Bills come from outside this module. §49.13's 12 CP tank example and the
//! §49.19 chart (PDF p. 106, 2 CP at rate 4 gives 1.6 per vehicle) leave
//! fuel/rounding and fuel/segments open. September print p. 2 col. 3 §§49.1,
//! 49.13 assign trucks and Recce/AC rate 1 and narrow the note to land.
//! Excludes §49.17 emergency siphoning, §49.2 transport, September §49.4
//! combat and water (§52.44, PDF p. 68).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidQuantity,
    FractionalCapacity,
    Overflow,
    OverCapacity,
    MissingHex,
    WrongHex,
    OffloadRequired,
    InsufficientFuel,
    UnsupportedMixedPayment,
    InvalidMonth,
    FractionalHotLoss,
}

/// §49.14 for one homogeneous group. Require a whole rating per TOE point
/// before multiplying by strength. Never round a fractional tank up.
pub fn capacity(cpa: u32, rate: u32, strength: u32) -> Result<u32, Error> {
    if cpa == 0 || rate == 0 || strength == 0 {
        return Err(Error::InvalidQuantity);
    }
    let product = u64::from(cpa) * u64::from(rate);
    if product % 5 != 0 {
        return Err(Error::FractionalCapacity);
    }
    u32::try_from(product / 5)
        .ok()
        .and_then(|rating| rating.checked_mul(strength))
        .ok_or(Error::Overflow)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tank {
    capacity: u32,
    points: u32,
}

/// Relative to the current consumer. Only the host can establish that
/// cargo belongs to the moving truck itself (§49.18), even in a convoy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    Dump,
    FirstLineCargo,
    SecondOrThirdLineCargo,
    OwnTruckCargo,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Stock<'a> {
    pub hex: &'a str,
    pub supply: Supply,
    pub points: u32,
}

impl Stock<'_> {
    fn withdraw(&mut self, origin: &str, amount: u32) -> Result<(), Error> {
        if origin.trim().is_empty() || self.hex.trim().is_empty() {
            return Err(Error::MissingHex);
        }
        if self.hex != origin {
            return Err(Error::WrongHex);
        }
        if self.supply == Supply::SecondOrThirdLineCargo {
            return Err(Error::OffloadRequired);
        }
        self.points = self
            .points
            .checked_sub(amount)
            .ok_or(Error::InsufficientFuel)?;
        Ok(())
    }
}

pub enum Payment<'a, 'h> {
    Onboard,
    External(&'a mut Stock<'h>),
    Mixed,
}

impl Tank {
    pub fn new(capacity: u32, points: u32) -> Result<Self, Error> {
        if capacity == 0 {
            return Err(Error::InvalidQuantity);
        }
        if points > capacity {
            return Err(Error::OverCapacity);
        }
        Ok(Self { capacity, points })
    }

    pub fn points(&self) -> u32 {
        self.points
    }

    /// Separate, completed replenishment at zero CP (§49.16). The host must
    /// not synthesize a refill to cover part of a declared segment bill.
    pub fn replenish(
        &mut self,
        origin: &str,
        source: &mut Stock<'_>,
        amount: u32,
    ) -> Result<(), Error> {
        if amount == 0 {
            return Err(Error::InvalidQuantity);
        }
        let next = self.points.checked_add(amount).ok_or(Error::Overflow)?;
        if next > self.capacity {
            return Err(Error::OverCapacity);
        }
        source.withdraw(origin, amount)?;
        self.points = next;
        Ok(())
    }

    /// One explicitly selected source must pay in full. September §49.14
    /// permits direct expenditure beyond capacity. No fallback, pooling or
    /// allocation between balances (fuel/partial-supply).
    pub fn pay(&mut self, origin: &str, bill: u32, payment: Payment<'_, '_>) -> Result<(), Error> {
        if bill == 0 {
            return Err(Error::InvalidQuantity);
        }
        if origin.trim().is_empty() {
            return Err(Error::MissingHex);
        }
        match payment {
            Payment::Onboard => {
                self.points = self
                    .points
                    .checked_sub(bill)
                    .ok_or(Error::InsufficientFuel)?;
                Ok(())
            }
            Payment::External(source) => source.withdraw(origin, bill),
            Payment::Mixed => Err(Error::UnsupportedMixedPayment),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exposure {
    AtSea,
    StoredOnMap,
    InUseOnMap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Stores {
        commonwealth: bool,
        year: u16,
        month: u8,
    },
    HotWeather,
}

/// Return the loss for one recorded level. Host applies once per event to
/// the then-current balance. §49.3 rounds the Stores loss down, including
/// the substituted Commonwealth rate. §29.34 (PDF p. 41) excludes gas
/// actually in use from the additional hot-weather loss. Neither passage
/// explicitly rounds this separate 5% loss, so require whole FP there.
pub fn loss(points: u32, exposure: Exposure, event: Event) -> Result<u32, Error> {
    let percent = match event {
        Event::Stores {
            commonwealth,
            year,
            month,
        } => {
            if !(1..=12).contains(&month) {
                return Err(Error::InvalidMonth);
            }
            if commonwealth && ((1940, 9)..=(1941, 8)).contains(&(year, month)) {
                9
            } else {
                6
            }
        }
        Event::HotWeather if exposure == Exposure::InUseOnMap => return Ok(0),
        Event::HotWeather => 5,
    };
    if exposure == Exposure::AtSea {
        return Ok(0);
    }
    let numerator = u64::from(points) * percent;
    if event == Event::HotWeather && numerator % 100 != 0 {
        return Err(Error::FractionalHotLoss);
    }
    u32::try_from(numerator / 100).map_err(|_| Error::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Error::*;
    use Exposure::*;
    use Supply::*;

    fn stock(supply: Supply, points: u32) -> Stock<'static> {
        Stock {
            hex: "B1219",
            supply,
            points,
        }
    }

    #[test]
    fn ratings_are_exact_per_point() {
        assert_eq!(capacity(15, 4, 1), Ok(12));
        assert_eq!(capacity(15, 4, 3), Ok(36));
        assert_eq!(capacity(12, 1, 5), Err(FractionalCapacity));
        assert_eq!(capacity(15, 0, 1), Err(InvalidQuantity));
        assert_eq!(capacity(u32::MAX, 5, 1), Ok(u32::MAX));
        assert_eq!(capacity(u32::MAX, 5, 2), Err(Overflow));
        assert_eq!(capacity(u32::MAX, u32::MAX, 1), Err(Overflow));
        assert_eq!(Tank::new(12, 13), Err(OverCapacity));
    }

    #[test]
    fn refill_then_consume_printed_tank_bill() {
        let mut tank = Tank::new(12, 3).unwrap();
        let mut dump = stock(Dump, 10);
        tank.replenish("B1219", &mut dump, 9).unwrap();
        assert_eq!((tank.points(), dump.points), (12, 1));
        tank.pay("B1219", 12, Payment::Onboard).unwrap();
        assert_eq!((tank.points(), dump.points), (0, 1));
    }

    #[test]
    fn external_payment_can_exceed_capacity_without_filling_tank() {
        for supply in [Dump, FirstLineCargo, OwnTruckCargo] {
            let mut tank = Tank::new(12, 2).unwrap();
            let mut source = stock(supply, 16);
            tank.pay("B1219", 16, Payment::External(&mut source))
                .unwrap();
            assert_eq!((tank.points(), source.points), (2, 0));
        }
    }

    #[test]
    fn new_segment_requires_a_fresh_origin_check() {
        let mut tank = Tank::new(12, 4).unwrap();
        let mut dump = stock(Dump, 10);
        tank.pay("B1219", 4, Payment::External(&mut dump)).unwrap();
        assert_eq!(
            tank.pay("B1220", 4, Payment::External(&mut dump)),
            Err(WrongHex)
        );
        assert_eq!((tank.points(), dump.points), (4, 6));
        tank.pay("B1220", 4, Payment::Onboard).unwrap();
        assert_eq!((tank.points(), dump.points), (0, 6));
    }

    #[test]
    fn partial_supply_never_implies_an_allocation() {
        let mut tank = Tank::new(12, 2).unwrap();
        let mut dump = stock(Dump, 2);
        assert_eq!(
            tank.pay("B1219", 4, Payment::Mixed),
            Err(UnsupportedMixedPayment)
        );
        assert_eq!(
            tank.pay("B1219", 4, Payment::Onboard),
            Err(InsufficientFuel)
        );
        assert_eq!(
            tank.pay("B1219", 4, Payment::External(&mut dump)),
            Err(InsufficientFuel)
        );
        assert_eq!((tank.points(), dump.points), (2, 2));
    }

    #[test]
    fn origin_and_offload_checked_before_either_operation() {
        for (origin, supply, error) in [
            ("B1220", Dump, WrongHex),
            ("", Dump, MissingHex),
            ("B1219", SecondOrThirdLineCargo, OffloadRequired),
        ] {
            let mut tank = Tank::new(12, 4).unwrap();
            let mut source = stock(supply, 8);
            assert_eq!(tank.replenish(origin, &mut source, 4), Err(error));
            assert_eq!(
                tank.pay(origin, 4, Payment::External(&mut source)),
                Err(error)
            );
            assert_eq!((tank.points(), source.points), (4, 8));
        }
    }

    #[test]
    fn failed_refills_leave_both_levels_unchanged() {
        for (limit, amount, error) in [
            (12, 0, InvalidQuantity),
            (12, 9, OverCapacity),
            (12, 8, InsufficientFuel),
            (u32::MAX, u32::MAX, Overflow),
        ] {
            let mut tank = Tank::new(limit, 4).unwrap();
            let mut dump = stock(Dump, 7);
            assert_eq!(tank.replenish("B1219", &mut dump, amount), Err(error));
            assert_eq!((tank.points(), dump.points), (4, 7));
        }
    }

    #[test]
    fn stores_window_is_inclusive_and_only_for_commonwealth() {
        for (year, month, expected) in [(1940, 8, 6), (1940, 9, 9), (1941, 8, 9), (1941, 9, 6)] {
            for commonwealth in [true, false] {
                let event = Event::Stores {
                    commonwealth,
                    year,
                    month,
                };
                assert_eq!(
                    loss(100, InUseOnMap, event),
                    Ok(if commonwealth { expected } else { 6 })
                );
                assert_eq!(loss(100, AtSea, event), Ok(0));
            }
        }
    }

    #[test]
    fn separate_losses_use_current_level() {
        let stores = Event::Stores {
            commonwealth: false,
            year: 1941,
            month: 2,
        };
        assert_eq!(loss(16, StoredOnMap, stores), Ok(0));
        assert_eq!(loss(17, StoredOnMap, stores), Ok(1));
        assert_eq!(loss(u32::MAX, StoredOnMap, stores), Ok(257_698_037));
        let remaining = 1000 - loss(1000, StoredOnMap, stores).unwrap();
        assert_eq!(loss(remaining, StoredOnMap, Event::HotWeather), Ok(47));
        assert_eq!(
            loss(19, StoredOnMap, Event::HotWeather),
            Err(FractionalHotLoss)
        );
        for exposure in [AtSea, InUseOnMap] {
            assert_eq!(loss(100, exposure, Event::HotWeather), Ok(0));
        }
    }
}
