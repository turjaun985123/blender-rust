//! BVH builder declaration: objects, primitive references, output index
//! arrays, build parameters and progress/spatial-split state.
//! Own-word mirror over stand-ins; bodies live in build_cpp.
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/build.h";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Vec3, pub max: Vec3 }
impl BoundBox {
    pub fn empty() -> Self { Self { min: Vec3 { x: f32::INFINITY, y: f32::INFINITY, z: f32::INFINITY },
        max: Vec3 { x: f32::NEG_INFINITY, y: f32::NEG_INFINITY, z: f32::NEG_INFINITY } } }
    pub fn is_empty(&self) -> bool { self.min.x > self.max.x }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference { pub bounds: BoundBox, pub prim_index: i32, pub object_index: i32, pub prim_type: i32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhRange { pub start: usize, pub end: usize, pub bounds: BoundBox }
impl BvhRange { pub fn size(&self) -> usize { self.end.saturating_sub(self.start) } }

/// Scene stand-ins the builder reads primitives from.
#[derive(Clone, Debug, Default)] pub struct Mesh { pub num_triangles: usize, pub bounds: Option<BoundBox> }
#[derive(Clone, Debug, Default)] pub struct Hair { pub num_curves: usize, pub segments_per_curve: usize }
#[derive(Clone, Debug, Default)] pub struct PointCloud { pub num_points: usize }
#[derive(Clone, Debug, Default)] pub struct Geometry { pub kind: GeometryKind, pub num_primitives: usize }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryKind { #[default] Mesh, Hair, PointCloud, Volume, Object }
#[derive(Clone, Debug, Default)] pub struct SceneObject { pub geometry_index: usize, pub bounds: Option<BoundBox> }
#[derive(Clone, Debug, Default)] pub struct Progress { pub fraction: f64, pub status: String }

#[derive(Clone, Debug, PartialEq)]
pub enum BvhNode {
    Leaf { start: usize, end: usize, bounds: BoundBox },
    Inner { bounds: BoundBox, left: Box<BvhNode>, right: Box<BvhNode> },
}
impl BvhNode {
    pub fn bounds(&self) -> BoundBox {
        match self { Self::Leaf { bounds, .. } | Self::Inner { bounds, .. } => *bounds }
    }
    pub fn is_leaf(&self) -> bool { matches!(self, Self::Leaf { .. }) }
}
pub type InnerNode = BvhNode;
pub struct BvhBuildTask { pub range: BvhRange, pub level: i32 }
pub struct BvhSpatialSplitBuildTask { pub range: BvhRange, pub level: i32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhParams {
    pub use_spatial_split: bool,
    pub use_unaligned_nodes: bool,
    pub max_leaf_size: usize,
    pub spatial_split_alpha: f32,
    pub num_motion_steps: usize,
}
impl Default for BvhParams {
    fn default() -> Self { Self { use_spatial_split: false, use_unaligned_nodes: false,
        max_leaf_size: 1, spatial_split_alpha: 1e-5, num_motion_steps: 1 } }
}
pub const THREAD_TASK_SIZE: usize = 4096;

/// Builder state. Output primitive arrays are owned here (the original
/// borrows them); `need_prim_time` follows from motion steps > 1.
#[derive(Clone, Debug)]
pub struct BvhBuild {
    pub objects: Vec<SceneObject>,
    pub references: Vec<BvhReference>,
    pub num_original_references: usize,
    pub prim_type: Vec<i32>,
    pub prim_index: Vec<i32>,
    pub prim_object: Vec<i32>,
    pub prim_time: Vec<[f32; 2]>,
    pub need_prim_time: bool,
    pub params: BvhParams,
    pub progress: Progress,
    pub progress_start_time: f64,
    pub progress_count: usize,
    pub progress_total: usize,
    pub progress_original_total: usize,
    pub spatial_min_overlap: f32,
    pub spatial_free_index: usize,
    pub num_threads: usize,
    pub unaligned_enabled: bool,
}
impl BvhBuild {
    pub fn new(objects: Vec<SceneObject>, params: BvhParams) -> Self {
        Self { need_prim_time: params.num_motion_steps > 1, objects,
            references: Vec::new(), num_original_references: 0,
            prim_type: Vec::new(), prim_index: Vec::new(), prim_object: Vec::new(),
            prim_time: Vec::new(), params, progress: Progress::default(),
            progress_start_time: 0.0, progress_count: 0, progress_total: 0,
            progress_original_total: 0, spatial_min_overlap: 0.0,
            spatial_free_index: 0, num_threads: 1,
            unaligned_enabled: params.use_unaligned_nodes }
    }
    /// Whether a range is big enough to hand to a worker thread.
    pub fn should_thread(&self, range: &BvhRange) -> bool {
        range.size() >= THREAD_TASK_SIZE && self.num_threads > 1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn motion_implies_prim_time() {
        let b = BvhBuild::new(vec![], BvhParams { num_motion_steps: 3, ..Default::default() });
        assert!(b.need_prim_time && !b.should_thread(&BvhRange { start: 0, end: 10, bounds: BoundBox::empty() }));
    }
}
