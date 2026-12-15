//! Rust port of upstream Blender file `source/blender/gpu/GPU_vertex_format.hh`.
//! Upstream commit: 7d892b4e. Vertex attribute types, format packing, aliases and safe attribute names.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_vertex_format.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 422;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: format derivation from a live shader interface omitted";

/// Attribute storage types (subset of the data-format catalogue plus
/// deprecated narrow types kept for compatibility). Discriminants
/// match the catalogue numbering.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VertAttrType {
    #[default]
    Invalid = 0,
    SNORM_8_8_8_8 = 4,
    SNORM_16_16 = 6,
    SNORM_16_16_16_16 = 8,
    UNORM_8_8_8_8 = 12,
    UNORM_16_16 = 14,
    UNORM_16_16_16_16 = 16,
    SINT_8_8_8_8 = 20,
    SINT_16_16 = 22,
    SINT_16_16_16_16 = 24,
    SINT_32 = 25,
    SINT_32_32 = 26,
    SINT_32_32_32 = 27,
    SINT_32_32_32_32 = 28,
    UINT_8_8_8_8 = 32,
    UINT_16_16 = 34,
    UINT_16_16_16_16 = 36,
    UINT_32 = 37,
    UINT_32_32 = 38,
    UINT_32_32_32 = 39,
    UINT_32_32_32_32 = 40,
    SFLOAT_16_16 = 42,
    SFLOAT_16_16_16_16 = 44,
    SFLOAT_32 = 45,
    SFLOAT_32_32 = 46,
    SFLOAT_32_32_32 = 47,
    SFLOAT_32_32_32_32 = 48,
    SNORM_10_10_10_2 = 49,
    UNORM_10_10_10_2 = 50,
    SNORM_8_Deprecated = 1,
    SNORM_8_8_Deprecated = 2,
    SNORM_8_8_8_Deprecated = 3,
    SNORM_16_Deprecated = 5,
    SNORM_16_16_16_Deprecated = 7,
    UNORM_8_Deprecated = 9,
    UNORM_8_8_Deprecated = 10,
    UNORM_8_8_8_Deprecated = 11,
    UNORM_16_Deprecated = 13,
    UNORM_16_16_16_Deprecated = 15,
    SINT_8_Deprecated = 17,
    SINT_8_8_Deprecated = 18,
    SINT_8_8_8_Deprecated = 19,
    SINT_16_Deprecated = 21,
    SINT_16_16_16_Deprecated = 23,
    UINT_8_Deprecated = 29,
    UINT_8_8_Deprecated = 30,
    UINT_8_8_8_Deprecated = 31,
    UINT_16_Deprecated = 33,
    UINT_16_16_16_Deprecated = 35,
}
/// (discriminant, name, bytes, components); deprecated entries share
/// discriminants with their catalogue format.
pub const VERT_ATTR_TABLE: &[(u8, &str, usize, i32)] = &[
    (4, "SNORM_8_8_8_8", 4, 4),
    (6, "SNORM_16_16", 4, 2),
    (8, "SNORM_16_16_16_16", 8, 4),
    (12, "UNORM_8_8_8_8", 4, 4),
    (14, "UNORM_16_16", 4, 2),
    (16, "UNORM_16_16_16_16", 8, 4),
    (20, "SINT_8_8_8_8", 4, 4),
    (22, "SINT_16_16", 4, 2),
    (24, "SINT_16_16_16_16", 8, 4),
    (25, "SINT_32", 4, 1),
    (26, "SINT_32_32", 8, 2),
    (27, "SINT_32_32_32", 12, 3),
    (28, "SINT_32_32_32_32", 16, 4),
    (32, "UINT_8_8_8_8", 4, 4),
    (34, "UINT_16_16", 4, 2),
    (36, "UINT_16_16_16_16", 8, 4),
    (37, "UINT_32", 4, 1),
    (38, "UINT_32_32", 8, 2),
    (39, "UINT_32_32_32", 12, 3),
    (40, "UINT_32_32_32_32", 16, 4),
    (42, "SFLOAT_16_16", 4, 2),
    (44, "SFLOAT_16_16_16_16", 8, 4),
    (45, "SFLOAT_32", 4, 1),
    (46, "SFLOAT_32_32", 8, 2),
    (47, "SFLOAT_32_32_32", 12, 3),
    (48, "SFLOAT_32_32_32_32", 16, 4),
    (49, "SNORM_10_10_10_2", 4, 4),
    (50, "UNORM_10_10_10_2", 4, 4),
    (1, "SNORM_8", 1, 1),
    (2, "SNORM_8_8", 2, 2),
    (3, "SNORM_8_8_8", 3, 3),
    (5, "SNORM_16", 2, 1),
    (7, "SNORM_16_16_16", 6, 3),
    (9, "UNORM_8", 1, 1),
    (10, "UNORM_8_8", 2, 2),
    (11, "UNORM_8_8_8", 3, 3),
    (13, "UNORM_16", 2, 1),
    (15, "UNORM_16_16_16", 6, 3),
    (17, "SINT_8", 1, 1),
    (18, "SINT_8_8", 2, 2),
    (19, "SINT_8_8_8", 3, 3),
    (21, "SINT_16", 2, 1),
    (23, "SINT_16_16_16", 6, 3),
    (29, "UINT_8", 1, 1),
    (30, "UINT_8_8", 2, 2),
    (31, "UINT_8_8_8", 3, 3),
    (33, "UINT_16", 2, 1),
    (35, "UINT_16_16_16", 6, 3),
];
impl VertAttrType {
    pub fn info(self) -> Option<&'static (u8, &'static str, usize, i32)> {
        VERT_ATTR_TABLE.iter().find(|e| e.0 == self as u8)
    }
    pub fn size(self) -> usize { self.info().map(|e| e.2).unwrap_or(0) }
    pub fn comp_len(self) -> i32 { self.info().map(|e| e.3).unwrap_or(0) }
    pub fn name(self) -> &'static str {
        self.info().map(|e| e.1).unwrap_or("Invalid")
    }
    pub fn to_data_format_index(self) -> u8 { self as u8 }
    pub fn fetch_mode(self) -> FetchMode {
        let name = self.name();
        if name.contains("SINT") || name.contains("UINT") {
            FetchMode::Int
        } else if name.contains("NORM") {
            FetchMode::IntToFloatUnit
        } else {
            FetchMode::Float
        }
    }
    pub fn comp_type(self) -> CompType {
        let name = self.name();
        if name.starts_with("SFLOAT") || name.starts_with("UFLOAT") {
            CompType::F32
        } else if name.contains("10_10_10_2") {
            CompType::I10
        } else if name.contains("_32") {
            if name.starts_with('U') { CompType::U32 } else { CompType::I32 }
        } else if name.contains("_16") {
            if name.starts_with('U') { CompType::U16 } else { CompType::I16 }
        } else if name.starts_with('U') {
            CompType::U8
        } else {
            CompType::I8
        }
    }
}

