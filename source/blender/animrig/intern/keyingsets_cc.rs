//! Rust equivalent of upstream `keyingsets.cc`: keying set registry and
//! application. Stand-ins: registry is an owned struct (upstream globals);
//! key insertion/deletion per path is a caller closure.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/keyingsets.cc";
pub const ORIGINAL_LINES: u32 = 470;
pub const STATUS: &str = "written-partial: RNA path resolution, depsgraph tagging, notifiers and actual key insertion are caller-supplied stand-ins";

// Builtin keying set ids (ANIM_keyingsets.hh) and flags (DNA_anim_types.h).
pub const ANIM_KS_LOCATION_ID: &str = "Location";
pub const ANIM_KS_ROTATION_ID: &str = "Rotation";
pub const ANIM_KS_SCALING_ID: &str = "Scaling";
pub const ANIM_KS_LOC_ROT_SCALE_ID: &str = "LocRotScale";
pub const ANIM_KS_LOC_ROT_SCALE_CPROP_ID: &str = "LocRotScaleCProp";
pub const ANIM_KS_AVAILABLE_ID: &str = "Available";
pub const ANIM_KS_WHOLE_CHARACTER_ID: &str = "WholeCharacter";
pub const ANIM_KS_WHOLE_CHARACTER_SELECTED_ID: &str = "WholeCharacterSelected";
pub const KEYINGSET_ABSOLUTE: i16 = 1 << 1;
pub const KSP_FLAG_WHOLE_ARRAY: i16 = 1 << 0;
pub const KSP_GROUP_NAMED: i16 = 0;
pub const KSP_GROUP_NONE: i16 = 1;
pub const KSP_GROUP_KSNAME: i16 = 2;
pub const INSERTKEY_NEEDED: i16 = 1 << 0;
pub const INSERTKEY_MATRIX: i16 = 1 << 1;
pub const AUTOKEY_FLAG_INSERTAVAILABLE: i16 = 1 << 0;
pub const AUTOKEY_FLAG_ONLYKEYINGSET: i16 = 1 << 6;

#[derive(Clone, Debug, Default)]
pub struct KsPath {
    /// Animated ID name; `None` = incomplete path (skipped with warning).
    pub id_name: Option<String>,
    pub rna_path: Option<String>,
    pub array_index: i32,
    pub flag: i16,
    pub groupmode: i16,
    pub group: String,
    pub keyingflag: i16,
    pub keyingoverride: i16,
}

#[derive(Clone, Debug, Default)]
pub struct KeyingSet {
    pub idname: String,
    pub name: String,
    pub description: String,
    pub typeinfo: String,
    pub flag: i16,
    pub keyingflag: i16,
    pub keyingoverride: i16,
    pub paths: Vec<KsPath>,
}

/// Procedural keying set definition with poll/generate callbacks.
pub struct KeyingSetInfo {
    pub idname: String,
    pub name: String,
    pub description: String,
    pub keyingflag: i16,
    pub poll: Box<dyn Fn() -> bool>,
    /// Generate paths for one source (relative keying sets).
    pub generate: Box<dyn Fn(&str, &mut Vec<KsPath>)>,
    /// Iterate context sources when no explicit sources are given.
    pub iter_sources: Box<dyn Fn() -> Vec<String>>,
}

#[derive(Default)]
pub struct KeyingSetRegistry {
    pub type_infos: Vec<KeyingSetInfo>,
    pub builtin_keyingsets: Vec<KeyingSet>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModifyKeyMode { Insert, DeleteKey }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModifyKeyReturn {
    Success = 0,
    MissingTypeinfo = -1,
    InvalidContext = -2,
}

impl KeyingSetRegistry {
    /// Register type info and create its builtin keying set.
    pub fn keyingset_info_register(&mut self, info: KeyingSetInfo) {
        self.builtin_keyingsets.push(KeyingSet {
            idname: info.idname.clone(),
            name: info.name.clone(),
            description: info.description.clone(),
            typeinfo: info.idname.clone(),
            keyingflag: info.keyingflag,
            ..KeyingSet::default()
        });
        self.type_infos.push(info);
    }

    /// Remove builtin sets using this type info (also from scene lists,
    /// passed in as mutable name lists) and the type info itself.
    pub fn keyingset_info_unregister(
        &mut self, idname: &str, scene_keyingset_names: &mut [&mut Vec<String>],
    ) {
        self.builtin_keyingsets.retain(|ks| ks.typeinfo != idname);
        for names in scene_keyingset_names.iter_mut() {
            names.retain(|n| n != idname);
        }
        self.type_infos.retain(|info| info.idname != idname);
    }

