//! §15.79, PDF p. 99, data/chart-readings/p099. Host-only chart readings.
//! Use one column for both sides (§15.75), each with its own `[large, small]`
//! dice in physical order (§15.73, September 035). No allocation of casualties,
//! extra prisoner roll, retreat decision, engagement resolution or surrender.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edition {
    Printed,
    September1979,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidDie,
    ShiftOutsideChart,
}

/// Defender percentages. A gap is distinct from a printed zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Loss {
    Percent(u8),
    Missing,
    Overlap(u8, u8),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Attacker {
    pub loss_percent: u8,
    /// CAPT indicates a further check under §15.73d.
    pub capture_check: bool,
    /// ENG has no effect if the defender retreats (§15.74 and p. 99).
    pub engaged_if_no_retreat: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Defender {
    pub loss: Loss,
    pub capture_check: bool,
    /// The printed minimum distance, before any choice of additional losses.
    pub minimum_retreat: Option<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Column(usize);

// Inclusive upper ends, followed by the open +17 and higher band.
const ENDS: [i32; 17] = [-11, -8, -6, -4, -3, -2, -1, 0, 1, 2, 3, 4, 6, 8, 10, 13, 16];

impl Column {
    /// §§15.26–27, 15.62. The caller supplies the cumulative shift in
    /// columns, positive to the right, including any applicable §15.56.
    /// "Et seq" covers basic differentials. No extrapolation for a shift
    /// past either printed edge.
    pub fn new(basic: i32, shift: i32) -> Result<Self, Error> {
        let base = ENDS.partition_point(|&end| basic > end);
        let index = base as i64 + i64::from(shift);
        if !(0..18).contains(&index) {
            return Err(Error::ShiftOutsideChart);
        }
        Ok(Self(index as usize))
    }

    /// One-based column in the extracted chart including its left stub.
    pub fn chart_column(self) -> usize {
        self.0 + 2
    }

    pub fn overrun(self) -> bool {
        self.chart_column() >= 17 // §15.77
    }

    /// No September correction affects the attacker rows.
    pub fn attacker(self, dice: [u8; 2]) -> Result<Attacker, Error> {
        let (roll, sum) = read(dice)?;
        Ok(Attacker {
            loss_percent: percent(&ATTACKER[self.0], roll),
            capture_check: sum <= ATTACKER_CAPT[self.0],
            engaged_if_no_retreat: ENG[self.0].contains(&sum),
        })
    }

    pub fn defender(self, dice: [u8; 2], edition: Edition) -> Result<Defender, Error> {
        let (roll, sum) = read(dice)?;
        let loss = match (self.chart_column(), roll, edition) {
            // +2 jumps from 24–33 to 41–52. No September repair.
            (11, 34..=36, _) => Loss::Missing,
            // +4, 15% is 21–33. September 040 (print p. 1 col. 3)
            // changes the 10% start from 24 to 34, preserving the end 45.
            (13, 24..=33, Edition::Printed) => Loss::Overlap(15, 10),
            _ => Loss::Percent(percent(&DEFENDER[self.0], roll)),
        };
        let distance = RETREAT[self.0][usize::from(sum - 2)];
        Ok(Defender {
            loss,
            capture_check: sum <= DEFENDER_CAPT[self.0],
            minimum_retreat: (distance != 0).then_some(distance),
        })
    }
}

fn read([large, small]: [u8; 2]) -> Result<(u8, u8), Error> {
    if !(1..=6).contains(&large) || !(1..=6).contains(&small) {
        return Err(Error::InvalidDie);
    }
    Ok((large * 10 + small, large + small))
}

// Each band stores inclusive sequential ends for 50, 40, 30, 25, 20,
// 15, 10 and 5 percent. Zero ends skip the leading empty cells. Any
// remainder is 0%. The two exceptional defender ranges are handled above.
// Retain the attacker's printed 13–18 at −2. Only 13–16 are valid rolls.
fn percent(ends: &[u8; 8], roll: u8) -> u8 {
    [50, 40, 30, 25, 20, 15, 10, 5, 0][ends.partition_point(|&end| end < roll)]
}

#[rustfmt::skip]
const ATTACKER: [[u8; 8]; 18] = [
    [15, 24, 33, 36, 46, 56, 63, 66], // -11 ET Seq
    [12, 16, 26, 34, 43, 53, 62, 65], // -8 -9 -10
    [11, 14, 23, 32, 41, 51, 56, 63], // -6 -7
    [ 0, 11, 15, 23, 33, 44, 53, 61], // -4 -5
    [ 0,  0, 12, 16, 26, 36, 46, 56], // -3
    [ 0,  0,  0, 12, 18, 33, 44, 54], // -2
    [ 0,  0,  0, 11, 13, 26, 42, 52], // -1
    [ 0,  0,  0, 11, 12, 24, 36, 51], // 0
    [ 0,  0,  0, 11, 12, 22, 33, 46], // +1
    [ 0,  0,  0, 11, 12, 16, 31, 44], // +2
    [ 0,  0,  0,  0, 12, 16, 26, 42], // +3
    [ 0,  0,  0,  0, 12, 15, 25, 41], // +4
    [ 0,  0,  0,  0, 11, 13, 21, 35], // +5 +6
    [ 0,  0,  0,  0,  0, 12, 21, 33], // +7 +8
    [ 0,  0,  0,  0,  0, 11, 16, 31], // +9 +10
    [ 0,  0,  0,  0,  0,  0, 16, 26], // +11 +12 +13
    [ 0,  0,  0,  0,  0,  0, 13, 21], // +14 +15 +16
    [ 0,  0,  0,  0,  0,  0, 12, 16], // +17 ET Seq
];
const ATTACKER_CAPT: [u8; 18] = [7, 6, 5, 4, 3, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

#[rustfmt::skip]
const DEFENDER: [[u8; 8]; 18] = [
    [ 0,  0,  0,  0,  0,  0, 11, 16], // -11 ET Seq
    [ 0,  0,  0,  0,  0,  0, 11, 23], // -8 -9 -10
    [ 0,  0,  0,  0,  0,  0, 13, 26], // -6 -7
    [ 0,  0,  0,  0,  0, 11, 15, 31], // -4 -5
    [ 0,  0,  0,  0,  0, 13, 21, 41], // -3
    [ 0,  0,  0,  0, 11, 13, 23, 44], // -2
    [ 0,  0,  0,  0, 11, 16, 26, 46], // -1
    [ 0,  0,  0,  0, 12, 23, 32, 51], // 0
    [ 0,  0,  0,  0, 13, 22, 33, 51], // +1
    [ 0,  0,  0, 11, 13, 23, 33, 52], // +2
    [ 0,  0,  0, 11, 14, 25, 42, 54], // +3
    [ 0,  0,  0, 12, 16, 33, 45, 56], // +4
    [ 0,  0, 11, 14, 23, 36, 54, 62], // +5 +6
    [ 0, 11, 14, 22, 31, 45, 61, 64], // +7 +8
    [ 0, 12, 16, 26, 41, 56, 63, 65], // +9 +10
    [ 0, 13, 22, 33, 46, 62, 64, 65], // +11 +12 +13
    [13, 25, 33, 43, 55, 63, 64, 66], // +14 +15 +16
    [16, 26, 36, 46, 56, 63, 65, 66], // +17 ET Seq
];
const DEFENDER_CAPT: [u8; 18] = [0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 3, 3, 4, 4, 5, 6, 7, 8];

// Sets of sums for ENG. CAPT above runs from 2 to each bound, or is empty.
const ENG: [&[u8]; 18] = [
    &[10, 11, 12],
    &[10, 11],
    &[11, 12],
    &[12],
    &[11, 12],
    &[10, 11],
    &[10, 11, 12],
    &[9, 10, 12],
    &[9, 10, 11],
    &[9, 10, 11, 12],
    &[8, 9, 10, 12],
    &[8, 9, 10],
    &[9, 10, 12],
    &[10, 11, 12],
    &[9, 10, 11],
    &[],
    &[],
    &[],
];

// Rows 23–25, minimum distance for each sum 2 through 12. Zero is blank.
#[rustfmt::skip]
const RETREAT: [[u8; 11]; 18] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // -11 ET Seq
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // -8 -9 -10
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // -6 -7
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], // -4 -5
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], // -3
    [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0], // -2
    [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0], // -1
    [0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0], // 0
    [0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0], // +1
    [0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0], // +2
    [0, 0, 1, 1, 1, 1, 0, 0, 0, 2, 0], // +3
    [0, 1, 1, 1, 1, 1, 0, 0, 0, 2, 0], // +4
    [0, 0, 0, 2, 0, 1, 1, 1, 0, 0, 0], // +5 +6
    [0, 0, 0, 2, 0, 1, 1, 1, 0, 0, 1], // +7 +8
    [0, 0, 1, 1, 1, 1, 2, 0, 0, 0, 1], // +9 +10
    [0, 1, 1, 0, 1, 1, 1, 1, 0, 3, 2], // +11 +12 +13
    [1, 0, 0, 1, 1, 1, 2, 1, 2, 1, 3], // +14 +15 +16
    [1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 3], // +17 ET Seq
];

