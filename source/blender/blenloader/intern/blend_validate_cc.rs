//! Implementation of the `Main` validation passes declared in
//! `BLO_blend_validate.hh`, over stand-in DNA (names/indices, not pointers).
//! Logic mirrors upstream: library membership, shape-key owners, and the
//! embedded-ID flags. Splitting/joining Main, locking, reopening library
//! files and ID deletion are seams supplied by the caller.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/blend_validate.cc";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written-partial: Main split/join, locking, library file reopening and ID deletion are caller seams";

pub const ID_FLAG_EMBEDDED_DATA: i32 = 1 << 8;
pub const ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE: i32 = 1 << 9;
pub const LOG_NAME: &str = "blend.validate";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id {
    pub name: String,
    pub lib: Option<usize>,
    pub flag: i32,
    pub is_override_library: bool,
    pub embedded: Vec<Id>,
}
impl Id {
    pub fn is_linked(&self) -> bool { self.lib.is_some() }
    pub fn id_type(&self) -> &str { self.name.get(..2).unwrap_or("") }
    pub fn bare_name(&self) -> &str { self.name.get(2..).unwrap_or("") }
}
#[derive(Clone, Debug, Default)]
pub struct Library { pub name: String, pub filepath: String, pub filepath_abs: String }
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub ids: Vec<Id>,
    pub libraries: Vec<Library>,
    /// After split: one entry per library database.
    pub split_mains: Vec<SplitMain>,
    pub shapekeys: Vec<ShapeKey>,
    /// (owner, key) pairs for ID types supporting shape keys.
    pub shapekey_owners: Vec<(String, String)>,
    pub locked: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SplitMain { pub curlib: Option<usize>, pub ids: Vec<Id> }
#[derive(Clone, Debug, Default)]
pub struct ShapeKey { pub name: String, pub from: Option<String> }

#[derive(Clone, Debug, Default)]
pub struct ReportList { pub errors: Vec<String>, pub log_errors: Vec<String> }
impl ReportList {
    fn error(&mut self, m: String) { self.errors.push(m); }
}

/// Validate library membership. `open_library` stands in for
/// `BLO_blendhandle_from_file` + name listing: given a library and an ID
/// type, the bare names present in that file, or `None` if not found.
pub fn blo_main_validate_libraries(
    bmain: &Main, reports: &mut ReportList,
    open_library: &dyn Fn(&Library, &str) -> Option<Vec<String>>,
) -> bool {
    let mut is_valid = true;
    // Local database must contain no linked IDs.
    for id in &bmain.ids {
        if let Some(lib) = id.lib {
            is_valid = false;
            let path = bmain.libraries.get(lib).map(|l| l.filepath.as_str()).unwrap_or("");
            reports.error(format!(
                "ID {} is in local database while being linked from library {path}!", id.name));
        }
    }
    for split in &bmain.split_mains {
        let Some(curlib) = split.curlib.and_then(|i| bmain.libraries.get(i)) else {
            reports.error("Library database with null library data-block pointer!".into());
            continue;
        };
        // One name-list fetch per ID type present, as upstream.
        let mut types: Vec<&str> = Vec::new();
        for id in &split.ids {
            if !types.contains(&id.id_type()) { types.push(id.id_type()); }
        }
        for ty in types {
            if ty == "LI" {
                is_valid = false;
                reports.error(format!(
                    "Library ID in library {}, this should not happen!", curlib.filepath));
                continue;
            }
            let Some(names) = open_library(curlib, ty) else {
                reports.error(format!(
                    "Library ID {} not found at expected path {}!",
                    curlib.name, curlib.filepath_abs));
                break;
            };
            for id in split.ids.iter().filter(|i| i.id_type() == ty) {
                if !id.is_linked() {
                    is_valid = false;
                    reports.error(format!(
                        "ID {} has null lib pointer while being in library {}!",
                        id.name, curlib.filepath));
                } else if id.lib != split.curlib {
                    is_valid = false;
                    reports.error(format!("ID {} has mismatched lib pointer!", id.name));
                } else if !names.iter().any(|n| n == id.bare_name()) {
                    is_valid = false;
                    reports.error(format!(
                        "ID {} not found in library {} anymore!", id.name, curlib.filepath));
                }
            }
        }
    }
    is_valid
}

