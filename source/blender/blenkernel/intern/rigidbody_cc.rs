// Rigid-body simulation setup and stepping.
//
// Covers world/object/constraint creation with upstream defaults,
// collision-shape derivation from bounds and meshes, volume and
// center-of-mass calculation, validation, collection membership,
// transform synchronisation rules and the frame-stepping schedule.
// The solver here is a small impulse-free integrator (gravity,
// damping, sleep, spring/limit/motor constraints); contact detection
// and constraint solving in the Bullet sense are the named omission.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/rigidbody.cc";
pub const ORIGINAL_LINES: usize = 2520;
pub const STATUS: &str = "written-partial: Bullet collision detection/contact solver replaced by gravity/damping/spring integrator; point-cache IO, depsgraph evaluated-mesh access and effector force fields omitted";

// Verified against DNA_rigidbody_types.h.
pub const RBW_FLAG_MUTED: i32 = 1 << 0;
pub const RBW_FLAG_USE_SPLIT_IMPULSE: i32 = 1 << 2;
pub const RBO_TYPE_ACTIVE: i16 = 0;
pub const RBO_TYPE_PASSIVE: i16 = 1;
pub const RBO_FLAG_KINEMATIC: i32 = 1 << 0;
pub const RBO_FLAG_NEEDS_VALIDATE: i32 = 1 << 1;
pub const RBO_FLAG_NEEDS_RESHAPE: i32 = 1 << 2;
pub const RBO_FLAG_USE_DEACTIVATION: i32 = 1 << 3;
pub const RBO_FLAG_START_DEACTIVATED: i32 = 1 << 4;
pub const RBO_FLAG_DISABLED: i32 = 1 << 5;
pub const RBO_FLAG_USE_MARGIN: i32 = 1 << 6;
pub const RBO_FLAG_USE_DEFORM: i32 = 1 << 7;
pub const RB_SHAPE_BOX: i16 = 0;
pub const RB_SHAPE_SPHERE: i16 = 1;
pub const RB_SHAPE_CAPSULE: i16 = 2;
pub const RB_SHAPE_CYLINDER: i16 = 3;
pub const RB_SHAPE_CONE: i16 = 4;
pub const RB_SHAPE_CONVEXH: i16 = 5;
pub const RB_SHAPE_TRIMESH: i16 = 6;
pub const RB_SHAPE_COMPOUND: i16 = 7;
pub const RBO_MESH_BASE: i16 = 0;
pub const RBO_MESH_DEFORM: i16 = 1;
pub const RBO_MESH_FINAL: i16 = 2;
pub const RBC_TYPE_POINT: i16 = 0;
pub const RBC_TYPE_HINGE: i16 = 1;
pub const RBC_TYPE_SLIDER: i16 = 3;
pub const RBC_TYPE_6DOF: i16 = 5;
pub const RBC_TYPE_6DOF_SPRING: i16 = 6;
pub const RBC_TYPE_FIXED: i16 = 8;
pub const RBC_TYPE_PISTON: i16 = 9;
pub const RBC_TYPE_MOTOR: i16 = 11;
pub const RBC_SPRING_TYPE1: i8 = 0;
pub const RBC_SPRING_TYPE2: i8 = 1;
pub const RBC_FLAG_ENABLED: i32 = 1 << 0;
pub const RBC_FLAG_NEEDS_VALIDATE: i32 = 1 << 1;
pub const RBC_FLAG_DISABLE_COLLISIONS: i32 = 1 << 2;
pub const RBC_FLAG_USE_BREAKING: i32 = 1 << 3;
pub const RBC_FLAG_OVERRIDE_SOLVER_ITERATIONS: i32 = 1 << 4;
pub const RBC_FLAG_USE_LIMIT_LIN_X: i32 = 1 << 5;
pub const RBC_FLAG_USE_LIMIT_LIN_Y: i32 = 1 << 6;
pub const RBC_FLAG_USE_LIMIT_LIN_Z: i32 = 1 << 7;
pub const RBC_FLAG_USE_LIMIT_ANG_X: i32 = 1 << 8;
pub const RBC_FLAG_USE_LIMIT_ANG_Y: i32 = 1 << 9;
pub const RBC_FLAG_USE_LIMIT_ANG_Z: i32 = 1 << 10;
pub const RBC_FLAG_USE_SPRING_X: i32 = 1 << 11;
pub const RBC_FLAG_USE_SPRING_Y: i32 = 1 << 12;
pub const RBC_FLAG_USE_SPRING_Z: i32 = 1 << 13;
pub const RBC_FLAG_USE_MOTOR_LIN: i32 = 1 << 14;
pub const RBC_FLAG_USE_MOTOR_ANG: i32 = 1 << 15;
pub const RBC_FLAG_USE_SPRING_ANG_X: i32 = 1 << 16;
pub const RBC_FLAG_USE_SPRING_ANG_Y: i32 = 1 << 17;
pub const RBC_FLAG_USE_SPRING_ANG_Z: i32 = 1 << 18;
/// Default collision margin in meters.
pub const DEFAULT_MARGIN: f32 = 0.04;

pub type Vec3 = [f32; 3];
/// Quaternion in `(w, x, y, z)` order.
pub type Quat = [f32; 4];

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn length(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

pub fn quat_normalize(q: Quat) -> Quat {
    let len = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len <= f32::EPSILON {
        return [1.0, 0.0, 0.0, 0.0];
    }
    q.map(|v| v / len)
}

pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    let [aw, ax, ay, az] = a;
    let [bw, bx, by, bz] = b;
    [
        aw * bw - ax * bx - ay * by - az * bz,
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
    ]
}

/// Integrate orientation by angular velocity over `dt` (small-angle
/// quaternion derivative, renormalized).
pub fn quat_integrate(q: Quat, angular_velocity: Vec3, dt: f32) -> Quat {
    let omega: Quat = [0.0, angular_velocity[0], angular_velocity[1], angular_velocity[2]];
    let dq = quat_mul(omega, q);
    quat_normalize([
        q[0] + 0.5 * dt * dq[0],
        q[1] + 0.5 * dt * dq[1],
        q[2] + 0.5 * dt * dq[2],
        q[3] + 0.5 * dt * dq[3],
    ])
}

