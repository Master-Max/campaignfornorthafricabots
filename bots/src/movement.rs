pub mod routing;

use crate::{ClearRoute, Intent, Observation};

/// Advance as far as affordable, stopping at the objective.
pub fn choose<'a>(view: Observation<'_>, route: &ClearRoute<'a>, goal: &str) -> Intent<'a> {
    let index = |id: &str| route.hexes.iter().position(|&hex| hex == id);
    let (Some(start), Some(end)) = (index(view.hex), index(goal)) else {
        return Intent::Abstain;
    };
    if view.segment_closed || start == end {
        return Intent::Abstain;
    }

    let steps = route
        .totals
        .iter()
        .take(start.abs_diff(end))
        .take_while(|cost| cost.half_cp <= view.remaining_half_cp && cost.fuel <= view.onboard_fuel)
        .count();
    if steps == 0 {
        return Intent::Abstain;
    }
    let path = if start < end {
        route.hexes[start..=start + steps].to_vec()
    } else {
        route.hexes[start - steps..=start]
            .iter()
            .rev()
            .copied()
            .collect()
    };
    Intent::Move {
        expected_revision: view.revision,
        path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cost;

    #[test]
    fn uses_supplied_order_prices_and_revision() {
        let route = ClearRoute {
            hexes: &["03", "01", "02"],
            totals: vec![
                Cost {
                    half_cp: 3,
                    fuel: 2,
                },
                Cost {
                    half_cp: 6,
                    fuel: 2,
                },
            ],
        };
        let view = Observation {
            revision: 42,
            hex: "02",
            remaining_half_cp: 6,
            onboard_fuel: 2,
            segment_closed: false,
        };
        let expected = Intent::Move {
            expected_revision: 42,
            path: vec!["02", "01", "03"],
        };
        assert_eq!(choose(view, &route, "03"), expected);
        assert_eq!(choose(view, &route, "03"), expected);
        assert_eq!(
            choose(
                Observation {
                    hex: "missing",
                    ..view
                },
                &route,
                "03"
            ),
            Intent::Abstain
        );
    }
}
