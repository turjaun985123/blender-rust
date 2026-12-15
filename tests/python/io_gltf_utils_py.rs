//! Rust port of upstream Blender test file `tests/python/io_gltf_utils.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/io_gltf_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 305;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: numpy array extraction omitted; GLB parsing, accessor types and float rounding modelled";

//! glTF test utilities: GLB chunk parsing, accessor component/data types,
//! compression-extension detection and float rounding for comparisons.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u16)]
pub enum ComponentType { Byte = 5120, UnsignedByte = 5121, Short = 5122,
    UnsignedShort = 5123, UnsignedInt = 5125, Float = 5126 }
impl ComponentType {
    pub fn from_code(code: u16) -> Option<Self> {
        Some(match code { 5120 => Self::Byte, 5121 => Self::UnsignedByte, 5122 => Self::Short,
            5123 => Self::UnsignedShort, 5125 => Self::UnsignedInt, 5126 => Self::Float, _ => return None })
    }
    pub fn byte_size(self) -> usize {
        match self { Self::Byte | Self::UnsignedByte => 1, Self::Short | Self::UnsignedShort => 2,
            Self::UnsignedInt | Self::Float => 4 }
    }
    /// numpy dtype name the original maps to.
    pub fn to_numpy_dtype(self) -> &'static str {
        match self { Self::Byte => "int8", Self::UnsignedByte => "uint8", Self::Short => "int16",
            Self::UnsignedShort => "uint16", Self::UnsignedInt => "uint32", Self::Float => "float32" }
    }
}
pub struct DataType;
impl DataType {
    pub fn num_elements(data_type: &str) -> Option<usize> {
        Some(match data_type { "SCALAR" => 1, "VEC2" => 2, "VEC3" => 3, "VEC4" => 4,
            "MAT2" => 4, "MAT3" => 9, "MAT4" => 16, _ => return None })
    }
}
pub fn is_meshopt_compare(json: &str) -> bool { json.contains("EXT_meshopt_compression") }
pub fn is_draco_compare(json: &str) -> bool { json.contains("KHR_draco_mesh_compression") }
pub fn gltf_generate_descr(output_datafile: &str) -> String {
    format!("glTF comparison data: {output_datafile}")
}
pub fn convert_float(x: f64) -> f64 { (x * 1e6).round() / 1e6 }
pub fn round_floats(values: &[f64]) -> Vec<f64> { values.iter().map(|v| convert_float(*v)).collect() }
pub fn uri_to_path(uri: &str) -> String {
    uri.strip_prefix("file://").unwrap_or(uri).replace("%20", " ")
}
#[derive(Clone, Debug, Default)]
pub struct GltfDataExtractor { pub filepath: String, pub json: String, pub binary: Vec<u8> }
impl GltfDataExtractor {
    pub fn new(filepath: &str) -> Self { Self{filepath:filepath.into(), ..Default::default()} }
    pub fn load(&mut self, content: &[u8]) -> Result<(), String> {
        if content.starts_with(b"glTF") { self.load_glb(content) }
        else { self.json = String::from_utf8_lossy(content).into_owned(); Ok(()) }
    }
    pub fn load_glb(&mut self, content: &[u8]) -> Result<(), String> {
        if content.len() < 12 || &content[0..4] != b"glTF" { return Err("bad GLB magic".into()); }
        let mut offset = 12;
        while offset + 8 <= content.len() {
            let (chunk, kind, next) = Self::load_chunk(content, offset)?;
            if kind == b"JSON" { self.json = String::from_utf8_lossy(chunk).into_owned(); }
            else if kind == b"BIN\0" { self.binary = chunk.to_vec(); }
            offset = next;
        }
        Ok(())
    }
    pub fn load_chunk(content: &[u8], offset: usize) -> Result<(&[u8], &[u8], usize), String> {
        let len = u32::from_le_bytes(content[offset..offset+4].try_into().map_err(|_| "short chunk")?) as usize;
        let kind = &content[offset+4..offset+8];
        let start = offset + 8;
        if start + len > content.len() { return Err("chunk overruns file".into()); }
        Ok((&content[start..start+len], kind, start + len))
    }
    pub fn load_json(content: &str) -> Result<String, String> {
        if content.contains("NaN") || content.contains("Infinity") {
            return Err(Self::bad_constant("NaN"));
        }
        Ok(content.to_string())
    }
    pub fn bad_constant(val: &str) -> String { format!("invalid JSON constant {val}") }
    /// Validate an accessor the way `load` does before building arrays.
    pub fn validate_accessor(data_type: &str, stride: usize, component: ComponentType) -> Result<usize, String> {
        if matches!(data_type, "MAT2" | "MAT3") { return Err("unsupported accessor type".into()); }
        let elements = DataType::num_elements(data_type).ok_or("unknown data type")?;
        let bytes_per_elem = elements * component.byte_size();
        if stride != 0 && stride % bytes_per_elem != 0 { return Err("stride not a multiple of element size".into()); }
        Ok(bytes_per_elem)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn component_and_data_types() {
        assert_eq!(ComponentType::from_code(5126), Some(ComponentType::Float));
        assert_eq!(ComponentType::Float.to_numpy_dtype(), "float32");
        assert_eq!(ComponentType::from_code(9999), None);
        assert_eq!(DataType::num_elements("VEC3"), Some(3));
        assert_eq!(DataType::num_elements("MAT4"), Some(16));
    }
    #[test] fn compression_detection_and_rounding() {
        assert!(is_meshopt_compare(r#"{"extensionsUsed":["EXT_meshopt_compression"]}"#));
        assert!(is_draco_compare(r#"{"extensionsUsed":["KHR_draco_mesh_compression"]}"#));
        assert_eq!(round_floats(&[1.23456789, 2.0]), vec![1.234568, 2.0]);
        assert_eq!(uri_to_path("file:///tmp/a%20b.glb"), "/tmp/a b.glb");
        assert!(gltf_generate_descr("out.json").contains("out.json"));
    }
    #[test] fn glb_chunks_parse() {
        let json = br#"{"asset":{"version":"2.0"}}"#;
        let mut glb = Vec::new();
        glb.extend_from_slice(b"glTF");
        glb.extend_from_slice(&2u32.to_le_bytes());
        glb.extend_from_slice(&(12 + 8 + json.len() as u32).to_le_bytes());
        glb.extend_from_slice(&(json.len() as u32).to_le_bytes());
        glb.extend_from_slice(b"JSON");
        glb.extend_from_slice(json);
        let mut extractor = GltfDataExtractor::new("fixture.glb");
        extractor.load(&glb).unwrap();
        assert!(extractor.json.contains("2.0"));
        assert!(GltfDataExtractor::load_json("{\"x\": NaN}").is_err());
    }
    #[test] fn accessor_validation() {
        assert_eq!(GltfDataExtractor::validate_accessor("VEC3", 12, ComponentType::Float), Ok(12));
        assert!(GltfDataExtractor::validate_accessor("MAT3", 36, ComponentType::Float).is_err());
        assert!(GltfDataExtractor::validate_accessor("VEC3", 13, ComponentType::Float).is_err());
    }
}