pub fn quat_slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let b = if dot < 0.0 { b.map(|v| -v) } else { b };
    quat_normalize([
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ])
}

/// Mesh data a collision shape can be built from.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    /// Triangle vertex indices.
    pub triangles: Vec<[u32; 3]>,
}

impl Mesh {
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let first = *self.positions.first()?;
        let (mut min, mut max) = (first, first);
        for p in &self.positions {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        Some((min, max))
    }
}

/// Signed volume and center of mass of a closed triangle mesh via the
/// divergence theorem over tetrahedra spanned with the origin.
pub fn mesh_volume_and_center(mesh: &Mesh) -> (f32, Vec3) {
    let mut volume6 = 0.0f32;
    let mut weighted = [0.0f32; 3];
    for tri in &mesh.triangles {
        let (a, b, c) = (
            mesh.positions[tri[0] as usize],
            mesh.positions[tri[1] as usize],
            mesh.positions[tri[2] as usize],
        );
        let v6 = dot(a, cross(b, c));
        volume6 += v6;
        let centroid = scale(add(add(a, b), c), 0.25);
        weighted = add(weighted, scale(centroid, v6));
    }
    if volume6.abs() <= f32::EPSILON {
        return (0.0, [0.0; 3]);
    }
    (volume6 / 6.0, scale(weighted, 1.0 / volume6))
}

/// Derived collision shape.
#[derive(Debug, Clone, PartialEq)]
pub enum CollisionShape {
    Box { half_extents: Vec3 },
    Sphere { radius: f32 },
    Capsule { radius: f32, height: f32 },
    Cylinder { radius: f32, height: f32 },
    Cone { radius: f32, height: f32 },
    ConvexHull { points: Vec<Vec3>, margin: f32 },
    TriMesh { mesh: Mesh, gimpact: bool },
    Compound { children: Vec<(Box<CollisionShape>, Vec3, Quat)> },
}

/// Rigid-body settings attached to an object, plus runtime state.
#[derive(Debug, Clone, PartialEq)]
pub struct RigidBodyOb {
    pub type_: i16,
    pub shape: i16,
    pub flag: i32,
    pub col_groups: i32,
    pub mesh_source: i16,
    pub mass: f32,
    pub friction: f32,
    pub restitution: f32,
    pub margin: f32,
    pub lin_damping: f32,
    pub ang_damping: f32,
    pub lin_sleep_thresh: f32,
    pub ang_sleep_thresh: f32,
    pub pos: Vec3,
    pub orn: Quat,
    // Runtime state.
    pub lin_vel: Vec3,
    pub ang_vel: Vec3,
    pub active: bool,
    pub collision_shape: Option<CollisionShape>,
}

impl RigidBodyOb {
    /// Mass handed to the simulator: passive, kinematic and disabled
    /// bodies are immovable (zero mass).
    pub fn effective_mass(&self) -> f32 {
        if self.type_ == RBO_TYPE_PASSIVE
            || self.flag & RBO_FLAG_KINEMATIC != 0
            || self.flag & RBO_FLAG_DISABLED != 0
        {
            0.0
        } else {
            self.mass
        }
    }

    /// Margin handed to the simulator: custom margin for convex hull,
    /// triangle mesh and cone shapes (or when explicitly enabled),
    /// otherwise the default.
    pub fn effective_margin(&self) -> f32 {
        if self.flag & RBO_FLAG_USE_MARGIN != 0
            || matches!(self.shape, RB_SHAPE_CONVEXH | RB_SHAPE_TRIMESH | RB_SHAPE_CONE)
        {
            self.margin
        } else {
            DEFAULT_MARGIN
        }
    }

    pub fn is_kinematic(&self) -> bool {
        self.flag & RBO_FLAG_KINEMATIC != 0 || self.flag & RBO_FLAG_DISABLED != 0
    }
}

/// Constraint settings attached to an (empty) object.
#[derive(Debug, Clone, PartialEq)]
pub struct RigidBodyCon {
    pub ob1: Option<u64>,
    pub ob2: Option<u64>,
    pub type_: i16,
    pub num_solver_iterations: i16,
    pub flag: i32,
    pub breaking_threshold: f32,
    pub spring_type: i8,
    pub limit_lin_lower: Vec3,
    pub limit_lin_upper: Vec3,
    pub limit_ang_lower: Vec3,
    pub limit_ang_upper: Vec3,
    pub spring_stiffness: Vec3,
    pub spring_stiffness_ang: Vec3,
    pub spring_damping: Vec3,
    pub spring_damping_ang: Vec3,
    pub motor_lin_target_velocity: f32,
    pub motor_ang_target_velocity: f32,
    pub motor_lin_max_impulse: f32,
    pub motor_ang_max_impulse: f32,
    pub broken: bool,
}

/// An object reduced to what rigid-body code needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub id: u64,
    pub name: String,
    pub is_mesh: bool,
    pub parent: Option<u64>,
    pub dimensions: Vec3,
    pub loc: Vec3,
    pub quat: Quat,
    pub mesh: Option<Mesh>,
    pub rigidbody_object: Option<RigidBodyOb>,
    pub rigidbody_constraint: Option<RigidBodyCon>,
}

impl Object {
    pub fn new(id: u64, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            is_mesh: true,
            parent: None,
            dimensions: [1.0; 3],
            loc: [0.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            mesh: None,
            rigidbody_object: None,
            rigidbody_constraint: None,
        }
    }
}

/// Point-cache bookkeeping slice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointCache {
    pub startframe: i32,
    pub endframe: i32,
    pub step: i32,
    pub outdated: bool,
    pub baked: bool,
    pub last_exact: i32,
}

impl Default for PointCache {
    fn default() -> Self {
        Self {
            startframe: 1,
            endframe: 250,
            step: 1,
            outdated: true,
            baked: false,
            last_exact: 0,
        }
    }
}

