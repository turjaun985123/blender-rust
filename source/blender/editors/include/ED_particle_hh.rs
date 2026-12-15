//! Particle/hair editing: particle edit mode, selection and operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_particle.hh";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written-partial: particle selection logic over stand-ins; particle system storage recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "Depsgraph"),
    ("struct", "Object"),
    ("struct", "PTCacheEdit"),
    ("struct", "ParticleEditSettings"),
    ("struct", "ParticleSystem"),
    ("struct", "Scene"),
    ("struct", "SelectPick_Params"),
    ("struct", "UndoType"),
    ("struct", "ViewLayer"),
    ("struct", "bContext"),
    ("struct", "rcti"),
    ("struct", "wmGenericUserData"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "PE_free_ptcache_edit", signature: "void PE_free_ptcache_edit(PTCacheEdit *edit)", category: "editor" },
    FunctionSpec { name: "PE_start_edit", signature: "int PE_start_edit(PTCacheEdit *edit)", category: "editor" },
    FunctionSpec { name: "PE_get_current_from_psys", signature: "PTCacheEdit * PE_get_current_from_psys(ParticleSystem *psys)", category: "editor" },
    FunctionSpec { name: "PE_get_current", signature: "PTCacheEdit * PE_get_current(Depsgraph *depsgraph, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "PE_create_current", signature: "PTCacheEdit * PE_create_current(Depsgraph *depsgraph, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "PE_current_changed", signature: "void PE_current_changed(Depsgraph *depsgraph, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "PE_minmax", signature: "int PE_minmax(Depsgraph *depsgraph, Scene *scene, ViewLayer *view_layer, float3 &min, float3 &max)", category: "editor" },
    FunctionSpec { name: "PE_settings", signature: "ParticleEditSettings * PE_settings(Scene *scene)", category: "editor" },
    FunctionSpec { name: "PE_hide_keys_time", signature: "void PE_hide_keys_time(Scene *scene, PTCacheEdit *edit, float cfra)", category: "editor" },
    FunctionSpec { name: "PE_update_object", signature: "void PE_update_object(Depsgraph *depsgraph, Scene *scene, Object *ob, int useflag)", category: "editor" },
    FunctionSpec { name: "PE_mouse_particles", signature: "bool PE_mouse_particles(bContext *C, const int mval[2], const SelectPick_Params &params)", category: "editor" },
    FunctionSpec { name: "PE_box_select", signature: "bool PE_box_select(bContext *C, const rcti *rect, int sel_op)", category: "selection" },
    FunctionSpec { name: "PE_circle_select", signature: "bool PE_circle_select(bContext *C, wmGenericUserData *wm_userdata, int sel_op, const int mval[2], float rad)", category: "selection" },
    FunctionSpec { name: "PE_lasso_select", signature: "int PE_lasso_select(bContext *C, const int mcoords[][2], int mcoords_len, int sel_op)", category: "selection" },
    FunctionSpec { name: "PE_deselect_all_visible_ex", signature: "bool PE_deselect_all_visible_ex(PTCacheEdit *edit)", category: "selection" },
    FunctionSpec { name: "PE_deselect_all_visible", signature: "bool PE_deselect_all_visible(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_particle_undosys_type", signature: "void ED_particle_undosys_type(UndoType *ut)", category: "undo" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug)]
pub struct ParticleKey { pub co: [f32; 3], pub time: f32, pub selected: bool }
#[derive(Clone, Debug)]
pub struct ParticleStrand { pub keys: Vec<ParticleKey>, pub selected: bool }
impl ParticleStrand {
    pub fn minmax(&self) -> Option<([f32; 3], [f32; 3])> {
        let first = self.keys.first()?;
        let (mut min, mut max) = (first.co, first.co);
        for k in &self.keys { for i in 0..3 {
            min[i] = min[i].min(k.co[i]); max[i] = max[i].max(k.co[i]); } }
        Some((min, max))
    }
}
#[derive(Clone, Debug, Default)]
pub struct ParticleEdit { pub strands: Vec<ParticleStrand>, pub select_mode: i32 }
impl ParticleEdit {
    pub fn deselect_all_visible(&mut self) {
        for s in &mut self.strands {
            s.selected = false;
            for k in &mut s.keys { k.selected = false; }
        }
    }
    pub fn box_select(&mut self, min: [f32; 2], max: [f32; 2],
                      projected: &dyn Fn([f32; 3]) -> [f32; 2], action: i32) -> usize {
        let mut hit = 0;
        for s in &mut self.strands {
            for k in &mut s.keys {
                let p = projected(k.co);
                if p[0] >= min[0] && p[0] <= max[0] && p[1] >= min[1] && p[1] <= max[1] {
                    k.selected = match action { 0 => false, 1 => true, _ => !k.selected };
                    hit += 1;
                }
            }
        }
        hit
    }
    pub fn circle_select(&mut self, center: [f32; 2], radius: f32,
                         projected: &dyn Fn([f32; 3]) -> [f32; 2], action: i32) -> usize {
        let mut hit = 0;
        for s in &mut self.strands {
            for k in &mut s.keys {
                let p = projected(k.co);
                let d2 = (p[0] - center[0]).powi(2) + (p[1] - center[1]).powi(2);
                if d2 <= radius * radius {
                    k.selected = match action { 0 => false, 1 => true, _ => !k.selected };
                    hit += 1;
                }
            }
        }
        hit
    }
    pub fn hide_keys_time(&self, time: f32) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for (si, s) in self.strands.iter().enumerate() {
            for (ki, k) in s.keys.iter().enumerate() {
                if k.time > time { out.push((si, ki)); }
            }
        }
        out
    }
    pub fn current_changed(&self, previous_count: usize) -> bool {
        self.strands.len() != previous_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("PE_free_ptcache_edit").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
