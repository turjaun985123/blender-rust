//! Rust equivalent of upstream `wm_files.cc`: blend-file read/write,
//! homefile/factory/userpref handling, recent-file history, autosave,
//! open/save/recover operators and the close/overwrite/autorun/
//! modified-images dialogs over stand-in Main/WM/operator records.
//! BLO file IO, thumbnail rendering, UI popup construction and Python
//! callbacks are recorded actions; validation, sequencing, history and
//! autosave naming, incremental-save numbering, trust resolution and
//! operator tables are real logic.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_files.cc";
pub const ORIGINAL_LINES: u32 = 5345;
pub const STATUS: &str =
    "written-partial: BLO read/write, thumbnail capture/downscale, UI dialog construction, image saving and Python callbacks recorded, not executed; file/history/autosave/operator logic implemented";

pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 0;
pub const OPERATOR_CANCELLED: u32 = 1 << 1;
pub const OPERATOR_FINISHED: u32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: u32 = 1 << 3;
pub const OPERATOR_INTERFACE: u32 = 1 << 4;
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_INTERNAL: u32 = 1 << 8;

/// `wm_read_exotic` result codes.
pub const BKE_READ_EXOTIC_FAIL_PATH: i32 = -3;
pub const BKE_READ_EXOTIC_FAIL_FORMAT: i32 = -2;
pub const BKE_READ_EXOTIC_FAIL_OPEN: i32 = -1;
pub const BKE_READ_EXOTIC_OK_BLEND: i32 = 0;
/// `FILE_MAX` path buffer length.
pub const FILE_MAX: usize = 1024;
/// Incremental save search limit.
pub const INCREMENTAL_TRIES_LIMIT: i32 = 1000;
/// Dialog popup names.
pub const SAVE_MODIFIED_IMAGES_DIALOG: &str = "save_modified_images_popup";
pub const SAVE_FILE_OVERWRITE_DIALOG: &str = "save_file_overwrite_popup";
pub const CLOSE_FILE_DIALOG: &str = "file_close_popup";
/// `BLENDER_QUIT_FILE` / history / autosave suffixes.
pub const BLENDER_QUIT_FILE: &str = "quit.blend";
pub const BLENDER_HISTORY_FILE: &str = "recent-files.txt";
pub const CRASH_SUFFIX: &str = "_crash.blend";
pub const AUTOSAVE_SUFFIX: &str = "_autosave.blend";