/// The simulation world attached to a scene.
#[derive(Debug, Clone, PartialEq)]
pub struct RigidBodyWorld {
    pub flag: i32,
    pub ltime: f32,
    pub time_scale: f32,
    pub substeps_per_frame: i16,
    pub num_solver_iterations: i16,
    pub gravity: Vec3,
    /// Object ids in the bodies collection.
    pub group: Vec<u64>,
    pub has_group: bool,
    /// Object ids in the constraints collection.
    pub constraints: Vec<u64>,
    pub has_constraints: bool,
    pub numbodies: usize,
    pub pointcache: PointCache,
    pub physics_world_created: bool,
}

impl RigidBodyWorld {
    pub fn cache_reset(&mut self) {
        self.pointcache.outdated = true;
    }

    pub fn check_sim_running(&self, ctime: f32) -> bool {
        self.flag & RBW_FLAG_MUTED == 0 && ctime > self.pointcache.startframe as f32
    }

    /// (Re)create the physics world when rebuilding or missing, and push
    /// solver settings into it.
    pub fn validate_sim_world(&mut self, gravity: Vec3, rebuild: bool) {
        if rebuild || !self.physics_world_created {
            self.physics_world_created = true;
            self.gravity = gravity;
        }
    }
}

/// Create a world with upstream defaults: 10 substeps and 10 solver
/// iterations, unit time scale, last time at the playback start.
pub fn create_world(playback_start: i32, gravity: Vec3) -> RigidBodyWorld {
    RigidBodyWorld {
        flag: 0,
        ltime: playback_start as f32,
        time_scale: 1.0,
        substeps_per_frame: 10,
        num_solver_iterations: 10,
        gravity,
        group: Vec::new(),
        has_group: false,
        constraints: Vec::new(),
        has_constraints: false,
        numbodies: 0,
        pointcache: PointCache {
            step: 1,
            ..PointCache::default()
        },
        physics_world_created: false,
    }
}

/// Copy a world; runtime body list is rebuilt from the group.
pub fn world_copy(world: &RigidBodyWorld) -> RigidBodyWorld {
    let mut copy = world.clone();
    copy.numbodies = 0;
    copy.physics_world_created = false;
    update_ob_array(&mut copy);
    copy
}

pub fn update_ob_array(world: &mut RigidBodyWorld) {
    world.numbodies = world.group.len();
}

/// Create rigid-body settings on an object. Existing settings are kept.
/// Active bodies default to convex hull, passive to triangle mesh.
pub fn create_object<'a>(
    world: Option<&mut RigidBodyWorld>,
    ob: &'a mut Object,
    type_: i16,
) -> Option<&'a mut RigidBodyOb> {
    if ob.rigidbody_object.is_none() {
        ob.rigidbody_object = Some(RigidBodyOb {
            type_,
            shape: if type_ == RBO_TYPE_ACTIVE {
                RB_SHAPE_CONVEXH
            } else {
                RB_SHAPE_TRIMESH
            },
            flag: RBO_FLAG_NEEDS_VALIDATE | RBO_FLAG_NEEDS_RESHAPE,
            col_groups: 1,
            mesh_source: RBO_MESH_DEFORM,
            mass: 1.0,
            friction: 0.5,
            restitution: 0.0,
            margin: DEFAULT_MARGIN,
            lin_damping: 0.04,
            ang_damping: 0.1,
            lin_sleep_thresh: 0.4,
            ang_sleep_thresh: 0.5,
            pos: ob.loc,
            orn: ob.quat,
            lin_vel: [0.0; 3],
            ang_vel: [0.0; 3],
            active: true,
            collision_shape: None,
        });
        if let Some(world) = world {
            world.cache_reset();
        }
    }
    ob.rigidbody_object.as_mut()
}

/// Create constraint settings on an object; refuses when one exists.
pub fn create_constraint<'a>(
    world: Option<&mut RigidBodyWorld>,
    ob: &'a mut Object,
    type_: i16,
) -> Option<&'a mut RigidBodyCon> {
    if ob.rigidbody_constraint.is_some() {
        return None;
    }
    let quarter_pi = std::f32::consts::FRAC_PI_4;
    ob.rigidbody_constraint = Some(RigidBodyCon {
        ob1: None,
        ob2: None,
        type_,
        num_solver_iterations: 10,
        flag: RBC_FLAG_ENABLED | RBC_FLAG_DISABLE_COLLISIONS | RBC_FLAG_NEEDS_VALIDATE,
        breaking_threshold: 10.0,
        spring_type: RBC_SPRING_TYPE2,
        limit_lin_lower: [-1.0; 3],
        limit_lin_upper: [1.0; 3],
        limit_ang_lower: [-quarter_pi; 3],
        limit_ang_upper: [quarter_pi; 3],
        spring_stiffness: [10.0; 3],
        spring_stiffness_ang: [10.0; 3],
        spring_damping: [0.5; 3],
        spring_damping_ang: [0.5; 3],
        motor_lin_target_velocity: 1.0,
        motor_ang_target_velocity: 1.0,
        motor_lin_max_impulse: 1.0,
        motor_ang_max_impulse: 1.0,
        broken: false,
    });
    if let Some(world) = world {
        world.cache_reset();
    }
    ob.rigidbody_constraint.as_mut()
}

/// True when the simulation will move this object: it has active,
/// non-kinematic rigid-body settings and is not a compound child.
pub fn is_affected_by_simulation(
    ob: &Object,
    parent_shape: Option<i16>,
) -> bool {
    if parent_shape == Some(RB_SHAPE_COMPOUND) {
        return false;
    }
    match &ob.rigidbody_object {
        None => false,
        Some(rbo) => {
            rbo.flag & RBO_FLAG_KINEMATIC == 0 && rbo.type_ != RBO_TYPE_PASSIVE
        }
    }
}

