//! Shared sculpt filter cache and orientation helpers (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_filter.hh";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written-partial: cloth simulation, automasking cache, ViewContext and IndexMask node gathering held as opaque stand-ins";
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub type Float4x4 = [[f32; 4]; 4];
pub type Float3x3 = [[f32; 3]; 3];
pub const IDENTITY4: Float4x4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum FilterOrientation { #[default] Local = 0, World = 1, View = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum TransformDisplacementMode { #[default] Original = 0, Incremental = 1 }
/// Filter cache shared by mesh/mask/color/cloth filters.
#[derive(Clone, Debug)]
pub struct Cache {
    pub enabled_axis: [bool; 3],
    pub random_seed: i32,
    pub iteration_count: i32,
    pub surface_smooth_laplacian_disp: Vec<Float3>,
    pub surface_smooth_shape_preservation: f32,
    pub surface_smooth_current_vertex: f32,
    pub sharpen_smooth_ratio: f32,
    pub sharpen_intensify_detail_strength: f32,
    pub sharpen_curvature_smooth_iterations: i32,
    pub sharpen_factor: Vec<f32>,
    pub detail_directions: Vec<Float3>,
    pub orientation: FilterOrientation,
    pub obmat: Float4x4,
    pub obmat_inv: Float4x4,
    pub viewmat: Float4x4,
    pub viewmat_inv: Float4x4,
    pub limit_surface_co: Vec<Float3>,
    pub node_mask: Vec<usize>,
    pub cloth_sim_present: bool,
    pub cloth_sim_pinch_point: Float3,
    pub active_face_set: i32,
    pub transform_displacement_mode: TransformDisplacementMode,
    pub automasking_present: bool,
    pub initial_normal: Float3,
    pub view_normal: Float3,
    /// Pre-smoothed HSL colors used by sharpening.
    pub pre_smoothed_color: Vec<Float4>,
    pub start_filter_strength: f32,
    pub has_dragged: bool,
}
impl Default for Cache {
    fn default() -> Self {
        Self {
            enabled_axis: [true; 3], random_seed: 0, iteration_count: 0,
            surface_smooth_laplacian_disp: Vec::new(),
            surface_smooth_shape_preservation: 0.5, surface_smooth_current_vertex: 0.5,
            sharpen_smooth_ratio: 0.35, sharpen_intensify_detail_strength: 0.0,
            sharpen_curvature_smooth_iterations: 0, sharpen_factor: Vec::new(),
            detail_directions: Vec::new(), orientation: FilterOrientation::Local,
            obmat: IDENTITY4, obmat_inv: IDENTITY4, viewmat: IDENTITY4, viewmat_inv: IDENTITY4,
            limit_surface_co: Vec::new(), node_mask: Vec::new(),
            cloth_sim_present: false, cloth_sim_pinch_point: [0.0; 3], active_face_set: 0,
            transform_displacement_mode: TransformDisplacementMode::Original,
            automasking_present: false, initial_normal: [0.0; 3], view_normal: [0.0; 3],
            pre_smoothed_color: Vec::new(), start_filter_strength: 1.0, has_dragged: false,
        }
    }
}
fn upper3x3(m: &Float4x4) -> Float3x3 {
    [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]]
}
/// Matrix taking object-space vectors into the filter orientation space.
pub fn to_orientation_space(cache: &Cache) -> Float3x3 {
    match cache.orientation {
        FilterOrientation::Local => upper3x3(&IDENTITY4),
        FilterOrientation::World => upper3x3(&cache.obmat),
        FilterOrientation::View => upper3x3(&cache.viewmat),
    }
}
pub fn to_object_space(cache: &Cache) -> Float3x3 {
    match cache.orientation {
        FilterOrientation::Local => upper3x3(&IDENTITY4),
        FilterOrientation::World => upper3x3(&cache.obmat_inv),
        FilterOrientation::View => upper3x3(&cache.viewmat_inv),
    }
}
pub fn zero_disabled_axis_components(cache: &Cache, vectors: &mut [Float3]) {
    for v in vectors.iter_mut() {
        for axis in 0..3 {
            if !cache.enabled_axis[axis] { v[axis] = 0.0; }
        }
    }
}
/// Operator properties registered for every filter (name, default, range).
pub struct OperatorProp { pub name: &'static str, pub default: f32, pub range: (f32, f32) }
pub const REGISTER_OPERATOR_PROPS: &[OperatorProp] = &[
    OperatorProp { name: "area_normal_radius", default: 0.25, range: (0.001, 5.0) },
    OperatorProp { name: "strength", default: 1.0, range: (-10.0, 10.0) },
    OperatorProp { name: "iteration_count", default: 1.0, range: (1.0, 10000.0) },
];
/// Cache init inputs (context/object/undo host objects are stand-ins).
#[derive(Clone, Copy, Debug)]
pub struct CacheInitParams {
    pub mouse: [f32; 2],
    pub area_normal_radius: f32,
    pub start_strength: f32,
    pub active_face_set: i32,
}
pub fn cache_init(params: CacheInitParams) -> Cache {
    let _ = params.mouse;
    let _ = params.area_normal_radius;
    Cache { start_filter_strength: params.start_strength,
        active_face_set: params.active_face_set, ..Cache::default() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn axis_zeroing_and_orientation() {
        let mut cache = Cache::default();
        cache.enabled_axis = [true, false, true];
        let mut v = vec![[1.0, 2.0, 3.0]];
        zero_disabled_axis_components(&cache, &mut v);
        assert_eq!(v[0], [1.0, 0.0, 3.0]);
        assert_eq!(to_orientation_space(&cache)[1][1], 1.0);
        assert_eq!(REGISTER_OPERATOR_PROPS[1].name, "strength");
    }
}
