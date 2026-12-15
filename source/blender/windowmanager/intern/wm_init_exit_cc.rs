//! Rust equivalent of upstream `wm_init_exit.cc`: startup/shutdown
//! sequencing over stand-in global/context records. GHOST, GPU, Python,
//! sound, editors and every subsystem init/free are recorded actions in
//! upstream order; the branching (background vs interactive, splash and
//! last-project checks, exit-action gating, delayed exit) is real logic.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_init_exit.cc";
pub const ORIGINAL_LINES: u32 = 791;
pub const STATUS: &str =
    "written-partial: GHOST/GPU/Python/sound/editor subsystem init+free recorded as ordered actions, not executed; sequencing and gating logic implemented";

pub const EXIT_SUCCESS: i32 = 0;
pub const EXIT_FAILURE: i32 = 1;
/// `WM_UI_HANDLER_BREAK` returned by the delayed-exit UI handler.
pub const WM_UI_HANDLER_BREAK: i32 = 1;
/// Splash operator invoked by `WM_init_splash`.
pub const SPLASH_OPERATOR: &str = "WM_OT_splash";
/// Python entry points evaluated by this file.
pub const PY_LOAD_SCRIPTS_EXTENSIONS: &str = "bpy.utils.load_scripts_extensions()";
pub const PY_ON_EXIT: &str = "bpy.utils._on_exit()";
/// Log references declared at file scope.
pub const LOG_REFS: [&str; 5] = ["operator", "event", "tool.gizmo", "msgbus.pub", "msgbus.sub"];

/// Global state (`G`/`U` fields this file branches on).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InitExitGlobals {
    pub background: bool,
    pub factory_startup: bool,
    pub start_with_console: bool,
    pub gpu_is_init: bool,
    pub gpu_backend_supported: bool,
    pub debug_gpu_compile_shaders: bool,
    pub is_rendering: bool,
    pub python_initialized: bool,
    pub has_context: bool,
    pub has_window_manager: bool,
    pub window_count: usize,
    pub active_window: Option<usize>,
    pub splash_disable: bool,
    pub blendfile_path: String,
    pub preferences_exist: bool,
    pub project_remember: bool,
    pub last_project_root: String,
    pub last_project_is_dir: bool,
    pub pref_save_on_exit: bool,
    pub userpref_no_save_on_exit: bool,
    pub userdef_dirty: bool,
    pub platform_checks_pass: bool,
    pub quiet: bool,
    pub recent_files: Vec<String>,
    pub script_reload_tagged: bool,
}

/// One recorded subsystem effect, named after the upstream call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InitExitAction {
    Call(&'static str),
    /// `WM_exit(C, code)` requested from inside init.
    Exit(i32),
    /// Delayed-exit UI handler installed on a window + mousemove queued.
    ScheduleDelayedExit { window: usize },
    EvalPython(&'static str),
    WriteQuitFile { compressed_recover: bool },
    SaveUserPreferences,
    StoreLastProject(String),
    FreeRecentFiles { count: usize },
    PrintExitMessage,
}

/// `WM_init_state_start_with_console_set` (file-static flag).
pub fn init_state_start_with_console_set(globals: &mut InitExitGlobals, value: bool) {
    globals.start_with_console = value;
}

/// `WM_init_gpu_backend`.
pub fn init_gpu_backend(actions: &mut Vec<InitExitAction>) {
    actions.push(InitExitAction::Call("GPU_backend_type_selection_detect"));
}

/// `WM_init_gpu_offscreen`: background mode initialises GHOST here;
/// unsupported backend aborts before `GPU_init`; sets `gpu_is_init`.
/// Returns false when the backend is unsupported (upstream returns
/// early without marking GPU initialised).
pub fn init_gpu_offscreen(globals: &mut InitExitGlobals, actions: &mut Vec<InitExitAction>) -> bool {
    if globals.background {
        init_gpu_backend(actions);
        actions.push(InitExitAction::Call("wm_ghost_init_background"));
    }
    if !globals.gpu_backend_supported {
        return false;
    }
    actions.push(InitExitAction::Call("GPU_init"));
    if globals.debug_gpu_compile_shaders {
        actions.push(InitExitAction::Call("GPU_shader_compile_static"));
    }
    globals.gpu_is_init = true;
    true
}

/// `sound_jack_sync_callback`: skipped while rendering and for scenes
/// without audio sync; otherwise forwards mode/time to the evaluated
/// scene. `scene_audio_sync` is `scene->audio.flag & AUDIO_SYNC`.
pub fn sound_jack_sync_callback(
    globals: &InitExitGlobals,
    scene_audio_sync: bool,
    actions: &mut Vec<InitExitAction>,
) {
    if globals.is_rendering {
        return;
    }
    if !scene_audio_sync {
        return;
    }
    actions.push(InitExitAction::Call("BKE_sound_jack_scene_update"));
}

/// Inputs `WM_init` reads besides globals.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InitParams {
    pub app_template_override: Option<String>,
    pub homefile_read_produced_window: bool,
    pub ndof_deadzone: f32,
}