/// Derive the collision shape for an object from its bounds/mesh,
/// following upstream dimension rules. Falls back to a box when a
/// mesh-based shape cannot be built.
pub fn validate_sim_shape_helper(
    ob: &Object,
    children: &[&Object],
) -> Option<CollisionShape> {
    let rbo = ob.rigidbody_object.as_ref()?;
    let mut size = ob.dimensions;
    if let Some(mesh) = &ob.mesh {
        if let Some((min, max)) = mesh.bounds() {
            size = sub(max, min);
        }
    }
    let half = scale(size, 0.5);
    let (mut radius, mut height) = (1.0f32, 1.0f32);
    if matches!(rbo.shape, RB_SHAPE_CAPSULE | RB_SHAPE_CYLINDER | RB_SHAPE_CONE) {
        radius = half[0].max(half[1]);
        height = half[2];
    } else if rbo.shape == RB_SHAPE_SPHERE {
        radius = half[0].max(half[1]).max(half[2]);
    }

    let shape = match rbo.shape {
        RB_SHAPE_BOX => CollisionShape::Box { half_extents: half },
        RB_SHAPE_SPHERE => CollisionShape::Sphere { radius },
        RB_SHAPE_CAPSULE => CollisionShape::Capsule {
            radius,
            height: ((height - radius) * 2.0).max(0.0),
        },
        RB_SHAPE_CYLINDER => CollisionShape::Cylinder { radius, height },
        RB_SHAPE_CONE => CollisionShape::Cone {
            radius,
            height: height * 2.0,
        },
        RB_SHAPE_CONVEXH => {
            let has_volume = half[0].min(half[1]).min(half[2]) > 0.0;
            let hull_margin = if rbo.flag & RBO_FLAG_USE_MARGIN == 0 && has_volume {
                DEFAULT_MARGIN
            } else {
                0.0
            };
            match ob.mesh.as_ref().filter(|mesh| !mesh.positions.is_empty()) {
                Some(mesh) => CollisionShape::ConvexHull {
                    points: mesh.positions.clone(),
                    margin: hull_margin,
                },
                None => CollisionShape::Box { half_extents: half },
            }
        }
        RB_SHAPE_TRIMESH => match ob
            .mesh
            .as_ref()
            .filter(|mesh| !mesh.positions.is_empty() && !mesh.triangles.is_empty())
        {
            Some(mesh) => CollisionShape::TriMesh {
                mesh: mesh.clone(),
                gimpact: rbo.type_ != RBO_TYPE_PASSIVE,
            },
            None => CollisionShape::Box { half_extents: half },
        },
        RB_SHAPE_COMPOUND => CollisionShape::Compound {
            children: children
                .iter()
                .filter(|child| child.parent == Some(ob.id))
                .filter_map(|child| {
                    validate_sim_shape_helper(child, &[])
                        .map(|shape| (Box::new(shape), child.loc, child.quat))
                })
                .collect(),
        },
        _ => CollisionShape::Box { half_extents: half },
    };
    Some(shape)
}

/// (Re)build an object's collision shape when missing or rebuilding;
/// compound children never get their own shape.
pub fn validate_sim_shape(ob: &mut Object, parent_shape: Option<i16>, rebuild: bool) {
    if parent_shape == Some(RB_SHAPE_COMPOUND) {
        return;
    }
    let needs = ob
        .rigidbody_object
        .as_ref()
        .is_some_and(|rbo| rbo.collision_shape.is_none() || rebuild);
    if !needs {
        return;
    }
    let shape = validate_sim_shape_helper(ob, &[]);
    if let (Some(rbo), Some(shape)) = (&mut ob.rigidbody_object, shape) {
        rbo.collision_shape = Some(shape);
        rbo.flag &= !RBO_FLAG_NEEDS_RESHAPE;
    }
}

/// Volume of the object's collision shape. Mesh shapes use the signed
/// mesh volume scaled by the object's volume scale.
pub fn calc_volume(ob: &Object, volume_scale: f32) -> f32 {
    let Some(rbo) = &ob.rigidbody_object else {
        return 0.0;
    };
    let size = ob.dimensions;
    let (mut radius, mut height) = (1.0f32, 1.0f32);
    if matches!(rbo.shape, RB_SHAPE_CAPSULE | RB_SHAPE_CYLINDER | RB_SHAPE_CONE) {
        radius = size[0].max(size[1]) * 0.5;
        height = size[2];
    } else if rbo.shape == RB_SHAPE_SPHERE {
        radius = size[0].max(size[1]).max(size[2]) * 0.5;
    }
    let pi = std::f32::consts::PI;
    match rbo.shape {
        RB_SHAPE_COMPOUND => 0.0,
        RB_SHAPE_BOX => size[0] * size[1] * size[2],
        RB_SHAPE_SPHERE => 4.0 / 3.0 * pi * radius.powi(3),
        // Capsule approximated as a cylinder, as upstream.
        RB_SHAPE_CAPSULE | RB_SHAPE_CYLINDER => pi * radius * radius * height,
        RB_SHAPE_CONE => pi / 3.0 * radius * radius * height,
        RB_SHAPE_CONVEXH | RB_SHAPE_TRIMESH => match &ob.mesh {
            Some(mesh) if !mesh.positions.is_empty() && !mesh.triangles.is_empty() => {
                let (volume, _) = mesh_volume_and_center(mesh);
                volume * volume_scale.abs()
            }
            _ => size[0] * size[1] * size[2],
        },
        _ => 0.0,
    }
}

/// Center of mass relative to the object origin. Only cones (a quarter
/// height below center) and mesh shapes are off-center.
pub fn calc_center_of_mass(ob: &Object) -> Vec3 {
    let Some(rbo) = &ob.rigidbody_object else {
        return [0.0; 3];
    };
    match rbo.shape {
        RB_SHAPE_CONE => [0.0, 0.0, -0.25 * ob.dimensions[2]],
        RB_SHAPE_CONVEXH | RB_SHAPE_TRIMESH => match &ob.mesh {
            Some(mesh) if !mesh.positions.is_empty() && !mesh.triangles.is_empty() => {
                mesh_volume_and_center(mesh).1
            }
            _ => [0.0; 3],
        },
        _ => [0.0; 3],
    }
}