    pub fn keyingset_infos_exit(&mut self) {
        self.type_infos.clear();
        self.builtin_keyingsets.clear();
    }

    pub fn keyingset_info_find_name(&self, name: &str) -> Option<&KeyingSetInfo> {
        if name.is_empty() { return None; }
        self.type_infos.iter().find(|info| info.idname == name)
    }

    pub fn builtin_keyingset_get_named(&self, name: &str) -> Option<&KeyingSet> {
        if name.is_empty() { return None; }
        self.builtin_keyingsets.iter().find(|ks| ks.idname == name)
    }
}

pub fn keyingset_find_id(keyingset: Option<&KeyingSet>, id_name: Option<&str>) -> bool {
    match (keyingset, id_name) {
        (Some(ks), Some(id)) => ks.paths.iter()
            .any(|path| path.id_name.as_deref() == Some(id)),
        _ => false,
    }
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    /// >0: user keying set index+1; <0: builtin index encoded as -(i+1); 0: none.
    pub active_keyingset: i32,
    pub keyingsets: Vec<KeyingSet>,
    pub keying_flag: i16,
    pub user_keying_flag: i16,
}

pub fn scene_get_active_keyingset<'a>(
    scene: Option<&'a Scene>, registry: &'a KeyingSetRegistry,
) -> Option<&'a KeyingSet> {
    let scene = scene?;
    if scene.active_keyingset > 0 {
        scene.keyingsets.get((scene.active_keyingset - 1) as usize)
    } else {
        registry.builtin_keyingsets.get((-scene.active_keyingset - 1) as usize)
    }
}

fn is_keying_flag(scene: &Scene, flag: i16) -> bool {
    (scene.keying_flag & flag) != 0 || (scene.user_keying_flag & flag) != 0
}

pub fn get_keyingset_for_autokeying<'a>(
    scene: &'a Scene, registry: &'a KeyingSetRegistry, transform_ks_name: &str,
) -> Option<&'a KeyingSet> {
    if is_keying_flag(scene, AUTOKEY_FLAG_ONLYKEYINGSET) && scene.active_keyingset != 0 {
        return scene_get_active_keyingset(Some(scene), registry);
    }
    if is_keying_flag(scene, AUTOKEY_FLAG_INSERTAVAILABLE) {
        return registry.builtin_keyingset_get_named(ANIM_KS_AVAILABLE_ID);
    }
    registry.builtin_keyingset_get_named(transform_ks_name)
}

/// A data source for relative keying sets.
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub id_name: String,
    /// Sub-struct kind, e.g. "PoseBone"; empty for the ID itself.
    pub struct_kind: String,
    pub data_name: String,
}

pub fn relative_keyingset_add_source(
    sources: &mut Vec<Source>, id_name: Option<&str>,
    struct_kind: Option<&str>, data_name: Option<&str>,
) {
    if let (Some(id), Some(kind), Some(data)) = (id_name, struct_kind, data_name) {
        sources.push(Source {
            id_name: id.into(), struct_kind: kind.into(), data_name: data.into(),
        });
    }
}
pub fn relative_keyingset_add_source_id(sources: &mut Vec<Source>, id_name: Option<&str>) {
    if let Some(id) = id_name {
        sources.push(Source {
            id_name: id.into(), struct_kind: String::new(), data_name: String::new(),
        });
    }
}

/// For relative keying sets: clear paths, poll, regenerate from sources
/// (or context iteration). Absolute sets and `None` always succeed.
pub fn validate_keyingset(
    registry: &KeyingSetRegistry,
    sources: Option<&[Source]>,
    keyingset: &mut KeyingSet,
) -> ModifyKeyReturn {
    if keyingset.flag & KEYINGSET_ABSOLUTE != 0 {
        return ModifyKeyReturn::Success;
    }
    keyingset.paths.clear();
    let Some(info) = registry.keyingset_info_find_name(&keyingset.typeinfo) else {
        return ModifyKeyReturn::MissingTypeinfo;
    };
    if !(info.poll)() {
        return ModifyKeyReturn::InvalidContext;
    }
    match sources {
        Some(sources) => {
            for source in sources {
                (info.generate)(&source.id_name, &mut keyingset.paths);
            }
        }
        None => {
            for source in (info.iter_sources)() {
                (info.generate)(&source, &mut keyingset.paths);
            }
        }
    }
    if keyingset.paths.is_empty() {
        return ModifyKeyReturn::InvalidContext;
    }
    ModifyKeyReturn::Success
}