/// `WM_init`: the full startup sequence. Interactive mode initialises
/// GHOST first and, after the home file, requires a window (exiting
/// with failure otherwise), checks platform support (exit -1), and
/// brings up GPU/UI; keyconfig init is bracketed by postponement, with
/// scripts/extensions loaded between keymaps and add-ons.
pub fn wm_init(globals: &mut InitExitGlobals, params: &InitParams) -> Vec<InitExitAction> {
    let mut actions = Vec::new();
    if !globals.background {
        actions.push(InitExitAction::Call("wm_ghost_init"));
        actions.push(InitExitAction::Call("wm_init_cursor_data"));
        actions.push(InitExitAction::Call("BKE_sound_jack_sync_callback_set"));
    }
    for call in [
        "BKE_addon_pref_type_init",
        "BKE_keyconfig_pref_type_init",
        "WM_paneltype_init",
        "WM_menutype_init",
        "WM_uilisttype_init",
        "wm_gizmotype_init",
        "wm_gizmogrouptype_init",
        "ED_undosys_type_init",
        "register_library_and_region_callbacks",
        "ED_spacetypes_init",
        "ED_node_init_butfuncs",
        "BLF_init",
    ] {
        actions.push(InitExitAction::Call(call));
    }
    if !globals.background {
        actions.push(InitExitAction::Call("recents::init_async"));
    }
    for call in [
        "BLT_lang_init",
        "BKE_icons_init",
        "BKE_preview_images_init",
        "WM_msgbus_types_init",
        "BKE_studiolight_init",
        "wm_homefile_read",
        "ED_file_init",
    ] {
        actions.push(InitExitAction::Call(call));
    }
    let _ = params.app_template_override.as_deref();
    if !globals.background {
        if !globals.has_window_manager || globals.window_count == 0 {
            if !params.homefile_read_produced_window {
                actions.push(InitExitAction::Exit(EXIT_FAILURE));
                return actions;
            }
        }
        actions.push(InitExitAction::Call("GPU_render_begin"));
        actions.push(InitExitAction::Call("WM_ndof_deadzone_set"));
        init_gpu_offscreen(globals, &mut actions);
        if !globals.platform_checks_pass {
            actions.push(InitExitAction::Exit(-1));
            return actions;
        }
        for call in ["GPU_context_begin_frame", "ui::init", "GPU_context_end_frame", "GPU_render_end"] {
            actions.push(InitExitAction::Call(call));
        }
    }
    for call in ["bke::subdiv::init", "ED_spacemacros_init", "BPY_python_start", "BPY_python_reset"] {
        actions.push(InitExitAction::Call(call));
    }
    globals.python_initialized = true;
    if !globals.background && globals.start_with_console {
        actions.push(InitExitAction::Call("wm_console_toggle"));
    }
    actions.push(InitExitAction::Call("ED_render_clear_mtex_copybuf"));
    if !globals.background {
        actions.push(InitExitAction::Call("ui::string_search::read_recent_searches_file"));
    }
    for call in [
        "remember_last_library_path",
        "CTX_py_init_set",
        "WM_keyconfig_update_postpone_begin",
        "WM_keyconfig_init",
    ] {
        actions.push(InitExitAction::Call(call));
    }
    init_scripts_extensions_once(&mut actions);
    actions.push(InitExitAction::Call("WM_keyconfig_update_postpone_end"));
    actions.push(InitExitAction::Call("WM_keyconfig_update_on_startup"));
    actions
}