#[cfg(test)]
mod tests {
    use super::*;
    use Edition::{Printed, September1979};

    // Extracted §15.79 rows 1–11 and 13–25 in print order. For match
    // testing only, use "-" for both blank and dash. This checks both
    // endpoints independently of the packed upper bounds and sum arrays.
    const PRINT: &str = "
11-15 11-12 11 - - - - - - - - - - - - - - -
16-24 13-16 12-14 11 - - - - - - - - - - - - - -
25-33 21-26 15-23 12-15 11-12 - - - - - - - - - - - - -
34-36 31-34 24-32 16-23 13-16 11-12 11 11 11 11 - - - - - - - -
41-46 35-43 33-41 24-33 21-26 13-18 12-13 12 12 12 11-12 11-12 11 - - - - -
51-56 44-53 42-51 34-44 31-36 21-33 14-26 13-24 13-22 13-16 13-16 13-15 12-13 11-12 11 - - -
61-63 54-62 52-56 45-53 41-46 34-44 31-42 25-36 23-33 21-31 21-26 16-25 14-21 13-21 12-16 11-16 11-13 11-12
64-66 63-65 61-63 54-61 51-56 45-54 43-52 41-51 34-46 32-44 31-42 26-41 22-35 22-33 21-31 21-26 14-21 13-16
- 66 64-66 62-66 61-66 55-66 53-66 52-66 51-66 45-66 43-66 42-66 36-66 34-66 32-66 31-66 22-66 21-66
2-7 2-6 2-5 2-4 2-3 2 - - - - - - - - - - - -
10-12 10-11 11-12 12 11-12 10-11 10-12 9-10,12 9-11 9-12 8-10,12 8-10 9-10,12 10-12 9-11 - - -
- - - - - - - - - - - - - - - - 11-13 11-16
- - - - - - - - - - - - - 11 11-12 11-13 14-25 21-26
- - - - - - - - - - - - 11 12-14 13-16 14-22 26-33 31-36
- - - - - - - - - 11 11 11-12 12-14 15-22 21-26 23-33 34-43 41-46
- - - - - 11 11 11-12 11-13 12-13 12-14 13-16 15-23 23-31 31-41 34-46 44-55 51-56
- - - 11 11-13 12-13 12-16 13-23 14-22 14-23 15-25 21-33 24-36 32-45 42-56 51-62 56-63 61-63
11 11 11-13 12-15 14-21 14-23 21-26 24-32 23-33 24-33 26-42 24-45 41-54 46-61 61-63 63-64 64 64-65
12-16 12-23 14-26 16-31 22-41 24-44 31-46 33-51 34-51 41-52 43-54 46-56 55-62 62-64 64-65 65 65-66 66
21-66 24-66 31-66 32-66 42-66 45-66 51-66 52-66 52-66 53-66 55-66 61-66 63-66 65-66 66 66 - -
- - - - - - - 2 2 2 2-3 2-3 2-4 2-4 2-5 2-6 2-7 2-8
- - - - 10 9 8 5-6 4-6 5-7 4-7 3-7 7-9 7-9,12 4-7,12 3-4,6-9 2,5-7,9,11 2-9,11
- - - - - - - - - - 11 11 5 5 8 12 8,10 10
- - - - - - - - - - - - - - - 11 12 12
";

