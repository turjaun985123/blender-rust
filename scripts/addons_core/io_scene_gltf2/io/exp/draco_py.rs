//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Draco compression of scene primitives on export.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/exp/draco.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 176;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ctypes Draco bridge (bf_intern_draco_bridge) loading/calls omitted (bridge signatures, traversal, cache, skip rules and settings modelled over plain data)";

use std::collections::HashMap;

pub const LIBRARY_NAME: &str = "bf_intern_draco_bridge";
pub const LIBRARY_DISPLAY: &str = "Draco";
pub const EXTENSION: &str = "KHR_draco_mesh_compression";
pub const SETTING_LEVEL: &str = "gltf_draco_mesh_compression_level";
pub const SETTING_POSITION_QUANTIZATION: &str = "gltf_draco_position_quantization";
pub const SETTING_NORMAL_QUANTIZATION: &str = "gltf_draco_normal_quantization";
pub const SETTING_TEXCOORD_QUANTIZATION: &str = "gltf_draco_texcoord_quantization";
pub const SETTING_COLOR_QUANTIZATION: &str = "gltf_draco_color_quantization";
pub const SETTING_GENERIC_QUANTIZATION: &str = "gltf_draco_generic_quantization";

pub const BRIDGE_SIGNATURES: &[(&str, &str, &[&str])] = &[
    ("encoderCreate", "void*", &["uint32"]),
    ("encoderRelease", "void", &["void*"]),
    ("encoderSetCompressionLevel", "void", &["void*", "uint32"]),
    ("encoderSetQuantizationBits", "void",
     &["void*", "uint32", "uint32", "uint32", "uint32", "uint32"]),
    ("encoderSetIndices", "void", &["void*", "size_t", "uint32", "void*"]),
    ("encoderSetAttribute", "uint32",
     &["void*", "char*", "size_t", "char*", "void*", "bool"]),
    ("encoderEncode", "bool", &["void*", "uint8"]),
    ("encoderGetEncodedVertexCount", "uint32", &["void*"]),
    ("encoderGetEncodedIndexCount", "uint32", &["void*"]),
    ("encoderGetByteLength", "uint64", &["void*"]),
    ("encoderCopy", "void", &["void*", "void*"]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DracoSettings {
    pub compression_level: u32,
    pub position_quantization: u32,
    pub normal_quantization: u32,
    pub texcoord_quantization: u32,
    pub color_quantization: u32,
    pub generic_quantization: u32,
}
impl DracoSettings {
    pub fn quantization_bits(&self) -> [u32; 5] {
        [self.position_quantization, self.normal_quantization,
         self.texcoord_quantization, self.color_quantization,
         self.generic_quantization]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodeDecision {
    Encode { preserve_triangle_order: bool },
    /// Already encoded (shared primitive): reuse cached extension.
    UseCache,
    Skip(&'static str),
}

/// Skip rules: non-triangle modes, missing POSITION, POSITION without
/// a buffer view (shared-instance primitive). Triangle order is
/// preserved when morph targets exist.
pub fn encode_decision(mode: Option<i64>, has_position: bool,
                       position_has_buffer_view: bool,
                       has_targets: bool, in_cache: bool) -> EncodeDecision {
    if in_cache { return EncodeDecision::UseCache; }
    if !matches!(mode, None | Some(4)) {
        return EncodeDecision::Skip("only TRIANGLES primitives are encoded");
    }
    if !has_position {
        return EncodeDecision::Skip(
            "Draco encoder: Primitive without positions encountered. Skipping.");
    }
    if !position_has_buffer_view {
        return EncodeDecision::Skip("primitive without position buffer");
    }
    EncodeDecision::Encode { preserve_triangle_order: has_targets }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EncodedPrimitive {
    pub draco_ids: HashMap<String, u32>,
    pub encoded_byte_length: usize,
    pub encoded_vertex_count: u32,
    pub encoded_index_count: u32,
}

/// After encoding: mode forced to TRIANGLES (4), accessor counts
/// updated to encoded counts, extension attached and cached.
pub fn apply_encoded(mode: &mut Option<i64>, index_count: &mut u32,
                     attribute_counts: &mut HashMap<String, u32>,
                     encoded: &EncodedPrimitive) {
    *mode = Some(4);
    *index_count = encoded.encoded_index_count;
    for count in attribute_counts.values_mut() {
        *count = encoded.encoded_vertex_count;
    }
}

/// Cleanup pass (after all scenes encoded, since buffers may be
/// shared): clear buffer views of encoded primitives.
pub fn cleanup_primitive(has_draco_extension: bool,
                         indices_buffer_view: &mut Option<usize>,
                         attribute_buffer_views: &mut HashMap<String, Option<usize>>) {
    if !has_draco_extension { return; }
    *indices_buffer_view = None;
    for view in attribute_buffer_views.values_mut() { *view = None; }
}

/// Depth-first node traversal order for encode/cleanup passes.
pub fn traverse_order(children: &[Vec<usize>], roots: &[usize]) -> Vec<usize> {
    fn visit(children: &[Vec<usize>], id: usize, out: &mut Vec<usize>) {
        out.push(id);
        for &child in children.get(id).map(|v| &v[..]).unwrap_or(&[]) {
            visit(children, child, out);
        }
    }
    let mut out = Vec::new();
    for &root in roots { visit(children, root, &mut out); }
    out
}

pub const ERR_NO_LIBRARY: &str = "Draco encoder library not found";
pub const ERR_ENCODE_FAILED: &str = "Could not encode primitive. Skipping primitive.";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skip_rules() {
        assert!(matches!(encode_decision(Some(1), true, true, false, false),
                         EncodeDecision::Skip(_)));
        assert!(matches!(encode_decision(None, false, false, false, false),
                         EncodeDecision::Skip(_)));
        assert_eq!(encode_decision(Some(4), true, true, true, false),
                   EncodeDecision::Encode { preserve_triangle_order: true });
        assert_eq!(encode_decision(Some(4), true, true, false, true),
                   EncodeDecision::UseCache);
    }
    #[test]
    fn traversal_is_depth_first() {
        let children = vec![vec![1, 2], vec![3], vec![], vec![]];
        assert_eq!(traverse_order(&children, &[0]), vec![0, 1, 3, 2]);
    }
}
