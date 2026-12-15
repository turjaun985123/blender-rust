//! Validation of a `Main` database during `.blend` read/write.
//! Stand-in DNA: IDs are identified by name/library index, not pointers.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader/BLO_blend_validate.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";

pub const ID_FLAG_EMBEDDED_DATA: i32 = 1 << 8;
pub const ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE: i32 = 1 << 9;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id {
    pub name: String, // includes 2-char type prefix, e.g. "OBCube"
    pub lib: Option<usize>,
    pub flag: i32,
    pub is_override_library: bool,
    pub embedded: Vec<Id>,
}
impl Id {
    pub fn is_linked(&self) -> bool { self.lib.is_some() }
    pub fn id_type(&self) -> &str { self.name.get(..2).unwrap_or("") }
}
#[derive(Clone, Debug, Default)]
pub struct Library { pub name: String, pub filepath: String, pub filepath_abs: String }
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub ids: Vec<Id>,
    pub libraries: Vec<Library>,
    /// Split library databases: (library index, its IDs); `None` = null curlib.
    pub split_mains: Vec<(Option<usize>, Vec<Id>)>,
    /// Shape keys: (key name, owner name if `from` is set).
    pub shapekeys: Vec<(String, Option<String>)>,
    /// (owner ID name, shape-key name) for IDs supporting shape keys.
    pub shapekey_owners: Vec<(String, String)>,
}
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub errors: Vec<String> }
impl ReportList {
    pub fn error(&mut self, msg: String) { self.errors.push(msg); }
}

/// Check (do not fix) linked IDs point at the right library. `library_names`
/// supplies datablock names (without prefix) present in a library file,
/// standing in for reopening it via a blend handle; `None` = file not found.
pub fn blo_main_validate_libraries(
    bmain: &Main, reports: &mut ReportList,
    library_names: &dyn Fn(&Library, &str) -> Option<Vec<String>>,
) -> bool {
    let mut valid = true;
    for id in &bmain.ids {
        if let Some(lib) = id.lib {
            valid = false;
            let path = bmain.libraries.get(lib).map(|l| l.filepath.as_str()).unwrap_or("?");
            reports.error(format!("ID {} is in local database while being linked from library {}!", id.name, path));
        }
    }
    for (curlib_idx, ids) in &bmain.split_mains {
        let Some(curlib) = curlib_idx.and_then(|i| bmain.libraries.get(i)) else {
            reports.error("Library database with null library data-block pointer!".into());
            continue;
        };
        // Group by type so each type's name list is fetched once, as upstream.
        let mut types: Vec<&str> = Vec::new();
        for id in ids { if !types.contains(&id.id_type()) { types.push(id.id_type()); } }
        for ty in types {
            if ty == "LI" {
                valid = false;
                reports.error(format!("Library ID in library {}, this should not happen!", curlib.filepath));
                continue;
            }
            let Some(names) = library_names(curlib, ty) else {
                reports.error(format!("Library ID {} not found at expected path {}!", curlib.name, curlib.filepath_abs));
                break;
            };
            for id in ids.iter().filter(|i| i.id_type() == ty) {
                if !id.is_linked() {
                    valid = false;
                    reports.error(format!("ID {} has null lib pointer while being in library {}!", id.name, curlib.filepath));
                } else if id.lib != *curlib_idx {
                    valid = false;
                    reports.error(format!("ID {} has mismatched lib pointer!", id.name));
                } else if !names.iter().any(|n| Some(n.as_str()) == id.name.get(2..)) {
                    valid = false;
                    reports.error(format!("ID {} not found in library {} anymore!", id.name, curlib.filepath));
                }
            }
        }
    }
    valid
}

/// Check and fix shape-key `from` owners; orphan keys are removed.
pub fn blo_main_validate_shapekeys(bmain: &mut Main, reports: &mut ReportList) -> bool {
    let mut valid = true;
    for (owner, key) in bmain.shapekey_owners.clone() {
        let owner_linked = bmain.ids.iter().any(|i| i.name == owner && i.is_linked());
        if owner_linked { continue; } // assume library data is valid
        if let Some((_, from)) = bmain.shapekeys.iter_mut().find(|(n, _)| *n == key) {
            if from.as_deref() != Some(owner.as_str()) {
                valid = false;
                reports.error(format!("ID {owner} uses shapekey {key}, but its 'from' pointer is invalid, fixing..."));
                *from = Some(owner);
            }
        }
    }
    let orphans: Vec<String> = bmain.shapekeys.iter()
        .filter(|(_, from)| from.is_none()).map(|(n, _)| n.clone()).collect();
    for name in &orphans {
        valid = false;
        reports.error(format!("ShapeKey {name} has an invalid 'from' pointer, it will be deleted"));
    }
    bmain.shapekeys.retain(|(_, from)| from.is_some());
    valid
}

pub fn blo_main_validate_embedded_liboverrides(bmain: &mut Main, _reports: &mut ReportList) {
    fn clear(id: &mut Id) {
        id.flag &= !ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE;
        for e in &mut id.embedded { clear(e); }
    }
    for id in &mut bmain.ids {
        if !id.is_override_library {
            for e in &mut id.embedded { clear(e); }
        }
    }
}

pub fn blo_main_validate_embedded_flag(bmain: &mut Main, reports: &mut ReportList) {
    fn fix(owner: &str, id: &mut Id, reports: &mut ReportList) {
        if id.flag & ID_FLAG_EMBEDDED_DATA == 0 {
            reports.error(format!("ID {owner} has an embedded {} which is not flagged as embedded", id.id_type()));
            id.flag |= ID_FLAG_EMBEDDED_DATA;
        }
        for e in &mut id.embedded { fix(owner, e, reports); }
    }
    for id in &mut bmain.ids {
        if id.flag & ID_FLAG_EMBEDDED_DATA != 0 {
            reports.error(format!("ID {} is flagged as embedded, while existing in Main data-base", id.name));
            id.flag &= !ID_FLAG_EMBEDDED_DATA;
        }
        let owner = id.name.clone();
        for e in &mut id.embedded { fix(&owner, e, reports); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_flag_fixed_both_ways() {
        let mut m = Main::default();
        m.ids.push(Id { name: "OBCube".into(), flag: ID_FLAG_EMBEDDED_DATA,
            embedded: vec![Id { name: "NTNode".into(), ..Default::default() }], ..Default::default() });
        let mut r = ReportList::default();
        blo_main_validate_embedded_flag(&mut m, &mut r);
        assert_eq!(m.ids[0].flag & ID_FLAG_EMBEDDED_DATA, 0);
        assert_ne!(m.ids[0].embedded[0].flag & ID_FLAG_EMBEDDED_DATA, 0);
        assert_eq!(r.errors.len(), 2);
    }
}
