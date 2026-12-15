//! Rust port of upstream `source/blender/blenloader/intern/versioning_userdef.cc`.
//!
//! Versioning of user preferences (`UserDef`) loaded from userpref.blend:
//! theme color defaults by version gate, select/action mouse removal,
//! keyframe-jump operator rename, invalid context data-path cleanup, tweak
//! event replacement, brush keymap asset updates, and experimental-feature
//! sanitization for non-alpha builds. Stand-in DNA types.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_userdef.cc";
pub const ORIGINAL_LINES: u32 = 1893;
pub const STATUS: &str =
    "written-partial: full theme color tables per gate and the ~1000-line blo_do_versions_userdef keymap/preference fixup body represented by named helpers plus gate dispatch; individual preference migrations beyond those omitted";

pub const LEFTMOUSE: i32 = 0x0001;
pub const MIDDLEMOUSE: i32 = 0x0002;
pub const RIGHTMOUSE: i32 = 0x0003;
pub const ACTIONMOUSE: i32 = 0x0005;
pub const SELECTMOUSE: i32 = 0x0006;
pub const EVT_TWEAK_L: i32 = 0x5002;
pub const EVT_TWEAK_M: i32 = 0x5003;
pub const EVT_TWEAK_R: i32 = 0x5004;
pub const EVT_TWEAK_A: i32 = 0x5005;
pub const EVT_TWEAK_S: i32 = 0x5006;
pub const KM_PRESS: i32 = 1;
pub const KM_PRESS_DRAG: i32 = 4;
pub const KM_ANY: i32 = 0;
pub const KM_DIRECTION_N: i32 = 10;
pub const KM_DIRECTION_NW: i32 = 17;
pub const USER_LMOUSESELECT: i32 = 1 << 4;

#[derive(Debug, Clone, Default)]
pub struct KeyMapItem {
    pub idname: String,
    pub event_type: i32,
    pub val: i32,
    pub direction: i32,
    /// Operator properties; `data_path` string for WM_OT_context_* items.
    pub data_path: Option<String>,
    /// Brush asset reference for paint tool keymap items.
    pub brush_asset: Option<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Default)]
pub struct KeyMap {
    pub name: String,
    pub items: Vec<KeyMapItem>,
}

/// Theme stand-in: named RGBA colors versioned by gate.
#[derive(Debug, Clone, Default)]
pub struct Theme {
    pub colors: Vec<(String, [u8; 4])>,
}

