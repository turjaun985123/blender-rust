//! Space-type registration API: the table of editor space types
//! initialised at startup, macro registration, file-editor init/exit,
//! and region draw-callback management (activate / draw by phase /
//! remove by handle or by function). Callbacks are named stand-ins;
//! registry lifetime logic is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_space_api.hh";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written-partial: region draw callback execution recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpaceTypeDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub register_fn: &'static str,
}

/// Space types registered by `spacetypes_init`, in startup order.
pub const SPACE_TYPES: &[SpaceTypeDef] = &[
    SpaceTypeDef { idname: "OUTLINER", name: "Outliner", register_fn: "ED_spacetype_outliner" },
    SpaceTypeDef { idname: "VIEW_3D", name: "3D Viewport", register_fn: "ED_spacetype_view3d" },
    SpaceTypeDef { idname: "GRAPH_EDITOR", name: "Graph Editor", register_fn: "ED_spacetype_ipo" },
    SpaceTypeDef { idname: "IMAGE_EDITOR", name: "Image Editor", register_fn: "ED_spacetype_image" },
    SpaceTypeDef { idname: "NODE_EDITOR", name: "Node Editor", register_fn: "ED_spacetype_node" },
    SpaceTypeDef { idname: "PROPERTIES", name: "Properties", register_fn: "ED_spacetype_buttons" },
    SpaceTypeDef { idname: "INFO", name: "Info", register_fn: "ED_spacetype_info" },
    SpaceTypeDef { idname: "FILE_BROWSER", name: "File Browser", register_fn: "ED_spacetype_file" },
    SpaceTypeDef { idname: "DOPESHEET_EDITOR", name: "Dope Sheet", register_fn: "ED_spacetype_action" },
    SpaceTypeDef { idname: "NLA_EDITOR", name: "Nonlinear Animation", register_fn: "ED_spacetype_nla" },
    SpaceTypeDef { idname: "SCRIPT_EDITOR", name: "Scripting", register_fn: "ED_spacetype_script" },
    SpaceTypeDef { idname: "TEXT_EDITOR", name: "Text Editor", register_fn: "ED_spacetype_text" },
    SpaceTypeDef { idname: "CONSOLE", name: "Python Console", register_fn: "ED_spacetype_console" },
    SpaceTypeDef { idname: "PREFERENCES", name: "Preferences", register_fn: "ED_spacetype_userpref" },
    SpaceTypeDef { idname: "CLIP_EDITOR", name: "Movie Clip Editor", register_fn: "ED_spacetype_clip" },
    SpaceTypeDef { idname: "PROJECT", name: "Project", register_fn: "ED_spacetype_project" },
    SpaceTypeDef { idname: "STATUSBAR", name: "Status Bar", register_fn: "ED_spacetype_statusbar" },
    SpaceTypeDef { idname: "TOPBAR", name: "Top Bar", register_fn: "ED_spacetype_topbar" },
    SpaceTypeDef { idname: "SEQUENCE_EDITOR", name: "Video Sequencer", register_fn: "ED_spacetype_sequencer" },
];