/// Global/session state this file branches on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileGlobals {
    pub blendfile_path: String,
    pub file_saved: bool,
    pub modified_images_unsaved: bool,
    pub unsaved_asset_catalogs: bool,
    pub background: bool,
    pub factory_startup: bool,
    pub autoexec_enabled: bool,
    pub autoexec_override: Option<bool>,
    pub autoexec_trusted_path: bool,
    pub load_ui_pref: bool,
    pub file_no_ui_flag: bool,
    pub app_template: String,
    pub init_app_template: Option<String>,
    pub recent_files_limit: usize,
    pub recent_files: Vec<String>,
    pub recent_projects: Vec<String>,
    pub autosave_enabled: bool,
    pub autosave_time_minutes: f64,
    pub global_undo: bool,
    pub undo_autosave_compatible: bool,
    pub is_asset_edit_file: bool,
    pub asset_file_suffix: String,
    pub library_filepaths: Vec<String>,
    pub compress_pref: bool,
    pub file_compress_flag: bool,
    pub save_modified_images_always: bool,
    pub project_root: Option<String>,
    pub tempdir: String,
    pub pid: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileAction {
    Call(&'static str),
    ReportError(String),
    ReportInfo(String),
    ReportWarning(String),
    Notify(&'static str),
    WriteFile { filepath: String, compress: bool, recover: bool, copy: bool },
    ReadFile { filepath: String, load_ui: bool, use_scripts: bool },
    ReadHomefile { factory: bool, app_template_only: bool },
    WriteHomefile,
    WriteUserpref,
    ReadUserpref { factory: bool },
    AddFileSelect,
    ConfirmDialog { name: &'static str },
    CloseFileDialog,
    OverwriteDialog { filepath: String },
    AutorunWarningDialog,
    ForeignFileWarningDialog,
    SaveModifiedImagesDialog,
    HistoryWrite { entries: Vec<String> },
    AutosaveTimerBegin { timestep_secs: f64 },
    AutosaveTimerEnd,
    DeleteAutosave,
    Thumbnail { size: [i32; 2] },
    SetFileSaved(bool),
    SetBlendfilePath(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileOutcome {
    pub status: u32,
    pub actions: Vec<FileAction>,
    pub success: bool,
}

/* ---------------- Modified / unsaved state ---------------- */

/// `WM_file_tag_modified`: only the saved->modified edge notifies.
pub fn file_tag_modified(globals: &mut FileGlobals) -> Vec<FileAction> {
    let mut actions = Vec::new();
    if globals.file_saved {
        globals.file_saved = false;
        actions.push(FileAction::SetFileSaved(false));
        actions.push(FileAction::Notify("NC_WM|ND_FILEMODIFIED"));
    }
    actions
}

/// `wm_file_or_session_data_has_unsaved_changes`.
pub fn has_unsaved_changes(globals: &FileGlobals) -> bool {
    !globals.file_saved || globals.modified_images_unsaved || globals.unsaved_asset_catalogs
}

/* ---------------- Read setup (window substitution) ---------------- */

/// `BlendFileReadWMSetupData` decisions: keep the old WM, substitute
/// windows into the new WM, or use the new WM wholesale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WmSetupMode {
    KeepOld,
    SubstituteOldWindow,
    UseNew,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WmSetupData {
    pub is_read_homefile: bool,
    pub is_factory_startup: bool,
    pub mode: WmSetupMode,
    pub old_window_ids: Vec<i32>,
    pub new_window_ids: Vec<i32>,
}

/// `wm_file_read_setup_wm_init` + keep/substitute/use-new selection:
/// no old WM uses the new one; loading UI substitutes matching
/// windows; without UI the old WM (and its windows) is kept.
pub fn file_read_setup_wm_init(
    is_read_homefile: bool,
    has_old_wm: bool,
    load_ui: bool,
    old_window_ids: Vec<i32>,
    new_window_ids: Vec<i32>,
) -> WmSetupData {
    let mode = if !has_old_wm {
        WmSetupMode::UseNew
    } else if load_ui {
        WmSetupMode::SubstituteOldWindow
    } else {
        WmSetupMode::KeepOld
    };
    WmSetupData {
        is_read_homefile,
        is_factory_startup: false,
        mode,
        old_window_ids,
        new_window_ids,
    }
}

/// Window id pairing for substitution: new windows with a matching old
/// winid inherit it; unmatched new windows keep their own.
pub fn substitute_window_ids(setup: &WmSetupData) -> Vec<(i32, Option<i32>)> {
    setup
        .new_window_ids
        .iter()
        .map(|id| {
            if setup.old_window_ids.contains(id) {
                (*id, Some(*id))
            } else {
                (*id, None)
            }
        })
        .collect()
}

/// `wm_file_read_setup_wm_finalize` recorded steps; factory homefile
/// reads clear window sizes when there was no previous WM.
pub fn file_read_setup_wm_finalize(setup: &WmSetupData, had_old_wm: bool) -> Vec<FileAction> {
    let mut actions = Vec::new();
    match setup.mode {
        WmSetupMode::KeepOld => actions.push(FileAction::Call("wm_file_read_setup_wm_keep_old")),
        WmSetupMode::SubstituteOldWindow => {
            actions.push(FileAction::Call("wm_file_read_setup_wm_substitute_old_window"))
        }
        WmSetupMode::UseNew => actions.push(FileAction::Call("wm_file_read_setup_wm_use_new")),
    }
    if setup.is_read_homefile && setup.is_factory_startup && !had_old_wm {
        actions.push(FileAction::Call("clear_window_sizes"));
    }
    actions.push(FileAction::Call("refresh_screens_and_gizmomaps"));
    actions
}

/* ---------------- Userdef / exotic / autoexec ---------------- */

/// `wm_gpu_backend_override_from_userdef`: only when not overridden.
pub fn gpu_backend_override_from_userdef(already_overridden: bool) -> Vec<FileAction> {
    if already_overridden {
        Vec::new()
    } else {
        vec![FileAction::Call("GPU_backend_type_selection_set_from_userdef")]
    }
}

/// `wm_init_userdef` recorded steps (cache limit is memcache MB -> bytes
/// upstream; the value is passed through by the caller).
pub fn init_userdef(memcache_limit_mb: i64) -> Vec<FileAction> {
    let _cache_limit_bytes = memcache_limit_mb * 1024 * 1024;
    vec![
        FileAction::Call("ui::init_userdef"),
        FileAction::Call("BKE_sound_init"),
        FileAction::Call("wm_gpu_backend_override_from_userdef"),
    ]
}

/// `wm_read_exotic`: trailing slash is a path error, unopenable is an
/// open error, a blend header is OK, anything else a format error.
pub fn read_exotic(filepath: &str, can_open: bool, has_blend_header: bool) -> i32 {
    if filepath.ends_with('/') || filepath.ends_with('\\') {
        return BKE_READ_EXOTIC_FAIL_PATH;
    }
    if !can_open {
        return BKE_READ_EXOTIC_FAIL_OPEN;
    }
    if has_blend_header {
        BKE_READ_EXOTIC_OK_BLEND
    } else {
        BKE_READ_EXOTIC_FAIL_FORMAT
    }
}

/// `WM_file_autoexec_init`: an explicit override wins; otherwise the
/// preference plus a trusted-path match enables auto-execution.
pub fn file_autoexec_init(globals: &FileGlobals, filepath: &str) -> bool {
    if let Some(override_) = globals.autoexec_override {
        return override_;
    }
    globals.autoexec_enabled && !filepath.is_empty() && globals.autoexec_trusted_path
}

/// `wm_file_read_report` / `file_read_reports_finalize`: missing-file
/// and library reports are surfaced, then cleared.
pub fn file_read_reports_finalize(reports: &[String]) -> Vec<FileAction> {
    let mut actions: Vec<FileAction> =
        reports.iter().map(|r| FileAction::ReportWarning(r.clone())).collect();
    actions.push(FileAction::Call("BKE_reports_clear"));
    actions
}

/// `wmFileReadPost_Params`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileReadPostParams {
    pub use_userdef: bool,
    pub is_factory_startup: bool,
    pub filepath: String,
}

/// `wm_file_read_pre` / `wm_file_read_post` recorded sequencing.
pub fn file_read_pre(use_data: bool) -> Vec<FileAction> {
    let mut actions = Vec::new();
    if use_data {
        actions.push(FileAction::Call("ED_editors_flush_edits"));
        actions.push(FileAction::Call("WM_jobs_kill_all"));
    }
    actions.push(FileAction::Call("wm_event_remove_handlers_all"));
    actions
}
pub fn file_read_post(params: &FileReadPostParams) -> Vec<FileAction> {
    let mut actions = vec![
        FileAction::Call("WM_operatortype_last_properties_clear_all"),
        FileAction::Call("ED_undo_reset"),
        FileAction::Call("DEG_graph_tag_relations_update"),
    ];
    if params.use_userdef {
        actions.push(FileAction::Call("wm_init_userdef"));
    }
    actions.push(FileAction::Notify("NC_WINDOW"));
    actions.push(FileAction::Notify("NC_WM|ND_FILEREAD"));
    actions
}

/// `WM_file_read`: exotic check first, then read with pre/post and
/// callbacks; failure reports and leaves the session untouched.
pub fn file_read(
    globals: &FileGlobals,
    filepath: &str,
    load_ui: bool,
    use_scripts: bool,
    exotic_result: i32,
    read_success: bool,
) -> FileOutcome {
    let mut out = FileOutcome::default();
    if exotic_result != BKE_READ_EXOTIC_OK_BLEND {
        out.actions.push(FileAction::ReportError(format!("Cannot read file '{filepath}'")));
        out.status = OPERATOR_CANCELLED;
        return out;
    }
    out.actions.extend(file_read_pre(true));
    out.actions.push(FileAction::Call("BKE_callback_exec_load_pre"));
    out.actions.push(FileAction::ReadFile {
        filepath: filepath.to_string(),
        load_ui,
        use_scripts,
    });
    if !read_success {
        out.actions.push(FileAction::Call("BKE_callback_exec_load_post_fail"));
        out.status = OPERATOR_CANCELLED;
        return out;
    }
    let params = FileReadPostParams {
        use_userdef: false,
        is_factory_startup: globals.factory_startup,
        filepath: filepath.to_string(),
    };
    out.actions.extend(file_read_post(&params));
    out.actions.push(FileAction::Call("BKE_callback_exec_load_post"));
    out.success = true;
    out.status = OPERATOR_FINISHED;
    out
}

/// `WM_file_read_project`.
pub fn file_read_project(filepath: &str, is_dir: bool) -> FileOutcome {
    let mut out = FileOutcome::default();
    if !is_dir {
        out.actions.push(FileAction::ReportError(format!(
            "Project path '{filepath}' is not a directory"
        )));
        out.status = OPERATOR_CANCELLED;
        return out;
    }
    out.actions.push(FileAction::Call("BKE_blender_project_init_from_root_path"));
    out.success = true;
    out.status = OPERATOR_FINISHED;
    out
}

/// `WM_init_state_app_template_set/get`.
pub fn init_state_app_template_set(globals: &mut FileGlobals, template: Option<&str>) {
    globals.init_app_template = template.map(|s| s.to_string());
}
pub fn init_state_app_template_get(globals: &FileGlobals) -> Option<&str> {
    globals.init_app_template.as_deref()
}

/// `wm_homefile_read_ex` parameters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HomefileParams {
    pub use_factory_settings: bool,
    pub use_factory_settings_app_template_only: bool,
    pub app_template_override: Option<String>,
    pub use_empty: bool,
    pub filepath: String,
}
pub fn homefile_read(params: &HomefileParams) -> Vec<FileAction> {
    vec![
        FileAction::ReadHomefile {
            factory: params.use_factory_settings,
            app_template_only: params.use_factory_settings_app_template_only,
        },
        FileAction::Call("wm_homefile_read_post"),
    ]
}

/* ---------------- Recent-file history ---------------- */

/// `wm_history_file_read`: non-empty lines, capped at the preference
/// count; existence is deliberately not checked.
pub fn history_file_read(lines: &[String], limit: usize) -> Vec<String> {
    lines.iter().filter(|l| !l.is_empty()).take(limit).cloned().collect()
}

/// `wm_history_file_write` content.
pub fn history_file_write(entries: &[String]) -> String {
    entries.iter().map(|e| format!("{e}\n")).collect()
}

/// `wm_file_history_find`.
pub fn history_find<'a>(entries: &'a [String], filepath: &str) -> Option<&'a String> {
    entries.iter().find(|e| e.as_str() == filepath)
}

/// `wm_history_file_update`: empty path (recovered startup) skips;
/// already-first is a no-op; otherwise move/insert at head, trim to
/// the limit, write, and update the system recent list.
pub fn history_file_update(globals: &mut FileGlobals) -> Vec<FileAction> {
    let mut actions = Vec::new();
    let path = globals.blendfile_path.clone();
    if path.is_empty() {
        return actions;
    }
    if globals.recent_files.first().map(|s| s.as_str()) == Some(path.as_str()) {
        return actions;
    }
    globals.recent_files.retain(|e| e != &path);
    globals.recent_files.insert(0, path);
    if globals.recent_files_limit > 0 {
        globals.recent_files.truncate(globals.recent_files_limit);
    }
    actions.push(FileAction::HistoryWrite { entries: globals.recent_files.clone() });
    actions.push(FileAction::Call("WM_platform_recent_files_update"));
    actions
}

/// `wm_project_root_path_get` / `wm_recent_filepath_get`: recent path
/// falls back to the project root, then the current file directory.
pub fn recent_filepath_get(globals: &FileGlobals) -> String {
    if !globals.blendfile_path.is_empty() {
        return globals.blendfile_path.clone();
    }
    if let Some(root) = &globals.project_root {
        return root.clone();
    }
    globals.recent_files.first().cloned().unwrap_or_default()
}

/// `ClearRecentInclude` + clear-recent exec for files and projects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearRecentInclude {
    All,
    Missing,
}
pub fn clear_recent_files(
    globals: &mut FileGlobals,
    include: ClearRecentInclude,
    exists: impl Fn(&str) -> bool,
) -> Vec<FileAction> {
    match include {
        ClearRecentInclude::All => globals.recent_files.clear(),
        ClearRecentInclude::Missing => globals.recent_files.retain(|e| exists(e)),
    }
    vec![FileAction::HistoryWrite { entries: globals.recent_files.clone() }]
}
pub fn clear_recent_projects(globals: &mut FileGlobals) -> Vec<FileAction> {
    globals.recent_projects.clear();
    vec![FileAction::Call("recents_clear_projects")]
}

