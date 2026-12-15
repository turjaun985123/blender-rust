//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Meshopt decompression of buffer views on import.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/imp/gltf2_io_binary_meshopt.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 149;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: ctypes meshoptimizer bridge (bf_intern_meshopt_bridge) loading/calls omitted (signatures, mode/filter dispatch, validation and cache modelled over plain data)";

use std::collections::HashMap;

pub const LIBRARY_NAME: &str = "bf_intern_meshopt_bridge";
pub const LIBRARY_DISPLAY: &str = "MeshOptimizer";

pub const DECODE_SIGNATURES: &[(&str, &str, &[&str])] = &[
    ("decodeVertexBuffer", "int",
     &["void*", "size_t", "size_t", "uint8*", "size_t"]),
    ("decodeIndexBuffer", "int",
     &["void*", "size_t", "size_t", "uint8*", "size_t"]),
    ("decodeIndexSequence", "int",
     &["void*", "size_t", "size_t", "uint8*", "size_t"]),
];
pub const FILTER_SIGNATURES: &[(&str, &str, &[&str])] = &[
    ("decodeFilterOct", "int", &["void*", "size_t", "size_t"]),
    ("decodeFilterQuat", "int", &["void*", "size_t", "size_t"]),
    ("decodeFilterExp", "int", &["void*", "size_t", "size_t"]),
    ("decodeFilterColor", "int", &["void*", "size_t", "size_t"]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshoptMode { Attributes, Triangles, Indices }
impl MeshoptMode {
    pub fn from_identifier(s: &str) -> Result<Self, String> {
        match s {
            "ATTRIBUTES" => Ok(Self::Attributes),
            "TRIANGLES" => Ok(Self::Triangles),
            "INDICES" => Ok(Self::Indices),
            other => Err(format!("Invalid meshopt mode {other}")),
        }
    }
    pub fn decode_function(self) -> &'static str {
        match self {
            Self::Attributes => "decodeVertexBuffer",
            Self::Triangles => "decodeIndexBuffer",
            Self::Indices => "decodeIndexSequence",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshoptFilter { Octahedral, Quaternion, Exponential, Color }
impl MeshoptFilter {
    pub fn from_identifier(s: &str) -> Result<Self, String> {
        match s {
            "OCTAHEDRAL" => Ok(Self::Octahedral),
            "QUATERNION" => Ok(Self::Quaternion),
            "EXPONENTIAL" => Ok(Self::Exponential),
            "COLOR" => Ok(Self::Color),
            other => Err(format!("Invalid meshopt filter {other}")),
        }
    }
    pub fn decode_function(self) -> &'static str {
        match self {
            Self::Octahedral => "decodeFilterOct",
            Self::Quaternion => "decodeFilterQuat",
            Self::Exponential => "decodeFilterExp",
            Self::Color => "decodeFilterColor",
        }
    }
}

/// Extension selection: EXT wins when both are present.
pub fn extension_name(has_ext: bool, has_khr: bool) -> Option<&'static str> {
    if has_ext { Some("EXT_meshopt_compression") }
    else if has_khr { Some("KHR_meshopt_compression") }
    else { None }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshoptExt {
    pub buffer: usize,
    pub byte_length: usize,
    pub byte_offset: usize,
    pub byte_stride: i64,
    pub count: i64,
    pub mode: String,
    pub filter: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodePlan {
    pub mode: MeshoptMode,
    pub filter: Option<MeshoptFilter>,
    pub output_len: usize,
    pub source_range: (usize, usize),
}

/// Validate and plan a decode. Negative stride/count are rejected
/// (ctypes would silently wrap them as size_t). Filters apply only
/// to ATTRIBUTES mode and only when not NONE/absent.
pub fn decode_plan(ext: &MeshoptExt) -> Result<DecodePlan, String> {
    if ext.byte_stride < 0 || ext.count < 0 {
        return Err(format!("Invalid meshopt byte stride {} or count {}",
                           ext.byte_stride, ext.count));
    }
    let mode = MeshoptMode::from_identifier(&ext.mode)?;
    let filter = if mode == MeshoptMode::Attributes {
        match ext.filter.as_deref() {
            None | Some("NONE") => None,
            Some(f) => Some(MeshoptFilter::from_identifier(f)?),
        }
    } else { None };
    Ok(DecodePlan {
        mode, filter,
        output_len: ext.count as usize * ext.byte_stride as usize,
        source_range: (ext.byte_offset, ext.byte_offset + ext.byte_length),
    })
}

pub fn check_decode_error(error_code: i32) -> Result<(), String> {
    if error_code == 0 { Ok(()) }
    else { Err(format!("Meshopt decoding failed with error code {error_code}")) }
}
pub fn check_filter_error(filter: &str, error_code: i32) -> Result<(), String> {
    if error_code == 0 { Ok(()) }
    else { Err(format!("Meshopt filter {filter} failed with error code {error_code}")) }
}

/// Decoded buffer views are cached read-only, shared between accessors.
#[derive(Debug, Default)]
pub struct MeshoptCache {
    entries: HashMap<usize, Vec<u8>>,
}
impl MeshoptCache {
    pub fn get(&self, buffer_view_idx: usize) -> Option<&[u8]> {
        self.entries.get(&buffer_view_idx).map(|v| &v[..])
    }
    pub fn insert(&mut self, buffer_view_idx: usize, data: Vec<u8>) {
        self.entries.insert(buffer_view_idx, data);
    }
}

pub fn err_no_library(path: &str) -> String {
    format!("Meshopt decoder library not found at {path}")
}
pub fn err_load_failed(e: &str) -> String {
    format!("Failed to load Meshopt decoder library: {e}")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ext(mode: &str, filter: Option<&str>) -> MeshoptExt {
        MeshoptExt { buffer: 0, byte_length: 10, byte_offset: 4,
                     byte_stride: 12, count: 3, mode: mode.into(),
                     filter: filter.map(|f| f.to_string()) }
    }
    #[test]
    fn plan_and_validation() {
        let plan = decode_plan(&ext("ATTRIBUTES", Some("EXPONENTIAL"))).unwrap();
        assert_eq!(plan.output_len, 36);
        assert_eq!(plan.source_range, (4, 14));
        assert_eq!(plan.filter, Some(MeshoptFilter::Exponential));
        let mut bad = ext("ATTRIBUTES", None);
        bad.byte_stride = -1;
        assert!(decode_plan(&bad).is_err());
        assert!(decode_plan(&ext("NOPE", None)).is_err());
        // Filter ignored outside ATTRIBUTES.
        assert_eq!(decode_plan(&ext("TRIANGLES", Some("COLOR"))).unwrap().filter,
                   None);
    }
}
