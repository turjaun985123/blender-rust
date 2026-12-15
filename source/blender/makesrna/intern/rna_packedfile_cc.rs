// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_packedfile.cc";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written-partial: PackedFile struct, size/data properties, unpack-method enum and data getter/length logic ported; omissions: RNA runtime registration and Python binding";

/// One entry of an RNA enum property item table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    /// Upstream constant expression the value was resolved from.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    /// Icon constant name as written upstream ("0" when none).
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// Metadata for one RNA property (or one RNA function parameter).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, float_array, string, enum,
    /// enum_flag, pointer, collection, bool_array, ...
    pub kind: &'static str,
    /// Subtype constant or array size argument, when given.
    pub subtype: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    /// SDNA member the property is bound to, when bound directly.
    pub sdna: Option<&'static str>,
    /// Flag constant for bit-bound boolean/enum properties.
    pub sdna_flag: Option<&'static str>,
    pub range: Option<(f64, f64)>,
    pub range_raw: Option<&'static str>,
    pub soft_range: Option<(f64, f64)>,
    pub step: Option<f64>,
    pub precision: Option<i32>,
    /// Default value exactly as written upstream.
    pub default_value: Option<&'static str>,
    /// Update callback / notifier expression, when registered.
    pub update: Option<&'static str>,
    /// Getter/setter/item-function callback list as written upstream.
    pub funcs: Option<&'static str>,
    /// Enum item table name for enum properties.
    pub items: Option<&'static str>,
    /// Target struct type for pointer/collection properties.
    pub struct_type: Option<&'static str>,
    pub lib_overridable: Option<bool>,
    /// Every remaining builder call, in order, as `method(args)`.
    pub extra: &'static [&'static str],
}

/// One RNA function declared on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: Option<&'static str>,
    pub extra: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// One RNA struct definition with its properties and functions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub sdna: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    pub icon: Option<&'static str>,
    pub extra: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

impl StructDef {
    pub fn property(&self, identifier: &str) -> Option<&'static PropDef> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
    pub fn function(&self, identifier: &str) -> Option<&'static FuncDef> {
        self.functions.iter().find(|f| f.identifier == identifier)
    }
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

pub fn enum_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

pub fn enum_by_value(items: &[EnumItem], value: i32) -> Option<&EnumItem> {
    items.iter().find(|i| i.value == value)
}

/// Clamp a numeric value to a property's declared hard range, mirroring
/// what the RNA runtime does on assignment.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Whether a flag-style enum value only uses bits present in the table.
pub fn enum_flag_value_valid(items: &[EnumItem], value: i32) -> bool {
    let known: i32 = items.iter().fold(0, |acc, i| acc | i.value);
    value & !known == 0
}


/// Enum item table `rna_enum_unpack_method_items` (5 items).
pub const RNA_ENUM_UNPACK_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: 8, value_expr: "PF_REMOVE", identifier: "REMOVE", icon: "0", name: "Remove Pack", description: "" },
    EnumItem { value: 5, value_expr: "PF_USE_LOCAL", identifier: "USE_LOCAL", icon: "0", name: "Use Local File", description: "" },
    EnumItem { value: 4, value_expr: "PF_WRITE_LOCAL", identifier: "WRITE_LOCAL", icon: "0", name: "Write Local File (overwrite existing)", description: "" },
    EnumItem { value: 6, value_expr: "PF_USE_ORIGINAL", identifier: "USE_ORIGINAL", icon: "0", name: "Use Original File", description: "" },
    EnumItem { value: 3, value_expr: "PF_WRITE_ORIGINAL", identifier: "WRITE_ORIGINAL", icon: "0", name: "Write Original File (overwrite existing)", description: "" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "PackedFile", parent: None, sdna: None, label: Some("Packed File"), description: Some("External file packed into the .blend file"), icon: None,
        extra: &["label(\"Packed File\")", "description(\"External file packed into the .blend file\")"],
        properties: &[
            PropDef { identifier: "size", kind: "int", subtype: None, label: Some("Size"), description: Some("Size of packed file in bytes"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["editable(false)", "label(\"Size\")", "description(\"Size of packed file in bytes\")"] },
            PropDef { identifier: "data", kind: "string", subtype: Some("PROP_BYTESTRING"), label: Some("Data"), description: Some("Raw data (bytes, exact content of the embedded file)"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_PackedImage_data_get\", \"rna_PackedImage_data_len\""), items: None, struct_type: None, lib_overridable: None, extra: &["funcs(\"rna_PackedImage_data_get\", \"rna_PackedImage_data_len\")", "label(\"Data\")", "description(\"Raw data (bytes, exact content of the embedded file)\")", "editable(false)"] },
        ],
        functions: &[
        ],
    },
];


