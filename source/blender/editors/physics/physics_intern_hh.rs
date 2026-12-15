//! Rust port of `source/blender/editors/physics/physics_intern.hh` (editors; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/physics_intern.hh";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written";

//! Internal declarations: forward types + operator registration entry points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct DepsgraphId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct ObjectId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct SceneId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct PointCacheId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct ParticleSystemId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct PtCacheEditId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct OperatorDecl { pub register_fn: &'static str }
/// Every `*_OT_*` registration function declared in the header, in order.
pub const OPERATOR_DECLS: &[OperatorDecl] = &[
    OperatorDecl { register_fn: "PARTICLE_OT_select_all" },
    OperatorDecl { register_fn: "PARTICLE_OT_select_roots" },
    OperatorDecl { register_fn: "PARTICLE_OT_select_tips" },
    OperatorDecl { register_fn: "PARTICLE_OT_select_random" },
    OperatorDecl { register_fn: "PARTICLE_OT_select_linked" },
    OperatorDecl { register_fn: "PARTICLE_OT_select_linked_pick" },
    OperatorDecl { register_fn: "PARTICLE_OT_select_less" },
    OperatorDecl { register_fn: "PARTICLE_OT_select_more" },
    OperatorDecl { register_fn: "PARTICLE_OT_hide" },
    OperatorDecl { register_fn: "PARTICLE_OT_reveal" },
    OperatorDecl { register_fn: "PARTICLE_OT_rekey" },
    OperatorDecl { register_fn: "PARTICLE_OT_subdivide" },
    OperatorDecl { register_fn: "PARTICLE_OT_remove_doubles" },
    OperatorDecl { register_fn: "PARTICLE_OT_weight_set" },
    OperatorDecl { register_fn: "PARTICLE_OT_delete" },
    OperatorDecl { register_fn: "PARTICLE_OT_mirror" },
    OperatorDecl { register_fn: "PARTICLE_OT_brush_edit" },
    OperatorDecl { register_fn: "PARTICLE_OT_shape_cut" },
    OperatorDecl { register_fn: "PARTICLE_OT_particle_edit_toggle" },
    OperatorDecl { register_fn: "PARTICLE_OT_edited_clear" },
    OperatorDecl { register_fn: "PARTICLE_OT_unify_length" },
    OperatorDecl { register_fn: "OBJECT_OT_particle_system_add" },
    OperatorDecl { register_fn: "OBJECT_OT_particle_system_remove" },
    OperatorDecl { register_fn: "PARTICLE_OT_new" },
    OperatorDecl { register_fn: "PARTICLE_OT_new_target" },
    OperatorDecl { register_fn: "PARTICLE_OT_target_remove" },
    OperatorDecl { register_fn: "PARTICLE_OT_target_move_up" },
    OperatorDecl { register_fn: "PARTICLE_OT_target_move_down" },
    OperatorDecl { register_fn: "PARTICLE_OT_connect_hair" },
    OperatorDecl { register_fn: "PARTICLE_OT_disconnect_hair" },
    OperatorDecl { register_fn: "PARTICLE_OT_copy_particle_systems" },
    OperatorDecl { register_fn: "PARTICLE_OT_duplicate_particle_system" },
    OperatorDecl { register_fn: "PARTICLE_OT_particle_system_remove_all" },
    OperatorDecl { register_fn: "PARTICLE_OT_dupliob_copy" },
    OperatorDecl { register_fn: "PARTICLE_OT_dupliob_remove" },
    OperatorDecl { register_fn: "PARTICLE_OT_dupliob_move_up" },
    OperatorDecl { register_fn: "PARTICLE_OT_dupliob_move_down" },
    OperatorDecl { register_fn: "PARTICLE_OT_dupliob_refresh" },
    OperatorDecl { register_fn: "BOID_OT_rule_add" },
    OperatorDecl { register_fn: "BOID_OT_rule_del" },
    OperatorDecl { register_fn: "BOID_OT_rule_move_up" },
    OperatorDecl { register_fn: "BOID_OT_rule_move_down" },
    OperatorDecl { register_fn: "BOID_OT_state_add" },
    OperatorDecl { register_fn: "BOID_OT_state_del" },
    OperatorDecl { register_fn: "BOID_OT_state_move_up" },
    OperatorDecl { register_fn: "BOID_OT_state_move_down" },
    OperatorDecl { register_fn: "FLUID_OT_bake_all" },
    OperatorDecl { register_fn: "FLUID_OT_free_all" },
    OperatorDecl { register_fn: "FLUID_OT_bake_data" },
    OperatorDecl { register_fn: "FLUID_OT_free_data" },
    OperatorDecl { register_fn: "FLUID_OT_bake_noise" },
    OperatorDecl { register_fn: "FLUID_OT_free_noise" },
    OperatorDecl { register_fn: "FLUID_OT_bake_mesh" },
    OperatorDecl { register_fn: "FLUID_OT_free_mesh" },
    OperatorDecl { register_fn: "FLUID_OT_bake_particles" },
    OperatorDecl { register_fn: "FLUID_OT_free_particles" },
    OperatorDecl { register_fn: "FLUID_OT_bake_guides" },
    OperatorDecl { register_fn: "FLUID_OT_free_guides" },
    OperatorDecl { register_fn: "FLUID_OT_pause_bake" },
    OperatorDecl { register_fn: "DPAINT_OT_bake" },
    OperatorDecl { register_fn: "DPAINT_OT_surface_slot_add" },
    OperatorDecl { register_fn: "DPAINT_OT_surface_slot_remove" },
    OperatorDecl { register_fn: "DPAINT_OT_type_toggle" },
    OperatorDecl { register_fn: "DPAINT_OT_output_toggle" },
    OperatorDecl { register_fn: "PTCACHE_OT_bake_all" },
    OperatorDecl { register_fn: "PTCACHE_OT_free_bake_all" },
    OperatorDecl { register_fn: "PTCACHE_OT_bake" },
    OperatorDecl { register_fn: "PTCACHE_OT_free_bake" },
    OperatorDecl { register_fn: "PTCACHE_OT_bake_from_cache" },
    OperatorDecl { register_fn: "PTCACHE_OT_add" },
    OperatorDecl { register_fn: "PTCACHE_OT_remove" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_object_add" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_object_remove" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_objects_add" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_objects_remove" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_shape_change" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_mass_calculate" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_constraint_add" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_constraint_remove" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_world_add" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_world_remove" },
    OperatorDecl { register_fn: "RIGIDBODY_OT_world_export" },
];
/// Non-operator helpers declared for particle_edit.cc.
pub const PARTICLE_EDIT_HELPERS: &[&str] = &["PE_create_particle_edit", "recalc_lengths",
    "recalc_emitter_field", "update_world_cos"];
pub fn decl_count() -> usize { OPERATOR_DECLS.len() }
pub fn has_decl(name: &str) -> bool { OPERATOR_DECLS.iter().any(|d| d.register_fn == name) }
pub fn decls_with_prefix(prefix: &str) -> Vec<&'static str> {
    OPERATOR_DECLS.iter().map(|d| d.register_fn).filter(|n| n.starts_with(prefix)).collect() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn decls_unique() { let mut v: Vec<_> = OPERATOR_DECLS.iter().map(|d| d.register_fn).collect();
        v.sort(); v.dedup(); assert_eq!(v.len(), OPERATOR_DECLS.len()); assert!(has_decl("PARTICLE_OT_brush_edit")); } }
