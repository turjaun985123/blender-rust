//! Sculpt Expand operator cache (header): falloff/target/recursion kinds and
//! the modal cache holding per-vertex and per-face falloff values.
//! Stand-in: brush/paint/scene pointers become plain settings fields; the
//! snap face-set set is a Vec; node mask is a Vec of node indices.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_expand.hh";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str = "written-partial: Brush/Paint/Scene pointers and IndexMask as plain fields, Cache layout and enums faithful";
pub type Float2 = [f32; 2];
pub type Float4 = [f32; 4];

/// Symmetry areas tracked for active connected components (upstream define).
pub const EXPAND_SYMM_AREAS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FalloffType {
    #[default]
    Geodesic,
    Topology,
    TopologyNormals,
    Normals,
    Sphere,
    BoundaryTopology,
    BoundaryFaceSet,
    ActiveFaceSet,
}
impl FalloffType {
    pub const ALL: [FalloffType; 8] = [
        Self::Geodesic, Self::Topology, Self::TopologyNormals, Self::Normals,
        Self::Sphere, Self::BoundaryTopology, Self::BoundaryFaceSet, Self::ActiveFaceSet,
    ];
    /// Modal falloff cycling advances through the list, wrapping around.
    pub fn cycle_next(self) -> Self {
        let i = Self::ALL.iter().position(|&f| f == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
    pub fn needs_geodesic(self) -> bool { matches!(self, Self::Geodesic) }
    pub fn needs_topology(self) -> bool {
        matches!(self, Self::Topology | Self::TopologyNormals | Self::BoundaryTopology)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TargetType {
    #[default]
    Mask,
    FaceSets,
    Colors,
}
impl TargetType {
    /// Gradients only make sense for mask and color targets.
    pub fn supports_gradient(self) -> bool { matches!(self, Self::Mask | Self::Colors) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RecursionType {
    #[default]
    Topology,
    Geodesic,
}

/// Modal expand cache. Falloff arrays are indexed by vertex / base-mesh face.
#[derive(Clone, Debug)]
pub struct Cache {
    pub target: TargetType,
    pub falloff_type: FalloffType,
    pub vert_falloff: Vec<f32>,
    pub max_vert_falloff: f32,
    pub face_falloff: Vec<f32>,
    pub max_face_falloff: f32,
    pub active_falloff: f32,
    pub all_enabled: bool,
    pub initial_mouse_move: Float2,
    pub initial_mouse: Float2,
    pub initial_active_vert: i32,
    pub initial_active_face_set: i32,
    pub max_geodesic_move_preview: i32,
    pub move_original_falloff_type: FalloffType,
    pub move_preview_falloff_type: FalloffType,
    pub next_face_set: i32,
    pub original_mouse_move: Float2,
    pub active_connected_islands: [i32; EXPAND_SYMM_AREAS],
    pub snap_enabled_face_sets: Option<Vec<i32>>,
    pub texture_distortion_strength: f32,
    pub node_mask: Vec<i32>,
    pub loop_count: i32,
    pub invert: bool,
    pub preserve: bool,
    pub falloff_gradient: bool,
    pub brush_gradient: bool,
    pub move_mode: bool,
    pub snap: bool,
    pub modify_active_face_set: bool,
    pub reposition_pivot: bool,
    pub fill_color: Float4,
    pub blend_mode: i16,
    pub initial_face_sets: Vec<i32>,
    pub original_mask: Vec<f32>,
    pub original_face_sets: Vec<i32>,
    pub original_colors: Vec<Float4>,
    pub check_islands: bool,
    pub normal_falloff_blur_steps: i32,
}
impl Default for Cache {
    fn default() -> Self {
        Self {
            target: TargetType::default(),
            falloff_type: FalloffType::default(),
            vert_falloff: Vec::new(), max_vert_falloff: 0.0,
            face_falloff: Vec::new(), max_face_falloff: 0.0,
            active_falloff: 0.0, all_enabled: false,
            initial_mouse_move: [0.0; 2], initial_mouse: [0.0; 2],
            initial_active_vert: -1, initial_active_face_set: 0,
            max_geodesic_move_preview: 0,
            move_original_falloff_type: FalloffType::default(),
            move_preview_falloff_type: FalloffType::default(),
            next_face_set: 1, original_mouse_move: [0.0; 2],
            active_connected_islands: [-1; EXPAND_SYMM_AREAS],
            snap_enabled_face_sets: None,
            texture_distortion_strength: 0.0,
            node_mask: Vec::new(), loop_count: 1,
            invert: false, preserve: false,
            falloff_gradient: false, brush_gradient: false,
            move_mode: false, snap: false,
            modify_active_face_set: false, reposition_pivot: false,
            fill_color: [0.0, 0.0, 0.0, 1.0], blend_mode: 0,
            initial_face_sets: Vec::new(), original_mask: Vec::new(),
            original_face_sets: Vec::new(), original_colors: Vec::new(),
            check_islands: false, normal_falloff_blur_steps: 0,
        }
    }
}
impl Cache {
    pub fn new(target: TargetType, falloff_type: FalloffType, vert_count: usize,
               face_count: usize) -> Self {
        Self {
            target, falloff_type,
            vert_falloff: vec![0.0; vert_count],
            face_falloff: vec![0.0; face_count],
            ..Default::default()
        }
    }
    pub fn update_max_vert_falloff(&mut self) {
        self.max_vert_falloff = self.vert_falloff.iter().copied()
            .filter(|v| v.is_finite()).fold(0.0f32, f32::max);
    }
    pub fn update_max_face_falloff(&mut self) {
        self.max_face_falloff = self.face_falloff.iter().copied()
            .filter(|v| v.is_finite()).fold(0.0f32, f32::max);
    }
    pub fn snap_contains(&self, face_set: i32) -> bool {
        self.snap_enabled_face_sets.as_ref()
            .map(|s| s.contains(&face_set)).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn falloff_cycle_wraps() {
        assert_eq!(FalloffType::Geodesic.cycle_next(), FalloffType::Topology);
        assert_eq!(FalloffType::ActiveFaceSet.cycle_next(), FalloffType::Geodesic);
        assert_eq!(EXPAND_SYMM_AREAS, 8);
    }
    #[test]
    fn cache_maxima() {
        let mut c = Cache::new(TargetType::Mask, FalloffType::Sphere, 3, 2);
        c.vert_falloff = vec![0.5, 2.0, 1.0];
        c.face_falloff = vec![0.25, 0.75];
        c.update_max_vert_falloff();
        c.update_max_face_falloff();
        assert_eq!(c.max_vert_falloff, 2.0);
        assert_eq!(c.max_face_falloff, 0.75);
        assert!(TargetType::Colors.supports_gradient());
        assert!(!TargetType::FaceSets.supports_gradient());
    }
}
