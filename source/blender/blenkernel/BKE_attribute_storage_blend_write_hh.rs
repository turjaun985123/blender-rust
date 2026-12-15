// Rust port of upstream Blender file `source/blender/blenkernel/BKE_attribute_storage_blend_write.hh` (commit 7d892b4e).
// Preparing attribute storage for blend-file writing.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_attribute_storage_blend_write.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written-partial: AttributeStorage/BlendWriteData duplicated in minimal form; 5.0 compatibility renames only";

/// Attribute domain (duplicated).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrDomain { Point = 0, Edge = 1, Face = 2, Corner = 3, Curve = 4, Instance = 5, Layer = 6 }
/// One stored attribute (minimal form).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredAttribute { pub name: String, pub domain: AttrDomain, pub element_count: usize }
/// Attribute storage with its blend-write side data (minimal form).
#[derive(Clone, Debug, Default)]
pub struct AttributeStorage {
    pub attributes: Vec<StoredAttribute>,
}
/// Data computed while preparing a blend write (upstream
/// `AttributeStorage::BlendWriteData`; Rust has no nested types, so it
/// lives at module level).
#[derive(Clone, Debug, Default)]
pub struct BlendWriteData {
    /// Attributes to write, with domain sizes resolved.
    pub prepared: Vec<StoredAttribute>,
    pub use_5_0_compatibility: bool,
}
/// Prepare `data` for blend writing: resolve each attribute's element
/// count from its domain size, dropping attributes on empty domains.
/// With 5.0 compatibility, anonymous (`.a_`) attributes are skipped
/// because older versions cannot read them.
pub fn attribute_storage_blend_write_prepare(
    data: &AttributeStorage,
    use_5_0_compatibility: bool,
    get_domain_size: impl Fn(AttrDomain) -> i32,
    write_data: &mut BlendWriteData,
) {
    write_data.use_5_0_compatibility = use_5_0_compatibility;
    write_data.prepared.clear();
    for attr in &data.attributes {
        if use_5_0_compatibility && attr.name.starts_with(".a_") { continue; }
        let size = get_domain_size(attr.domain);
        if size <= 0 { continue; }
        let mut prepared = attr.clone();
        prepared.element_count = size as usize;
        write_data.prepared.push(prepared);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prepare_filters() {
        let storage = AttributeStorage { attributes: vec![
            StoredAttribute { name: "position".into(), domain: AttrDomain::Point, element_count: 0 },
            StoredAttribute { name: ".a_hash".into(), domain: AttrDomain::Point, element_count: 0 },
            StoredAttribute { name: "uv".into(), domain: AttrDomain::Corner, element_count: 0 },
        ] };
        let mut write = BlendWriteData::default();
        attribute_storage_blend_write_prepare(&storage, true,
            |d| if d == AttrDomain::Point { 8 } else { 0 }, &mut write);
        assert_eq!(write.prepared.len(), 1);
        assert_eq!(write.prepared[0].element_count, 8);
    }
}