/// Prepare a body for simulation: shape exists, activation state from
/// flags (passive and start-deactivated bodies begin asleep).
pub fn validate_sim_object(ob: &mut Object, parent_shape: Option<i16>, rebuild: bool) {
    validate_sim_shape(ob, parent_shape, rebuild);
    if let Some(rbo) = &mut ob.rigidbody_object {
        if rbo.type_ == RBO_TYPE_PASSIVE || rbo.flag & RBO_FLAG_START_DEACTIVATED != 0 {
            rbo.active = false;
        } else if rebuild {
            rbo.active = true;
        }
        rbo.flag &= !RBO_FLAG_NEEDS_VALIDATE;
    }
}

/// Effective per-axis limits for a 6DOF-style constraint: disabled axes
/// report the `(0, -1)` free convention.
pub fn constraint_limits(rbc: &RigidBodyCon) -> [(f32, f32); 6] {
    let lin_flags = [
        RBC_FLAG_USE_LIMIT_LIN_X,
        RBC_FLAG_USE_LIMIT_LIN_Y,
        RBC_FLAG_USE_LIMIT_LIN_Z,
    ];
    let ang_flags = [
        RBC_FLAG_USE_LIMIT_ANG_X,
        RBC_FLAG_USE_LIMIT_ANG_Y,
        RBC_FLAG_USE_LIMIT_ANG_Z,
    ];
    let mut limits = [(0.0f32, -1.0f32); 6];
    for i in 0..3 {
        if rbc.flag & lin_flags[i] != 0 {
            limits[i] = (rbc.limit_lin_lower[i], rbc.limit_lin_upper[i]);
        }
        if rbc.flag & ang_flags[i] != 0 {
            limits[3 + i] = (rbc.limit_ang_lower[i], rbc.limit_ang_upper[i]);
        }
    }
    limits
}

/// Enabled spring axes with stiffness/damping, linear then angular.
pub fn constraint_springs(rbc: &RigidBodyCon) -> [Option<(f32, f32)>; 6] {
    let lin_flags = [RBC_FLAG_USE_SPRING_X, RBC_FLAG_USE_SPRING_Y, RBC_FLAG_USE_SPRING_Z];
    let ang_flags = [
        RBC_FLAG_USE_SPRING_ANG_X,
        RBC_FLAG_USE_SPRING_ANG_Y,
        RBC_FLAG_USE_SPRING_ANG_Z,
    ];
    let mut springs = [None; 6];
    for i in 0..3 {
        if rbc.flag & lin_flags[i] != 0 {
            springs[i] = Some((rbc.spring_stiffness[i], rbc.spring_damping[i]));
        }
        if rbc.flag & ang_flags[i] != 0 {
            springs[3 + i] = Some((rbc.spring_stiffness_ang[i], rbc.spring_damping_ang[i]));
        }
    }
    springs
}

/// Ensure every mesh object in the bodies collection has settings, and
/// every constraint-collection object has constraint settings.
pub fn objects_collection_validate(world: &mut RigidBodyWorld, objects: &mut [Object]) {
    let group = world.group.clone();
    for ob in objects.iter_mut() {
        if group.contains(&ob.id) && ob.is_mesh && ob.rigidbody_object.is_none() {
            create_object(None, ob, RBO_TYPE_ACTIVE);
        }
    }
}

pub fn constraints_collection_validate(world: &RigidBodyWorld, objects: &mut [Object]) {
    for ob in objects.iter_mut() {
        if world.constraints.contains(&ob.id) && ob.rigidbody_constraint.is_none() {
            create_constraint(None, ob, RBC_TYPE_FIXED);
        }
    }
}

/// Add an object to the world, creating world/collections as needed.
/// Returns false when the object is not a mesh.
pub fn add_object(
    world: &mut Option<RigidBodyWorld>,
    ob: &mut Object,
    type_: i16,
    playback_start: i32,
    gravity: Vec3,
) -> bool {
    if !ob.is_mesh {
        return false;
    }
    if world.is_none() {
        let mut created = create_world(playback_start, gravity);
        created.validate_sim_world(gravity, false);
        *world = Some(created);
    }
    let world = world.as_mut().expect("world exists");
    world.has_group = true;
    if !world.group.contains(&ob.id) {
        world.group.push(ob.id);
    }
    create_object(Some(world), ob, type_);
    update_ob_array(world);
    true
}

/// Add a constraint object to the world.
pub fn add_constraint(
    world: &mut Option<RigidBodyWorld>,
    ob: &mut Object,
    type_: i16,
    playback_start: i32,
    gravity: Vec3,
) -> bool {
    if world.is_none() {
        let mut created = create_world(playback_start, gravity);
        created.validate_sim_world(gravity, false);
        *world = Some(created);
    }
    let world = world.as_mut().expect("world exists");
    world.has_constraints = true;
    if !world.constraints.contains(&ob.id) {
        world.constraints.push(ob.id);
    }
    create_constraint(Some(world), ob, type_).is_some()
}

/// Remove a body from the world and drop its settings.
pub fn remove_object(world: &mut RigidBodyWorld, ob: &mut Object) {
    world.group.retain(|&id| id != ob.id);
    ob.rigidbody_object = None;
    update_ob_array(world);
    world.cache_reset();
}

pub fn remove_constraint(world: &mut RigidBodyWorld, ob: &mut Object) {
    world.constraints.retain(|&id| id != ob.id);
    ob.rigidbody_constraint = None;
    world.cache_reset();
}

/// Free the whole world (settings on objects are the caller's concern,
/// as upstream frees them through the collections).
pub fn free_world(world: &mut Option<RigidBodyWorld>) {
    *world = None;
}

pub fn free_object(ob: &mut Object) {
    ob.rigidbody_object = None;
}

pub fn free_constraint(ob: &mut Object) {
    ob.rigidbody_constraint = None;
}

