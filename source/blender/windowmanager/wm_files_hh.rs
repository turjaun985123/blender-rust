//! Rust equivalent of the file-operation declarations: home-file
//! reading, unsaved-changes dialogs, and the WM_OT_* file operators.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/wm_files.hh";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str =
    "written-partial: blend-file IO and dialogs recorded as state, not executed";

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub filepath: String,
    pub has_unsaved_changes: bool,
    pub file_version_newer: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ReportList { pub reports: Vec<String> }
impl ReportList {
    pub fn add(&mut self, report: impl Into<String>) {
        self.reports.push(report.into());
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmWindow { pub id: u64, pub title: String }

#[derive(Clone, Debug, Default)]
pub struct WmWindowManager {
    pub windows: Vec<WmWindow>,
    pub recent_files: Vec<String>,
    pub recent_projects: Vec<String>,
    pub history_read: bool,
    pub session_has_unsaved_changes: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BContext {
    pub main: Main,
    pub wm: WmWindowManager,
    pub close_dialog_shown: bool,
    pub overwrite_dialog_shown: bool,
    pub homefile_reads: u32,
}

pub type WmGenericCallbackFn = fn(&mut BContext);
#[derive(Clone, Copy, Debug, Default)]
pub struct WmGenericCallback { pub func: Option<WmGenericCallbackFn> }

#[derive(Clone, Debug, Default)]
pub struct WmOperatorType {
    pub name: String,
    pub idname: String,
    pub description: String,
}
#[derive(Clone, Debug, Default)]
pub struct WmOperator { pub type_idname: String }

/// Deferred post-read work, stored when initialisation is incomplete.
#[derive(Clone, Debug, Default)]
pub struct WmFileReadPostParams {
    pub filepath: String,
    pub use_data: bool,
    pub use_userdef: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmHomeFileReadParams {
    pub use_data: bool,
    pub use_userdef: bool,
    pub use_factory_settings: bool,
    pub use_factory_settings_app_template_only: bool,
    pub use_empty_data: bool,
    pub is_first_time: bool,
    pub filepath_startup_override: Option<String>,
    pub app_template_override: Option<String>,
}
impl WmHomeFileReadParams {
    pub fn startup() -> Self {
        Self { use_data: true, use_userdef: true, is_first_time: true,
               ..Default::default() }
    }
    pub fn factory_settings() -> Self {
        Self { use_data: true, use_userdef: true, use_factory_settings: true,
               ..Default::default() }
    }
    pub fn new_file() -> Self {
        Self { use_data: true, use_userdef: false, ..Default::default() }
    }
}

pub fn wm_history_file_read(wm: &mut WmWindowManager) {
    wm.history_read = true;
}

/// When `defer_post` is set, post-read params are returned instead of
/// running immediately (first-startup initialisation ordering).
pub fn wm_homefile_read_ex(
    ctx: &mut BContext, params: &WmHomeFileReadParams, reports: &mut ReportList,
    defer_post: bool,
) -> Option<WmFileReadPostParams> {
    ctx.homefile_reads += 1;
    if params.use_factory_settings {
        ctx.main.filepath.clear();
    } else if let Some(path) = &params.filepath_startup_override {
        ctx.main.filepath = path.clone();
    }
    if params.use_empty_data {
        ctx.main.has_unsaved_changes = false;
    }
    reports.add("homefile read");
    if defer_post {
        Some(WmFileReadPostParams {
            filepath: ctx.main.filepath.clone(),
            use_data: params.use_data,
            use_userdef: params.use_userdef,
        })
    } else {
        wm_homefile_read_post(ctx, &WmFileReadPostParams {
            filepath: ctx.main.filepath.clone(),
            use_data: params.use_data,
            use_userdef: params.use_userdef,
        });
        None
    }
}

pub fn wm_homefile_read(
    ctx: &mut BContext, params: &WmHomeFileReadParams, reports: &mut ReportList) {
    let _ = wm_homefile_read_ex(ctx, params, reports, false);
}

pub fn wm_homefile_read_post(ctx: &mut BContext, params: &WmFileReadPostParams) {
    if params.use_data && !params.filepath.is_empty()
        && !ctx.wm.recent_files.contains(&params.filepath) {
        ctx.wm.recent_files.insert(0, params.filepath.clone());
    }
}

pub fn wm_file_read_report(main: &Main, win: &mut WmWindow) {
    win.title = if main.filepath.is_empty() {
        "Blender".into()
    } else {
        main.filepath.clone()
    };
}

pub fn wm_close_file_dialog(ctx: &mut BContext, post_action: Option<WmGenericCallback>) {
    ctx.close_dialog_shown = true;
    if let Some(callback) = post_action {
        if let Some(func) = callback.func { func(ctx); }
    }
}

/// True when a confirmation dialog was created; the caller should
/// then return OPERATOR_INTERFACE and wait for the user.
pub fn wm_operator_close_file_dialog_if_needed(
    ctx: &mut BContext, _op: &WmOperator,
    post_action_fn: Option<WmGenericCallbackFn>,
) -> bool {
    if !wm_file_or_session_data_has_unsaved_changes(&ctx.main, &ctx.wm) {
        return false;
    }
    wm_close_file_dialog(ctx, Some(WmGenericCallback { func: post_action_fn }));
    true
}

pub fn wm_file_or_session_data_has_unsaved_changes(
    main: &Main, wm: &WmWindowManager) -> bool {
    main.has_unsaved_changes || wm.session_has_unsaved_changes
}

/// Warn before overwriting a file written by a newer Blender.
pub fn wm_save_file_overwrite_dialog(ctx: &mut BContext, _op: &mut WmOperator) {
    if ctx.main.file_version_newer {
        ctx.overwrite_dialog_shown = true;
    }
}

macro_rules! file_operator {
    ($fn_name:ident, $name:expr, $idname:expr) => {
        pub fn $fn_name(ot: &mut WmOperatorType) {
            ot.name = $name.into();
            ot.idname = $idname.into();
        }
    };
}
file_operator!(wm_ot_save_auto_save, "Save Auto-Save", "WM_OT_save_auto_save");
file_operator!(wm_ot_save_homefile, "Save Startup File", "WM_OT_save_homefile");
file_operator!(wm_ot_save_userpref, "Save Preferences", "WM_OT_save_userpref");
file_operator!(wm_ot_read_userpref, "Load Preferences", "WM_OT_read_userpref");
file_operator!(wm_ot_read_factory_userpref, "Load Factory Preferences",
               "WM_OT_read_factory_userpref");
file_operator!(wm_ot_read_history, "Read History", "WM_OT_read_history");
file_operator!(wm_ot_read_homefile, "Load Startup File", "WM_OT_read_homefile");
file_operator!(wm_ot_read_factory_settings, "Load Factory Settings",
               "WM_OT_read_factory_settings");
file_operator!(wm_ot_open_mainfile, "Open", "WM_OT_open_mainfile");
file_operator!(wm_ot_revert_mainfile, "Revert", "WM_OT_revert_mainfile");
file_operator!(wm_ot_recover_last_session, "Recover Last Session",
               "WM_OT_recover_last_session");
file_operator!(wm_ot_recover_auto_save, "Recover Auto Save",
               "WM_OT_recover_auto_save");
file_operator!(wm_ot_save_as_mainfile, "Save As", "WM_OT_save_as_mainfile");
file_operator!(wm_ot_save_mainfile, "Save", "WM_OT_save_mainfile");
file_operator!(wm_ot_clear_recent_files, "Clear Recent Files List",
               "WM_OT_clear_recent_files");
file_operator!(wm_ot_clear_recent_projects, "Clear Recent Projects List",
               "WM_OT_clear_recent_projects");
file_operator!(wm_ot_link, "Link", "WM_OT_link");
file_operator!(wm_ot_append, "Append", "WM_OT_append");
file_operator!(wm_ot_id_linked_relocate, "Relocate Linked ID",
               "WM_OT_id_linked_relocate");
file_operator!(wm_ot_lib_relocate, "Relocate Library", "WM_OT_lib_relocate");
file_operator!(wm_ot_lib_reload, "Reload Library", "WM_OT_lib_reload");
file_operator!(wm_ot_set_working_color_space, "Set Working Color Space",
               "WM_OT_set_working_color_space");

pub fn wm_files_operatortypes() -> Vec<WmOperatorType> {
    let registrars: &[fn(&mut WmOperatorType)] = &[
        wm_ot_save_auto_save, wm_ot_save_homefile, wm_ot_save_userpref,
        wm_ot_read_userpref, wm_ot_read_factory_userpref, wm_ot_read_history,
        wm_ot_read_homefile, wm_ot_read_factory_settings, wm_ot_open_mainfile,
        wm_ot_revert_mainfile, wm_ot_recover_last_session,
        wm_ot_recover_auto_save, wm_ot_save_as_mainfile, wm_ot_save_mainfile,
        wm_ot_clear_recent_files, wm_ot_clear_recent_projects, wm_ot_link,
        wm_ot_append, wm_ot_id_linked_relocate, wm_ot_lib_relocate,
        wm_ot_lib_reload, wm_ot_set_working_color_space,
    ];
    registrars.iter().map(|register| {
        let mut ot = WmOperatorType::default();
        register(&mut ot);
        ot
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn homefile_and_recents() {
        let mut ctx = BContext::default();
        let mut reports = ReportList::default();
        let mut params = WmHomeFileReadParams::startup();
        params.filepath_startup_override = Some("/tmp/startup.blend".into());
        let deferred = wm_homefile_read_ex(&mut ctx, &params, &mut reports, true);
        assert!(deferred.is_some());
        wm_homefile_read_post(&mut ctx, &deferred.unwrap());
        assert_eq!(ctx.wm.recent_files, vec!["/tmp/startup.blend"]);
        wm_history_file_read(&mut ctx.wm);
        assert!(ctx.wm.history_read);
    }
    #[test]
    fn dialogs_and_operators() {
        let mut ctx = BContext::default();
        let op = WmOperator::default();
        assert!(!wm_operator_close_file_dialog_if_needed(&mut ctx, &op, None));
        ctx.main.has_unsaved_changes = true;
        assert!(wm_operator_close_file_dialog_if_needed(&mut ctx, &op, None));
        assert!(ctx.close_dialog_shown);
        let mut op_mut = WmOperator::default();
        wm_save_file_overwrite_dialog(&mut ctx, &mut op_mut);
        assert!(!ctx.overwrite_dialog_shown);
        ctx.main.file_version_newer = true;
        wm_save_file_overwrite_dialog(&mut ctx, &mut op_mut);
        assert!(ctx.overwrite_dialog_shown);
        let types = wm_files_operatortypes();
        assert_eq!(types.len(), 22);
        assert!(types.iter().any(|ot| ot.idname == "WM_OT_open_mainfile"));
    }
}
