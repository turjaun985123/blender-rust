//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_subdiv_modifier.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Subsurf modifier runtime data and GPU-subdiv eligibility.
//! Omissions: GPU cache/SSBO management; runtime state and mode
//! selection ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_subdiv_modifier.hh";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial";


pub const MAX_GPU_SUBDIV_SSBOS: i32 = 12;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubdivSettingsLite { pub level: i32, pub is_simple: bool, pub is_adaptive: bool }
#[derive(Clone, Debug, Default)]
pub struct SubsurfRuntimeData {
    pub settings: SubdivSettingsLite, pub has_subdiv_cpu: bool, pub has_subdiv_gpu: bool,
    pub used_cpu: bool, pub used_gpu: bool, pub has_gpu_subdiv: bool,
    pub resolution: i32, pub use_optimal_display: bool, pub use_loop_normals: bool,
    pub stats_totvert: i32, pub stats_totedge: i32, pub stats_faces_num: i32,
    pub stats_totloop: i32,
}
impl SubsurfRuntimeData {
    pub fn runtime_init(&mut self, use_render_params: bool, level: i32) -> bool {
        self.settings.level = level;
        self.resolution = (1 << level.max(0)) + 1;
        let _ = use_render_params;
        true
    }
    pub fn free_gpu_cache(&mut self) { self.has_subdiv_gpu = false; self.has_gpu_subdiv = false; }
}
/// GPU subdiv requires a manifold-ish quad mesh without split normals
/// beyond the SSBO budget.
pub fn can_do_gpu_subdiv(has_split_normals: bool, ssbos_needed: i32, level: i32) -> bool {
    !has_split_normals && ssbos_needed <= MAX_GPU_SUBDIV_SSBOS && level > 0
}
pub fn has_split_normals(corner_normals_differ: bool) -> bool { corner_normals_differ }
pub const MODIFIER_MODE_REALTIME: i32 = 1 << 0;
pub const MODIFIER_MODE_RENDER: i32 = 1 << 1;
pub const MODIFIER_MODE_EDITMODE: i32 = 1 << 2;
/// Mode bits the modifier must be enabled in for this evaluation.
pub fn eval_required_mode(is_final_render: bool, is_edit_mode: bool) -> i32 {
    if is_final_render { MODIFIER_MODE_RENDER }
    else { MODIFIER_MODE_REALTIME | if is_edit_mode { MODIFIER_MODE_EDITMODE } else { 0 } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn runtime_and_gpu() {
        let mut r = SubsurfRuntimeData::default();
        assert!(r.runtime_init(false, 2));
        assert_eq!(r.resolution, 5);
        assert!(can_do_gpu_subdiv(false, 4, 2));
        assert!(!can_do_gpu_subdiv(true, 4, 2));
        assert_eq!(eval_required_mode(true, false), MODIFIER_MODE_RENDER);
    }
}