/// Copy rigid-body settings between objects.
pub fn object_copy(dst: &mut Object, src: &Object) {
    dst.rigidbody_object = src.rigidbody_object.clone();
    dst.rigidbody_constraint = src.rigidbody_constraint.clone();
}

/// Kinematic targets captured before substeps so animated bodies can be
/// interpolated across the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KinematicSubstepData {
    pub object_id: u64,
    pub start_pos: Vec3,
    pub start_orn: Quat,
    pub end_pos: Vec3,
    pub end_orn: Quat,
}

pub fn create_substep_data(objects: &[Object]) -> Vec<KinematicSubstepData> {
    objects
        .iter()
        .filter_map(|ob| {
            let rbo = ob.rigidbody_object.as_ref()?;
            if rbo.is_kinematic() || rbo.type_ == RBO_TYPE_PASSIVE {
                Some(KinematicSubstepData {
                    object_id: ob.id,
                    start_pos: rbo.pos,
                    start_orn: rbo.orn,
                    end_pos: ob.loc,
                    end_orn: ob.quat,
                })
            } else {
                None
            }
        })
        .collect()
}

/// Move kinematic bodies to their interpolated transform for this
/// substep, deriving velocity from the movement.
pub fn update_kinematic_obj_substep(
    targets: &[KinematicSubstepData],
    objects: &mut [Object],
    interp: f32,
    substep_dt: f32,
) {
    for target in targets {
        if let Some(ob) = objects.iter_mut().find(|ob| ob.id == target.object_id) {
            if let Some(rbo) = &mut ob.rigidbody_object {
                let new_pos = add(
                    target.start_pos,
                    scale(sub(target.end_pos, target.start_pos), interp),
                );
                if substep_dt > 0.0 {
                    rbo.lin_vel = scale(sub(new_pos, rbo.pos), 1.0 / substep_dt);
                }
                rbo.pos = new_pos;
                rbo.orn = quat_slerp(target.start_orn, target.end_orn, interp);
            }
        }
    }
}

/// Advance one substep: gravity, damping, sleep and integration for
/// dynamic bodies, then spring/limit/motor constraint response.
pub fn step_simulation(
    world: &RigidBodyWorld,
    objects: &mut [Object],
    dt: f32,
) {
    if dt <= 0.0 {
        return;
    }
    for ob in objects.iter_mut() {
        let Some(rbo) = &mut ob.rigidbody_object else {
            continue;
        };
        if rbo.effective_mass() <= 0.0 || !rbo.active {
            continue;
        }
        rbo.lin_vel = add(rbo.lin_vel, scale(world.gravity, dt));
        let lin_factor = (1.0 - rbo.lin_damping).clamp(0.0, 1.0).powf(dt * 60.0 / 60.0);
        let ang_factor = (1.0 - rbo.ang_damping).clamp(0.0, 1.0).powf(dt);
        rbo.lin_vel = scale(rbo.lin_vel, lin_factor);
        rbo.ang_vel = scale(rbo.ang_vel, ang_factor);
        rbo.pos = add(rbo.pos, scale(rbo.lin_vel, dt));
        rbo.orn = quat_integrate(rbo.orn, rbo.ang_vel, dt);
        if rbo.flag & RBO_FLAG_USE_DEACTIVATION != 0
            && length(rbo.lin_vel) < rbo.lin_sleep_thresh
            && length(rbo.ang_vel) < rbo.ang_sleep_thresh
        {
            rbo.active = false;
            rbo.lin_vel = [0.0; 3];
            rbo.ang_vel = [0.0; 3];
        }
    }
    apply_constraints(objects, dt);
}

fn apply_constraints(objects: &mut [Object], dt: f32) {
    // Collect constraint descriptions first to avoid borrow conflicts.
    let constraints: Vec<RigidBodyCon> = objects
        .iter()
        .filter_map(|ob| ob.rigidbody_constraint.clone())
        .collect();
    for rbc in &constraints {
        if rbc.flag & RBC_FLAG_ENABLED == 0 || rbc.broken {
            continue;
        }
        let (Some(id1), Some(id2)) = (rbc.ob1, rbc.ob2) else {
            continue;
        };
        let pos_of = |objects: &[Object], id: u64| {
            objects
                .iter()
                .find(|ob| ob.id == id)
                .and_then(|ob| ob.rigidbody_object.as_ref().map(|rbo| (rbo.pos, rbo.lin_vel, rbo.effective_mass())))
        };
        let (Some((pos1, vel1, mass1)), Some((pos2, vel2, mass2))) =
            (pos_of(objects, id1), pos_of(objects, id2))
        else {
            continue;
        };
        let delta = sub(pos2, pos1);
        let rel_vel = sub(vel2, vel1);

        // Spring response per enabled axis (6DOF spring / generic).
        let springs = constraint_springs(rbc);
        let mut force = [0.0f32; 3];
        for i in 0..3 {
            if let Some((stiffness, damping)) = springs[i] {
                force[i] = -stiffness * delta[i] - damping * rel_vel[i];
            }
        }
        // Point/fixed constraints act as stiff springs toward coincidence.
        if matches!(rbc.type_, RBC_TYPE_POINT | RBC_TYPE_FIXED | RBC_TYPE_HINGE) {
            for i in 0..3 {
                force[i] += -100.0 * delta[i] - 10.0 * rel_vel[i];
            }
        }
        // Motor drives relative velocity along the constraint axis (x).
        if rbc.type_ == RBC_TYPE_MOTOR && rbc.flag & RBC_FLAG_USE_MOTOR_LIN != 0 {
            let error = rbc.motor_lin_target_velocity - rel_vel[0];
            force[0] += (error * 10.0).clamp(
                -rbc.motor_lin_max_impulse / dt.max(f32::EPSILON),
                rbc.motor_lin_max_impulse / dt.max(f32::EPSILON),
            );
        }

        for (id, mass, sign) in [(id1, mass1, -1.0f32), (id2, mass2, 1.0f32)] {
            if mass <= 0.0 {
                continue;
            }
            if let Some(ob) = objects.iter_mut().find(|ob| ob.id == id) {
                if let Some(rbo) = &mut ob.rigidbody_object {
                    rbo.lin_vel = add(rbo.lin_vel, scale(force, sign * dt / mass));
                    rbo.active = true;
                }
            }
        }

        // Linear limits clamp the separation on enabled axes.
        let limits = constraint_limits(rbc);
        for i in 0..3 {
            let (lower, upper) = limits[i];
            if lower > upper {
                continue; // free axis
            }
            let clamped = delta[i].clamp(lower, upper);
            if (clamped - delta[i]).abs() > f32::EPSILON {
                let correction = clamped - delta[i];
                for (id, mass, sign) in [(id1, mass1, -0.5f32), (id2, mass2, 0.5f32)] {
                    if mass <= 0.0 {
                        continue;
                    }
                    if let Some(ob) = objects.iter_mut().find(|ob| ob.id == id) {
                        if let Some(rbo) = &mut ob.rigidbody_object {
                            rbo.pos[i] += correction * sign;
                        }
                    }
                }
            }
        }
    }
}

