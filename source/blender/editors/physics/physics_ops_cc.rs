//! Rust port of `source/blender/editors/physics/physics_ops.cc` (editors; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/physics_ops.cc";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written";

//! Registration of physics operator types and the Particle keymap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeymapDef { pub name: &'static str, pub space: &'static str, pub region: &'static str, pub poll: &'static str }
pub const PARTICLE_KEYMAP: KeymapDef = KeymapDef { name: "Particle", space: "SPACE_EMPTY",
    region: "RGN_TYPE_WINDOW", poll: "PE_poll" };
/// Registration order: particle/object/rigidbody, boids, fluid, point-cache, dynamic paint.
/// `RIGIDBODY_OT_world_export` is declared but deliberately not registered upstream.
pub const REGISTERED_OPERATORS: &[&str] = &[
    "PARTICLE_OT_select_all",
    "PARTICLE_OT_select_roots",
    "PARTICLE_OT_select_tips",
    "PARTICLE_OT_select_random",
    "PARTICLE_OT_select_linked",
    "PARTICLE_OT_select_linked_pick",
    "PARTICLE_OT_select_less",
    "PARTICLE_OT_select_more",
    "PARTICLE_OT_hide",
    "PARTICLE_OT_reveal",
    "PARTICLE_OT_rekey",
    "PARTICLE_OT_subdivide",
    "PARTICLE_OT_remove_doubles",
    "PARTICLE_OT_weight_set",
    "PARTICLE_OT_delete",
    "PARTICLE_OT_mirror",
    "PARTICLE_OT_brush_edit",
    "PARTICLE_OT_shape_cut",
    "PARTICLE_OT_particle_edit_toggle",
    "PARTICLE_OT_edited_clear",
    "PARTICLE_OT_unify_length",
    "OBJECT_OT_particle_system_add",
    "OBJECT_OT_particle_system_remove",
    "PARTICLE_OT_new",
    "PARTICLE_OT_new_target",
    "PARTICLE_OT_target_remove",
    "PARTICLE_OT_target_move_up",
    "PARTICLE_OT_target_move_down",
    "PARTICLE_OT_connect_hair",
    "PARTICLE_OT_disconnect_hair",
    "PARTICLE_OT_copy_particle_systems",
    "PARTICLE_OT_duplicate_particle_system",
    "PARTICLE_OT_particle_system_remove_all",
    "PARTICLE_OT_dupliob_copy",
    "PARTICLE_OT_dupliob_remove",
    "PARTICLE_OT_dupliob_move_up",
    "PARTICLE_OT_dupliob_move_down",
    "PARTICLE_OT_dupliob_refresh",
    "RIGIDBODY_OT_object_add",
    "RIGIDBODY_OT_object_remove",
    "RIGIDBODY_OT_objects_add",
    "RIGIDBODY_OT_objects_remove",
    "RIGIDBODY_OT_shape_change",
    "RIGIDBODY_OT_mass_calculate",
    "RIGIDBODY_OT_constraint_add",
    "RIGIDBODY_OT_constraint_remove",
    "RIGIDBODY_OT_world_add",
    "RIGIDBODY_OT_world_remove",
    "BOID_OT_rule_add",
    "BOID_OT_rule_del",
    "BOID_OT_rule_move_up",
    "BOID_OT_rule_move_down",
    "BOID_OT_state_add",
    "BOID_OT_state_del",
    "BOID_OT_state_move_up",
    "BOID_OT_state_move_down",
    "FLUID_OT_bake_all",
    "FLUID_OT_free_all",
    "FLUID_OT_bake_data",
    "FLUID_OT_free_data",
    "FLUID_OT_bake_noise",
    "FLUID_OT_free_noise",
    "FLUID_OT_bake_mesh",
    "FLUID_OT_free_mesh",
    "FLUID_OT_bake_particles",
    "FLUID_OT_free_particles",
    "FLUID_OT_bake_guides",
    "FLUID_OT_free_guides",
    "FLUID_OT_pause_bake",
    "PTCACHE_OT_bake_all",
    "PTCACHE_OT_free_bake_all",
    "PTCACHE_OT_bake",
    "PTCACHE_OT_free_bake",
    "PTCACHE_OT_bake_from_cache",
    "PTCACHE_OT_add",
    "PTCACHE_OT_remove",
    "DPAINT_OT_bake",
    "DPAINT_OT_surface_slot_add",
    "DPAINT_OT_surface_slot_remove",
    "DPAINT_OT_type_toggle",
    "DPAINT_OT_output_toggle",
];
pub const UNREGISTERED: &[&str] = &["RIGIDBODY_OT_world_export"];
#[derive(Default, Debug)] pub struct OperatorRegistry { pub names: Vec<&'static str> }
impl OperatorRegistry {
    pub fn ed_operatortypes_physics(&mut self) { self.names.extend_from_slice(REGISTERED_OPERATORS); }
    pub fn ed_keymap_physics(&self) -> KeymapDef { PARTICLE_KEYMAP }
    pub fn contains(&self, n: &str) -> bool { self.names.contains(&n) }
}
pub fn group_of(name: &str) -> Option<&'static str> {
    if name.starts_with("BOID_") { Some("boids") } else if name.starts_with("FLUID_") { Some("fluid") }
    else if name.starts_with("PTCACHE_") { Some("pointcache") } else if name.starts_with("DPAINT_") { Some("dynamicpaint") }
    else if REGISTERED_OPERATORS.contains(&name) { Some("particle") } else { None } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn export_unregistered() { let mut r = OperatorRegistry::default(); r.ed_operatortypes_physics();
        assert!(!r.contains("RIGIDBODY_OT_world_export")); assert!(r.contains("FLUID_OT_pause_bake")); } }