    fn includes(cell: &str, value: u8) -> bool {
        cell != "-"
            && cell.split(',').any(|range| {
                let (low, high) = range.split_once('-').unwrap_or((range, range));
                (low.parse::<u8>().unwrap()..=high.parse().unwrap()).contains(&value)
            })
    }

    #[test]
    fn all_1296_readings_in_each_edition() {
        let rows: Vec<Vec<_>> = PRINT
            .trim()
            .lines()
            .map(|line| line.split_whitespace().collect())
            .collect();
        assert_eq!(rows.len(), 24);
        assert!(rows.iter().all(|row| row.len() == 18));
        let bands = [
            -11, -10, -7, -5, -3, -2, -1, 0, 1, 2, 3, 4, 5, 7, 9, 11, 14, 17,
        ];
        for edition in [Printed, September1979] {
            let mut counts = [0; 3]; // unique, missing, overlapping
            for (index, basic) in bands.into_iter().enumerate() {
                let col = Column::new(basic, 0).unwrap();
                for i in 0..36 {
                    let dice = [i / 6 + 1, i % 6 + 1];
                    let roll = dice[0] * 10 + dice[1];
                    let sum = dice[0] + dice[1];
                    let matches = |row: usize, n| {
                        let mut cell = rows[row][index];
                        if edition == September1979 && row == 17 && basic == 4 {
                            assert_eq!(cell, "24-45");
                            cell = "34-45";
                        }
                        includes(cell, n)
                    };
                    let percentages = |start: usize| {
                        [50, 40, 30, 25, 20, 15, 10, 5, 0]
                            .into_iter()
                            .enumerate()
                            .filter_map(|(r, p)| matches(start + r, roll).then_some(p))
                            .collect::<Vec<_>>()
                    };
                    let a = col.attacker(dice).unwrap();
                    assert_eq!(percentages(0), [a.loss_percent], "attacker {basic} {roll}");
                    counts[0] += 1;
                    assert_eq!(a.capture_check, matches(9, sum));
                    assert_eq!(a.engaged_if_no_retreat, matches(10, sum));
                    let d = col.defender(dice, edition).unwrap();
                    let expected = match percentages(11).as_slice() {
                        [] => {
                            counts[1] += 1;
                            Loss::Missing
                        }
                        &[p] => {
                            counts[0] += 1;
                            Loss::Percent(p)
                        }
                        &[p, q] => {
                            counts[2] += 1;
                            Loss::Overlap(p, q)
                        }
                        _ => panic!("unexpected third match"),
                    };
                    assert_eq!(d.loss, expected, "defender {edition:?} {basic} {roll}");
                    assert_eq!(d.capture_check, matches(20, sum));
                    for distance in 1..=3 {
                        assert_eq!(
                            d.minimum_retreat == Some(distance),
                            matches(20 + usize::from(distance), sum),
                            "retreat {basic} {sum}"
                        );
                    }
                }
            }
            assert_eq!(
                counts,
                match edition {
                    Printed => [1287, 3, 6],
                    September1979 => [1293, 3, 0],
                }
            );
        }
    }

