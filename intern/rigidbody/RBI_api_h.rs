//! Rust mirror of `intern/rigidbody/RBI_api.h` (Blender, GPL-2.0-or-later).
//!
//! The rigid-body API Blender uses to talk to an external physics engine.
//! As the original header notes, it is currently optimised for Bullet
//! rigid bodies and does not really abstract other engines away; the one
//! implementation is `rb_bullet_api.cpp` (mirrored in
//! `rb_bullet_api_cpp.rs`).
//!
//! Shape of the mirror:
//! - The five opaque C handle types (`rbDynamicsWorld`, `rbRigidBody`,
//!   `rbCollisionShape`, `rbMeshData`, `rbConstraint`) become associated
//!   types of [`RigidbodyApi`]; an engine supplies its own storage.
//! - Every `RB_*` free function becomes an associated function with the
//!   same parameters, translated mechanically: `float v[3]` is `[f32; 3]`
//!   (quaternions are `[w, x, y, z]`, Blender order), out-parameters are
//!   return values, `int` flags stay `i32`, and the `*_delete` functions
//!   consume the handle (plain `drop` for most implementations).
//! - Two declarations have no definition in the Bullet bridge and are
//!   flagged as such below: `RB_body_set_type` and
//!   `RB_body_get_activation_state`. They are part of the header surface,
//!   so the trait keeps them; an implementation may leave them inert.

pub const ORIGINAL_PATH: &str = "intern/rigidbody/RBI_api.h";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written";

/// Include guard of the original header.
pub const INCLUDE_GUARD: &str = "__RB_API_H__";
/// The declarations sit inside `extern "C"` when compiled as C++.
pub const EXTERN_C: bool = true;

/// Constraint limit axes (`RB_LIMIT_*`). Bullet's convention for a limit
/// pair: lower == upper locks the axis, lower > upper leaves it free,
/// lower < upper limits it to that range.
pub const RB_LIMIT_LIN_X: i32 = 0;
pub const RB_LIMIT_LIN_Y: i32 = 1;
pub const RB_LIMIT_LIN_Z: i32 = 2;
pub const RB_LIMIT_ANG_X: i32 = 3;
pub const RB_LIMIT_ANG_Y: i32 = 4;
pub const RB_LIMIT_ANG_Z: i32 = 5;

/// Result bundle of `RB_world_convex_sweep_test`: the three out-vectors
/// plus the hit flag (`1` hit, `0` no hit, `-2` shape is not convex).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SweepResult {
    /// Interpolated location of the swept body at the hit fraction.
    pub location: [f32; 3],
    pub hitpoint: [f32; 3],
    pub normal: [f32; 3],
    pub hit: i32,
}

/// The full `RB_*` surface of the header: 98 functions.
pub trait RigidbodyApi {
    type DynamicsWorld;
    type RigidBody;
    type CollisionShape;
    type MeshData;
    type Constraint;

    // ---- Dynamics world: setup and settings ----

    /// `RB_dworld_new` — new world with the given gravity.
    fn dworld_new(gravity: [f32; 3]) -> Self::DynamicsWorld;
    /// `RB_dworld_delete`
    fn dworld_delete(world: Self::DynamicsWorld);
    /// `RB_dworld_get_gravity`
    fn dworld_get_gravity(world: &Self::DynamicsWorld) -> [f32; 3];
    /// `RB_dworld_set_gravity`
    fn dworld_set_gravity(world: &mut Self::DynamicsWorld, gravity: [f32; 3]);
    /// `RB_dworld_set_solver_iterations`
    fn dworld_set_solver_iterations(world: &mut Self::DynamicsWorld, num_solver_iterations: i32);
    /// `RB_dworld_set_split_impulse`
    fn dworld_set_split_impulse(world: &mut Self::DynamicsWorld, split_impulse: i32);
    /// `RB_dworld_step_simulation` — step by `time_step` seconds, at most
    /// `max_sub_steps` substeps of `time_sub_step` seconds.
    fn dworld_step_simulation(
        world: &mut Self::DynamicsWorld,
        time_step: f32,
        max_sub_steps: i32,
        time_sub_step: f32,
    );
    /// `RB_dworld_export` — write the world in Bullet's `.bullet` binary
    /// format to `filename` (assumed to carry the `.bullet` extension).
    fn dworld_export(world: &Self::DynamicsWorld, filename: &str);