/// `wm_init_splash_show_on_startup_check`: disabled in preferences
/// never shows; no loaded file shows; a loaded file shows only when
/// no user preferences exist yet.
pub fn splash_show_on_startup_check(globals: &InitExitGlobals) -> bool {
    if globals.splash_disable {
        return false;
    }
    if globals.blendfile_path.is_empty() {
        return true;
    }
    !globals.preferences_exist
}

/// `WM_init_splash`: needs a window; invokes the splash operator.
pub fn init_splash(globals: &InitExitGlobals, actions: &mut Vec<InitExitAction>) {
    if globals.window_count == 0 {
        return;
    }
    actions.push(InitExitAction::Call(SPLASH_OPERATOR));
}

/// `WM_init_splash_on_startup`.
pub fn init_splash_on_startup(globals: &InitExitGlobals) -> Vec<InitExitAction> {
    let mut actions = Vec::new();
    if splash_show_on_startup_check(globals) {
        init_splash(globals, &mut actions);
    }
    actions
}

/// `wm_init_last_project_on_startup`: background mode or the remember
/// preference off skips; the stored root must be a non-empty directory.
pub fn init_last_project_on_startup(
    globals: &InitExitGlobals,
    actions: &mut Vec<InitExitAction>,
) -> bool {
    if globals.background || !globals.project_remember {
        return false;
    }
    if globals.last_project_root.is_empty() || !globals.last_project_is_dir {
        return false;
    }
    actions.push(InitExitAction::Call("BKE_blender_project_init_from_root_path"));
    true
}

/// `wm_exit_project_data_store`: autosave project config and remember
/// the root path in recents.
pub fn exit_project_data_store(
    project_root: &str,
    actions: &mut Vec<InitExitAction>,
) {
    actions.push(InitExitAction::Call("BKE_blender_project_config_autosave"));
    actions.push(InitExitAction::StoreLastProject(project_root.to_string()));
}

/// `wm_init_scripts_extensions_once` (Python builds only upstream).
pub fn init_scripts_extensions_once(actions: &mut Vec<InitExitAction>) {
    actions.push(InitExitAction::EvalPython(PY_LOAD_SCRIPTS_EXTENSIONS));
}

/// `free_openrecent`.
pub fn free_openrecent(globals: &mut InitExitGlobals, actions: &mut Vec<InitExitAction>) {
    let count = globals.recent_files.len();
    globals.recent_files.clear();
    actions.push(InitExitAction::FreeRecentFiles { count });
}

/// `wm_exit_handler`: exits successfully, breaks handler processing.
pub fn exit_handler(actions: &mut Vec<InitExitAction>) -> i32 {
    actions.push(InitExitAction::Exit(EXIT_SUCCESS));
    WM_UI_HANDLER_BREAK
}

/// `wm_exit_schedule_delayed`: install the exit handler on the active
/// window when there is one, otherwise on every window (non-interactive
/// fallback), queueing a mousemove so the handler actually runs.
pub fn exit_schedule_delayed(globals: &InitExitGlobals) -> Vec<InitExitAction> {
    match globals.active_window {
        Some(window) => vec![InitExitAction::ScheduleDelayedExit { window }],
        None => (0..globals.window_count)
            .map(|window| InitExitAction::ScheduleDelayedExit { window })
            .collect(),
    }
}

