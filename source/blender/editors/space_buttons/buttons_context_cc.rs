//! Properties editor context: path computation, context callback, pinning,
//! outliner sync and the context panel.
//! Original: `source/blender/editors/space_buttons/buttons_context.cc` (1449 lines).
//! STATUS: written-partial — context table/path logic + panel plan over
//! stand-ins; omitted: live RNA traversal, ID/object data access, uiLayout.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_buttons/buttons_context.cc";
pub const ORIGINAL_LINES: u32 = 1449;
pub const STATUS: &str = "written-partial";
// Verified DNA_space_enums.h eSpaceButtons_Context values.
pub const BCONTEXT_SEPARATOR: i32 = -1;
pub const BCONTEXT_RENDER: i32 = 0;
pub const BCONTEXT_SCENE: i32 = 1;
pub const BCONTEXT_WORLD: i32 = 2;
pub const BCONTEXT_OBJECT: i32 = 3;
pub const BCONTEXT_DATA: i32 = 4;
pub const BCONTEXT_MATERIAL: i32 = 5;
pub const BCONTEXT_TEXTURE: i32 = 6;
pub const BCONTEXT_PARTICLE: i32 = 7;
pub const BCONTEXT_PHYSICS: i32 = 8;
pub const BCONTEXT_BONE: i32 = 9;
pub const BCONTEXT_MODIFIER: i32 = 10;
pub const BCONTEXT_CONSTRAINT: i32 = 11;
pub const BCONTEXT_BONE_CONSTRAINT: i32 = 12;
pub const BCONTEXT_VIEW_LAYER: i32 = 13;
pub const BCONTEXT_TOOL: i32 = 14;
pub const BCONTEXT_SHADERFX: i32 = 15;
pub const BCONTEXT_OUTPUT: i32 = 16;
pub const BCONTEXT_COLLECTION: i32 = 17;
pub const BCONTEXT_STRIP: i32 = 18;
pub const BCONTEXT_STRIP_MODIFIER: i32 = 19;
pub const BCONTEXT_COMPOSITOR: i32 = 20;
pub const BCONTEXT_TOT: i32 = 21;
pub const SB_PIN_CONTEXT: u32 = 1 << 1;
pub const SB_SHADING_CONTEXT: u32 = 1 << 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ButtonsContext {
    Render=0, Scene=1, World=2, Object=3, Data=4, Material=5, Texture=6,
    Particle=7, Physics=8, Bone=9, Modifier=10, Constraint=11,
    BoneConstraint=12, ViewLayer=13, Tool=14, ShaderFx=15, Output=16,
    Collection=17, Strip=18, StripModifier=19, Compositor=20,
}
impl ButtonsContext {
    pub fn from_i32(v: i32) -> Option<Self> {
        use ButtonsContext::*;
        Some(match v { 0=>Render,1=>Scene,2=>World,3=>Object,4=>Data,5=>Material,
            6=>Texture,7=>Particle,8=>Physics,9=>Bone,10=>Modifier,11=>Constraint,
            12=>BoneConstraint,13=>ViewLayer,14=>Tool,15=>ShaderFx,16=>Output,
            17=>Collection,18=>Strip,19=>StripModifier,20=>Compositor,_=>return None })
    }
    pub fn bit(self) -> u32 { 1u32 << (self as u32) }
    /// Scene-level contexts that do not need an active object.
    pub fn is_scene_level(self) -> bool {
        matches!(self, Self::Scene | Self::Render | Self::Output | Self::ViewLayer
                 | Self::World | Self::Strip | Self::StripModifier | Self::Compositor)
    }
    pub fn path_builder(self) -> &'static str {
        match self {
            Self::Scene | Self::Render | Self::Output => "buttons_context_path_scene",
            Self::ViewLayer => "buttons_context_path_view_layer",
            Self::World => "buttons_context_path_world",
            Self::Collection => "buttons_context_path_collection",
            Self::Tool => "buttons_context_path_tool",
            Self::Object | Self::Physics | Self::Constraint => "buttons_context_path_object",
            Self::Modifier => "buttons_context_path_modifier",
            Self::ShaderFx => "buttons_context_path_shaderfx",
            Self::Data => "buttons_context_path_data",
            Self::Particle => "buttons_context_path_particle",
            Self::Material => "buttons_context_path_material",
            Self::Texture => "buttons_context_path_texture",
            Self::Bone => "buttons_context_path_bone",
            Self::BoneConstraint => "buttons_context_path_pose_bone",
            Self::Strip => "buttons_context_path_strip",
            Self::StripModifier => "buttons_context_path_strip_modifier",
            Self::Compositor => "buttons_context_path_compositor",
        }
    }
}

