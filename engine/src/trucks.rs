//! One Logistics Game stock transfer by a homogeneous, operational convoy.
//! The host identifies the acting player, current window, on-map hexes,
//! actual storage and complete balances for one commodity. It supplies only
//! trucks with no other cargo, all sharing one CP history, and no relayed
//! cargo aboard. No movement, draw from a well, consumption, breakdown
//! transfer, scenario setup (§59.4), attachment or off-map boxes (§8.88).
//!
//! §§53.24–25 (PDF p. 69) require unloading before another truck loads
//! and track the original carrier's CPA. We isolate all stock unloaded this
//! Operations Stage until the host starts the next stage. This deliberately
//! leaves even potentially legal same-stage pickups unsupported. Carry that
//! subtotal with the stock across calls and convoys. Never reset it at a stop.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Truck {
    Light,
    Medium,
    Heavy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Supply {
    Ammunition,
    Fuel,
    Stores,
    Water,
}

impl Truck {
    /// §54.2 (pp. 74, 109), confirmed by the p. 180 truck log key.
    /// §52.45 points to “40.2” but the water column is here. Fuel cargo
    /// excludes propulsion fuel. One Truck Point represents ten vehicles
    /// (§53.0), already accounted for by these figures.
    pub fn capacity(self, supply: Supply, truck_points: u32) -> Result<u32, Error> {
        if truck_points == 0 {
            return Err(Error::NoTrucks);
        }
        let [ammo, fuel, stores, water] = match self {
            Self::Light => [2, 50, 6, 40],
            Self::Medium => [4, 120, 15, 100],
            Self::Heavy => [8, 250, 30, 200],
        };
        let per_point = match supply {
            Supply::Ammunition => ammo,
            Supply::Fuel => fuel,
            Supply::Stores => stores,
            Supply::Water => water,
        };
        truck_points.checked_mul(per_point).ok_or(Error::Overflow)
    }

