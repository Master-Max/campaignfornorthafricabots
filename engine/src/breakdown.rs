//! One eligible homogeneous unit, one Operations Stage (§21, PDF pp. 32–34).
//! The host supplies terrain/hexside costs in half BP, excludes HQ (p. 45
//! addendum §21.11) and off-map exemptions (§21.15), and starts fresh each
//! stage. No stacks, storms (rule-21-37/sandstorm-basis,
//! rule-21-38/sandstorm-basis), repairs, allocation or movement-order dice.
//! BAR and weather stay fixed. Supply an independently established rating:
//! rule-21-12/m13-rating and rule-21-26/m13-rating remain open (2R in
//! §21.12, 1R in the example and September p. 2 correction).

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Vehicle {
    Trucks,
    TankLeftOne,
    TankNeutral,
    TankRightOne,
    TankRightTwo,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Weather {
    Normal,
    Hot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    NoMobilePoints,
    Overflow,
    MissingDice,
    UnexpectedDice,
    InvalidDie,
    AmbiguousThird,
    AmbiguousRepeatAtCap,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stage {
    shift: i8,
    mobile: u32,
    half_bp: u32,
    last_raw: Option<i8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stop {
    stage: Stage,
    roll_column: Option<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Outcome {
    pub broken: u32,
    pub next: Stage,
}

impl Stage {
    pub fn new(vehicle: Vehicle, weather: Weather, mobile: u32) -> Result<Self, Error> {
        if mobile == 0 {
            return Err(Error::NoMobilePoints);
        }
        let bar = match vehicle {
            Vehicle::Trucks => -2,
            Vehicle::TankLeftOne => -1,
            Vehicle::TankNeutral => 0,
            Vehicle::TankRightOne => 1,
            Vehicle::TankRightTwo => 2,
        };
        Ok(Self {
            shift: bar + i8::from(weather == Weather::Hot),
            mobile,
            half_bp: 0,
            last_raw: None,
        })
    }

    pub fn half_bp(self) -> u32 {
        self.half_bp
    }

    pub fn mobile(self) -> u32 {
        self.mobile
    }

    /// Add only the BP since the last stop. Round for lookup alone (§§21.25–31).
    pub fn stop(mut self, added_half_bp: u32) -> Result<Stop, Error> {
        if self.mobile == 0 {
            return Err(Error::NoMobilePoints);
        }
        self.half_bp = self
            .half_bp
            .checked_add(added_half_bp)
            .ok_or(Error::Overflow)?;
        let raw = self.half_bp.div_ceil(20).min(8) as i8;
        let adjusted = (raw + self.shift).min(8);
        let mut roll_column = None;
        if self.half_bp > 6 && adjusted >= 1 && Some(raw) > self.last_raw {
            // §21.26 does not illustrate a raw increase with no adjusted
            // increase at the §21.33 ceiling. Do not silently choose either.
            if self.last_raw.is_some_and(|last| last + self.shift >= 8) {
                return Err(Error::AmbiguousRepeatAtCap);
            }
            roll_column = Some(adjusted as u8);
            self.last_raw = Some(raw);
        }
        Ok(Stop {
            stage: self,
            roll_column,
        })
    }
}

impl Stop {
    /// One-based playable column (1 = 4–10, 8 = 71+), or no dice required.
    pub fn roll_column(self) -> Option<u8> {
        self.roll_column
    }

    /// Host dice follow §§21.31, 21.34 and p. 102 provisionally, despite the
    /// overview's sum (rule-21-0/dice, rule-21-31/dice, rule-21-34/dice).
    pub fn resolve(self, dice: Option<[u8; 2]>) -> Result<Outcome, Error> {
        self.resolve_with_percent(dice).map(|(outcome, _)| outcome)
    }

    /// Preserve the chart cell before the singleton exception for host audit.
    pub(crate) fn resolve_with_percent(
        self,
        dice: Option<[u8; 2]>,
    ) -> Result<(Outcome, u8), Error> {
        let percent = match (self.roll_column, dice) {
            (None, None) => 0,
            (None, Some(_)) => return Err(Error::UnexpectedDice),
            (Some(_), None) => return Err(Error::MissingDice),
            (Some(column), Some([a @ 1..=6, b @ 1..=6])) => {
                let limits = UPPER[usize::from(column - 1)];
                RATES[limits.partition_point(|&end| end < 10 * a + b)]
            }
            _ => return Err(Error::InvalidDie),
        };
        let mut next = self.stage;
        let count = u64::from(next.mobile);
        let broken = match percent {
            10 if count == 1 => 0, // §21.35, including §21.34 Truck equivalence
            _ => (count * percent).div_ceil(100),
        };
        if percent == 33 && broken != count.div_ceil(3) {
            return Err(Error::AmbiguousThird); // rule-21-34/third
        }
        let broken = broken as u32; // rate <= 75%, so bounded by mobile
        next.mobile -= broken;
        Ok((Outcome { broken, next }, percent as u8))
    }
}

// §21.38, PDF p. 102. Inclusive sequential upper bounds for the first
// five rates. Zero marks an empty initial range. Remaining rolls give 75%.
const RATES: [u64; 6] = [0, 10, 25, 33, 50, 75];
const UPPER: [[u8; 5]; 8] = [
    [42, 64, 65, 66, 66],
    [32, 62, 64, 65, 66],
    [26, 55, 62, 65, 66],
    [23, 53, 61, 64, 66],
    [16, 46, 56, 63, 65],
    [14, 42, 54, 63, 65],
    [0, 33, 52, 62, 64],
    [0, 25, 43, 55, 63],
];