/// `WM_exit_ex`: ordered teardown. User exit actions (project store,
/// quit file, preference save, autorun revert reset) only run when
/// `do_user_exit_actions`; background mode asserts they are off.
/// Python `atexit` runs before Python itself ends; GPU exit only when
/// the GPU was initialised.
pub fn wm_exit_ex(
    globals: &mut InitExitGlobals,
    do_python_exit: bool,
    do_user_exit_actions: bool,
    project_root: &str,
) -> Vec<InitExitAction> {
    let mut actions = Vec::new();
    debug_assert!(!globals.background || !do_user_exit_actions);
    if globals.has_context {
        actions.push(InitExitAction::Call("BKE_callback_exec_exit_pre"));
    }
    if globals.has_context && globals.has_window_manager {
        if do_user_exit_actions {
            exit_project_data_store(project_root, &mut actions);
            actions.push(InitExitAction::Call("ED_editors_flush_edits"));
            actions.push(InitExitAction::Call("ED_image_internal_autosave_flush"));
            actions.push(InitExitAction::WriteQuitFile { compressed_recover: true });
        }
        actions.push(InitExitAction::Call("WM_jobs_kill_all"));
        for _ in 0..globals.window_count {
            actions.push(InitExitAction::Call("WM_event_remove_handlers"));
            actions.push(InitExitAction::Call("WM_event_remove_modal_handlers"));
            actions.push(InitExitAction::Call("ED_screen_exit"));
        }
        if !globals.background {
            actions.push(InitExitAction::Call("ui::string_search::write_recent_searches_file"));
        }
        if do_user_exit_actions {
            if globals.pref_save_on_exit
                && !globals.userpref_no_save_on_exit
                && globals.userdef_dirty
            {
                actions.push(InitExitAction::SaveUserPreferences);
            }
            actions.push(InitExitAction::Call("wm_test_autorun_revert_action_set_clear"));
        }
    }
    if globals.has_context && globals.python_initialized {
        actions.push(InitExitAction::EvalPython(PY_ON_EXIT));
    }
    for call in [
        "BKE_blender_cli_command_free_all",
        "WM_paneltype_clear",
        "BKE_addon_pref_type_free",
        "BKE_keyconfig_pref_type_free",
        "BKE_materials_exit",
        "wm_operatortype_free",
        "wm_surfaces_free",
        "wm_dropbox_free",
        "WM_menutype_free",
    ] {
        actions.push(InitExitAction::Call(call));
    }
    if globals.has_context {
        actions.push(InitExitAction::Call("ED_editors_exit"));
    }
    free_openrecent(globals, &mut actions);
    for call in [
        "BKE_mball_cubeTable_free",
        "RE_FreeAllRender",
        "RE_engines_exit",
        "ED_preview_free_dbase",
        "BKE_tracking_clipboard_free",
        "BKE_mask_clipboard_free",
        "BKE_vfont_clipboard_free",
        "wm_clipboard_free",
        "BKE_blender_free",
        "ED_undosys_type_free",
    ] {
        actions.push(InitExitAction::Call(call));
    }
    if globals.gpu_is_init {
        actions.push(InitExitAction::Call("GPU_context_discard"));
    }
    for call in [
        "ED_gpencil_anim_copybuf_free",
        "wm_gizmomaptypes_free",
        "wm_gizmogrouptype_free",
        "wm_gizmotype_free",
        "WM_uilisttype_free",
        "BLF_exit",
    ] {
        actions.push(InitExitAction::Call(call));
    }
    if !globals.background && do_user_exit_actions {
        actions.push(InitExitAction::Call("recents_store"));
    }
    actions.push(InitExitAction::Call("BLT_lang_free"));
    if !globals.has_context || globals.python_initialized {
        if do_python_exit {
            actions.push(InitExitAction::Call("BPY_python_end"));
        }
    }
    actions.push(InitExitAction::Call("ED_file_exit"));
    if globals.gpu_is_init {
        for call in ["GPU_shader_cache_dir_clear_old", "BKE_image_free_gpu_fallback", "GPU_exit"] {
            actions.push(InitExitAction::Call(call));
        }
        globals.gpu_is_init = false;
    }
    actions.push(InitExitAction::Call("BKE_blender_userdef_data_free"));
    actions.push(InitExitAction::Call("wm_ghost_exit"));
    if globals.has_context {
        actions.push(InitExitAction::Call("CTX_free"));
    }
    for call in [
        "BKE_sound_exit_once",
        "BKE_appdir_exit",
        "BKE_blender_atexit",
        "wm_autosave_delete",
        "BKE_tempdir_session_purge",
    ] {
        actions.push(InitExitAction::Call(call));
    }
    actions
}