/// buttons_context_dir: members exposed to Python context (nullptr-terminated
/// upstream). With a texture user, "texture_slot" is skipped.
pub const BUTTONS_CONTEXT_DIR: &[&str] = &[
    "texture_slot","scene","dynamic_override","world","object","mesh","armature",
    "lattice","curve","meta_ball","light","speaker","lightprobe","camera",
    "material","material_slot","texture","texture_user","texture_user_property",
    "texture_node","bone","edit_bone","pose_bone","particle_system",
    "particle_system_editable","particle_settings","cloth","soft_body","fluid",
    "collision","brush","dynamic_paint","line_style","collection","gpencil",
    "grease_pencil","curves","pointcloud","volume","strip","strip_modifier",
];
pub fn context_dir(has_texture_user: bool) -> &'static [&'static str] {
    if has_texture_user { &BUTTONS_CONTEXT_DIR[1..] } else { BUTTONS_CONTEXT_DIR }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathEntry { pub type_name: String, pub owner_id: Option<String> }
impl PathEntry {
    pub fn new(type_name: &str, owner_id: Option<&str>) -> Self {
        Self { type_name: type_name.into(), owner_id: owner_id.map(str::to_string) }
    }
}
#[derive(Clone, Debug, Default)]
pub struct ContextPath { pub entries: Vec<PathEntry>, pub flag: u32 }
impl ContextPath {
    pub fn contains_type(&self, t: &str) -> bool {
        self.entries.iter().any(|e| e.type_name == t)
    }
    pub fn get(&self, t: &str) -> Option<&PathEntry> {
        self.entries.iter().find(|e| e.type_name == t)
    }
}

/// Inputs to buttons_context_compute (stand-in for scene/object state).
#[derive(Clone, Debug, Default)]
pub struct ComputeInput {
    pub scene: Option<String>, pub world: Option<String>,
    pub object: Option<String>, pub object_type: Option<&'static str>,
    pub material: Option<String>, pub pinned: bool,
    pub available_contexts: u32, // bitmask of ButtonsContext
}
#[derive(Clone, Debug)]
pub struct ButtonsSpace {
    pub mainb: ButtonsContext, pub flag: u32,
    pub path: Option<ContextPath>, pub has_texture_user: bool,
    pub sync_mode: SyncMode,
}
impl Default for ButtonsSpace {
    fn default() -> Self { Self { mainb: ButtonsContext::Render, flag: 0,
        path: None, has_texture_user: false, sync_mode: SyncMode::Auto } }
}
impl ButtonsSpace {
    pub fn pinned(&self) -> bool { self.flag & SB_PIN_CONTEXT != 0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SyncMode { #[default] Auto, Always, Never }

/// Shading-context fallback (buttons_shading_context): material, then
/// light/camera data, then world, else render.
pub fn shading_context(available: u32, object_type: Option<&str>) -> ButtonsContext {
    if available & ButtonsContext::Material.bit() != 0 { return ButtonsContext::Material; }
    if matches!(object_type, Some("LAMP") | Some("CAMERA"))
        && available & ButtonsContext::Data.bit() != 0 {
        return ButtonsContext::Data;
    }
    if available & ButtonsContext::World.bit() != 0 { return ButtonsContext::World; }
    ButtonsContext::Render
}

/// Choose mainb when current context is unavailable.
pub fn resolve_mainb(current: ButtonsContext, input: &ComputeInput) -> ButtonsContext {
    if current == ButtonsContext::Tool { return current; }
    if input.available_contexts & current.bit() != 0 { return current; }
    if input.available_contexts & ButtonsContext::Object.bit() != 0
        && input.object.is_some() {
        return ButtonsContext::Object;
    }
    ButtonsContext::Scene
}

/// buttons_context_compute: build the pointer path for mainb.
pub fn context_compute(space: &mut ButtonsSpace, input: &ComputeInput) {
    if !space.pinned() {
        space.mainb = resolve_mainb(space.mainb, input);
    }
    let mut path = ContextPath::default();
    if let Some(scene) = &input.scene {
        path.entries.push(PathEntry::new("Scene", Some(scene)));
    }
    match space.mainb {
        ButtonsContext::World => {
            if let Some(w) = &input.world {
                path.entries.push(PathEntry::new("World", Some(w)));
            }
        }
        ButtonsContext::Object | ButtonsContext::Data | ButtonsContext::Material
        | ButtonsContext::Modifier | ButtonsContext::Physics
        | ButtonsContext::Constraint | ButtonsContext::Particle
        | ButtonsContext::Bone | ButtonsContext::BoneConstraint
        | ButtonsContext::ShaderFx | ButtonsContext::Texture => {
            if let Some(ob) = &input.object {
                path.entries.push(PathEntry::new("Object", Some(ob)));
            }
            if space.mainb == ButtonsContext::Material {
                if let Some(m) = &input.material {
                    path.entries.push(PathEntry::new("Material", Some(m)));
                }
            }
            if space.mainb == ButtonsContext::Data {
                if let Some(t) = input.object_type {
                    path.entries.push(PathEntry::new(t, input.object.as_deref()));
                }
            }
        }
        _ => {}
    }
    path.flag = input.available_contexts;
    space.path = Some(path);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextResult { Ok, NoData, MemberNotFound }
/// buttons_context callback: member lookup in the precomputed path.
pub fn context_member(space: &ButtonsSpace, member: &str)
    -> (ContextResult, Option<PathEntry>)
{
    let Some(path) = &space.path else { return (ContextResult::MemberNotFound, None) };
    if space.mainb == ButtonsContext::Tool {
        return (ContextResult::MemberNotFound, None);
    }
    if !BUTTONS_CONTEXT_DIR.contains(&member) {
        return (ContextResult::MemberNotFound, None);
    }
    // Map member name to the RNA type stored in the path.
    let type_name = match member {
        "scene" => "Scene", "world" => "World", "object" => "Object",
        "material" => "Material", "mesh" => "Mesh", "camera" => "Camera",
        "light" => "Light", "armature" => "Armature", "curve" => "Curve",
        "collection" => "Collection", "brush" => "Brush",
        "strip" => "Strip", "strip_modifier" => "StripModifier",
        "grease_pencil" | "gpencil" => "GreasePencil",
        _ => return (ContextResult::NoData, None),
    };
    match path.get(type_name) {
        Some(e) => (ContextResult::Ok, Some(e.clone())),
        None => (ContextResult::NoData, None),
    }
}

/// ED_buttons_should_sync_with_outliner.
pub fn should_sync_with_outliner(space: &ButtonsSpace) -> bool {
    match space.sync_mode {
        SyncMode::Always => true,
        SyncMode::Never => false,
        SyncMode::Auto => !space.pinned() && space.mainb != ButtonsContext::Tool,
    }
}
/// ED_buttons_set_context: switch tab (ignored while pinned, except Tool).
pub fn set_context(space: &mut ButtonsSpace, ctx: ButtonsContext) -> bool {
    if space.pinned() && ctx != ButtonsContext::Tool { return false; }
    space.mainb = ctx;
    space.path = None; // recomputed on next draw
    true
}

/// buttons_context_id_path: ID at the end of the path (pin-aware upstream).
pub fn context_id_path(space: &ButtonsSpace) -> Option<String> {
    let path = space.path.as_ref()?;
    if path.entries.is_empty() { return None; }
    path.entries.iter().rev().find_map(|e| e.owner_id.clone())
}

/// Context panel plan (buttons_panel_context_draw / register).
#[derive(Clone, Debug, PartialEq)]
pub struct ContextPanelPlan {
    pub idname: &'static str, pub label: &'static str,
    pub breadcrumbs: Vec<String>, pub pin_icon: &'static str,
    pub show_pin: bool,
}
pub fn context_panel_plan(space: &ButtonsSpace) -> ContextPanelPlan {
    let breadcrumbs = space.path.as_ref()
        .map(|p| p.entries.iter()
            .map(|e| e.owner_id.clone().unwrap_or_else(|| e.type_name.clone()))
            .collect())
        .unwrap_or_default();
    ContextPanelPlan {
        idname: "PROPERTIES_PT_context", label: "Context",
        breadcrumbs,
        pin_icon: if space.pinned() { "PINNED" } else { "UNPINNED" },
        show_pin: space.mainb != ButtonsContext::Tool,
    }
}
/// buttons_panel_context_poll.
pub fn context_panel_poll(space: Option<&ButtonsSpace>) -> bool {
    space.map(|s| s.mainb != ButtonsContext::Tool).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> ComputeInput {
        ComputeInput { scene: Some("Scene".into()), world: Some("World".into()),
            object: Some("Cube".into()), object_type: Some("Mesh"),
            material: Some("Mat".into()), pinned: false,
            available_contexts: ButtonsContext::Scene.bit()
                | ButtonsContext::Object.bit() | ButtonsContext::Material.bit()
                | ButtonsContext::World.bit() | ButtonsContext::Render.bit() }
    }
    #[test] fn constants_and_dir() {
        assert_eq!(BCONTEXT_TOT, 21);
        assert_eq!(ButtonsContext::from_i32(14), Some(ButtonsContext::Tool));
        assert_eq!(context_dir(false)[0], "texture_slot");
        assert_eq!(context_dir(true)[0], "scene");
        assert_eq!(BUTTONS_CONTEXT_DIR.len(), 41);
    }
    #[test] fn compute_and_member() {
        let mut s = ButtonsSpace { mainb: ButtonsContext::Material, ..Default::default() };
        context_compute(&mut s, &input());
        let (r, e) = context_member(&s, "material");
        assert_eq!(r, ContextResult::Ok);
        assert_eq!(e.unwrap().owner_id.as_deref(), Some("Mat"));
        assert_eq!(context_member(&s, "bogus").0, ContextResult::MemberNotFound);
        assert_eq!(context_id_path(&s).as_deref(), Some("Mat"));
        let plan = context_panel_plan(&s);
        assert_eq!(plan.idname, "PROPERTIES_PT_context");
        assert_eq!(plan.pin_icon, "UNPINNED");
    }
    #[test] fn resolve_shading_pin_sync() {
        let mut inp = input();
        inp.available_contexts = ButtonsContext::Scene.bit();
        assert_eq!(resolve_mainb(ButtonsContext::Material, &inp), ButtonsContext::Scene);
        assert_eq!(shading_context(ButtonsContext::World.bit(), Some("MESH")),
                   ButtonsContext::World);
        assert_eq!(shading_context(ButtonsContext::Data.bit(), Some("CAMERA")),
                   ButtonsContext::Data);
        let mut s = ButtonsSpace { flag: SB_PIN_CONTEXT, ..Default::default() };
        assert!(!set_context(&mut s, ButtonsContext::Object));
        assert!(set_context(&mut s, ButtonsContext::Tool));
        assert!(!should_sync_with_outliner(&s));
        assert!(!context_panel_poll(Some(&s)));
    }
}