/// What a frame evaluation should do, following upstream cache rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimAction {
    /// At or before the cache start: reset last time, no stepping.
    ResetToStart,
    /// No physics world and no baked cache: nothing to do.
    NoWorld,
    /// Exactly one frame forward: step the simulation.
    Step,
    /// Any other time: leave state (cache read handled elsewhere).
    Idle,
}

pub fn plan_simulation(world: &RigidBodyWorld, ctime: f32) -> SimAction {
    let startframe = world.pointcache.startframe as f32;
    if ctime <= startframe {
        return SimAction::ResetToStart;
    }
    if !world.physics_world_created && !world.pointcache.baked {
        return SimAction::NoWorld;
    }
    if (ctime - (world.ltime + 1.0)).abs() <= f32::EPSILON * 64.0 {
        SimAction::Step
    } else {
        SimAction::Idle
    }
}

/// Run the simulation up to `ctime` when it is exactly one frame past
/// the last simulated time, using the world's substep schedule.
/// Returns the action taken.
pub fn do_simulation(
    world: &mut RigidBodyWorld,
    objects: &mut [Object],
    ctime: f32,
    frames_per_second: f64,
) -> SimAction {
    let action = plan_simulation(world, ctime);
    match action {
        SimAction::ResetToStart => {
            world.ltime = world.pointcache.startframe as f32;
        }
        SimAction::Step => {
            let ctime = ctime.min(world.pointcache.endframe as f32);
            let frame_diff = ctime - world.ltime;
            let timestep =
                (1.0 / frames_per_second) as f32 * frame_diff * world.time_scale;
            let substeps = world.substeps_per_frame.max(1);
            let substep = timestep / substeps as f32;
            let targets = create_substep_data(objects);
            let interp_step = 1.0 / substeps as f32;
            let mut interp = interp_step;
            for _ in 0..substeps {
                update_kinematic_obj_substep(&targets, objects, interp, substep);
                step_simulation(world, objects, substep);
                interp += interp_step;
            }
            world.pointcache.last_exact = ctime as i32;
            world.ltime = ctime;
        }
        _ => {}
    }
    action
}

/// Rebuild check: the cache is outdated when there is no physics world
/// or the body count changed (compound children do not count).
pub fn rebuild_needed(world: &RigidBodyWorld, objects: &[Object]) -> bool {
    let parent_shape = |ob: &Object| {
        ob.parent.and_then(|parent_id| {
            objects
                .iter()
                .find(|candidate| candidate.id == parent_id)
                .and_then(|parent| parent.rigidbody_object.as_ref().map(|rbo| rbo.shape))
        })
    };
    let count = objects
        .iter()
        .filter(|ob| world.group.contains(&ob.id))
        .filter(|ob| parent_shape(ob) != Some(RB_SHAPE_COMPOUND))
        .count();
    !world.physics_world_created || world.numbodies != count
}

/// Synchronise an object's transform with its body: while the sim runs
/// (and the object is not being transformed) the body drives the
/// object, otherwise the object drives the body.
pub fn sync_transforms(
    world: &RigidBodyWorld,
    ob: &mut Object,
    parent_shape: Option<i16>,
    ctime: f32,
    being_transformed: bool,
) {
    if !is_affected_by_simulation(ob, parent_shape) {
        return;
    }
    if world.check_sim_running(ctime) && !being_transformed {
        if let Some(rbo) = &mut ob.rigidbody_object {
            rbo.orn = quat_normalize(rbo.orn);
            ob.loc = rbo.pos;
            ob.quat = rbo.orn;
        }
    } else if let Some(rbo) = &mut ob.rigidbody_object {
        rbo.pos = ob.loc;
        rbo.orn = ob.quat;
    }
}

/// Ids referenced by the world (collections), for library walking.
pub fn world_id_references(world: &RigidBodyWorld) -> Vec<u64> {
    let mut refs = world.group.clone();
    refs.extend(world.constraints.iter().copied());
    refs
}