#[derive(Clone, Debug, PartialEq)]
pub enum SpaceApiAction {
    RegisterSpaceType(&'static str),
    RegisterMacros,
    FileInit,
    FileExit,
    DrawCallback { region_type: String, phase: DrawPhase, name: String },
    FreeCallbackData { name: String },
}

#[derive(Clone, Debug, Default)]
pub struct SpaceRegistry {
    pub registered: Vec<&'static str>,
    pub macros_registered: bool,
    pub file_initialized: bool,
}
impl SpaceRegistry {
    pub fn spacetypes_init(&mut self) -> Vec<SpaceApiAction> {
        let mut actions = Vec::new();
        for def in SPACE_TYPES {
            if !self.registered.contains(&def.idname) {
                self.registered.push(def.idname);
                actions.push(SpaceApiAction::RegisterSpaceType(def.idname));
            }
        }
        actions
    }
    pub fn spacemacros_init(&mut self) -> Vec<SpaceApiAction> {
        if self.macros_registered { return Vec::new(); }
        self.macros_registered = true;
        vec![SpaceApiAction::RegisterMacros]
    }
    pub fn file_init(&mut self) -> Vec<SpaceApiAction> {
        if self.file_initialized { return Vec::new(); }
        self.file_initialized = true;
        vec![SpaceApiAction::FileInit]
    }
    pub fn file_exit(&mut self) -> Vec<SpaceApiAction> {
        if !self.file_initialized { return Vec::new(); }
        self.file_initialized = false;
        vec![SpaceApiAction::FileExit]
    }
    pub fn find(&self, idname: &str) -> Option<&'static SpaceTypeDef> {
        SPACE_TYPES.iter().find(|d| d.idname == idname && self.registered.contains(&d.idname))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DrawPhase {
    PostView = 0,
    PostPixel = 1,
    PreView = 2,
    Backdrop = 3,
}
impl DrawPhase {
    pub fn from_raw(v: i32) -> Option<Self> {
        Some(match v { 0 => Self::PostView, 1 => Self::PostPixel,
            2 => Self::PreView, 3 => Self::Backdrop, _ => return None })
    }
    /// Draw order within a region redraw.
    pub fn order(self) -> i32 {
        match self { Self::Backdrop => 0, Self::PreView => 1,
            Self::PostView => 2, Self::PostPixel => 3 }
    }
}

#[derive(Clone, Debug)]
pub struct DrawCallback {
    pub handle: u64,
    pub name: String,
    pub phase: DrawPhase,
    pub has_free_fn: bool,
}

/// Draw callbacks attached to one region type.
#[derive(Clone, Debug, Default)]
pub struct RegionDrawCallbacks {
    pub region_type: String,
    callbacks: Vec<DrawCallback>,
    next_handle: u64,
}
impl RegionDrawCallbacks {
    pub fn new(region_type: &str) -> Self {
        Self { region_type: region_type.into(), callbacks: Vec::new(), next_handle: 1 }
    }
    pub fn activate(&mut self, name: &str, phase: DrawPhase, has_free_fn: bool) -> u64 {
        let handle = self.next_handle;
        self.next_handle += 1;
        self.callbacks.push(DrawCallback { handle, name: name.into(), phase, has_free_fn });
        handle
    }
    /// Actions for drawing one phase, in registration order.
    pub fn draw(&self, phase: DrawPhase) -> Vec<SpaceApiAction> {
        self.callbacks.iter().filter(|cb| cb.phase == phase)
            .map(|cb| SpaceApiAction::DrawCallback {
                region_type: self.region_type.clone(), phase, name: cb.name.clone() })
            .collect()
    }
    /// All phases in draw order (surface draw).
    pub fn surface_draw(&self) -> Vec<SpaceApiAction> {
        let mut phases = [DrawPhase::Backdrop, DrawPhase::PreView,
            DrawPhase::PostView, DrawPhase::PostPixel];
        phases.sort_by_key(|p| p.order());
        phases.iter().flat_map(|&p| self.draw(p)).collect()
    }
    /// Remove by handle; frees callback data when a free fn was given.
    pub fn exit(&mut self, handle: u64) -> (bool, Vec<SpaceApiAction>) {
        let Some(pos) = self.callbacks.iter().position(|cb| cb.handle == handle) else {
            return (false, Vec::new());
        };
        let cb = self.callbacks.remove(pos);
        let actions = if cb.has_free_fn {
            vec![SpaceApiAction::FreeCallbackData { name: cb.name }]
        } else { Vec::new() };
        (true, actions)
    }
    /// Remove every callback registered with the named function.
    pub fn remove_by_type(&mut self, name: &str) -> Vec<SpaceApiAction> {
        let mut actions = Vec::new();
        self.callbacks.retain(|cb| {
            if cb.name == name {
                if cb.has_free_fn {
                    actions.push(SpaceApiAction::FreeCallbackData { name: cb.name.clone() });
                }
                false
            } else { true }
        });
        actions
    }
    pub fn len(&self) -> usize { self.callbacks.len() }
    pub fn is_empty(&self) -> bool { self.callbacks.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_and_callbacks() {
        let mut reg = SpaceRegistry::default();
        assert_eq!(reg.spacetypes_init().len(), SPACE_TYPES.len());
        assert!(reg.spacetypes_init().is_empty());
        assert!(reg.find("VIEW_3D").is_some());
        let mut cbs = RegionDrawCallbacks::new("WINDOW");
        let h = cbs.activate("draw_a", DrawPhase::PostPixel, true);
        cbs.activate("draw_b", DrawPhase::PreView, false);
        assert_eq!(cbs.surface_draw().len(), 2);
        let (ok, actions) = cbs.exit(h);
        assert!(ok && actions.len() == 1);
        assert!(!cbs.exit(h).0);
        cbs.remove_by_type("draw_b");
        assert!(cbs.is_empty());
    }
}