/// Override logic: flags set in `overrides` take their value from
/// `own_flags`; all other flags pass through from `base_flags`.
/// Only NEEDED and MATRIX are overridable.
pub fn keyingset_apply_keying_flags(base_flags: i16, overrides: i16, own_flags: i16) -> i16 {
    let mut result = base_flags;
    for kflag in [INSERTKEY_NEEDED, INSERTKEY_MATRIX] {
        if overrides & kflag != 0 {
            result &= !kflag;
            result |= own_flags & kflag;
        }
    }
    result
}

/// One path application request handed to the caller's keying backend.
#[derive(Clone, Debug, PartialEq)]
pub struct PathKeyRequest {
    pub id_name: String,
    pub rna_path: String,
    pub array_index: Option<i32>,
    pub group_name: Option<String>,
    pub flag: i16,
    pub mode: ModifyKeyMode,
    pub frame: f32,
}

fn insert_key_to_keying_set_path(
    path: &KsPath,
    keyingset: &KeyingSet,
    insert_key_flags: i16,
    mode: ModifyKeyMode,
    frame: f32,
    array_length_of: &dyn Fn(&str, &str) -> Option<i32>,
    backend: &mut dyn FnMut(&PathKeyRequest) -> i32,
) -> i32 {
    let Some(rna_path) = &path.rna_path else { return 0 };
    let Some(id_name) = &path.id_name else { return 0 };
    let path_flags = keyingset_apply_keying_flags(
        insert_key_flags, path.keyingoverride, path.keyingflag);
    let group_name = match path.groupmode {
        KSP_GROUP_NONE => None,
        KSP_GROUP_KSNAME => Some(keyingset.name.clone()),
        _ => Some(path.group.clone()),
    };
    let mut array_index = path.array_index;
    let mut array_length = array_index;
    if path.flag & KSP_FLAG_WHOLE_ARRAY != 0 {
        if let Some(length) = array_length_of(id_name, rna_path) {
            array_length = length;
            array_index = 0;
        }
    }
    if array_length == array_index {
        array_length += 1;
    }
    let mut keyed_channels = 0;
    while array_index < array_length {
        keyed_channels += backend(&PathKeyRequest {
            id_name: id_name.clone(),
            rna_path: rna_path.clone(),
            array_index: if array_index >= 0 { Some(array_index) } else { None },
            group_name: group_name.clone(),
            flag: path_flags,
            mode,
            frame,
        });
        array_index += 1;
    }
    keyed_channels
}

