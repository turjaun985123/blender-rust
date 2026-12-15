// Rust port of upstream Blender file `source/blender/blenkernel/intern/addon.cc`.
// Upstream commit: 7d892b4e. Status: written (written, unverified).
// Add-on entries (module name + optional ID-property bag) and the global
// registry of add-on preference types, keyed by idname. The C version keeps
// the registry in a file-static hash table; here it is a `OnceLock<Mutex<_>>`
// with the same init/add/find/remove/free lifecycle. ID properties are a
// small owned tree instead of the DNA `IDProperty` graph.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/addon.cc";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written";

/// Minimal owned stand-in for an `IDProperty` group attached to an add-on.
#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    Group(Vec<(String, IdPropertyValue)>),
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
}

impl Default for IdPropertyValue {
    fn default() -> Self {
        Self::Group(Vec::new())
    }
}

/// `bAddon`: one enabled add-on, identified by its Python module name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BAddon {
    pub module: String,
    pub prop: Option<IdPropertyValue>,
}

impl BAddon {
    pub fn new() -> Self {
        Self::default()
    }
}

/// `BKE_addon_new`.
pub fn addon_new() -> BAddon {
    BAddon::new()
}

/// `BKE_addon_find`: first entry whose module matches exactly.
pub fn addon_find<'a>(addon_list: &'a [BAddon], module: &str) -> Option<&'a BAddon> {
    addon_list.iter().find(|addon| addon.module == module)
}

pub fn addon_find_mut<'a>(addon_list: &'a mut [BAddon], module: &str) -> Option<&'a mut BAddon> {
    addon_list.iter_mut().find(|addon| addon.module == module)
}

/// `BKE_addon_ensure`: return the existing entry or append a fresh one.
/// Returns the index, since the list owns the entries.
pub fn addon_ensure(addon_list: &mut Vec<BAddon>, module: &str) -> usize {
    if let Some(index) = addon_list.iter().position(|addon| addon.module == module) {
        return index;
    }
    let mut addon = addon_new();
    addon.module = module.to_owned();
    addon_list.push(addon);
    addon_list.len() - 1
}

/// `BKE_addon_remove_safe`: remove and free if present; reports whether
/// anything was removed.
pub fn addon_remove_safe(addon_list: &mut Vec<BAddon>, module: &str) -> bool {
    match addon_list.iter().position(|addon| addon.module == module) {
        Some(index) => {
            let addon = addon_list.remove(index);
            addon_free(addon);
            true
        }
        None => false,
    }
}

/// `BKE_addon_free`: dropping the value frees its property tree.
pub fn addon_free(addon: BAddon) {
    drop(addon);
}

/// `bAddonPrefType`: registered preference-panel type for an add-on.
/// Upstream this wraps an RNA struct; only the registry key and a display
/// name are modelled here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BAddonPrefType {
    pub idname: String,
    pub name: String,
}

impl BAddonPrefType {
    pub fn new(idname: impl Into<String>, name: impl Into<String>) -> Self {
        Self { idname: idname.into(), name: name.into() }
    }
}

/// The preference-type registry (`global_addonpreftype_hash` upstream).
/// `None` until [`addon_pref_type_init`], mirroring the null hash pointer.
#[derive(Default)]
pub struct AddonPrefTypeRegistry {
    types: Option<HashMap<String, BAddonPrefType>>,
    /// Warnings that upstream sends to the `addon` log; kept for inspection.
    pub warnings: Vec<String>,
}

