//! Rust mirror of upstream `blendfile.cc` (commit 7d892b4e): blend-file
//! path handling, load setup (UI/undo modes, reusing old-Main data),
//! preferences read/write defaults, workspace config, and the partial-write
//! (copy/paste buffer) context.
//!
//! Self-contained model over ID records. Omitted (named): the `BLO_*` DNA
//! reader/writer (injected as closures), window-manager/screen runtime
//! refresh internals, colour-management file-read post-processing, and
//! depsgraph tagging. The decision logic and ID bookkeeping of this file
//! are implemented.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blendfile.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2385;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: BLO DNA read/write and WM runtime refresh omitted/injected";

use std::collections::{HashMap, HashSet};
use std::path::Path;

pub const BLO_EMBEDDED_STARTUP_BLEND: &str = "<startup.blend>";
pub const USER_SCRIPT_AUTOEXEC_DISABLE: i32 = 1 << 0;
pub const G_FILE_NO_UI: i32 = 1 << 1;
pub const G_FILE_ASSET_EDIT_FILE: i32 = 1 << 2;
pub const BLO_READ_SKIP_USERDEF: u32 = 1 << 0;
pub const BLO_READ_SKIP_DATA: u32 = 1 << 1;

/// Current blend-file format version (`BLENDER_FILE_VERSION`/`_SUBVERSION`
/// at the scaffolded commit; only ordering matters here).
pub const BLENDER_FILE_VERSION: i32 = 500;
pub const BLENDER_FILE_SUBVERSION: i32 = 0;

/* ------------------------------------------------------------------ */
/* ID / Main model.                                                    */

/// A data-block reduced to what blend-file setup manipulates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id {
    /// Two-letter ID code, e.g. `"OB"`, `"SC"`, `"WM"`, `"WS"`, `"BR"`.
    pub code: String,
    /// Name without the type prefix.
    pub name: String,
    /// Absolute library filepath when linked.
    pub library: Option<String>,
    pub session_uid: u32,
    pub users: i32,
    pub fake_user: bool,
    pub clipboard_mark: bool,
    /// Editable asset data kept across file loads.
    pub is_editable_asset: bool,
    /// Pinned file-local grease-pencil brush material.
    pub is_pinned_brush_material: bool,
    pub is_embedded: bool,
    pub is_liboverride: bool,
    /// Dependencies as (code, name, library) keys.
    pub dependencies: Vec<IdKey>,
}

impl Id {
    pub fn new(code: &str, name: &str) -> Self {
        Self {
            code: code.to_owned(),
            name: name.to_owned(),
            ..Default::default()
        }
    }
    pub fn key(&self) -> IdKey {
        (self.code.clone(), self.name.clone(), self.library.clone())
    }
    pub fn is_linked(&self) -> bool {
        self.library.is_some()
    }
}

pub type IdKey = (String, String, Option<String>);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Main {
    pub filepath: String,
    pub ids: Vec<Id>,
    pub versionfile: i32,
    pub subversionfile: i32,
    pub is_read_invalid: bool,
    pub is_asset_edit_file: bool,
    /// Scene render output paths (`Scene::r.pic`), cleaned on load.
    pub scene_render_paths: Vec<String>,
    /// All file paths owned by IDs, cleaned on load.
    pub id_paths: Vec<String>,
}