    #[test]
    fn differential_boundaries_and_net_column_shifts() {
        for (i, (low, high)) in [
            (i32::MIN, -11),
            (-10, -8),
            (-7, -6),
            (-5, -4),
            (-3, -3),
            (-2, -2),
            (-1, -1),
            (0, 0),
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 6),
            (7, 8),
            (9, 10),
            (11, 13),
            (14, 16),
            (17, i32::MAX),
        ]
        .into_iter()
        .enumerate()
        {
            for basic in [low, high] {
                let col = Column::new(basic, 0).unwrap();
                assert_eq!(col.chart_column(), i + 2);
                assert_eq!(col.overrun(), basic >= 11);
                assert_eq!(Column::new(0, i as i32 - 7), Ok(col));
            }
        }
        assert_eq!(Column::new(4, -3), Column::new(1, 0)); // §15.32
        assert_eq!(Column::new(1, 2), Column::new(3, 0)); // §15.51
        assert_eq!(Column::new(5, 3), Column::new(11, 0));
        assert_eq!(Column::new(-8, -1), Column::new(-11, 0));
        for (basic, shift) in [(-11, -1), (17, 1), (0, i32::MIN), (0, i32::MAX)] {
            assert_eq!(Column::new(basic, shift), Err(Error::ShiftOutsideChart));
        }
    }

    #[test]
    fn section_15_73_examples_and_ordered_dice() {
        let col = Column::new(3, 0).unwrap();
        assert_eq!(
            col.attacker([3, 4]),
            Ok(Attacker {
                loss_percent: 5,
                capture_check: false,
                engaged_if_no_retreat: false
            })
        );
        assert_eq!(col.attacker([4, 3]).unwrap().loss_percent, 0);
        let d = col.defender([3, 4], Printed).unwrap();
        assert_eq!(d.minimum_retreat, Some(1));
        assert!(!d.capture_check);
        assert_eq!(
            col.defender([1, 2], Printed),
            Ok(Defender {
                loss: Loss::Percent(20),
                capture_check: true,
                minimum_retreat: None
            })
        );
        for dice in [[0, 1], [1, 0], [7, 1], [1, 7], [1, 8], [255, 255]] {
            assert_eq!(col.attacker(dice), Err(Error::InvalidDie));
            assert_eq!(col.defender(dice, Printed), Err(Error::InvalidDie));
        }
    }

    #[test]
    fn independent_indicators_survive_exceptions_and_zero_loss() {
        let two = Column::new(2, 0).unwrap();
        let four = Column::new(4, 0).unwrap();
        for edition in [Printed, September1979] {
            let gap = two.defender([3, 4], edition).unwrap();
            assert_eq!(gap.loss, Loss::Missing);
            assert_eq!(gap.minimum_retreat, Some(1));
            let both = four.defender([1, 2], edition).unwrap();
            assert!(both.capture_check);
            assert_eq!(both.minimum_retreat, Some(1));
            let disputed = four.defender([2, 4], edition).unwrap();
            assert_eq!(disputed.minimum_retreat, Some(1));
            assert_eq!(
                disputed.loss,
                if edition == Printed {
                    Loss::Overlap(15, 10)
                } else {
                    Loss::Percent(15)
                }
            );
        }
        let zero = two.attacker([6, 6]).unwrap();
        assert_eq!(zero.loss_percent, 0);
        assert!(zero.engaged_if_no_retreat);
    }
}
