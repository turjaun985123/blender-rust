//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_addon.h` (commit 7d892b4e).
//! Add-on preference-type registry and per-user add-on list operations.
//! The global registry upstream lives in the `.cc`; here it is a
//! thread-local registry with the same find/add/remove semantics.
use std::cell::RefCell;
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_addon.h";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written-partial: RNA ExtensionRNA payload reduced to an opaque handle; registry is thread-local instead of process-global";

/// Opaque RNA extension handle (upstream `ExtensionRNA`, only present
/// when RNA types are included).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExtensionRna { pub data: usize }

/// Registered add-on preference type; `idname` matches `BAddon::module`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BAddonPrefType {
    pub idname: String, // upstream char[128]
    pub rna_ext: ExtensionRna,
}
impl BAddonPrefType {
    pub fn new(idname: impl Into<String>) -> Self {
        let mut idname = idname.into();
        idname.truncate(127);
        Self { idname, rna_ext: ExtensionRna::default() }
    }
}

/// One enabled add-on in the user preferences (DNA `bAddon`, reduced to
/// the fields this header's operations touch).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BAddon {
    pub module: String,
    pub enabled: bool,
}

thread_local! {
    static PREF_TYPES: RefCell<Vec<BAddonPrefType>> = const { RefCell::new(Vec::new()) };
}

/// Find a registered pref type by idname; `quiet` suppresses the
/// upstream "not found" report (no observable effect here).
pub fn bke_addon_pref_type_find(idname: &str, _quiet: bool) -> Option<BAddonPrefType> {
    PREF_TYPES.with(|r| r.borrow().iter().find(|t| t.idname == idname).cloned())
}
pub fn bke_addon_pref_type_add(apt: BAddonPrefType) {
    PREF_TYPES.with(|r| {
        let mut r = r.borrow_mut();
        if let Some(slot) = r.iter_mut().find(|t| t.idname == apt.idname) { *slot = apt; }
        else { r.push(apt); }
    });
}
pub fn bke_addon_pref_type_remove(apt: &BAddonPrefType) {
    PREF_TYPES.with(|r| r.borrow_mut().retain(|t| t.idname != apt.idname));
}
pub fn bke_addon_pref_type_init() { PREF_TYPES.with(|r| r.borrow_mut().clear()); }
pub fn bke_addon_pref_type_free() { PREF_TYPES.with(|r| r.borrow_mut().clear()); }

pub fn bke_addon_new() -> BAddon { BAddon::default() }
pub fn bke_addon_find<'a>(addon_list: &'a [BAddon], module: &str) -> Option<&'a BAddon> {
    addon_list.iter().find(|a| a.module == module)
}
/// Find or append an add-on entry for `module`, returning its index.
pub fn bke_addon_ensure(addon_list: &mut Vec<BAddon>, module: &str) -> usize {
    if let Some(i) = addon_list.iter().position(|a| a.module == module) { return i; }
    addon_list.push(BAddon { module: module.to_owned(), enabled: false });
    addon_list.len() - 1
}
/// Remove the entry for `module`; returns whether one was present.
pub fn bke_addon_remove_safe(addon_list: &mut Vec<BAddon>, module: &str) -> bool {
    if let Some(i) = addon_list.iter().position(|a| a.module == module) {
        addon_list.remove(i); true
    } else { false }
}
pub fn bke_addon_free(_addon: BAddon) {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_and_list() {
        bke_addon_pref_type_init();
        bke_addon_pref_type_add(BAddonPrefType::new("my_addon"));
        assert!(bke_addon_pref_type_find("my_addon", true).is_some());
        assert!(bke_addon_pref_type_find("nope", true).is_none());
        let apt = bke_addon_pref_type_find("my_addon", false).unwrap();
        bke_addon_pref_type_remove(&apt);
        assert!(bke_addon_pref_type_find("my_addon", true).is_none());
        let mut list = Vec::new();
        let i = bke_addon_ensure(&mut list, "mod_a");
        assert_eq!(bke_addon_ensure(&mut list, "mod_a"), i);
        assert!(bke_addon_find(&list, "mod_a").is_some());
        assert!(bke_addon_remove_safe(&mut list, "mod_a"));
        assert!(!bke_addon_remove_safe(&mut list, "mod_a"));
    }
}
