//! Rust mirror of `intern/rigidbody/rb_bullet_api.cpp`
//! (Blender, GPL-2.0-or-later).
//!
//! The original implements the `RBI_api.h` surface on top of Bullet: a
//! dynamics world assembled from Bullet's collision configuration,
//! dispatcher (with the GImpact algorithm registered), Dbvt broadphase
//! with a custom overlap filter, sequential-impulse solver and discrete
//! dynamics world; rigid bodies wrapping `btRigidBody` plus a default
//! motion state; collision shapes wrapping the `bt*Shape` classes;
//! constraints wrapping the `bt*Constraint` classes. Blender-side values
//! are `float` arrays (quaternions in wxyz order); Bullet is compiled
//! with `BT_USE_DOUBLE_PRECISION`, so `btScalar` is a double and every
//! boundary converts.
//!
//! Mirror strategy (rigidbody convention): the bridge logic is real, the
//! Bullet objects are stand-ins. Handles are reference-counted cells, as
//! the C pointers are shared between world, bodies, shapes and
//! constraints. Every function records the Bullet call it stands for, by
//! name, in the owning object's `bullet_calls` log, and keeps the state
//! Bullet would keep (gravity, solver settings, mass/inertia, damping,
//! velocities, transforms, limits, motor settings) so getters and the
//! simulation step behave like the bridge. The step itself is a simple
//! semi-implicit integrator with damping and sleep timers; Bullet's
//! broadphase/narrowphase collision detection, contact and constraint
//! solving, BVH/GImpact internals, convex-hull computation and `.bullet`
//! serialization are the named omissions in `STATUS`.
//!
//! Faithfulness notes, including upstream quirks kept on purpose:
//! - `RB_body_set_linear_damping` passes the *linear* damping as the new
//!   angular damping (an upstream bug); preserved and tested.
//! - `RB_body_set_loc_rot` writes only the motion state, while
//!   `RB_body_get_position`/`get_orientation` read the world transform;
//!   they agree again after a step syncs them.
//! - `RB_shape_new_convex_hull` only writes `*can_embed = false` on
//!   failure; success leaves the caller's preset untouched.
//! - `RB_body_set_mass` asks the shape for its AABB and discards it.
//! - The motor setters touch only the X components, as upstream.
//! - `RB_body_set_type` and `RB_body_get_activation_state` are declared
//!   in the header but have no definition here, exactly as upstream.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const ORIGINAL_PATH: &str = "intern/rigidbody/rb_bullet_api.cpp";
pub const ORIGINAL_LINES: u32 = 1297;
pub const STATUS: &str = "written-partial: Bullet engine internals omitted (broadphase/narrowphase collision, contact/constraint solver, BVH/GImpact internals, btConvexHullComputer, .bullet serialization, exact inertia/sweep); bridge logic over stand-ins, Bullet calls recorded";

/// `btScalar` under `BT_USE_DOUBLE_PRECISION`.
pub type BtScalar = f64;
/// `btVector3`.
pub type BtVector3 = [BtScalar; 3];

fn v3(v: [f32; 3]) -> BtVector3 {
    [v[0] as f64, v[1] as f64, v[2] as f64]
}
fn add(a: BtVector3, b: BtVector3) -> BtVector3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: BtVector3, b: BtVector3) -> BtVector3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: BtVector3, s: f64) -> BtVector3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn mul_components(a: BtVector3, b: BtVector3) -> BtVector3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}
fn dot(a: BtVector3, b: BtVector3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(a: BtVector3) -> f64 {
    dot(a, a).sqrt()
}

/// `copy_v3_btvec3(float vec[3], const btVector3 &btvec)`.
pub fn copy_v3_btvec3(btvec: BtVector3) -> [f32; 3] {
    [btvec[0] as f32, btvec[1] as f32, btvec[2] as f32]
}

/// `btQuaternion`, stored in Bullet's x/y/z/w order. Blender quaternions
/// are w/x/y/z; conversion happens in [`BtQuaternion::from_wxyz`] and
/// [`copy_quat_btquat`], mirroring the bridge's constructor argument
/// shuffling (`btQuaternion(rot[1], rot[2], rot[3], rot[0])`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BtQuaternion {
    pub x: BtScalar,
    pub y: BtScalar,
    pub z: BtScalar,
    pub w: BtScalar,
}

impl BtQuaternion {
    pub const IDENTITY: Self = BtQuaternion {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// Blender wxyz array to Bullet quaternion.
    pub fn from_wxyz(quat: [f32; 4]) -> Self {
        BtQuaternion {
            x: quat[1] as f64,
            y: quat[2] as f64,
            z: quat[3] as f64,
            w: quat[0] as f64,
        }
    }

    pub fn normalized(self) -> Self {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if len == 0.0 {
            return Self::IDENTITY;
        }
        BtQuaternion {
            x: self.x / len,
            y: self.y / len,
            z: self.z / len,
            w: self.w / len,
        }
    }

    pub fn inverse(self) -> Self {
        let n = self.normalized();
        BtQuaternion {
            x: -n.x,
            y: -n.y,
            z: -n.z,
            w: n.w,
        }
    }

    /// Hamilton product, `self * other` (apply `other`, then `self`).
    pub fn mul(self, other: BtQuaternion) -> BtQuaternion {
        BtQuaternion {
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
        }
        .normalized()
    }

    pub fn rotate(self, vec: BtVector3) -> BtVector3 {
        let q = self.normalized();
        let u = [q.x, q.y, q.z];
        // v' = v + 2 * cross(u, cross(u, v) + w * v)
        let inner = add(cross(u, vec), scale(vec, q.w));
        add(vec, scale(cross(u, inner), 2.0))
    }
}

fn cross(a: BtVector3, b: BtVector3) -> BtVector3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `copy_quat_btquat(float quat[4], const btQuaternion &btquat)` — writes
/// w first, Blender order.
pub fn copy_quat_btquat(btquat: BtQuaternion) -> [f32; 4] {
    [
        btquat.w as f32,
        btquat.x as f32,
        btquat.y as f32,
        btquat.z as f32,
    ]
}

/// `btTransform`: rotation plus origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BtTransform {
    pub origin: BtVector3,
    pub rotation: BtQuaternion,
}

impl BtTransform {
    pub fn identity() -> Self {
        BtTransform {
            origin: [0.0; 3],
            rotation: BtQuaternion::IDENTITY,
        }
    }

    /// `setIdentity(); setOrigin(loc); setRotation(btQuaternion(...))` as
    /// the bridge builds transforms from Blender loc/rot pairs.
    pub fn from_loc_rot(loc: [f32; 3], rot: [f32; 4]) -> Self {
        BtTransform {
            origin: v3(loc),
            rotation: BtQuaternion::from_wxyz(rot).normalized(),
        }
    }

    pub fn inverse(self) -> Self {
        let rotation = self.rotation.inverse();
        BtTransform {
            origin: rotation.rotate(scale(self.origin, -1.0)),
            rotation,
        }
    }

    /// `a * b`: apply `b`, then `a`.
    pub fn mul_transform(self, other: BtTransform) -> BtTransform {
        BtTransform {
            origin: add(self.origin, self.rotation.rotate(other.origin)),
            rotation: self.rotation.mul(other.rotation),
        }
    }

    /// `transform * point`.
    pub fn mul_point(self, point: BtVector3) -> BtVector3 {
        add(self.origin, self.rotation.rotate(point))
    }

    /// `getOpenGLMatrix`: column-major 4x4, `m[column][row]`.
    pub fn open_gl_matrix(self) -> [[f32; 4]; 4] {
        let (x, y, z, w) = (
            self.rotation.x,
            self.rotation.y,
            self.rotation.z,
            self.rotation.w,
        );
        let r = [
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y + z * w),
                2.0 * (x * z - y * w),
            ],
            [
                2.0 * (x * y - z * w),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z + x * w),
            ],
            [
                2.0 * (x * z + y * w),
                2.0 * (y * z - x * w),
                1.0 - 2.0 * (x * x + y * y),
            ],
        ];
        let mut m = [[0.0f32; 4]; 4];
        for col in 0..3 {
            for row in 0..3 {
                m[col][row] = r[col][row] as f32;
            }
        }
        m[3] = [
            self.origin[0] as f32,
            self.origin[1] as f32,
            self.origin[2] as f32,
            1.0,
        ];
        m
    }
}

// Bullet activation states (`btCollisionObject`).
pub const ACTIVE_TAG: i32 = 1;
pub const ISLAND_SLEEPING: i32 = 2;
pub const WANTS_DEACTIVATION: i32 = 3;
pub const DISABLE_DEACTIVATION: i32 = 4;
pub const DISABLE_SIMULATION: i32 = 5;
/// `btCollisionObject::CF_KINEMATIC_OBJECT`.
pub const CF_KINEMATIC_OBJECT: i32 = 2;
/// `btCollisionObject::CF_STATIC_OBJECT`.
pub const CF_STATIC_OBJECT: i32 = 1;

/// Shape proxy types the bridge branches on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeProxyType {
    Box,
    Sphere,
    Capsule,
    Cone,
    Cylinder,
    ConvexHull,
    /// `SCALED_TRIANGLE_MESH_SHAPE_PROXYTYPE`
    ScaledTriangleMesh,
    /// `GIMPACT_SHAPE_PROXYTYPE`
    GImpact,
    Compound,
}

/// What kind of Bullet shape a stand-in holds, with its parameters.
#[derive(Debug, Clone)]
pub enum ShapeKind {
    /// `btBoxShape(btVector3(x, y, z))` — half extents.
    Box { half_extents: BtVector3 },
    /// `btSphereShape(radius)`
    Sphere { radius: BtScalar },
    /// `btCapsuleShapeZ(radius, height)` — height of the cylinder section.
    CapsuleZ { radius: BtScalar, height: BtScalar },
    /// `btConeShapeZ(radius, height)`
    ConeZ { radius: BtScalar, height: BtScalar },
    /// `btCylinderShapeZ(btVector3(radius, radius, height))` — the
    /// bridge passes `height` straight through as the Z half extent.
    CylinderZ { radius: BtScalar, height: BtScalar },
    /// `btConvexHullShape` over the computed hull vertices.
    ConvexHull { vertices: Vec<BtVector3> },
    /// `btScaledBvhTriangleMeshShape(btBvhTriangleMeshShape(...), (1,1,1))`
    ScaledTrimesh,
    /// `btGImpactMeshShape`
    GImpactMesh,
    /// `btCompoundShape` with `(child transform, child shape)` pairs; the
    /// original keeps the child wrappers in a realloc'd array purely so
    /// they can be deleted with the parent.
    Compound {
        children: Vec<(BtTransform, RbCollisionShape)>,
    },
}

impl ShapeKind {
    pub fn proxy_type(&self) -> ShapeProxyType {
        match self {
            ShapeKind::Box { .. } => ShapeProxyType::Box,
            ShapeKind::Sphere { .. } => ShapeProxyType::Sphere,
            ShapeKind::CapsuleZ { .. } => ShapeProxyType::Capsule,
            ShapeKind::ConeZ { .. } => ShapeProxyType::Cone,
            ShapeKind::CylinderZ { .. } => ShapeProxyType::Cylinder,
            ShapeKind::ConvexHull { .. } => ShapeProxyType::ConvexHull,
            ShapeKind::ScaledTrimesh => ShapeProxyType::ScaledTriangleMesh,
            ShapeKind::GImpactMesh => ShapeProxyType::GImpact,
            ShapeKind::Compound { .. } => ShapeProxyType::Compound,
        }
    }

    /// `btCollisionShape::isConvex()`.
    pub fn is_convex(&self) -> bool {
        !matches!(
            self,
            ShapeKind::ScaledTrimesh | ShapeKind::GImpactMesh | ShapeKind::Compound { .. }
        )
    }
}

/// `rbVert`: one mesh vertex in Bullet scalar precision.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RbVert {
    pub x: BtScalar,
    pub y: BtScalar,
    pub z: BtScalar,
}

/// `rbTri`: one triangle's vertex indices.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RbTri {
    pub v0: i32,
    pub v1: i32,
    pub v2: i32,
}

#[derive(Debug)]
struct MeshInner {
    vertices: Vec<RbVert>,
    triangles: Vec<RbTri>,
    /// `btTriangleIndexVertexArray *index_array`, built by
    /// `RB_trimesh_finish`; `None` until then.
    index_array_built: bool,
    bullet_calls: Vec<String>,
}

/// `rbMeshData` handle. Shared between the shape that owns it and the
/// caller filling it, like the C pointer.
#[derive(Debug, Clone)]
pub struct RbMeshData(Rc<RefCell<MeshInner>>);

