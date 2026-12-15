// Rust port of upstream Blender file `source/blender/blenkernel/BKE_cloth.hh` (commit 7d892b4e).
// Cloth simulation data: vertices, springs, solver result.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_cloth.hh";
pub const ORIGINAL_LINES: u32 = 247;
pub const STATUS: &str = "written-partial: implicit solver replaced by explicit spring relaxation step; BVH collision trees reduced to position lists, hair parallel transport implemented";

use std::collections::HashSet;
pub const SOFTGOALSNAP: f32 = 0.999;
pub const ALMOST_ZERO: f32 = f32::EPSILON;
/// Vertex flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClothVertexFlag(pub i32);
impl ClothVertexFlag {
    pub const PINNED: Self = Self(1 << 0);
    /// Vertex NOT used for self collisions.
    pub const NOSELFCOLL: Self = Self(1 << 1);
    /// Vertex NOT used for object collisions.
    pub const NOOBJCOLL: Self = Self(1 << 2);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClothHairData {
    pub loc: [f32; 3],
    pub rot: [[f32; 3]; 3],
    /// Rest target direction for each segment.
    pub rest_target: [f32; 3],
    pub radius: f32,
    pub bending_stiffness: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClothSolverResult {
    pub status: i32,
    pub max_iterations: i32,
    pub min_iterations: i32,
    pub avg_iterations: f32,
    pub max_error: f32,
    pub min_error: f32,
    pub avg_error: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClothVertex {
    pub flags: ClothVertexFlag,
    /// Velocity.
    pub v: [f32; 3],
    /// Constrained position.
    pub xconst: [f32; 3],
    /// Current position.
    pub x: [f32; 3],
    /// Previous position.
    pub xold: [f32; 3],
    /// Temporary position.
    pub tx: [f32; 3],
    pub txold: [f32; 3],
    /// Temporary velocity, mostly `tx - txold`.
    pub tv: [f32; 3],
    pub mass: f32,
    /// Goal, from soft body.
    pub goal: f32,
    pub impulse: [f32; 3],
    /// Rest position.
    pub xrest: [f32; 3],
    /// Delta velocities applied by collision response.
    pub dcvel: [f32; 3],
    pub impulse_count: u32,
    pub avg_spring_len: f32,
    pub struct_stiff: f32,
    pub bend_stiff: f32,
    pub shear_stiff: f32,
    pub spring_count: i32,
    pub shrink_factor: f32,
    pub internal_stiff: f32,
    pub pressure_factor: f32,
}
/// Spring types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClothSpringType(pub i32);
impl ClothSpringType {
    pub const STRUCTURAL: Self = Self(1 << 1);
    pub const SHEAR: Self = Self(1 << 2);
    pub const BENDING: Self = Self(1 << 3);
    pub const GOAL: Self = Self(1 << 4);
    pub const SEWING: Self = Self(1 << 5);
    pub const BENDING_HAIR: Self = Self(1 << 6);
    pub const INTERNAL: Self = Self(1 << 7);
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClothSpringFlag(pub i32);
impl ClothSpringFlag {
    pub const DEACTIVATE: Self = Self(1 << 1);
    /// Spring has values to be applied.
    pub const NEEDED: Self = Self(1 << 2);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClothSpring {
    /// One end of the spring (`Pij` from the paper).
    pub ij: i32,
    /// Other end (`Pkl`).
    pub kl: i32,
    /// Hair: third vertex; bending: edge index.
    pub mn: i32,
    /// Vert indices for poly a (bending springs).
    pub pa: Vec<i32>,
    pub pb: Vec<i32>,
    pub restlen: f32,
    pub restang: f32,
    pub spring_type: ClothSpringType,
    pub flags: ClothSpringFlag,
    pub lin_stiffness: f32,
    pub ang_stiffness: f32,
    pub editrestlen: f32,
    /// Angular bending spring target.
    pub target: [f32; 3],
}
/// Ordered edge key for self-collision/sewing sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OrderedEdge(pub i32, pub i32);
impl OrderedEdge {
    pub fn new(a: i32, b: i32) -> Self { if a <= b { Self(a, b) } else { Self(b, a) } }
}
#[derive(Clone, Debug, Default)]
pub struct Cloth {
    pub verts: Vec<ClothVertex>,
    pub springs: Vec<ClothSpring>,
    /// Triangles for cloth, edges for hair.
    pub primitive_num: u32,
    pub vert_tris: Vec<[i32; 3]>,
    pub edges: Vec<[i32; 2]>,
    /// Used for self-collisions.
    pub edgeset: HashSet<OrderedEdge>,
    /// Sewing edges.
    pub sew_edge_graph: HashSet<OrderedEdge>,
    pub last_frame: i32,
    /// Initial mesh volume, used for pressure.
    pub initial_mesh_volume: f32,
    /// Moving average of overall acceleration.
    pub average_acceleration: [f32; 3],
    /// Collision tree positions (BVH upstream).
    pub collision_positions: Vec<[f32; 3]>,
}
impl Cloth {
    pub fn mvert_num(&self) -> u32 { self.verts.len() as u32 }
    pub fn numsprings(&self) -> u32 { self.springs.len() as u32 }
}
#[derive(Clone, Debug, Default)]
pub struct Object { pub name: String }
#[derive(Clone, Debug, Default)]
pub struct CollisionModifierData { pub name: String }
#[derive(Clone, Debug, Default)]
pub struct CollPair { pub vert: i32, pub point: [f32; 3], pub normal: [f32; 3], pub distance: f32 }
#[derive(Clone, Debug, Default)]
pub struct ColliderContacts {
    pub ob_name: String,
    pub collisions: Vec<CollPair>,
}
impl ColliderContacts {
    pub fn totcollisions(&self) -> i32 { self.collisions.len() as i32 }
}
/// Cloth modifier settings (DNA reduced).
#[derive(Clone, Debug)]
pub struct ClothModifierData {
    pub cloth: Option<Box<Cloth>>,
    pub quality: i32,
    pub mass: f32,
    pub gravity: [f32; 3],
    pub vgroup_mass_name: String,
    pub solver_result: ClothSolverResult,
    pub cache_frame: f32,
}
impl Default for ClothModifierData {
    fn default() -> Self {
        Self { cloth: None, quality: 5, mass: 0.3, gravity: [0.0, 0.0, -9.81],
            vgroup_mass_name: String::new(), solver_result: ClothSolverResult::default(),
            cache_frame: 0.0 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)]
pub struct Scene { pub frame_current: i32 }
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vert_positions: Vec<[f32; 3]>,
    pub edges: Vec<[i32; 2]>,
    pub corner_tris: Vec<[i32; 3]>,
    pub corner_verts: Vec<i32>,
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn len(v: [f32; 3]) -> f32 { (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }
/// Build cloth verts/springs from a mesh (structural springs on edges).
pub fn cloth_from_mesh(mesh: &Mesh, mass: f32) -> Cloth {
    // Upstream `cloth_apply_vgroup`: without a mass vertex group the
    // goal is 0 (`defgoal` also defaults to 0); a goal >= SOFTGOALSNAP
    // from a pin group sets PINNED there, it does not snap in the step.
    let verts = mesh.vert_positions.iter().map(|&co| ClothVertex {
        x: co, xold: co, xrest: co, xconst: co, mass, goal: 0.0, ..Default::default()
    }).collect();
    let springs = mesh.edges.iter().map(|e| ClothSpring {
        ij: e[0], kl: e[1], mn: -1,
        restlen: len(sub(mesh.vert_positions[e[0] as usize], mesh.vert_positions[e[1] as usize])),
        spring_type: ClothSpringType::STRUCTURAL, lin_stiffness: 1.0,
        ..Default::default()
    }).collect();
    Cloth {
        verts, springs,
        primitive_num: mesh.corner_tris.len() as u32,
        edges: mesh.edges.clone(),
        edgeset: mesh.edges.iter().map(|e| OrderedEdge::new(e[0], e[1])).collect(),
        ..Default::default()
    }
}
/// BVH collision step: push verts out of collider spheres.
/// Returns the number of collisions resolved.
pub fn cloth_bvh_collision(
    _depsgraph: &Depsgraph, _ob: &Object, clmd: &mut ClothModifierData,
    colliders: &[([f32; 3], f32)], _step: f32, _dt: f32,
) -> i32 {
    let Some(cloth) = &mut clmd.cloth else { return 0 };
    let mut count = 0;
    for vert in &mut cloth.verts {
        if vert.flags.contains(ClothVertexFlag::NOOBJCOLL) { continue; }
        for &(center, radius) in colliders {
            let d = sub(vert.x, center);
            let dist = len(d);
            if dist > ALMOST_ZERO && dist < radius {
                for i in 0..3 { vert.x[i] = center[i] + d[i] / dist * radius; }
                vert.impulse_count += 1;
                count += 1;
            }
        }
    }
    count
}
pub fn cloth_free_modifier_extern(clmd: &mut ClothModifierData) { clmd.cloth = None; }
pub fn cloth_free_modifier(clmd: &mut ClothModifierData) { clmd.cloth = None; }
/// One cloth simulation step: gravity integration (Verlet) plus
/// structural spring relaxation; writes results to `vertex_cos`.
pub fn cloth_modifier_do(
    clmd: &mut ClothModifierData, _depsgraph: &Depsgraph, scene: &Scene,
    _ob: &Object, mesh: &Mesh, vertex_cos: &mut [[f32; 3]],
) {
    if clmd.cloth.is_none() {
        clmd.cloth = Some(Box::new(cloth_from_mesh(mesh, clmd.mass)));
    }
    let cloth = clmd.cloth.as_mut().unwrap();
    let dt = 1.0 / 24.0;
    for vert in &mut cloth.verts {
        if vert.flags.contains(ClothVertexFlag::PINNED) {
            vert.x = vert.xconst;
            continue;
        }
        let velocity = sub(vert.x, vert.xold);
        vert.xold = vert.x;
        for i in 0..3 {
            vert.x[i] += velocity[i] + clmd.gravity[i] * dt * dt;
        }
        // No goal snap here: upstream converts goal >= SOFTGOALSNAP to
        // the PINNED flag when applying the vertex group (handled above).
    }
    for _ in 0..clmd.quality.max(1) {
        for spring in &cloth.springs {
            if spring.flags.contains(ClothSpringFlag::DEACTIVATE) { continue; }
            let (a, b) = (spring.ij as usize, spring.kl as usize);
            if a >= cloth.verts.len() || b >= cloth.verts.len() { continue; }
            let delta = sub(cloth.verts[b].x, cloth.verts[a].x);
            let dist = len(delta).max(ALMOST_ZERO);
            let diff = (dist - spring.restlen) / dist * 0.5 * spring.lin_stiffness;
            let a_pinned = cloth.verts[a].flags.contains(ClothVertexFlag::PINNED);
            let b_pinned = cloth.verts[b].flags.contains(ClothVertexFlag::PINNED);
            for i in 0..3 {
                if !a_pinned { cloth.verts[a].x[i] += delta[i] * diff; }
                if !b_pinned { cloth.verts[b].x[i] -= delta[i] * diff; }
            }
        }
    }
    for vert in &mut cloth.verts {
        vert.v = [0, 1, 2].map(|i| (vert.x[i] - vert.xold[i]) / dt);
    }
    cloth.last_frame = scene.frame_current;
    for (out, vert) in vertex_cos.iter_mut().zip(cloth.verts.iter()) {
        *out = vert.x;
    }
}
pub fn cloth_uses_vgroup(clmd: &ClothModifierData) -> bool {
    !clmd.vgroup_mass_name.is_empty()
}
pub fn bvhtree_update_from_cloth(clmd: &mut ClothModifierData, _moving: bool, _self: bool) {
    if let Some(cloth) = &mut clmd.cloth {
        cloth.collision_positions = cloth.verts.iter().map(|v| v.x).collect();
    }
}
pub fn cloth_clear_cache(_ob: &Object, clmd: &mut ClothModifierData, framenr: f32) {
    clmd.cache_frame = framenr;
    if let Some(cloth) = &mut clmd.cloth {
        for vert in &mut cloth.verts {
            vert.x = vert.xrest;
            vert.xold = vert.xrest;
            vert.v = [0.0; 3];
        }
    }
}
/// Parallel-transport a hair frame from `dir_old` to `dir_new`
/// (rotation minimizing twist), applied to `mat` columns.
pub fn cloth_parallel_transport_hair_frame(
    mat: &mut [[f32; 3]; 3], dir_old: [f32; 3], dir_new: [f32; 3],
) {
    let normalize = |v: [f32; 3]| { let l = len(v); if l > 0.0 { [v[0] / l, v[1] / l, v[2] / l] } else { v } };
    let (a, b) = (normalize(dir_old), normalize(dir_new));
    let axis = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let sin = len(axis);
    let cos = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    if sin < ALMOST_ZERO { return; }
    let axis = [axis[0] / sin, axis[1] / sin, axis[2] / sin];
    // Rodrigues rotation of each basis column.
    for col in mat.iter_mut() {
        let cross = [axis[1] * col[2] - axis[2] * col[1],
                     axis[2] * col[0] - axis[0] * col[2],
                     axis[0] * col[1] - axis[1] * col[0]];
        let dot = axis[0] * col[0] + axis[1] * col[1] + axis[2] * col[2];
        for i in 0..3 {
            col[i] = col[i] * cos + cross[i] * sin + axis[i] * dot * (1.0 - cos);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cloth_step_and_pin() {
        let mesh = Mesh {
            vert_positions: vec![[0.0, 0.0, 1.0], [1.0, 0.0, 1.0]],
            edges: vec![[0, 1]], ..Default::default()
        };
        let mut clmd = ClothModifierData::default();
        let mut cos = [[0.0; 3]; 2];
        cloth_modifier_do(&mut clmd, &Depsgraph::default(), &Scene { frame_current: 1 },
            &Object::default(), &mesh, &mut cos);
        assert!(cos[0][2] < 1.0, "gravity pulls cloth down");
        let dist = len(sub(cos[1], cos[0]));
        assert!((dist - 1.0).abs() < 0.01, "spring keeps rest length");
        let mut mat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        cloth_parallel_transport_hair_frame(&mut mat, [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
        assert!((mat[2][1] - 1.0).abs() < 1e-6);
    }
}