    // ---- Rigid bodies in a world ----

    /// `RB_dworld_add_body` — `col_groups` is the body's collision-group
    /// bitmask used by the broadphase filter callback.
    fn dworld_add_body(world: &mut Self::DynamicsWorld, object: &Self::RigidBody, col_groups: i32);
    /// `RB_dworld_remove_body`
    fn dworld_remove_body(world: &mut Self::DynamicsWorld, object: &Self::RigidBody);
    /// `RB_world_convex_sweep_test` — sweep `object` from `loc_start` to
    /// `loc_end` keeping its current rotation; convex shapes only.
    fn world_convex_sweep_test(
        world: &Self::DynamicsWorld,
        object: &Self::RigidBody,
        loc_start: [f32; 3],
        loc_end: [f32; 3],
    ) -> SweepResult;

    // ---- Rigid body: setup ----

    /// `RB_body_new` — body with `shape` at `loc`/`rot` (quaternion wxyz),
    /// initial mass 1.
    fn body_new(shape: &Self::CollisionShape, loc: [f32; 3], rot: [f32; 4]) -> Self::RigidBody;
    /// `RB_body_delete` — the collision shape is owned elsewhere and is
    /// not freed with the body.
    fn body_delete(object: Self::RigidBody);

    // ---- Rigid body: settings ----

    /// `RB_body_set_type` — declared in the header, **not defined** by the
    /// Bullet bridge.
    fn body_set_type(object: &mut Self::RigidBody, body_type: i32, mass: f32);
    /// `RB_body_set_collision_shape` — also recalculates inertia from the
    /// body's current mass.
    fn body_set_collision_shape(object: &mut Self::RigidBody, shape: &Self::CollisionShape);
    /// `RB_body_get_mass` — reciprocal of the stored inverse mass; 0 stays 0.
    fn body_get_mass(object: &Self::RigidBody) -> f32;
    /// `RB_body_set_mass` — zero mass means static (no inertia computed).
    fn body_set_mass(object: &mut Self::RigidBody, value: f32);
    /// `RB_body_get_friction`
    fn body_get_friction(object: &Self::RigidBody) -> f32;
    /// `RB_body_set_friction`
    fn body_set_friction(object: &mut Self::RigidBody, value: f32);
    /// `RB_body_get_restitution`
    fn body_get_restitution(object: &Self::RigidBody) -> f32;
    /// `RB_body_set_restitution`
    fn body_set_restitution(object: &mut Self::RigidBody, value: f32);
    /// `RB_body_get_linear_damping`
    fn body_get_linear_damping(object: &Self::RigidBody) -> f32;
    /// `RB_body_set_linear_damping`
    fn body_set_linear_damping(object: &mut Self::RigidBody, value: f32);
    /// `RB_body_get_angular_damping`
    fn body_get_angular_damping(object: &Self::RigidBody) -> f32;
    /// `RB_body_set_angular_damping`
    fn body_set_angular_damping(object: &mut Self::RigidBody, value: f32);
    /// `RB_body_set_damping`
    fn body_set_damping(object: &mut Self::RigidBody, linear: f32, angular: f32);
    /// `RB_body_get_linear_sleep_thresh`
    fn body_get_linear_sleep_thresh(object: &Self::RigidBody) -> f32;
    /// `RB_body_set_linear_sleep_thresh`
    fn body_set_linear_sleep_thresh(object: &mut Self::RigidBody, value: f32);
    /// `RB_body_get_angular_sleep_thresh`
    fn body_get_angular_sleep_thresh(object: &Self::RigidBody) -> f32;
    /// `RB_body_set_angular_sleep_thresh`
    fn body_set_angular_sleep_thresh(object: &mut Self::RigidBody, value: f32);
    /// `RB_body_set_sleep_thresh`
    fn body_set_sleep_thresh(object: &mut Self::RigidBody, linear: f32, angular: f32);
    /// `RB_body_get_linear_velocity`
    fn body_get_linear_velocity(object: &Self::RigidBody) -> [f32; 3];
    /// `RB_body_set_linear_velocity`
    fn body_set_linear_velocity(object: &mut Self::RigidBody, velocity: [f32; 3]);
    /// `RB_body_get_angular_velocity`
    fn body_get_angular_velocity(object: &Self::RigidBody) -> [f32; 3];
    /// `RB_body_set_angular_velocity`
    fn body_set_angular_velocity(object: &mut Self::RigidBody, velocity: [f32; 3]);
    /// `RB_body_set_linear_factor` — per-axis translation lock factors.
    fn body_set_linear_factor(object: &mut Self::RigidBody, x: f32, y: f32, z: f32);
    /// `RB_body_set_angular_factor` — per-axis rotation lock factors.
    fn body_set_angular_factor(object: &mut Self::RigidBody, x: f32, y: f32, z: f32);
    /// `RB_body_set_kinematic_state`
    fn body_set_kinematic_state(object: &mut Self::RigidBody, kinematic: i32);
    /// `RB_body_get_activation_state` — declared in the header, **not
    /// defined** by the Bullet bridge.
    fn body_get_activation_state(object: &Self::RigidBody) -> i32;
    /// `RB_body_set_activation_state` — nonzero allows deactivation
    /// (sleeping), zero disables it.
    fn body_set_activation_state(object: &mut Self::RigidBody, use_deactivation: i32);
    /// `RB_body_activate`
    fn body_activate(object: &mut Self::RigidBody);
    /// `RB_body_deactivate` — puts the body to sleep (island sleeping).
    fn body_deactivate(object: &mut Self::RigidBody);