impl RbMeshData {
    pub fn num_vertices(&self) -> i32 {
        self.0.borrow().vertices.len() as i32
    }
    pub fn num_triangles(&self) -> i32 {
        self.0.borrow().triangles.len() as i32
    }
    pub fn vertex(&self, index: usize) -> RbVert {
        self.0.borrow().vertices[index]
    }
    pub fn triangle(&self, index: usize) -> RbTri {
        self.0.borrow().triangles[index]
    }
    pub fn index_array_built(&self) -> bool {
        self.0.borrow().index_array_built
    }
    pub fn bullet_calls(&self) -> Vec<String> {
        self.0.borrow().bullet_calls.clone()
    }
    fn bounds(&self) -> (BtVector3, BtVector3) {
        let inner = self.0.borrow();
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for vert in &inner.vertices {
            for (axis, value) in [vert.x, vert.y, vert.z].into_iter().enumerate() {
                min[axis] = min[axis].min(value);
                max[axis] = max[axis].max(value);
            }
        }
        if inner.vertices.is_empty() {
            ([0.0; 3], [0.0; 3])
        } else {
            (min, max)
        }
    }
}

#[derive(Debug)]
struct ShapeInner {
    kind: ShapeKind,
    /// `btCollisionShape` margin; Bullet's convex default is 0.04.
    margin: BtScalar,
    local_scaling: BtVector3,
    /// Owned mesh data for trimesh/GImpact shapes (`rbCollisionShape::mesh`).
    mesh: Option<RbMeshData>,
    bullet_calls: Vec<String>,
    deleted: bool,
}

/// `rbCollisionShape` handle (`btCollisionShape *cshape` plus owned mesh
/// and compound children).
#[derive(Debug, Clone)]
pub struct RbCollisionShape(Rc<RefCell<ShapeInner>>);

impl RbCollisionShape {
    fn new(kind: ShapeKind, mesh: Option<RbMeshData>, creation_call: String) -> Self {
        RbCollisionShape(Rc::new(RefCell::new(ShapeInner {
            kind,
            margin: 0.04,
            local_scaling: [1.0; 3],
            mesh,
            bullet_calls: vec![creation_call],
            deleted: false,
        })))
    }

    pub fn proxy_type(&self) -> ShapeProxyType {
        self.0.borrow().kind.proxy_type()
    }
    pub fn is_convex(&self) -> bool {
        self.0.borrow().kind.is_convex()
    }
    pub fn bullet_calls(&self) -> Vec<String> {
        self.0.borrow().bullet_calls.clone()
    }
    pub fn compound_child_count(&self) -> usize {
        match &self.0.borrow().kind {
            ShapeKind::Compound { children } => children.len(),
            _ => 0,
        }
    }
    fn record(&self, call: String) {
        self.0.borrow_mut().bullet_calls.push(call);
    }

    /// Unscaled half extents of the shape around its own origin.
    fn half_extents(&self) -> BtVector3 {
        let inner = self.0.borrow();
        match &inner.kind {
            ShapeKind::Box { half_extents } => *half_extents,
            ShapeKind::Sphere { radius } => [*radius; 3],
            ShapeKind::CapsuleZ { radius, height } => {
                [*radius, *radius, height / 2.0 + radius]
            }
            ShapeKind::ConeZ { radius, height } => [*radius, *radius, height / 2.0],
            ShapeKind::CylinderZ { radius, height } => [*radius, *radius, *height],
            ShapeKind::ConvexHull { vertices } => {
                let mut he = [0.0f64; 3];
                for vert in vertices {
                    for axis in 0..3 {
                        he[axis] = he[axis].max(vert[axis].abs());
                    }
                }
                he
            }
            ShapeKind::ScaledTrimesh | ShapeKind::GImpactMesh => match &inner.mesh {
                Some(mesh) => {
                    let (min, max) = mesh.bounds();
                    scale(sub(max, min), 0.5)
                }
                None => [0.0; 3],
            },
            ShapeKind::Compound { children } => {
                let mut he = [0.0f64; 3];
                for (transform, child) in children {
                    let child_he = child.half_extents();
                    for axis in 0..3 {
                        he[axis] = he[axis].max(transform.origin[axis].abs() + child_he[axis]);
                    }
                }
                he
            }
        }
    }

    /// `calculateLocalInertia(mass, localInertia)` stand-in: exact solid
    /// formulas for box/sphere/cylinder, close approximations for the
    /// rest (see `STATUS`).
    fn calculate_local_inertia(&self, mass: f64) -> BtVector3 {
        let inner = self.0.borrow();
        let inertia = match &inner.kind {
            ShapeKind::Box { half_extents: he } => [
                mass / 3.0 * (he[1] * he[1] + he[2] * he[2]),
                mass / 3.0 * (he[0] * he[0] + he[2] * he[2]),
                mass / 3.0 * (he[0] * he[0] + he[1] * he[1]),
            ],
            ShapeKind::Sphere { radius } => [0.4 * mass * radius * radius; 3],
            ShapeKind::CylinderZ { radius, height } => {
                let full = 2.0 * height;
                let side = mass / 12.0 * (3.0 * radius * radius + full * full);
                [side, side, 0.5 * mass * radius * radius]
            }
            ShapeKind::CapsuleZ { radius, height } => {
                let full = height + 2.0 * radius;
                let side = mass / 12.0 * (3.0 * radius * radius + full * full);
                [side, side, 0.5 * mass * radius * radius]
            }
            ShapeKind::ConeZ { radius, height } => {
                let side = 0.15 * mass * (radius * radius + height * height / 4.0);
                [side, side, 0.3 * mass * radius * radius]
            }
            _ => {
                drop(inner);
                let he = self.half_extents();
                return [
                    mass / 3.0 * (he[1] * he[1] + he[2] * he[2]),
                    mass / 3.0 * (he[0] * he[0] + he[2] * he[2]),
                    mass / 3.0 * (he[0] * he[0] + he[1] * he[1]),
                ];
            }
        };
        inertia
    }

    /// `getAabb(transform, min, max)` stand-in (axis-aligned bound of the
    /// scaled half extents, rotated by the transform).
    fn aabb(&self, transform: BtTransform) -> (BtVector3, BtVector3) {
        let scaling = self.0.borrow().local_scaling;
        let he = mul_components(self.half_extents(), scaling);
        let mut rotated = [0.0f64; 3];
        for axis in 0..3 {
            let mut corner = [0.0; 3];
            corner[axis] = he[axis];
            let r = transform.rotation.rotate(corner);
            for i in 0..3 {
                rotated[i] += r[i].abs();
            }
        }
        (
            sub(transform.origin, rotated),
            add(transform.origin, rotated),
        )
    }
}

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);
fn next_id() -> usize {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug)]
struct BodyInner {
    id: usize,
    shape: RbCollisionShape,
    /// `rbRigidBody::col_groups`, set when added to a world.
    col_groups: i32,
    inv_mass: BtScalar,
    local_inertia: BtVector3,
    friction: BtScalar,
    restitution: BtScalar,
    linear_damping: BtScalar,
    angular_damping: BtScalar,
    linear_sleeping_threshold: BtScalar,
    angular_sleeping_threshold: BtScalar,
    linear_velocity: BtVector3,
    angular_velocity: BtVector3,
    linear_factor: BtVector3,
    angular_factor: BtVector3,
    collision_flags: i32,
    activation_state: i32,
    /// `btRigidBody::getWorldTransform()`.
    world_transform: BtTransform,
    /// `btDefaultMotionState` transform; what `get_transform_matrix`
    /// reads and `set_loc_rot` writes.
    motion_state_transform: BtTransform,
    /// Accumulated `applyCentralForce` total, cleared after each step.
    central_force: BtVector3,
    /// Constraint ids registered on this body (`getConstraintRef` list).
    constraint_refs: Vec<usize>,
    deactivation_time: f64,
    bullet_calls: Vec<String>,
    deleted: bool,
}

/// `rbRigidBody` handle (`btRigidBody *body` plus collision groups). The
/// body is its own user pointer in Bullet, which is how the filter
/// callback finds `col_groups` from a broadphase proxy.
#[derive(Debug, Clone)]
pub struct RbRigidBody(Rc<RefCell<BodyInner>>);

impl RbRigidBody {
    pub fn id(&self) -> usize {
        self.0.borrow().id
    }
    pub fn col_groups(&self) -> i32 {
        self.0.borrow().col_groups
    }
    pub fn bullet_calls(&self) -> Vec<String> {
        self.0.borrow().bullet_calls.clone()
    }
    pub fn constraint_ref_count(&self) -> usize {
        self.0.borrow().constraint_refs.len()
    }
    fn record(&self, call: String) {
        self.0.borrow_mut().bullet_calls.push(call);
    }
}

/// `btBroadphaseProxy` as the filter callback sees it.
#[derive(Debug, Clone)]
pub struct BtBroadphaseProxy {
    pub collision_filter_group: i32,
    pub collision_filter_mask: i32,
    /// `m_clientObject`, whose user pointer is the `rbRigidBody`.
    pub body: RbRigidBody,
}

/// `rbFilterCallback : btOverlapFilterCallback`.
#[derive(Debug, Default)]
pub struct RbFilterCallback;

impl RbFilterCallback {
    /// `needBroadphaseCollision`: Bullet's group/mask test in both
    /// directions, and additionally the bodies' Blender collision groups
    /// must overlap.
    pub fn need_broadphase_collision(
        &self,
        proxy0: &BtBroadphaseProxy,
        proxy1: &BtBroadphaseProxy,
    ) -> bool {
        let mut collides =
            (proxy0.collision_filter_group & proxy1.collision_filter_mask) != 0;
        collides = collides
            && (proxy1.collision_filter_group & proxy0.collision_filter_mask) != 0;
        collides = collides && (proxy0.body.col_groups() & proxy1.body.col_groups()) != 0;
        collides
    }
}

/// Constraint kinds, named by their Bullet classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintKind {
    /// `btPoint2PointConstraint`
    Point,
    /// `btFixedConstraint`
    Fixed,
    /// `btHingeConstraint`
    Hinge,
    /// `btSliderConstraint`
    Slider,
    /// `btSliderConstraint` with the angular limit unlocked (piston).
    Piston,
    /// `btGeneric6DofConstraint`
    SixDof,
    /// `btGeneric6DofSpringConstraint`
    SixDofSpring,
    /// `btGeneric6DofSpring2Constraint`
    SixDofSpring2,
    /// `btGeneric6DofConstraint` set up as a motor.
    Motor,
}

impl ConstraintKind {
    pub fn bullet_class(&self) -> &'static str {
        match self {
            ConstraintKind::Point => "btPoint2PointConstraint",
            ConstraintKind::Fixed => "btFixedConstraint",
            ConstraintKind::Hinge => "btHingeConstraint",
            ConstraintKind::Slider | ConstraintKind::Piston => "btSliderConstraint",
            ConstraintKind::SixDof | ConstraintKind::Motor => "btGeneric6DofConstraint",
            ConstraintKind::SixDofSpring => "btGeneric6DofSpringConstraint",
            ConstraintKind::SixDofSpring2 => "btGeneric6DofSpring2Constraint",
        }
    }
}

#[derive(Debug)]
struct ConstraintInner {
    id: usize,
    kind: ConstraintKind,
    body_a: RbRigidBody,
    body_b: RbRigidBody,
    /// Local frames (`transform1`/`transform2`); for point constraints
    /// only the origins (local pivots) are meaningful.
    frame_a: BtTransform,
    frame_b: BtTransform,
    enabled: bool,
    /// Hinge `(lower, upper, softness, bias_factor, relaxation_factor)`.
    hinge_limit: (f64, f64, f64, f64, f64),
    slider_lin_limit: (f64, f64),
    slider_ang_limit: (f64, f64),
    /// Per-axis `(lower, upper)` for the 6dof family, `RB_LIMIT_*` order.
    dof_limits: [(f64, f64); 6],
    stiffness: [f64; 6],
    damping: [f64; 6],
    spring_enabled: [bool; 6],
    /// Frames captured by `setEquilibriumPoint`, when called.
    equilibrium: Option<(BtTransform, BtTransform)>,
    motor_enable_lin: i32,
    motor_enable_ang: i32,
    motor_max_impulse_lin: f64,
    motor_max_impulse_ang: f64,
    motor_target_velocity_lin: f64,
    motor_target_velocity_ang: f64,
    /// Translational limit motor upper limit (motor constructor opens it).
    translational_upper_limit: BtVector3,
    override_solver_iterations: i32,
    breaking_threshold: f64,
    bullet_calls: Vec<String>,
    deleted: bool,
}

/// `rbConstraint` handle: in C the `btTypedConstraint *` itself,
/// reinterpreted at every use.
#[derive(Debug, Clone)]
pub struct RbConstraint(Rc<RefCell<ConstraintInner>>);

impl RbConstraint {
    pub fn id(&self) -> usize {
        self.0.borrow().id
    }
    pub fn kind(&self) -> ConstraintKind {
        self.0.borrow().kind
    }
    pub fn bullet_calls(&self) -> Vec<String> {
        self.0.borrow().bullet_calls.clone()
    }
    fn record(&self, call: String) {
        self.0.borrow_mut().bullet_calls.push(call);
    }
}