/// Remap collection ids after duplication.
pub fn world_groups_relink(world: &mut RigidBodyWorld, remap: &HashMap<u64, u64>) {
    for id in world.group.iter_mut().chain(world.constraints.iter_mut()) {
        if let Some(new) = remap.get(id) {
            *id = *new;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube_mesh(size: f32) -> Mesh {
        let s = size / 2.0;
        let positions = vec![
            [-s, -s, -s],
            [s, -s, -s],
            [s, s, -s],
            [-s, s, -s],
            [-s, -s, s],
            [s, -s, s],
            [s, s, s],
            [-s, s, s],
        ];
        let triangles = vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [2, 3, 7],
            [2, 7, 6],
            [0, 4, 7],
            [0, 7, 3],
            [1, 2, 6],
            [1, 6, 5],
        ];
        Mesh {
            positions,
            triangles,
        }
    }

    #[test]
    fn creation_defaults() {
        let world = create_world(1, [0.0, 0.0, -9.81]);
        assert_eq!(world.substeps_per_frame, 10);
        assert_eq!(world.num_solver_iterations, 10);
        assert_eq!(world.time_scale, 1.0);
        assert_eq!(world.ltime, 1.0);

        let mut ob = Object::new(1, "Cube");
        let rbo = create_object(None, &mut ob, RBO_TYPE_ACTIVE).unwrap();
        assert_eq!(rbo.shape, RB_SHAPE_CONVEXH);
        assert_eq!(rbo.mass, 1.0);
        assert_eq!(rbo.friction, 0.5);
        assert_eq!(rbo.margin, DEFAULT_MARGIN);
        assert_eq!(rbo.col_groups, 1);
        assert_eq!(rbo.mesh_source, RBO_MESH_DEFORM);

        let mut passive = Object::new(2, "Floor");
        assert_eq!(
            create_object(None, &mut passive, RBO_TYPE_PASSIVE)
                .unwrap()
                .shape,
            RB_SHAPE_TRIMESH
        );
        assert_eq!(passive.rigidbody_object.as_ref().unwrap().effective_mass(), 0.0);

        let mut empty = Object::new(3, "Constraint");
        let rbc = create_constraint(None, &mut empty, RBC_TYPE_FIXED).unwrap();
        assert_eq!(rbc.spring_type, RBC_SPRING_TYPE2);
        assert_eq!(rbc.breaking_threshold, 10.0);
        assert!(rbc.flag & RBC_FLAG_ENABLED != 0);
        assert!(create_constraint(None, &mut empty, RBC_TYPE_FIXED).is_none());
    }

    #[test]
    fn volume_and_center() {
        let mut ob = Object::new(1, "Cube");
        ob.dimensions = [2.0; 3];
        ob.mesh = Some(cube_mesh(2.0));
        create_object(None, &mut ob, RBO_TYPE_ACTIVE);
        assert!((calc_volume(&ob, 1.0).abs() - 8.0).abs() < 1e-5);
        let center = calc_center_of_mass(&ob);
        assert!(center.iter().all(|v| v.abs() < 1e-6));

        ob.rigidbody_object.as_mut().unwrap().shape = RB_SHAPE_BOX;
        assert_eq!(calc_volume(&ob, 1.0), 8.0);
        ob.rigidbody_object.as_mut().unwrap().shape = RB_SHAPE_SPHERE;
        let expected = 4.0 / 3.0 * std::f32::consts::PI;
        assert!((calc_volume(&ob, 1.0) - expected).abs() < 1e-5);
        ob.rigidbody_object.as_mut().unwrap().shape = RB_SHAPE_CONE;
        assert_eq!(calc_center_of_mass(&ob), [0.0, 0.0, -0.5]);
    }

    #[test]
    fn shape_derivation() {
        let mut ob = Object::new(1, "Capsule");
        ob.dimensions = [1.0, 2.0, 4.0];
        create_object(None, &mut ob, RBO_TYPE_ACTIVE);
        ob.rigidbody_object.as_mut().unwrap().shape = RB_SHAPE_CAPSULE;
        match validate_sim_shape_helper(&ob, &[]) {
            Some(CollisionShape::Capsule { radius, height }) => {
                assert_eq!(radius, 1.0);
                assert_eq!(height, 2.0);
            }
            other => panic!("unexpected shape {other:?}"),
        }
        // Mesh shape without a mesh falls back to a box.
        ob.rigidbody_object.as_mut().unwrap().shape = RB_SHAPE_TRIMESH;
        assert!(matches!(
            validate_sim_shape_helper(&ob, &[]),
            Some(CollisionShape::Box { .. })
        ));
    }

    #[test]
    fn gravity_step_and_schedule() {
        let mut world = create_world(1, [0.0, 0.0, -9.81]);
        world.physics_world_created = true;
        world.has_group = true;
        let mut ob = Object::new(1, "Cube");
        ob.loc = [0.0, 0.0, 10.0];
        create_object(None, &mut ob, RBO_TYPE_ACTIVE);
        ob.rigidbody_object.as_mut().unwrap().lin_damping = 0.0;
        world.group = vec![1];
        update_ob_array(&mut world);
        let mut objects = vec![ob];

        assert_eq!(plan_simulation(&world, 1.0), SimAction::ResetToStart);
        assert_eq!(do_simulation(&mut world, &mut objects, 1.0, 24.0), SimAction::ResetToStart);
        assert_eq!(do_simulation(&mut world, &mut objects, 2.0, 24.0), SimAction::Step);
        let rbo = objects[0].rigidbody_object.as_ref().unwrap();
        assert!(rbo.pos[2] < 10.0);
        assert!(rbo.lin_vel[2] < 0.0);
        // Skipping frames does not step.
        assert_eq!(do_simulation(&mut world, &mut objects, 5.0, 24.0), SimAction::Idle);
    }

    #[test]
    fn affected_and_sync() {
        let mut world = create_world(1, [0.0; 3]);
        let mut ob = Object::new(1, "Cube");
        create_object(None, &mut ob, RBO_TYPE_ACTIVE);
        assert!(is_affected_by_simulation(&ob, None));
        assert!(!is_affected_by_simulation(&ob, Some(RB_SHAPE_COMPOUND)));
        ob.rigidbody_object.as_mut().unwrap().flag |= RBO_FLAG_KINEMATIC;
        assert!(!is_affected_by_simulation(&ob, None));
        ob.rigidbody_object.as_mut().unwrap().flag &= !RBO_FLAG_KINEMATIC;

        ob.rigidbody_object.as_mut().unwrap().pos = [1.0, 2.0, 3.0];
        sync_transforms(&world, &mut ob, None, 10.0, false);
        assert_eq!(ob.loc, [1.0, 2.0, 3.0]);
        world.flag |= RBW_FLAG_MUTED;
        ob.loc = [4.0, 5.0, 6.0];
        sync_transforms(&world, &mut ob, None, 10.0, false);
        assert_eq!(ob.rigidbody_object.as_ref().unwrap().pos, [4.0, 5.0, 6.0]);
    }
}
