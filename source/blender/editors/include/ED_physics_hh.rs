//! Physics editor API: particle edit mode and rigid-body add/remove.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_physics.hh";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written-partial: rigid-body/particle-mode planning over stand-ins; simulation datablock mutation recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "bContext"),
    ("struct", "Depsgraph"),
    ("struct", "Main"),
    ("struct", "Object"),
    ("struct", "ReportList"),
    ("struct", "Scene"),
    ("struct", "wmKeyConfig"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_object_particle_edit_mode_supported", signature: "bool ED_object_particle_edit_mode_supported(const Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_object_particle_edit_mode_enter_ex", signature: "void ED_object_particle_edit_mode_enter_ex(Depsgraph *depsgraph, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_object_particle_edit_mode_enter", signature: "void ED_object_particle_edit_mode_enter(bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_object_particle_edit_mode_exit_ex", signature: "void ED_object_particle_edit_mode_exit_ex(Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_object_particle_edit_mode_exit", signature: "void ED_object_particle_edit_mode_exit(bContext *C)", category: "editor" },
    FunctionSpec { name: "PE_poll", signature: "bool PE_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "PE_hair_poll", signature: "bool PE_hair_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "PE_poll_view3d", signature: "bool PE_poll_view3d(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_rigidbody_object_add", signature: "bool ED_rigidbody_object_add(Main *bmain, Scene *scene, Object *ob, eRigidBodyOb_Type type, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "ED_rigidbody_object_remove", signature: "void ED_rigidbody_object_remove(Main *bmain, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_rigidbody_constraint_add", signature: "bool ED_rigidbody_constraint_add(Main *bmain, Scene *scene, Object *ob, eRigidBodyCon_Type type, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "ED_rigidbody_constraint_remove", signature: "void ED_rigidbody_constraint_remove(Main *bmain, Scene *scene, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_operatortypes_physics", signature: "void ED_operatortypes_physics()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_physics", signature: "void ED_keymap_physics(wmKeyConfig *keyconf)", category: "keymap-registration" },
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigidBodyObjectType { Active, Passive }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RigidBodyConstraintType { Fixed, Point, Hinge, Slider, Piston, Generic,
    GenericSpring, Motor }
#[derive(Clone, Debug)]
pub struct PhysicsObject { pub name: String, pub object_type: String,
    pub has_particles: bool, pub rigid_body: Option<RigidBodyObjectType>,
    pub constraints: Vec<RigidBodyConstraintType>, pub particle_edit: bool }
impl PhysicsObject {
    pub fn particle_edit_supported(&self) -> bool {
        self.has_particles && matches!(self.object_type.as_str(), "MESH" | "CURVES")
    }
    pub fn particle_edit_enter(&mut self) -> bool {
        if !self.particle_edit_supported() { return false; }
        self.particle_edit = true; true
    }
    pub fn particle_edit_exit(&mut self) { self.particle_edit = false; }
    pub fn rigidbody_add(&mut self, kind: RigidBodyObjectType) -> bool {
        if self.rigid_body.is_some() { return false; }
        self.rigid_body = Some(kind); true
    }
    pub fn rigidbody_remove(&mut self) -> bool {
        let had = self.rigid_body.take().is_some();
        if had { self.constraints.clear(); }
        had
    }
    pub fn constraint_add(&mut self, kind: RigidBodyConstraintType) -> bool {
        if self.rigid_body.is_none() { return false; }
        self.constraints.push(kind); true
    }
    pub fn constraint_remove(&mut self, kind: RigidBodyConstraintType) -> bool {
        if let Some(pos) = self.constraints.iter().position(|c| *c == kind) {
            self.constraints.remove(pos); true
        } else { false }
    }
}
pub fn pe_poll(object: Option<&PhysicsObject>, mode: &str) -> bool {
    object.map(|o| o.particle_edit_supported() && mode == "PARTICLE_EDIT").unwrap_or(false)
}
pub fn pe_hair_poll(object: Option<&PhysicsObject>) -> bool {
    object.map(|o| o.particle_edit_supported()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_object_particle_edit_mode_supported").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
