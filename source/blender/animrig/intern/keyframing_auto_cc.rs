//! Rust equivalent of upstream `keyframing_auto.cc`: auto-keyframing.
//! Stand-ins: scene/tool settings are plain data; key insertion and keying
//! set application are caller closures recording what would be keyed.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/keyframing_auto.cc";
pub const ORIGINAL_LINES: u32 = 354;
pub const STATUS: &str = "written-partial: context/depsgraph/RNA lookup and actual key insertion are caller-supplied stand-ins";

// eAutokey_Mode / eKeying_Flag / eInsertKeyFlags, verified against headers.
pub const AUTOKEY_ON: i16 = 1;
pub const AUTOKEY_MODE_NORMAL: i16 = 3;
pub const AUTOKEY_MODE_EDITKEYS: i16 = 5;
pub const KEYING_FLAG_VISUALKEY: i16 = 1 << 2;
pub const KEYING_FLAG_CYCLEAWARE: i16 = 1 << 8;
pub const AUTOKEY_FLAG_INSERTAVAILABLE: i16 = 1 << 0;
pub const AUTOKEY_FLAG_INSERTNEEDED: i16 = 1 << 1;
pub const AUTOKEY_FLAG_ONLYKEYINGSET: i16 = 1 << 6;
pub const AUTOKEY_FLAG_NOWARNING: i16 = 1 << 7;
pub const INSERTKEY_NOFLAGS: i16 = 0;
pub const INSERTKEY_NEEDED: i16 = 1 << 0;
pub const INSERTKEY_MATRIX: i16 = 1 << 1;
pub const INSERTKEY_REPLACE: i16 = 1 << 4;
pub const INSERTKEY_CYCLE_AWARE: i16 = 1 << 9;
pub const INSERTKEY_AVAILABLE: i16 = 1 << 10;

#[derive(Clone, Copy, Debug)]
pub struct ToolSettings {
    pub autokey_mode: i16,
    pub keying_flag: i16,
    pub keyframe_type: i8,
}
impl Default for ToolSettings {
    fn default() -> Self {
        Self { autokey_mode: AUTOKEY_MODE_NORMAL, keying_flag: 0, keyframe_type: 0 }
    }
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub toolsettings: ToolSettings,
    pub frame: f32,
    pub active_keyingset: Option<String>,
}
impl Default for Scene {
    fn default() -> Self {
        Self { toolsettings: ToolSettings::default(), frame: 1.0, active_keyingset: None }
    }
}

/// User-preference stand-in for when no scene is given.
#[derive(Clone, Copy, Debug, Default)]
pub struct UserPrefs {
    pub autokey_mode: i16,
    pub keying_flag: i16,
}

pub fn is_keying_flag(scene: Option<&Scene>, prefs: &UserPrefs, flag: i16) -> bool {
    match scene {
        Some(scene) => (scene.toolsettings.keying_flag & flag) != 0
            || (prefs.keying_flag & flag) != 0,
        None => prefs.keying_flag & flag != 0,
    }
}

pub fn get_autokey_flags(scene: &Scene, prefs: &UserPrefs) -> i16 {
    let mut flag = INSERTKEY_NOFLAGS;
    if is_keying_flag(Some(scene), prefs, KEYING_FLAG_VISUALKEY) {
        flag |= INSERTKEY_MATRIX;
    }
    if is_keying_flag(Some(scene), prefs, AUTOKEY_FLAG_INSERTNEEDED) {
        flag |= INSERTKEY_NEEDED;
    }
    if is_keying_flag(Some(scene), prefs, AUTOKEY_FLAG_INSERTAVAILABLE) {
        flag |= INSERTKEY_AVAILABLE;
    }
    if is_autokey_mode(Some(scene), prefs, AUTOKEY_MODE_EDITKEYS) {
        flag |= INSERTKEY_REPLACE;
    }
    if is_keying_flag(Some(scene), prefs, KEYING_FLAG_CYCLEAWARE) {
        flag |= INSERTKEY_CYCLE_AWARE;
    }
    flag
}

