//! Rust port of upstream Blender file `intern/cycles/kernel/device/cpu/kernel_avx2.cpp` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cpu/kernel_avx2.cpp";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

/// cpu_avx2 kernel translation unit: feature defines selected by the
/// build, then the arch implementation is instantiated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelFeatures {
    pub sse: bool, pub sse2: bool, pub sse3: bool, pub ssse3: bool,
    pub sse42: bool, pub avx: bool, pub avx2: bool, pub stub: bool,
}
pub const ARCH: &str = "cpu_avx2";
pub fn baseline_features(x86_64: bool) -> KernelFeatures {
    // x86-64 minimum is SSE4.2, avoiding a separate kernel.
    if x86_64 { KernelFeatures { sse: true, sse2: true, sse3: true, ssse3: true,
                                 sse42: true, ..Default::default() } }
    else { KernelFeatures::default() }
}
/// WITH_KERNEL_NATIVE: detect features from compiler flags.
pub fn native_features(mut f: KernelFeatures, compiler_sse42: bool,
                       compiler_avx: bool, compiler_avx2: bool) -> KernelFeatures {
    if compiler_sse42 { f.sse42 = true; }
    if compiler_avx { f.sse = true; f.avx = true; }
    if compiler_avx2 { f.sse = true; f.avx2 = true; }
    f
}
pub fn avx2_kernel_features(optimized_enabled: bool, gnu_32bit: bool) -> KernelFeatures {
    if !optimized_enabled { return KernelFeatures { stub: true, ..Default::default() }; }
    if gnu_32bit { return KernelFeatures::default(); } // bug #36316
    KernelFeatures { sse: true, sse2: true, sse3: true, ssse3: true, sse42: true,
                     avx: true, avx2: true, stub: false }
}
pub fn features() -> KernelFeatures { avx2_kernel_features(true, false) }
#[derive(Clone, Debug, Default)]
pub struct KernelGlobalsCpu {
    pub data: Vec<u8>, pub arrays: std::collections::BTreeMap<&'static str, usize>,
}
pub const DATA_ARRAY_NAMES: &[&str] = &["name", "name", "name", "bvh_nodes", "bvh_leaf_nodes", "prim_type", "prim_visibility", "prim_index", "prim_object", "object_node", "prim_time", "objects", "object_motion_pass", "object_motion", "object_flag", "object_prim_offset", "camera_motion", "tri_shader", "tri_vindex", "tri_verts", "curves", "curve_keys", "curve_segments", "points", "points_shader", "attributes_map", "attributes_float", "attributes_float2", "attributes_float3", "attributes_float4", "attributes_uchar4", "attributes_normal", "attributes_quaternion", "attributes_spherical_harmonics_rest", "light_distribution", "lights", "light_background_marginal_cdf", "light_background_conditional_cdf", "light_tree_nodes", "light_tree_emitters", "light_to_tree", "object_lookup_offset", "triangle_to_tree", "particles", "svm_nodes", "shaders", "lookup_table", "sample_pattern_lut", "ies", "volume_tree_nodes", "volume_tree_roots", "volume_tree_root_ids", "volume_step_size", "image_textures", "image_texture_tile_descriptors", "image_texture_tile_access_state", "image_texture_udims", "image_info"];
impl KernelGlobalsCpu {
    pub fn kernel_const_copy(&mut self, name: &str, host: &[u8]) -> bool {
        if name == "data" { self.data = host.to_vec(); true } else { false }
    }
    /// Binds pointer+width for a named data array; unknown names fail.
    pub fn kernel_global_memory_copy(&mut self, name: &'static str, size: usize) -> bool {
        if DATA_ARRAY_NAMES.contains(&name) { self.arrays.insert(name, size); true }
        else { false }
    }
    pub fn array_width(&self, name: &str) -> usize { self.arrays.get(name).copied().unwrap_or(0) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn feature_selection() {
        assert!(baseline_features(true).sse42);
        assert!(!baseline_features(false).sse42);
        assert!(native_features(KernelFeatures::default(), false, true, false).avx);
        assert!(avx2_kernel_features(false, false).stub);
        assert!(avx2_kernel_features(true, false).avx2);
        assert!(!avx2_kernel_features(true, true).avx2);
    }
    #[test] fn memory_copy() {
        let mut kg = KernelGlobalsCpu::default();
        assert!(kg.kernel_global_memory_copy("objects", 3));
        assert!(!kg.kernel_global_memory_copy("bogus", 3));
        assert_eq!(kg.array_width("objects"), 3);
    }
}