/// `rbDynamicsWorld`: the assembled Bullet world and its owned parts.
#[derive(Debug)]
pub struct RbDynamicsWorld {
    gravity: BtVector3,
    /// `btContactSolverInfo::m_numIterations` (Bullet default 10).
    solver_iterations: i32,
    /// `btContactSolverInfo::m_splitImpulse`.
    split_impulse: i32,
    bodies: Vec<RbRigidBody>,
    constraints: Vec<RbConstraint>,
    filter_callback: RbFilterCallback,
    /// Construction order of the owned Bullet objects.
    components: Vec<&'static str>,
    bullet_calls: Vec<String>,
}

impl RbDynamicsWorld {
    pub fn bullet_calls(&self) -> Vec<String> {
        self.bullet_calls.clone()
    }
    pub fn body_count(&self) -> usize {
        self.bodies.len()
    }
    pub fn constraint_count(&self) -> usize {
        self.constraints.len()
    }
    pub fn solver_iterations(&self) -> i32 {
        self.solver_iterations
    }
    pub fn split_impulse(&self) -> i32 {
        self.split_impulse
    }
    fn record(&mut self, call: String) {
        self.bullet_calls.push(call);
    }
}

/* ********************************** */
/* Dynamics World Methods             */

/// `RB_dworld_new`: assemble collision configuration, dispatcher (with
/// GImpact registered), Dbvt broadphase with the overlap filter,
/// sequential-impulse solver and discrete dynamics world, then set
/// gravity through the same setter callers use.
pub fn rb_dworld_new(gravity: [f32; 3]) -> RbDynamicsWorld {
    let mut world = RbDynamicsWorld {
        gravity: [0.0; 3],
        solver_iterations: 10,
        split_impulse: 0,
        bodies: Vec::new(),
        constraints: Vec::new(),
        filter_callback: RbFilterCallback,
        components: vec![
            "btDefaultCollisionConfiguration",
            "btCollisionDispatcher",
            "btDbvtBroadphase",
            "rbFilterCallback",
            "btSequentialImpulseConstraintSolver",
            "btDiscreteDynamicsWorld",
        ],
        bullet_calls: vec![
            "new btDefaultCollisionConfiguration()".to_string(),
            "new btCollisionDispatcher(collisionConfiguration)".to_string(),
            "btGImpactCollisionAlgorithm::registerAlgorithm(dispatcher)".to_string(),
            "new btDbvtBroadphase()".to_string(),
            "new rbFilterCallback()".to_string(),
            "pairCache->getOverlappingPairCache()->setOverlapFilterCallback(filterCallback)"
                .to_string(),
            "new btSequentialImpulseConstraintSolver()".to_string(),
            "new btDiscreteDynamicsWorld(dispatcher, pairCache, constraintSolver, \
             collisionConfiguration)"
                .to_string(),
        ],
    };
    rb_dworld_set_gravity(&mut world, gravity);
    world
}

/// `RB_dworld_delete`: Bullet wants its parts freed in this exact order.
/// Returns the recorded deletion sequence (the C function returns void).
pub fn rb_dworld_delete(world: RbDynamicsWorld) -> Vec<String> {
    let _ = &world.components;
    vec![
        "delete dynamicsWorld".to_string(),
        "delete constraintSolver".to_string(),
        "delete pairCache".to_string(),
        "delete dispatcher".to_string(),
        "delete collisionConfiguration".to_string(),
        "delete filterCallback".to_string(),
        "delete world".to_string(),
    ]
}

/// `RB_dworld_get_gravity`
pub fn rb_dworld_get_gravity(world: &RbDynamicsWorld) -> [f32; 3] {
    copy_v3_btvec3(world.gravity)
}

/// `RB_dworld_set_gravity`
pub fn rb_dworld_set_gravity(world: &mut RbDynamicsWorld, gravity: [f32; 3]) {
    world.record(format!(
        "btDiscreteDynamicsWorld::setGravity(btVector3({}, {}, {}))",
        gravity[0], gravity[1], gravity[2]
    ));
    world.gravity = v3(gravity);
}

/// `RB_dworld_set_solver_iterations` — writes `m_numIterations` of the
/// world's `btContactSolverInfo`.
pub fn rb_dworld_set_solver_iterations(world: &mut RbDynamicsWorld, num_solver_iterations: i32) {
    world.record(format!(
        "btContactSolverInfo::m_numIterations = {num_solver_iterations}"
    ));
    world.solver_iterations = num_solver_iterations;
}

/// `RB_dworld_set_split_impulse` — writes `m_splitImpulse`.
pub fn rb_dworld_set_split_impulse(world: &mut RbDynamicsWorld, split_impulse: i32) {
    world.record(format!("btContactSolverInfo::m_splitImpulse = {split_impulse}"));
    world.split_impulse = split_impulse;
}

/// `RB_dworld_step_simulation`. The Bullet call is recorded; the stand-in
/// then integrates dynamic, awake bodies with gravity and accumulated
/// central forces, applies damping and axis factors, advances sleep
/// timers, syncs motion states from world transforms (kinematic bodies
/// the other way round) and clears forces, as Bullet does after a step.
/// Collision response and constraint solving are omitted (see `STATUS`).
pub fn rb_dworld_step_simulation(
    world: &mut RbDynamicsWorld,
    time_step: f32,
    max_sub_steps: i32,
    time_sub_step: f32,
) {
    world.record(format!(
        "btDiscreteDynamicsWorld::stepSimulation({time_step}, {max_sub_steps}, {time_sub_step})"
    ));
    let (sub_steps, dt) = if max_sub_steps > 0 && time_sub_step > 0.0 {
        let wanted = (time_step / time_sub_step).round().max(1.0) as i32;
        (wanted.min(max_sub_steps), time_sub_step as f64)
    } else {
        (1, time_step as f64)
    };
    let gravity = world.gravity;
    for _ in 0..sub_steps {
        for body in &world.bodies {
            let mut inner = body.0.borrow_mut();
            if inner.deleted {
                continue;
            }
            if inner.collision_flags & CF_KINEMATIC_OBJECT != 0 {
                inner.world_transform = inner.motion_state_transform;
                continue;
            }
            if inner.inv_mass == 0.0
                || inner.activation_state == ISLAND_SLEEPING
                || inner.activation_state == DISABLE_SIMULATION
            {
                continue;
            }
            let acceleration = add(gravity, scale(inner.central_force, inner.inv_mass));
            inner.linear_velocity = add(inner.linear_velocity, scale(acceleration, dt));
            let lin_keep = (1.0 - inner.linear_damping).powf(dt);
            inner.linear_velocity = scale(inner.linear_velocity, lin_keep);
            let velocity = mul_components(inner.linear_velocity, inner.linear_factor);
            inner.world_transform.origin = add(inner.world_transform.origin, scale(velocity, dt));

            let ang_keep = (1.0 - inner.angular_damping).powf(dt);
            inner.angular_velocity = scale(inner.angular_velocity, ang_keep);
            let omega = mul_components(inner.angular_velocity, inner.angular_factor);
            if length(omega) > 0.0 {
                let spin = BtQuaternion {
                    x: omega[0] * 0.5 * dt,
                    y: omega[1] * 0.5 * dt,
                    z: omega[2] * 0.5 * dt,
                    w: 0.0,
                };
                let q = inner.world_transform.rotation;
                let dq = BtQuaternion {
                    x: spin.w * q.x + spin.x * q.w + spin.y * q.z - spin.z * q.y,
                    y: spin.w * q.y - spin.x * q.z + spin.y * q.w + spin.z * q.x,
                    z: spin.w * q.z + spin.x * q.y - spin.y * q.x + spin.z * q.w,
                    w: spin.w * q.w - spin.x * q.x - spin.y * q.y - spin.z * q.z,
                };
                inner.world_transform.rotation = BtQuaternion {
                    x: q.x + dq.x,
                    y: q.y + dq.y,
                    z: q.z + dq.z,
                    w: q.w + dq.w,
                }
                .normalized();
            }

            // Sleep: below both thresholds long enough, and deactivation
            // not disabled, the island sleeps.
            if inner.activation_state != DISABLE_DEACTIVATION
                && length(inner.linear_velocity) < inner.linear_sleeping_threshold
                && length(inner.angular_velocity) < inner.angular_sleeping_threshold
            {
                inner.deactivation_time += dt;
                if inner.deactivation_time > 2.0 {
                    inner.activation_state = ISLAND_SLEEPING;
                    inner.linear_velocity = [0.0; 3];
                    inner.angular_velocity = [0.0; 3];
                }
            } else {
                inner.deactivation_time = 0.0;
            }
        }
    }
    for body in &world.bodies {
        let mut inner = body.0.borrow_mut();
        if inner.collision_flags & CF_KINEMATIC_OBJECT == 0 {
            inner.motion_state_transform = inner.world_transform;
        }
        inner.central_force = [0.0; 3];
    }
}

/// `RB_dworld_export`: serialize into a 5 MiB `btDefaultSerializer` buffer
/// and write it to `filename`, reporting failures on stderr. The stand-in
/// writes a text summary instead of the `.bullet` binary (see `STATUS`)
/// and returns whether the write succeeded.
pub fn rb_dworld_export(world: &mut RbDynamicsWorld, filename: &str) -> bool {
    const MAX_SERIALIZE_BUFFER_SIZE: usize = 1024 * 1024 * 5;
    world.record(format!(
        "new btDefaultSerializer({MAX_SERIALIZE_BUFFER_SIZE}); \
         btDiscreteDynamicsWorld::serialize(serializer)"
    ));
    let summary = format!(
        "bullet-stand-in export: {} bodies, {} constraints, gravity {:?}\n",
        world.bodies.len(),
        world.constraints.len(),
        world.gravity
    );
    match std::fs::write(filename, summary) {
        Ok(()) => true,
        Err(error) => {
            eprintln!("RB_dworld_export: {error}");
            false
        }
    }
}

/* ********************************** */
/* Rigid Body Methods                 */

/// `RB_dworld_add_body`: remember the collision groups on the wrapper
/// (the filter callback reads them through the user pointer), then add
/// the Bullet body to the world.
pub fn rb_dworld_add_body(world: &mut RbDynamicsWorld, object: &RbRigidBody, col_groups: i32) {
    object.0.borrow_mut().col_groups = col_groups;
    world.record("btDiscreteDynamicsWorld::addRigidBody(body)".to_string());
    if !world.bodies.iter().any(|b| b.id() == object.id()) {
        world.bodies.push(object.clone());
    }
}

/// `RB_dworld_remove_body`
pub fn rb_dworld_remove_body(world: &mut RbDynamicsWorld, object: &RbRigidBody) {
    world.record("btDiscreteDynamicsWorld::removeRigidBody(body)".to_string());
    world.bodies.retain(|b| b.id() != object.id());
}

/// Result of [`rb_world_convex_sweep_test`] (the C out-parameters).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SweepResult {
    pub location: [f32; 3],
    pub hitpoint: [f32; 3],
    pub normal: [f32; 3],
    /// 1 = hit, 0 = no hit, -2 = shape is not convex.
    pub hit: i32,
}

/// `RB_world_convex_sweep_test`: sweep the body's convex shape from
/// `loc_start` to `loc_end` at its current rotation. Non-convex shapes
/// report `hit = -2`. The stand-in sweeps against the other bodies'
/// AABBs expanded by the swept shape's half extents (Bullet sweeps the
/// exact convex shape; see `STATUS`).
pub fn rb_world_convex_sweep_test(
    world: &mut RbDynamicsWorld,
    object: &RbRigidBody,
    loc_start: [f32; 3],
    loc_end: [f32; 3],
) -> SweepResult {
    let (shape, rotation) = {
        let inner = object.0.borrow();
        (inner.shape.clone(), inner.world_transform.rotation)
    };
    if !shape.is_convex() {
        return SweepResult {
            location: [0.0; 3],
            hitpoint: [0.0; 3],
            normal: [0.0; 3],
            hit: -2,
        };
    }
    world.record(
        "btCollisionWorld::ClosestConvexResultCallback; \
         btDiscreteDynamicsWorld::convexSweepTest(shape, rayFromTrans, rayToTrans, result, 0)"
            .to_string(),
    );
    let _ = rotation; // stand-in AABB sweep keeps the body's rotation implicit
    let start = v3(loc_start);
    let end = v3(loc_end);
    let delta = sub(end, start);
    let swept_he = shape.half_extents();
    let mut best: Option<(f64, BtVector3)> = None;
    for other in &world.bodies {
        if other.id() == object.id() {
            continue;
        }
        let (other_shape, other_transform) = {
            let inner = other.0.borrow();
            (inner.shape.clone(), inner.world_transform)
        };
        let (mut min, mut max) = other_shape.aabb(other_transform);
        for axis in 0..3 {
            min[axis] -= swept_he[axis];
            max[axis] += swept_he[axis];
        }
        // Slab test of the segment against the expanded box.
        let mut t_min = 0.0f64;
        let mut t_max = 1.0f64;
        let mut hit_normal = [0.0; 3];
        let mut missed = false;
        for axis in 0..3 {
            if delta[axis].abs() < f64::EPSILON {
                if start[axis] < min[axis] || start[axis] > max[axis] {
                    missed = true;
                    break;
                }
                continue;
            }
            let inv = 1.0 / delta[axis];
            let mut t1 = (min[axis] - start[axis]) * inv;
            let mut t2 = (max[axis] - start[axis]) * inv;
            let mut sign = -1.0;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
                sign = 1.0;
            }
            if t1 > t_min {
                t_min = t1;
                hit_normal = [0.0; 3];
                hit_normal[axis] = sign;
            }
            t_max = t_max.min(t2);
            if t_min > t_max {
                missed = true;
                break;
            }
        }
        if !missed && best.map(|(t, _)| t_min < t).unwrap_or(true) {
            best = Some((t_min, hit_normal));
        }
    }
    match best {
        Some((fraction, normal)) => {
            let location = add(start, scale(delta, fraction));
            SweepResult {
                location: copy_v3_btvec3(location),
                hitpoint: copy_v3_btvec3(location),
                normal: copy_v3_btvec3(normal),
                hit: 1,
            }
        }
        None => SweepResult {
            location: [0.0; 3],
            hitpoint: [0.0; 3],
            normal: [0.0; 3],
            hit: 0,
        },
    }
}