    // ---- Rigid body: simulation state ----

    /// `RB_body_get_transform_matrix` — OpenGL-format 4x4 matrix from the
    /// body's motion state, column-major as Bullet writes it.
    fn body_get_transform_matrix(object: &Self::RigidBody) -> [[f32; 4]; 4];
    /// `RB_body_set_loc_rot` — sets the motion-state transform.
    fn body_set_loc_rot(object: &mut Self::RigidBody, loc: [f32; 3], rot: [f32; 4]);
    /// `RB_body_set_scale` — local scaling of the collision shape.
    fn body_set_scale(object: &mut Self::RigidBody, scale: [f32; 3]);
    /// `RB_body_get_position` — world-transform origin.
    fn body_get_position(object: &Self::RigidBody) -> [f32; 3];
    /// `RB_body_get_orientation` — world-transform rotation, wxyz.
    fn body_get_orientation(object: &Self::RigidBody) -> [f32; 4];
    /// `RB_body_get_scale` — collision shape's local scaling.
    fn body_get_scale(object: &Self::RigidBody) -> [f32; 3];
    /// `RB_body_apply_central_force`
    fn body_apply_central_force(object: &mut Self::RigidBody, force: [f32; 3]);

    // ---- Collision shapes: standard primitives ----

    /// `RB_shape_new_box` — half extents.
    fn shape_new_box(x: f32, y: f32, z: f32) -> Self::CollisionShape;
    /// `RB_shape_new_sphere`
    fn shape_new_sphere(radius: f32) -> Self::CollisionShape;
    /// `RB_shape_new_capsule` — Z-axis capsule; `height` is the cylinder
    /// section between the two hemispheres.
    fn shape_new_capsule(radius: f32, height: f32) -> Self::CollisionShape;
    /// `RB_shape_new_cone` — Z-axis cone.
    fn shape_new_cone(radius: f32, height: f32) -> Self::CollisionShape;
    /// `RB_shape_new_cylinder` — Z-axis cylinder; `height` is the full
    /// half-extent along Z as passed to Bullet (see bridge).
    fn shape_new_cylinder(radius: f32, height: f32) -> Self::CollisionShape;
    /// `RB_shape_new_convex_hull` — hull of `count` vertices read from
    /// `verts` with byte `stride`; tries to embed `margin` into the hull
    /// and sets `*can_embed = false` when that fails (it is left untouched
    /// on success, so the caller presets it).
    fn shape_new_convex_hull(
        verts: &[f32],
        stride: i32,
        count: i32,
        margin: f32,
        can_embed: &mut bool,
    ) -> Self::CollisionShape;

