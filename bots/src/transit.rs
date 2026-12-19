//! Practice seat on the uniform Clear patch. No referee, window or dice.
use cna_bots::{
    movement::routing::{choose, Graph},
    Cost, Intent, Observation,
};

/// A standing objective and a voluntary limit on entries between stops.
/// The owner knows its own printed fuel rate (p. 138).
pub struct Driver<'a> {
    pub goal: &'a str,
    pub pace: usize,
    pub rate: u32,
}

impl Driver<'_> {
    /// Only a rejected single entry identifies the prohibited neighbor.
    /// For a longer route, give up without inferring a hidden location.
    pub fn after_block(
        &self,
        view: Observation<'_>,
        map: &mut Graph<'static>,
        rejected: &Intent<'_>,
    ) -> Intent<'static> {
        if let Intent::Move { path, .. } = rejected {
            if path.len() == 2 {
                map.remove(path[1]);
                return self.decide(view, map);
            }
        }
        Intent::Abstain
    }

    pub fn decide(&self, view: Observation<'_>, map: &Graph<'static>) -> Intent<'static> {
        // §8.37 Clear/Mot, §49.13 whole groups per segment (provisional).
        // The same estimate applies to any direction on this patch.
        let totals: Vec<_> = (1..map.len())
            .take(self.pace)
            .map(|steps| {
                let half_cp = 4 * steps as u32;
                Cost {
                    half_cp,
                    fuel: half_cp.div_ceil(10) * self.rate,
                }
            })
            .collect();
        choose(view, map, &totals, self.goal)
    }
}
