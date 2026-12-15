//! BlenderSession declaration: state bridging a host render engine and a
//! Cycles session. Own-word mirror over stand-in host/session types; the
//! method bodies live in the session_cpp mirror.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/session.h";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str = "written";

/// Host datablock stand-ins (identity + the fields the session reads).
#[derive(Clone, Debug, Default)] pub struct BScreen { pub id_name: String }
#[derive(Clone, Debug, Default)] pub struct Depsgraph { pub scene_name: String, pub updated: bool }
#[derive(Clone, Debug, Default)] pub struct Main { pub filepath: String }
#[derive(Clone, Debug, Default)] pub struct BObject { pub name: String }
#[derive(Clone, Debug, Default)] pub struct RegionView3d { pub view_matrix: [f32; 16] }
#[derive(Clone, Debug, Default)] pub struct RenderData { pub resolution_x: i32, pub resolution_y: i32, pub resolution_percentage: i32 }
#[derive(Clone, Debug, Default)] pub struct RenderEngine { pub name: String, pub is_preview: bool, pub cancelled: bool }
#[derive(Clone, Debug, Default)] pub struct BScene { pub name: String, pub frame: i32 }
#[derive(Clone, Debug, Default)] pub struct SpaceImage { pub image_name: String }
#[derive(Clone, Debug, Default)] pub struct UserDef { pub use_developer_ui: bool }
#[derive(Clone, Debug, Default)] pub struct View3d { pub shading_rendered: bool }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeviceTypeMask { #[default] All, CpuOnly, GpuOnly, None }
#[derive(Clone, Debug, Default)]
pub struct ImageMetaData { pub entries: Vec<(String, String)> }
/// Cycles-side stand-ins.
#[derive(Clone, Debug, Default)] pub struct Scene { pub name: String, pub modified: bool }
#[derive(Clone, Debug, Default)] pub struct Session { pub running: bool, pub samples_done: i32, pub error: String }
#[derive(Clone, Debug, Default)] pub struct BlenderSync { pub has_updates: bool }
#[derive(Clone, Debug, Default)] pub struct BlenderDisplayDriver { pub width: i32, pub height: i32 }

#[derive(Clone, Debug, Default)]
pub struct DrawState { pub last_pass_index: i32 }

/// One render session bound to a host engine. Offline construction has no
/// viewport; interactive construction carries screen/view/region and size.
#[derive(Clone, Debug)]
pub struct BlenderSession {
    pub background: bool,
    pub view_paused: bool,
    pub session: Option<Session>,
    pub scene: Option<Scene>,
    pub sync: Option<BlenderSync>,
    pub last_redraw_time: f64,
    pub b_engine: RenderEngine,
    pub b_userpref: UserDef,
    pub b_data: Option<Main>,
    pub b_render: Option<RenderData>,
    pub b_depsgraph: Option<Depsgraph>,
    /// May become invalid after host memory is freed between layers.
    pub b_scene: Option<BScene>,
    pub b_screen: Option<BScreen>,
    pub b_v3d: Option<View3d>,
    pub b_rv3d: Option<RegionView3d>,
    pub b_rlay_name: String,
    pub b_rview_name: String,
    pub last_status: String,
    pub last_error: String,
    pub last_progress: f64,
    pub last_status_time: f64,
    pub width: i32,
    pub height: i32,
    pub pixelsize: f32,
    pub preview_osl: bool,
    pub start_resize_time: f64,
    pub use_developer_ui: bool,
    pub draw_state: DrawState,
    pub display_driver: Option<BlenderDisplayDriver>,
    pub full_buffer_files: Vec<String>,
    pub bake_id: i32,
}
/// Process-wide session settings, usually from command-line arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlobalSessionState {
    pub device_override: DeviceTypeMask,
    /// Command-line run: no windows, extra optimisation allowed.
    pub headless: bool,
    pub print_render_stats: bool,
}
impl Default for GlobalSessionState {
    fn default() -> Self { Self { device_override: DeviceTypeMask::All,
        headless: false, print_render_stats: false } }
}
impl BlenderSession {
    pub fn new_offline(b_engine: RenderEngine, b_userpref: UserDef,
                       b_data: Main, preview_osl: bool) -> Self {
        Self::base(b_engine, b_userpref, Some(b_data), preview_osl, true)
    }
    pub fn new_interactive(b_engine: RenderEngine, b_userpref: UserDef, b_data: Main,
                           b_screen: Option<BScreen>, b_v3d: Option<View3d>,
                           b_rv3d: Option<RegionView3d>, width: i32, height: i32) -> Self {
        let mut s = Self::base(b_engine, b_userpref, Some(b_data), false, false);
        s.b_screen = b_screen; s.b_v3d = b_v3d; s.b_rv3d = b_rv3d;
        s.width = width; s.height = height; s
    }
    fn base(b_engine: RenderEngine, b_userpref: UserDef, b_data: Option<Main>,
            preview_osl: bool, background: bool) -> Self {
        let dev = b_userpref.use_developer_ui;
        Self { background, view_paused: false, session: None, scene: None, sync: None,
            last_redraw_time: 0.0, b_engine, b_userpref, b_data, b_render: None,
            b_depsgraph: None, b_scene: None, b_screen: None, b_v3d: None, b_rv3d: None,
            b_rlay_name: String::new(), b_rview_name: String::new(),
            last_status: String::new(), last_error: String::new(), last_progress: 0.0,
            last_status_time: 0.0, width: 0, height: 0, pixelsize: 1.0, preview_osl,
            start_resize_time: 0.0, use_developer_ui: dev,
            draw_state: DrawState { last_pass_index: -1 }, display_driver: None,
            full_buffer_files: Vec::new(), bake_id: 0 }
    }
    pub fn is_interactive(&self) -> bool { !self.background }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn constructors_set_mode_and_size() {
        let off = BlenderSession::new_offline(Default::default(), Default::default(),
                                              Default::default(), true);
        assert!(off.background && off.preview_osl && off.draw_state.last_pass_index == -1);
        let view = BlenderSession::new_interactive(Default::default(), Default::default(),
            Default::default(), None, None, None, 800, 600);
        assert!(view.is_interactive() && view.width == 800 && view.height == 600);
    }
}