// ---------------------------------------------------------------------------
// Hand-written accessor logic over a local stand-in for the DNA PackedFile.
// ---------------------------------------------------------------------------

/// Unpack method values, mirroring the `PF_*` constants behind
/// `RNA_ENUM_UNPACK_METHOD_ITEMS`.
pub mod unpack_method {
    pub const WRITE_ORIGINAL: i32 = 3;
    pub const WRITE_LOCAL: i32 = 4;
    pub const USE_LOCAL: i32 = 5;
    pub const USE_ORIGINAL: i32 = 6;
    pub const REMOVE: i32 = 8;
}

/// Local model of a packed file: the exact bytes embedded in the .blend.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackedFile {
    pub data: Vec<u8>,
}

impl PackedFile {
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }

    /// `size` property: number of packed bytes.
    pub fn size(&self) -> i32 {
        self.data.len() as i32
    }

    /// Length reported for the `data` byte-string property. The trailing
    /// terminator the C getter appends is not counted.
    pub fn data_len(&self) -> i32 {
        self.size()
    }

    /// `data` getter: copies the packed bytes and appends a NUL terminator,
    /// exactly like the upstream `memcpy` plus `value[size] = '\0'`.
    pub fn data_get(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.data.len() + 1);
        out.extend_from_slice(&self.data);
        out.push(0);
        out
    }

    /// The packed content without the getter's terminator.
    pub fn bytes(&self) -> &[u8] {
        &self.data
    }
}

/// Whether an unpack-method value is one of the declared enum items.
pub fn unpack_method_valid(value: i32) -> bool {
    enum_by_value(RNA_ENUM_UNPACK_METHOD_ITEMS, value).is_some()
}

/// Whether the method writes the packed data back out to a file
/// (as opposed to removing the pack or using an existing file).
pub fn unpack_method_writes_file(value: i32) -> bool {
    matches!(
        value,
        unpack_method::WRITE_LOCAL | unpack_method::WRITE_ORIGINAL
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn struct_and_props_present() {
        let s = find_struct("PackedFile").expect("PackedFile struct");
        assert_eq!(s.label, Some("Packed File"));
        assert!(s.property("size").is_some());
        let data = s.property("data").expect("data property");
        assert_eq!(data.kind, "string");
        assert_eq!(data.subtype, Some("PROP_BYTESTRING"));
    }

    #[test]
    fn data_get_appends_terminator_not_counted_in_len() {
        let pf = PackedFile::new(vec![1, 2, 3]);
        assert_eq!(pf.size(), 3);
        assert_eq!(pf.data_len(), 3);
        assert_eq!(pf.data_get(), vec![1, 2, 3, 0]);
        assert_eq!(pf.bytes(), &[1, 2, 3]);
    }

    #[test]
    fn empty_packed_file() {
        let pf = PackedFile::default();
        assert_eq!(pf.size(), 0);
        assert_eq!(pf.data_get(), vec![0]);
    }

    #[test]
    fn unpack_methods() {
        assert_eq!(RNA_ENUM_UNPACK_METHOD_ITEMS.len(), 5);
        assert!(unpack_method_valid(unpack_method::REMOVE));
        assert!(!unpack_method_valid(0));
        assert!(unpack_method_writes_file(unpack_method::WRITE_ORIGINAL));
        assert!(!unpack_method_writes_file(unpack_method::USE_LOCAL));
        let item = enum_by_identifier(RNA_ENUM_UNPACK_METHOD_ITEMS, "USE_ORIGINAL").unwrap();
        assert_eq!(item.value, unpack_method::USE_ORIGINAL);
    }
}
