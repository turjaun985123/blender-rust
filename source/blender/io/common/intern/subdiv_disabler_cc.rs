//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/subdiv_disabler.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/subdiv_disabler.cc";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written-partial: depsgraph/scene/view-layer access behind SubdivSceneProvider trait; modifier flag logic preserved";

pub const MODIFIER_TYPE_SUBSURF: i32 = 1;
pub const MODIFIER_MODE_DISABLE_TEMPORARY: u32 = 1 << 31;
pub const SUBSURF_TYPE_CATMULL_CLARK: i32 = 0;
pub const SUBSURF_TYPE_SIMPLE: i32 = 1;
pub const OBJECT_TYPE_MESH: i32 = 1; // OB_MESH

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierMode { Realtime, Render }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvaluationMode { Viewport, Render }

#[derive(Clone, Debug, Default)]
pub struct ModifierData {
    pub id: u64,
    pub modifier_type: i32,
    pub mode: u32,
    /// Only meaningful for subdiv modifiers.
    pub subdiv_type: i32,
    pub enabled_realtime: bool,
    pub enabled_render: bool,
}
impl ModifierData {
    pub fn is_enabled(&self, mode: ModifierMode) -> bool {
        match mode {
            ModifierMode::Realtime => self.enabled_realtime,
            ModifierMode::Render => self.enabled_render,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub id: u64,
    pub object_type: i32,
    /// Modifier stack in stack order (first .. last).
    pub modifiers: Vec<ModifierData>,
    pub geometry_tagged: bool,
}

/// The subdiv modifier to disable: scanning from the end of the stack,
/// skipping disabled modifiers, a Catmull-Clark subdiv (or Simple when
/// `include_simple`) qualifies only if everything after it is a
/// particle-system modifier. Any other trailing modifier, or an
/// unsupported subdiv type, means none.
pub fn get_subdiv_modifier(
    object: &Object, mode: ModifierMode, include_simple: bool, particle_type: i32,
) -> Option<u64> {
    for md in object.modifiers.iter().rev() {
        if !md.is_enabled(mode) { continue; }
        if md.modifier_type == MODIFIER_TYPE_SUBSURF {
            if md.subdiv_type == SUBSURF_TYPE_CATMULL_CLARK { return Some(md.id); }
            if include_simple && md.subdiv_type == SUBSURF_TYPE_SIMPLE { return Some(md.id); }
            return None;
        }
        if md.modifier_type != particle_type { return None; }
    }
    None
}

/// Scene/depsgraph access upstream performs directly.
pub trait SubdivSceneProvider {
    fn evaluation_mode(&self) -> EvaluationMode;
    fn particle_modifier_type(&self) -> i32;
    /// Objects in the view layer, mutably (flags are toggled in place).
    fn view_layer_objects(&mut self) -> &mut Vec<Object>;
}

#[derive(Clone, Debug, Default)]
pub struct SubdivModifierDisabler {
    pub disabled_modifiers: Vec<u64>,
    pub modified_objects: Vec<u64>,
}
impl SubdivModifierDisabler {
    pub fn new() -> Self { Self::default() }

    /// Disable subdiv modifiers on all mesh objects in the view layer.
    /// This may disable more than strictly exported (selection is not
    /// considered), which also speeds up frame changes.
    pub fn disable_modifiers<P: SubdivSceneProvider>(&mut self, scene: &mut P, include_simple: bool) {
        let mode = match scene.evaluation_mode() {
            EvaluationMode::Viewport => ModifierMode::Realtime,
            EvaluationMode::Render => ModifierMode::Render,
        };
        let particle_type = scene.particle_modifier_type();
        for object in scene.view_layer_objects().iter_mut() {
            if object.object_type != OBJECT_TYPE_MESH { continue; }
            let Some(mod_id) = get_subdiv_modifier(object, mode, include_simple, particle_type)
            else { continue };
            Self::disable_modifier(object, mod_id);
            self.disabled_modifiers.push(mod_id);
            self.modified_objects.push(object.id);
            object.geometry_tagged = true; // ID_RECALC_GEOMETRY
        }
    }
    fn disable_modifier(object: &mut Object, mod_id: u64) {
        for md in &mut object.modifiers {
            if md.id == mod_id { md.mode |= MODIFIER_MODE_DISABLE_TEMPORARY; }
        }
    }
    /// Destructor equivalent: re-enable modifiers, retag objects.
    pub fn restore<P: SubdivSceneProvider>(&mut self, scene: &mut P) {
        for object in scene.view_layer_objects().iter_mut() {
            for md in &mut object.modifiers {
                if self.disabled_modifiers.contains(&md.id) {
                    md.mode &= !MODIFIER_MODE_DISABLE_TEMPORARY;
                }
            }
            if self.modified_objects.contains(&object.id) {
                object.geometry_tagged = true;
            }
        }
        self.disabled_modifiers.clear();
        self.modified_objects.clear();
    }
}