pub fn is_autokey_on(scene: Option<&Scene>, prefs: &UserPrefs) -> bool {
    match scene {
        Some(scene) => scene.toolsettings.autokey_mode & AUTOKEY_ON != 0,
        None => prefs.autokey_mode & AUTOKEY_ON != 0,
    }
}

pub fn is_autokey_mode(scene: Option<&Scene>, prefs: &UserPrefs, mode: i16) -> bool {
    match scene {
        Some(scene) => scene.toolsettings.autokey_mode == mode,
        None => prefs.autokey_mode == mode,
    }
}

/// Whether auto-keying may key this ID at the current frame.
/// `id_has_keyframe_at` stands in for `id_frame_has_keyframe`.
/// Normalizes a bare "on" mode to normal mode, as upstream does.
pub fn autokeyframe_cfra_can_key(
    scene: &mut Scene, prefs: &UserPrefs,
    id_has_keyframe_at: &dyn Fn(f32) -> bool,
) -> bool {
    if !is_autokey_on(Some(scene), prefs) {
        return false;
    }
    if is_autokey_mode(Some(scene), prefs, AUTOKEY_MODE_EDITKEYS) {
        return id_has_keyframe_at(scene.frame);
    }
    scene.toolsettings.autokey_mode = AUTOKEY_MODE_NORMAL;
    true
}

/// One recorded keying request (what the real insert would receive).
#[derive(Clone, Debug, PartialEq)]
pub struct KeyRequest {
    pub source: String,
    pub rna_paths: Vec<String>,
    pub frame: f32,
    pub keyframe_type: i8,
    pub flag: i16,
    /// Keying set used instead of explicit paths, when applicable.
    pub keyingset: Option<String>,
}

/// Sink for keying operations, standing in for insert_keyframes /
/// apply_keyingset; returns the number of successful keys.
pub trait KeyingSink {
    fn insert_keys(&mut self, request: &KeyRequest) -> i32;
    fn apply_keyingset(&mut self, request: &KeyRequest) -> i32;
    fn report_no_success(&mut self, request: &KeyRequest);
}

fn autokey_with_paths(
    scene: &mut Scene, prefs: &UserPrefs, source: &str,
    rna_paths: &[String], extra_flag: i16,
    id_has_keyframe_at: &dyn Fn(f32) -> bool,
    sink: &mut dyn KeyingSink,
) {
    if !autokeyframe_cfra_can_key(scene, prefs, id_has_keyframe_at) {
        return;
    }
    let flag = get_autokey_flags(scene, prefs) | extra_flag;
    if is_keying_flag(Some(scene), prefs, AUTOKEY_FLAG_ONLYKEYINGSET) {
        if let Some(active) = &scene.active_keyingset {
            sink.apply_keyingset(&KeyRequest {
                source: source.into(), rna_paths: Vec::new(), frame: scene.frame,
                keyframe_type: scene.toolsettings.keyframe_type, flag,
                keyingset: Some(active.clone()),
            });
            return;
        }
    }
    let request = KeyRequest {
        source: source.into(), rna_paths: rna_paths.to_vec(), frame: scene.frame,
        keyframe_type: scene.toolsettings.keyframe_type, flag, keyingset: None,
    };
    if sink.insert_keys(&request) == 0 {
        sink.report_no_success(&request);
    }
}

pub fn autokeyframe_object(
    scene: &mut Scene, prefs: &UserPrefs, object_name: &str,
    rna_paths: &[String],
    id_has_keyframe_at: &dyn Fn(f32) -> bool,
    sink: &mut dyn KeyingSink,
) {
    autokey_with_paths(scene, prefs, object_name, rna_paths, 0, id_has_keyframe_at, sink);
}

pub fn autokeyframe_object_keyingset(
    scene: &mut Scene, prefs: &UserPrefs, object_name: &str, keyingset: &str,
    id_has_keyframe_at: &dyn Fn(f32) -> bool,
    sink: &mut dyn KeyingSink,
) -> bool {
    if !autokeyframe_cfra_can_key(scene, prefs, id_has_keyframe_at) {
        return false;
    }
    sink.apply_keyingset(&KeyRequest {
        source: object_name.into(), rna_paths: Vec::new(), frame: scene.frame,
        keyframe_type: scene.toolsettings.keyframe_type,
        flag: get_autokey_flags(scene, prefs),
        keyingset: Some(keyingset.into()),
    });
    true
}

