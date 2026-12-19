//! Motorized entry costs for the six crossings documented in fixtures/route.md.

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

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Board {
    path: &'static [&'static str],
}

impl Board {
    pub fn example() -> Board {
        Board {
            path: Self::example_path(),
        }
    }

    /// Origin followed by the six eastward destinations.
    pub fn example_path() -> &'static [&'static str] {
        &PATH
    }

    /// Cost in half CP. Only the six clear crossings work in both directions.
    pub fn edge_cost(&self, from: &str, to: &str) -> Option<u16> {
        self.crossing(from, to).map(|edge| edge.half_cp)
    }

    pub(crate) fn crossing(&self, from: &str, to: &str) -> Option<Crossing> {
        self.path
            .windows(2)
            .any(|edge| edge == [from, to] || edge == [to, from])
            .then_some(CLEAR)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.path.contains(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::Board;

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