    /// Extended CPA for supply convoys only (§53.22, §54.2 asterisk).
    pub fn convoy_cpa(self) -> u32 {
        match self {
            Self::Light => 40,
            Self::Medium | Self::Heavy => 30,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Storage {
    MajorCity,
    VillageDump,
    OtherDump,
    NonDump,
    Dummy,
    OffMap,
}

impl Storage {
    // §54.13 refers to the chart printed as §54.12, p. 109.
    pub fn limit(self, supply: Supply) -> Result<u32, Error> {
        let [ammo, fuel, stores, water] = match self {
            Self::MajorCity => return Ok(u32::MAX), // Unlimited within the ledger.
            Self::VillageDump => [2500, 8000, 3000, 1000],
            Self::OtherDump => [1500, 5000, 1000, 1000],
            Self::NonDump => [50, 0, 50, 0],
            Self::Dummy | Self::OffMap => return Err(Error::UnsupportedStorage),
        };
        Ok(match supply {
            Supply::Ammunition => ammo,
            Supply::Fuel => fuel,
            Supply::Stores => stores,
            Supply::Water => water,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Window {
    SupplyDistribution,
    OwnTruckConvoyMovement,
    Other,
}

impl Window {
    /// §48 V.C.6 and J (p. 66), §6.3 (p. 96), §§53.21–24.
    /// Price one authorized load or unload. The combat ammo/fuel
    /// exception concerns expenditure, never unloading into stock.
    pub fn handling_cp(self) -> Result<u32, Error> {
        match self {
            Self::SupplyDistribution => Ok(0),
            Self::OwnTruckConvoyMovement => Ok(2),
            Self::Other => Err(Error::UnsupportedWindow),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    SecondLine,
    ThirdLine,
    Attached,
    MixedOrEncumbered,
    Inoperable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Transfer<'a> {
    pub group: Group,
    pub truck: Truck,
    pub truck_points: u32,
    pub truck_hex: &'a str,
    pub stock_hex: &'a str,
    pub storage: Storage,
    pub supply: Supply,
    pub window: Window,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Order {
    Load(u32),
    Unload(u32),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Balances {
    pub aboard: u32,
    /// Total in the hex's storage, including the subtotal below.
    pub stock: u32,
    pub unloaded_this_stage: u32,
    pub cp_spent: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    UnsupportedGroup,
    UnsupportedWindow,
    UnsupportedStorage,
    InvalidHex,
    DifferentHex,
    NoTrucks,
    ZeroQuantity,
    TruckCapacity,
    StockCapacity,
    InvalidStockHistory,
    InsufficientStock,
    InsufficientCargo,
    ConvoyNeedsDump,
    UnsupportedReload,
    ExceedsCpa,
    Overflow,
}

impl Transfer<'_> {
    /// Return replacement balances only on success. One order is one
    /// handling action for the whole group, including a partial load.
    pub fn decide(self, before: Balances, order: Order) -> Result<Balances, Error> {
        if !matches!(self.group, Group::SecondLine | Group::ThirdLine) {
            return Err(Error::UnsupportedGroup);
        }
        if self.truck_hex.trim().is_empty() || self.stock_hex.trim().is_empty() {
            return Err(Error::InvalidHex);
        }
        if self.truck_hex != self.stock_hex {
            return Err(Error::DifferentHex);
        }
        if matches!(order, Order::Load(0) | Order::Unload(0)) {
            return Err(Error::ZeroQuantity);
        }

        let cost = self.window.handling_cp()?;
        let mut after = before;
        after.cp_spent = before.cp_spent.checked_add(cost).ok_or(Error::Overflow)?;
        if after.cp_spent > self.truck.convoy_cpa() {
            return Err(Error::ExceedsCpa);
        }
        let capacity = self.truck.capacity(self.supply, self.truck_points)?;
        let limit = self.storage.limit(self.supply)?;
        if before.aboard > capacity {
            return Err(Error::TruckCapacity);
        }
        if before.stock > limit {
            return Err(Error::StockCapacity);
        }
        let available = before
            .stock
            .checked_sub(before.unloaded_this_stage)
            .ok_or(Error::InvalidStockHistory)?;
        match order {
            Order::Load(n) => {
                // §24.9 (p. 37) restricts convoy pickup, not placement.
                if self.storage == Storage::NonDump {
                    return Err(Error::ConvoyNeedsDump);
                }
                after.stock = before
                    .stock
                    .checked_sub(n)
                    .ok_or(Error::InsufficientStock)?;
                if n > available {
                    return Err(Error::UnsupportedReload);
                }
                after.aboard = before.aboard.checked_add(n).ok_or(Error::Overflow)?;
                if after.aboard > capacity {
                    return Err(Error::TruckCapacity);
                }
            }
            Order::Unload(n) => {
                after.aboard = before
                    .aboard
                    .checked_sub(n)
                    .ok_or(Error::InsufficientCargo)?;
                after.stock = before.stock.checked_add(n).ok_or(Error::Overflow)?;
                if after.stock > limit {
                    return Err(Error::StockCapacity);
                }
                after.unloaded_this_stage = before
                    .unloaded_this_stage
                    .checked_add(n)
                    .ok_or(Error::Overflow)?;
            }
        }
        Ok(after)
    }
}

#[cfg(test)]
mod tests {
    use super::{Error::*, Order::*, Storage::*, Supply::*, Truck::*, Window::*, *};

    const ACTION: Transfer<'static> = Transfer {
        group: Group::SecondLine,
        truck: Medium,
        truck_points: 1,
        truck_hex: "B1219",
        stock_hex: "B1219",
        storage: MajorCity,
        supply: Fuel,
        window: OwnTruckConvoyMovement,
    };

    fn balances(aboard: u32, stock: u32, cp_spent: u32) -> Balances {
        Balances {
            aboard,
            stock,
            cp_spent,
            unloaded_this_stage: 0,
        }
    }

    #[test]
    fn printed_supply_columns_per_truck_point_and_partial_round_trip() {
        // Log key, PDF p. 180, in light/medium/heavy order.
        for (supply, row) in [
            (Ammunition, [2, 4, 8]),
            (Fuel, [50, 120, 250]),
            (Stores, [6, 15, 30]),
            (Water, [40, 100, 200]),
        ] {
            for (truck, one) in [Light, Medium, Heavy].into_iter().zip(row) {
                assert_eq!(truck.capacity(supply, 1), Ok(one));
                let tx = Transfer {
                    truck,
                    supply,
                    truck_points: 3,
                    ..ACTION
                };
                let full = 3 * one;
                let start = balances(0, full + 1, 0);
                let part = tx.decide(start, Load(1)).unwrap();
                assert_eq!(part, balances(1, full, 2));
                assert_eq!(tx.decide(part, Load(full)), Err(TruckCapacity));
                let loaded = tx.decide(part, Load(full - 1)).unwrap();
                assert_eq!(loaded, balances(full, 1, 4));
                let less = tx.decide(loaded, Unload(1)).unwrap();
                assert_eq!(
                    less,
                    Balances {
                        unloaded_this_stage: 1,
                        ..balances(full - 1, 2, 6)
                    }
                );
                let end = tx.decide(less, Unload(full - 1)).unwrap();
                assert_eq!(
                    end,
                    Balances {
                        unloaded_this_stage: full,
                        ..balances(0, full + 1, 8)
                    }
                );
            }
        }
    }

    #[test]
    fn both_convoy_lines_stop_at_extended_cpa_but_distribution_is_free() {
        for group in [Group::SecondLine, Group::ThirdLine] {
            for (truck, cap) in [(Light, 40), (Medium, 30), (Heavy, 30)] {
                let tx = Transfer {
                    group,
                    truck,
                    ..ACTION
                };
                for order in [Load(1), Unload(1)] {
                    let at_limit = tx.decide(balances(1, 1, cap - 2), order).unwrap();
                    assert_eq!(at_limit.cp_spent, cap);
                    for spent in [cap - 1, cap] {
                        assert_eq!(tx.decide(balances(1, 1, spent), order), Err(ExceedsCpa));
                    }
                    let free = Transfer {
                        window: SupplyDistribution,
                        ..tx
                    };
                    assert_eq!(free.decide(balances(1, 1, cap), order), Ok(at_limit));
                    assert_eq!(free.decide(balances(1, 1, cap + 1), order), Err(ExceedsCpa));
                }
            }
        }
    }

    #[test]
    fn storage_chart_and_non_dump_pickup_restriction() {
        for (supply, limits) in [
            (Ammunition, [2500, 1500, 50]),
            (Fuel, [8000, 5000, 0]),
            (Stores, [3000, 1000, 50]),
            (Water, [1000, 1000, 0]),
        ] {
            for (storage, limit) in [VillageDump, OtherDump, NonDump].into_iter().zip(limits) {
                let tx = Transfer {
                    storage,
                    supply,
                    ..ACTION
                };
                assert_eq!(
                    tx.decide(balances(1, limit, 0), Unload(1)),
                    Err(StockCapacity)
                );
                assert_eq!(
                    tx.decide(balances(0, limit + 1, 0), Load(1)),
                    Err(StockCapacity)
                );
                if limit > 0 {
                    let end = tx.decide(balances(1, limit - 1, 0), Unload(1)).unwrap();
                    assert_eq!(end.stock, limit);
                    if storage == NonDump {
                        for window in [SupplyDistribution, OwnTruckConvoyMovement] {
                            assert_eq!(
                                Transfer { window, ..tx }.decide(end, Load(1)),
                                Err(ConvoyNeedsDump)
                            );
                        }
                    } else {
                        assert_eq!(tx.decide(balances(0, 1, 0), Load(1)), Ok(balances(1, 0, 2)));
                    }
                }
            }
        }
    }

    #[test]
    fn cannot_relay_unloaded_stock_even_when_mixed_with_older_stock() {
        let given = ACTION.decide(balances(5, 2, 0), Unload(5)).unwrap();
        let next = Transfer {
            group: Group::ThirdLine,
            ..ACTION
        };
        let fresh = Balances {
            cp_spent: 0,
            ..given
        };
        assert_eq!(next.decide(fresh, Load(3)), Err(UnsupportedReload));
        let taken = next.decide(fresh, Load(2)).unwrap();
        assert_eq!(
            taken,
            Balances {
                unloaded_this_stage: 5,
                ..balances(2, 5, 2)
            }
        );
        assert_eq!(next.decide(taken, Load(1)), Err(UnsupportedReload));
    }

    #[test]
    fn unsupported_contexts_do_not_grant_free_handling() {
        let b = balances(1, 1, 0);
        for order in [Load(1), Unload(1)] {
            for group in [Group::Attached, Group::MixedOrEncumbered, Group::Inoperable] {
                assert_eq!(
                    Transfer { group, ..ACTION }.decide(b, order),
                    Err(UnsupportedGroup)
                );
            }
            for storage in [Dummy, OffMap] {
                assert_eq!(
                    Transfer { storage, ..ACTION }.decide(b, order),
                    Err(UnsupportedStorage)
                );
            }
            for supply in [Ammunition, Fuel] {
                assert_eq!(
                    Transfer {
                        window: Other,
                        supply,
                        ..ACTION
                    }
                    .decide(b, order),
                    Err(UnsupportedWindow)
                );
            }
            assert_eq!(
                Transfer {
                    stock_hex: "B1220",
                    ..ACTION
                }
                .decide(b, order),
                Err(DifferentHex)
            );
            assert_eq!(
                Transfer {
                    stock_hex: "",
                    truck_hex: "",
                    ..ACTION
                }
                .decide(b, order),
                Err(InvalidHex)
            );
            assert_eq!(
                Transfer {
                    truck_points: 0,
                    ..ACTION
                }
                .decide(b, order),
                Err(NoTrucks)
            );
        }
    }

    #[test]
    fn reject_bad_balances_and_orders_before_publishing_any_change() {
        let mut ledger = balances(1, 1, 8);
        for (order, error) in [
            (Load(0), ZeroQuantity),
            (Unload(0), ZeroQuantity),
            (Load(2), InsufficientStock),
            (Unload(2), InsufficientCargo),
        ] {
            let result = ACTION.decide(ledger, order);
            if let Ok(next) = result {
                ledger = next;
            }
            assert_eq!(result, Err(error));
            assert_eq!(ledger, balances(1, 1, 8));
        }
        assert_eq!(
            ACTION.decide(balances(121, 0, 0), Unload(1)),
            Err(TruckCapacity)
        );
        assert_eq!(
            ACTION.decide(
                Balances {
                    unloaded_this_stage: 2,
                    ..ledger
                },
                Unload(1)
            ),
            Err(InvalidStockHistory)
        );
    }

    #[test]
    fn checked_arithmetic_including_unlimited_city_storage() {
        let max = u32::MAX;
        assert_eq!(Heavy.capacity(Fuel, max / 250), Ok(max / 250 * 250));
        assert_eq!(Heavy.capacity(Fuel, max / 250 + 1), Err(Overflow));
        assert_eq!(ACTION.decide(balances(1, max, 0), Unload(1)), Err(Overflow));
        assert_eq!(
            ACTION
                .decide(balances(1, max - 1, 0), Unload(1))
                .unwrap()
                .stock,
            max
        );
        assert_eq!(ACTION.decide(balances(0, 1, max), Load(1)), Err(Overflow));
        let tx = Transfer {
            truck_points: max / 15,
            supply: Stores,
            ..ACTION
        };
        assert_eq!(tx.decide(balances(max, 1, 0), Load(1)), Err(Overflow));
    }
}