/* ---------------- Thumbnails ---------------- */

/// `blend_file_thumb_clamp_size`: scale down to fit `limit` on the
/// longest side, preserving aspect, never below 1.
pub fn thumb_clamp_size(size: [i32; 2], limit: i32) -> [i32; 2] {
    let longest = size[0].max(size[1]);
    if longest <= limit || longest <= 0 {
        return size;
    }
    let scale = limit as f32 / longest as f32;
    [
        ((size[0] as f32 * scale) as i32).max(1),
        ((size[1] as f32 * scale) as i32).max(1),
    ]
}

/// `blend_file_thumb_fast_downscale` geometry: integer box factor.
pub fn thumb_downscale_factor(src: [i32; 2], dst: [i32; 2]) -> [i32; 2] {
    [
        if dst[0] > 0 { (src[0] / dst[0]).max(1) } else { 1 },
        if dst[1] > 0 { (src[1] / dst[1]).max(1) } else { 1 },
    ]
}

/// Screenshot vs camera thumbnail choice recorded as an action.
pub fn blend_file_thumbnail(
    from_camera: bool,
    window_size: [i32; 2],
    thumb_limit: i32,
) -> Vec<FileAction> {
    let size = thumb_clamp_size(window_size, thumb_limit);
    vec![
        FileAction::Call(if from_camera {
            "blend_file_thumb_from_camera"
        } else {
            "blend_file_thumb_from_screenshot"
        }),
        FileAction::Thumbnail { size },
    ]
}

/* ---------------- Write / crash / autosave ---------------- */

