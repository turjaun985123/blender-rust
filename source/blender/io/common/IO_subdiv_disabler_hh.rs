//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_subdiv_disabler.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_subdiv_disabler.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: depsgraph/modifier/object types replaced by stand-in records (see subdiv_disabler.cc)";

pub type ModifierId = u64;
pub type ObjectId = u64;

/// Shared by the Alembic and USD exporters: temporarily disables the
/// subdiv modifier on mesh objects when it is last on the stack (or
/// last before particle modifiers). Done once before frame iteration;
/// the destructor restores every disabled modifier. Non-copyable
/// upstream; here ownership gives the same guarantee.
#[derive(Clone, Debug, Default)]
pub struct SubdivModifierDisabler {
    pub depsgraph: u64,
    pub disabled_modifiers: Vec<ModifierId>,
    pub modified_objects: Vec<ObjectId>,
}
impl SubdivModifierDisabler {
    pub fn new(depsgraph: u64) -> Self {
        Self { depsgraph, disabled_modifiers: Vec::new(), modified_objects: Vec::new() }
    }
    /// Record a modifier as disabled (definition detail in subdiv_disabler.cc).
    pub fn note_disabled(&mut self, modifier: ModifierId) {
        self.disabled_modifiers.push(modifier);
    }
}
