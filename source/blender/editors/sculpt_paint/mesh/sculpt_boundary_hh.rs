//! Boundary brush data (header): the active boundary loop, distances along
//! it, topology propagation info and per-deform (bend/slide/twist) data.
//! Stand-ins: Map -> Vec of pairs, SubdivCCG/BMVert -> vertex indices,
//! GPU preview draw -> preview geometry extraction. Deform/falloff enum
//! values verified in DNA_brush_enums.h.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_boundary.hh";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written-partial: grids/BMesh/GPU-draw stand-ins, SculptBoundary layout and enums faithful";
pub type Float3 = [f32; 3];
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum BoundaryDeformType {
    #[default] Bend = 0, Expand = 1, Inflate = 2, Grab = 3, Twist = 4, Smooth = 5,
}
impl BoundaryDeformType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v { 0 => Self::Bend, 1 => Self::Expand, 2 => Self::Inflate,
            3 => Self::Grab, 4 => Self::Twist, 5 => Self::Smooth, _ => return None })
    }
    /// Bend/Twist strength is an angle; Expand/Inflate a displacement.
    pub fn is_angular(self) -> bool { matches!(self, Self::Bend | Self::Twist) }
    pub fn needs_bend_data(self) -> bool { matches!(self, Self::Bend) }
    pub fn needs_slide_data(self) -> bool { matches!(self, Self::Expand) }
    pub fn needs_twist_data(self) -> bool { matches!(self, Self::Twist) }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum BoundaryFalloffType {
    #[default] Constant = 0, Radius = 1, Loop = 2, LoopInvert = 3,
}
impl BoundaryFalloffType {
    pub fn uses_boundary_distances(self) -> bool { self != Self::Constant }
}
#[derive(Clone, Debug, Default)]
pub struct EditInfo {
    pub original_vertex_i: Vec<i32>,
    pub propagation_steps_num: Vec<i32>,
    pub strength_factor: Vec<f32>,
}
#[derive(Clone, Debug, Default)]
pub struct BendData { pub pivot_rotation_axis: Vec<Float3>, pub pivot_positions: Vec<Float3> }
#[derive(Clone, Debug, Default)]
pub struct SlideData { pub directions: Vec<Float3> }
#[derive(Clone, Debug, Default)]
pub struct TwistData { pub rotation_axis: Float3, pub pivot_position: Float3 }
#[derive(Clone, Debug, Default)]
pub struct SculptBoundary {
    pub verts: Vec<i32>,
    /// (vert, distance along boundary); non-boundary verts read as 0.
    pub distance: Vec<(i32, f32)>,
    pub edges: Vec<(Float3, Float3)>,
    pub initial_vert_i: i32,
    pub pivot_position: Float3,
    pub initial_vert_position: Float3,
    pub max_propagation_steps: i32,
    pub edit_info: EditInfo,
    pub bend: BendData,
    pub slide: SlideData,
    pub twist: TwistData,
}
impl SculptBoundary {
    pub fn distance_of(&self, vert: i32) -> f32 {
        self.distance.iter().find(|(v, _)| *v == vert).map(|(_, d)| *d).unwrap_or(0.0)
    }
    pub fn is_empty(&self) -> bool { self.verts.is_empty() }
}
/// SculptBoundaryInfoCache stand-in (DNA_mesh_types.h): boundary vert flags
/// plus ordered boundary edges.
#[derive(Clone, Debug, Default)]
pub struct BoundaryInfoCache {
    pub verts: Vec<bool>,
    pub edges: Vec<(i32, i32)>,
}
impl BoundaryInfoCache {
    pub fn vert_is_boundary(&self, vert: i32) -> bool {
        self.verts.get(vert as usize).copied().unwrap_or(false)
    }
}
#[derive(Clone, Debug, Default)]
pub struct SculptBoundaryPreview {
    pub edges: Vec<(Float3, Float3)>,
    pub pivot_position: Float3,
    pub initial_vert_position: Float3,
}
impl SculptBoundaryPreview {
    pub fn from_boundary(b: &SculptBoundary) -> Self {
        Self { edges: b.edges.clone(), pivot_position: b.pivot_position,
            initial_vert_position: b.initial_vert_position }
    }
    /// Preview line width upstream (edges and pivot line both 2.0).
    pub const LINE_WIDTH: f32 = 2.0;
    pub const PIVOT_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 0.8];
}
/// Ordered edge key (BLI OrderedEdge): smaller index first.
pub fn ordered_edge(a: i32, b: i32) -> (i32, i32) { if a <= b { (a, b) } else { (b, a) } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enums_and_lookup() {
        assert_eq!(BoundaryDeformType::from_i32(5), Some(BoundaryDeformType::Smooth));
        assert_eq!(BoundaryDeformType::from_i32(6), None);
        assert!(BoundaryDeformType::Bend.is_angular());
        assert!(!BoundaryFalloffType::Constant.uses_boundary_distances());
        let mut b = SculptBoundary::default();
        b.distance.push((3, 1.5));
        assert_eq!(b.distance_of(3), 1.5);
        assert_eq!(b.distance_of(9), 0.0);
        assert_eq!(ordered_edge(5, 2), (2, 5));
    }
}