impl AddonPrefTypeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// `BKE_addon_pref_type_init`. Upstream asserts the hash does not exist.
    pub fn init(&mut self) {
        assert!(self.types.is_none(), "addon pref types already initialized");
        self.types = Some(HashMap::new());
    }

    pub fn is_initialized(&self) -> bool {
        self.types.is_some()
    }

    /// `BKE_addon_pref_type_find`. Empty idnames never match; unknown ones
    /// warn unless `quiet`.
    pub fn find(&mut self, idname: &str, quiet: bool) -> Option<&BAddonPrefType> {
        if idname.is_empty() {
            if !quiet {
                self.warnings.push("search for empty addon-pref".to_owned());
            }
            return None;
        }
        let found = self.types.as_ref().and_then(|types| types.get(idname));
        if found.is_none() && !quiet {
            self.warnings.push(format!("search for unknown addon-pref '{idname}'"));
        }
        // Re-borrow after the possible warning push above.
        self.types.as_ref().and_then(|types| types.get(idname))
    }

    /// `BKE_addon_pref_type_add`. Inserting over an existing idname replaces
    /// it (the upstream hash insert behaves the same way for the value).
    pub fn add(&mut self, apt: BAddonPrefType) {
        let types = self.types.as_mut().expect("addon pref types not initialized");
        types.insert(apt.idname.clone(), apt);
    }

    /// `BKE_addon_pref_type_remove`: removes and frees the registered type
    /// with the same idname, if any.
    pub fn remove(&mut self, apt: &BAddonPrefType) -> bool {
        match self.types.as_mut() {
            Some(types) => types.remove(&apt.idname).is_some(),
            None => false,
        }
    }

    /// `BKE_addon_pref_type_free`: frees every registered type and returns
    /// the registry to its uninitialized state.
    pub fn free(&mut self) {
        self.types = None;
    }

    pub fn len(&self) -> usize {
        self.types.as_ref().map_or(0, HashMap::len)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn global_registry() -> &'static Mutex<AddonPrefTypeRegistry> {
    static REGISTRY: OnceLock<Mutex<AddonPrefTypeRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(AddonPrefTypeRegistry::new()))
}

/// `BKE_addon_pref_type_init` on the global registry.
pub fn addon_pref_type_init() {
    global_registry().lock().expect("registry lock").init();
}

/// `BKE_addon_pref_type_free` on the global registry.
pub fn addon_pref_type_free() {
    global_registry().lock().expect("registry lock").free();
}

/// `BKE_addon_pref_type_add` on the global registry.
pub fn addon_pref_type_add(apt: BAddonPrefType) {
    global_registry().lock().expect("registry lock").add(apt);
}

/// `BKE_addon_pref_type_remove` on the global registry.
pub fn addon_pref_type_remove(apt: &BAddonPrefType) -> bool {
    global_registry().lock().expect("registry lock").remove(apt)
}

/// `BKE_addon_pref_type_find` on the global registry. Returns a clone
/// because the registry sits behind a lock.
pub fn addon_pref_type_find(idname: &str, quiet: bool) -> Option<BAddonPrefType> {
    global_registry().lock().expect("registry lock").find(idname, quiet).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_is_idempotent_and_remove_reports() {
        let mut list = Vec::new();
        let first = addon_ensure(&mut list, "io_scene_gltf2");
        let again = addon_ensure(&mut list, "io_scene_gltf2");
        assert_eq!(first, again);
        assert_eq!(list.len(), 1);
        assert!(addon_find(&list, "io_scene_gltf2").is_some());
        assert!(addon_remove_safe(&mut list, "io_scene_gltf2"));
        assert!(!addon_remove_safe(&mut list, "io_scene_gltf2"));
        assert!(list.is_empty());
    }

    #[test]
    fn registry_lifecycle_and_warnings() {
        let mut registry = AddonPrefTypeRegistry::new();
        registry.init();
        registry.add(BAddonPrefType::new("cycles", "Cycles"));
        assert_eq!(registry.find("cycles", false).map(|t| t.name.as_str()), Some("Cycles"));
        assert!(registry.find("nope", false).is_none());
        assert!(registry.find("", false).is_none());
        assert!(registry.find("nope", true).is_none());
        assert_eq!(registry.warnings.len(), 2);
        let cycles = BAddonPrefType::new("cycles", "Cycles");
        assert!(registry.remove(&cycles));
        assert!(!registry.remove(&cycles));
        registry.free();
        assert!(!registry.is_initialized());
        registry.init(); // Re-init after free is the upstream contract.
        assert!(registry.is_empty());
    }
}