/// Fix shape-key `from` owners; delete keys with no owner.
/// Returns (valid, names of deleted keys) — deletion itself is the seam.
pub fn blo_main_validate_shapekeys(
    bmain: &mut Main, reports: &mut ReportList,
) -> (bool, Vec<String>) {
    let mut is_valid = true;
    for (owner, key_name) in bmain.shapekey_owners.clone() {
        // Linked owners are assumed valid.
        if bmain.ids.iter().any(|i| i.name == owner && i.is_linked()) { continue; }
        if let Some(key) = bmain.shapekeys.iter_mut().find(|k| k.name == key_name) {
            if key.from.as_deref() != Some(owner.as_str()) {
                is_valid = false;
                reports.error(format!(
                    "ID {owner} uses shapekey {key_name}, but its 'from' pointer is invalid, fixing..."));
                key.from = Some(owner);
            }
        }
    }
    // Outside the lock upstream, because deletion locks Main itself.
    let deleted: Vec<String> = bmain.shapekeys.iter()
        .filter(|k| k.from.is_none()).map(|k| k.name.clone()).collect();
    for name in &deleted {
        is_valid = false;
        reports.error(format!(
            "ShapeKey {name} has an invalid 'from' pointer, it will be deleted"));
    }
    bmain.shapekeys.retain(|k| k.from.is_some());
    (is_valid, deleted)
}

/// Clear the lib-override embedded flag where the owner is not an override.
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

/// Embedded flag must be set on embedded IDs only, never on Main IDs.
pub fn blo_main_validate_embedded_flag(bmain: &mut Main, reports: &mut ReportList) {
    fn fix(owner: &str, id: &mut Id, reports: &mut ReportList) {
        if id.flag & ID_FLAG_EMBEDDED_DATA == 0 {
            reports.log_errors.push(format!(
                "ID {owner} has an embedded {} which is not flagged as embedded", id.id_type()));
            id.flag |= ID_FLAG_EMBEDDED_DATA;
        }
        for e in &mut id.embedded { fix(owner, e, reports); }
    }
    for id in &mut bmain.ids {
        if id.flag & ID_FLAG_EMBEDDED_DATA != 0 {
            reports.log_errors.push(format!(
                "ID {} is flagged as embedded, while existing in Main data-base", id.name));
            id.flag &= !ID_FLAG_EMBEDDED_DATA;
        }
        let owner = id.name.clone();
        for e in &mut id.embedded { fix(&owner, e, reports); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn id(name: &str, lib: Option<usize>) -> Id {
        Id { name: name.into(), lib, ..Default::default() }
    }
    #[test]
    fn library_validation_catches_stale_and_local_linked() {
        let mut m = Main::default();
        m.libraries.push(Library { name: "LILib".into(), filepath: "//lib.blend".into(),
                                   filepath_abs: "/lib.blend".into() });
        m.ids.push(id("OBLocal", Some(0)));
        m.split_mains.push(SplitMain { curlib: Some(0),
            ids: vec![id("OBCube", Some(0)), id("OBGone", Some(0)), id("OBFree", None)] });
        let mut r = ReportList::default();
        let ok = blo_main_validate_libraries(&m, &mut r,
            &|_, _| Some(vec!["Cube".to_string()]));
        assert!(!ok);
        assert_eq!(r.errors.len(), 3);
    }
    #[test]
    fn shapekey_fix_and_orphan_delete() {
        let mut m = Main::default();
        m.ids.push(id("OBCube", None));
        m.shapekey_owners.push(("OBCube".into(), "KEKey".into()));
        m.shapekeys = vec![
            ShapeKey { name: "KEKey".into(), from: None },
            ShapeKey { name: "KEOrphan".into(), from: None },
        ];
        let mut r = ReportList::default();
        let (valid, deleted) = blo_main_validate_shapekeys(&mut m, &mut r);
        assert!(!valid);
        assert_eq!(deleted, vec!["KEOrphan".to_string()]);
        assert_eq!(m.shapekeys[0].from.as_deref(), Some("OBCube"));
    }
}