pub fn autokeyframe_pchan(
    scene: &mut Scene, prefs: &UserPrefs, object_name: &str,
    pose_bone_name: &str, keyingset: &str,
    id_has_keyframe_at: &dyn Fn(f32) -> bool,
    sink: &mut dyn KeyingSink,
) -> bool {
    if !autokeyframe_cfra_can_key(scene, prefs, id_has_keyframe_at) {
        return false;
    }
    sink.apply_keyingset(&KeyRequest {
        source: format!("{object_name}:{pose_bone_name}"),
        rna_paths: Vec::new(), frame: scene.frame,
        keyframe_type: scene.toolsettings.keyframe_type,
        flag: get_autokey_flags(scene, prefs),
        keyingset: Some(keyingset.into()),
    });
    true
}

pub fn autokeyframe_pose_channel(
    scene: &mut Scene, prefs: &UserPrefs, object_name: &str,
    pose_bone_name: &str, rna_paths: &[String], targetless_ik: bool,
    id_has_keyframe_at: &dyn Fn(f32) -> bool,
    sink: &mut dyn KeyingSink,
) {
    // Targetless IK forces visual keyframes.
    let extra = if targetless_ik { INSERTKEY_MATRIX } else { 0 };
    autokey_with_paths(
        scene, prefs, &format!("{object_name}:{pose_bone_name}"),
        rna_paths, extra, id_has_keyframe_at, sink);
}

/// What UI-context FCurve lookup found for a property.
#[derive(Clone, Copy, Debug, Default)]
pub struct PropertyKeyingContext {
    pub has_fcurve: bool,
    pub driven: bool,
    /// NLA strip property ("special" upstream).
    pub special: bool,
    pub group_name: Option<&'static str>,
}

