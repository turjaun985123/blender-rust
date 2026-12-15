//! Shared declarations between interface_region_*.cc files:
//! forward-declared stand-in types and the popup-menu hash plus
//! temporary-region function signatures.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/regions/interface_regions_intern.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// Forward declarations (stand-ins; full types live in their own files).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ARegionRef(pub usize);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BContextRef(pub usize);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BScreenRef(pub usize);

/// `popup_menu_hash` declaration: deterministic string hash used to
/// identify popup menus. FNV-1a over the bytes (stand-in algorithm;
/// callers only need stability within a session).
pub fn popup_menu_hash(s: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for b in s.bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

/// Signatures from interface_regions.cc, as function-pointer types.
pub type RegionTempAddFn = fn(BScreenRef) -> ARegionRef;
pub type RegionTempRemoveFn = fn(BContextRef, BScreenRef, ARegionRef);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_stable_and_distinct() {
        assert_eq!(popup_menu_hash("VIEW3D_MT_mesh_add"), popup_menu_hash("VIEW3D_MT_mesh_add"));
        assert_ne!(popup_menu_hash("a"), popup_menu_hash("b"));
        assert_eq!(popup_menu_hash(""), 0x811c_9dc5);
    }
}