/// Apply a keying set. Returns keyed channel count, or a negative
/// `ModifyKeyReturn` code on validation failure.
/// `is_editable` and `array_length_of` stand in for ID/RNA queries;
/// warnings for paths without an ID are collected.
pub fn apply_keyingset(
    registry: &KeyingSetRegistry,
    sources: Option<&[Source]>,
    keyingset: &mut KeyingSet,
    mode: ModifyKeyMode,
    frame: f32,
    base_keying_flags: i16,
    is_editable: &dyn Fn(&str) -> bool,
    array_length_of: &dyn Fn(&str, &str) -> Option<i32>,
    warnings: &mut Vec<String>,
    backend: &mut dyn FnMut(&PathKeyRequest) -> i32,
) -> i32 {
    let kflag = match mode {
        ModifyKeyMode::Insert => keyingset_apply_keying_flags(
            base_keying_flags, keyingset.keyingoverride, keyingset.keyingflag),
        ModifyKeyMode::DeleteKey => 0,
    };
    let validation = validate_keyingset(registry, sources, keyingset);
    if validation != ModifyKeyReturn::Success {
        return validation as i32;
    }
    let mut keyed_channels = 0;
    let paths = keyingset.paths.clone();
    for path in &paths {
        let Some(id_name) = &path.id_name else {
            warnings.push(format!(
                "Skipping path in keying set, as it has no ID (KS = '{}', path = '{}[{}]')",
                keyingset.name,
                path.rna_path.as_deref().unwrap_or(""),
                path.array_index));
            continue;
        };
        if !is_editable(id_name) {
            continue;
        }
        keyed_channels += insert_key_to_keying_set_path(
            path, keyingset, kflag, mode, frame, array_length_of, backend);
    }
    keyed_channels
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry_with_location() -> KeyingSetRegistry {
        let mut registry = KeyingSetRegistry::default();
        registry.keyingset_info_register(KeyingSetInfo {
            idname: ANIM_KS_LOCATION_ID.into(),
            name: "Location".into(),
            description: "Location".into(),
            keyingflag: 0,
            poll: Box::new(|| true),
            generate: Box::new(|source, paths| {
                paths.push(KsPath {
                    id_name: Some(source.to_string()),
                    rna_path: Some("location".into()),
                    array_index: 0,
                    flag: KSP_FLAG_WHOLE_ARRAY,
                    groupmode: KSP_GROUP_KSNAME,
                    ..KsPath::default()
                });
            }),
            iter_sources: Box::new(|| vec!["OBCube".to_string()]),
        });
        registry
    }

    #[test]
    fn register_find_unregister() {
        let mut registry = registry_with_location();
        assert!(registry.builtin_keyingset_get_named("Location").is_some());
        assert!(registry.builtin_keyingset_get_named("").is_none());
        assert!(registry.keyingset_info_find_name("Location").is_some());
        let mut scene_names = vec!["Location".to_string(), "Other".to_string()];
        registry.keyingset_info_unregister("Location", &mut [&mut scene_names]);
        assert!(registry.builtin_keyingset_get_named("Location").is_none());
        assert_eq!(scene_names, ["Other"]);
    }

    #[test]
    fn active_keyingset_indexing() {
        let registry = registry_with_location();
        let mut scene = Scene::default();
        scene.active_keyingset = -1;
        assert_eq!(scene_get_active_keyingset(Some(&scene), &registry)
            .map(|ks| ks.idname.as_str()), Some("Location"));
        scene.keyingsets.push(KeyingSet { idname: "Mine".into(), ..Default::default() });
        scene.active_keyingset = 1;
        assert_eq!(scene_get_active_keyingset(Some(&scene), &registry)
            .map(|ks| ks.idname.as_str()), Some("Mine"));
        assert!(scene_get_active_keyingset(None, &registry).is_none());
    }

    #[test]
    fn apply_keyingset_whole_array() {
        let registry = registry_with_location();
        let mut keyingset = registry.builtin_keyingset_get_named("Location")
            .unwrap().clone();
        let mut sources = Vec::new();
        relative_keyingset_add_source_id(&mut sources, Some("OBCube"));
        let mut requests = Vec::new();
        let mut warnings = Vec::new();
        let keyed = apply_keyingset(
            &registry, Some(&sources), &mut keyingset,
            ModifyKeyMode::Insert, 1.0, 0,
            &|_| true, &|_, _| Some(3), &mut warnings,
            &mut |req| { requests.push(req.clone()); 1 });
        assert_eq!(keyed, 3);
        assert_eq!(requests.len(), 3);
        assert_eq!(requests[2].array_index, Some(2));
        assert_eq!(requests[0].group_name.as_deref(), Some("Location"));
    }

    #[test]
    fn validate_failures() {
        let registry = registry_with_location();
        let mut orphan = KeyingSet { typeinfo: "Missing".into(), ..Default::default() };
        assert_eq!(validate_keyingset(&registry, None, &mut orphan),
                   ModifyKeyReturn::MissingTypeinfo);
        let mut absolute = KeyingSet {
            flag: KEYINGSET_ABSOLUTE, ..Default::default()
        };
        assert_eq!(validate_keyingset(&registry, None, &mut absolute),
                   ModifyKeyReturn::Success);
        let mut relative = registry.builtin_keyingset_get_named("Location")
            .unwrap().clone();
        assert_eq!(validate_keyingset(&registry, Some(&[]), &mut relative),
                   ModifyKeyReturn::InvalidContext);
    }

    #[test]
    fn flag_overrides() {
        // Override NEEDED off, MATRIX on; other base flags pass through.
        let result = keyingset_apply_keying_flags(
            INSERTKEY_NEEDED | 0x40,
            INSERTKEY_NEEDED | INSERTKEY_MATRIX,
            INSERTKEY_MATRIX);
        assert_eq!(result, INSERTKEY_MATRIX | 0x40);
    }
}
