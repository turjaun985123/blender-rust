//! Timing statistics for subdivision construction/evaluation.

use std::time::Instant;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_stats.cc";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written";

/// Measured phases; order matches storage order (original StatsValue).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum StatsValue {
    TopologyRefinerCreation = 0,
    SubdivToMesh,
    SubdivToMeshGeometry,
    EvaluatorCreate,
    EvaluatorRefine,
    SubdivToCcg,
    SubdivToCcgElements,
    TopologyCompare,
}
pub const NUM_SUBDIV_STATS_VALUES: usize = 8;
const DESCRIPTIONS: [&str; NUM_SUBDIV_STATS_VALUES] = [
    "Topology refiner creation time",
    "Subdivision to mesh time",
    "    Geometry time",
    "Evaluator creation time",
    "Evaluator refine time",
    "Subdivision to CCG time",
    "    Elements time",
    "Topology comparison time",
];

#[derive(Clone, Debug)]
pub struct SubdivStats {
    values: [f64; NUM_SUBDIV_STATS_VALUES],
    begin: [Option<Instant>; NUM_SUBDIV_STATS_VALUES],
    manual_now: Option<f64>,
    manual_begin: [f64; NUM_SUBDIV_STATS_VALUES],
}
impl Default for SubdivStats {
    fn default() -> Self {
        Self::new()
    }
}
impl SubdivStats {
    pub fn new() -> Self {
        Self {
            values: [0.0; NUM_SUBDIV_STATS_VALUES],
            begin: [None; NUM_SUBDIV_STATS_VALUES],
            manual_now: None,
            manual_begin: [0.0; NUM_SUBDIV_STATS_VALUES],
        }
    }
    pub fn value(&self, which: StatsValue) -> f64 {
        self.values[which as usize]
    }
    pub fn topology_refiner_creation_time(&self) -> f64 {
        self.value(StatsValue::TopologyRefinerCreation)
    }
    pub fn subdiv_to_mesh_time(&self) -> f64 {
        self.value(StatsValue::SubdivToMesh)
    }
    pub fn subdiv_to_mesh_geometry_time(&self) -> f64 {
        self.value(StatsValue::SubdivToMeshGeometry)
    }
    pub fn evaluator_creation_time(&self) -> f64 {
        self.value(StatsValue::EvaluatorCreate)
    }
    pub fn evaluator_refine_time(&self) -> f64 {
        self.value(StatsValue::EvaluatorRefine)
    }
    pub fn subdiv_to_ccg_time(&self) -> f64 {
        self.value(StatsValue::SubdivToCcg)
    }
    pub fn subdiv_to_ccg_elements_time(&self) -> f64 {
        self.value(StatsValue::SubdivToCcgElements)
    }
    pub fn topology_compare_time(&self) -> f64 {
        self.value(StatsValue::TopologyCompare)
    }
    /// Test hook: pin clock to `now` seconds.
    pub fn set_manual_clock(&mut self, now: Option<f64>) {
        self.manual_now = now;
    }
}

pub fn stats_init(stats: &mut SubdivStats) {
    *stats = SubdivStats::new();
}
pub fn stats_begin(stats: &mut SubdivStats, value: StatsValue) {
    if let Some(now) = stats.manual_now {
        stats.manual_begin[value as usize] = now;
    } else {
        stats.begin[value as usize] = Some(Instant::now());
    }
}
pub fn stats_end(stats: &mut SubdivStats, value: StatsValue) {
    if let Some(now) = stats.manual_now {
        stats.values[value as usize] = now - stats.manual_begin[value as usize];
    } else if let Some(begin) = stats.begin[value as usize].take() {
        stats.values[value as usize] = begin.elapsed().as_secs_f64();
    }
}
pub fn stats_reset(stats: &mut SubdivStats, value: StatsValue) {
    stats.values[value as usize] = 0.0;
}
pub fn stats_format(stats: &SubdivStats) -> String {
    let mut out = String::from("Subdivision surface statistics:\n");
    for (i, d) in DESCRIPTIONS.iter().enumerate() {
        if stats.values[i] > 0.0 {
            out.push_str(&format!("  {}: {} (sec)\n", d, stats.values[i]));
        }
    }
    out
}
pub fn stats_print(stats: &SubdivStats) {
    print!("{}", stats_format(stats));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measure_reset_format() {
        let mut s = SubdivStats::new();
        s.set_manual_clock(Some(10.0));
        stats_begin(&mut s, StatsValue::SubdivToMesh);
        s.set_manual_clock(Some(12.0));
        stats_end(&mut s, StatsValue::SubdivToMesh);
        assert_eq!(s.subdiv_to_mesh_time(), 2.0);
        assert!(stats_format(&s).contains("Subdivision to mesh time: 2 (sec)"));
        stats_reset(&mut s, StatsValue::SubdivToMesh);
        assert_eq!(stats_format(&s), "Subdivision surface statistics:\n");
        stats_init(&mut s);
        assert_eq!(s.evaluator_refine_time(), 0.0);
    }
}