/// Crash file path: replace the extension with `_crash.blend`.
pub fn crash_filepath(blendfile_path: &str) -> String {
    match blendfile_path.rfind('.') {
        Some(idx) if !blendfile_path[idx..].contains('/') => {
            format!("{}{}", &blendfile_path[..idx], CRASH_SUFFIX)
        }
        _ => format!("{blendfile_path}{CRASH_SUFFIX}"),
    }
}

/// `write_crash_blend`.
pub fn write_crash_blend(globals: &FileGlobals, write_success: bool) -> (bool, Vec<FileAction>) {
    let filepath = crash_filepath(&globals.blendfile_path);
    (
        write_success,
        vec![FileAction::WriteFile {
            filepath,
            compress: globals.file_compress_flag,
            recover: false,
            copy: false,
        }],
    )
}

/// `wm_file_write_check_with_report_on_failure`.
pub fn file_write_check(globals: &FileGlobals, filepath: &str) -> Result<(), String> {
    if filepath.is_empty() {
        return Err("Cannot save blend file with empty path".to_string());
    }
    if filepath.len() >= FILE_MAX {
        return Err("Cannot save blend file, path too long".to_string());
    }
    if globals.is_asset_edit_file
        && !globals.asset_file_suffix.is_empty()
        && filepath.ends_with(&globals.asset_file_suffix)
    {
        return Err("Cannot save asset edit file directly".to_string());
    }
    if globals.library_filepaths.iter().any(|lib| lib == filepath) {
        return Err(format!("Cannot overwrite used library '{filepath}'"));
    }
    Ok(())
}

/// `wm_file_write`: check, save-pre callback, writability, thumbnail,
/// write, path/history/project refresh on success, save-post callback.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileWriteParams {
    pub compress: bool,
    pub recover: bool,
    pub use_save_as_copy: bool,
    pub is_writable: bool,
    pub is_directory: bool,
    pub write_success: bool,
    pub do_history_update: bool,
}
pub fn file_write(
    globals: &mut FileGlobals,
    filepath: &str,
    params: &FileWriteParams,
) -> (bool, Vec<FileAction>) {
    let mut actions = Vec::new();
    if let Err(message) = file_write_check(globals, filepath) {
        actions.push(FileAction::ReportError(message));
        return (false, actions);
    }
    actions.push(FileAction::Call("BKE_callback_exec_save_pre"));
    if params.is_directory {
        actions.push(FileAction::ReportError(format!(
            "Cannot save blend file, path \"{filepath}\" is a directory"
        )));
        actions.push(FileAction::Call("BKE_callback_exec_save_post_fail"));
        return (false, actions);
    }
    if !params.is_writable {
        actions.push(FileAction::ReportError(format!(
            "Cannot save blend file, path \"{filepath}\" is not writable"
        )));
        actions.push(FileAction::Call("BKE_callback_exec_save_post_fail"));
        return (false, actions);
    }
    actions.push(FileAction::WriteFile {
        filepath: filepath.to_string(),
        compress: params.compress,
        recover: params.recover,
        copy: params.use_save_as_copy,
    });
    if params.write_success && !params.use_save_as_copy {
        globals.blendfile_path = filepath.to_string();
        globals.file_saved = true;
        actions.push(FileAction::SetBlendfilePath(filepath.to_string()));
        actions.push(FileAction::SetFileSaved(true));
    }
    actions.push(FileAction::Call(if params.write_success {
        "BKE_callback_exec_save_post"
    } else {
        "BKE_callback_exec_save_post_fail"
    }));
    actions.push(FileAction::Call("BKE_blender_project_config_autosave"));
    actions.push(FileAction::Call("BKE_blender_project_refresh"));
    if params.write_success && params.do_history_update {
        actions.extend(history_file_update(globals));
    }
    (params.write_success, actions)
}

/// `wm_autosave_location`: `<basename>_<pid>_autosave.blend` in the
/// temp dir, or `<pid>_autosave.blend` for unsaved files.
pub fn autosave_location(globals: &FileGlobals) -> String {
    let pid = globals.pid.abs();
    let filename = if globals.blendfile_path.is_empty() {
        format!("{pid}{AUTOSAVE_SUFFIX}")
    } else {
        let base = globals.blendfile_path.rsplit('/').next().unwrap_or("");
        let stem = base.strip_suffix(".blend").unwrap_or(base);
        format!("{stem}_{pid}{AUTOSAVE_SUFFIX}")
    };
    if globals.tempdir.is_empty() || globals.tempdir.ends_with('/') {
        format!("{}{filename}", globals.tempdir)
    } else {
        format!("{}/{filename}", globals.tempdir)
    }
}

/// `WM_autosave_write` / `wm_autosave_write_try`: saved files skip;
/// undo-incompatible stacks fall back unless global undo is off.
pub fn autosave_write_try(globals: &FileGlobals, write_success: bool) -> (bool, Vec<FileAction>) {
    if globals.file_saved {
        return (true, Vec::new());
    }
    if globals.undo_autosave_compatible || !globals.global_undo {
        let filepath = autosave_location(globals);
        return (
            write_success,
            vec![FileAction::WriteFile { filepath, compress: true, recover: true, copy: false }],
        );
    }
    (false, vec![FileAction::ReportWarning("Autosave skipped: undo stack incompatible".into())])
}

/// `WM_autosave_is_scheduled` + timer begin/end/init/delete.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AutosaveTimer {
    pub scheduled: bool,
    pub timestep_secs: f64,
}
pub fn autosave_timer_begin(globals: &FileGlobals) -> (AutosaveTimer, Vec<FileAction>) {
    if !globals.autosave_enabled {
        return (AutosaveTimer::default(), Vec::new());
    }
    let timestep = globals.autosave_time_minutes * 60.0;
    (
        AutosaveTimer { scheduled: true, timestep_secs: timestep },
        vec![FileAction::AutosaveTimerBegin { timestep_secs: timestep }],
    )
}
pub fn autosave_timer_end(timer: &mut AutosaveTimer) -> Vec<FileAction> {
    timer.scheduled = false;
    vec![FileAction::AutosaveTimerEnd]
}
pub fn autosave_delete() -> Vec<FileAction> {
    vec![FileAction::DeleteAutosave]
}