    // ---- Collision shapes: triangle meshes ----

    /// `RB_trimesh_data_new` — allocate mesh storage for the given counts;
    /// fill it, then call [`RigidbodyApi::trimesh_finish`].
    fn trimesh_data_new(num_tris: i32, num_verts: i32) -> Self::MeshData;
    /// `RB_trimesh_add_vertices` — copy `num_verts` vertices, each read
    /// with byte `vert_stride`.
    fn trimesh_add_vertices(
        mesh: &mut Self::MeshData,
        vertices: &[f32],
        num_verts: i32,
        vert_stride: i32,
    );
    /// `RB_trimesh_add_triangle_indices` — triangle number `num`.
    fn trimesh_add_triangle_indices(
        mesh: &mut Self::MeshData,
        num: i32,
        index0: i32,
        index1: i32,
        index2: i32,
    );
    /// `RB_trimesh_finish` — build the index/vertex array over the data.
    fn trimesh_finish(mesh: &mut Self::MeshData);
    /// `RB_shape_new_trimesh` — BVH triangle-mesh shape (scaled wrapper).
    fn shape_new_trimesh(mesh: Self::MeshData) -> Self::CollisionShape;
    /// `RB_shape_new_gimpact_mesh` — GImpact mesh shape.
    fn shape_new_gimpact_mesh(mesh: Self::MeshData) -> Self::CollisionShape;

    // ---- Collision shapes: compound, cleanup, settings ----

    /// `RB_shape_new_compound`
    fn shape_new_compound() -> Self::CollisionShape;
    /// `RB_compound_add_child_shape` — child at `loc`/`rot` (wxyz); the
    /// parent takes over deletion of the child.
    fn compound_add_child_shape(
        parent: &mut Self::CollisionShape,
        shape: Self::CollisionShape,
        loc: [f32; 3],
        rot: [f32; 4],
    );
    /// `RB_shape_delete` — also frees owned mesh data and compound children.
    fn shape_delete(shape: Self::CollisionShape);
    /// `RB_shape_get_margin`
    fn shape_get_margin(shape: &Self::CollisionShape) -> f32;
    /// `RB_shape_set_margin`
    fn shape_set_margin(shape: &mut Self::CollisionShape, value: f32);
    /// `RB_shape_trimesh_update` — rewrite mesh vertices in place (same
    /// vertex count) and refit the BVH between `min` and `max`.
    fn shape_trimesh_update(
        shape: &mut Self::CollisionShape,
        vertices: &[f32],
        num_verts: i32,
        vert_stride: i32,
        min: [f32; 3],
        max: [f32; 3],
    );

    // ---- Constraints: world membership ----

    /// `RB_dworld_add_constraint`
    fn dworld_add_constraint(
        world: &mut Self::DynamicsWorld,
        con: &Self::Constraint,
        disable_collisions: i32,
    );
    /// `RB_dworld_remove_constraint`
    fn dworld_remove_constraint(world: &mut Self::DynamicsWorld, con: &Self::Constraint);

    // ---- Constraints: constructors ----
    // All take a world-space pivot (and orientation, wxyz, except point)
    // plus the two bodies; each body stores the pivot in its local frame.

