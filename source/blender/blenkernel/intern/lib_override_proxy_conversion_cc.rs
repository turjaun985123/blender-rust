//! Conversion of legacy proxy objects into library overrides, run while
//! reading blend files that still contain proxies.
//!
//! Self-contained graph model: objects carry `proxy` / `proxy_group` /
//! `instance_collection` slots; the actual override-hierarchy creation
//! and scene-collection removal are caller hooks recorded in the report.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/lib_override_proxy_conversion.cc";
pub const ORIGINAL_LINES: usize = 172;
pub const STATUS: &str = "written-partial: BKE_lib_override_library_create hierarchy creation, depsgraph tagging, scene collection removal and CLG logging are caller hooks/report events; proxy slots are explicit graph fields";

// Constants verified against DNA_ID.h.
pub const ID_TAG_EXTERN: i32 = 1 << 0;
pub const ID_TAG_MISSING: i32 = 1 << 3;
pub const ID_TAG_DOIT: i32 = 1 << 31;
pub const ID_FLAG_EMBEDDED_DATA: i32 = 1 << 10;
pub const LIBOVERRIDE_FLAG_SYSTEM_DEFINED: u32 = 1 << 1;
pub const IDTYPE_FLAGS_NO_LIBLINKING: u32 = 1 << 1;

pub const fn id_code(a: u8, b: u8) -> i16 {
    (a as i16) | ((b as i16) << 8)
}
pub const ID_OB: i16 = id_code(b'O', b'B');
pub const ID_GR: i16 = id_code(b'G', b'R');
pub const ID_SCE: i16 = id_code(b'S', b'C');

pub type IdIndex = usize;

#[derive(Clone, Debug, Default)]
pub struct OverrideLibrary {
    pub reference: Option<IdIndex>,
    pub hierarchy_root: Option<IdIndex>,
    pub flag: u32,
}

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String,
    pub code: i16,
    pub lib: Option<IdIndex>,
    pub lib_filepath: String,
    pub users: i32,
    pub tag: i32,
    pub flag: i32,
    pub type_flags: u32,
    pub newid: Option<IdIndex>,
    pub override_library: Option<OverrideLibrary>,
    // Object-only slots (deprecated proxy data).
    pub proxy: Option<IdIndex>,
    pub proxy_group: Option<IdIndex>,
    pub proxy_from: Option<IdIndex>,
    pub instance_collection: Option<IdIndex>,
    /// Objects contained in this scene (scene IDs only).
    pub scene_objects: Vec<IdIndex>,
}

impl Id {
    pub fn new(code: i16, name: &str) -> Self {
        Self {
            name: name.to_string(),
            code,
            lib: None,
            lib_filepath: String::new(),
            users: 0,
            tag: 0,
            flag: 0,
            type_flags: 0,
            newid: None,
            override_library: None,
            proxy: None,
            proxy_group: None,
            proxy_from: None,
            instance_collection: None,
            scene_objects: Vec::new(),
        }
    }
    pub fn is_linked(&self) -> bool {
        self.lib.is_some()
    }
    pub fn is_missing(&self) -> bool {
        self.tag & ID_TAG_MISSING != 0
    }
}

#[derive(Default, Clone, Debug)]
pub struct Main {
    pub ids: Vec<Id>,
}

impl Main {
    pub fn add(&mut self, id: Id) -> IdIndex {
        self.ids.push(id);
        self.ids.len() - 1
    }
    pub fn scenes(&self) -> Vec<IdIndex> {
        self.ids
            .iter()
            .enumerate()
            .filter(|(_, id)| id.code == ID_SCE)
            .map(|(i, _)| i)
            .collect()
    }
    pub fn objects(&self) -> Vec<IdIndex> {
        self.ids
            .iter()
            .enumerate()
            .filter(|(_, id)| id.code == ID_OB)
            .map(|(i, _)| i)
            .collect()
    }
}