/// `wm_save_auto_save_exec` (`WM_OT_save_auto_save`).
pub fn save_auto_save_exec(globals: &FileGlobals, write_success: bool) -> FileOutcome {
    let (success, actions) = autosave_write_try(globals, write_success);
    FileOutcome {
        status: if success { OPERATOR_FINISHED } else { OPERATOR_CANCELLED },
        actions,
        success,
    }
}

/* ---------------- Open trust / load UI ---------------- */

/// `OpenTrust`: where the use-scripts default comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenTrust {
    FilePath,
    CurrentSession,
    Recover,
}
/// `wm_open_init_use_scripts`: an explicitly set property wins;
/// otherwise trust resolves from path/session/recover rules.
pub fn open_init_use_scripts(
    globals: &FileGlobals,
    prop_is_set: bool,
    prop_value: bool,
    source: OpenTrust,
    current_session_trusted: bool,
) -> bool {
    if prop_is_set {
        return prop_value;
    }
    match source {
        OpenTrust::FilePath => file_autoexec_init(globals, &globals.blendfile_path),
        OpenTrust::CurrentSession => current_session_trusted,
        OpenTrust::Recover => true,
    }
}

/// `wm_open_init_load_ui`: unset property resolves from preferences
/// (`use_prefs`) or the file flag.
pub fn open_init_load_ui(
    globals: &FileGlobals,
    prop_is_set: bool,
    prop_value: bool,
    use_prefs: bool,
) -> bool {
    if prop_is_set {
        return prop_value;
    }
    if use_prefs {
        globals.load_ui_pref
    } else {
        !globals.file_no_ui_flag
    }
}

/* ---------------- Homefile / userpref operators ---------------- */

/// `wm_homefile_write_exec/invoke`: confirm when an app template is
/// active (startup file is template-specific), then write.
pub fn homefile_write(globals: &FileGlobals, confirmed: bool) -> FileOutcome {
    let mut out = FileOutcome::default();
    if !globals.app_template.is_empty() && !confirmed {
        out.actions.push(FileAction::ConfirmDialog { name: "save_homefile_confirm" });
        out.status = OPERATOR_RUNNING_MODAL;
        return out;
    }
    out.actions.push(FileAction::WriteHomefile);
    out.success = true;
    out.status = OPERATOR_FINISHED;
    out
}

/// `wm_userpref_write_exec`.
pub fn userpref_write() -> FileOutcome {
    FileOutcome {
        status: OPERATOR_FINISHED,
        actions: vec![FileAction::WriteUserpref],
        success: true,
    }
}

/// Fields preserved across a userpref reload
/// (`wm_userpref_read_exceptions`): runtime/session values are
/// restored after reading.
pub const USERPREF_RESTORE_FIELDS: [&str; 4] =
    ["app_template", "recent_files", "is_dirty", "runtime"];
/// `wm_userpref_read_exec` (+ factory variant): read, restore
/// exceptions, notify window + UI font, mark no-save-on-exit for
/// factory preferences.
pub fn userpref_read(factory: bool, app_template_only: bool) -> FileOutcome {
    let mut actions = vec![FileAction::ReadUserpref { factory }];
    if factory && app_template_only {
        actions.push(FileAction::Call("read_factory_app_template_userpref_only"));
    }
    actions.push(FileAction::Call("wm_userpref_read_exceptions"));
    actions.push(FileAction::Call("wm_userpref_update_when_changed"));
    actions.push(FileAction::Notify("NC_WINDOW"));
    actions.push(FileAction::Notify("NC_UI|ND_UI_FONT"));
    FileOutcome { status: OPERATOR_FINISHED, actions, success: true }
}

/// `wm_history_file_read_exec`.
pub fn history_read_exec(lines: &[String], limit: usize) -> (Vec<String>, FileOutcome) {
    (
        history_file_read(lines, limit),
        FileOutcome { status: OPERATOR_FINISHED, actions: Vec::new(), success: true },
    )
}

/// `wm_homefile_read_exec` decision bundle shared by read-homefile and
/// read-factory-settings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HomefileReadDecision {
    pub use_factory_settings: bool,
    pub app_template_only: bool,
    pub load_ui: bool,
    pub use_userdef: bool,
    pub use_splash: bool,
    pub app_template: Option<String>,
}
pub fn homefile_read_decision(
    globals: &FileGlobals,
    is_factory_operator: bool,
    use_factory_startup_prop: bool,
    app_template_only_prop: bool,
    load_ui_prop: bool,
    use_splash_prop: bool,
    app_template_prop: Option<&str>,
    template_has_userpref: bool,
) -> HomefileReadDecision {
    let use_factory_settings = is_factory_operator || use_factory_startup_prop;
    let app_template_only = is_factory_operator && app_template_only_prop;
    let (load_ui, use_userdef) = if use_factory_settings {
        // Factory settings always load UI and preferences.
        (true, true)
    } else {
        (load_ui_prop, template_has_userpref)
    };
    HomefileReadDecision {
        use_factory_settings,
        app_template_only,
        load_ui,
        use_userdef,
        use_splash: !use_factory_settings && use_splash_prop,
        app_template: app_template_prop
            .map(|s| s.to_string())
            .or_else(|| globals.init_app_template.clone()),
    }
}

/* ---------------- Open / revert / recover operators ---------------- */

/// Operator state machine for open-mainfile dispatch
/// (`create_operator_state`/`operator_state_dispatch`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenState {
    DiscardChanges,
    SelectFilePath,
    Open,
    Done,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDispatchTarget {
    pub state: OpenState,
}
pub fn open_mainfile_next_state(
    state: OpenState,
    has_unsaved: bool,
    filepath_set: bool,
) -> OpenState {
    match state {
        OpenState::DiscardChanges => {
            if has_unsaved {
                OpenState::DiscardChanges
            } else if filepath_set {
                OpenState::Open
            } else {
                OpenState::SelectFilePath
            }
        }
        OpenState::SelectFilePath => OpenState::Open,
        OpenState::Open => OpenState::Done,
        OpenState::Done => OpenState::Done,
    }
}