/// `RB_body_new`: motion state at `loc`/`rot`, construction info with
/// mass 1.0, body created and given itself as user pointer.
pub fn rb_body_new(shape: &RbCollisionShape, loc: [f32; 3], rot: [f32; 4]) -> RbRigidBody {
    let transform = BtTransform::from_loc_rot(loc, rot);
    RbRigidBody(Rc::new(RefCell::new(BodyInner {
        id: next_id(),
        shape: shape.clone(),
        col_groups: 0,
        inv_mass: 1.0,
        local_inertia: shape.calculate_local_inertia(1.0),
        friction: 0.5,
        restitution: 0.0,
        linear_damping: 0.0,
        angular_damping: 0.0,
        linear_sleeping_threshold: 0.8,
        angular_sleeping_threshold: 1.0,
        linear_velocity: [0.0; 3],
        angular_velocity: [0.0; 3],
        linear_factor: [1.0; 3],
        angular_factor: [1.0; 3],
        collision_flags: 0,
        activation_state: ACTIVE_TAG,
        world_transform: transform,
        motion_state_transform: transform,
        central_force: [0.0; 3],
        constraint_refs: Vec::new(),
        deactivation_time: 0.0,
        bullet_calls: vec![
            "new btDefaultMotionState(trans)".to_string(),
            "btRigidBody::btRigidBodyConstructionInfo(1.0, motionState, shape)".to_string(),
            "new btRigidBody(rbInfo)".to_string(),
            "btRigidBody::setUserPointer(object)".to_string(),
        ],
        deleted: false,
    })))
}

/// `RB_body_delete`: delete the motion state, manually drop every
/// constraint reference (the world is usually rebuilt wholesale), then
/// the body and wrapper. The collision shape is freed elsewhere.
/// Returns the recorded deletion sequence.
pub fn rb_body_delete(object: &RbRigidBody) -> Vec<String> {
    let mut log = vec!["delete motionState".to_string()];
    let mut inner = object.0.borrow_mut();
    for _ in inner.constraint_refs.drain(..) {
        log.push("btRigidBody::removeConstraintRef(constraint)".to_string());
    }
    log.push("delete body".to_string());
    log.push("delete object".to_string());
    inner.deleted = true;
    inner.bullet_calls.extend(log.iter().cloned());
    log
}

/// `RB_body_set_collision_shape`: swap the shape, then recalculate
/// inertia by re-applying the current mass.
pub fn rb_body_set_collision_shape(object: &RbRigidBody, shape: &RbCollisionShape) {
    object.record("btRigidBody::setCollisionShape(shape)".to_string());
    object.0.borrow_mut().shape = shape.clone();
    let mass = rb_body_get_mass(object);
    rb_body_set_mass(object, mass);
}

/// `RB_body_get_mass`: reciprocal of the inverse mass; 0 stays 0.
pub fn rb_body_get_mass(object: &RbRigidBody) -> f32 {
    let inv_mass = object.0.borrow().inv_mass;
    if inv_mass != 0.0 {
        (1.0 / inv_mass) as f32
    } else {
        0.0
    }
}

/// `RB_body_set_mass`: inertia from the shape for nonzero mass, the
/// (discarded) AABB query upstream makes, then `setMassProps` and
/// `updateInertiaTensor`.
pub fn rb_body_set_mass(object: &RbRigidBody, value: f32) {
    let shape = object.0.borrow().shape.clone();
    let inertia = if value != 0.0 {
        object.record("btCollisionShape::calculateLocalInertia(mass, localInertia)".to_string());
        shape.calculate_local_inertia(value as f64)
    } else {
        [0.0; 3]
    };
    object.record("btCollisionShape::getAabb(identity, minAabb, maxAabb)".to_string());
    let _discarded_aabb = shape.aabb(BtTransform::identity());
    object.record(format!("btRigidBody::setMassProps({value}, localInertia)"));
    object.record("btRigidBody::updateInertiaTensor()".to_string());
    let mut inner = object.0.borrow_mut();
    inner.inv_mass = if value != 0.0 { 1.0 / value as f64 } else { 0.0 };
    inner.local_inertia = inertia;
}

/// `RB_body_get_friction`
pub fn rb_body_get_friction(object: &RbRigidBody) -> f32 {
    object.0.borrow().friction as f32
}
/// `RB_body_set_friction`
pub fn rb_body_set_friction(object: &RbRigidBody, value: f32) {
    object.record(format!("btRigidBody::setFriction({value})"));
    object.0.borrow_mut().friction = value as f64;
}
/// `RB_body_get_restitution`
pub fn rb_body_get_restitution(object: &RbRigidBody) -> f32 {
    object.0.borrow().restitution as f32
}
/// `RB_body_set_restitution`
pub fn rb_body_set_restitution(object: &RbRigidBody, value: f32) {
    object.record(format!("btRigidBody::setRestitution({value})"));
    object.0.borrow_mut().restitution = value as f64;
}
/// `RB_body_get_linear_damping`
pub fn rb_body_get_linear_damping(object: &RbRigidBody) -> f32 {
    object.0.borrow().linear_damping as f32
}
/// `RB_body_set_linear_damping`. Upstream passes the current *linear*
/// damping as the angular value; preserved (see module docs).
pub fn rb_body_set_linear_damping(object: &RbRigidBody, value: f32) {
    let angular = rb_body_get_linear_damping(object);
    rb_body_set_damping(object, value, angular);
}
/// `RB_body_get_angular_damping`
pub fn rb_body_get_angular_damping(object: &RbRigidBody) -> f32 {
    object.0.borrow().angular_damping as f32
}
/// `RB_body_set_angular_damping`
pub fn rb_body_set_angular_damping(object: &RbRigidBody, value: f32) {
    let linear = rb_body_get_linear_damping(object);
    rb_body_set_damping(object, linear, value);
}
/// `RB_body_set_damping`
pub fn rb_body_set_damping(object: &RbRigidBody, linear: f32, angular: f32) {
    object.record(format!("btRigidBody::setDamping({linear}, {angular})"));
    let mut inner = object.0.borrow_mut();
    inner.linear_damping = linear as f64;
    inner.angular_damping = angular as f64;
}
/// `RB_body_get_linear_sleep_thresh`
pub fn rb_body_get_linear_sleep_thresh(object: &RbRigidBody) -> f32 {
    object.0.borrow().linear_sleeping_threshold as f32
}
/// `RB_body_set_linear_sleep_thresh`
pub fn rb_body_set_linear_sleep_thresh(object: &RbRigidBody, value: f32) {
    let angular = rb_body_get_angular_sleep_thresh(object);
    rb_body_set_sleep_thresh(object, value, angular);
}
/// `RB_body_get_angular_sleep_thresh`
pub fn rb_body_get_angular_sleep_thresh(object: &RbRigidBody) -> f32 {
    object.0.borrow().angular_sleeping_threshold as f32
}
/// `RB_body_set_angular_sleep_thresh`
pub fn rb_body_set_angular_sleep_thresh(object: &RbRigidBody, value: f32) {
    let linear = rb_body_get_linear_sleep_thresh(object);
    rb_body_set_sleep_thresh(object, linear, value);
}
/// `RB_body_set_sleep_thresh`
pub fn rb_body_set_sleep_thresh(object: &RbRigidBody, linear: f32, angular: f32) {
    object.record(format!(
        "btRigidBody::setSleepingThresholds({linear}, {angular})"
    ));
    let mut inner = object.0.borrow_mut();
    inner.linear_sleeping_threshold = linear as f64;
    inner.angular_sleeping_threshold = angular as f64;
}
/// `RB_body_get_linear_velocity`
pub fn rb_body_get_linear_velocity(object: &RbRigidBody) -> [f32; 3] {
    copy_v3_btvec3(object.0.borrow().linear_velocity)
}
/// `RB_body_set_linear_velocity`
pub fn rb_body_set_linear_velocity(object: &RbRigidBody, velocity: [f32; 3]) {
    object.record("btRigidBody::setLinearVelocity(btVector3)".to_string());
    object.0.borrow_mut().linear_velocity = v3(velocity);
}
/// `RB_body_get_angular_velocity`
pub fn rb_body_get_angular_velocity(object: &RbRigidBody) -> [f32; 3] {
    copy_v3_btvec3(object.0.borrow().angular_velocity)
}
/// `RB_body_set_angular_velocity`
pub fn rb_body_set_angular_velocity(object: &RbRigidBody, velocity: [f32; 3]) {
    object.record("btRigidBody::setAngularVelocity(btVector3)".to_string());
    object.0.borrow_mut().angular_velocity = v3(velocity);
}
/// `RB_body_set_linear_factor`
pub fn rb_body_set_linear_factor(object: &RbRigidBody, x: f32, y: f32, z: f32) {
    object.record(format!("btRigidBody::setLinearFactor(btVector3({x}, {y}, {z}))"));
    object.0.borrow_mut().linear_factor = [x as f64, y as f64, z as f64];
}
/// `RB_body_set_angular_factor`
pub fn rb_body_set_angular_factor(object: &RbRigidBody, x: f32, y: f32, z: f32) {
    object.record(format!(
        "btRigidBody::setAngularFactor(btVector3({x}, {y}, {z}))"
    ));
    object.0.borrow_mut().angular_factor = [x as f64, y as f64, z as f64];
}

/// `RB_body_set_kinematic_state`: toggle `CF_KINEMATIC_OBJECT`.
pub fn rb_body_set_kinematic_state(object: &RbRigidBody, kinematic: i32) {
    object.record(
        "btRigidBody::setCollisionFlags(flags |/~ CF_KINEMATIC_OBJECT)".to_string(),
    );
    let mut inner = object.0.borrow_mut();
    if kinematic != 0 {
        inner.collision_flags |= CF_KINEMATIC_OBJECT;
    } else {
        inner.collision_flags &= !CF_KINEMATIC_OBJECT;
    }
}

/// `RB_body_set_activation_state`: nonzero forces `ACTIVE_TAG` (sleeping
/// allowed), zero sets `DISABLE_DEACTIVATION`.
pub fn rb_body_set_activation_state(object: &RbRigidBody, use_deactivation: i32) {
    let mut inner = object.0.borrow_mut();
    if use_deactivation != 0 {
        inner.bullet_calls
            .push("btRigidBody::forceActivationState(ACTIVE_TAG)".to_string());
        inner.activation_state = ACTIVE_TAG;
    } else {
        inner.bullet_calls
            .push("btRigidBody::setActivationState(DISABLE_DEACTIVATION)".to_string());
        inner.activation_state = DISABLE_DEACTIVATION;
    }
    inner.deactivation_time = 0.0;
}
/// `RB_body_activate`
pub fn rb_body_activate(object: &RbRigidBody) {
    object.record("btRigidBody::setActivationState(ACTIVE_TAG)".to_string());
    let mut inner = object.0.borrow_mut();
    inner.activation_state = ACTIVE_TAG;
    inner.deactivation_time = 0.0;
}
/// `RB_body_deactivate`
pub fn rb_body_deactivate(object: &RbRigidBody) {
    object.record("btRigidBody::setActivationState(ISLAND_SLEEPING)".to_string());
    object.0.borrow_mut().activation_state = ISLAND_SLEEPING;
}

/// `RB_body_get_transform_matrix`: OpenGL matrix of the *motion state*
/// transform.
pub fn rb_body_get_transform_matrix(object: &RbRigidBody) -> [[f32; 4]; 4] {
    object.record(
        "btMotionState::getWorldTransform(trans); btTransform::getOpenGLMatrix(m_out)"
            .to_string(),
    );
    object.0.borrow().motion_state_transform.open_gl_matrix()
}

/// `RB_body_set_loc_rot`: writes the motion state only.
pub fn rb_body_set_loc_rot(object: &RbRigidBody, loc: [f32; 3], rot: [f32; 4]) {
    object.record("btMotionState::setWorldTransform(trans)".to_string());
    object.0.borrow_mut().motion_state_transform = BtTransform::from_loc_rot(loc, rot);
}

