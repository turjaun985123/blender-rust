//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bake_data_block_id.hh` (commit 7d892b4e).
//! Weak data-block reference stored in baked data.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bake_data_block_id.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: ID_Type reduced to its two-char code; hash is FNV-1a instead of upstream default hash";

use std::fmt;
/// Data-block type code (DNA `ID_Type`, two-char codes like `OB`, `ME`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IdType(pub [u8; 2]);
impl IdType {
    pub const OBJECT: Self = Self(*b"OB");
    pub const MESH: Self = Self(*b"ME");
    pub const MATERIAL: Self = Self(*b"MA");
    pub const IMAGE: Self = Self(*b"IM");
    pub fn as_str(&self) -> &str { std::str::from_utf8(&self.0).unwrap_or("??") }
}
/// Data-block stand-in: full name includes the two-char type prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Id { pub name: String, pub lib_name: String }
/// Nodes-modifier data-block reference (name + library name).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodesModifierDataBlock {
    pub id_type: Option<IdType>,
    pub id_name: String,
    pub lib_name: String,
}
/// Weak reference to a data-block, as stored in baked data.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BakeDataBlockId {
    pub id_type: IdType,
    /// Name of the data-block, without the type prefix.
    pub id_name: String,
    /// Name of the library data-block (`Library.id.name`, prefix
    /// omitted), not the file path. Empty means local, not linked.
    pub lib_name: String,
}
impl BakeDataBlockId {
    pub fn new(id_type: IdType, id_name: impl Into<String>, lib_name: impl Into<String>) -> Self {
        Self { id_type, id_name: id_name.into(), lib_name: lib_name.into() }
    }
    pub fn from_id(id: &Id) -> Self {
        let bytes = id.name.as_bytes();
        let (ty, name) = if bytes.len() >= 2 {
            (IdType([bytes[0], bytes[1]]), id.name[2..].to_owned())
        } else { (IdType([0, 0]), id.name.clone()) };
        let lib = id.lib_name.strip_prefix("LI").unwrap_or(&id.lib_name).to_owned();
        Self { id_type: ty, id_name: name, lib_name: lib }
    }
    pub fn from_nodes_modifier(data_block: &NodesModifierDataBlock) -> Self {
        Self { id_type: data_block.id_type.unwrap_or(IdType([0, 0])),
               id_name: data_block.id_name.clone(), lib_name: data_block.lib_name.clone() }
    }
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |bytes: &[u8]| for &b in bytes {
            h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        };
        mix(&self.id_type.0); mix(self.id_name.as_bytes()); mix(self.lib_name.as_bytes());
        h
    }
}
impl fmt::Display for BakeDataBlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.lib_name.is_empty() {
            write!(f, "{}{}", self.id_type.as_str(), self.id_name)
        } else {
            write!(f, "{}{} (library {})", self.id_type.as_str(), self.id_name, self.lib_name)
        }
    }
}
/// Materials of a bake, by slot; `None` for empty slots.
pub type BakeMaterialsList = Vec<Option<BakeDataBlockId>>;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn from_id_strips_prefix() {
        let id = Id { name: "OBCube".into(), lib_name: String::new() };
        let key = BakeDataBlockId::from_id(&id);
        assert_eq!(key.id_type, IdType::OBJECT);
        assert_eq!(key.id_name, "Cube");
        assert_eq!(key.to_string(), "OBCube");
        assert_eq!(key.hash(), key.clone().hash());
    }
}
