//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_stats.h` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_stats.h";
pub const ORIGINAL_LINES: usize = 18;
pub const STATUS: &str = "written";

/// Timing statistics for one node.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct NodeStats {
    pub current_time: f64,
}
impl NodeStats {
    pub fn reset_current(&mut self) { self.current_time = 0.0; }
}

/// Aggregate operation timings into component and ID totals.
pub fn deg_eval_stats_aggregate(
    id_stats: &mut [NodeStats],
    component_stats: &mut [NodeStats],
    operation_times: &[(usize, usize, f64)],
) {
    for stats in id_stats.iter_mut() { stats.reset_current(); }
    for stats in component_stats.iter_mut() { stats.reset_current(); }
    for &(id_index, component_index, time) in operation_times {
        if let Some(stats) = id_stats.get_mut(id_index) {
            stats.current_time += time;
        }
        if let Some(stats) = component_stats.get_mut(component_index) {
            stats.current_time += time;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aggregation_resets_then_sums() {
        let mut ids = vec![NodeStats { current_time: 9.0 }];
        let mut comps = vec![NodeStats { current_time: 9.0 }, NodeStats::default()];
        deg_eval_stats_aggregate(&mut ids, &mut comps, &[(0, 0, 1.5), (0, 1, 2.5)]);
        assert_eq!(ids[0].current_time, 4.0);
        assert_eq!(comps[0].current_time, 1.5);
        assert_eq!(comps[1].current_time, 2.5);
    }
}