/// `RB_body_set_scale`: local scaling on the collision shape; GImpact
/// shapes additionally refresh their bounds.
pub fn rb_body_set_scale(object: &RbRigidBody, scale: [f32; 3]) {
    let shape = object.0.borrow().shape.clone();
    object.record("btCollisionShape::setLocalScaling(btVector3)".to_string());
    shape.0.borrow_mut().local_scaling = v3(scale);
    if shape.proxy_type() == ShapeProxyType::GImpact {
        shape.record("btGImpactMeshShape::updateBound()".to_string());
    }
}

/// `RB_body_get_position`: world-transform origin.
pub fn rb_body_get_position(object: &RbRigidBody) -> [f32; 3] {
    copy_v3_btvec3(object.0.borrow().world_transform.origin)
}
/// `RB_body_get_orientation`: world-transform rotation, wxyz.
pub fn rb_body_get_orientation(object: &RbRigidBody) -> [f32; 4] {
    copy_quat_btquat(object.0.borrow().world_transform.rotation)
}
/// `RB_body_get_scale`: the shape's local scaling.
pub fn rb_body_get_scale(object: &RbRigidBody) -> [f32; 3] {
    let shape = object.0.borrow().shape.clone();
    copy_v3_btvec3(shape.0.borrow().local_scaling)
}
/// `RB_body_apply_central_force`
pub fn rb_body_apply_central_force(object: &RbRigidBody, force: [f32; 3]) {
    object.record("btRigidBody::applyCentralForce(btVector3)".to_string());
    let mut inner = object.0.borrow_mut();
    inner.central_force = add(inner.central_force, v3(force));
}

/* ********************************** */
/* Collision Shape Methods            */

/// `RB_shape_new_box` — half extents.
pub fn rb_shape_new_box(x: f32, y: f32, z: f32) -> RbCollisionShape {
    RbCollisionShape::new(
        ShapeKind::Box {
            half_extents: [x as f64, y as f64, z as f64],
        },
        None,
        format!("new btBoxShape(btVector3({x}, {y}, {z}))"),
    )
}
/// `RB_shape_new_sphere`
pub fn rb_shape_new_sphere(radius: f32) -> RbCollisionShape {
    RbCollisionShape::new(
        ShapeKind::Sphere {
            radius: radius as f64,
        },
        None,
        format!("new btSphereShape({radius})"),
    )
}
/// `RB_shape_new_capsule` — Z-axis capsule.
pub fn rb_shape_new_capsule(radius: f32, height: f32) -> RbCollisionShape {
    RbCollisionShape::new(
        ShapeKind::CapsuleZ {
            radius: radius as f64,
            height: height as f64,
        },
        None,
        format!("new btCapsuleShapeZ({radius}, {height})"),
    )
}
/// `RB_shape_new_cone` — Z-axis cone.
pub fn rb_shape_new_cone(radius: f32, height: f32) -> RbCollisionShape {
    RbCollisionShape::new(
        ShapeKind::ConeZ {
            radius: radius as f64,
            height: height as f64,
        },
        None,
        format!("new btConeShapeZ({radius}, {height})"),
    )
}
/// `RB_shape_new_cylinder` — Z-axis cylinder, `height` passed as the Z
/// half extent exactly as upstream does.
pub fn rb_shape_new_cylinder(radius: f32, height: f32) -> RbCollisionShape {
    RbCollisionShape::new(
        ShapeKind::CylinderZ {
            radius: radius as f64,
            height: height as f64,
        },
        None,
        format!("new btCylinderShapeZ(btVector3({radius}, {radius}, {height}))"),
    )
}

/// Read `count` vertices from a flat float array with byte `stride`,
/// the way the bridge's raw pointers do.
fn read_strided_verts(verts: &[f32], stride: i32, count: i32) -> Vec<BtVector3> {
    let stride_floats = ((stride.max(12)) / 4) as usize;
    (0..count.max(0) as usize)
        .filter_map(|i| {
            let base = i * stride_floats;
            Some([
                *verts.get(base)? as f64,
                *verts.get(base + 1)? as f64,
                *verts.get(base + 2)? as f64,
            ])
        })
        .collect()
}

/// `RB_shape_new_convex_hull`: run the hull computer trying to embed the
/// margin (shrink the hull by it); on failure recompute unshrunk and set
/// `*can_embed = false`. Success leaves `can_embed` untouched. The
/// stand-in shrinks vertices toward the centroid per axis and fails when
/// the margin does not fit the smallest extent.
pub fn rb_shape_new_convex_hull(
    verts: &[f32],
    stride: i32,
    count: i32,
    margin: f32,
    can_embed: &mut bool,
) -> RbCollisionShape {
    let points = read_strided_verts(verts, stride, count);
    let mut calls = vec![format!(
        "btConvexHullComputer::compute(verts, stride={stride}, count={count}, \
         margin={margin}, clamp=0)"
    )];
    let mut vertices = points.clone();
    if margin > 0.0 && !points.is_empty() {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        let mut centroid = [0.0; 3];
        for point in &points {
            for axis in 0..3 {
                min[axis] = min[axis].min(point[axis]);
                max[axis] = max[axis].max(point[axis]);
                centroid[axis] += point[axis] / points.len() as f64;
            }
        }
        let fits = (0..3).all(|axis| max[axis] - min[axis] > 2.0 * margin as f64);
        if fits {
            vertices = points
                .iter()
                .map(|point| {
                    let mut shrunk = [0.0; 3];
                    for axis in 0..3 {
                        let extent = max[axis] - min[axis];
                        let factor = (extent - 2.0 * margin as f64) / extent;
                        shrunk[axis] = centroid[axis] + (point[axis] - centroid[axis]) * factor;
                    }
                    shrunk
                })
                .collect();
        } else {
            calls.push(
                "btConvexHullComputer::compute(verts, stride, count, margin=0, clamp=0) \
                 // embed failed, retry unshrunk"
                    .to_string(),
            );
            *can_embed = false;
        }
    }
    calls.push(format!(
        "new btConvexHullShape(&vertices[0].getX(), {})",
        vertices.len()
    ));
    let shape = RbCollisionShape::new(
        ShapeKind::ConvexHull { vertices },
        None,
        calls.remove(0),
    );
    for call in calls {
        shape.record(call);
    }
    shape
}

/// `RB_trimesh_data_new`: allocate vertex/triangle storage. Call
/// [`rb_trimesh_finish`] after filling it.
pub fn rb_trimesh_data_new(num_tris: i32, num_verts: i32) -> RbMeshData {
    RbMeshData(Rc::new(RefCell::new(MeshInner {
        vertices: vec![RbVert::default(); num_verts.max(0) as usize],
        triangles: vec![RbTri::default(); num_tris.max(0) as usize],
        index_array_built: false,
        bullet_calls: vec![format!(
            "new rbVert[{num_verts}]; new rbTri[{num_tris}]"
        )],
    })))
}

/// `RB_trimesh_data_delete` (static upstream): index array, vertices,
/// triangles, wrapper.
fn rb_trimesh_data_delete(mesh: &RbMeshData) -> Vec<String> {
    mesh.0.borrow_mut().bullet_calls.push(
        "delete index_array; delete[] vertices; delete[] triangles; delete mesh".to_string(),
    );
    vec![
        "delete index_array".to_string(),
        "delete[] vertices".to_string(),
        "delete[] triangles".to_string(),
        "delete mesh".to_string(),
    ]
}

/// `RB_trimesh_add_vertices`: copy `num_verts` vertices read with byte
/// `vert_stride` into the mesh storage.
pub fn rb_trimesh_add_vertices(
    mesh: &RbMeshData,
    vertices: &[f32],
    num_verts: i32,
    vert_stride: i32,
) {
    let points = read_strided_verts(vertices, vert_stride, num_verts);
    let mut inner = mesh.0.borrow_mut();
    for (slot, point) in inner.vertices.iter_mut().zip(points.iter()) {
        *slot = RbVert {
            x: point[0],
            y: point[1],
            z: point[2],
        };
    }
}

/// `RB_trimesh_add_triangle_indices`
pub fn rb_trimesh_add_triangle_indices(
    mesh: &RbMeshData,
    num: i32,
    index0: i32,
    index1: i32,
    index2: i32,
) {
    mesh.0.borrow_mut().triangles[num as usize] = RbTri {
        v0: index0,
        v1: index1,
        v2: index2,
    };
}

/// `RB_trimesh_finish`: build the `btTriangleIndexVertexArray` view over
/// the stored triangles and vertices.
pub fn rb_trimesh_finish(mesh: &RbMeshData) {
    let mut inner = mesh.0.borrow_mut();
    inner.bullet_calls.push(format!(
        "new btTriangleIndexVertexArray({}, triangles, sizeof(rbTri), {}, vertices, \
         sizeof(rbVert))",
        inner.triangles.len(),
        inner.vertices.len()
    ));
    inner.index_array_built = true;
}

/// `RB_shape_new_trimesh`: BVH shape over the mesh, wrapped in the scaled
/// variant at unit scale so `setLocalScaling` works.
pub fn rb_shape_new_trimesh(mesh: RbMeshData) -> RbCollisionShape {
    let shape = RbCollisionShape::new(
        ShapeKind::ScaledTrimesh,
        Some(mesh),
        "new btBvhTriangleMeshShape(index_array, useQuantizedAabbCompression=true, \
         buildBvh=true)"
            .to_string(),
    );
    shape.record(
        "new btScaledBvhTriangleMeshShape(unscaledShape, btVector3(1, 1, 1))".to_string(),
    );
    shape
}

/// `RB_shape_trimesh_update`: rewrite vertices in place when the shape
/// owns a mesh of the same vertex count (otherwise do nothing), then
/// refit the BVH tree between `min`/`max`, or refresh GImpact bounds.
pub fn rb_shape_trimesh_update(
    shape: &RbCollisionShape,
    vertices: &[f32],
    num_verts: i32,
    vert_stride: i32,
    min: [f32; 3],
    max: [f32; 3],
) {
    let mesh = shape.0.borrow().mesh.clone();
    let Some(mesh) = mesh else { return };
    if num_verts != mesh.num_vertices() {
        return;
    }
    rb_trimesh_add_vertices(&mesh, vertices, num_verts, vert_stride);
    match shape.proxy_type() {
        ShapeProxyType::ScaledTriangleMesh => shape.record(format!(
            "btBvhTriangleMeshShape::refitTree(btVector3({:?}), btVector3({:?}))",
            min, max
        )),
        ShapeProxyType::GImpact => {
            shape.record("btGImpactMeshShape::updateBound()".to_string())
        }
        _ => {}
    }
}

/// `RB_shape_new_gimpact_mesh`
pub fn rb_shape_new_gimpact_mesh(mesh: RbMeshData) -> RbCollisionShape {
    let shape = RbCollisionShape::new(
        ShapeKind::GImpactMesh,
        Some(mesh),
        "new btGImpactMeshShape(index_array)".to_string(),
    );
    shape.record("btGImpactMeshShape::updateBound()".to_string());
    shape
}

/// `RB_shape_new_compound`
pub fn rb_shape_new_compound() -> RbCollisionShape {
    RbCollisionShape::new(
        ShapeKind::Compound { children: Vec::new() },
        None,
        "new btCompoundShape()".to_string(),
    )
}

/// `RB_compound_add_child_shape`: add the child at `loc`/`rot`; the
/// parent keeps the child wrapper for deletion (realloc'd array upstream).
pub fn rb_compound_add_child_shape(
    parent_shape: &RbCollisionShape,
    shape: RbCollisionShape,
    loc: [f32; 3],
    rot: [f32; 4],
) {
    parent_shape.record("btCompoundShape::addChildShape(trans, shape)".to_string());
    let transform = BtTransform::from_loc_rot(loc, rot);
    let mut inner = parent_shape.0.borrow_mut();
    if let ShapeKind::Compound { children } = &mut inner.kind {
        children.push((transform, shape));
    }
}

/// `RB_shape_delete`: scaled-trimesh child first, then owned mesh data,
/// the shape itself, then compound children recursively and their array.
/// Returns the recorded deletion sequence.
pub fn rb_shape_delete(shape: &RbCollisionShape) -> Vec<String> {
    let mut log = Vec::new();
    let (proxy, mesh, children) = {
        let mut inner = shape.0.borrow_mut();
        inner.deleted = true;
        let children = match &mut inner.kind {
            ShapeKind::Compound { children } => std::mem::take(children),
            _ => Vec::new(),
        };
        (inner.kind.proxy_type(), inner.mesh.take(), children)
    };
    if proxy == ShapeProxyType::ScaledTriangleMesh {
        log.push("delete child btBvhTriangleMeshShape".to_string());
    }
    if let Some(mesh) = mesh {
        log.extend(rb_trimesh_data_delete(&mesh));
    }
    log.push("delete cshape".to_string());
    for (_, child) in &children {
        log.extend(rb_shape_delete(child));
    }
    if !children.is_empty() {
        log.push("free(compoundChildShapes)".to_string());
    }
    log.push("delete shape".to_string());
    shape.record(log.join("; "));
    log
}