/// `wm_open_mainfile_dispatch/exec/invoke` summary flow.
pub fn open_mainfile(
    globals: &FileGlobals,
    filepath: &str,
    load_ui: bool,
    use_scripts: bool,
    confirmed_discard: bool,
) -> FileOutcome {
    let mut out = FileOutcome::default();
    if has_unsaved_changes(globals) && !confirmed_discard {
        out.actions.push(FileAction::CloseFileDialog);
        out.status = OPERATOR_RUNNING_MODAL;
        return out;
    }
    if filepath.is_empty() {
        out.actions.push(FileAction::AddFileSelect);
        out.status = OPERATOR_RUNNING_MODAL;
        return out;
    }
    out.actions.push(FileAction::ReadFile {
        filepath: filepath.to_string(),
        load_ui,
        use_scripts,
    });
    out.success = true;
    out.status = OPERATOR_FINISHED;
    out
}

/// `wm_open_mainfile_check`: filepath extension is ensured.
pub fn open_mainfile_check(filepath: &str) -> (bool, String) {
    if filepath.is_empty() {
        return (false, filepath.to_string());
    }
    if filepath.ends_with(".blend") {
        (false, filepath.to_string())
    } else {
        (true, format!("{filepath}.blend"))
    }
}

/// `wm_revert_mainfile_poll/exec`: needs a saved filepath.
pub fn revert_mainfile(globals: &FileGlobals, confirmed: bool) -> FileOutcome {
    let mut out = FileOutcome::default();
    if globals.blendfile_path.is_empty() {
        out.status = OPERATOR_CANCELLED;
        return out;
    }
    if has_unsaved_changes(globals) && !confirmed {
        out.actions.push(FileAction::CloseFileDialog);
        out.status = OPERATOR_RUNNING_MODAL;
        return out;
    }
    out.actions.push(FileAction::ReadFile {
        filepath: globals.blendfile_path.clone(),
        load_ui: false,
        use_scripts: true,
    });
    out.success = true;
    out.status = OPERATOR_FINISHED;
    out
}

/// `WM_file_recover_last_session` / recover-auto-save: quit file in
/// the temp dir, or the autosave location.
pub fn recover_last_session(globals: &FileGlobals, quit_file_exists: bool) -> FileOutcome {
    let mut out = FileOutcome::default();
    let filepath = if globals.tempdir.ends_with('/') || globals.tempdir.is_empty() {
        format!("{}{BLENDER_QUIT_FILE}", globals.tempdir)
    } else {
        format!("{}/{BLENDER_QUIT_FILE}", globals.tempdir)
    };
    if !quit_file_exists {
        out.actions.push(FileAction::ReportError(format!(
            "No last session file found at '{filepath}'"
        )));
        out.status = OPERATOR_CANCELLED;
        return out;
    }
    out.actions.push(FileAction::ReadFile { filepath, load_ui: true, use_scripts: true });
    out.success = true;
    out.status = OPERATOR_FINISHED;
    out
}
pub fn recover_auto_save(globals: &FileGlobals, filepath: &str) -> FileOutcome {
    let mut out = FileOutcome::default();
    if filepath.is_empty() {
        out.actions.push(FileAction::AddFileSelect);
        out.status = OPERATOR_RUNNING_MODAL;
        return out;
    }
    let _ = globals;
    out.actions.push(FileAction::ReadFile {
        filepath: filepath.to_string(),
        load_ui: true,
        use_scripts: true,
    });
    out.success = true;
    out.status = OPERATOR_FINISHED;
    out
}

/* ---------------- Save operators ---------------- */

/// `save_set_compress`: unset property keeps the existing file's flag,
/// or the preference for new files.
pub fn save_set_compress(globals: &FileGlobals, prop_is_set: bool, prop_value: bool) -> bool {
    if prop_is_set {
        prop_value
    } else if !globals.blendfile_path.is_empty() {
        globals.file_compress_flag
    } else {
        globals.compress_pref
    }
}

/// `wm_filepath_default` + `save_set_filepath`.
pub fn save_set_filepath(globals: &FileGlobals, prop_is_set: bool, prop_value: &str) -> String {
    if prop_is_set {
        return prop_value.to_string();
    }
    let mut filepath = if globals.blendfile_path.is_empty() {
        recent_filepath_get(globals)
    } else {
        globals.blendfile_path.clone()
    };
    if globals.is_asset_edit_file
        && !globals.asset_file_suffix.is_empty()
        && filepath.ends_with(&globals.asset_file_suffix)
    {
        filepath.truncate(filepath.len() - globals.asset_file_suffix.len());
        if !filepath.ends_with(".blend") {
            filepath.push_str(".blend");
        }
    }
    if filepath.is_empty() {
        filepath = "untitled.blend".to_string();
    }
    filepath
}

/// Split a trailing number for incremental save
/// (`BLI_path_sequence_decode`): returns (head, tail, digits, number).
pub fn path_sequence_decode(filepath: &str) -> (String, String, usize, i64) {
    let (stem, ext) = match filepath.rfind('.') {
        Some(idx) if !filepath[idx..].contains('/') => (&filepath[..idx], &filepath[idx..]),
        _ => (filepath, ""),
    };
    let digits_start = stem.len() - stem.chars().rev().take_while(|c| c.is_ascii_digit()).count();
    let digits = stem.len() - digits_start;
    let number: i64 = if digits > 0 {
        stem[digits_start..].parse().unwrap_or(0)
    } else {
        0
    };
    (stem[..digits_start].to_string(), ext.to_string(), digits, number)
}
pub fn path_sequence_encode(head: &str, tail: &str, digits: usize, number: i64) -> String {
    if digits == 0 {
        format!("{head}{number}{tail}")
    } else {
        format!("{head}{number:0digits$}{tail}", digits = digits)
    }
}

/// Incremental numbering: bump until unused, at most 1000 tries.
pub fn incremental_filepath(filepath: &str, exists: impl Fn(&str) -> bool) -> Option<String> {
    let (head, tail, digits, mut num) = path_sequence_decode(filepath);
    let mut tries = 0;
    loop {
        num += 1;
        tries += 1;
        let candidate = path_sequence_encode(&head, &tail, digits, num);
        if !exists(&candidate) {
            return Some(candidate);
        }
        if tries >= INCREMENTAL_TRIES_LIMIT {
            return None;
        }
    }
}

/// `wm_show_save_modified_images_dialog` gate.
pub fn show_save_modified_images_dialog(globals: &FileGlobals, check_modified_images: bool) -> bool {
    check_modified_images && globals.modified_images_unsaved && !globals.save_modified_images_always
}

