//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_draco_mesh_compression primitive decoding.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/draco_compression_extension.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 141;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ctypes Draco bridge (bf_intern_draco_bridge) loading/calls omitted (bridge signature table, buffer allocation and accessor-rewrite plan modelled over plain data)";

pub const LIBRARY_NAME: &str = "bf_intern_draco_bridge";
pub const LIBRARY_DISPLAY: &str = "Draco";
pub const EXTENSION: &str = "KHR_draco_mesh_compression";

/// Bridge entry points: (name, return type, argument types) in the
/// order the original declares them.
pub const BRIDGE_SIGNATURES: &[(&str, &str, &[&str])] = &[
    ("decoderCreate", "void*", &[]),
    ("decoderRelease", "void", &["void*"]),
    ("decoderDecode", "bool", &["void*", "void*", "size_t"]),
    ("decoderReadAttribute", "bool", &["void*", "uint32", "size_t", "char*"]),
    ("decoderGetVertexCount", "uint32", &["void*"]),
    ("decoderGetIndexCount", "uint32", &["void*"]),
    ("decoderAttributeIsNormalized", "bool", &["void*", "uint32"]),
    ("decoderGetAttributeByteLength", "size_t", &["void*", "uint32"]),
    ("decoderCopyAttribute", "void", &["void*", "uint32", "void*"]),
    ("decoderReadIndices", "bool", &["void*", "size_t"]),
    ("decoderGetIndicesByteLength", "size_t", &["void*"]),
    ("decoderCopyIndices", "void", &["void*", "void*"]),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeOutcome {
    Decoded,
    /// Log error and skip the primitive (decoder released only on the
    /// success path in the original; early returns leak it).
    SkipPrimitive(String),
}

/// First fresh buffer index: past all declared buffers and any
/// previously generated ones.
pub fn base_buffer_index(num_declared_buffers: usize,
                         existing_buffer_indices: &[usize]) -> usize {
    let mut base = num_declared_buffers;
    for &idx in existing_buffer_indices {
        if base <= idx { base = idx + 1; }
    }
    base
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessorRewrite {
    pub attribute: String,
    pub buffer_index: usize,
    pub byte_length: usize,
    /// Updated count when decoded count disagrees with the accessor.
    pub corrected_count: Option<u32>,
}

/// Plan the rewrites: indices land in the base buffer, attribute i in
/// base+1+i, each behind a fresh buffer view appended in order.
/// `attributes` is (name, draco id, accessor count, decoded byte length)
/// in extension order; `vertex_count`/`index_count` are decoded counts.
pub fn rewrite_plan(num_declared_buffers: usize, existing: &[usize],
                    index_accessor_count: u32, decoded_index_count: u32,
                    indices_byte_length: usize,
                    attributes: &[(String, u32, u32, usize)],
                    decoded_vertex_count: u32,
                    primitive_attributes: &[String])
    -> Result<Vec<AccessorRewrite>, DecodeOutcome> {
    let base = base_buffer_index(num_declared_buffers, existing);
    let mut out = vec![AccessorRewrite {
        attribute: "indices".to_string(), buffer_index: base,
        byte_length: indices_byte_length,
        corrected_count: (decoded_index_count != index_accessor_count)
            .then_some(decoded_index_count),
    }];
    for (i, (name, _draco_id, count, byte_length)) in attributes.iter().enumerate() {
        if !primitive_attributes.contains(name) {
            return Err(DecodeOutcome::SkipPrimitive(format!(
                "Draco Decoder: Draco attribute {name} not in primitive attributes. Skipping primitive.")));
        }
        out.push(AccessorRewrite {
            attribute: name.clone(), buffer_index: base + 1 + i,
            byte_length: *byte_length,
            corrected_count: (decoded_vertex_count != *count)
                .then_some(decoded_vertex_count),
        });
    }
    Ok(out)
}

pub const ERR_NO_LIBRARY: &str = "Draco decoder library not found";
pub fn err_unable_to_decode(name: &str) -> String {
    format!("Draco Decoder: Unable to decode. Skipping primitive {name}.")
}
pub fn err_unable_to_decode_indices(name: &str) -> String {
    format!("Draco Decoder: Unable to decode indices. Skipping primitive {name}.")
}
pub fn err_could_not_decode_attribute(attr: &str, name: &str) -> String {
    format!("Draco Decoder: Could not decode attribute {attr}. Skipping primitive {name}.")
}
pub const WARN_INDEX_COUNT: &str =
    "Draco Decoder: Index count of accessor and decoded index count does not match. Updating accessor.";
pub fn warn_vertex_count(attr: &str) -> String {
    format!("Draco Decoder: Vertex count of accessor and decoded vertex count does not match for attribute {attr}. Updating accessor.")
}
pub fn primitive_display_name(name: Option<&str>) -> &str {
    name.unwrap_or("[unnamed]")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buffer_indices_skip_existing() {
        assert_eq!(base_buffer_index(2, &[0, 1, 5]), 6);
        assert_eq!(base_buffer_index(2, &[0, 1]), 2);
    }
    #[test]
    fn plan_assigns_buffers_in_order() {
        let attrs = vec![("POSITION".to_string(), 0, 3, 36),
                         ("NORMAL".to_string(), 1, 4, 48)];
        let prim = vec!["POSITION".to_string(), "NORMAL".to_string()];
        let plan = rewrite_plan(1, &[0], 3, 6, 12, &attrs, 3, &prim).unwrap();
        assert_eq!(plan[0].buffer_index, 1);
        assert_eq!(plan[0].corrected_count, Some(6));
        assert_eq!(plan[1].buffer_index, 2);
        assert_eq!(plan[2].corrected_count, Some(3));
    }
}
