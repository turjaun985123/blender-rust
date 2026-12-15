//! Rust port of upstream Blender file `intern/cycles/kernel/device/cpu/globals.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cpu/globals.h";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written-partial: OSLThreadData/OpenPGL types are opaque stand-ins";

/// Kernel parameter block for CPU: the constant scene data plus one
/// named array slot per entry of kernel/data_arrays.h (shared by all threads, copied per thread).
#[derive(Clone, Debug, Default)]
pub struct KernelParams {
    pub arrays: std::collections::BTreeMap<&'static str, ArraySlot>,
    pub integrator_state_len: usize,
    pub data_words: Vec<u32>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArraySlot { pub len: usize, pub writable: bool, pub elem_size: usize }
pub const DATA_ARRAYS: &[(&str, &str, bool)] = &[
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

#[derive(Clone, Debug, Default)]
pub struct ProfilingState { pub samples: u64, pub active: bool }
#[derive(Clone, Debug, Default)]
pub struct Profiler { pub states: usize }
impl Profiler {
    pub fn add_state(&mut self, _s: &ProfilingState) { self.states += 1; }
    pub fn remove_state(&mut self, _s: &ProfilingState) { self.states = self.states.saturating_sub(1); }
}
/// Per-thread globals: a copy of the shared arrays (avoiding pointer
/// indirection) plus OSL thread data and path-guiding storage.
#[derive(Clone, Debug, Default)]
pub struct ThreadKernelGlobalsCpu {
    pub shared: KernelParams, pub thread_index: i32,
    pub osl_present: bool, pub path_guiding: bool,
    pub profiler: ProfilingState, pub profiling: bool,
    pub guiding_field_present: bool, pub path_segment_storage_size: i32,
}
impl ThreadKernelGlobalsCpu {
    pub fn new(shared: KernelParams, osl_present: bool, path_guiding: bool, thread_index: i32) -> Self {
        Self { shared, thread_index, osl_present, path_guiding,
               guiding_field_present: path_guiding, ..Default::default() }
    }
    pub fn start_profiling(&mut self, profiler: &mut Profiler) {
        profiler.add_state(&self.profiler); self.profiling = true; self.profiler.active = true;
    }
    pub fn stop_profiling(&mut self, profiler: &mut Profiler) {
        profiler.remove_state(&self.profiler); self.profiling = false; self.profiler.active = false;
    }
}