impl Main {
    pub fn find(&self, key: &IdKey) -> Option<usize> {
        self.ids.iter().position(|id| &id.key() == key)
    }
    pub fn find_by_name_lib(&self, code: &str, name: &str, library: Option<&str>) -> Option<usize> {
        self.ids.iter().position(|id| {
            id.code == code && id.name == name && id.library.as_deref() == library
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportList {
    pub reports: Vec<(bool, String)>,
}

impl ReportList {
    pub fn warning(&mut self, message: String) {
        self.reports.push((true, message));
    }
    pub fn prepend(&mut self, message: String) {
        self.reports.insert(0, (true, message));
    }
}

/* ------------------------------------------------------------------ */
/* Blend/library paths.                                                */

/// `BKE_blendfile_extension_check`.
pub fn bke_blendfile_extension_check(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".blend", ".ble", ".blend.gz"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

/// Result of `BKE_blendfile_library_path_explode`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryPathParts {
    pub dir: String,
    pub group: Option<String>,
    pub name: Option<String>,
}

/// `BKE_blendfile_library_path_explode`: walk up until an existing blend
/// file (or the embedded startup file) is found; the next component is the
/// group and the rest is the data name (which may contain slashes).
pub fn bke_blendfile_library_path_explode(path: &str) -> Option<LibraryPathParts> {
    if Path::new(path).is_dir() {
        return None;
    }
    // Split into components, trying progressively shorter prefixes.
    let mut prefix_end = path.len();
    loop {
        let Some(slash) = path[..prefix_end].rfind('/') else {
            return None;
        };
        let dir = &path[..slash];
        if (bke_blendfile_extension_check(dir) && Path::new(dir).is_file())
            || dir == BLO_EMBEDDED_STARTUP_BLEND
        {
            let rest = &path[slash + 1..];
            let (group, name) = match rest.split_once('/') {
                Some((group, name)) => (
                    (!group.is_empty()).then(|| group.to_owned()),
                    (!name.is_empty()).then(|| name.to_owned()),
                ),
                None => ((!rest.is_empty()).then(|| rest.to_owned()), None),
            };
            return Some(LibraryPathParts {
                dir: dir.to_owned(),
                group,
                name,
            });
        }
        if slash == 0 {
            return None;
        }
        prefix_end = slash;
    }
}

/// `BKE_blendfile_is_readable`: the file exists and starts with a blend
/// header (plain `BLENDER` magic or gzip-compressed).
pub fn bke_blendfile_is_readable(path: &str, reports: &mut ReportList) -> bool {
    match std::fs::read(path) {
        Ok(bytes) => {
            let readable = bytes.starts_with(b"BLENDER")
                || bytes.starts_with(&[0x1f, 0x8b]);
            if !readable {
                reports.warning(format!("'{path}' is not a blend file"));
            }
            readable
        }
        Err(err) => {
            reports.warning(format!("Cannot open '{path}': {err}"));
            false
        }
    }
}

/* ------------------------------------------------------------------ */
/* Path cleaning and scene visibility.                                 */

fn slash_native(path: &str) -> String {
    if cfg!(windows) {
        path.replace('/', "\\")
    } else {
        path.replace('\\', "/")
    }
}

/// `foreach_path_clean_cb`: returns whether the path changed.
pub fn foreach_path_clean_cb(path: &mut String) -> bool {
    let cleaned = slash_native(path);
    if cleaned != *path {
        *path = cleaned;
        true
    } else {
        false
    }
}

/// `clean_paths`: make every ID path and scene render path OS-native.
pub fn clean_paths(main: &mut Main) {
    for path in &mut main.id_paths {
        foreach_path_clean_cb(path);
    }
    for path in &mut main.scene_render_paths {
        *path = slash_native(path);
    }
}

/// A window, reduced to the scene it shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Window {
    pub scene: Option<String>,
    pub screen: Option<String>,
    pub view_layer: Option<String>,
}

/// `wm_scene_is_visible`.
pub fn wm_scene_is_visible(windows: &[Window], scene: &str) -> bool {
    windows.iter().any(|win| win.scene.as_deref() == Some(scene))
}

/* ------------------------------------------------------------------ */
/* User preferences.                                                   */

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserDef {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub flag: i32,
    pub addons: Vec<String>,
    pub themes: usize,
    pub fontdir: String,
    pub memcachelimit: i32,
    pub asset_shelves_enabled: Vec<(String, String)>,
}

/// `setup_app_userdef`: preferences embedded in a blend file are adopted
/// (themes only, upstream) but script auto-execution is always disabled —
/// a blend file must never silently enable it.
pub fn setup_app_userdef(
    embedded_user: &mut Option<UserDef>,
    global_flag: &mut i32,
) -> Option<UserDef> {
    let taken = embedded_user.take()?;
    *global_flag |= USER_SCRIPT_AUTOEXEC_DISABLE;
    Some(taken)
}

/// `blendfile_userdef_take_valid`.
fn blendfile_userdef_take_valid(bfd: &mut BlendFileData) -> Option<UserDef> {
    let userdef = bfd.user.take()?;
    if bfd.main.is_read_invalid {
        return None;
    }
    Some(userdef)
}

/// `BKE_blendfile_userdef_from_defaults`.
pub fn bke_blendfile_userdef_from_defaults(
    font_folder: Option<&str>,
    system_memory_mb: i32,
    python_security: bool,
) -> UserDef {
    let mut userdef = UserDef {
        versionfile: BLENDER_FILE_VERSION,
        subversionfile: BLENDER_FILE_SUBVERSION,
        addons: [
            "io_anim_bvh",
            "io_curve_svg",
            "io_mesh_uv_layout",
            "io_scene_fbx",
            "io_scene_gltf2",
            "cycles",
            "pose_library",
            "bl_pkg",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
        themes: 1,
        fontdir: "//".to_owned(),
        memcachelimit: i32::MAX,
        ..Default::default()
    };
    if python_security {
        userdef.flag |= USER_SCRIPT_AUTOEXEC_DISABLE;
    } else {
        userdef.flag &= !USER_SCRIPT_AUTOEXEC_DISABLE;
    }
    if let Some(folder) = font_folder {
        userdef.fontdir = if folder.ends_with('/') {
            folder.to_owned()
        } else {
            format!("{folder}/")
        };
    }
    userdef.memcachelimit = (system_memory_mb / 2).min(userdef.memcachelimit);
    for (shelf, catalog) in [
        ("VIEW3D_AST_brush_sculpt", "Brushes/Mesh Sculpt/General"),
        ("VIEW3D_AST_brush_sculpt", "Brushes/Mesh Sculpt/Paint"),
        ("VIEW3D_AST_brush_sculpt", "Brushes/Mesh Sculpt/Simulation"),
        ("IMAGE_AST_brush_paint", "Brushes/Mesh Texture Paint/Basic"),
        ("IMAGE_AST_brush_paint", "Brushes/Mesh Texture Paint/Erase"),
        ("IMAGE_AST_brush_paint", "Brushes/Mesh Texture Paint/Pixel Art"),
        ("IMAGE_AST_brush_paint", "Brushes/Mesh Texture Paint/Utilities"),
        ("VIEW3D_AST_brush_texture_paint", "Brushes/Mesh Texture Paint/Basic"),
        ("VIEW3D_AST_brush_texture_paint", "Brushes/Mesh Texture Paint/Erase"),
        ("VIEW3D_AST_brush_texture_paint", "Brushes/Mesh Texture Paint/Pixel Art"),
        ("VIEW3D_AST_brush_texture_paint", "Brushes/Mesh Texture Paint/Utilities"),
        ("VIEW3D_AST_brush_gpencil_paint", "Brushes/Grease Pencil Draw/Draw"),
        ("VIEW3D_AST_brush_gpencil_paint", "Brushes/Grease Pencil Draw/Erase"),
        ("VIEW3D_AST_brush_gpencil_paint", "Brushes/Grease Pencil Draw/Utilities"),
        ("VIEW3D_AST_brush_gpencil_sculpt", "Brushes/Grease Pencil Sculpt/Contrast"),
        ("VIEW3D_AST_brush_gpencil_sculpt", "Brushes/Grease Pencil Sculpt/Transform"),
        ("VIEW3D_AST_brush_gpencil_sculpt", "Brushes/Grease Pencil Sculpt/Utilities"),
        ("NODE_AST_compositor", "Camera & Lens Effects"),
        ("NODE_AST_compositor", "Creative"),
        ("NODE_AST_compositor", "Utilities"),
        ("NODE_AST_compositor", "Compositing/Camera & Lens Effects"),
        ("NODE_AST_compositor", "Compositing/Creative"),
        ("NODE_AST_compositor", "Compositing/Utilities"),
    ] {
        userdef
            .asset_shelves_enabled
            .push((shelf.to_owned(), catalog.to_owned()));
    }
    userdef
}

/* ------------------------------------------------------------------ */
/* Reusing old-Main data across a file load.                           */

/// `ReuseOldBMainData`: remapping from old-Main IDs to new-Main IDs.
#[derive(Clone, Debug, Default)]
pub struct ReuseOldBMainData {
    pub remapper: HashMap<IdKey, IdKey>,
    pub is_libraries_remapped: bool,
}

impl ReuseOldBMainData {
    /// `reuse_bmain_data_remapper_ensure`: also remap libraries that exist
    /// in both Mains (same absolute filepath).
    pub fn remapper_ensure(&mut self, old_main: &Main, new_main: &Main) {
        if self.is_libraries_remapped {
            return;
        }
        self.is_libraries_remapped = true;
        let new_libraries: HashSet<&str> = new_main
            .ids
            .iter()
            .filter(|id| id.code == "LI")
            .map(|id| id.name.as_str())
            .collect();
        for id in &old_main.ids {
            if id.code == "LI" && new_libraries.contains(id.name.as_str()) {
                self.remapper.insert(id.key(), id.key());
            }
        }
    }

    /// `reuse_bmain_data_remapper_is_id_remapped`.
    pub fn is_id_remapped(&self, id: &Id) -> bool {
        self.remapper.contains_key(&id.key())
    }

    /// `reuse_bmain_data_dependencies_new_library_get`: the new-Main library
    /// matching an old library path, if any.
    pub fn dependencies_new_library_get<'a>(
        &self,
        new_main: &'a Main,
        old_library_path: &str,
    ) -> Option<&'a Id> {
        new_main
            .ids
            .iter()
            .find(|id| id.code == "LI" && id.name == old_library_path)
    }
}

/// `reuse_bmain_move_id`: move one ID from old to new Main, replacing a
/// same-key ID in the new Main and recording the remap. Returns success.
pub fn reuse_bmain_move_id(
    reuse: &mut ReuseOldBMainData,
    old_main: &mut Main,
    new_main: &mut Main,
    key: &IdKey,
) -> bool {
    let Some(old_index) = old_main.find(key) else {
        return false;
    };
    let id = old_main.ids.remove(old_index);
    if let Some(new_index) = new_main.find(key) {
        new_main.ids[new_index] = id;
    } else {
        new_main.ids.push(id);
    }
    reuse.remapper.insert(key.clone(), key.clone());
    true
}

/// `swap_old_bmain_data_for_blendfile`: move every ID of `id_code` from the
/// old Main into the new one (UI data kept across loads).
pub fn swap_old_bmain_data_for_blendfile(
    reuse: &mut ReuseOldBMainData,
    old_main: &mut Main,
    new_main: &mut Main,
    id_code: &str,
) {
    let keys: Vec<IdKey> = old_main
        .ids
        .iter()
        .filter(|id| id.code == id_code)
        .map(Id::key)
        .collect();
    for key in keys {
        reuse_bmain_move_id(reuse, old_main, new_main, &key);
    }
}

/// `swap_wm_data_for_blendfile`: the window manager always comes from the
/// old Main; screens/workspaces only when not loading UI.
pub fn swap_wm_data_for_blendfile(
    reuse: &mut ReuseOldBMainData,
    old_main: &mut Main,
    new_main: &mut Main,
    load_ui: bool,
) {
    swap_old_bmain_data_for_blendfile(reuse, old_main, new_main, "WM");
    if !load_ui {
        for code in ["WS", "SR"] {
            swap_old_bmain_data_for_blendfile(reuse, old_main, new_main, code);
        }
    }
}

/// Rewrite dependencies of moved IDs through the remapper, resolving
/// name/library matches in the new Main (`swap_old_bmain_data_dependencies
/// _process` and its callback).
pub fn swap_old_bmain_data_dependencies_process(
    reuse: &ReuseOldBMainData,
    new_main: &mut Main,
    id_code: &str,
) {
    let existing: HashSet<IdKey> = new_main.ids.iter().map(Id::key).collect();
    for id in &mut new_main.ids {
        if id.code != id_code {
            continue;
        }
        for dependency in &mut id.dependencies {
            if let Some(mapped) = reuse.remapper.get(dependency) {
                *dependency = mapped.clone();
            } else if !existing.contains(dependency) {
                // Match by name in the new Main, dropping the library when
                // the data became local.
                let local_key = (dependency.0.clone(), dependency.1.clone(), None);
                if existing.contains(&local_key) {
                    *dependency = local_key;
                }
            }
        }
    }
}

/// `reuse_editable_asset_needed`: any editable-asset ID in the old Main.
pub fn reuse_editable_asset_needed(old_main: &Main) -> bool {
    old_main.ids.iter().any(|id| id.is_editable_asset)
}

/// `reuse_editable_asset_bmain_data_for_blendfile`: keep editable assets of
/// one ID type from the old Main.
pub fn reuse_editable_asset_bmain_data_for_blendfile(
    reuse: &mut ReuseOldBMainData,
    old_main: &mut Main,
    new_main: &mut Main,
    id_code: &str,
) {
    let keys: Vec<IdKey> = old_main
        .ids
        .iter()
        .filter(|id| id.code == id_code && id.is_editable_asset)
        .map(Id::key)
        .collect();
    for key in keys {
        reuse_bmain_move_id(reuse, old_main, new_main, &key);
    }
}

/// `unpin_file_local_grease_pencil_brush_materials`.
pub fn unpin_file_local_grease_pencil_brush_materials(main: &mut Main) {
    for id in &mut main.ids {
        if id.is_pinned_brush_material && !id.is_linked() {
            id.is_pinned_brush_material = false;
        }
    }
}

/// `reuse_bmain_data_invalid_local_usages_fix`: a local ID must not be used
/// through a library; dependencies of linked IDs pointing at local IDs that
/// were not remapped are dropped. Returns how many were fixed.
pub fn reuse_bmain_data_invalid_local_usages_fix(
    reuse: &ReuseOldBMainData,
    new_main: &mut Main,
) -> usize {
    let local_keys: HashSet<IdKey> = new_main
        .ids
        .iter()
        .filter(|id| !id.is_linked())
        .map(Id::key)
        .collect();
    let mut fixed = 0;
    for id in &mut new_main.ids {
        if !id.is_linked() {
            continue;
        }
        let before = id.dependencies.len();
        id.dependencies.retain(|dependency| {
            !local_keys.contains(dependency) || reuse.remapper.contains_key(dependency)
        });
        fixed += before - id.dependencies.len();
    }
    fixed
}

/* ------------------------------------------------------------------ */
/* Window/data consistency.                                            */

/// `view3d_data_consistency_ensure` / `wm_data_consistency_ensure`: every
/// window must show an existing scene/screen/view-layer; fall back to the
/// first available ones.
pub fn wm_data_consistency_ensure(windows: &mut [Window], main: &Main) {
    let first_scene = main
        .ids
        .iter()
        .find(|id| id.code == "SC")
        .map(|id| id.name.clone());
    let first_screen = main
        .ids
        .iter()
        .find(|id| id.code == "SR")
        .map(|id| id.name.clone());
    let scene_names: HashSet<&str> = main
        .ids
        .iter()
        .filter(|id| id.code == "SC")
        .map(|id| id.name.as_str())
        .collect();
    let screen_names: HashSet<&str> = main
        .ids
        .iter()
        .filter(|id| id.code == "SR")
        .map(|id| id.name.as_str())
        .collect();
    for window in windows {
        if window
            .scene
            .as_deref()
            .is_none_or(|scene| !scene_names.contains(scene))
        {
            window.scene = first_scene.clone();
        }
        if window
            .screen
            .as_deref()
            .is_none_or(|screen| !screen_names.contains(screen))
        {
            window.screen = first_screen.clone();
        }
        if window.view_layer.is_none() && window.scene.is_some() {
            window.view_layer = Some("ViewLayer".to_owned());
        }
    }
}

/* ------------------------------------------------------------------ */
/* Load setup.                                                         */

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlendFileReadParams {
    pub skip_flags: u32,
    pub is_startup: bool,
    pub is_factory_settings: bool,
    /// Undo step direction present (`STEP_INVALID` upstream when absent).
    pub is_undo: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlendFileData {
    pub main: Main,
    pub user: Option<UserDef>,
    pub fileflags: i32,
    pub curscene: Option<String>,
    pub curscreen: Option<String>,
    pub cur_view_layer: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupMode {
    LoadUi,
    LoadUiOff,
    LoadUndo,
}

/// Mode decision of `setup_app_data`, with its warnings.
pub fn setup_mode(
    bfd: &mut BlendFileData,
    params: &BlendFileReadParams,
    global_fileflags: i32,
    reports: &mut ReportList,
) -> SetupMode {
    if params.is_undo {
        debug_assert!(bfd.curscene.is_some());
        SetupMode::LoadUndo
    } else if bfd.fileflags & G_FILE_ASSET_EDIT_FILE != 0 {
        reports.warning(
            "This file is managed by the asset system, you cannot overwrite it \
             (using \"Save As\" is possible)"
                .to_owned(),
        );
        bfd.fileflags &= !G_FILE_ASSET_EDIT_FILE;
        SetupMode::LoadUiOff
    } else if bfd.curscreen.is_none() || bfd.curscene.is_none() {
        reports.warning("Library file, loading empty scene".to_owned());
        SetupMode::LoadUiOff
    } else if global_fileflags & G_FILE_NO_UI != 0 {
        SetupMode::LoadUiOff
    } else {
        SetupMode::LoadUi
    }
}

/// `setup_app_data` (ID-level parts): clean paths, swap WM/UI data, reuse
/// editable assets, fix invalid local usages. Returns the mode used.
pub fn setup_app_data(
    old_main: &mut Main,
    bfd: &mut BlendFileData,
    params: &BlendFileReadParams,
    global_fileflags: i32,
    reports: &mut ReportList,
) -> SetupMode {
    let mode = setup_mode(bfd, params, global_fileflags, reports);
    if mode != SetupMode::LoadUndo {
        clean_paths(&mut bfd.main);
        let reuse_editable_assets =
            !params.is_factory_settings && reuse_editable_asset_needed(old_main);
        let mut reuse = ReuseOldBMainData::default();
        reuse.remapper_ensure(old_main, &bfd.main);
        swap_wm_data_for_blendfile(&mut reuse, old_main, &mut bfd.main, mode == SetupMode::LoadUi);
        swap_old_bmain_data_dependencies_process(&mut reuse, &mut bfd.main, "WM");
        if mode != SetupMode::LoadUi {
            for code in ["WS", "SR"] {
                swap_old_bmain_data_dependencies_process(&mut reuse, &mut bfd.main, code);
            }
        }
        if reuse_editable_assets {
            unpin_file_local_grease_pencil_brush_materials(&mut bfd.main);
            let codes: Vec<String> = old_main
                .ids
                .iter()
                .filter(|id| id.is_editable_asset)
                .map(|id| id.code.clone())
                .collect();
            for code in codes {
                reuse_editable_asset_bmain_data_for_blendfile(
                    &mut reuse,
                    old_main,
                    &mut bfd.main,
                    &code,
                );
            }
        }
        reuse_bmain_data_invalid_local_usages_fix(&reuse, &mut bfd.main);
    }
    mode
}

/// `setup_app_blend_file_data`.
pub fn setup_app_blend_file_data(
    old_main: &mut Main,
    bfd: &mut BlendFileData,
    params: &BlendFileReadParams,
    global_fileflags: &mut i32,
    reports: &mut ReportList,
) -> Option<SetupMode> {
    if params.skip_flags & BLO_READ_SKIP_USERDEF == 0 {
        setup_app_userdef(&mut bfd.user, global_fileflags);
    }
    if params.skip_flags & BLO_READ_SKIP_DATA == 0 {
        return Some(setup_app_data(
            old_main,
            bfd,
            params,
            *global_fileflags,
            reports,
        ));
    }
    None
}

/// `handle_subversion_warning`.
pub fn handle_subversion_warning(main: &Main, reports: &mut ReportList) {
    if main.versionfile > BLENDER_FILE_VERSION
        || (main.versionfile == BLENDER_FILE_VERSION
            && main.subversionfile > BLENDER_FILE_SUBVERSION)
    {
        reports.warning(format!(
            "File written by newer Blender binary ({}.{}), expect loss of data!",
            main.versionfile, main.subversionfile
        ));
    }
}

/// `BKE_blendfile_read_setup_readfile`: returns false when the file was
/// critically corrupt and nothing was set up.
pub fn bke_blendfile_read_setup_readfile(
    old_main: &mut Main,
    bfd: &mut BlendFileData,
    params: &BlendFileReadParams,
    global_fileflags: &mut i32,
    reports: &mut ReportList,
    startup_update_defaults: bool,
) -> bool {
    if bfd.main.is_read_invalid {
        reports.prepend(
            "File could not be read, critical data corruption detected".to_owned(),
        );
        return false;
    }
    let _ = startup_update_defaults; // BLO_update_defaults_startup_blend: omitted.
    setup_app_blend_file_data(old_main, bfd, params, global_fileflags, reports);
    true
}

/// `BKE_blendfile_read_setup_undo`.
pub fn bke_blendfile_read_setup_undo(
    old_main: &mut Main,
    bfd: &mut BlendFileData,
    params: &BlendFileReadParams,
    global_fileflags: &mut i32,
    reports: &mut ReportList,
) -> bool {
    bke_blendfile_read_setup_readfile(
        old_main,
        bfd,
        params,
        global_fileflags,
        reports,
        false,
    )
}

/// Shared tail of the `BKE_blendfile_read*` family: invalid data is freed
/// and reported as failure.
fn finish_read(
    bfd: Option<BlendFileData>,
    reports: &mut ReportList,
    failure_prefix: String,
    warn_subversion: bool,
) -> Option<BlendFileData> {
    match bfd {
        Some(bfd) if bfd.main.is_read_invalid => {
            reports.prepend(failure_prefix);
            None
        }
        Some(bfd) => {
            if warn_subversion {
                handle_subversion_warning(&bfd.main, reports);
            }
            Some(bfd)
        }
        None => {
            reports.prepend(failure_prefix);
            None
        }
    }
}

/// `BKE_blendfile_read`; `reader` stands in for `BLO_read_from_file`.
pub fn bke_blendfile_read<F>(
    filepath: &str,
    params: &BlendFileReadParams,
    reports: &mut ReportList,
    mut reader: F,
) -> Option<BlendFileData>
where
    F: FnMut(&str, u32) -> Option<BlendFileData>,
{
    let bfd = reader(filepath, params.skip_flags);
    finish_read(
        bfd,
        reports,
        format!("Loading \"{filepath}\" failed: "),
        true,
    )
}

/// `BKE_blendfile_read_from_memory`.
pub fn bke_blendfile_read_from_memory<F>(
    file_buf: &[u8],
    params: &BlendFileReadParams,
    reports: &mut ReportList,
    mut reader: F,
) -> Option<BlendFileData>
where
    F: FnMut(&[u8], u32) -> Option<BlendFileData>,
{
    let bfd = reader(file_buf, params.skip_flags);
    finish_read(bfd, reports, "Loading failed: ".to_owned(), false)
}

/// `BKE_blendfile_read_from_memfile`.
pub fn bke_blendfile_read_from_memfile<F>(
    main: &Main,
    params: &BlendFileReadParams,
    reports: &mut ReportList,
    mut reader: F,
) -> Option<BlendFileData>
where
    F: FnMut(&str, &BlendFileReadParams) -> Option<BlendFileData>,
{
    let bfd = reader(&main.filepath, params);
    finish_read(bfd, reports, "Loading failed: ".to_owned(), false)
}

/// `BKE_blendfile_read_make_empty`: delete everything except scenes,
/// screens, window managers and workspaces.
pub fn bke_blendfile_read_make_empty(main: &mut Main) {
    main.ids
        .retain(|id| matches!(id.code.as_str(), "SC" | "SR" | "WM" | "WS"));
}

/* ------------------------------------------------------------------ */
/* Preferences and workspace config IO (writer/reader injected).       */

/// `BKE_blendfile_userdef_read`.
pub fn bke_blendfile_userdef_read<F>(filepath: &str, mut reader: F) -> Option<UserDef>
where
    F: FnMut(&str) -> Option<BlendFileData>,
{
    let mut bfd = reader(filepath)?;
    blendfile_userdef_take_valid(&mut bfd)
}

/// `BKE_blendfile_userdef_read_from_memory`.
pub fn bke_blendfile_userdef_read_from_memory<F>(
    file_buf: &[u8],
    mut reader: F,
) -> Option<UserDef>
where
    F: FnMut(&[u8]) -> Option<BlendFileData>,
{
    let mut bfd = reader(file_buf)?;
    blendfile_userdef_take_valid(&mut bfd)
}

/// `BKE_blendfile_userdef_write`: write a Main containing only userdef.
pub fn bke_blendfile_userdef_write<F>(
    filepath: &str,
    userdef: &UserDef,
    mut writer: F,
) -> bool
where
    F: FnMut(&str, &Main, Option<&UserDef>, bool) -> bool,
{
    writer(filepath, &Main::default(), Some(userdef), true)
}

/// `BKE_blendfile_userdef_write_app_template`: missing template file is not
/// an error (defaults are used instead).
pub fn bke_blendfile_userdef_write_app_template<F>(
    filepath: &str,
    userdef: &UserDef,
    mut writer: F,
) -> bool
where
    F: FnMut(&str, &Main, Option<&UserDef>, bool) -> bool,
{
    if !Path::new(filepath).exists() {
        return true;
    }
    writer(filepath, &Main::default(), Some(userdef), true)
}

/// `BKE_blendfile_userdef_write_all`: regular preferences, plus the
/// app-template preferences when a template is active.
pub fn bke_blendfile_userdef_write_all<F>(
    regular_path: &str,
    app_template_path: Option<&str>,
    userdef: &UserDef,
    mut writer: F,
) -> bool
where
    F: FnMut(&str, &Main, Option<&UserDef>, bool) -> bool,
{
    let mut ok = bke_blendfile_userdef_write(regular_path, userdef, &mut writer);
    if let Some(template_path) = app_template_path {
        ok &= bke_blendfile_userdef_write_app_template(template_path, userdef, &mut writer);
    }
    ok
}

/// `WorkspaceConfigFileData`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceConfigFileData {
    pub workspaces: Vec<Id>,
}

/// `BKE_blendfile_workspace_config_read`.
pub fn bke_blendfile_workspace_config_read<F>(
    filepath: &str,
    mut reader: F,
) -> Option<WorkspaceConfigFileData>
where
    F: FnMut(&str) -> Option<BlendFileData>,
{
    let bfd = reader(filepath)?;
    if bfd.main.is_read_invalid {
        return None;
    }
    Some(WorkspaceConfigFileData {
        workspaces: bfd
            .main
            .ids
            .into_iter()
            .filter(|id| id.code == "WS")
            .collect(),
    })
}

/// `BKE_blendfile_workspace_config_data_free`.
pub fn bke_blendfile_workspace_config_data_free(data: WorkspaceConfigFileData) {
    drop(data);
}

/* ------------------------------------------------------------------ */
/* Partial write context (copy/paste buffers, asset writing).          */

pub mod partial_write {
    use super::*;

    pub mod operations {
        pub const ADD_DEPENDENCIES: u32 = 1 << 0;
        pub const CLEAR_DEPENDENCIES: u32 = 1 << 1;
        pub const DUPLICATE_DEPENDENCIES: u32 = 1 << 2;
        pub const SET_FAKE_USER: u32 = 1 << 3;
        pub const SET_CLIPBOARD_MARK: u32 = 1 << 4;
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct IdAddOptions {
        pub operations: u32,
    }

    /// `bke::blendfile::PartialWriteContext`: a temporary Main collecting
    /// copies of IDs (with dependencies) for writing to a partial file.
    #[derive(Clone, Debug, Default)]
    pub struct PartialWriteContext {
        pub main: Main,
        /// Session UIDs of context IDs that match reference-Main IDs.
        matching_uids: HashSet<u32>,
        /// Library absolute path -> context library name.
        libraries_map: HashMap<String, String>,
        next_uid: u32,
    }

    impl PartialWriteContext {
        pub fn new(reference_main: &Main) -> Self {
            Self {
                main: Main {
                    filepath: reference_main.filepath.clone(),
                    ..Default::default()
                },
                matching_uids: HashSet::new(),
                libraries_map: HashMap::new(),
                next_uid: 1,
            }
        }

        fn renew_uid(&mut self, id: &mut Id) {
            self.next_uid += 1;
            id.session_uid = self.next_uid;
        }

        /// `preempt_session_uid`: make `session_uid` available for the ID at
        /// `ctx_index`, renewing a colliding non-matching ID. Returns false
        /// on the critical-corruption case (another matching ID owns it).
        pub fn preempt_session_uid(&mut self, ctx_index: usize, session_uid: u32) -> bool {
            if self.matching_uids.contains(&session_uid)
                && self.main.ids[ctx_index].session_uid != session_uid
            {
                return false;
            }
            for (index, id) in self.main.ids.iter_mut().enumerate() {
                if index != ctx_index && id.session_uid == session_uid {
                    self.next_uid += 1;
                    id.session_uid = self.next_uid;
                }
            }
            self.main.ids[ctx_index].session_uid = session_uid;
            true
        }

        /// `process_added_id`.
        pub fn process_added_id(&mut self, ctx_index: usize, ops: u32) {
            if ops & operations::SET_FAKE_USER != 0 {
                self.main.ids[ctx_index].fake_user = true;
            }
            if ops & operations::SET_CLIPBOARD_MARK != 0 {
                self.main.ids[ctx_index].clipboard_mark = true;
            }
        }

        /// `ensure_library` by absolute path: find or create the context
        /// library ID, returning its name.
        pub fn ensure_library_path(&mut self, library_absolute_path: &str) -> String {
            if let Some(name) = self.libraries_map.get(library_absolute_path) {
                return name.clone();
            }
            let name = library_absolute_path.to_owned();
            self.main.ids.push(Id::new("LI", &name));
            self.libraries_map
                .insert(library_absolute_path.to_owned(), name.clone());
            name
        }

        /// `ensure_library` for an ID: linked IDs get a context library.
        pub fn ensure_library(&mut self, ctx_index: usize) -> Option<String> {
            let library = self.main.ids[ctx_index].library.clone()?;
            Some(self.ensure_library_path(&library))
        }

        /// `id_add_copy`: copy an ID into the context (dependencies are
        /// handled by `id_add`). Returns the context index.
        pub fn id_add_copy(
            &mut self,
            id: &Id,
            regenerate_session_uid: bool,
        ) -> Option<usize> {
            if self.matching_uids.contains(&id.session_uid) && !regenerate_session_uid {
                return self
                    .main
                    .ids
                    .iter()
                    .position(|ctx| ctx.session_uid == id.session_uid);
            }
            let mut copy = id.clone();
            if regenerate_session_uid {
                self.renew_uid(&mut copy);
            } else {
                self.matching_uids.insert(copy.session_uid);
            }
            self.main.ids.push(copy);
            let index = self.main.ids.len() - 1;
            self.ensure_library(index);
            Some(index)
        }

        /// `make_local`: clear the library link, preserving the session UID.
        pub fn make_local(&mut self, ctx_index: usize) {
            let uid = self.main.ids[ctx_index].session_uid;
            self.main.ids[ctx_index].library = None;
            self.main.ids[ctx_index].is_liboverride = false;
            self.preempt_session_uid(ctx_index, uid);
            self.matching_uids.insert(uid);
        }

        /// `id_add`: add an ID and, per options, its dependencies from
        /// `reference_main`. Embedded IDs are rejected (add the owner).
        pub fn id_add(
            &mut self,
            reference_main: &Main,
            id: &Id,
            options: IdAddOptions,
        ) -> Option<usize> {
            if id.is_embedded {
                return None;
            }
            if let Some(existing) = self
                .main
                .ids
                .iter()
                .position(|ctx| ctx.session_uid == id.session_uid)
            {
                if self.matching_uids.contains(&id.session_uid) {
                    return Some(existing);
                }
            }
            let clear_dependencies =
                options.operations & operations::CLEAR_DEPENDENCIES != 0;
            let add_dependencies = options.operations & operations::ADD_DEPENDENCIES != 0;
            let duplicate_dependencies =
                options.operations & operations::DUPLICATE_DEPENDENCIES != 0;
            debug_assert!(!clear_dependencies || !(add_dependencies || duplicate_dependencies));

            let index = self.id_add_copy(id, false)?;
            if clear_dependencies {
                self.main.ids[index].dependencies.clear();
            } else if add_dependencies || duplicate_dependencies {
                let dependencies = self.main.ids[index].dependencies.clone();
                for dependency in dependencies {
                    if let Some(dep_index) = reference_main.find(&dependency) {
                        let dep = reference_main.ids[dep_index].clone();
                        if duplicate_dependencies {
                            if let Some(copy_index) = self.id_add_copy(&dep, true) {
                                let new_key = self.main.ids[copy_index].key();
                                for entry in &mut self.main.ids[index].dependencies {
                                    if *entry == dependency {
                                        *entry = new_key.clone();
                                    }
                                }
                            }
                        } else {
                            self.id_add(reference_main, &dep, options);
                        }
                    }
                }
            }
            self.process_added_id(index, options.operations);
            Some(index)
        }

        /// `id_create`: create a fresh ID of a type in the context.
        pub fn id_create(&mut self, code: &str, name: &str) -> usize {
            let mut id = Id::new(code, name);
            self.renew_uid(&mut id);
            self.main.ids.push(id);
            self.main.ids.len() - 1
        }

        /// `id_delete`.
        pub fn id_delete(&mut self, key: &IdKey) {
            if let Some(index) = self.main.find(key) {
                let uid = self.main.ids[index].session_uid;
                self.matching_uids.remove(&uid);
                self.main.ids.remove(index);
            }
        }

        /// `remove_unused`: drop IDs with no users (and optionally no fake
        /// user), repeatedly until stable.
        pub fn remove_unused(&mut self, clear_extra_user: bool) {
            loop {
                let used: HashSet<IdKey> = self
                    .main
                    .ids
                    .iter()
                    .flat_map(|id| id.dependencies.iter().cloned())
                    .collect();
                let before = self.main.ids.len();
                self.main.ids.retain(|id| {
                    id.code == "LI"
                        || used.contains(&id.key())
                        || id.users > 0
                        || (!clear_extra_user && id.fake_user)
                });
                if self.main.ids.len() == before {
                    break;
                }
            }
        }

        /// `clear`.
        pub fn clear(&mut self) {
            self.main.ids.clear();
            self.matching_uids.clear();
            self.libraries_map.clear();
        }

        /// `is_valid`: no duplicate session UIDs, dependencies resolve.
        pub fn is_valid(&self) -> bool {
            let mut uids = HashSet::new();
            for id in &self.main.ids {
                if id.session_uid != 0 && !uids.insert(id.session_uid) {
                    return false;
                }
            }
            let keys: HashSet<IdKey> = self.main.ids.iter().map(Id::key).collect();
            self.main.ids.iter().all(|id| {
                id.dependencies
                    .iter()
                    .all(|dependency| keys.contains(dependency))
            })
        }

        /// `write` / `write_as_copypaste_buffer`: serialise via the injected
        /// writer after validating the context.
        pub fn write<F>(&self, filepath: &str, reports: &mut ReportList, mut writer: F) -> bool
        where
            F: FnMut(&str, &Main) -> bool,
        {
            if !self.is_valid() {
                reports.warning("Partial write context is invalid".to_owned());
                return false;
            }
            writer(filepath, &self.main)
        }

        pub fn write_as_copypaste_buffer<F>(
            &mut self,
            filepath: &str,
            reports: &mut ReportList,
            writer: F,
        ) -> bool
        where
            F: FnMut(&str, &Main) -> bool,
        {
            for index in 0..self.main.ids.len() {
                self.process_added_id(index, operations::SET_CLIPBOARD_MARK);
            }
            self.write(filepath, reports, writer)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::partial_write::*;
    use super::*;

    #[test]
    fn extension_and_explode() {
        assert!(bke_blendfile_extension_check("scene.blend"));
        assert!(bke_blendfile_extension_check("scene.blend.gz"));
        assert!(bke_blendfile_extension_check("scene.ble"));
        assert!(!bke_blendfile_extension_check("scene.blend1"));
        let parts = bke_blendfile_library_path_explode(
            "<startup.blend>/Object/Cube",
        )
        .unwrap();
        assert_eq!(parts.dir, "<startup.blend>");
        assert_eq!(parts.group.as_deref(), Some("Object"));
        assert_eq!(parts.name.as_deref(), Some("Cube"));
        // Data names may contain slashes.
        let parts = bke_blendfile_library_path_explode(
            "<startup.blend>/Object/my/cube",
        )
        .unwrap();
        assert_eq!(parts.name.as_deref(), Some("my/cube"));
        assert!(bke_blendfile_library_path_explode("/no/blend/here").is_none());
    }

    #[test]
    fn setup_modes() {
        let mut reports = ReportList::default();
        let mut bfd = BlendFileData {
            curscene: Some("Scene".into()),
            curscreen: Some("Layout".into()),
            ..Default::default()
        };
        assert_eq!(
            setup_mode(&mut bfd, &BlendFileReadParams::default(), 0, &mut reports),
            SetupMode::LoadUi
        );
        assert_eq!(
            setup_mode(
                &mut bfd,
                &BlendFileReadParams::default(),
                G_FILE_NO_UI,
                &mut reports
            ),
            SetupMode::LoadUiOff
        );
        bfd.curscreen = None;
        assert_eq!(
            setup_mode(&mut bfd, &BlendFileReadParams::default(), 0, &mut reports),
            SetupMode::LoadUiOff
        );
        let undo = BlendFileReadParams {
            is_undo: true,
            ..Default::default()
        };
        assert_eq!(setup_mode(&mut bfd, &undo, 0, &mut reports), SetupMode::LoadUndo);
    }

    #[test]
    fn swap_ui_data_and_make_empty() {
        let mut old_main = Main {
            ids: vec![
                Id::new("WM", "WinMan"),
                Id::new("SR", "Layout"),
                Id::new("OB", "Cube"),
            ],
            ..Default::default()
        };
        let mut bfd = BlendFileData {
            main: Main {
                ids: vec![Id::new("WM", "WinMan"), Id::new("OB", "Sphere")],
                ..Default::default()
            },
            curscene: Some("Scene".into()),
            curscreen: Some("Layout".into()),
            ..Default::default()
        };
        let mut reports = ReportList::default();
        let mode = setup_app_data(
            &mut old_main,
            &mut bfd,
            &BlendFileReadParams::default(),
            G_FILE_NO_UI,
            &mut reports,
        );
        assert_eq!(mode, SetupMode::LoadUiOff);
        // Screen kept from old Main because UI is not loaded from file.
        assert!(bfd.main.find_by_name_lib("SR", "Layout", None).is_some());
        assert!(bfd.main.find_by_name_lib("OB", "Sphere", None).is_some());
        assert!(bfd.main.find_by_name_lib("OB", "Cube", None).is_none());

        bke_blendfile_read_make_empty(&mut bfd.main);
        assert!(bfd.main.ids.iter().all(|id| id.code != "OB"));
    }

    #[test]
    fn userdef_defaults_and_security() {
        let userdef = bke_blendfile_userdef_from_defaults(Some("/usr/share/fonts"), 8192, false);
        assert_eq!(userdef.addons.len(), 8);
        assert_eq!(userdef.fontdir, "/usr/share/fonts/");
        assert_eq!(userdef.memcachelimit, 4096);
        assert_eq!(userdef.flag & USER_SCRIPT_AUTOEXEC_DISABLE, 0);

        let mut embedded = Some(UserDef::default());
        let mut flag = 0;
        assert!(setup_app_userdef(&mut embedded, &mut flag).is_some());
        assert_ne!(flag & USER_SCRIPT_AUTOEXEC_DISABLE, 0);
        assert!(embedded.is_none());
    }

    #[test]
    fn partial_write_context() {
        let mut reference = Main::default();
        let mut mesh = Id::new("ME", "Cube");
        mesh.session_uid = 10;
        let mut object = Id::new("OB", "Cube");
        object.session_uid = 11;
        object.dependencies.push(mesh.key());
        reference.ids = vec![mesh, object.clone()];

        let mut context = PartialWriteContext::new(&reference);
        let index = context
            .id_add(
                &reference,
                &object,
                IdAddOptions {
                    operations: operations::ADD_DEPENDENCIES
                        | operations::SET_FAKE_USER,
                },
            )
            .unwrap();
        assert_eq!(context.main.ids.len(), 2);
        assert!(context.main.ids[index].fake_user);
        assert!(context.is_valid());

        let mut reports = ReportList::default();
        assert!(context.write("/tmp/partial.blend", &mut reports, |_, main| {
            main.ids.len() == 2
        }));

        context.remove_unused(true);
        // Object has a fake user but clear_extra_user drops it, then mesh.
        assert!(context.main.ids.is_empty());
    }

    #[test]
    fn subversion_warning() {
        let mut reports = ReportList::default();
        let main = Main {
            versionfile: BLENDER_FILE_VERSION + 1,
            ..Default::default()
        };
        handle_subversion_warning(&main, &mut reports);
        assert_eq!(reports.reports.len(), 1);
        assert!(reports.reports[0].1.contains("newer Blender binary"));
    }
}
