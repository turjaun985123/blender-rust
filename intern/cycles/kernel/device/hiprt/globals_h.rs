//! Rust port of upstream Blender file `intern/cycles/kernel/device/hiprt/globals.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/hiprt/globals.h";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";

/// Kernel parameter block for HIPRT: the constant scene data plus one
/// named array slot per entry of kernel/data_arrays.h (plus user_instance_id and blas_ptr arrays).
#[derive(Clone, Debug, Default)]
pub struct KernelParams {
    pub arrays: std::collections::BTreeMap<&'static str, ArraySlot>,
    pub integrator_state_len: usize,
    pub data_words: Vec<u32>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArraySlot { pub len: usize, pub writable: bool, pub elem_size: usize }
pub const DATA_ARRAYS: &[(&str, &str, bool)] = &[
    ("user_instance_id", "int", false),
    ("blas_ptr", "uint64_t", false),
    ("name", "type", false),
    ("name", "type", true),
    ("name", "type", false),
    ("bvh_nodes", "float4", false),
    ("bvh_leaf_nodes", "float4", false),
    ("prim_type", "uint", false),
    ("prim_visibility", "uint", false),
    ("prim_index", "uint", false),
    ("prim_object", "uint", false),
    ("object_node", "uint", false),
    ("prim_time", "float2", false),
    ("objects", "KernelObject", false),
    ("object_motion_pass", "Transform", false),
    ("object_motion", "DecomposedTransform", false),
    ("object_flag", "uint", false),
    ("object_prim_offset", "uint", false),
    ("camera_motion", "DecomposedTransform", false),
    ("tri_shader", "uint", false),
    ("tri_vindex", "packed_uint3", false),
    ("tri_verts", "packed_float3", false),
    ("curves", "KernelCurve", false),
    ("curve_keys", "float4", false),
    ("curve_segments", "KernelCurveSegment", false),
    ("points", "float4", false),
    ("points_shader", "uint", false),
    ("attributes_map", "AttributeMap", false),
    ("attributes_float", "float", false),
    ("attributes_float2", "float2", false),
    ("attributes_float3", "packed_float3", false),
    ("attributes_float4", "float4", false),
    ("attributes_uchar4", "uchar4", false),
    ("attributes_normal", "packed_normal", false),
    ("attributes_quaternion", "Quaternion", false),
    ("attributes_spherical_harmonics_rest", "PackedSphericalHarmonicsRest", false),
    ("light_distribution", "KernelLightDistribution", false),
    ("lights", "KernelLight", false),
    ("light_background_marginal_cdf", "float2", false),
    ("light_background_conditional_cdf", "float2", false),
    ("light_tree_nodes", "KernelLightTreeNode", false),
    ("light_tree_emitters", "KernelLightTreeEmitter", false),
    ("light_to_tree", "uint", false),
    ("object_lookup_offset", "uint", false),
    ("triangle_to_tree", "uint", false),
    ("particles", "KernelParticle", false),
    ("svm_nodes", "uint", false),
    ("shaders", "KernelShader", false),
    ("lookup_table", "float", false),
    ("sample_pattern_lut", "float", false),
    ("ies", "float", false),
    ("volume_tree_nodes", "KernelOctreeNode", false),
    ("volume_tree_roots", "KernelOctreeRoot", false),
    ("volume_tree_root_ids", "int", false),
    ("volume_step_size", "float", false),
    ("image_textures", "KernelImageTexture", false),
    ("image_texture_tile_descriptors", "KernelTileDescriptor", true),
    ("image_texture_tile_access_state", "uint8_t", true),
    ("image_texture_udims", "KernelImageUDIM", false),
    ("image_info", "KernelImageInfo", false),
];
pub fn elem_size(type_name: &str) -> usize {
    match type_name {
        "float" | "uint" | "int" | "uint8_t" => 4,
        "float2" => 8, "float4" | "packed_float3" | "Quaternion" => 16,
        "packed_uint3" => 12, "uchar4" | "packed_normal" => 4,
        _ => 64, // opaque kernel structs: stand-in stride, replaced at wiring time
    }
}
impl KernelParams {
    pub fn new() -> Self {
        let mut p = Self::default();
        for &(name, ty, writable) in DATA_ARRAYS {
            p.arrays.insert(name, ArraySlot { len: 0, writable, elem_size: elem_size(ty) });
        }
        p
    }
    /// kernel_global_memory_copy equivalent: bind a named array.
    pub fn bind(&mut self, name: &str, len: usize) -> bool {
        match self.arrays.get_mut(name) { Some(s) => { s.len = len; true } None => false }
    }
    pub fn fetch_ok(&self, name: &str, index: i32) -> bool {
        self.arrays.get(name).map_or(false, |s| index >= 0 && (index as usize) < s.len)
    }
    pub fn is_writable(&self, name: &str) -> bool {
        self.arrays.get(name).map_or(false, |s| s.writable)
    }
    pub fn total_bytes(&self) -> usize {
        self.arrays.values().map(|s| s.len * s.elem_size).sum::<usize>() + self.data_words.len() * 4
    }
    pub fn unbound(&self) -> Vec<&'static str> {
        self.arrays.iter().filter(|(_, s)| s.len == 0).map(|(n, _)| *n).collect()
    }
}
/// The placeholder globals pointer passed through device code.
#[derive(Clone, Copy, Debug, Default)]
pub struct KernelGlobalsGpu { pub unused: [i32; 1] }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bind_and_fetch() {
        let mut p = KernelParams::new();
        assert!(p.bind("objects", 4));
        assert!(p.fetch_ok("objects", 3));
        assert!(!p.fetch_ok("objects", 4));
        assert!(!p.bind("no_such_array", 1));
        assert!(p.is_writable("image_texture_tile_descriptors"));
        assert!(!p.is_writable("objects"));
    }
}

