//! Rust port of upstream Blender `source/blender/blenkernel/intern/asset.cc`.
//!
//! Upstream commit: 7d892b4e. Asset metadata: catalog id + simple name,
//! author/description/copyright/license strings, an ordered tag list with a
//! cached count and active index, and a property group. Tag add uniquifies
//! with `.001`-style suffixes (upstream `BLI_uniquename`), ensure is
//! find-or-add (empty name rejected), catalog set trims and truncates the
//! simple name.
//!
//! Omissions (written-partial): .blend serialization is represented as a
//! plain field snapshot ([`AssetMetaData::write_snapshot`] /
//! [`AssetMetaData::read_snapshot`]) rather than the BLO writer/reader;
//! IDProperty is a typed value map instead of the full IDP tree; preview
//! lookup from the owner ID (`BKE_previewimg_id_get`) is not ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/asset.cc";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written-partial";

use std::collections::BTreeMap;

/// Fixed-size name fields upstream (`AssetTag::name`, catalog simple name).
pub const ASSET_TAG_NAME_MAX: usize = 64;
pub const CATALOG_SIMPLE_NAME_MAX: usize = 64;

fn truncate_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

/// Minimal IDProperty value (upstream stores a full property tree).
#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetTag {
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetLibraryReference {
    /// Upstream `AssetLibraryType` (0 = local/default).
    pub library_type: i32,
    pub custom_library_index: i32,
}

pub fn bke_asset_library_reference_init_default() -> AssetLibraryReference {
    AssetLibraryReference::default()
}

#[derive(Clone, Debug, Default)]
pub struct AssetMetaData {
    pub catalog_id: [u8; 16],
    pub catalog_simple_name: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub copyright: Option<String>,
    pub license: Option<String>,
    pub tags: Vec<AssetTag>,
    pub active_tag: i32,
    pub flag: i32,
    pub preferred_import_method: i32,
    /// Property group; `None` until first ensure (upstream lazy creation).
    pub properties: Option<BTreeMap<String, IdPropertyValue>>,
}

impl AssetMetaData {
    pub fn new() -> Self {
        Self::default()
    }
    /// Cached tag count; upstream keeps `tot_tags` in sync as an invariant.
    pub fn tot_tags(&self) -> usize {
        self.tags.len()
    }

    fn tag_add_raw(&mut self, name: &str) -> usize {
        self.tags.push(AssetTag { name: truncate_utf8(name, ASSET_TAG_NAME_MAX - 1) });
        self.tags.len() - 1
    }

    /// Upstream `BKE_asset_metadata_tag_add`: always adds, uniquifying the
    /// name against existing tags with a `.NNN` suffix. Returns the index.
    pub fn tag_add(&mut self, name: &str) -> usize {
        let idx = self.tag_add_raw(name);
        let base = self.tags[idx].name.clone();
        if self.tags[..idx].iter().any(|t| t.name == base) {
            for n in 1..1000 {
                let candidate = truncate_utf8(&format!("{base}.{n:03}"), ASSET_TAG_NAME_MAX - 1);
                if !self.tags[..idx].iter().any(|t| t.name == candidate) {
                    self.tags[idx].name = candidate;
                    break;
                }
            }
        }
        idx
    }

    /// Upstream `BKE_asset_metadata_tag_ensure`: `(index, is_new)`, or `None`
    /// for an empty name.
    pub fn tag_ensure(&mut self, name: &str) -> Option<(usize, bool)> {
        if name.is_empty() {
            return None;
        }
        if let Some(i) = self.tags.iter().position(|t| t.name == name) {
            return Some((i, false));
        }
        Some((self.tag_add_raw(name), true))
    }

    pub fn tag_remove(&mut self, index: usize) -> bool {
        if index >= self.tags.len() {
            return false;
        }
        self.tags.remove(index);
        true
    }

    pub fn catalog_id_clear(&mut self) {
        self.catalog_id = [0; 16];
        self.catalog_simple_name.clear();
    }

    pub fn catalog_id_set(&mut self, catalog_id: [u8; 16], catalog_simple_name: &str) {
        self.catalog_id = catalog_id;
        self.catalog_simple_name =
            truncate_utf8(catalog_simple_name.trim(), CATALOG_SIMPLE_NAME_MAX - 1);
    }

    /// Upstream `BKE_asset_metadata_idprop_ensure`: creates the group on
    /// first use and replaces any existing property of the same name.
    pub fn idprop_ensure(&mut self, name: &str, value: IdPropertyValue) {
        self.properties.get_or_insert_with(BTreeMap::new).insert(name.to_string(), value);
    }

    pub fn idprop_find(&self, name: &str) -> Option<&IdPropertyValue> {
        self.properties.as_ref()?.get(name)
    }

    /// Field snapshot standing in for `BKE_asset_metadata_write` order:
    /// struct fields, properties, strings, then tags.
    pub fn write_snapshot(&self) -> AssetMetaData {
        self.clone()
    }
    /// Standing in for `BKE_asset_metadata_read` (local type info cleared).
    pub fn read_snapshot(&mut self, snapshot: AssetMetaData) {
        *self = snapshot;
    }
}

pub fn bke_asset_metadata_create() -> Box<AssetMetaData> {
    Box::new(AssetMetaData::new())
}
pub fn bke_asset_metadata_free(asset_data: &mut Option<Box<AssetMetaData>>) {
    *asset_data = None;
}
pub fn bke_asset_metadata_copy(source: &AssetMetaData) -> Box<AssetMetaData> {
    Box::new(source.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tags_uniquify_and_ensure() {
        let mut m = AssetMetaData::new();
        assert_eq!(m.tag_ensure(""), None);
        assert_eq!(m.tag_ensure("hero"), Some((0, true)));
        assert_eq!(m.tag_ensure("hero"), Some((0, false)));
        let dup = m.tag_add("hero");
        assert_eq!(m.tags[dup].name, "hero.001");
        assert_eq!(m.tot_tags(), 2);
        assert!(m.tag_remove(dup));
        assert_eq!(m.tot_tags(), 1);
    }
    #[test]
    fn catalog_and_props() {
        let mut m = AssetMetaData::new();
        m.catalog_id_set([7; 16], "  Characters/Hero  ");
        assert_eq!(m.catalog_simple_name, "Characters/Hero");
        m.catalog_id_clear();
        assert_eq!(m.catalog_id, [0; 16]);
        assert!(m.idprop_find("x").is_none());
        m.idprop_ensure("x", IdPropertyValue::Int(3));
        m.idprop_ensure("x", IdPropertyValue::Int(4));
        assert_eq!(m.idprop_find("x"), Some(&IdPropertyValue::Int(4)));
        let mut slot = Some(bke_asset_metadata_create());
        bke_asset_metadata_free(&mut slot);
        assert!(slot.is_none());
    }
}