/// Save-as / save exec (`wm_save_as_mainfile_exec`, shared).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveProps {
    pub filepath: String,
    pub filepath_is_set: bool,
    pub compress: bool,
    pub compress_is_set: bool,
    pub relative_remap: bool,
    pub copy: bool,
    pub incremental: bool,
    pub check_modified_images: bool,
    pub is_invoke: bool,
}
pub fn save_mainfile_exec(
    globals: &mut FileGlobals,
    props: &SaveProps,
    is_save_as: bool,
    exists: impl Fn(&str) -> bool,
    write_success: bool,
) -> FileOutcome {
    let mut out = FileOutcome::default();
    let use_save_as_copy = is_save_as && props.copy;
    if globals.save_modified_images_always && globals.modified_images_unsaved {
        out.actions.push(FileAction::Call("ED_image_save_all_modified"));
    } else if show_save_modified_images_dialog(globals, props.check_modified_images) {
        out.actions.push(FileAction::SaveModifiedImagesDialog);
        out.status = OPERATOR_INTERFACE;
        return out;
    }
    let compress = save_set_compress(globals, props.compress_is_set, props.compress);
    let mut filepath = if props.filepath_is_set {
        props.filepath.clone()
    } else {
        globals.blendfile_path.clone()
    };
    if filepath.is_empty() {
        out.actions.push(FileAction::ReportError(
            "Unable to save an unsaved file with an empty or unset \"filepath\" property".into(),
        ));
        out.status = OPERATOR_CANCELLED;
        return out;
    }
    let is_incremental = !is_save_as && props.incremental;
    if is_incremental {
        match incremental_filepath(&filepath, exists) {
            Some(next) => filepath = next,
            None => {
                out.actions.push(FileAction::ReportError(
                    "Unable to find an unused incremental file name".into(),
                ));
                out.status = OPERATOR_CANCELLED;
                return out;
            }
        }
    }
    let params = FileWriteParams {
        compress,
        recover: false,
        use_save_as_copy,
        is_writable: true,
        is_directory: false,
        write_success,
        do_history_update: true,
    };
    let (success, actions) = file_write(globals, &filepath, &params);
    out.actions.extend(actions);
    if !success {
        out.status = OPERATOR_CANCELLED;
        return out;
    }
    let filename = filepath.rsplit('/').next().unwrap_or(&filepath).to_string();
    if is_incremental {
        out.actions.push(FileAction::ReportInfo(format!("Saved incremental as \"{filename}\"")));
    } else if is_save_as && use_save_as_copy {
        out.actions.push(FileAction::ReportInfo(format!("Saved copy as \"{filename}\"")));
    } else if is_save_as {
        out.actions.push(FileAction::ReportInfo(format!("Saved as \"{filename}\"")));
    }
    if !use_save_as_copy {
        out.actions.push(FileAction::Notify("NC_WM|ND_FILESAVE"));
    }
    out.success = true;
    out.status = OPERATOR_FINISHED;
    out
}

/// `wm_save_as_mainfile_invoke` / `wm_save_mainfile_invoke`: modified
/// images dialog first, then file-select (save-as) or direct exec
/// (save, when a filepath exists).
pub fn save_invoke(globals: &FileGlobals, props: &SaveProps, is_save_as: bool) -> FileOutcome {
    let mut out = FileOutcome::default();
    if show_save_modified_images_dialog(globals, props.check_modified_images) {
        out.actions.push(FileAction::SaveModifiedImagesDialog);
        out.status = OPERATOR_INTERFACE;
        return out;
    }
    if is_save_as || globals.blendfile_path.is_empty() {
        out.actions.push(FileAction::AddFileSelect);
        out.status = OPERATOR_RUNNING_MODAL;
    } else {
        out.status = OPERATOR_FINISHED;
    }
    out
}

/// `wm_save_mainfile_check`: ensure `.blend` extension.
pub fn save_mainfile_check(filepath: &str) -> (bool, String) {
    open_mainfile_check(filepath)
}

/* ---------------- Dialogs: autorun / overwrite / close ---------------- */

/// `wm_test_autorun_warning`: warn when scripts are disabled for a
/// file that contains them; revert action re-opens with trust.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AutorunState {
    pub file_has_scripts: bool,
    pub scripts_enabled: bool,
    pub revert_action_set: bool,
}
pub fn test_autorun_warning(state: &AutorunState) -> Vec<FileAction> {
    if state.file_has_scripts && !state.scripts_enabled {
        vec![FileAction::AutorunWarningDialog]
    } else {
        Vec::new()
    }
}
pub fn test_autorun_revert_action_exec(state: &AutorunState) -> Vec<FileAction> {
    if state.revert_action_set {
        vec![FileAction::Call("WM_OT_revert_mainfile_with_scripts")]
    } else {
        Vec::new()
    }
}
/// `wm_test_foreign_file_warning`.
pub fn test_foreign_file_warning(is_foreign: bool) -> Vec<FileAction> {
    if is_foreign {
        vec![FileAction::ForeignFileWarningDialog]
    } else {
        Vec::new()
    }
}

/// `wm_save_file_overwrite_dialog`: only when the target exists and
/// differs from the current file.
pub fn save_file_overwrite_dialog(
    globals: &FileGlobals,
    filepath: &str,
    exists: bool,
) -> Vec<FileAction> {
    if exists && filepath != globals.blendfile_path {
        vec![FileAction::OverwriteDialog { filepath: filepath.to_string() }]
    } else {
        Vec::new()
    }
}

/// `wm_close_file_dialog` / `wm_operator_close_file_dialog_if_needed`:
/// unsaved changes require the dialog; the post action runs after
/// save/discard, never after cancel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseChoice {
    Cancel,
    Discard,
    Save,
}
pub fn close_file_dialog_if_needed(
    globals: &FileGlobals,
    choice: Option<CloseChoice>,
) -> (bool, Vec<FileAction>) {
    if !has_unsaved_changes(globals) {
        return (true, vec![FileAction::Call("post_action")]);
    }
    match choice {
        None => (false, vec![FileAction::CloseFileDialog]),
        Some(CloseChoice::Cancel) => (false, Vec::new()),
        Some(CloseChoice::Discard) => (true, vec![FileAction::Call("post_action")]),
        Some(CloseChoice::Save) => (
            true,
            vec![
                FileAction::Call("WM_OT_save_mainfile"),
                FileAction::Call("post_action"),
            ],
        ),
    }
}

