//! Rust counterpart of upstream `usd_reader_instance.hh`: converts a USD
//! instanced prim into a Blender collection-instance empty.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_instance.hh";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

/// `OB_EMPTY` and `OB_DUPLICOLLECTION` (`DNA_object_types.h`).
pub const OB_EMPTY: i32 = 0;
pub const OB_DUPLICOLLECTION: u32 = 1 << 8;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CollectionRecord {
    pub name: String,
    pub users: i32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct InstanceObject {
    pub name: String,
    pub object_type: i32,
    pub has_data: bool,
    pub instance_collection: Option<String>,
    pub transflag: u32,
}

/// Reader declared by the header; behavior in the `_cc` counterpart.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdInstanceReader {
    pub prim_path: String,
    pub prim_valid: bool,
    pub prim_is_instance: bool,
    /// Path of the USD prototype prim, when the prim has one.
    pub prototype_path: Option<String>,
    pub name: String,
    pub object: Option<InstanceObject>,
    /// Collection user counts by name (stand-in for ID user counting).
    pub collection_users: Vec<CollectionRecord>,
}

impl UsdInstanceReader {
    pub fn valid(&self) -> bool {
        self.prim_valid && self.prim_is_instance
    }
    pub fn proto_path(&self) -> String {
        self.prototype_path.clone().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validity_and_proto_path() {
        let mut reader = UsdInstanceReader { prim_valid: true, ..Default::default() };
        assert!(!reader.valid());
        reader.prim_is_instance = true;
        assert!(reader.valid());
        assert_eq!(reader.proto_path(), "");
        reader.prototype_path = Some("/__Prototype_1".into());
        assert_eq!(reader.proto_path(), "/__Prototype_1");
    }
}