    /// `RB_constraint_new_point`
    fn constraint_new_point(
        pivot: [f32; 3],
        rb1: &Self::RigidBody,
        rb2: &Self::RigidBody,
    ) -> Self::Constraint;
    /// `RB_constraint_new_fixed`
    fn constraint_new_fixed(
        pivot: [f32; 3],
        orn: [f32; 4],
        rb1: &Self::RigidBody,
        rb2: &Self::RigidBody,
    ) -> Self::Constraint;
    /// `RB_constraint_new_hinge`
    fn constraint_new_hinge(
        pivot: [f32; 3],
        orn: [f32; 4],
        rb1: &Self::RigidBody,
        rb2: &Self::RigidBody,
    ) -> Self::Constraint;
    /// `RB_constraint_new_slider`
    fn constraint_new_slider(
        pivot: [f32; 3],
        orn: [f32; 4],
        rb1: &Self::RigidBody,
        rb2: &Self::RigidBody,
    ) -> Self::Constraint;
    /// `RB_constraint_new_piston` — slider with the angular axis unlocked.
    fn constraint_new_piston(
        pivot: [f32; 3],
        orn: [f32; 4],
        rb1: &Self::RigidBody,
        rb2: &Self::RigidBody,
    ) -> Self::Constraint;
    /// `RB_constraint_new_6dof`
    fn constraint_new_6dof(
        pivot: [f32; 3],
        orn: [f32; 4],
        rb1: &Self::RigidBody,
        rb2: &Self::RigidBody,
    ) -> Self::Constraint;
    /// `RB_constraint_new_6dof_spring`
    fn constraint_new_6dof_spring(
        pivot: [f32; 3],
        orn: [f32; 4],
        rb1: &Self::RigidBody,
        rb2: &Self::RigidBody,
    ) -> Self::Constraint;
    /// `RB_constraint_new_6dof_spring2`
    fn constraint_new_6dof_spring2(
        pivot: [f32; 3],
        orn: [f32; 4],
        rb1: &Self::RigidBody,
        rb2: &Self::RigidBody,
    ) -> Self::Constraint;
    /// `RB_constraint_new_motor` — 6dof with all axes unlocked and the
    /// translational motor limits opened.
    fn constraint_new_motor(
        pivot: [f32; 3],
        orn: [f32; 4],
        rb1: &Self::RigidBody,
        rb2: &Self::RigidBody,
    ) -> Self::Constraint;
    /// `RB_constraint_delete` — also removes the constraint reference from
    /// both bodies.
    fn constraint_delete(con: Self::Constraint);

    // ---- Constraints: settings ----

