//! Cycles add-on entry point: `CyclesRender` engine class and
//! register/unregister orchestration. bpy types and the sibling
//! modules (engine/ui/operators/properties/presets/version_update)
//! are stand-in traits; call order matches the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/__init__.py";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str = "written-partial: bpy RenderEngine/registration and sibling addon modules are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlInfo {
    pub name: &'static str,
    pub author: &'static str,
    pub blender: (u32, u32, u32),
    pub description: &'static str,
    pub warning: &'static str,
    pub doc_url: &'static str,
    pub tracker_url: &'static str,
    pub support: &'static str,
    pub category: &'static str,
}
pub const BL_INFO: BlInfo = BlInfo {
    name: "Cycles Render Engine", author: "", blender: (2, 80, 0),
    description: "Cycles renderer integration", warning: "",
    doc_url: "https://docs.blender.org/manual/en/latest/render/cycles/",
    tracker_url: "", support: "OFFICIAL", category: "Render",
};

/// Modules reloaded on the add-on reload path, in order.
pub const RELOAD_MODULES: &[&str] =
    &["engine", "version_update", "ui", "operators", "properties",
      "presets", "maketx"];

pub fn reload_modules_present(locals: &[&str]) -> Vec<&'static str> {
    if !locals.contains(&"bpy") { return Vec::new(); }
    RELOAD_MODULES.iter().copied()
        .filter(|m| locals.contains(m)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineClassDecl {
    pub class_name: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_use_eevee_viewport: bool,
    pub bl_use_preview: bool,
    pub bl_use_exclude_layers: bool,
    pub bl_use_spherical_stereo: bool,
    pub bl_use_custom_freestyle: bool,
}
pub const CYCLES_RENDER: EngineClassDecl = EngineClassDecl {
    class_name: "CyclesRender", bl_idname: "CYCLES", bl_label: "Cycles",
    bl_use_eevee_viewport: true, bl_use_preview: true,
    bl_use_exclude_layers: true, bl_use_spherical_stereo: true,
    bl_use_custom_freestyle: true,
};
pub const CLASSES: &[EngineClassDecl] = &[CYCLES_RENDER];

/// Sibling-module operations the engine class delegates to.
pub trait EngineModule {
    fn free(&mut self);
    fn create(&mut self, preview_osl: Option<bool>, viewport: bool);
    fn reset(&mut self);
    fn render(&mut self);
    fn render_frame_finish(&mut self);
    fn draw(&mut self);
    fn bake(&mut self, pass_type: i32, pass_filter: i32,
            width: i32, height: i32);
    fn sync(&mut self);
    fn view_draw(&mut self);
    fn view_pause(&mut self, pause: bool);
    fn with_osl(&self) -> bool;
    fn register_passes(&mut self);
    fn exit(&mut self);
    fn init(&mut self);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportKind { Error, Warning, Info }

pub struct CyclesRender<E: EngineModule> {
    pub engine: E,
    pub has_session: bool,
    pub is_preview: bool,
    /// `scene.cycles.shading_system` for preview creation.
    pub preview_shading_system_osl: bool,
    pub reports: Vec<(ReportKind, String)>,
}

impl<E: EngineModule> CyclesRender<E> {
    pub fn new(engine: E) -> Self {
        Self { engine, has_session: false, is_preview: false,
            preview_shading_system_osl: false, reports: Vec::new() }
    }
    /// `__del__`
    pub fn free(&mut self) { self.engine.free(); self.has_session = false; }

    pub fn update(&mut self) {
        if !self.has_session {
            if self.is_preview {
                self.engine.create(Some(self.preview_shading_system_osl), false);
            } else {
                self.engine.create(None, false);
            }
            self.has_session = true;
        }
        self.engine.reset();
    }
    pub fn render(&mut self) { self.engine.render(); }
    pub fn render_frame_finish(&mut self) { self.engine.render_frame_finish(); }
    pub fn draw(&mut self) { self.engine.draw(); }
    pub fn bake(&mut self, pass_type: i32, pass_filter: i32,
                width: i32, height: i32) {
        self.engine.bake(pass_type, pass_filter, width, height);
    }
    pub fn view_update(&mut self) {
        if !self.has_session {
            self.engine.create(None, true);
            self.has_session = true;
        }
        self.engine.reset();
        self.engine.sync();
    }
    pub fn view_draw(&mut self) { self.engine.view_draw(); }
    pub fn view_pause(&mut self) { self.engine.view_pause(true); }
    pub fn view_resume(&mut self) { self.engine.view_pause(false); }

    pub fn update_script_node(&mut self, osl: &mut dyn FnMut(&mut Vec<(ReportKind, String)>)) {
        if self.engine.with_osl() {
            osl(&mut self.reports);
        } else {
            self.reports.push((ReportKind::Error,
                "OSL support disabled in this build".into()));
        }
    }
    pub fn update_custom_camera(&mut self, osl: &mut dyn FnMut(&mut Vec<(ReportKind, String)>)) {
        if self.engine.with_osl() {
            osl(&mut self.reports);
        } else {
            self.reports.push((ReportKind::Error,
                "OSL support disabled in this build".into()));
        }
    }
    pub fn update_render_passes(&mut self) { self.engine.register_passes(); }
}

pub fn engine_exit<E: EngineModule>(engine: &mut E) { engine.exit(); }

// ---- register / unregister ----------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddonRegistration {
    pub atexit_engine_exit: bool,
    pub engine_initialized: bool,
    pub modules_registered: Vec<&'static str>,
    pub classes_registered: Vec<&'static str>,
    pub version_update_handler: bool,
    pub cli_commands: Vec<&'static str>,
}

/// Order: atexit (unregister-then-register, once), engine.init,
/// properties, ui, operators, presets, engine class, version-update
/// handler, `maketx` CLI command.
pub fn register<E: EngineModule>(engine: &mut E) -> AddonRegistration {
    engine.init();
    AddonRegistration {
        atexit_engine_exit: true,
        engine_initialized: true,
        modules_registered: vec!["properties", "ui", "operators", "presets"],
        classes_registered: CLASSES.iter().map(|c| c.class_name).collect(),
        version_update_handler: true,
        cli_commands: vec!["maketx"],
    }
}

/// Order: version-update handler removal, CLI commands, ui,
/// operators, properties, presets, engine class. (Note properties/
/// presets order differs from register.)
pub fn unregister(reg: &mut AddonRegistration) {
    reg.version_update_handler = false;
    reg.cli_commands.clear();
    reg.modules_registered.clear();
    reg.classes_registered.clear();
}
pub const UNREGISTER_MODULE_ORDER: &[&str] =
    &["ui", "operators", "properties", "presets"];

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeEngine { calls: Vec<String>, osl: bool }
    impl EngineModule for FakeEngine {
        fn free(&mut self) { self.calls.push("free".into()); }
        fn create(&mut self, preview_osl: Option<bool>, viewport: bool) {
            self.calls.push(format!("create:{preview_osl:?}:{viewport}"));
        }
        fn reset(&mut self) { self.calls.push("reset".into()); }
        fn render(&mut self) { self.calls.push("render".into()); }
        fn render_frame_finish(&mut self) {}
        fn draw(&mut self) {}
        fn bake(&mut self, _t: i32, _f: i32, _w: i32, _h: i32) {}
        fn sync(&mut self) { self.calls.push("sync".into()); }
        fn view_draw(&mut self) {}
        fn view_pause(&mut self, pause: bool) {
            self.calls.push(format!("pause:{pause}"));
        }
        fn with_osl(&self) -> bool { self.osl }
        fn register_passes(&mut self) {}
        fn exit(&mut self) { self.calls.push("exit".into()); }
        fn init(&mut self) { self.calls.push("init".into()); }
    }
    #[test]
    fn engine_lifecycle() {
        let mut render = CyclesRender::new(FakeEngine::default());
        render.is_preview = true;
        render.preview_shading_system_osl = true;
        render.update();
        render.update(); // session exists: reset only
        assert_eq!(render.engine.calls,
            vec!["create:Some(true):false", "reset", "reset"]);
        render.view_pause(); render.view_resume();
        assert!(render.engine.calls.contains(&"pause:true".to_string()));
        render.update_script_node(&mut |_| panic!("osl disabled"));
        assert_eq!(render.reports[0].0, ReportKind::Error);
    }
    #[test]
    fn registration() {
        let mut engine = FakeEngine::default();
        let mut reg = register(&mut engine);
        assert_eq!(engine.calls, vec!["init"]);
        assert_eq!(reg.cli_commands, vec!["maketx"]);
        unregister(&mut reg);
        assert!(reg.classes_registered.is_empty());
        assert_eq!(reload_modules_present(&["bpy", "ui", "engine"]),
            vec!["engine", "ui"]);
    }
}
