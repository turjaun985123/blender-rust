//! Rust port of upstream Blender file `intern/cycles/kernel/data_arrays.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/data_arrays.h";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

/// One entry of the X-macro list: a named flat array in kernel globals.
/// `writable` marks KERNEL_DATA_ARRAY_WRITABLE entries (tile descriptors).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataArray { pub name: &'static str, pub type_name: &'static str, pub writable: bool }
pub const DATA_ARRAYS: &[DataArray] = &[
    DataArray { name: "name", type_name: "type", writable: false },
    DataArray { name: "name", type_name: "type", writable: true },
    DataArray { name: "name", type_name: "type", writable: false },
    DataArray { name: "bvh_nodes", type_name: "float4", writable: false },
    DataArray { name: "bvh_leaf_nodes", type_name: "float4", writable: false },
    DataArray { name: "prim_type", type_name: "uint", writable: false },
    DataArray { name: "prim_visibility", type_name: "uint", writable: false },
    DataArray { name: "prim_index", type_name: "uint", writable: false },
    DataArray { name: "prim_object", type_name: "uint", writable: false },
    DataArray { name: "object_node", type_name: "uint", writable: false },
    DataArray { name: "prim_time", type_name: "float2", writable: false },
    DataArray { name: "objects", type_name: "KernelObject", writable: false },
    DataArray { name: "object_motion_pass", type_name: "Transform", writable: false },
    DataArray { name: "object_motion", type_name: "DecomposedTransform", writable: false },
    DataArray { name: "object_flag", type_name: "uint", writable: false },
    DataArray { name: "object_prim_offset", type_name: "uint", writable: false },
    DataArray { name: "camera_motion", type_name: "DecomposedTransform", writable: false },
    DataArray { name: "tri_shader", type_name: "uint", writable: false },
    DataArray { name: "tri_vindex", type_name: "packed_uint3", writable: false },
    DataArray { name: "tri_verts", type_name: "packed_float3", writable: false },
    DataArray { name: "curves", type_name: "KernelCurve", writable: false },
    DataArray { name: "curve_keys", type_name: "float4", writable: false },
    DataArray { name: "curve_segments", type_name: "KernelCurveSegment", writable: false },
    DataArray { name: "points", type_name: "float4", writable: false },
    DataArray { name: "points_shader", type_name: "uint", writable: false },
    DataArray { name: "attributes_map", type_name: "AttributeMap", writable: false },
    DataArray { name: "attributes_float", type_name: "float", writable: false },
    DataArray { name: "attributes_float2", type_name: "float2", writable: false },
    DataArray { name: "attributes_float3", type_name: "packed_float3", writable: false },
    DataArray { name: "attributes_float4", type_name: "float4", writable: false },
    DataArray { name: "attributes_uchar4", type_name: "uchar4", writable: false },
    DataArray { name: "attributes_normal", type_name: "packed_normal", writable: false },
    DataArray { name: "attributes_quaternion", type_name: "Quaternion", writable: false },
    DataArray { name: "attributes_spherical_harmonics_rest", type_name: "PackedSphericalHarmonicsRest", writable: false },
    DataArray { name: "light_distribution", type_name: "KernelLightDistribution", writable: false },
    DataArray { name: "lights", type_name: "KernelLight", writable: false },
    DataArray { name: "light_background_marginal_cdf", type_name: "float2", writable: false },
    DataArray { name: "light_background_conditional_cdf", type_name: "float2", writable: false },
    DataArray { name: "light_tree_nodes", type_name: "KernelLightTreeNode", writable: false },
    DataArray { name: "light_tree_emitters", type_name: "KernelLightTreeEmitter", writable: false },
    DataArray { name: "light_to_tree", type_name: "uint", writable: false },
    DataArray { name: "object_lookup_offset", type_name: "uint", writable: false },
    DataArray { name: "triangle_to_tree", type_name: "uint", writable: false },
    DataArray { name: "particles", type_name: "KernelParticle", writable: false },
    DataArray { name: "svm_nodes", type_name: "uint", writable: false },
    DataArray { name: "shaders", type_name: "KernelShader", writable: false },
    DataArray { name: "lookup_table", type_name: "float", writable: false },
    DataArray { name: "sample_pattern_lut", type_name: "float", writable: false },
    DataArray { name: "ies", type_name: "float", writable: false },
    DataArray { name: "volume_tree_nodes", type_name: "KernelOctreeNode", writable: false },
    DataArray { name: "volume_tree_roots", type_name: "KernelOctreeRoot", writable: false },
    DataArray { name: "volume_tree_root_ids", type_name: "int", writable: false },
    DataArray { name: "volume_step_size", type_name: "float", writable: false },
    DataArray { name: "image_textures", type_name: "KernelImageTexture", writable: false },
    DataArray { name: "image_texture_tile_descriptors", type_name: "KernelTileDescriptor", writable: true },
    DataArray { name: "image_texture_tile_access_state", type_name: "uint8_t", writable: true },
    DataArray { name: "image_texture_udims", type_name: "KernelImageUDIM", writable: false },
    DataArray { name: "image_info", type_name: "KernelImageInfo", writable: false },
];
pub fn find(name: &str) -> Option<&'static DataArray> { DATA_ARRAYS.iter().find(|a| a.name == name) }
pub fn writable_arrays() -> impl Iterator<Item = &'static DataArray> {
    DATA_ARRAYS.iter().filter(|a| a.writable)
}
pub fn arrays_of_type(type_name: &str) -> Vec<&'static DataArray> {
    DATA_ARRAYS.iter().filter(|a| a.type_name == type_name).collect()
}
/// Category by the section comments of the original list.
pub fn category(name: &str) -> &'static str {
    match name {
        n if n.starts_with("bvh_") || n.starts_with("prim_") || n == "object_node" => "bvh",
        n if n.starts_with("object") => "objects",
        n if n.starts_with("camera") => "cameras",
        n if n.starts_with("tri_") => "triangles",
        n if n.starts_with("curve") => "curves",
        n if n.starts_with("points") => "pointclouds",
        n if n.starts_with("attributes") => "attributes",
        n if n.contains("light") || n.contains("tree") || n == "object_lookup_offset"
            || n == "triangle_to_tree" => "lights",
        "particles" => "particles",
        "svm_nodes" | "shaders" => "shaders",
        "lookup_table" | "sample_pattern_lut" | "ies" => "tables",
        n if n.starts_with("volume") => "volume",
        n if n.starts_with("image") => "images",
        _ => "other",
    }
}
pub fn categories() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for a in DATA_ARRAYS { let c = category(a.name); if !out.contains(&c) { out.push(c); } }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registry_complete_and_unique() {
        assert!(DATA_ARRAYS.len() >= 50);
        for a in DATA_ARRAYS {
            assert_eq!(DATA_ARRAYS.iter().filter(|b| b.name == a.name).count(), 1);
            assert_ne!(category(a.name), "other", "{}", a.name);
        }
        assert_eq!(writable_arrays().count(), 2);
        assert!(find("image_texture_tile_access_state").unwrap().writable);
        assert_eq!(find("tri_vindex").unwrap().type_name, "packed_uint3");
    }
}
