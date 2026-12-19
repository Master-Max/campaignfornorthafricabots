//! Bounded Clear terrain fixtures. See fixtures/route.md and fixtures/route-patch.md.

const PATH: [&str; 7] = [
    "B1219", "B1220", "B1221", "B1222", "B1223", "B1224", "B1225",
];
// §8.37 (p. 70), Clear / Mot and Breakdown Value. No hexside surcharge.
// September §8.37 changes tracks and chart notes, not these cells.
pub(crate) struct Crossing {
    pub half_cp: u16,
    pub half_bp: u32,
}

const CLEAR: Crossing = Crossing {
    half_cp: 4,
    half_bp: 8,
};

// Each row starts at (first_q, r) in data/map/atlas.json and runs east.
#[derive(Debug, Clone, Eq, PartialEq)]
struct Row {
    first_q: i16,
    r: i16,
    ids: [&'static str; 7],
}

const ROWS: [Row; 3] = [
    Row {
        first_q: 56,
        r: -10,
        ids: [
            "B1119", "B1120", "B1121", "B1122", "B1123", "B1124", "B1125",
        ],
    },
    Row {
        first_q: 57,
        r: -11,
        ids: PATH,
    },
    Row {
        first_q: 57,
        r: -12,
        ids: [
            "B1319", "B1320", "B1321", "B1322", "B1323", "B1324", "B1325",
        ],
    },
];

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Board {
    rows: &'static [Row],
}

impl Board {
    pub fn example() -> Board {
        Board { rows: &ROWS[1..2] }
    }

    /// All 21 reviewed cells on sheet B, restricted to their internal edges.
    pub fn route_patch() -> Board {
        Board { rows: &ROWS }
    }

    /// Origin followed by the six eastward destinations.
    pub fn example_path() -> &'static [&'static str] {
        &PATH
    }

    fn axial(&self, id: &str) -> Option<(i16, i16)> {
        self.rows.iter().find_map(|row| {
            let offset = row.ids.iter().position(|&cell| cell == id)?;
            Some((row.first_q + offset as i16, row.r))
        })
    }

    fn adjacent(&self, from: &str, to: &str) -> bool {
        let (Some((q, r)), Some((x, y))) = (self.axial(from), self.axial(to)) else {
            return false;
        };
        matches!(
            (x - q, y - r),
            (1, 0) | (-1, 0) | (0, 1) | (0, -1) | (1, -1) | (-1, 1)
        )
    }

    /// Motorized entry cost in half CP for a supported directed step.
    pub fn edge_cost(&self, from: &str, to: &str) -> Option<u16> {
        self.crossing(from, to).map(|edge| edge.half_cp)
    }

    pub(crate) fn crossing(&self, from: &str, to: &str) -> Option<Crossing> {
        self.adjacent(from, to).then_some(CLEAR)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.axial(id).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::Board;

    #[test]
    fn clear_entries_keep_the_separate_breakdown_value() {
        let board = Board::route_patch();
        for from in ["B1122", "B1123", "B1221", "B1223", "B1322", "B1323"] {
            assert_eq!(board.crossing(from, "B1222").unwrap().half_bp, 8);
        }
    }

    #[test]
    fn eastward_entries_cost_twelve_cp() {
        let board = Board::example();
        let path = Board::example_path();
        assert_eq!(
            path,
            ["B1219", "B1220", "B1221", "B1222", "B1223", "B1224", "B1225"]
        );
        let total: Option<u16> = path
            .windows(2)
            .map(|pair| board.edge_cost(pair[0], pair[1]))
            .sum();
        assert_eq!(total, Some(24));
    }

    #[test]
    fn only_consecutive_neighbors_are_supported_in_either_direction() {
        let board = Board::example();
        for (i, &from) in Board::example_path().iter().enumerate() {
            assert!(board.contains(from));
            for (j, &to) in Board::example_path().iter().enumerate() {
                let expected = (i.abs_diff(j) == 1).then_some(4);
                assert_eq!(board.edge_cost(from, to), expected, "{from} to {to}");
            }
        }
    }

    #[test]
    fn excludes_even_real_neighbors_outside_the_fixture() {
        let board = Board::example();
        for (inside, outside) in [
            ("B1219", "B1218"),
            ("B1225", "B1226"),
            ("B1222", "B1322"),
            ("B1220", ""),
            ("B1221", "unknown"),
        ] {
            assert!(!board.contains(outside));
            assert_eq!(board.edge_cost(inside, outside), None);
            assert_eq!(board.edge_cost(outside, inside), None);
        }
    }
}