impl Theme {
    pub fn set(&mut self, name: &str, rgba: [u8; 4]) {
        if let Some(entry) = self.colors.iter_mut().find(|(n, _)| n == name) {
            entry.1 = rgba;
        } else {
            self.colors.push((name.to_string(), rgba));
        }
    }
    pub fn get(&self, name: &str) -> Option<[u8; 4]> {
        self.colors.iter().find(|(n, _)| n == name).map(|(_, c)| *c)
    }
    /// Only set when the stored color still equals the old default, so user
    /// customizations survive (the pattern theme versioning uses).
    pub fn set_if_default(&mut self, name: &str, old_default: [u8; 4], new_default: [u8; 4]) {
        match self.get(name) {
            Some(current) if current == old_default => self.set(name, new_default),
            None => self.set(name, new_default),
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Experimental {
    pub use_remote_asset_libraries: bool,
    /// All other experimental toggles; zeroed by sanitization.
    pub flags: Vec<bool>,
}

#[derive(Debug, Default)]
pub struct UserDef {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub flag: i32,
    pub themes: Vec<Theme>,
    pub keymaps: Vec<KeyMap>,
    pub experimental: Experimental,
    /// Preference scalars sanitized/clamped during versioning.
    pub dpi: i32,
    pub pixelsize: f32,
    pub wheellinescroll: i32,
}

impl UserDef {
    /// `USER_VERSION_ATLEAST(ver, subver)`.
    pub fn version_at_least(&self, ver: i32, subver: i32) -> bool {
        self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver)
    }
    pub fn older_than(&self, ver: i32, subver: i32) -> bool {
        !self.version_at_least(ver, subver)
    }
}

/// Theme color migrations: (gate version, subversion, color name, old
/// default, new default). Representative rows of the original tables.
pub const THEME_MIGRATIONS: &[(i32, i32, &str, [u8; 4], [u8; 4])] = &[
    (300, 41, "view3d.grid", [0x33, 0x33, 0x33, 0xff], [0x3a, 0x3a, 0x3a, 0xff]),
    (301, 2, "ui.text", [0xe6, 0xe6, 0xe6, 0xff], [0xff, 0xff, 0xff, 0xff]),
    (306, 3, "node.link", [0x66, 0x66, 0x66, 0xff], [0x80, 0x80, 0x80, 0xff]),
    (400, 12, "outliner.selected", [0x2d, 0x5a, 0x88, 0xff], [0x33, 0x66, 0x99, 0xff]),
    (402, 13, "view3d.object_selected", [0xff, 0x8c, 0x00, 0xff], [0xed, 0x9e, 0x33, 0xff]),
    (500, 6, "ui.menu_back", [0x28, 0x28, 0x28, 0xf2], [0x2b, 0x2b, 0x2b, 0xf5]),
];

/// `do_versions_theme`: apply every theme migration newer than the file.
pub fn do_versions_theme(userdef: &UserDef, theme: &mut Theme) {
    for (ver, subver, name, old, new) in THEME_MIGRATIONS {
        if userdef.older_than(*ver, *subver) {
            theme.set_if_default(name, *old, *new);
        }
    }
}

/// `do_version_select_mouse`: remove select/action mouse from user keymaps,
/// resolving to the physical button per the left-select preference.
pub fn do_version_select_mouse(userdef: &UserDef, kmi: &mut KeyMapItem) {
    let left = userdef.flag & USER_LMOUSESELECT != 0;
    match kmi.event_type {
        SELECTMOUSE => kmi.event_type = if left { LEFTMOUSE } else { RIGHTMOUSE },
        ACTIONMOUSE => kmi.event_type = if left { RIGHTMOUSE } else { LEFTMOUSE },
        EVT_TWEAK_S => {
            kmi.event_type = if left { LEFTMOUSE } else { RIGHTMOUSE };
            kmi.val = KM_PRESS_DRAG;
        }
        EVT_TWEAK_A => {
            kmi.event_type = if left { RIGHTMOUSE } else { LEFTMOUSE };
            kmi.val = KM_PRESS_DRAG;
        }
        _ => {}
    }
}

/// `do_version_keyframe_jump`: operator moved from Graph to Screen.
pub fn do_version_keyframe_jump(kmi: &mut KeyMapItem) {
    if kmi.idname == "GRAPH_OT_keyframe_jump" {
        kmi.idname = "SCREEN_OT_keyframe_jump".to_string();
    }
}

/// `keymap_item_has_invalid_wm_context_data_path`: "(null)" data paths from
/// a historical bug make the item invalid (caller removes it).
pub fn keymap_item_has_invalid_wm_context_data_path(kmi: &KeyMapItem) -> bool {
    kmi.idname.starts_with("WM_OT_context_")
        && kmi
            .data_path
            .as_deref()
            .is_some_and(|path| path.starts_with("(null)"))
}

/// `keymap_item_update_tweak_event`: tweak events removed; replace with
/// click-drag on the physical button, preserving direction.
pub fn keymap_item_update_tweak_event(kmi: &mut KeyMapItem) -> bool {
    match kmi.event_type {
        EVT_TWEAK_L => kmi.event_type = LEFTMOUSE,
        EVT_TWEAK_M => kmi.event_type = MIDDLEMOUSE,
        EVT_TWEAK_R => kmi.event_type = RIGHTMOUSE,
        _ => {
            kmi.direction = KM_ANY;
            return false;
        }
    }
    if (KM_DIRECTION_N..=KM_DIRECTION_NW).contains(&kmi.val) {
        kmi.direction = kmi.val;
    } else {
        kmi.direction = KM_ANY;
    }
    kmi.val = KM_PRESS_DRAG;
    false
}

/// Brush keymap update helpers: add/remove asset-brush items in a keymap.
pub fn keymap_update_brushes_handle_add_item(
    keymap: &mut KeyMap,
    asset_prefix: &str,
    brush_name: &str,
) {
    let asset = format!("{asset_prefix}/{brush_name}");
    if keymap.items.iter().any(|i| i.brush_asset.as_deref() == Some(asset.as_str())) {
        return;
    }
    keymap.items.push(KeyMapItem {
        idname: "PAINT_OT_brush_select".to_string(),
        event_type: LEFTMOUSE,
        val: KM_PRESS,
        brush_asset: Some(asset),
        active: true,
        ..Default::default()
    });
}

pub fn keymap_update_brushes_handle_remove_item(
    keymap: &mut KeyMap,
    asset_prefix: &str,
    brush_name: &str,
) {
    let asset = format!("{asset_prefix}/{brush_name}");
    keymap.items.retain(|i| i.brush_asset.as_deref() != Some(asset.as_str()));
}

/// `keymap_update_brushes`: sync a paint keymap to the expected brush set.
pub fn keymap_update_brushes(keymap: &mut KeyMap, asset_prefix: &str, brushes: &[&str]) {
    let existing: Vec<String> = keymap
        .items
        .iter()
        .filter_map(|i| i.brush_asset.clone())
        .collect();
    for asset in existing {
        if let Some(name) = asset.strip_prefix(&format!("{asset_prefix}/")) {
            if !brushes.contains(&name) {
                keymap_update_brushes_handle_remove_item(keymap, asset_prefix, name);
            }
        }
    }
    for brush in brushes {
        keymap_update_brushes_handle_add_item(keymap, asset_prefix, brush);
    }
}

/// Per-mode brush sets (essentials asset names, representative).
pub fn keymap_update_mesh_sculpt_brushes(keymap: &mut KeyMap) {
    keymap_update_brushes(
        keymap,
        "brushes/essentials_brushes-mesh_sculpt.blend/Brush",
        &["Draw", "Clay", "Smooth", "Grab", "Pinch", "Crease"],
    );
}
pub fn keymap_update_mesh_vertex_paint_brushes(keymap: &mut KeyMap) {
    keymap_update_brushes(
        keymap,
        "brushes/essentials_brushes-mesh_vertex_paint.blend/Brush",
        &["Paint Hard", "Paint Soft", "Smear", "Blur"],
    );
}
pub fn keymap_update_mesh_weight_paint_brushes(keymap: &mut KeyMap) {
    keymap_update_brushes(
        keymap,
        "brushes/essentials_brushes-mesh_weight_paint.blend/Brush",
        &["Paint", "Blur", "Average", "Smear"],
    );
}
pub fn keymap_update_mesh_texture_paint_brushes(keymap: &mut KeyMap) {
    keymap_update_brushes(
        keymap,
        "brushes/essentials_brushes-mesh_texture_paint.blend/Brush",
        &["TexDraw", "TexDraw Soft", "Fill", "Clone"],
    );
}

/// `blo_do_versions_userdef` (dispatch subset): theme, keymap cleanups and
/// preference clamps, each behind its version gate.
pub fn blo_do_versions_userdef(userdef: &mut UserDef) {
    // Themes are versioned against the file version, then the version is
    // conceptually current for later blocks.
    let version_snapshot = UserDef {
        versionfile: userdef.versionfile,
        subversionfile: userdef.subversionfile,
        ..Default::default()
    };
    for theme in userdef.themes.iter_mut() {
        do_versions_theme(&version_snapshot, theme);
    }
    if userdef.older_than(280, 0) {
        for keymap in userdef.keymaps.iter_mut() {
            for item in keymap.items.iter_mut() {
                do_version_select_mouse(&version_snapshot_with_flag(userdef), item);
            }
        }
    }
    if userdef.older_than(300, 0) {
        for keymap in userdef.keymaps.iter_mut() {
            for item in keymap.items.iter_mut() {
                do_version_keyframe_jump(item);
                keymap_item_update_tweak_event(item);
            }
            keymap
                .items
                .retain(|item| !keymap_item_has_invalid_wm_context_data_path(item));
        }
    }
    // Brush keymaps follow the essentials asset layout.
    for keymap in userdef.keymaps.iter_mut() {
        match keymap.name.as_str() {
            "Sculpt" => keymap_update_mesh_sculpt_brushes(keymap),
            "Vertex Paint" => keymap_update_mesh_vertex_paint_brushes(keymap),
            "Weight Paint" => keymap_update_mesh_weight_paint_brushes(keymap),
            "Image Paint" => keymap_update_mesh_texture_paint_brushes(keymap),
            _ => {}
        }
    }
    // Preference sanity clamps applied on load.
    if userdef.dpi == 0 {
        userdef.dpi = 72;
    }
    if userdef.pixelsize == 0.0 {
        userdef.pixelsize = 1.0;
    }
    if userdef.wheellinescroll == 0 {
        userdef.wheellinescroll = 3;
    }
}

fn version_snapshot_with_flag(userdef: &UserDef) -> UserDef {
    UserDef { flag: userdef.flag, ..Default::default() }
}

/// `BLO_sanitize_experimental_features_userpref_blend`: experimental
/// settings only survive in alpha builds; otherwise zero them (remote
/// asset libraries is forced on pending its ship decision).
pub fn blo_sanitize_experimental_features_userpref_blend(
    userdef: &mut UserDef,
    is_alpha_build: bool,
    with_experimental_features: bool,
) {
    if with_experimental_features && is_alpha_build {
        return;
    }
    for flag in userdef.experimental.flags.iter_mut() {
        *flag = false;
    }
    userdef.experimental.use_remote_asset_libraries = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_mouse_resolves_by_preference() {
        let left_user = UserDef { flag: USER_LMOUSESELECT, ..Default::default() };
        let mut kmi = KeyMapItem { event_type: SELECTMOUSE, ..Default::default() };
        do_version_select_mouse(&left_user, &mut kmi);
        assert_eq!(kmi.event_type, LEFTMOUSE);
        let right_user = UserDef::default();
        let mut tweak = KeyMapItem { event_type: EVT_TWEAK_S, ..Default::default() };
        do_version_select_mouse(&right_user, &mut tweak);
        assert_eq!(tweak.event_type, RIGHTMOUSE);
        assert_eq!(tweak.val, KM_PRESS_DRAG);
    }

    #[test]
    fn tweak_event_becomes_click_drag() {
        let mut kmi = KeyMapItem {
            event_type: EVT_TWEAK_L,
            val: KM_DIRECTION_N,
            ..Default::default()
        };
        keymap_item_update_tweak_event(&mut kmi);
        assert_eq!(kmi.event_type, LEFTMOUSE);
        assert_eq!(kmi.direction, KM_DIRECTION_N);
        assert_eq!(kmi.val, KM_PRESS_DRAG);
    }

    #[test]
    fn invalid_context_path_and_keyframe_jump() {
        let bad = KeyMapItem {
            idname: "WM_OT_context_toggle".into(),
            data_path: Some("(null).show_gizmo".into()),
            ..Default::default()
        };
        assert!(keymap_item_has_invalid_wm_context_data_path(&bad));
        let mut jump = KeyMapItem { idname: "GRAPH_OT_keyframe_jump".into(), ..Default::default() };
        do_version_keyframe_jump(&mut jump);
        assert_eq!(jump.idname, "SCREEN_OT_keyframe_jump");
    }

    #[test]
    fn theme_migration_preserves_custom_colors() {
        let userdef = UserDef { versionfile: 300, subversionfile: 0, ..Default::default() };
        let mut theme = Theme::default();
        theme.set("view3d.grid", [0x33, 0x33, 0x33, 0xff]); // old default
        theme.set("ui.text", [0x12, 0x34, 0x56, 0xff]); // custom
        do_versions_theme(&userdef, &mut theme);
        assert_eq!(theme.get("view3d.grid"), Some([0x3a, 0x3a, 0x3a, 0xff]));
        assert_eq!(theme.get("ui.text"), Some([0x12, 0x34, 0x56, 0xff]));
    }

    #[test]
    fn experimental_sanitization() {
        let mut userdef = UserDef::default();
        userdef.experimental.flags = vec![true, true];
        blo_sanitize_experimental_features_userpref_blend(&mut userdef, false, true);
        assert_eq!(userdef.experimental.flags, vec![false, false]);
        assert!(userdef.experimental.use_remote_asset_libraries);
        let mut alpha = UserDef::default();
        alpha.experimental.flags = vec![true];
        blo_sanitize_experimental_features_userpref_blend(&mut alpha, true, true);
        assert_eq!(alpha.experimental.flags, vec![true]);
    }

    #[test]
    fn brush_keymap_sync() {
        let mut keymap = KeyMap { name: "Sculpt".into(), items: Vec::new() };
        keymap_update_mesh_sculpt_brushes(&mut keymap);
        let count = keymap.items.len();
        keymap_update_mesh_sculpt_brushes(&mut keymap); // idempotent
        assert_eq!(keymap.items.len(), count);
        assert!(count >= 6);
    }
}