/// `RB_shape_get_margin`
pub fn rb_shape_get_margin(shape: &RbCollisionShape) -> f32 {
    shape.0.borrow().margin as f32
}
/// `RB_shape_set_margin`: GImpact shapes refresh their bounds after.
pub fn rb_shape_set_margin(shape: &RbCollisionShape, value: f32) {
    shape.record(format!("btCollisionShape::setMargin({value})"));
    shape.0.borrow_mut().margin = value as f64;
    if shape.proxy_type() == ShapeProxyType::GImpact {
        shape.record("btGImpactMeshShape::updateBound()".to_string());
    }
}

/* ********************************** */
/* Constraints                        */

/// `RB_dworld_add_constraint`: with `disable_collisions` set, Bullet
/// registers the constraint reference on both bodies so they stop
/// colliding with each other.
pub fn rb_dworld_add_constraint(
    world: &mut RbDynamicsWorld,
    con: &RbConstraint,
    disable_collisions: i32,
) {
    world.record(format!(
        "btDiscreteDynamicsWorld::addConstraint(constraint, {disable_collisions})"
    ));
    if disable_collisions != 0 {
        let (body_a, body_b) = {
            let inner = con.0.borrow();
            (inner.body_a.clone(), inner.body_b.clone())
        };
        for body in [body_a, body_b] {
            let mut inner = body.0.borrow_mut();
            if !inner.constraint_refs.contains(&con.id()) {
                inner.constraint_refs.push(con.id());
            }
        }
    }
    if !world.constraints.iter().any(|c| c.id() == con.id()) {
        world.constraints.push(con.clone());
    }
}

/// `RB_dworld_remove_constraint`
pub fn rb_dworld_remove_constraint(world: &mut RbDynamicsWorld, con: &RbConstraint) {
    world.record("btDiscreteDynamicsWorld::removeConstraint(constraint)".to_string());
    world.constraints.retain(|c| c.id() != con.id());
}

/// `make_constraint_transforms`: the world pivot frame expressed in each
/// body's local frame, `bodyWorld.inverse() * pivotTransform`.
fn make_constraint_transforms(
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
    pivot: [f32; 3],
    orn: [f32; 4],
) -> (BtTransform, BtTransform) {
    let pivot_transform = BtTransform::from_loc_rot(pivot, orn);
    let world1 = rb1.0.borrow().world_transform;
    let world2 = rb2.0.borrow().world_transform;
    (
        world1.inverse().mul_transform(pivot_transform),
        world2.inverse().mul_transform(pivot_transform),
    )
}

fn constraint_new(
    kind: ConstraintKind,
    frame_a: BtTransform,
    frame_b: BtTransform,
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
    extra_calls: &[&str],
) -> RbConstraint {
    let mut bullet_calls = vec![format!(
        "new {}(*body1, *body2, transform1, transform2)",
        kind.bullet_class()
    )];
    bullet_calls.extend(extra_calls.iter().map(|c| c.to_string()));
    RbConstraint(Rc::new(RefCell::new(ConstraintInner {
        id: next_id(),
        kind,
        body_a: rb1.clone(),
        body_b: rb2.clone(),
        frame_a,
        frame_b,
        enabled: true,
        hinge_limit: (0.0, 0.0, 0.9, 0.3, 1.0),
        slider_lin_limit: (0.0, 0.0),
        slider_ang_limit: (0.0, 0.0),
        dof_limits: [(0.0, 0.0); 6],
        stiffness: [0.0; 6],
        damping: [0.0; 6],
        spring_enabled: [false; 6],
        equilibrium: None,
        motor_enable_lin: 0,
        motor_enable_ang: 0,
        motor_max_impulse_lin: 0.0,
        motor_max_impulse_ang: 0.0,
        motor_target_velocity_lin: 0.0,
        motor_target_velocity_ang: 0.0,
        translational_upper_limit: [0.0; 3],
        override_solver_iterations: -1,
        breaking_threshold: f32::MAX as f64,
        bullet_calls,
        deleted: false,
    })))
}

fn constraint_new_framed(
    kind: ConstraintKind,
    pivot: [f32; 3],
    orn: [f32; 4],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    let (frame_a, frame_b) = make_constraint_transforms(rb1, rb2, pivot, orn);
    constraint_new(kind, frame_a, frame_b, rb1, rb2, &[])
}

/// `RB_constraint_new_point`: local pivots are the world pivot mapped
/// through each body's inverse world transform.
pub fn rb_constraint_new_point(
    pivot: [f32; 3],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    let pivot_world = v3(pivot);
    let local = |body: &RbRigidBody| {
        let world = body.0.borrow().world_transform;
        BtTransform {
            origin: world.inverse().mul_point(pivot_world),
            rotation: BtQuaternion::IDENTITY,
        }
    };
    constraint_new(
        ConstraintKind::Point,
        local(rb1),
        local(rb2),
        rb1,
        rb2,
        &[],
    )
}
/// `RB_constraint_new_fixed`
pub fn rb_constraint_new_fixed(
    pivot: [f32; 3],
    orn: [f32; 4],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    constraint_new_framed(ConstraintKind::Fixed, pivot, orn, rb1, rb2)
}
/// `RB_constraint_new_hinge`
pub fn rb_constraint_new_hinge(
    pivot: [f32; 3],
    orn: [f32; 4],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    constraint_new_framed(ConstraintKind::Hinge, pivot, orn, rb1, rb2)
}
/// `RB_constraint_new_slider` (linear reference frame A).
pub fn rb_constraint_new_slider(
    pivot: [f32; 3],
    orn: [f32; 4],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    let (frame_a, frame_b) = make_constraint_transforms(rb1, rb2, pivot, orn);
    constraint_new(
        ConstraintKind::Slider,
        frame_a,
        frame_b,
        rb1,
        rb2,
        &["btSliderConstraint(..., useLinearReferenceFrameA=true)"],
    )
}
/// `RB_constraint_new_piston`: a slider whose angular axis is unlocked
/// with `setUpperAngLimit(-1)`.
pub fn rb_constraint_new_piston(
    pivot: [f32; 3],
    orn: [f32; 4],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    let con = constraint_new_framed(ConstraintKind::Piston, pivot, orn, rb1, rb2);
    con.record("btSliderConstraint::setUpperAngLimit(-1) // unlock rotation axis".to_string());
    con.0.borrow_mut().slider_ang_limit.1 = -1.0;
    con
}
/// `RB_constraint_new_6dof`
pub fn rb_constraint_new_6dof(
    pivot: [f32; 3],
    orn: [f32; 4],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    constraint_new_framed(ConstraintKind::SixDof, pivot, orn, rb1, rb2)
}
/// `RB_constraint_new_6dof_spring`
pub fn rb_constraint_new_6dof_spring(
    pivot: [f32; 3],
    orn: [f32; 4],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    constraint_new_framed(ConstraintKind::SixDofSpring, pivot, orn, rb1, rb2)
}
/// `RB_constraint_new_6dof_spring2`
pub fn rb_constraint_new_6dof_spring2(
    pivot: [f32; 3],
    orn: [f32; 4],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    constraint_new_framed(ConstraintKind::SixDofSpring2, pivot, orn, rb1, rb2)
}
/// `RB_constraint_new_motor`: 6dof with every axis unlocked
/// (`setLimit(i, 0, -1)`) and the translational motor upper limit opened.
pub fn rb_constraint_new_motor(
    pivot: [f32; 3],
    orn: [f32; 4],
    rb1: &RbRigidBody,
    rb2: &RbRigidBody,
) -> RbConstraint {
    let con = constraint_new_framed(ConstraintKind::Motor, pivot, orn, rb1, rb2);
    {
        let mut inner = con.0.borrow_mut();
        inner.dof_limits = [(0.0, -1.0); 6];
        inner.translational_upper_limit = [-1.0; 3];
        inner.bullet_calls.push(
            "btGeneric6DofConstraint::setLimit(i, 0, -1) for i in 0..6 // unlock axes"
                .to_string(),
        );
        inner.bullet_calls.push(
            "getTranslationalLimitMotor()->m_upperLimit.setValue(-1, -1, -1)".to_string(),
        );
    }
    con
}

/// `RB_constraint_delete`: remove the constraint reference from both
/// bodies first (they may point back at it), then delete. Returns the
/// recorded deletion sequence.
pub fn rb_constraint_delete(con: &RbConstraint) -> Vec<String> {
    let (body_a, body_b) = {
        let mut inner = con.0.borrow_mut();
        inner.deleted = true;
        (inner.body_a.clone(), inner.body_b.clone())
    };
    for body in [&body_a, &body_b] {
        body.0
            .borrow_mut()
            .constraint_refs
            .retain(|id| *id != con.id());
    }
    let log = vec![
        "getRigidBodyA().removeConstraintRef(constraint)".to_string(),
        "getRigidBodyB().removeConstraintRef(constraint)".to_string(),
        "delete constraint".to_string(),
    ];
    for call in &log {
        con.record(call.clone());
    }
    log
}

/// `RB_constraint_set_enabled`
pub fn rb_constraint_set_enabled(con: &RbConstraint, enabled: i32) {
    con.record(format!("btTypedConstraint::setEnabled({enabled})"));
    con.0.borrow_mut().enabled = enabled != 0;
}