pub const HIPRT_THREAD_STACK_SIZE: usize = 64;
pub const HIPRT_SHARED_STACK_SIZE: usize = 24;
pub const HIPRT_THREAD_GROUP_SIZE: usize = 256;
pub fn shared_stack_ints() -> usize { HIPRT_SHARED_STACK_SIZE * HIPRT_THREAD_GROUP_SIZE }
#[derive(Clone, Debug, Default)]
pub struct KernelGlobalsHiprt { pub global_stack: Vec<i32>, pub shared_stack: Vec<i32> }
impl KernelGlobalsHiprt {
    /// HIPRT_INIT_KERNEL_GLOBAL: allocate shared stack, bind global stack.
    pub fn init(global_stack: Vec<i32>) -> Self {
        Self { global_stack, shared_stack: vec![0; shared_stack_ints()] }
    }
}
/// Custom intersection function table indices (1-based; triangles use
/// the HIPRT builtin and need no entry for closest).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum IntersectionFunction {
    Curve = 1, MotionTriangle, Point,
    TriangleShadowNone, CurveShadow, MotionTriangleShadow, PointShadow,
    TriangleLocalNone, CurveLocalNone, MotionTriangleLocal, PointLocalNone,
    TriangleVolumeNone, CurveVolumeNone, MotionTriangleVolume, PointVolumeNone,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum FilterFunction {
    TriangleClosest = 0, CurveOpaqueNone, MotionTriangleOpaqueNone, PointOpaqueNone,
    TriangleShadow, CurveShadow, MotionTriangleShadow, PointShadow,
    TriangleLocal, CurveLocalNone, MotionTriangleLocal, PointLocalNone,
    TriangleVolume, CurveVolumeNone, MotionTriangleVolume, PointVolumeNone,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveKind { Triangle, Curve, MotionTriangle, Point }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryKind { Closest, Shadow, Local, Volume }
pub fn intersection_function(prim: PrimitiveKind, query: QueryKind) -> IntersectionFunction {
    use IntersectionFunction as I; use PrimitiveKind as P; use QueryKind as Q;
    match (query, prim) {
        (Q::Closest, P::Curve) => I::Curve,
        (Q::Closest, P::MotionTriangle) => I::MotionTriangle,
        (Q::Closest, P::Point) => I::Point,
        (Q::Closest, P::Triangle) => I::TriangleShadowNone, // builtin, unused slot
        (Q::Shadow, P::Triangle) => I::TriangleShadowNone,
        (Q::Shadow, P::Curve) => I::CurveShadow,
        (Q::Shadow, P::MotionTriangle) => I::MotionTriangleShadow,
        (Q::Shadow, P::Point) => I::PointShadow,
        (Q::Local, P::Triangle) => I::TriangleLocalNone,
        (Q::Local, P::Curve) => I::CurveLocalNone,
        (Q::Local, P::MotionTriangle) => I::MotionTriangleLocal,
        (Q::Local, P::Point) => I::PointLocalNone,
        (Q::Volume, P::Triangle) => I::TriangleVolumeNone,
        (Q::Volume, P::Curve) => I::CurveVolumeNone,
        (Q::Volume, P::MotionTriangle) => I::MotionTriangleVolume,
        (Q::Volume, P::Point) => I::PointVolumeNone,
    }
}
/// Only motion triangles have custom local/volume intersection; SSS and
/// volume do not apply to curves or points.
pub fn has_custom_intersection(prim: PrimitiveKind, query: QueryKind) -> bool {
    match query {
        QueryKind::Closest | QueryKind::Shadow => prim != PrimitiveKind::Triangle,
        QueryKind::Local | QueryKind::Volume => prim == PrimitiveKind::MotionTriangle,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hiprt_tables() {
        assert_eq!(shared_stack_ints(), 6144);
        assert_eq!(IntersectionFunction::Curve as u32, 1);
        assert_eq!(FilterFunction::TriangleClosest as u32, 0);
        assert!(has_custom_intersection(PrimitiveKind::MotionTriangle, QueryKind::Local));
        assert!(!has_custom_intersection(PrimitiveKind::Curve, QueryKind::Local));
    }
}