    /// `RB_constraint_set_enabled`
    fn constraint_set_enabled(con: &mut Self::Constraint, enabled: i32);
    /// `RB_constraint_set_limits_hinge`
    fn constraint_set_limits_hinge(con: &mut Self::Constraint, lower: f32, upper: f32);
    /// `RB_constraint_set_limits_slider`
    fn constraint_set_limits_slider(con: &mut Self::Constraint, lower: f32, upper: f32);
    /// `RB_constraint_set_limits_piston`
    fn constraint_set_limits_piston(
        con: &mut Self::Constraint,
        lin_lower: f32,
        lin_upper: f32,
        ang_lower: f32,
        ang_upper: f32,
    );
    /// `RB_constraint_set_limits_6dof` — `axis` is an `RB_LIMIT_*` value.
    fn constraint_set_limits_6dof(con: &mut Self::Constraint, axis: i32, lower: f32, upper: f32);
    /// `RB_constraint_set_stiffness_6dof_spring`
    fn constraint_set_stiffness_6dof_spring(con: &mut Self::Constraint, axis: i32, stiffness: f32);
    /// `RB_constraint_set_damping_6dof_spring`
    fn constraint_set_damping_6dof_spring(con: &mut Self::Constraint, axis: i32, damping: f32);
    /// `RB_constraint_set_spring_6dof_spring`
    fn constraint_set_spring_6dof_spring(con: &mut Self::Constraint, axis: i32, enable: i32);
    /// `RB_constraint_set_equilibrium_6dof_spring`
    fn constraint_set_equilibrium_6dof_spring(con: &mut Self::Constraint);
    /// `RB_constraint_set_limits_6dof_spring2`
    fn constraint_set_limits_6dof_spring2(
        con: &mut Self::Constraint,
        axis: i32,
        lower: f32,
        upper: f32,
    );
    /// `RB_constraint_set_stiffness_6dof_spring2`
    fn constraint_set_stiffness_6dof_spring2(
        con: &mut Self::Constraint,
        axis: i32,
        stiffness: f32,
    );
    /// `RB_constraint_set_damping_6dof_spring2`
    fn constraint_set_damping_6dof_spring2(con: &mut Self::Constraint, axis: i32, damping: f32);
    /// `RB_constraint_set_spring_6dof_spring2`
    fn constraint_set_spring_6dof_spring2(con: &mut Self::Constraint, axis: i32, enable: i32);
    /// `RB_constraint_set_equilibrium_6dof_spring2`
    fn constraint_set_equilibrium_6dof_spring2(con: &mut Self::Constraint);
    /// `RB_constraint_set_enable_motor`
    fn constraint_set_enable_motor(con: &mut Self::Constraint, enable_lin: i32, enable_ang: i32);
    /// `RB_constraint_set_max_impulse_motor`
    fn constraint_set_max_impulse_motor(
        con: &mut Self::Constraint,
        max_impulse_lin: f32,
        max_impulse_ang: f32,
    );
    /// `RB_constraint_set_target_velocity_motor`
    fn constraint_set_target_velocity_motor(
        con: &mut Self::Constraint,
        velocity_lin: f32,
        velocity_ang: f32,
    );
    /// `RB_constraint_set_solver_iterations` — per-constraint override of
    /// the world setting; -1 restores the default.
    fn constraint_set_solver_iterations(con: &mut Self::Constraint, num_solver_iterations: i32);
    /// `RB_constraint_set_breaking_threshold` — use `f32::MAX` for a
    /// constraint that must never break.
    fn constraint_set_breaking_threshold(con: &mut Self::Constraint, threshold: f32);
}

/// Every function the header declares, in declaration order.
pub const FUNCTIONS: &[&str] = &[
    "RB_dworld_new",
    "RB_dworld_delete",
    "RB_dworld_get_gravity",
    "RB_dworld_set_gravity",
    "RB_dworld_set_solver_iterations",
    "RB_dworld_set_split_impulse",
    "RB_dworld_step_simulation",
    "RB_dworld_export",
    "RB_dworld_add_body",
    "RB_dworld_remove_body",
    "RB_world_convex_sweep_test",
    "RB_body_new",
    "RB_body_delete",
    "RB_body_set_type",
    "RB_body_set_collision_shape",
    "RB_body_get_mass",
    "RB_body_set_mass",
    "RB_body_get_friction",
    "RB_body_set_friction",
    "RB_body_get_restitution",
    "RB_body_set_restitution",
    "RB_body_get_linear_damping",
    "RB_body_set_linear_damping",
    "RB_body_get_angular_damping",
    "RB_body_set_angular_damping",
    "RB_body_set_damping",
    "RB_body_get_linear_sleep_thresh",
    "RB_body_set_linear_sleep_thresh",
    "RB_body_get_angular_sleep_thresh",
    "RB_body_set_angular_sleep_thresh",
    "RB_body_set_sleep_thresh",
    "RB_body_get_linear_velocity",
    "RB_body_set_linear_velocity",
    "RB_body_get_angular_velocity",
    "RB_body_set_angular_velocity",
    "RB_body_set_linear_factor",
    "RB_body_set_angular_factor",
    "RB_body_set_kinematic_state",
    "RB_body_get_activation_state",
    "RB_body_set_activation_state",
    "RB_body_activate",
    "RB_body_deactivate",
    "RB_body_get_transform_matrix",
    "RB_body_set_loc_rot",
    "RB_body_set_scale",
    "RB_body_get_position",
    "RB_body_get_orientation",
    "RB_body_get_scale",
    "RB_body_apply_central_force",
    "RB_shape_new_box",
    "RB_shape_new_sphere",
    "RB_shape_new_capsule",
    "RB_shape_new_cone",
    "RB_shape_new_cylinder",
    "RB_shape_new_convex_hull",
    "RB_trimesh_data_new",
    "RB_trimesh_add_vertices",
    "RB_trimesh_add_triangle_indices",
    "RB_trimesh_finish",
    "RB_shape_new_trimesh",
    "RB_shape_new_gimpact_mesh",
    "RB_shape_new_compound",
    "RB_compound_add_child_shape",
    "RB_shape_delete",
    "RB_shape_get_margin",
    "RB_shape_set_margin",
    "RB_shape_trimesh_update",
    "RB_dworld_add_constraint",
    "RB_dworld_remove_constraint",
    "RB_constraint_new_point",
    "RB_constraint_new_fixed",
    "RB_constraint_new_hinge",
    "RB_constraint_new_slider",
    "RB_constraint_new_piston",
    "RB_constraint_new_6dof",
    "RB_constraint_new_6dof_spring",
    "RB_constraint_new_6dof_spring2",
    "RB_constraint_new_motor",
    "RB_constraint_delete",
    "RB_constraint_set_enabled",
    "RB_constraint_set_limits_hinge",
    "RB_constraint_set_limits_slider",
    "RB_constraint_set_limits_piston",
    "RB_constraint_set_limits_6dof",
    "RB_constraint_set_stiffness_6dof_spring",
    "RB_constraint_set_damping_6dof_spring",
    "RB_constraint_set_spring_6dof_spring",
    "RB_constraint_set_equilibrium_6dof_spring",
    "RB_constraint_set_limits_6dof_spring2",
    "RB_constraint_set_stiffness_6dof_spring2",
    "RB_constraint_set_damping_6dof_spring2",
    "RB_constraint_set_spring_6dof_spring2",
    "RB_constraint_set_equilibrium_6dof_spring2",
    "RB_constraint_set_enable_motor",
    "RB_constraint_set_max_impulse_motor",
    "RB_constraint_set_target_velocity_motor",
    "RB_constraint_set_solver_iterations",
    "RB_constraint_set_breaking_threshold",
];

