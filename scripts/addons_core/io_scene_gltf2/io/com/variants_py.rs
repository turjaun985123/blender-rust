//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_materials_variants variant object.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/com/variants.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 31;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::BTreeMap;

pub type Extensions = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Variant {
    pub name: Option<String>,
    pub extensions: Option<Extensions>,
    pub extras: Option<String>,
}
impl Variant {
    /// Field table: (rust field, JSON key, required).
    pub const FIELDS: &[(&str, &str, bool)] = &[
        ("name", "name", false),
        ("extensions", "extensions", false),
        ("extras", "extras", false),
    ];
    pub fn from_fields(name: Option<String>, extensions: Option<Extensions>,
                       extras: Option<String>) -> Self {
        Self { name, extensions, extras }
    }
    /// Serialised keys in original to_dict order (all keys emitted,
    /// None values included, matching the generated Python).
    pub fn to_dict_keys(&self) -> Vec<&'static str> {
        Self::FIELDS.iter().map(|f| f.1).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variant_fields() {
        let v = Variant::from_fields(Some("red".into()), None, None);
        assert_eq!(v.name.as_deref(), Some("red"));
        assert_eq!(v.to_dict_keys(), vec!["name", "extensions", "extras"]);
    }
}