pub const VERT_ATTR_MAX_LEN: usize = 16;
pub const VERT_ATTR_MAX_NAMES: usize = 6;
pub const VERT_ATTR_NAMES_BUF_LEN: usize = 256;
pub const VERT_FORMAT_MAX_NAMES: usize = 63;
pub const MAX_SAFE_ATTR_NAME: usize = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum CompType {
    #[default]
    I8 = 0, U8, I16, U16, I32, U32, F32, I10, Max,
}
impl CompType {
    pub fn byte_size(self) -> usize {
        match self {
            Self::I8 | Self::U8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::U32 | Self::F32 | Self::I10 => 4,
            Self::Max => 0,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FetchMode {
    #[default]
    Float = 0, Int, IntToFloatUnit,
}

/// Legacy attribute description converted to a modern type.
pub fn legacy_attr_type(comp: CompType, comp_len: u32,
                        fetch: FetchMode) -> Option<VertAttrType> {
    let base = match (comp, fetch) {
        (CompType::F32, _) => "SFLOAT_32",
        (CompType::I32, FetchMode::Int) => "SINT_32",
        (CompType::U32, FetchMode::Int) => "UINT_32",
        (CompType::I16, FetchMode::IntToFloatUnit) => "SNORM_16",
        (CompType::U16, FetchMode::IntToFloatUnit) => "UNORM_16",
        (CompType::I8, FetchMode::IntToFloatUnit) => "SNORM_8",
        (CompType::U8, FetchMode::IntToFloatUnit) => "UNORM_8",
        (CompType::I16, _) => "SINT_16",
        (CompType::U16, _) => "UINT_16",
        (CompType::I8, _) => "SINT_8",
        (CompType::U8, _) => "UINT_8",
        (CompType::I10, _) => return Some(VertAttrType::SNORM_10_10_10_2),
        _ => return None,
    };
    let suffix = match comp_len {
        1 => "",
        2 => "_2",
        3 => "_3",
        4 => "_4",
        _ => return None,
    };
    // Component counts repeat the width: SFLOAT_32_32_32 style names.
    let width = base.rsplit('_').next().unwrap_or("");
    let mut name = base.to_string();
    for _ in 1..comp_len {
        name.push('_');
        name.push_str(width);
    }
    let _ = suffix;
    VERT_ATTR_TABLE.iter().find(|e| e.1 == name)
        .and_then(|e| VertAttrType::from_index(e.0))
}
impl VertAttrType {
    pub fn from_index(index: u8) -> Option<Self> {
        ALL_VERT_ATTR_TYPES.iter().copied().find(|t| *t as u8 == index)
    }
}
pub const ALL_VERT_ATTR_TYPES: &[VertAttrType] = &[
    VertAttrType::SNORM_8_8_8_8,
    VertAttrType::SNORM_16_16,
    VertAttrType::SNORM_16_16_16_16,
    VertAttrType::UNORM_8_8_8_8,
    VertAttrType::UNORM_16_16,
    VertAttrType::UNORM_16_16_16_16,
    VertAttrType::SINT_8_8_8_8,
    VertAttrType::SINT_16_16,
    VertAttrType::SINT_16_16_16_16,
    VertAttrType::SINT_32,
    VertAttrType::SINT_32_32,
    VertAttrType::SINT_32_32_32,
    VertAttrType::SINT_32_32_32_32,
    VertAttrType::UINT_8_8_8_8,
    VertAttrType::UINT_16_16,
    VertAttrType::UINT_16_16_16_16,
    VertAttrType::UINT_32,
    VertAttrType::UINT_32_32,
    VertAttrType::UINT_32_32_32,
    VertAttrType::UINT_32_32_32_32,
    VertAttrType::SFLOAT_16_16,
    VertAttrType::SFLOAT_16_16_16_16,
    VertAttrType::SFLOAT_32,
    VertAttrType::SFLOAT_32_32,
    VertAttrType::SFLOAT_32_32_32,
    VertAttrType::SFLOAT_32_32_32_32,
    VertAttrType::SNORM_10_10_10_2,
    VertAttrType::UNORM_10_10_10_2,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VertAttr {
    pub ty: VertAttrType,
    pub offset: u8,
    pub names: Vec<String>,
}
impl VertAttr {
    pub fn size(&self) -> usize { self.ty.size() }
    pub fn comp_len(&self) -> i32 { self.ty.comp_len() }
    pub fn fetch_mode(&self) -> FetchMode { self.ty.fetch_mode() }
    pub fn comp_type(&self) -> CompType { self.ty.comp_type() }
}

/// Vertex format: attributes with offsets, names (with aliases) and
/// packed stride. Name storage mirrors the fixed 256-byte buffer
/// accounting (names plus NULs must fit).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VertFormat {
    pub attrs: Vec<VertAttr>,
    pub stride: u32,
    pub packed: bool,
    pub deinterleaved: bool,
    pub multiload_count: i32,
}
impl VertFormat {
    pub fn new() -> Self { Self::default() }
    pub fn attr_len(&self) -> usize { self.attrs.len() }
    pub fn name_len(&self) -> usize {
        self.attrs.iter().map(|a| a.names.len()).sum()
    }
    fn names_bytes(&self) -> usize {
        self.attrs.iter().flat_map(|a| &a.names)
            .map(|n| n.len() + 1).sum()
    }
    /// Add an attribute; `offset` of `None` appends after the current
    /// end. Returns the attribute index, or `None` when full / the
    /// name buffer would overflow.
    pub fn attribute_add(&mut self, name: &str, ty: VertAttrType,
                         offset: Option<usize>) -> Option<u32> {
        if self.attrs.len() >= VERT_ATTR_MAX_LEN { return None; }
        if self.name_len() >= VERT_FORMAT_MAX_NAMES { return None; }
        if self.names_bytes() + name.len() + 1 > VERT_ATTR_NAMES_BUF_LEN {
            return None;
        }
        let end = self.attrs.iter()
            .map(|a| a.offset as usize + a.ty.size()).max().unwrap_or(0);
        let offset = offset.unwrap_or(end);
        if offset > u8::MAX as usize { return None; }
        self.attrs.push(VertAttr {
            ty, offset: offset as u8, names: vec![name.to_string()] });
        self.packed = false;
        Some((self.attrs.len() - 1) as u32)
    }
    /// Compute stride from attribute extents, aligned to 4 bytes.
    pub fn pack(&mut self) {
        let end = self.attrs.iter()
            .map(|a| a.offset as usize + a.ty.size()).max().unwrap_or(0);
        self.stride = (end.div_ceil(4) * 4) as u32;
        self.packed = true;
    }
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn copy_from(&mut self, src: &VertFormat) { *self = src.clone(); }
    pub fn alias_add(&mut self, alias: &str) -> bool {
        match self.attrs.last_mut() {
            Some(attr) if attr.names.len() < VERT_ATTR_MAX_NAMES => {
                attr.names.push(alias.to_string());
                true
            }
            _ => false,
        }
    }
    pub fn attr_id_get(&self, name: &str) -> i32 {
        self.attrs.iter().position(|a| a.names.iter().any(|n| n == name))
            .map(|i| i as i32).unwrap_or(-1)
    }
    pub fn attr_name_get(&self, attr: usize, name_index: usize) -> Option<&str> {
        self.attrs.get(attr)?.names.get(name_index).map(|s| s.as_str())
    }
    pub fn attr_rename(&mut self, attr: i32, new_name: &str) -> bool {
        if attr < 0 { return false; }
        match self.attrs.get_mut(attr as usize) {
            Some(a) => {
                if a.names.is_empty() { a.names.push(new_name.to_string()); }
                else { a.names[0] = new_name.to_string(); }
                true
            }
            None => false,
        }
    }
    pub fn multiload_enable(&mut self, load_count: i32) {
        self.multiload_count = load_count;
    }
    pub fn deinterleave(&mut self) { self.deinterleaved = true; }
    /// Single-attribute format.
    pub fn from_attribute(name: &str, ty: VertAttrType) -> Self {
        let mut format = Self::new();
        format.attribute_add(name, ty, None);
        format.pack();
        format
    }
    /// Build from a shader interface attribute list (name, type).
    pub fn from_shader_attributes(attrs: &[(&str, VertAttrType)]) -> Self {
        let mut format = Self::new();
        for (name, ty) in attrs {
            format.attribute_add(name, *ty, None);
        }
        format.pack();
        format
    }
    pub fn attribute_add_legacy(&mut self, name: &str, comp: CompType,
                                comp_len: u32, fetch: FetchMode)
        -> Option<u32> {
        let ty = legacy_attr_type(comp, comp_len, fetch)?;
        self.attribute_add(name, ty, None)
    }
}

/// Truncate/ sanitize an attribute name to the safe length, replacing
/// characters that are not identifier-safe with underscores.
pub fn safe_attr_name(name: &str) -> String {
    name.chars().take(MAX_SAFE_ATTR_NAME)
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect()
}

/// Generic single-attribute vertex format for a Rust element type.
pub trait GenericVertexFormat {
    fn attr_type() -> VertAttrType;
    fn format() -> VertFormat {
        VertFormat::from_attribute("attr", Self::attr_type())
    }
}
macro_rules! generic_format {
    ($t:ty, $ty:expr) => {
        impl GenericVertexFormat for $t {
            fn attr_type() -> VertAttrType { $ty }
        }
    };
}
generic_format!(f32, VertAttrType::SFLOAT_32);
generic_format!([f32; 2], VertAttrType::SFLOAT_32_32);
generic_format!([f32; 3], VertAttrType::SFLOAT_32_32_32);
generic_format!([f32; 4], VertAttrType::SFLOAT_32_32_32_32);
generic_format!(i32, VertAttrType::SINT_32);
generic_format!([i32; 2], VertAttrType::SINT_32_32);
generic_format!([i32; 3], VertAttrType::SINT_32_32_32);
generic_format!([i32; 4], VertAttrType::SINT_32_32_32_32);
generic_format!(u32, VertAttrType::UINT_32);
generic_format!([u32; 2], VertAttrType::UINT_32_32);
generic_format!([u32; 3], VertAttrType::UINT_32_32_32);
generic_format!([u32; 4], VertAttrType::UINT_32_32_32_32);
generic_format!([i8; 4], VertAttrType::SINT_8_8_8_8);
generic_format!([u8; 4], VertAttrType::UINT_8_8_8_8);
generic_format!([i16; 2], VertAttrType::SINT_16_16);
generic_format!([i16; 4], VertAttrType::SINT_16_16_16_16);
generic_format!([u16; 2], VertAttrType::UINT_16_16);
generic_format!([u16; 4], VertAttrType::UINT_16_16_16_16);
// Narrow scalars are widened to a 32-bit attribute upstream.
generic_format!(i8, VertAttrType::UINT_32);
generic_format!(u8, VertAttrType::UINT_32);
generic_format!(bool, VertAttrType::UINT_32);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packing_and_names() {
        let mut format = VertFormat::new();
        assert_eq!(format.attribute_add("pos", VertAttrType::SFLOAT_32_32_32, None), Some(0));
        assert_eq!(format.attribute_add("color", VertAttrType::UNORM_8_8_8_8, None), Some(1));
        assert!(format.alias_add("col"));
        format.pack();
        assert_eq!(format.stride, 16);
        assert_eq!(format.attr_id_get("col"), 1);
        assert_eq!(format.attr_name_get(1, 0), Some("color"));
        assert!(format.attr_rename(1, "colour"));
        assert_eq!(format.attr_id_get("colour"), 1);
        assert_eq!(safe_attr_name("a very long name!"), "a_very_long_");
        assert_eq!(VertAttrType::UNORM_8_8_8_8.fetch_mode(),
                   FetchMode::IntToFloatUnit);
        assert_eq!(legacy_attr_type(CompType::F32, 3, FetchMode::Float),
                   Some(VertAttrType::SFLOAT_32_32_32));
        assert_eq!(<[f32; 3] as GenericVertexFormat>::format().stride, 12);
    }
}
