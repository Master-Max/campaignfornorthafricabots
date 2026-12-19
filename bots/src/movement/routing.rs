//! Single-order routing on a public graph of uniform Clear crossings.
use crate::{Cost, Intent, Observation};
use std::collections::{BTreeMap, VecDeque};

/// Directed neighbors in public tie-break order. Missing edges are unusable.
pub type Graph<'a> = BTreeMap<&'a str, Vec<&'a str>>;

/// Follow the longest affordable prefix of a shortest route. Each price
/// covers the entire order of one, two, ... entries, including fuel rounding.
pub fn choose<'a>(
    view: Observation<'_>,
    graph: &Graph<'a>,
    totals: &[Cost],
    goal: &str,
) -> Intent<'a> {
    let Some((&start, _)) = graph.get_key_value(view.hex) else {
        return Intent::Abstain;
    };
    if view.segment_closed || start == goal || !graph.contains_key(goal) {
        return Intent::Abstain;
    }
    let budget = totals
        .iter()
        .take_while(|price| {
            price.half_cp <= view.remaining_half_cp && price.fuel <= view.onboard_fuel
        })
        .count();
    if budget == 0 {
        return Intent::Abstain;
    }

    // Search beyond this segment's budget so a dead end never earns progress.
    let mut queue = VecDeque::from([start]);
    let mut parent = BTreeMap::from([(start, start)]);
    while let Some(hex) = queue.pop_front() {
        if hex == goal {
            let mut path = vec![hex];
            let mut current = hex;
            while current != start {
                current = parent[current];
                path.push(current);
            }
            path.reverse();
            path.truncate(budget + 1);
            return Intent::Move {
                expected_revision: view.revision,
                path,
            };
        }
        for &next in &graph[hex] {
            if graph.contains_key(next) && !parent.contains_key(next) {
                parent.insert(next, hex);
                queue.push_back(next);
            }
        }
    }
    Intent::Abstain
}
