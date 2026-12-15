//! Equality and hashing for asset library references.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_library_reference.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_library_reference.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 33;

/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
pub const ASSET_LIBRARY_CUSTOM: i32 = 100;
#[derive(Clone, Copy, Debug)]
pub struct AssetLibraryReference { pub ty: i32, pub custom_library_index: i32 }
impl PartialEq for AssetLibraryReference {
    fn eq(&self, other: &Self) -> bool {
        self.ty == other.ty
            && (self.ty != ASSET_LIBRARY_CUSTOM
                || self.custom_library_index == other.custom_library_index)
    }
}
impl Eq for AssetLibraryReference {}
impl Hash for AssetLibraryReference {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.ty.hash(state);
        self.custom_library_index.hash(state);
    }
}
pub fn default_hash(value: &AssetLibraryReference) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test] fn equality_ignores_index_for_predefined() {
        let a = AssetLibraryReference { ty: 2, custom_library_index: -1 };
        let b = AssetLibraryReference { ty: 2, custom_library_index: 7 };
        assert_eq!(a, b);
        let c = AssetLibraryReference { ty: ASSET_LIBRARY_CUSTOM, custom_library_index: 1 };
        let d = AssetLibraryReference { ty: ASSET_LIBRARY_CUSTOM, custom_library_index: 2 };
        assert_ne!(c, d);
        let mut set = HashSet::new();
        set.insert(c);
        assert!(set.contains(&c));
    }
}
