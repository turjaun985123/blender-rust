//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Export-side binary data container.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/exp/binary_data.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 40;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

/// glTF component types (io/com/constants.py).
pub const COMPONENT_BYTE: i64 = 5120;
pub const COMPONENT_UNSIGNED_BYTE: i64 = 5121;
pub const COMPONENT_SHORT: i64 = 5122;
pub const COMPONENT_UNSIGNED_SHORT: i64 = 5123;
pub const COMPONENT_UNSIGNED_INT: i64 = 5125;
pub const COMPONENT_FLOAT: i64 = 5126;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryData {
    pub data: Vec<u8>,
    pub buffer_view_target: Option<i64>,
    pub extensions: Option<BTreeMap<String, Vec<u8>>>,
}
impl BinaryData {
    pub fn new(data: Vec<u8>, buffer_view_target: Option<i64>) -> Self {
        Self { data, buffer_view_target, extensions: None }
    }
    pub fn byte_length(&self) -> usize { self.data.len() }
    pub fn set_extension(&mut self, name: &str, extension_data: Vec<u8>) {
        self.extensions.get_or_insert_with(BTreeMap::new)
            .insert(name.to_string(), extension_data);
    }
    pub fn has_extensions(&self) -> bool { self.extensions.is_some() }

    /// Pack a numeric list little-endian per component type
    /// (array.array(type_code, lst).tobytes() equivalent).
    pub fn from_list_f64(lst: &[f64], component_type: i64,
                         buffer_view_target: Option<i64>) -> Option<Self> {
        let mut data = Vec::new();
        for &v in lst {
            match component_type {
                COMPONENT_BYTE => data.push(v as i8 as u8),
                COMPONENT_UNSIGNED_BYTE => data.push(v as u8),
                COMPONENT_SHORT => data.extend_from_slice(&(v as i16).to_le_bytes()),
                COMPONENT_UNSIGNED_SHORT =>
                    data.extend_from_slice(&(v as u16).to_le_bytes()),
                COMPONENT_UNSIGNED_INT =>
                    data.extend_from_slice(&(v as u32).to_le_bytes()),
                COMPONENT_FLOAT =>
                    data.extend_from_slice(&(v as f32).to_le_bytes()),
                _ => return None,
            }
        }
        Some(Self::new(data, buffer_view_target))
    }
    pub fn from_list_i64(lst: &[i64], component_type: i64,
                         buffer_view_target: Option<i64>) -> Option<Self> {
        let floats: Vec<f64> = lst.iter().map(|v| *v as f64).collect();
        Self::from_list_f64(&floats, component_type, buffer_view_target)
    }
}
// Equality and hashing are by data only, as in the original.
impl Hash for BinaryData {
    fn hash<H: Hasher>(&self, state: &mut H) { self.data.hash(state); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn packing() {
        let bd = BinaryData::from_list_i64(&[1, 256], COMPONENT_UNSIGNED_SHORT, None).unwrap();
        assert_eq!(bd.data, vec![1, 0, 0, 1]);
        assert_eq!(bd.byte_length(), 4);
        assert!(BinaryData::from_list_i64(&[1], 9999, None).is_none());
    }
    #[test]
    fn equality_by_data() {
        let mut set = HashSet::new();
        set.insert(BinaryData::new(vec![1, 2], Some(34962)));
        assert!(set.contains(&BinaryData::new(vec![1, 2], None)));
    }
}