/// `RB_constraint_set_limits_hinge`, with upstream's hardcoded softness
/// 0.9, bias factor 0.3 and relaxation factor 1.0.
pub fn rb_constraint_set_limits_hinge(con: &RbConstraint, lower: f32, upper: f32) {
    con.record(format!(
        "btHingeConstraint::setLimit({lower}, {upper}, softness=0.9, biasFactor=0.3, \
         relaxationFactor=1.0)"
    ));
    con.0.borrow_mut().hinge_limit =
        (lower as f64, upper as f64, 0.9, 0.3, 1.0);
}
/// `RB_constraint_set_limits_slider`
pub fn rb_constraint_set_limits_slider(con: &RbConstraint, lower: f32, upper: f32) {
    con.record(format!(
        "btSliderConstraint::setLowerLinLimit({lower}); setUpperLinLimit({upper})"
    ));
    con.0.borrow_mut().slider_lin_limit = (lower as f64, upper as f64);
}
/// `RB_constraint_set_limits_piston`
pub fn rb_constraint_set_limits_piston(
    con: &RbConstraint,
    lin_lower: f32,
    lin_upper: f32,
    ang_lower: f32,
    ang_upper: f32,
) {
    con.record(format!(
        "btSliderConstraint::setLowerLinLimit({lin_lower}); setUpperLinLimit({lin_upper}); \
         setLowerAngLimit({ang_lower}); setUpperAngLimit({ang_upper})"
    ));
    let mut inner = con.0.borrow_mut();
    inner.slider_lin_limit = (lin_lower as f64, lin_upper as f64);
    inner.slider_ang_limit = (ang_lower as f64, ang_upper as f64);
}
/// `RB_constraint_set_limits_6dof`
pub fn rb_constraint_set_limits_6dof(con: &RbConstraint, axis: i32, lower: f32, upper: f32) {
    con.record(format!(
        "btGeneric6DofConstraint::setLimit({axis}, {lower}, {upper})"
    ));
    con.0.borrow_mut().dof_limits[axis as usize] = (lower as f64, upper as f64);
}
/// `RB_constraint_set_limits_6dof_spring2`
pub fn rb_constraint_set_limits_6dof_spring2(
    con: &RbConstraint,
    axis: i32,
    lower: f32,
    upper: f32,
) {
    con.record(format!(
        "btGeneric6DofSpring2Constraint::setLimit({axis}, {lower}, {upper})"
    ));
    con.0.borrow_mut().dof_limits[axis as usize] = (lower as f64, upper as f64);
}
/// `RB_constraint_set_stiffness_6dof_spring`
pub fn rb_constraint_set_stiffness_6dof_spring(con: &RbConstraint, axis: i32, stiffness: f32) {
    con.record(format!(
        "btGeneric6DofSpringConstraint::setStiffness({axis}, {stiffness})"
    ));
    con.0.borrow_mut().stiffness[axis as usize] = stiffness as f64;
}
/// `RB_constraint_set_damping_6dof_spring`: the range is inverted so
/// that 0 means no damping (`damping > 1 ? 0 : 1 - damping`).
pub fn rb_constraint_set_damping_6dof_spring(con: &RbConstraint, axis: i32, damping: f32) {
    let inverted = if damping > 1.0 { 0.0 } else { 1.0 - damping };
    con.record(format!(
        "btGeneric6DofSpringConstraint::setDamping({axis}, {inverted}) // inverted from {damping}"
    ));
    con.0.borrow_mut().damping[axis as usize] = inverted as f64;
}
/// `RB_constraint_set_spring_6dof_spring`
pub fn rb_constraint_set_spring_6dof_spring(con: &RbConstraint, axis: i32, enable: i32) {
    con.record(format!(
        "btGeneric6DofSpringConstraint::enableSpring({axis}, {enable})"
    ));
    con.0.borrow_mut().spring_enabled[axis as usize] = enable != 0;
}
/// `RB_constraint_set_equilibrium_6dof_spring`
pub fn rb_constraint_set_equilibrium_6dof_spring(con: &RbConstraint) {
    con.record("btGeneric6DofSpringConstraint::setEquilibriumPoint()".to_string());
    let mut inner = con.0.borrow_mut();
    inner.equilibrium = Some((inner.frame_a, inner.frame_b));
}
/// `RB_constraint_set_stiffness_6dof_spring2`
pub fn rb_constraint_set_stiffness_6dof_spring2(con: &RbConstraint, axis: i32, stiffness: f32) {
    con.record(format!(
        "btGeneric6DofSpring2Constraint::setStiffness({axis}, {stiffness})"
    ));
    con.0.borrow_mut().stiffness[axis as usize] = stiffness as f64;
}
/// `RB_constraint_set_damping_6dof_spring2` — no inversion for spring2.
pub fn rb_constraint_set_damping_6dof_spring2(con: &RbConstraint, axis: i32, damping: f32) {
    con.record(format!(
        "btGeneric6DofSpring2Constraint::setDamping({axis}, {damping})"
    ));
    con.0.borrow_mut().damping[axis as usize] = damping as f64;
}
/// `RB_constraint_set_spring_6dof_spring2`
pub fn rb_constraint_set_spring_6dof_spring2(con: &RbConstraint, axis: i32, enable: i32) {
    con.record(format!(
        "btGeneric6DofSpring2Constraint::enableSpring({axis}, {enable})"
    ));
    con.0.borrow_mut().spring_enabled[axis as usize] = enable != 0;
}
/// `RB_constraint_set_equilibrium_6dof_spring2`
pub fn rb_constraint_set_equilibrium_6dof_spring2(con: &RbConstraint) {
    con.record("btGeneric6DofSpring2Constraint::setEquilibriumPoint()".to_string());
    let mut inner = con.0.borrow_mut();
    inner.equilibrium = Some((inner.frame_a, inner.frame_b));
}
/// `RB_constraint_set_solver_iterations` — override, -1 for world default.
pub fn rb_constraint_set_solver_iterations(con: &RbConstraint, num_solver_iterations: i32) {
    con.record(format!(
        "btTypedConstraint::setOverrideNumSolverIterations({num_solver_iterations})"
    ));
    con.0.borrow_mut().override_solver_iterations = num_solver_iterations;
}
/// `RB_constraint_set_breaking_threshold`
pub fn rb_constraint_set_breaking_threshold(con: &RbConstraint, threshold: f32) {
    con.record(format!(
        "btTypedConstraint::setBreakingImpulseThreshold({threshold})"
    ));
    con.0.borrow_mut().breaking_threshold = threshold as f64;
}
/// `RB_constraint_set_enable_motor` — translational motor X and
/// rotational motor 0 only, as upstream.
pub fn rb_constraint_set_enable_motor(con: &RbConstraint, enable_lin: i32, enable_ang: i32) {
    con.record(format!(
        "getTranslationalLimitMotor()->m_enableMotor[0] = {enable_lin}; \
         getRotationalLimitMotor(0)->m_enableMotor = {enable_ang}"
    ));
    let mut inner = con.0.borrow_mut();
    inner.motor_enable_lin = enable_lin;
    inner.motor_enable_ang = enable_ang;
}
/// `RB_constraint_set_max_impulse_motor`
pub fn rb_constraint_set_max_impulse_motor(
    con: &RbConstraint,
    max_impulse_lin: f32,
    max_impulse_ang: f32,
) {
    con.record(format!(
        "getTranslationalLimitMotor()->m_maxMotorForce.setX({max_impulse_lin}); \
         getRotationalLimitMotor(0)->m_maxMotorForce = {max_impulse_ang}"
    ));
    let mut inner = con.0.borrow_mut();
    inner.motor_max_impulse_lin = max_impulse_lin as f64;
    inner.motor_max_impulse_ang = max_impulse_ang as f64;
}
/// `RB_constraint_set_target_velocity_motor`
pub fn rb_constraint_set_target_velocity_motor(
    con: &RbConstraint,
    velocity_lin: f32,
    velocity_ang: f32,
) {
    con.record(format!(
        "getTranslationalLimitMotor()->m_targetVelocity.setX({velocity_lin}); \
         getRotationalLimitMotor(0)->m_targetVelocity = {velocity_ang}"
    ));
    let mut inner = con.0.borrow_mut();
    inner.motor_target_velocity_lin = velocity_lin as f64;
    inner.motor_target_velocity_ang = velocity_ang as f64;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body_at(loc: [f32; 3]) -> RbRigidBody {
        rb_body_new(&rb_shape_new_box(0.5, 0.5, 0.5), loc, [1.0, 0.0, 0.0, 0.0])
    }

    #[test]
    fn world_assembly_settings_and_delete_order() {
        let mut world = rb_dworld_new([0.0, 0.0, -9.81]);
        assert_eq!(rb_dworld_get_gravity(&world), [0.0, 0.0, -9.81]);
        assert!(world
            .bullet_calls()
            .iter()
            .any(|c| c.contains("btGImpactCollisionAlgorithm::registerAlgorithm")));
        assert!(world
            .bullet_calls()
            .iter()
            .any(|c| c.contains("setOverlapFilterCallback")));
        rb_dworld_set_gravity(&mut world, [0.0, -9.81, 0.0]);
        assert_eq!(rb_dworld_get_gravity(&world), [0.0, -9.81, 0.0]);
        rb_dworld_set_solver_iterations(&mut world, 20);
        rb_dworld_set_split_impulse(&mut world, 1);
        assert_eq!(world.solver_iterations(), 20);
        assert_eq!(world.split_impulse(), 1);
        let order = rb_dworld_delete(world);
        assert_eq!(order[0], "delete dynamicsWorld");
        assert_eq!(order[5], "delete filterCallback");
        assert_eq!(order.len(), 7);
    }

    #[test]
    fn filter_callback_requires_group_mask_and_col_groups() {
        let a = body_at([0.0; 3]);
        let b = body_at([1.0, 0.0, 0.0]);
        let mut world = rb_dworld_new([0.0; 3]);
        rb_dworld_add_body(&mut world, &a, 0b001);
        rb_dworld_add_body(&mut world, &b, 0b011);
        let callback = RbFilterCallback;
        let proxy = |body: &RbRigidBody, group: i32, mask: i32| BtBroadphaseProxy {
            collision_filter_group: group,
            collision_filter_mask: mask,
            body: body.clone(),
        };
        assert!(callback.need_broadphase_collision(&proxy(&a, 1, 2), &proxy(&b, 2, 1)));
        // Mask blocks one direction.
        assert!(!callback.need_broadphase_collision(&proxy(&a, 1, 0), &proxy(&b, 2, 1)));
        // Disjoint Blender collision groups block even if masks pass.
        rb_dworld_remove_body(&mut world, &b);
        rb_dworld_add_body(&mut world, &b, 0b100);
        assert!(!callback.need_broadphase_collision(&proxy(&a, 1, 2), &proxy(&b, 2, 1)));
        assert_eq!(world.body_count(), 2);
    }

    #[test]
    fn step_integrates_gravity_force_and_sleep() {
        let mut world = rb_dworld_new([0.0, 0.0, -10.0]);
        let body = body_at([0.0, 0.0, 10.0]);
        rb_dworld_add_body(&mut world, &body, 1);
        rb_dworld_step_simulation(&mut world, 0.1, 0, 0.0);
        assert!((rb_body_get_linear_velocity(&body)[2] + 1.0).abs() < 1e-6);
        assert!((rb_body_get_position(&body)[2] - 9.9).abs() < 1e-5);

        // Central force adds acceleration for one step, then clears.
        let mut still = rb_dworld_new([0.0; 3]);
        let pushed = body_at([0.0; 3]);
        rb_body_set_mass(&pushed, 2.0);
        rb_dworld_add_body(&mut still, &pushed, 1);
        rb_body_apply_central_force(&pushed, [4.0, 0.0, 0.0]);
        rb_dworld_step_simulation(&mut still, 0.5, 0, 0.0);
        assert!((rb_body_get_linear_velocity(&pushed)[0] - 1.0).abs() < 1e-6);
        rb_dworld_step_simulation(&mut still, 0.5, 0, 0.0);
        assert!((rb_body_get_linear_velocity(&pushed)[0] - 1.0).abs() < 1e-6);

        // Substeps are capped by max_sub_steps.
        let mut capped = rb_dworld_new([0.0, 0.0, -10.0]);
        let falling = body_at([0.0; 3]);
        rb_dworld_add_body(&mut capped, &falling, 1);
        rb_dworld_step_simulation(&mut capped, 1.0, 2, 0.1);
        assert!((rb_body_get_linear_velocity(&falling)[2] + 2.0).abs() < 1e-6);
    }

    #[test]
    fn body_defaults_mass_and_settings() {
        let body = body_at([1.0, 2.0, 3.0]);
        assert_eq!(rb_body_get_mass(&body), 1.0);
        assert_eq!(rb_body_get_position(&body), [1.0, 2.0, 3.0]);
        assert_eq!(rb_body_get_orientation(&body), [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(rb_body_get_friction(&body), 0.5);
        rb_body_set_mass(&body, 4.0);
        assert_eq!(rb_body_get_mass(&body), 4.0);
        assert!(body
            .bullet_calls()
            .iter()
            .any(|c| c.contains("calculateLocalInertia")));
        rb_body_set_mass(&body, 0.0);
        assert_eq!(rb_body_get_mass(&body), 0.0);
        rb_body_set_friction(&body, 0.25);
        rb_body_set_restitution(&body, 0.75);
        assert_eq!(rb_body_get_friction(&body), 0.25);
        assert_eq!(rb_body_get_restitution(&body), 0.75);
        rb_body_set_linear_velocity(&body, [1.0, 0.0, 0.0]);
        rb_body_set_angular_velocity(&body, [0.0, 0.0, 2.0]);
        assert_eq!(rb_body_get_linear_velocity(&body), [1.0, 0.0, 0.0]);
        assert_eq!(rb_body_get_angular_velocity(&body), [0.0, 0.0, 2.0]);
        rb_body_set_sleep_thresh(&body, 0.1, 0.2);
        assert_eq!(rb_body_get_linear_sleep_thresh(&body), 0.1);
        assert_eq!(rb_body_get_angular_sleep_thresh(&body), 0.2);
        rb_body_set_linear_sleep_thresh(&body, 0.3);
        assert_eq!(rb_body_get_angular_sleep_thresh(&body), 0.2);
    }

    #[test]
    fn linear_damping_setter_keeps_upstream_bug() {
        let body = body_at([0.0; 3]);
        rb_body_set_damping(&body, 0.1, 0.9);
        // Upstream passes get_linear_damping() as the angular value.
        rb_body_set_linear_damping(&body, 0.5);
        assert_eq!(rb_body_get_linear_damping(&body), 0.5);
        assert_eq!(rb_body_get_angular_damping(&body), 0.1);
        rb_body_set_angular_damping(&body, 0.7);
        assert_eq!(rb_body_get_linear_damping(&body), 0.5);
        assert_eq!(rb_body_get_angular_damping(&body), 0.7);
    }

    #[test]
    fn loc_rot_writes_motion_state_only_until_step() {
        let body = body_at([0.0; 3]);
        rb_body_set_loc_rot(&body, [5.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(rb_body_get_position(&body), [0.0; 3]);
        let matrix = rb_body_get_transform_matrix(&body);
        assert_eq!(matrix[3], [5.0, 0.0, 0.0, 1.0]);
        assert_eq!(matrix[0][0], 1.0);
        // Kinematic bodies take the motion state as their world transform.
        rb_body_set_kinematic_state(&body, 1);
        let mut world = rb_dworld_new([0.0; 3]);
        rb_dworld_add_body(&mut world, &body, 1);
        rb_dworld_step_simulation(&mut world, 0.1, 0, 0.0);
        assert_eq!(rb_body_get_position(&body), [5.0, 0.0, 0.0]);
        rb_body_set_kinematic_state(&body, 0);
    }

    #[test]
    fn activation_and_scale() {
        let body = body_at([0.0; 3]);
        rb_body_deactivate(&body);
        assert_eq!(body.0.borrow().activation_state, ISLAND_SLEEPING);
        rb_body_activate(&body);
        assert_eq!(body.0.borrow().activation_state, ACTIVE_TAG);
        rb_body_set_activation_state(&body, 0);
        assert_eq!(body.0.borrow().activation_state, DISABLE_DEACTIVATION);
        rb_body_set_activation_state(&body, 1);
        assert_eq!(body.0.borrow().activation_state, ACTIVE_TAG);
        rb_body_set_scale(&body, [2.0, 1.0, 1.0]);
        assert_eq!(rb_body_get_scale(&body), [2.0, 1.0, 1.0]);
    }

    #[test]
    fn shapes_primitives_and_margins() {
        assert_eq!(rb_shape_new_box(1.0, 2.0, 3.0).proxy_type(), ShapeProxyType::Box);
        assert!(rb_shape_new_sphere(1.0).is_convex());
        assert_eq!(
            rb_shape_new_capsule(0.5, 1.0).proxy_type(),
            ShapeProxyType::Capsule
        );
        assert_eq!(rb_shape_new_cone(0.5, 1.0).proxy_type(), ShapeProxyType::Cone);
        let cylinder = rb_shape_new_cylinder(0.5, 2.0);
        assert!(cylinder
            .bullet_calls()
            .iter()
            .any(|c| c.contains("btCylinderShapeZ(btVector3(0.5, 0.5, 2)")));
        rb_shape_set_margin(&cylinder, 0.1);
        assert_eq!(rb_shape_get_margin(&cylinder), 0.1);
    }

    #[test]
    fn convex_hull_embed_success_and_failure() {
        // Tetrahedron vertices, stride 12 bytes.
        let verts = [
            0.0f32, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0,
        ];
        let mut can_embed = true;
        let hull = rb_shape_new_convex_hull(&verts, 12, 4, 0.04, &mut can_embed);
        assert!(can_embed, "success leaves the preset untouched");
        assert_eq!(hull.proxy_type(), ShapeProxyType::ConvexHull);
        // Margin larger than the shape: embed fails, flag cleared, retry.
        let mut can_embed = true;
        let hull = rb_shape_new_convex_hull(&verts, 12, 4, 5.0, &mut can_embed);
        assert!(!can_embed);
        assert!(hull
            .bullet_calls()
            .iter()
            .any(|c| c.contains("embed failed")));
    }

    #[test]
    fn trimesh_flow_update_and_delete() {
        let mesh = rb_trimesh_data_new(1, 3);
        rb_trimesh_add_vertices(&mesh, &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0], 3, 12);
        rb_trimesh_add_triangle_indices(&mesh, 0, 0, 1, 2);
        assert_eq!(mesh.triangle(0), RbTri { v0: 0, v1: 1, v2: 2 });
        rb_trimesh_finish(&mesh);
        assert!(mesh.index_array_built());
        let shape = rb_shape_new_trimesh(mesh);
        assert_eq!(shape.proxy_type(), ShapeProxyType::ScaledTriangleMesh);
        assert!(!shape.is_convex());
        // Wrong vertex count: update is a no-op.
        rb_shape_trimesh_update(&shape, &[9.0; 6], 2, 12, [0.0; 3], [1.0; 3]);
        assert!(!shape.bullet_calls().iter().any(|c| c.contains("refitTree")));
        rb_shape_trimesh_update(
            &shape,
            &[0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0],
            3,
            12,
            [0.0; 3],
            [1.0, 1.0, 1.0],
        );
        assert!(shape.bullet_calls().iter().any(|c| c.contains("refitTree")));
        let log = rb_shape_delete(&shape);
        assert_eq!(log[0], "delete child btBvhTriangleMeshShape");
        assert!(log.iter().any(|c| c.as_str() == "delete index_array"));
    }

    #[test]
    fn gimpact_margin_and_compound_delete() {
        let mesh = rb_trimesh_data_new(0, 0);
        rb_trimesh_finish(&mesh);
        let gimpact = rb_shape_new_gimpact_mesh(mesh);
        rb_shape_set_margin(&gimpact, 0.2);
        assert_eq!(
            gimpact
                .bullet_calls()
                .iter()
                .filter(|c| c.contains("updateBound"))
                .count(),
            2,
            "creation and margin change both refresh bounds"
        );
        let compound = rb_shape_new_compound();
        rb_compound_add_child_shape(
            &compound,
            rb_shape_new_sphere(1.0),
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
        );
        rb_compound_add_child_shape(
            &compound,
            rb_shape_new_box(1.0, 1.0, 1.0),
            [-1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
        );
        assert_eq!(compound.compound_child_count(), 2);
        let log = rb_shape_delete(&compound);
        assert_eq!(log.iter().filter(|c| c.as_str() == "delete shape").count(), 3);
        assert!(log.iter().any(|c| c.as_str() == "free(compoundChildShapes)"));
    }

    #[test]
    fn convex_sweep_hit_miss_and_non_convex() {
        let mut world = rb_dworld_new([0.0; 3]);
        let swept = body_at([0.0; 3]);
        let wall = body_at([5.0, 0.0, 0.0]);
        rb_dworld_add_body(&mut world, &swept, 1);
        rb_dworld_add_body(&mut world, &wall, 1);
        let hit = rb_world_convex_sweep_test(
            &mut world,
            &swept,
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        );
        assert_eq!(hit.hit, 1);
        // Wall face at x=4.5 minus swept half extent 0.5 => x=4.
        assert!((hit.location[0] - 4.0).abs() < 1e-5);
        assert_eq!(hit.normal, [-1.0, 0.0, 0.0]);
        let miss = rb_world_convex_sweep_test(
            &mut world,
            &swept,
            [0.0, 5.0, 0.0],
            [10.0, 5.0, 0.0],
        );
        assert_eq!(miss.hit, 0);
        let mesh = rb_trimesh_data_new(0, 0);
        rb_trimesh_finish(&mesh);
        let mesh_body = rb_body_new(&rb_shape_new_trimesh(mesh), [0.0; 3], [1.0, 0.0, 0.0, 0.0]);
        let rejected = rb_world_convex_sweep_test(
            &mut world,
            &mesh_body,
            [0.0; 3],
            [1.0, 0.0, 0.0],
        );
        assert_eq!(rejected.hit, -2);
    }

    #[test]
    fn constraints_frames_limits_and_delete_refs() {
        let a = body_at([0.0; 3]);
        let b = body_at([2.0, 0.0, 0.0]);
        // Point pivot midway: local pivots at +1 / -1 on X.
        let point = rb_constraint_new_point([1.0, 0.0, 0.0], &a, &b);
        assert_eq!(point.kind(), ConstraintKind::Point);
        assert_eq!(point.0.borrow().frame_a.origin, [1.0, 0.0, 0.0]);
        assert_eq!(point.0.borrow().frame_b.origin, [-1.0, 0.0, 0.0]);

        let mut world = rb_dworld_new([0.0; 3]);
        rb_dworld_add_body(&mut world, &a, 1);
        rb_dworld_add_body(&mut world, &b, 1);
        rb_dworld_add_constraint(&mut world, &point, 1);
        assert_eq!(a.constraint_ref_count(), 1);
        assert_eq!(b.constraint_ref_count(), 1);
        rb_dworld_remove_constraint(&mut world, &point);
        assert_eq!(world.constraint_count(), 0);
        let log = rb_constraint_delete(&point);
        assert_eq!(log.len(), 3);
        assert_eq!(a.constraint_ref_count(), 0);
        assert_eq!(b.constraint_ref_count(), 0);

        let hinge = rb_constraint_new_hinge([1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], &a, &b);
        rb_constraint_set_limits_hinge(&hinge, -0.5, 0.5);
        assert_eq!(hinge.0.borrow().hinge_limit, (-0.5, 0.5, 0.9, 0.3, 1.0));
        rb_constraint_set_enabled(&hinge, 0);
        assert!(!hinge.0.borrow().enabled);
        rb_constraint_set_solver_iterations(&hinge, 5);
        rb_constraint_set_breaking_threshold(&hinge, 100.0);
        assert_eq!(hinge.0.borrow().override_solver_iterations, 5);
        assert_eq!(hinge.0.borrow().breaking_threshold, 100.0);
    }

    #[test]
    fn constraint_variants_and_spring_damping_inversion() {
        let a = body_at([0.0; 3]);
        let b = body_at([2.0, 0.0, 0.0]);
        let orn = [1.0, 0.0, 0.0, 0.0];
        let fixed = rb_constraint_new_fixed([1.0, 0.0, 0.0], orn, &a, &b);
        assert_eq!(fixed.kind().bullet_class(), "btFixedConstraint");
        let slider = rb_constraint_new_slider([1.0, 0.0, 0.0], orn, &a, &b);
        rb_constraint_set_limits_slider(&slider, -1.0, 1.0);
        assert_eq!(slider.0.borrow().slider_lin_limit, (-1.0, 1.0));
        let piston = rb_constraint_new_piston([1.0, 0.0, 0.0], orn, &a, &b);
        assert_eq!(piston.0.borrow().slider_ang_limit.1, -1.0);
        rb_constraint_set_limits_piston(&piston, -2.0, 2.0, -0.5, 0.5);
        assert_eq!(piston.0.borrow().slider_ang_limit, (-0.5, 0.5));

        let dof = rb_constraint_new_6dof([1.0, 0.0, 0.0], orn, &a, &b);
        rb_constraint_set_limits_6dof(&dof, 3, -1.0, 1.0);
        assert_eq!(dof.0.borrow().dof_limits[3], (-1.0, 1.0));

        let spring = rb_constraint_new_6dof_spring([1.0, 0.0, 0.0], orn, &a, &b);
        rb_constraint_set_stiffness_6dof_spring(&spring, 0, 10.0);
        rb_constraint_set_damping_6dof_spring(&spring, 0, 0.25);
        assert_eq!(spring.0.borrow().damping[0], 0.75, "spring damping is inverted");
        rb_constraint_set_damping_6dof_spring(&spring, 0, 2.0);
        assert_eq!(spring.0.borrow().damping[0], 0.0);
        rb_constraint_set_spring_6dof_spring(&spring, 0, 1);
        rb_constraint_set_equilibrium_6dof_spring(&spring);
        assert!(spring.0.borrow().spring_enabled[0]);
        assert!(spring.0.borrow().equilibrium.is_some());

        let spring2 = rb_constraint_new_6dof_spring2([1.0, 0.0, 0.0], orn, &a, &b);
        rb_constraint_set_limits_6dof_spring2(&spring2, 1, -1.0, 1.0);
        rb_constraint_set_stiffness_6dof_spring2(&spring2, 1, 5.0);
        rb_constraint_set_damping_6dof_spring2(&spring2, 1, 0.25);
        assert_eq!(spring2.0.borrow().damping[1], 0.25, "spring2 damping is direct");
        rb_constraint_set_spring_6dof_spring2(&spring2, 1, 1);
        rb_constraint_set_equilibrium_6dof_spring2(&spring2);

        let motor = rb_constraint_new_motor([1.0, 0.0, 0.0], orn, &a, &b);
        assert_eq!(motor.0.borrow().dof_limits, [(0.0, -1.0); 6]);
        assert_eq!(motor.0.borrow().translational_upper_limit, [-1.0; 3]);
        rb_constraint_set_enable_motor(&motor, 1, 1);
        rb_constraint_set_max_impulse_motor(&motor, 10.0, 2.0);
        rb_constraint_set_target_velocity_motor(&motor, 3.0, 0.5);
        let inner = motor.0.borrow();
        assert_eq!((inner.motor_enable_lin, inner.motor_enable_ang), (1, 1));
        assert_eq!(inner.motor_max_impulse_lin, 10.0);
        assert_eq!(inner.motor_target_velocity_ang, 0.5);
    }

    #[test]
    fn body_delete_and_shape_swap() {
        let body = body_at([0.0; 3]);
        rb_body_set_mass(&body, 2.0);
        rb_body_set_collision_shape(&body, &rb_shape_new_sphere(1.0));
        assert_eq!(rb_body_get_mass(&body), 2.0, "mass re-applied after shape swap");
        let log = rb_body_delete(&body);
        assert_eq!(log[0], "delete motionState");
        assert_eq!(log[log.len() - 1], "delete object");
    }

    #[test]
    fn export_writes_file_and_reports_failure() {
        let mut world = rb_dworld_new([0.0, 0.0, -9.81]);
        let path = std::env::temp_dir().join("rb_dworld_export_test.bullet");
        let path_str = path.to_string_lossy().into_owned();
        assert!(rb_dworld_export(&mut world, &path_str));
        assert!(std::fs::metadata(&path).unwrap().len() > 0);
        let _ = std::fs::remove_file(&path);
        assert!(!rb_dworld_export(
            &mut world,
            "/nonexistent-dir-xyz/out.bullet"
        ));
    }

    #[test]
    fn quaternion_and_transform_math() {
        // 90 degrees about Z, Blender wxyz.
        let s = std::f32::consts::FRAC_1_SQRT_2;
        let q = BtQuaternion::from_wxyz([s, 0.0, 0.0, s]);
        let rotated = q.rotate([1.0, 0.0, 0.0]);
        assert!(rotated[0].abs() < 1e-6 && (rotated[1] - 1.0).abs() < 1e-6);
        assert_eq!(copy_quat_btquat(q), [s, 0.0, 0.0, s]);
        let transform = BtTransform::from_loc_rot([1.0, 2.0, 3.0], [s, 0.0, 0.0, s]);
        let point = transform.mul_point([1.0, 0.0, 0.0]);
        assert!((point[0] - 1.0).abs() < 1e-6 && (point[1] - 3.0).abs() < 1e-6);
        let back = transform.inverse().mul_point(point);
        assert!(length(sub(back, [1.0, 0.0, 0.0])) < 1e-6);
        assert_eq!(copy_v3_btvec3([1.5, -2.5, 3.5]), [1.5, -2.5, 3.5]);
    }
}
