//! Port of `source/blender/makesrna/intern/rna_sound_api.cc`.
//!
//! Struct/property/function definitions and enum tables are transcribed
//! from the upstream builder calls; runtime accessors are implemented
//! over local stand-in types in the second half of the file.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_sound_api.cc";
pub const ORIGINAL_LINES: usize = 71;
pub const STATUS: &str = "written-partial: packed-file ensure/unpack I/O recorded as events; unpack method enum items live in RNA_enum_types (default PF_USE_LOCAL=5 kept)";

/// One RNA enum entry: value, identifier, icon name, label, description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i64,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    String,
    Enum,
    Pointer,
    Collection,
    FloatArray,
    IntArray,
}

/// RNA struct definition as registered by the upstream `rna_def_*` code.
/// Owners written as `<helper>` are property groups a helper registers on
/// several structs; see the expansion notes in this file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub options: &'static str,
}

/// RNA property (or function parameter) definition with its metadata.
/// `options` carries the remaining builder flags verbatim
/// (editable/animatable/required/no_deg_update/...).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropertyDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub kind: PropKind,
    pub subtype: &'static str,
    pub array_len: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub step: &'static str,
    pub precision: &'static str,
    pub default: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub items: &'static str,
    pub struct_type: &'static str,
    pub options: &'static str,
}

/// RNA function definition with its parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FunctionDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub options: &'static str,
    pub params: &'static [PropertyDef],
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

pub fn find_property(owner: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTIES.iter().find(|p| p.owner == owner && p.identifier == identifier)
}

pub fn properties_of(owner: &str) -> Vec<&'static PropertyDef> {
    PROPERTIES.iter().filter(|p| p.owner == owner).collect()
}

pub fn enum_by_identifier(items: &'static [EnumItem], identifier: &str) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

pub fn enum_by_value(items: &'static [EnumItem], value: i64) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty())
}

/// Clamp a numeric value to a property's hard range, if it has one.
pub fn clamp_to_range(prop: &PropertyDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

pub const STRUCTS: &[StructDef] = &[
];

pub const PROPERTIES: &[PropertyDef] = &[
];

const PARAMS_1: &[PropertyDef] = &[
    PropertyDef { owner: "Sound::unpack", identifier: "method", kind: PropKind::Enum, subtype: "", array_len: "", label: "method", description: "How to unpack", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "PF_USE_LOCAL", update: "", funcs: "", items: "rna_enum_unpack_method_items", struct_type: "", options: "" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { owner: "Sound", identifier: "pack", callback: "rna_Sound_pack", description: "Pack the sound into the current blend file", options: "use_reports(); use_main()", params: &[] },
    FunctionDef { owner: "Sound", identifier: "unpack", callback: "rna_Sound_unpack", description: "Unpack the sound to the samples filename", options: "use_reports(); use_main()", params: PARAMS_1 },
];

// ---------------------------------------------------------------------------
// Local stand-in model + pack/unpack logic ported from the runtime half.
// Actual packed-file I/O is recorded as events (named in STATUS).
// ---------------------------------------------------------------------------

/// Default unpack method (`PF_USE_LOCAL` in the packed-file API).
pub const PF_USE_LOCAL: i32 = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SoundApiEvent {
    PackEnsured,
    Unpacked { method: i32 },
}

#[derive(Debug, Clone, Default)]
pub struct Sound {
    pub filepath: String,
    pub packed_file: bool,
    pub editable: bool,
    pub events: Vec<SoundApiEvent>,
}

impl Sound {
    /// `rna_Sound_pack`.
    pub fn pack(&mut self) {
        self.packed_file = true;
        self.events.push(SoundApiEvent::PackEnsured);
    }
    /// `rna_Sound_unpack`: refuses unpacked or non-editable sounds.
    pub fn unpack(&mut self, method: i32) -> Result<(), &'static str> {
        if !self.packed_file {
            return Err("Sound not packed");
        }
        if !self.editable {
            return Err("Sound is not editable");
        }
        self.packed_file = false;
        self.events.push(SoundApiEvent::Unpacked { method });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_unpack_rules() {
        let mut sound = Sound { editable: true, ..Sound::default() };
        assert_eq!(sound.unpack(PF_USE_LOCAL), Err("Sound not packed"));
        sound.pack();
        assert!(sound.packed_file);
        assert_eq!(sound.unpack(PF_USE_LOCAL), Ok(()));
        assert!(!sound.packed_file);
        let mut locked = Sound { packed_file: true, editable: false, ..Sound::default() };
        assert_eq!(locked.unpack(PF_USE_LOCAL), Err("Sound is not editable"));
    }

    #[test]
    fn metadata_present() {
        assert_eq!(FUNCTIONS.len(), 2);
        let unpack = FUNCTIONS.iter().find(|f| f.identifier == "unpack").unwrap();
        assert_eq!(unpack.params.len(), 1);
        assert_eq!(unpack.params[0].identifier, "method");
        assert_eq!(unpack.params[0].default, "PF_USE_LOCAL");
    }
}