/// `WM_exit`: user exit actions run unless background; the exit
/// message prints unless quiet. Returns the process exit code.
pub fn wm_exit(
    globals: &mut InitExitGlobals,
    exit_code: i32,
    project_root: &str,
) -> (i32, Vec<InitExitAction>) {
    let do_user_exit_actions = !globals.background;
    let mut actions = wm_exit_ex(globals, true, do_user_exit_actions, project_root);
    if !globals.quiet {
        actions.push(InitExitAction::PrintExitMessage);
    }
    (exit_code, actions)
}

/// `WM_script_tag_reload`.
pub fn script_tag_reload(globals: &mut InitExitGlobals, actions: &mut Vec<InitExitAction>) {
    globals.script_reload_tagged = true;
    actions.push(InitExitAction::Call("WM_gizmoconfig_update_tag_reinit_all"));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn interactive() -> InitExitGlobals {
        InitExitGlobals {
            has_context: true,
            has_window_manager: true,
            window_count: 1,
            active_window: Some(0),
            gpu_backend_supported: true,
            platform_checks_pass: true,
            ..Default::default()
        }
    }
    #[test]
    fn init_interactive_sequence_and_console() {
        let mut g = interactive();
        init_state_start_with_console_set(&mut g, true);
        let mut g2 = g.clone();
        let actions = wm_init(&mut g2, &InitParams::default());
        assert!(actions.contains(&InitExitAction::Call("wm_ghost_init")));
        assert!(actions.contains(&InitExitAction::Call("wm_console_toggle")));
        assert!(g2.gpu_is_init && g2.python_initialized);
        let _ = actions;
    }
    #[test]
    fn init_no_window_exits_failure() {
        let mut g = interactive();
        g.window_count = 0;
        let actions = wm_init(&mut g, &InitParams::default());
        assert_eq!(actions.last(), Some(&InitExitAction::Exit(EXIT_FAILURE)));
    }
    #[test]
    fn splash_and_last_project_gates() {
        let mut g = interactive();
        assert!(splash_show_on_startup_check(&g));
        g.blendfile_path = "/tmp/a.blend".into();
        g.preferences_exist = true;
        assert!(!splash_show_on_startup_check(&g));
        g.splash_disable = true;
        g.blendfile_path.clear();
        assert!(!splash_show_on_startup_check(&g));
        let mut actions = Vec::new();
        g.project_remember = true;
        g.last_project_root = "/proj".into();
        g.last_project_is_dir = true;
        assert!(init_last_project_on_startup(&g, &mut actions));
        g.background = true;
        assert!(!init_last_project_on_startup(&g, &mut actions));
    }
    #[test]
    fn exit_background_skips_user_actions() {
        let mut g = interactive();
        g.background = true;
        g.recent_files = vec!["a.blend".into()];
        let (code, actions) = wm_exit(&mut g, EXIT_SUCCESS, "/proj");
        assert_eq!(code, 0);
        assert!(!actions.iter().any(|a| matches!(a, InitExitAction::WriteQuitFile { .. })));
        assert!(actions.contains(&InitExitAction::FreeRecentFiles { count: 1 }));
        assert!(g.recent_files.is_empty());
    }
    #[test]
    fn delayed_exit_targets() {
        let mut g = interactive();
        assert_eq!(exit_schedule_delayed(&g).len(), 1);
        g.active_window = None;
        g.window_count = 3;
        assert_eq!(exit_schedule_delayed(&g).len(), 3);
    }
}