/// `FileRuntime` stand-in for the open operator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileRuntime {
    pub state: Option<OpenState>,
    pub filepath: String,
}

/* ---------------- Operator table ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub has_invoke: bool,
    pub has_exec: bool,
    pub has_poll: bool,
    pub has_check: bool,
    pub has_ui: bool,
}
const fn op(
    name: &'static str,
    idname: &'static str,
    description: &'static str,
    flag: u32,
    invoke: bool,
    exec: bool,
) -> OperatorType {
    OperatorType {
        name,
        idname,
        description,
        flag,
        has_invoke: invoke,
        has_exec: exec,
        has_poll: false,
        has_check: false,
        has_ui: false,
    }
}
pub const OPERATOR_TYPES: [OperatorType; 16] = [
    op("Save Autosave", "WM_OT_save_auto_save", "Create an autosave in the temp directory for the current file", 0, false, true),
    op("Save Startup File", "WM_OT_save_homefile", "Make the current file the default startup file", 0, true, true),
    op("Save Preferences", "WM_OT_save_userpref", "Make the current preferences default", 0, true, true),
    op("Load Preferences", "WM_OT_read_userpref", "Load last saved preferences", 0, true, true),
    op("Load Factory Preferences", "WM_OT_read_factory_userpref", "Load factory default preferences", 0, true, true),
    op("Reload History File", "WM_OT_read_history", "Reloads history and bookmarks", OPTYPE_INTERNAL, true, true),
    op("Reload Start-Up File", "WM_OT_read_homefile", "Open the default file", 0, true, true),
    op("Load Factory Settings", "WM_OT_read_factory_settings", "Load factory default startup file and preferences", 0, true, true),
    OperatorType { has_check: true, has_ui: true, ..op("Open", "WM_OT_open_mainfile", "Open a Blender file", 0, true, true) },
    OperatorType { has_poll: true, ..op("Revert", "WM_OT_revert_mainfile", "Reload the saved file", 0, true, true) },
    op("Recover Last Session", "WM_OT_recover_last_session", "Open the last closed file (\"quit.blend\")", 0, true, true),
    op("Recover Auto Save", "WM_OT_recover_auto_save", "Open an automatically saved file to recover it", 0, true, true),
    OperatorType { has_check: true, ..op("Save As", "WM_OT_save_as_mainfile", "Save the current file in the desired location", 0, true, true) },
    OperatorType { has_check: true, ..op("Save Blender File", "WM_OT_save_mainfile", "Save the current Blender file", 0, true, true) },
    OperatorType { has_ui: true, ..op("Clear Recent Files List", "WM_OT_clear_recent_files", "Clear the recent files list", OPTYPE_REGISTER, true, true) },
    OperatorType { has_ui: true, ..op("Clear Recent Projects List", "WM_OT_clear_recent_projects", "Clear the recent projects list", OPTYPE_REGISTER, true, true) },
];

#[cfg(test)]
mod tests {
    use super::*;
    fn globals() -> FileGlobals {
        FileGlobals {
            blendfile_path: "/work/scene.blend".into(),
            file_saved: true,
            recent_files_limit: 3,
            tempdir: "/tmp".into(),
            pid: 42,
            ..Default::default()
        }
    }
    #[test]
    fn modified_edge_and_unsaved() {
        let mut g = globals();
        assert!(!has_unsaved_changes(&g));
        assert_eq!(file_tag_modified(&mut g).len(), 2);
        assert!(file_tag_modified(&mut g).is_empty());
        assert!(has_unsaved_changes(&g));
    }
    #[test]
    fn history_update_moves_to_head_and_trims() {
        let mut g = globals();
        g.recent_files = vec!["/a.blend".into(), "/work/scene.blend".into(), "/b.blend".into(), "/c.blend".into()];
        history_file_update(&mut g);
        assert_eq!(g.recent_files, vec!["/work/scene.blend", "/a.blend", "/b.blend"]);
        assert!(history_file_update(&mut g).is_empty());
    }
    #[test]
    fn autosave_and_crash_names() {
        let g = globals();
        assert_eq!(autosave_location(&g), "/tmp/scene_42_autosave.blend");
        assert_eq!(crash_filepath("/work/scene.blend"), "/work/scene_crash.blend");
        let mut unsaved = globals();
        unsaved.blendfile_path.clear();
        assert_eq!(autosave_location(&unsaved), "/tmp/42_autosave.blend");
    }
    #[test]
    fn exotic_and_trust() {
        assert_eq!(read_exotic("/x/", true, true), BKE_READ_EXOTIC_FAIL_PATH);
        assert_eq!(read_exotic("/x.blend", false, false), BKE_READ_EXOTIC_FAIL_OPEN);
        assert_eq!(read_exotic("/x.blend", true, true), BKE_READ_EXOTIC_OK_BLEND);
        let mut g = globals();
        g.autoexec_override = Some(false);
        assert!(!file_autoexec_init(&g, "/x.blend"));
    }
    #[test]
    fn incremental_save_numbering() {
        let existing = ["/work/scene1.blend", "/work/scene2.blend"];
        let next = incremental_filepath("/work/scene.blend", |p| existing.contains(&p));
        assert_eq!(next.as_deref(), Some("/work/scene3.blend"));
        let padded = incremental_filepath("/work/scene009.blend", |_| false);
        assert_eq!(padded.as_deref(), Some("/work/scene010.blend"));
    }
    #[test]
    fn save_exec_and_close_dialog() {
        let mut g = globals();
        g.file_saved = false;
        let props = SaveProps { check_modified_images: true, ..Default::default() };
        let out = save_mainfile_exec(&mut g, &props, false, |_| false, true);
        assert_eq!(out.status, OPERATOR_FINISHED);
        assert!(g.file_saved);
        g.file_saved = false;
        let (proceed, _) = close_file_dialog_if_needed(&g, None);
        assert!(!proceed);
        let (proceed, _) = close_file_dialog_if_needed(&g, Some(CloseChoice::Discard));
        assert!(proceed);
    }
    #[test]
    fn thumb_clamp() {
        assert_eq!(thumb_clamp_size([800, 400], 256), [256, 128]);
        assert_eq!(thumb_clamp_size([100, 50], 256), [100, 50]);
    }
}
