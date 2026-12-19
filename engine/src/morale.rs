//! Host-only §17.2 check for one Close Assault or Probe (PDF pp. 27–28,
//! chart p. 100). Supply each side's already established basic rating and
//! cohesion (§§17.1, 17.27, 15.63, 6.27), including any prior training.
//! No formation selection, training, voluntary surrender, prisoner transfer,
//! or combat eligibility. Resolve automatic surrender (§15.88) upstream.
//! The chart stub says Disorganization Level. Use signed cohesion per
//! §§17.22–24 and the printed example, without converting it to points.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidDie,
    InvalidBasic,
    MissingRoll56AtMinusFour,
    MissingStrengths,
    ZeroFriendlyDefense,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Modifier {
    Add(i8),
    Surrender,
}

// §17.4, +8 down to −17. Inclusive upper ends of consecutive occupied
// columns, starting at the indicated modifier and moving right. NO = 0.
// The unprinted 56 is excluded before scanning the −4 row.
const ROWS: [(i8, &[u8]); 26] = [
    (4, &[26, 46, 65, 66]),
    (4, &[16, 36, 56, 66]),
    (4, &[12, 25, 36, 66]),
    (4, &[11, 21, 33, 65, 66]),
    (3, &[14, 31, 56, 66]),
    (3, &[13, 21, 44, 66]),
    (2, &[12, 36, 66]),
    (1, &[26, 66]),
    (1, &[11, 65, 66]),
    (0, &[54, 65, 66]),
    (0, &[46, 56, 66]),
    (0, &[42, 46, 66]),
    (0, &[33, 41, 55, 66]),
    (0, &[23, 32, 46, 66]),
    (0, &[12, 25, 36, 63, 66]),
    (0, &[11, 16, 33, 51, 63, 66]),
    (-1, &[13, 31, 44, 61, 66]),
    (-1, &[11, 26, 41, 55, 66]),
    (-2, &[21, 34, 53, 66]),
    (-2, &[14, 33, 46, 66]),
    (-2, &[11, 26, 44, 66]),
    (-2, &[11, 21, 36, 66]),
    (-3, &[16, 33, 66]),
    (-3, &[11, 26, 66]),
    (-4, &[21, 66]),
    (-5, &[66]), // SURR only
];

/// Raw printed cell, before the §17.26 exception. Tens die first.
pub fn modifier(cohesion: i32, [tens, units]: [u8; 2]) -> Result<Modifier, Error> {
    if !(1..=6).contains(&tens) || !(1..=6).contains(&units) {
        return Err(Error::InvalidDie);
    }
    let roll = 10 * tens + units;
    if cohesion == -4 && roll == 56 {
        return Err(Error::MissingRoll56AtMinusFour);
    }
    let (first, ends) = ROWS[(8 - cohesion.clamp(-17, 8)) as usize];
    let column = first - ends.partition_point(|&end| end < roll) as i8;
    Ok(match column {
        -5 => Modifier::Surrender,
        n => Modifier::Add(n),
    })
}

/// Both raw strengths must be in the same exact units. Use None on Check
/// when the comparison is unavailable (e.g. unresolved attacker context).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Strengths {
    pub enemy_raw_offensive_assault: u32,
    pub friendly_raw_defense: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Check {
    pub basic: i8,
    pub cohesion: i32,
    pub dice: [u8; 2],
    pub strengths: Option<Strengths>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Attacker,
    Defender,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    /// §§15.61–62, p. 24. Positive shifts right, negative left.
    Shift {
        attacker: i8,
        defender: i8,
        columns: i8,
    },
    Surrender(Side),
    BothEngagedWithoutAssault,
}