/// Auto-key a single property (button). Returns whether anything changed.
/// `insert_direct` handles the special/NLA-strip case; `insert_via_paths`
/// the regular case. Both return success.
pub fn autokeyframe_property(
    scene: &mut Scene, prefs: &UserPrefs,
    context: &PropertyKeyingContext,
    rna_path: &str, rna_index: i32, cfra: f32,
    only_if_property_keyed: bool,
    id_has_keyframe_at: &dyn Fn(f32) -> bool,
    insert_direct: &mut dyn FnMut(f32, i8) -> bool,
    insert_via_paths: &mut dyn FnMut(&KeyRequest) -> bool,
) -> bool {
    if !context.has_fcurve && (context.driven || context.special || only_if_property_keyed) {
        return false;
    }
    if context.driven {
        return false;
    }
    if context.special {
        if is_autokey_on(Some(scene), prefs) {
            return insert_direct(cfra, scene.toolsettings.keyframe_type);
        }
        return false;
    }
    if autokeyframe_cfra_can_key(scene, prefs, id_has_keyframe_at) {
        let request = KeyRequest {
            source: rna_path.into(),
            rna_paths: vec![if rna_index >= 0 {
                format!("{rna_path}[{rna_index}]")
            } else {
                rna_path.into()
            }],
            frame: cfra,
            keyframe_type: scene.toolsettings.keyframe_type,
            flag: get_autokey_flags(scene, prefs),
            keyingset: context.group_name.map(|g| g.to_string()),
        };
        return insert_via_paths(&request);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder {
        inserted: Vec<KeyRequest>,
        keyingsets: Vec<KeyRequest>,
        reports: usize,
        succeed: bool,
    }
    impl KeyingSink for Recorder {
        fn insert_keys(&mut self, request: &KeyRequest) -> i32 {
            self.inserted.push(request.clone());
            if self.succeed { 1 } else { 0 }
        }
        fn apply_keyingset(&mut self, request: &KeyRequest) -> i32 {
            self.keyingsets.push(request.clone());
            1
        }
        fn report_no_success(&mut self, _request: &KeyRequest) { self.reports += 1; }
    }

    #[test]
    fn autokey_flags_combine() {
        let mut scene = Scene::default();
        scene.toolsettings.keying_flag =
            KEYING_FLAG_VISUALKEY | AUTOKEY_FLAG_INSERTNEEDED | AUTOKEY_FLAG_INSERTAVAILABLE;
        scene.toolsettings.autokey_mode = AUTOKEY_MODE_EDITKEYS;
        let prefs = UserPrefs { keying_flag: KEYING_FLAG_CYCLEAWARE, ..Default::default() };
        assert_eq!(get_autokey_flags(&scene, &prefs),
                   INSERTKEY_MATRIX | INSERTKEY_NEEDED | INSERTKEY_AVAILABLE
                       | INSERTKEY_REPLACE | INSERTKEY_CYCLE_AWARE);
    }

    #[test]
    fn can_key_modes() {
        let prefs = UserPrefs::default();
        let mut scene = Scene::default();
        scene.toolsettings.autokey_mode = AUTOKEY_MODE_EDITKEYS;
        assert!(!autokeyframe_cfra_can_key(&mut scene, &prefs, &|_| false));
        assert!(autokeyframe_cfra_can_key(&mut scene, &prefs, &|_| true));
        scene.toolsettings.autokey_mode = AUTOKEY_ON;
        assert!(autokeyframe_cfra_can_key(&mut scene, &prefs, &|_| false));
        assert_eq!(scene.toolsettings.autokey_mode, AUTOKEY_MODE_NORMAL);
        scene.toolsettings.autokey_mode = 0;
        assert!(!autokeyframe_cfra_can_key(&mut scene, &prefs, &|_| true));
    }

    #[test]
    fn object_autokey_paths_and_keyingset_only() {
        let prefs = UserPrefs::default();
        let mut scene = Scene::default();
        let mut sink = Recorder { succeed: true, ..Default::default() };
        autokeyframe_object(&mut scene, &prefs, "OBCube",
                            &["location".into()], &|_| false, &mut sink);
        assert_eq!(sink.inserted.len(), 1);
        scene.toolsettings.keying_flag = AUTOKEY_FLAG_ONLYKEYINGSET;
        scene.active_keyingset = Some("LocRotScale".into());
        autokeyframe_object(&mut scene, &prefs, "OBCube",
                            &["location".into()], &|_| false, &mut sink);
        assert_eq!(sink.keyingsets.len(), 1);
        assert_eq!(sink.keyingsets[0].keyingset.as_deref(), Some("LocRotScale"));
    }

    #[test]
    fn pose_channel_targetless_ik_forces_visual() {
        let prefs = UserPrefs::default();
        let mut scene = Scene::default();
        let mut sink = Recorder { succeed: false, ..Default::default() };
        autokeyframe_pose_channel(&mut scene, &prefs, "OBRig", "Hand",
                                  &["location".into()], true, &|_| false, &mut sink);
        assert_eq!(sink.inserted[0].flag & INSERTKEY_MATRIX, INSERTKEY_MATRIX);
        assert_eq!(sink.reports, 1);
    }

    #[test]
    fn property_autokey_cases() {
        let prefs = UserPrefs::default();
        let mut scene = Scene::default();
        let driven = PropertyKeyingContext { driven: true, ..Default::default() };
        assert!(!autokeyframe_property(
            &mut scene, &prefs, &driven, "location", 0, 1.0, false,
            &|_| false, &mut |_, _| true, &mut |_| true));
        let special = PropertyKeyingContext {
            has_fcurve: true, special: true, ..Default::default()
        };
        assert!(autokeyframe_property(
            &mut scene, &prefs, &special, "influence", -1, 1.0, false,
            &|_| false, &mut |_, _| true, &mut |_| false));
        let plain = PropertyKeyingContext::default();
        assert!(autokeyframe_property(
            &mut scene, &prefs, &plain, "location", -1, 1.0, false,
            &|_| false, &mut |_, _| false, &mut |req| req.rna_paths == ["location"]));
        assert!(!autokeyframe_property(
            &mut scene, &prefs, &plain, "location", -1, 1.0, true,
            &|_| false, &mut |_, _| true, &mut |_| true));
    }
}
