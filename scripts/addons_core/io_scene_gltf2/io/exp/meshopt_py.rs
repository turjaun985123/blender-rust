//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Meshopt compression on export.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/exp/meshopt.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 240;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ctypes meshoptimizer bridge (bf_intern_meshopt_bridge) loading/calls omitted (signatures, version selection, filter policy and encode plans modelled over plain data)";

pub const LIBRARY_NAME: &str = "bf_intern_meshopt_bridge";
pub const LIBRARY_DISPLAY: &str = "MeshOptimizer";
pub const SETTINGS_KEY: &str = "meshopt_encoder";
pub const SETTING_EXTENSION: &str = "gltf_meshopt_extension";

// encodeExpMode enum values (from encoder.h).
pub const ENCODE_EXP_SEPARATE: i32 = 0;
pub const ENCODE_EXP_SHARED_VECTOR: i32 = 1;
pub const ENCODE_EXP_SHARED_COMPONENT: i32 = 2;
pub const ENCODE_EXP_CLAMPED: i32 = 3;
// Precision bits for filters.
pub const OCT_FILTER_BITS: i32 = 8;
pub const EXP_FILTER_BITS: i32 = 12;
pub const QUAT_FILTER_BITS: i32 = 8;

pub const BRIDGE_SIGNATURES: &[(&str, &str, &[&str])] = &[
    ("encodeIndexVersion", "void", &["int"]),
    ("encodeVertexVersion", "void", &["int"]),
    ("encodeIndexBufferBound", "size_t", &["size_t", "size_t"]),
    ("encodeIndexBuffer", "size_t", &["void*", "size_t", "void*", "size_t"]),
    ("encodeVertexBufferBound", "size_t", &["size_t", "size_t"]),
    ("encodeVertexBuffer", "size_t",
     &["void*", "size_t", "void*", "size_t", "size_t"]),
    ("encodeIndexSequenceBound", "size_t", &["size_t", "size_t"]),
    ("encodeIndexSequence", "size_t", &["void*", "size_t", "void*", "size_t"]),
    ("encodeFilterOct", "void", &["void*", "size_t", "size_t", "int", "void*"]),
    ("encodeFilterQuat", "void", &["void*", "size_t", "size_t", "int", "void*"]),
    ("encodeFilterExp", "void",
     &["void*", "size_t", "size_t", "int", "void*", "int"]),
];

/// Vertex-buffer format version per extension; index version is 1.
pub fn encode_versions(extension: &str) -> Result<(i32, i32), String> {
    match extension {
        "EXT_meshopt_compression" => Ok((1, 0)),
        "KHR_meshopt_compression" => Ok((1, 1)),
        other => Err(format!("Unsupported meshopt extension: {other}")),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshoptFilter { Exponential, Quaternion }
impl MeshoptFilter {
    pub fn identifier(self) -> &'static str {
        match self { Self::Exponential => "EXPONENTIAL",
                     Self::Quaternion => "QUATERNION" }
    }
    pub fn bits(self) -> i32 {
        match self { Self::Exponential => EXP_FILTER_BITS,
                     Self::Quaternion => QUAT_FILTER_BITS }
    }
}
pub const EXPONENTIAL_ATTRIBUTES: &[&str] = &[
    "POSITION", "SK_POSITION", "NORMAL", "SK_NORMAL", "TANGENT",
    "SK_TANGENT", "SCALE", "TIME", "GPU_TRANSLATION", "GPU_SCALE",
    "SK_ANIM",
];
pub const QUATERNION_ATTRIBUTES: &[&str] = &[
    "ROTATION", "SK_ROTATION", "GPU_ROTATION",
];
pub fn attribute_filter(name: &str) -> Option<MeshoptFilter> {
    if EXPONENTIAL_ATTRIBUTES.contains(&name) {
        Some(MeshoptFilter::Exponential)
    } else if QUATERNION_ATTRIBUTES.contains(&name) {
        Some(MeshoptFilter::Quaternion)
    } else { None }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexEncodeKind { IndexBuffer, IndexSequence }
/// Triangle lists use the index buffer codec; everything else the
/// sequence codec.
pub fn encode_indices_kind(mode: Option<i64>) -> IndexEncodeKind {
    match mode {
        None | Some(4) => IndexEncodeKind::IndexBuffer,
        _ => IndexEncodeKind::IndexSequence,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexEncodePlan { pub index_count: usize, pub vertex_count: usize }
pub fn index_encode_plan(indices: &[u32]) -> IndexEncodePlan {
    IndexEncodePlan {
        index_count: indices.len(),
        vertex_count: indices.iter().max().map(|m| *m as usize + 1).unwrap_or(0),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttributeEncodePlan {
    pub filter: Option<MeshoptFilter>,
    pub vertex_count: usize,
    /// Stride passed to the bound/encode calls: byteStride when a
    /// filter is applied, else the raw vertex size.
    pub encode_stride: usize,
    pub filtered_len: usize,
}
pub fn attribute_encode_plan(name: &str, vertex_count: usize,
                             vertex_size: usize, byte_stride: usize)
    -> AttributeEncodePlan {
    let filter = attribute_filter(name);
    AttributeEncodePlan {
        filter, vertex_count,
        encode_stride: if filter.is_some() { byte_stride } else { vertex_size },
        filtered_len: if filter.is_some() { vertex_count * byte_stride } else { 0 },
    }
}

pub fn err_no_library(path: &str) -> String {
    format!("Meshopt encoder library not found at {path}")
}
pub fn err_load_failed(e: &str) -> String {
    format!("Failed to load Meshopt encoder library: {e}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_and_filters() {
        assert_eq!(encode_versions("EXT_meshopt_compression"), Ok((1, 0)));
        assert_eq!(encode_versions("KHR_meshopt_compression"), Ok((1, 1)));
        assert!(encode_versions("X").is_err());
        assert_eq!(attribute_filter("POSITION"), Some(MeshoptFilter::Exponential));
        assert_eq!(attribute_filter("ROTATION"), Some(MeshoptFilter::Quaternion));
        assert_eq!(attribute_filter("TEXCOORD_0"), None);
    }
    #[test]
    fn index_plans() {
        assert_eq!(encode_indices_kind(Some(4)), IndexEncodeKind::IndexBuffer);
        assert_eq!(encode_indices_kind(Some(1)), IndexEncodeKind::IndexSequence);
        assert_eq!(index_encode_plan(&[0, 5, 2]).vertex_count, 6);
    }
}