impl Check {
    // None is an effective surrender. Compare strengths only if needed.
    fn adjusted(self, rommel: bool) -> Result<Option<i8>, Error> {
        if !(-3..=3).contains(&self.basic) {
            return Err(Error::InvalidBasic);
        }
        let adjustment = match modifier(self.cohesion, self.dice)? {
            Modifier::Add(n) => n,
            Modifier::Surrender if self.basic >= 1 && self.cohesion > -11 => {
                let strengths = self.strengths.ok_or(Error::MissingStrengths)?;
                let defense = strengths.friendly_raw_defense;
                if defense == 0 {
                    return Err(Error::ZeroFriendlyDefense);
                }
                if u64::from(strengths.enemy_raw_offensive_assault) >= 3 * u64::from(defense) {
                    return Ok(None);
                }
                -4
            }
            Modifier::Surrender => return Ok(None),
        };
        // §17.23 then §17.28, September 1979 print p. 1 col. 3 (+4 possible).
        Ok(Some(
            (self.basic + adjustment).clamp(-3, 3) + i8::from(rommel),
        ))
    }
}

/// Supply the Axis side stacked with Rommel at assault, if any. The host
/// establishes that eligibility. Apply §17.26 per side before testing for
/// mutual surrender (§17.25). No dice are returned in the combat effect.
pub fn resolve(
    attacker: Check,
    defender: Check,
    axis_with_rommel: Option<Side>,
) -> Result<Effect, Error> {
    let a = attacker.adjusted(axis_with_rommel == Some(Side::Attacker))?;
    let d = defender.adjusted(axis_with_rommel == Some(Side::Defender))?;
    Ok(match (a, d) {
        (Some(attacker), Some(defender)) => Effect::Shift {
            attacker,
            defender,
            columns: attacker - defender,
        },
        (None, Some(_)) => Effect::Surrender(Side::Attacker),
        (Some(_), None) => Effect::Surrender(Side::Defender),
        (None, None) => Effect::BothEngagedWithoutAssault,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(basic: i8, cohesion: i32, dice: [u8; 2]) -> Check {
        Check {
            basic,
            cohesion,
            dice,
            strengths: None,
        }
    }

    #[test]
    fn every_ordered_pair_by_printed_column_width() {
        // Independent counts from p. 100 in +4 .. NO .. −4, SURR order.
        // Skip the gap explicitly so 61 starts the −3 column at level −4.
        #[rustfmt::skip]
        let widths: [[usize; 10]; 26] = [
            [12,12,11,1,0,0,0,0,0,0],
            [6,12,12,6,0,0,0,0,0,0],
            [2,9,7,18,0,0,0,0,0,0],
            [1,6,8,20,1,0,0,0,0,0],
            [0,4,9,17,6,0,0,0,0,0],
            [0,3,4,15,14,0,0,0,0,0],
            [0,0,2,16,18,0,0,0,0,0],
            [0,0,0,12,24,0,0,0,0,0],
            [0,0,0,1,34,1,0,0,0,0],
            [0,0,0,0,28,7,1,0,0,0],
            [0,0,0,0,24,6,6,0,0,0],
            [0,0,0,0,20,4,12,0,0,0],
            [0,0,0,0,15,4,10,6,0,0],
            [0,0,0,0,9,5,10,12,0,0],
            [0,0,0,0,2,9,7,15,3,0],
            [0,0,0,0,1,5,9,10,8,3],
            [0,0,0,0,0,3,10,9,9,5],
            [0,0,0,0,0,1,11,7,10,7],
            [0,0,0,0,0,0,7,9,11,9],
            [0,0,0,0,0,0,4,11,9,12],
            [0,0,0,0,0,0,1,11,10,14],
            [0,0,0,0,0,0,1,6,11,18],
            [0,0,0,0,0,0,0,6,9,21],
            [0,0,0,0,0,0,0,1,11,24],
            [0,0,0,0,0,0,0,0,7,29],
            [0,0,0,0,0,0,0,0,0,36],
        ];
        for (level, row) in (-17..=8).rev().zip(widths) {
            let mut expected = row.into_iter().enumerate().flat_map(|(i, width)| {
                let cell = if i == 9 {
                    Modifier::Surrender
                } else {
                    Modifier::Add(4 - i as i8)
                };
                (0..width).map(move |_| cell)
            });
            for i in 0..36 {
                let dice = [i / 6 + 1, i % 6 + 1];
                let result = if level == -4 && dice == [5, 6] {
                    Err(Error::MissingRoll56AtMinusFour)
                } else {
                    Ok(expected.next().unwrap())
                };
                assert_eq!(modifier(level, dice), result, "{level} {dice:?}");
                if level == 8 || level == -17 {
                    assert_eq!(
                        modifier(if level == 8 { i32::MAX } else { i32::MIN }, dice),
                        result
                    );
                }
            }
            assert_eq!(expected.next(), None);
        }
    }

    #[test]
    fn printed_examples() {
        assert_eq!(check(1, -4, [4, 2]).adjusted(false), Ok(Some(-1))); // §17.22
                                                                        // §15.64d gives +1. Part e calls it +2 but prints the −1 shift.
        assert_eq!(
            resolve(check(2, -4, [4, 3]), check(1, 2, [6, 3]), None),
            Ok(Effect::Shift {
                attacker: 0,
                defender: 1,
                columns: -1
            })
        );
    }

    #[test]
    fn cap_then_rommel_both_directions() {
        let high = check(2, 8, [1, 1]);
        let low = check(-3, -6, [6, 6]);
        for (a, d, rommel, x, y) in [
            (high, low, None, 3, -3),
            (high, low, Some(Side::Attacker), 4, -3),
            (low, high, Some(Side::Defender), -3, 4),
            (low, high, Some(Side::Attacker), -2, 3),
            (high, high, None, 3, 3),
        ] {
            assert_eq!(
                resolve(a, d, rommel),
                Ok(Effect::Shift {
                    attacker: x,
                    defender: y,
                    columns: x - y
                })
            );
        }
    }

    #[test]
    fn exception_precedes_mutual_surrender() {
        let mut protected = check(1, -10, [5, 4]);
        let ordinary = check(0, -7, [6, 4]);
        let strengths = |enemy, friendly| {
            Some(Strengths {
                enemy_raw_offensive_assault: enemy,
                friendly_raw_defense: friendly,
            })
        };
        assert_eq!(
            resolve(ordinary, protected, None),
            Err(Error::MissingStrengths)
        );
        protected.strengths = strengths(1, 0);
        assert_eq!(protected.adjusted(false), Err(Error::ZeroFriendlyDefense));
        protected.strengths = strengths(8, 3);
        assert_eq!(protected.adjusted(false), Ok(Some(-3)));
        assert_eq!(
            resolve(protected, ordinary, None),
            Ok(Effect::Surrender(Side::Defender))
        );
        assert_eq!(
            resolve(ordinary, protected, None),
            Ok(Effect::Surrender(Side::Attacker))
        );
        assert_eq!(
            resolve(protected, protected, None),
            Ok(Effect::Shift {
                attacker: -3,
                defender: -3,
                columns: 0
            })
        );
        protected.basic = 3;
        assert_eq!(protected.adjusted(true), Ok(Some(0)));
        assert_eq!(
            Check {
                cohesion: -11,
                ..protected
            }
            .adjusted(true),
            Ok(None)
        );
        protected.strengths = strengths(u32::MAX, u32::MAX);
        assert_eq!(protected.adjusted(false), Ok(Some(-1)));
        for enemy in [9, 10] {
            protected.strengths = strengths(enemy, 3);
            assert_eq!(
                resolve(protected, ordinary, Some(Side::Attacker)),
                Ok(Effect::BothEngagedWithoutAssault)
            );
        }
    }

    #[test]
    fn reject_invalid_inputs_and_unavailable_cell_even_opposite_surrender() {
        let surrender = check(0, -8, [6, 2]);
        for die in [0, 7, 255] {
            for dice in [[die, 1], [1, die]] {
                assert_eq!(modifier(0, dice), Err(Error::InvalidDie));
            }
        }
        for basic in [i8::MIN, -4, 4, i8::MAX] {
            assert_eq!(
                resolve(check(basic, 0, [1, 2]), surrender, None),
                Err(Error::InvalidBasic)
            );
        }
        let gap = check(3, -4, [5, 6]);
        assert_eq!(
            resolve(surrender, gap, None),
            Err(Error::MissingRoll56AtMinusFour)
        );
        assert_eq!(
            resolve(gap, surrender, None),
            Err(Error::MissingRoll56AtMinusFour)
        );
    }
}