/// `ID_IS_OVERRIDABLE_LIBRARY_HIERARCHY`.
pub fn is_overridable_library_hierarchy(main: &Main, id: IdIndex) -> bool {
    let item = &main.ids[id];
    item.is_linked()
        && !item.is_missing()
        && item.flag & ID_FLAG_EMBEDDED_DATA == 0
        && item.type_flags & IDTYPE_FLAGS_NO_LIBLINKING == 0
        && item.code != ID_SCE
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendFileReadReport {
    pub proxies_to_lib_overrides_success: usize,
    pub proxies_to_lib_overrides_failures: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConversionReport {
    pub deg_tagged: Vec<IdIndex>,
    pub removed_instance_empties: Vec<IdIndex>,
    pub warnings: Vec<String>,
    /// (root, instance hint) pairs handed to override creation.
    pub create_calls: Vec<(IdIndex, IdIndex)>,
}

fn id_us_min(main: &mut Main, id: Option<IdIndex>) {
    if let Some(i) = id {
        main.ids[i].users -= 1;
    }
}

/// Initialise override data on `local` pointing at `reference`
/// (system-defined until the caller clears the flag, as upstream does).
pub fn lib_override_library_init(main: &mut Main, local: IdIndex, reference: IdIndex) {
    main.ids[local].override_library = Some(OverrideLibrary {
        reference: Some(reference),
        hierarchy_root: None,
        flag: LIBOVERRIDE_FLAG_SYSTEM_DEFINED,
    });
}

/// Convert one proxy object. `create_override` stands in for
/// `BKE_lib_override_library_create` and receives
/// `(root, root_reference, instance_hint)`.
pub fn lib_override_library_proxy_convert<F>(
    main: &mut Main,
    ob_proxy: IdIndex,
    report: &mut ConversionReport,
    create_override: &mut F,
) -> bool
where
    F: FnMut(&mut Main, IdIndex, IdIndex, IdIndex) -> bool,
{
    let ob_proxy_group = main.ids[ob_proxy].proxy_group;
    let instancing = ob_proxy_group
        .is_some_and(|g| main.ids[g].instance_collection.is_some());
    let (id_root, id_instance_hint) = if instancing {
        let group = ob_proxy_group.unwrap();
        (main.ids[group].instance_collection.unwrap(), group)
    } else {
        match main.ids[ob_proxy].proxy {
            Some(proxy) => (proxy, ob_proxy),
            None => return false,
        }
    };

    if !is_overridable_library_hierarchy(main, id_root) {
        // e.g. a local instance collection: drop the proxy data entirely.
        if let Some(proxy) = main.ids[ob_proxy].proxy {
            main.ids[proxy].proxy_from = None;
        }
        let proxy = main.ids[ob_proxy].proxy;
        id_us_min(main, proxy);
        main.ids[ob_proxy].proxy = None;
        main.ids[ob_proxy].proxy_group = None;
        return false;
    }

    // Seed the manual conversion; hierarchy creation finishes the job.
    let proxy = main.ids[ob_proxy].proxy.expect("proxy object without proxy target");
    main.ids[proxy].tag |= ID_TAG_DOIT;
    main.ids[proxy].newid = Some(ob_proxy);
    lib_override_library_init(main, ob_proxy, proxy);
    if let Some(ov) = &mut main.ids[ob_proxy].override_library {
        ov.flag &= !LIBOVERRIDE_FLAG_SYSTEM_DEFINED;
    }
    main.ids[proxy].proxy_from = None;
    main.ids[ob_proxy].proxy = None;
    main.ids[ob_proxy].proxy_group = None;
    report.deg_tagged.push(ob_proxy);

    // Tag local IDs (and IDs from the proxy's own library) so their
    // usages of linked data remap to the new overrides.
    let proxy_lib = main.ids[ob_proxy].lib;
    for id in &mut main.ids {
        if !id.is_linked() || id.lib == proxy_lib {
            id.tag |= ID_TAG_DOIT;
        }
    }
    report.create_calls.push((id_root, id_instance_hint));
    create_override(main, id_root, id_root, id_instance_hint)
}

fn proxy_convert_do<F>(
    main: &mut Main,
    scene: IdIndex,
    ob_proxy: IdIndex,
    reports: &mut BlendFileReadReport,
    report: &mut ConversionReport,
    create_override: &mut F,
) where
    F: FnMut(&mut Main, IdIndex, IdIndex, IdIndex) -> bool,
{
    let is_instancing = main.ids[ob_proxy].proxy_group.is_some();
    let group = main.ids[ob_proxy].proxy_group;
    if lib_override_library_proxy_convert(main, ob_proxy, report, create_override) {
        if is_instancing {
            // The instancing empty is replaced by an overridden collection.
            if let Some(g) = group {
                main.ids[scene].scene_objects.retain(|&o| o != g);
                report.removed_instance_empties.push(g);
            }
        }
        reports.proxies_to_lib_overrides_success += 1;
    }
}

/// Convert every proxy in every scene, then report and clean up any
/// proxies that could not be converted.
pub fn lib_override_library_main_proxy_convert<F>(
    main: &mut Main,
    reports: &mut BlendFileReadReport,
    create_override: &mut F,
) -> ConversionReport
where
    F: FnMut(&mut Main, IdIndex, IdIndex, IdIndex) -> bool,
{
    let mut report = ConversionReport::default();
    for scene in main.scenes() {
        // Instancing proxies first, then plain proxies, each scene once.
        let mut proxy_objects: Vec<IdIndex> = Vec::new();
        let mut seen: HashSet<IdIndex> = HashSet::new();
        for &object in &main.ids[scene].scene_objects.clone() {
            if main.ids[object].proxy_group.is_some() && seen.insert(object) {
                proxy_objects.push(object);
            }
        }
        for &object in &main.ids[scene].scene_objects.clone() {
            if main.ids[object].proxy.is_some()
                && main.ids[object].proxy_group.is_none()
                && seen.insert(object)
            {
                proxy_objects.push(object);
            }
        }
        for object in proxy_objects {
            proxy_convert_do(main, scene, object, reports, &mut report, create_override);
        }
    }
    // Anything still holding proxy data failed to convert.
    for object in main.objects() {
        if main.ids[object].proxy_group.is_some() || main.ids[object].proxy.is_some() {
            if main.ids[object].is_linked() {
                report.warnings.push(format!(
                    "linked proxy object '{}' from '{}' failed to convert",
                    main.ids[object].name, main.ids[object].lib_filepath
                ));
            } else {
                report.warnings.push(format!(
                    "proxy object '{}' failed to convert",
                    main.ids[object].name
                ));
            }
            reports.proxies_to_lib_overrides_failures += 1;
            if let Some(proxy) = main.ids[object].proxy {
                main.ids[proxy].proxy_from = None;
            }
            let proxy = main.ids[object].proxy;
            id_us_min(main, proxy);
            main.ids[object].proxy = None;
            main.ids[object].proxy_group = None;
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linked_object(main: &mut Main, name: &str, lib: IdIndex) -> IdIndex {
        let mut id = Id::new(ID_OB, name);
        id.lib = Some(lib);
        id.users = 1;
        main.add(id)
    }

    #[test]
    fn plain_proxy_converts_to_override() {
        let mut main = Main::default();
        let lib = main.add(Id::new(id_code(b'L', b'I'), "Lib"));
        let linked = linked_object(&mut main, "Linked", lib);
        let proxy = main.add(Id::new(ID_OB, "Proxy"));
        main.ids[proxy].proxy = Some(linked);
        main.ids[linked].proxy_from = Some(proxy);
        let mut report = ConversionReport::default();
        let ok = lib_override_library_proxy_convert(
            &mut main,
            proxy,
            &mut report,
            &mut |_, root, _reference, hint| root == linked && hint == proxy,
        );
        assert!(ok);
        assert_eq!(main.ids[proxy].proxy, None);
        assert_eq!(main.ids[linked].proxy_from, None);
        assert_eq!(main.ids[linked].newid, Some(proxy));
        let ov = main.ids[proxy].override_library.as_ref().unwrap();
        assert_eq!(ov.reference, Some(linked));
        assert_eq!(ov.flag & LIBOVERRIDE_FLAG_SYSTEM_DEFINED, 0);
        assert!(main.ids[proxy].tag & ID_TAG_DOIT != 0);
    }

    #[test]
    fn local_root_aborts_and_clears_proxy() {
        let mut main = Main::default();
        let local = main.add(Id::new(ID_OB, "Local"));
        main.ids[local].users = 1;
        let proxy = main.add(Id::new(ID_OB, "Proxy"));
        main.ids[proxy].proxy = Some(local);
        main.ids[local].proxy_from = Some(proxy);
        let mut report = ConversionReport::default();
        let ok = lib_override_library_proxy_convert(
            &mut main,
            proxy,
            &mut report,
            &mut |_, _, _, _| panic!("create must not be called"),
        );
        assert!(!ok);
        assert_eq!(main.ids[proxy].proxy, None);
        assert_eq!(main.ids[local].proxy_from, None);
        assert_eq!(main.ids[local].users, 0);
    }

    #[test]
    fn instancing_proxy_uses_collection_as_root() {
        let mut main = Main::default();
        let lib = main.add(Id::new(id_code(b'L', b'I'), "Lib"));
        let mut collection = Id::new(ID_GR, "Collection");
        collection.lib = Some(lib);
        let collection = main.add(collection);
        let linked = linked_object(&mut main, "Linked", lib);
        let group = main.add(Id::new(ID_OB, "Empty"));
        main.ids[group].instance_collection = Some(collection);
        let proxy = main.add(Id::new(ID_OB, "Proxy"));
        main.ids[proxy].proxy = Some(linked);
        main.ids[proxy].proxy_group = Some(group);
        let scene = main.add(Id::new(ID_SCE, "Scene"));
        main.ids[scene].scene_objects = vec![group, proxy];
        let mut reports = BlendFileReadReport::default();
        let report = lib_override_library_main_proxy_convert(
            &mut main,
            &mut reports,
            &mut |_, root, _, hint| root == collection && hint == group,
        );
        assert_eq!(reports.proxies_to_lib_overrides_success, 1);
        assert_eq!(report.removed_instance_empties, vec![group]);
        assert_eq!(main.ids[scene].scene_objects, vec![proxy]);
    }

    #[test]
    fn unconvertible_proxy_is_reported_and_cleaned() {
        let mut main = Main::default();
        // Proxy object not in any scene: never visited by conversion.
        let local = main.add(Id::new(ID_OB, "Local"));
        main.ids[local].users = 1;
        let proxy = main.add(Id::new(ID_OB, "Proxy"));
        main.ids[proxy].proxy = Some(local);
        main.ids[local].proxy_from = Some(proxy);
        let mut reports = BlendFileReadReport::default();
        let report = lib_override_library_main_proxy_convert(
            &mut main,
            &mut reports,
            &mut |_, _, _, _| true,
        );
        assert_eq!(reports.proxies_to_lib_overrides_failures, 1);
        assert_eq!(report.warnings.len(), 1);
        assert_eq!(main.ids[proxy].proxy, None);
        assert_eq!(main.ids[local].users, 0);
    }
}
