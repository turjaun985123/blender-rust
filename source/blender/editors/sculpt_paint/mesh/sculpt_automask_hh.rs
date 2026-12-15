//! Auto-masking settings/cache (header): influences gating a stroke
//! (topology, face sets, boundary, cavity, normals, occlusion) + caches.
//! Stand-ins: CurveMapping -> sampled curve; depsgraph/PBVH -> slices.
//! Flag values verified in DNA_brush_enums.h; PAINT_SYMM_AREAS=8.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_automask.hh";
pub const ORIGINAL_LINES: u32 = 199;
pub const STATUS: &str = "written-partial: CurveMapping/PBVH/depsgraph stand-ins, Settings/Cache layout and flags faithful";
pub const PAINT_SYMM_AREAS: usize = 8;
pub const AUTOMASKING_BOUNDARY_EDGES_MAX_PROPAGATION_STEPS: i32 = 20;
pub mod flags {
    pub const TOPOLOGY: u32 = 1 << 0;
    pub const FACE_SETS: u32 = 1 << 1;
    pub const BOUNDARY_EDGES: u32 = 1 << 2;
    pub const BOUNDARY_FACE_SETS: u32 = 1 << 3;
    pub const CAVITY_NORMAL: u32 = 1 << 4;
    pub const CAVITY_INVERTED: u32 = 1 << 5;
    pub const CAVITY_ALL: u32 = (1 << 4) | (1 << 5);
    pub const CAVITY_USE_CURVE: u32 = 1 << 6;
    pub const BRUSH_NORMAL: u32 = 1 << 8;
    pub const VIEW_NORMAL: u32 = 1 << 9;
    pub const VIEW_OCCLUSION: u32 = 1 << 10;
    pub const ENABLING: u32 = TOPOLOGY | FACE_SETS | BOUNDARY_EDGES | BOUNDARY_FACE_SETS
        | BRUSH_NORMAL | VIEW_NORMAL | CAVITY_ALL;
}
pub fn flag_is_set(bits: u32, flag: u32) -> bool { bits & flag != 0 }
#[derive(Clone, Debug, Default)]
pub struct CavityCurve { pub samples: Vec<f32> }
impl CavityCurve {
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.samples.is_empty() { return x; }
        let t = x.clamp(0.0, 1.0) * (self.samples.len() - 1) as f32;
        let i = t.floor() as usize;
        let a = self.samples[i];
        let b = self.samples[(i + 1).min(self.samples.len() - 1)];
        a + (b - a) * (t - i as f32)
    }
}
#[derive(Clone, Debug)]
pub struct Settings {
    pub flags: u32,
    pub initial_face_set: i32,
    pub initial_island_nr: [i32; PAINT_SYMM_AREAS],
    pub cavity_factor: f32,
    pub cavity_blur_steps: i32,
    pub cavity_curve: Option<CavityCurve>,
    pub start_normal_limit: f32,
    pub start_normal_falloff: f32,
    pub view_normal_limit: f32,
    pub view_normal_falloff: f32,
    pub topology_use_brush_limit: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self { flags: 0, initial_face_set: 0, initial_island_nr: [-1; PAINT_SYMM_AREAS],
            cavity_factor: 0.0, cavity_blur_steps: 0, cavity_curve: None,
            start_normal_limit: 0.0, start_normal_falloff: 0.0,
            view_normal_limit: 0.0, view_normal_falloff: 0.0, topology_use_brush_limit: false }
    }
}
impl Settings {
    pub fn mode_enabled(&self, mode: u32) -> bool { flag_is_set(self.flags, mode) }
    pub fn any_enabled(&self) -> bool { self.flags & flags::ENABLING != 0 }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i8)]
pub enum OcclusionValue { #[default] Unknown = 0, Visible = 1, Occluded = 2 }
#[derive(Clone, Debug, Default)]
pub struct Cache {
    pub settings: Settings,
    pub factor: Vec<f32>,
    pub occlusion: Vec<OcclusionValue>,
    /// -1 = not calculated yet.
    pub cavity_factor: Vec<f32>,
}
impl Cache {
    pub fn new(settings: Settings, verts_num: usize) -> Self {
        Self { settings, factor: Vec::new(),
            occlusion: vec![OcclusionValue::Unknown; verts_num],
            cavity_factor: vec![-1.0; verts_num] }
    }
    pub fn cavity_pending(&self, vert: usize) -> bool {
        self.cavity_factor.get(vert).copied().unwrap_or(-1.0) < 0.0
    }
    /// Fill pending entries only; calculated verts are a no-op upstream.
    pub fn calc_cavity_factor(&mut self, computed: &[f32]) {
        for (d, s) in self.cavity_factor.iter_mut().zip(computed) {
            if *d < 0.0 { *d = *s; }
        }
    }
    pub fn occlusion_factor(&mut self, vert: usize, occluded_now: bool) -> bool {
        match self.occlusion.get_mut(vert) {
            Some(slot) => {
                if *slot == OcclusionValue::Unknown {
                    *slot = if occluded_now { OcclusionValue::Occluded } else { OcclusionValue::Visible };
                }
                *slot == OcclusionValue::Occluded
            }
            None => false,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActiveCache { Stroke, Filter, None }
pub fn active_cache_get(stroke: bool, filter: bool) -> ActiveCache {
    if stroke { ActiveCache::Stroke } else if filter { ActiveCache::Filter } else { ActiveCache::None }
}
/// Inline null-cache wrapper: no cache leaves factors untouched.
pub fn calc_vert_factors_opt(cache: Option<&Cache>, verts: &[i32], factors: &mut [f32]) {
    if let Some(cache) = cache {
        for (v, f) in verts.iter().zip(factors.iter_mut()) {
            if let Some(c) = cache.factor.get(*v as usize) { *f *= c; }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flags_and_cache() {
        assert_eq!(flags::CAVITY_ALL, 0b110000);
        let mut s = Settings::default();
        s.flags = flags::VIEW_OCCLUSION;
        assert!(!s.any_enabled());
        s.flags |= flags::CAVITY_INVERTED;
        assert!(s.any_enabled());
        let mut c = Cache::new(s, 3);
        c.cavity_factor[1] = 0.25;
        c.calc_cavity_factor(&[0.5, 0.9, 0.1]);
        assert_eq!(c.cavity_factor, vec![0.5, 0.25, 0.1]);
        assert!(c.occlusion_factor(0, true));
        assert!(c.occlusion_factor(0, false));
    }
}