/// Declarations with no definition in `rb_bullet_api.cpp`.
pub const UNDEFINED_IN_BRIDGE: &[&str] = &["RB_body_set_type", "RB_body_get_activation_state"];

/// Classify a limit pair the way Bullet reads it (see the `RB_LIMIT_*`
/// comment in the header).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitKind {
    /// lower == upper: axis locked.
    Locked,
    /// lower > upper: axis free.
    Free,
    /// lower < upper: axis limited to the range.
    Limited,
}

/// Classify `(lower, upper)` per Bullet's convention.
pub fn limit_kind(lower: f32, upper: f32) -> LimitKind {
    if lower == upper {
        LimitKind::Locked
    } else if lower > upper {
        LimitKind::Free
    } else {
        LimitKind::Limited
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_surface() {
        assert_eq!(FUNCTIONS.len(), 98);
        assert_eq!(FUNCTIONS[0], "RB_dworld_new");
        assert_eq!(FUNCTIONS[97], "RB_constraint_set_breaking_threshold");
        for name in UNDEFINED_IN_BRIDGE {
            assert!(FUNCTIONS.contains(name));
        }
        let mut sorted = FUNCTIONS.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), FUNCTIONS.len(), "no duplicate declarations");
    }

    #[test]
    fn limit_axes_and_kinds() {
        assert_eq!(
            [
                RB_LIMIT_LIN_X,
                RB_LIMIT_LIN_Y,
                RB_LIMIT_LIN_Z,
                RB_LIMIT_ANG_X,
                RB_LIMIT_ANG_Y,
                RB_LIMIT_ANG_Z
            ],
            [0, 1, 2, 3, 4, 5]
        );
        assert_eq!(limit_kind(1.0, 1.0), LimitKind::Locked);
        assert_eq!(limit_kind(0.0, -1.0), LimitKind::Free);
        assert_eq!(limit_kind(-1.0, 1.0), LimitKind::Limited);
    }
}
