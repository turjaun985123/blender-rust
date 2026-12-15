//! Rust conversion of upstream Blender file `scripts/modules/blend_render_info.py`.
//!
//! Module API (4 functions, 1 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/blend_render_info.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 123;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: gzip/zstandard decompression and _blendfile_header parsing omitted; REND chunk structure, magic detection and scene-info parsing implemented over byte stand-ins";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('read_blend_rend_chunk',)"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("get_render_info_structure", "endian_str, size"),
    ("_read_blend_rend_chunk_from_file", "blendfile, filepath"),
    ("read_blend_rend_chunk", "filepath"),
    ("main", ""),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("RawBlendFileReader", &["__init__", "__enter__", "__exit__"]),
];

/// Compression format detected from a blend file's leading magic bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendCompression {
    None,
    Gzip,
    Zstandard,
}

/// Detect compression from the first bytes, as `RawBlendFileReader` does
/// (gzip `1f 8b`, zstandard `28 b5 2f fd`).
pub fn detect_compression(head: &[u8]) -> BlendCompression {
    if head.len() >= 2 && head[0] == 0x1f && head[1] == 0x8b {
        BlendCompression::Gzip
    } else if head.len() >= 4 && head[0..4] == [0x28, 0xb5, 0x2f, 0xfd] {
        BlendCompression::Zstandard
    } else {
        BlendCompression::None
    }
}

/// Scene-name field size for a REND block of `size` bytes
/// (`ii24s` / `ii64s` / `ii256s` layouts), or an error for other sizes.
pub fn render_info_name_size(size: usize) -> ModuleResult<usize> {
    match size {
        s if s == 2 * 4 + 24 => Ok(24),
        s if s == 2 * 4 + 64 => Ok(64),
        s if s == 2 * 4 + 256 => Ok(256),
        other => Err(ModuleError::InvalidArgument(format!("unknown REND chunk size: {other}"))),
    }
}

/// One scene's render info from a REND chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderInfo {
    pub start_frame: i32,
    pub end_frame: i32,
    pub scene_name: String,
}

/// Parse one REND block body: two frame ints (in file endianness) plus a
/// NUL-terminated scene name.
pub fn parse_rend_block(block: &[u8], little_endian: bool) -> ModuleResult<RenderInfo> {
    let name_size = render_info_name_size(block.len())?;
    let read_i32 = |bytes: &[u8]| -> i32 {
        let arr: [u8; 4] = bytes.try_into().unwrap_or([0; 4]);
        if little_endian { i32::from_le_bytes(arr) } else { i32::from_be_bytes(arr) }
    };
    let start_frame = read_i32(&block[0..4]);
    let end_frame = read_i32(&block[4..8]);
    let name_bytes = &block[8..8 + name_size];
    let end = name_bytes.iter().position(|&b| b == 0).unwrap_or(name_size);
    Ok(RenderInfo {
        start_frame,
        end_frame,
        scene_name: String::from_utf8_lossy(&name_bytes[..end]).into_owned(),
    })
}

/// Format render info the way `main()` prints it: `start end name`.
pub fn format_render_info(info: &RenderInfo) -> String {
    format!("{} {} {}", info.start_frame, info.end_frame, info.scene_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_compression_magic() {
        assert_eq!(detect_compression(&[0x1f, 0x8b, 0, 0]), BlendCompression::Gzip);
        assert_eq!(detect_compression(&[0x28, 0xb5, 0x2f, 0xfd]), BlendCompression::Zstandard);
        assert_eq!(detect_compression(b"BLENDER"), BlendCompression::None);
    }

    #[test]
    fn parses_rend_block() {
        let mut block = Vec::new();
        block.extend_from_slice(&1i32.to_le_bytes());
        block.extend_from_slice(&250i32.to_le_bytes());
        let mut name = b"Scene".to_vec();
        name.resize(24, 0);
        block.extend_from_slice(&name);
        let info = parse_rend_block(&block, true).unwrap();
        assert_eq!(info, RenderInfo { start_frame: 1, end_frame: 250, scene_name: "Scene".to_string() });
        assert_eq!(format_render_info(&info), "1 250 Scene");
        assert!(parse_rend_block(&[0u8; 10], true).is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}
