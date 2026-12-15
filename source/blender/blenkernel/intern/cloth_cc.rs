// Rust port of `source/blender/blenkernel/intern/cloth.cc`.
// Cloth object construction from a mesh: vertex-group application,
// spring network building (structural / shear / bending incl. angular
// bend springs across shared edges / sewing / goal / internal),
// spring stiffness + rest-length updates, shrink factors, hair-frame
// parallel transport, bounds tree over cloth tris, and an explicit
// Verlet step standing in for the solver call.
// Omitted (named): implicit solver, point-cache IO, collision
// response, effectors, hair bending-target dynamics, modifier
// evaluation/depsgraph plumbing.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/cloth.cc";
pub const ORIGINAL_LINES: u32 = 1919;
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};

pub type Vec3 = [f32;3];
pub type Mat3 = [[f32;3];3]; // column-major
fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross(a:Vec3,b:Vec3)->Vec3{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn len(a:Vec3)->f32{dot(a,a).sqrt()}
fn dist(a:Vec3,b:Vec3)->f32{len(sub(a,b))}
fn normalize(a:Vec3)->Vec3{let l=len(a);if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}
fn tri_normal(a:Vec3,b:Vec3,c:Vec3)->Vec3{normalize(cross(sub(b,a),sub(c,a)))}

pub const CLOTH_VERT_FLAG_PINNED: u32 = 1<<0;
pub const CLOTH_VERT_FLAG_NOSELFCOLL: u32 = 1<<1;
pub const CLOTH_VERT_FLAG_NOOBJCOLL: u32 = 1<<2;
pub const CLOTH_SPRING_STRUCTURAL: u32 = 1<<1;
pub const CLOTH_SPRING_SHEAR: u32 = 1<<2;
pub const CLOTH_SPRING_BENDING: u32 = 1<<3;
pub const CLOTH_SPRING_GOAL: u32 = 1<<4;
pub const CLOTH_SPRING_SEWING: u32 = 1<<5;
pub const CLOTH_SPRING_BENDING_HAIR: u32 = 1<<6;
pub const CLOTH_SPRING_INTERNAL: u32 = 1<<7;
pub const CLOTH_SPRING_FLAG_DEACTIVATE: u32 = 1<<0;
pub const FLAG_GOAL: u32 = 1<<3;
pub const FLAG_INTERNAL_SPRINGS: u32 = 1<<7;
pub const FLAG_INTERNAL_SPRINGS_NORMAL: u32 = 1<<9;
pub const FLAG_SEW: u32 = 1<<14;
pub const FLAG_DYNAMIC_BASEMESH: u32 = 1<<15;
pub const SOFTGOALSNAP: f32 = 0.9999;
pub const ALMOST_ZERO: f32 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BendingModel { Linear, Angular }

#[derive(Clone, Debug)]
pub struct SimParams {
    pub flags: u32,
    pub bending_model: BendingModel,
    pub defgoal: f32,
    pub shrink_min: f32, pub shrink_max: f32,
    pub avg_spring_len: f32,
    pub internal_spring_max_length: f32,
    pub internal_spring_max_diversion: f32,
    // 1-based vertex group indices, 0 = none.
    pub vgroup_mass: i32, pub vgroup_struct: i32, pub vgroup_shear: i32,
    pub vgroup_bend: i32, pub vgroup_shrink: i32, pub vgroup_intern: i32,
    pub vgroup_pressure: i32,
    pub struct_stiff: f32, pub shear_stiff: f32, pub bend_stiff: f32,
    pub internal_stiff: f32,
    pub mass: f32, pub gravity: Vec3, pub time_scale: f32,
}
impl Default for SimParams {
    fn default() -> Self { Self {
        flags: FLAG_INTERNAL_SPRINGS_NORMAL,
        bending_model: BendingModel::Linear, defgoal: 0.0,
        shrink_min: 0.0, shrink_max: 0.0, avg_spring_len: 0.0,
        internal_spring_max_length: 0.0, internal_spring_max_diversion: 0.0,
        vgroup_mass:0, vgroup_struct:0, vgroup_shear:0, vgroup_bend:0,
        vgroup_shrink:0, vgroup_intern:0, vgroup_pressure:0,
        struct_stiff:15.0, shear_stiff:5.0, bend_stiff:0.5,
        internal_stiff:1.0, mass:0.3, gravity:[0.0,0.0,-9.81],
        time_scale:1.0 } }
}
#[derive(Clone, Debug, Default)]
pub struct CollParams {
    pub self_collision: bool, pub object_collision: bool,
    pub vgroup_selfcol: i32, pub vgroup_objcol: i32,
    pub epsilon: f32,
}

#[derive(Clone, Debug)]
pub struct ClothVertex {
    pub x: Vec3, pub xold: Vec3, pub xrest: Vec3, pub v: Vec3,
    pub goal: f32, pub flags: u32,
    pub struct_stiff: f32, pub shear_stiff: f32, pub bend_stiff: f32,
    pub internal_stiff: f32, pub shrink_factor: f32,
    pub pressure_factor: f32, pub avg_spring_len: f32,
    pub spring_count: u32, pub mass: f32,
}
impl Default for ClothVertex {
    fn default() -> Self { Self {
        x:[0.0;3], xold:[0.0;3], xrest:[0.0;3], v:[0.0;3], goal:0.0,
        flags:0, struct_stiff:0.0, shear_stiff:0.0, bend_stiff:0.0,
        internal_stiff:0.0, shrink_factor:0.0, pressure_factor:1.0,
        avg_spring_len:0.0, spring_count:0, mass:1.0 } }
}

#[derive(Clone, Debug)]
pub struct ClothSpring {
    pub ij: usize, pub kl: usize, // ordered: ij < kl
    pub spring_type: u32, pub flags: u32,
    pub restlen: f32, pub restang: f32,
    pub lin_stiffness: f32, pub ang_stiffness: f32,
    /// Bending: opposite verts of the two faces sharing edge ij-kl.
    pub pa: Option<usize>, pub pb: Option<usize>,
    pub la: f32, pub lb: f32,
}
impl ClothSpring {
    fn new(v0: usize, v1: usize, spring_type: u32) -> Self {
        let (ij,kl) = if v0 < v1 { (v0,v1) } else { (v1,v0) };
        Self { ij, kl, spring_type, flags:0, restlen:0.0, restang:0.0,
               lin_stiffness:0.0, ang_stiffness:0.0,
               pa:None, pb:None, la:0.0, lb:0.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MeshInput {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[usize;2]>,
    /// Faces as corner-vert lists.
    pub faces: Vec<Vec<usize>>,
    pub corner_tris: Vec<[usize;3]>, // vert indices directly
    /// Per-vertex (group_index_0based, weight) deform weights.
    pub deform_weights: Vec<Vec<(i32,f32)>>,
    pub loose_edges: Vec<bool>,
}

#[derive(Clone, Debug, Default)]
pub struct Cloth {
    pub verts: Vec<ClothVertex>,
    pub springs: Vec<ClothSpring>,
    pub vert_tris: Vec<[usize;3]>,
    pub primitive_num: usize,
    pub sew_edge_graph: HashSet<(usize,usize)>,
    pub edgeset: HashSet<(usize,usize)>,
    pub bounds: Option<([f32;3],[f32;3])>,
}
#[derive(Clone, Debug, Default)]
pub struct ClothModifier {
    pub cloth: Option<Cloth>,
    pub sim: SimParams,
    pub coll: CollParams,
    pub cache_cleared_frame: Option<f32>,
    pub error: Option<String>,
}

pub fn shrink_factor(sim: &SimParams, verts: &[ClothVertex],
                     i1: usize, i2: usize) -> f32 {
    let base = 1.0 - sim.shrink_min;
    let delta = sim.shrink_min - sim.shrink_max;
    let k1 = base + delta*verts[i1].shrink_factor;
    let k2 = base + delta*verts[i2].shrink_factor;
    (k1*k2).sqrt()
}
pub fn uses_vgroup(sim: &SimParams, coll: &CollParams) -> bool {
    (coll.self_collision && coll.vgroup_selfcol > 0)
        || (coll.object_collision && coll.vgroup_objcol > 0)
        || sim.vgroup_pressure > 0 || sim.vgroup_struct > 0
        || sim.vgroup_bend > 0 || sim.vgroup_shrink > 0
        || sim.vgroup_intern > 0 || sim.vgroup_mass > 0
        || sim.vgroup_shear > 0
}
/// `cloth_apply_vgroup`.
pub fn apply_vgroup(cloth: &mut Cloth, sim: &SimParams, coll: &CollParams,
                    deform_weights: &[Vec<(i32,f32)>]) {
    if !uses_vgroup(sim, coll) { return; }
    for (i, vert) in cloth.verts.iter_mut().enumerate() {
        vert.goal = if sim.vgroup_mass > 0 { sim.defgoal } else { 0.0 };
        vert.shrink_factor = 0.0;
        vert.flags &= !(CLOTH_VERT_FLAG_PINNED | CLOTH_VERT_FLAG_NOSELFCOLL
                        | CLOTH_VERT_FLAG_NOOBJCOLL);
        let Some(weights) = deform_weights.get(i) else { continue };
        for &(def_nr, weight) in weights {
            if def_nr == sim.vgroup_mass - 1 {
                vert.goal = weight.powi(4);
                if vert.goal >= SOFTGOALSNAP {
                    vert.flags |= CLOTH_VERT_FLAG_PINNED;
                }
            }
            if def_nr == sim.vgroup_struct - 1 { vert.struct_stiff = weight; }
            if def_nr == sim.vgroup_shear - 1 { vert.shear_stiff = weight; }
            if def_nr == sim.vgroup_bend - 1 { vert.bend_stiff = weight; }
            if def_nr == coll.vgroup_selfcol - 1 && weight > 0.0 {
                vert.flags |= CLOTH_VERT_FLAG_NOSELFCOLL;
            }
            if def_nr == coll.vgroup_objcol - 1 && weight > 0.0 {
                vert.flags |= CLOTH_VERT_FLAG_NOOBJCOLL;
            }
            if def_nr == sim.vgroup_shrink - 1 { vert.shrink_factor = weight; }
            if def_nr == sim.vgroup_intern - 1 { vert.internal_stiff = weight; }
            if def_nr == sim.vgroup_pressure - 1 { vert.pressure_factor = weight; }
        }
    }
}

/// `cloth_bend_poly_dir`: normal of the triangle (edge[0], edge[1],
/// centroid of the polygon). Here the polygon is the face triangle
/// (edge[0], edge[1], opp), the only verts this model stores.
pub fn bend_poly_dir(positions: &[Vec3], edge: [usize;2], opp: usize) -> Vec3 {
    let cent = scale(add(add(positions[edge[0]], positions[edge[1]]),
                         positions[opp]), 1.0/3.0);
    tri_normal(positions[edge[0]], positions[edge[1]], cent)
}
/// `cloth_spring_angle`: signed angle between the two face normals,
/// atan2(sin, cos) about the edge vector ij-kl. Coplanar faces: 0.
pub fn spring_angle(positions: &[Vec3], ij: usize, kl: usize,
                    pa: usize, pb: usize) -> f32 {
    let da = bend_poly_dir(positions, [kl,ij], pa);
    let db = bend_poly_dir(positions, [ij,kl], pb);
    let vec_e = normalize(sub(positions[ij], positions[kl]));
    let cos = dot(da,db);
    let sin = dot(cross(da,db), vec_e);
    sin.atan2(cos)
}

fn ordered(a: usize, b: usize) -> (usize,usize) {
    if a < b { (a,b) } else { (b,a) } }

/// `cloth_build_springs`: structural from edges (sewing for loose edges
/// when enabled), shear diagonals + bending across polygon diagonals /
/// shared edges, goal springs, internal springs to opposite surface.
pub fn build_springs(cloth: &mut Cloth, sim: &mut SimParams, mesh: &MeshInput)
    -> bool {
    if mesh.edges.is_empty() { return false; }
    cloth.springs.clear();
    cloth.sew_edge_graph.clear();
    let rest: Vec<Vec3> = cloth.verts.iter().map(|v| v.xrest).collect();
    let stiff = |verts: &[ClothVertex], a: usize, b: usize,
                 pick: fn(&ClothVertex)->f32| (pick(&verts[a])+pick(&verts[b]))/2.0;

    // Internal springs first (upstream order).
    if sim.flags & FLAG_INTERNAL_SPRINGS != 0 && !mesh.faces.is_empty() {
        let normals = vert_normals(mesh);
        let mut pairs: HashSet<(usize,usize)> = HashSet::new();
        for i in 0..mesh.positions.len() {
            if let Some(target) = find_internal_spring_target(
                mesh, &normals, i, sim.internal_spring_max_length,
                sim.internal_spring_max_diversion,
                sim.flags & FLAG_INTERNAL_SPRINGS_NORMAL != 0) {
                if !pairs.insert(ordered(i,target)) { continue; }
                let mut s = ClothSpring::new(i, target, CLOTH_SPRING_INTERNAL);
                s.restlen = dist(rest[s.kl], rest[s.ij])
                    * shrink_factor(sim, &cloth.verts, s.ij, s.kl);
                s.lin_stiffness = stiff(&cloth.verts, s.ij, s.kl,
                                        |v| v.internal_stiff);
                cloth.springs.push(s);
            }
        }
    }

    // Structural / sewing.
    sim.avg_spring_len = 0.0;
    for v in cloth.verts.iter_mut() { v.avg_spring_len = 0.0; v.spring_count = 0; }
    let mut struct_real = 0u32;
    for (i,e) in mesh.edges.iter().enumerate() {
        let loose = mesh.loose_edges.get(i).copied().unwrap_or(false);
        if sim.flags & FLAG_SEW != 0 && loose {
            let mut s = ClothSpring::new(e[0], e[1], CLOTH_SPRING_SEWING);
            s.restlen = 0.0; s.lin_stiffness = 1.0;
            cloth.sew_edge_graph.insert((e[0],e[1]));
            cloth.springs.push(s);
        } else {
            let mut s = ClothSpring::new(e[0], e[1], CLOTH_SPRING_STRUCTURAL);
            s.restlen = dist(rest[s.kl], rest[s.ij])
                * shrink_factor(sim, &cloth.verts, s.ij, s.kl);
            s.lin_stiffness = stiff(&cloth.verts, s.ij, s.kl,
                                    |v| v.struct_stiff);
            sim.avg_spring_len += s.restlen;
            for idx in [s.ij, s.kl] {
                cloth.verts[idx].avg_spring_len += s.restlen;
                cloth.verts[idx].spring_count += 1;
            }
            struct_real += 1;
            cloth.springs.push(s);
        }
    }
    if struct_real > 0 { sim.avg_spring_len /= struct_real as f32; }
    for v in cloth.verts.iter_mut() {
        if v.spring_count > 0 {
            v.avg_spring_len = v.avg_spring_len*0.49/v.spring_count as f32;
        }
    }
    cloth.edgeset = mesh.edges.iter().map(|e| ordered(e[0],e[1])).collect();

    // Shear + bending from polygon diagonals (quads and n-gons).
    let mut diagonal_springs: HashSet<(usize,usize)> = HashSet::new();
    for face in &mesh.faces {
        if face.len() <= 3 { continue; }
        for j in 1..face.len()-1 {
            for k in j+2..face.len() {
                let (a,b) = (face[j], face[k]);
                if !diagonal_springs.insert(ordered(a,b)) { continue; }
                add_shear_bend_spring(cloth, sim, &rest, a, b);
            }
            if j > 1 {
                let (a,b) = (face[0], face[j]);
                if diagonal_springs.insert(ordered(a,b)) {
                    add_shear_bend_spring(cloth, sim, &rest, a, b);
                }
            }
        }
    }

    // Angular bending springs across interior edges shared by two faces;
    // linear model instead links the two opposite verts directly.
    let edge_faces = edge_face_map(mesh);
    for ((a,b), opps) in &edge_faces {
        if opps.len() != 2 { continue; }
        let (pa,pb) = (opps[0], opps[1]);
        if sim.bending_model == BendingModel::Angular {
            // Attach to the structural spring of this edge.
            if let Some(s) = cloth.springs.iter_mut().find(|s|
                s.spring_type & CLOTH_SPRING_STRUCTURAL != 0
                && s.ij == *a && s.kl == *b) {
                s.spring_type |= CLOTH_SPRING_BENDING;
                s.pa = Some(pa); s.pb = Some(pb);
                s.restang = spring_angle(&rest, *a, *b, pa, pb);
                s.ang_stiffness = stiff(&cloth.verts, *a, *b, |v| v.bend_stiff);
                s.la = dist(rest[pa], scale(add(rest[*a],rest[*b]),0.5));
                s.lb = dist(rest[pb], scale(add(rest[*a],rest[*b]),0.5));
            }
        } else if diagonal_springs.insert(ordered(pa,pb)) {
            let mut s = ClothSpring::new(pa, pb, CLOTH_SPRING_BENDING);
            s.restlen = dist(rest[s.kl], rest[s.ij])
                * shrink_factor(sim, &cloth.verts, s.ij, s.kl);
            s.lin_stiffness = stiff(&cloth.verts, s.ij, s.kl, |v| v.bend_stiff);
            cloth.springs.push(s);
        }
    }

    // Goal springs (one per vertex, to its rest position).
    if sim.flags & FLAG_GOAL != 0 {
        for i in 0..cloth.verts.len() {
            let mut s = ClothSpring::new(i, i, CLOTH_SPRING_GOAL);
            s.ij = i; s.kl = i;
            cloth.springs.push(s);
        }
    }
    true
}
fn add_shear_bend_spring(cloth: &mut Cloth, sim: &SimParams, rest: &[Vec3],
                          a: usize, b: usize) {
    let mut s = ClothSpring::new(a, b, CLOTH_SPRING_SHEAR);
    if sim.bending_model == BendingModel::Angular {
        s.spring_type |= CLOTH_SPRING_BENDING;
    }
    s.restlen = dist(rest[s.kl], rest[s.ij])
        * shrink_factor(sim, &cloth.verts, s.ij, s.kl);
    s.lin_stiffness = (cloth.verts[s.ij].shear_stiff
                       + cloth.verts[s.kl].shear_stiff)/2.0;
    cloth.springs.push(s);
}
fn edge_face_map(mesh: &MeshInput) -> HashMap<(usize,usize), Vec<usize>> {
    let mut map: HashMap<(usize,usize), Vec<usize>> = HashMap::new();
    for face in &mesh.faces {
        for i in 0..face.len() {
            let a = face[i]; let b = face[(i+1)%face.len()];
            // Opposite vertex: for tris exact; for quads the remaining
            // corner not on the edge (first such).
            if let Some(&opp) = face.iter().find(|&&v| v != a && v != b) {
                map.entry(ordered(a,b)).or_default().push(opp);
            }
        }
    }
    map
}
pub fn vert_normals(mesh: &MeshInput) -> Vec<Vec3> {
    let mut normals = vec![[0.0;3]; mesh.positions.len()];
    for tri in &mesh.corner_tris {
        let n = cross(sub(mesh.positions[tri[1]], mesh.positions[tri[0]]),
                      sub(mesh.positions[tri[2]], mesh.positions[tri[0]]));
        for &v in tri { normals[v] = add(normals[v], n); }
    }
    normals.iter().map(|&n| normalize(n)).collect()
}
/// Nearest vertex in the -normal direction within length/diversion
/// limits (`find_internal_spring_target_vertex`, deterministic variant).
pub fn find_internal_spring_target(mesh: &MeshInput, normals: &[Vec3],
                                   vert: usize, max_length: f32,
                                   max_diversion: f32,
                                   use_normal: bool) -> Option<usize> {
    let origin = mesh.positions[vert];
    let dir = scale(normals[vert], -1.0);
    let mut best: Option<(usize,f32)> = None;
    for (i,&p) in mesh.positions.iter().enumerate() {
        if i == vert { continue; }
        let delta = sub(p, origin);
        let d = len(delta);
        if d == 0.0 || (max_length > 0.0 && d > max_length) { continue; }
        if use_normal {
            // Diversion: angle between -normal and delta.
            let cos = dot(normalize(delta), dir);
            if cos < max_diversion.cos() { continue; }
            // Opposite-facing surface.
            if dot(normals[i], normals[vert]) > 0.0 { continue; }
        }
        if best.map_or(true, |(_,bd)| d < bd) { best = Some((i,d)); }
    }
    best.map(|(i,_)| i)
}

/// `cloth_update_springs`: refresh stiffness from vertex values; goal
/// springs activate only for unpinned verts with goal > 0.
pub fn update_springs(cloth: &mut Cloth, sim: &SimParams) {
    for s in cloth.springs.iter_mut() {
        s.lin_stiffness = 0.0;
        let (a,b) = (&cloth.verts[s.ij], &cloth.verts[s.kl]);
        if sim.bending_model == BendingModel::Angular
            && s.spring_type & CLOTH_SPRING_BENDING != 0 {
            s.ang_stiffness = (a.bend_stiff + b.bend_stiff)/2.0;
        }
        if s.spring_type & CLOTH_SPRING_STRUCTURAL != 0 {
            s.lin_stiffness = (a.struct_stiff + b.struct_stiff)/2.0;
        } else if s.spring_type & CLOTH_SPRING_SHEAR != 0 {
            s.lin_stiffness = (a.shear_stiff + b.shear_stiff)/2.0;
        } else if s.spring_type == CLOTH_SPRING_BENDING {
            s.lin_stiffness = (a.bend_stiff + b.bend_stiff)/2.0;
        } else if s.spring_type & CLOTH_SPRING_INTERNAL != 0 {
            s.lin_stiffness = (a.internal_stiff + b.internal_stiff)/2.0;
        } else if s.spring_type == CLOTH_SPRING_BENDING_HAIR {
            s.lin_stiffness = (a.bend_stiff + b.bend_stiff)/2.0;
        } else if s.spring_type == CLOTH_SPRING_GOAL {
            let v = &cloth.verts[s.ij];
            if v.flags & CLOTH_VERT_FLAG_PINNED == 0 && v.goal > ALMOST_ZERO {
                s.flags &= !CLOTH_SPRING_FLAG_DEACTIVATE;
            } else {
                s.flags |= CLOTH_SPRING_FLAG_DEACTIVATE;
            }
        }
    }
}
/// `cloth_update_verts`: rest positions from mesh (world transform
/// applied by caller / identity here via matrix columns).
pub fn update_verts(cloth: &mut Cloth, positions: &[Vec3],
                    object_to_world: Option<&[[f32;4];4]>) {
    for (vert,&p) in cloth.verts.iter_mut().zip(positions) {
        vert.xrest = match object_to_world {
            Some(m) => [0,1,2].map(|r| m[0][r]*p[0]+m[1][r]*p[1]
                                      +m[2][r]*p[2]+m[3][r]),
            None => p,
        };
    }
}
pub fn make_rest_positions(cloth: &Cloth) -> Vec<Vec3> {
    cloth.verts.iter().map(|v| v.xrest).collect()
}
/// `cloth_update_spring_lengths`.
pub fn update_spring_lengths(cloth: &mut Cloth, sim: &mut SimParams) {
    let rest: Vec<Vec3> = cloth.verts.iter().map(|v| v.xrest).collect();
    sim.avg_spring_len = 0.0;
    for v in cloth.verts.iter_mut() { v.avg_spring_len = 0.0; }
    let mut struct_springs = 0u32;
    for s in cloth.springs.iter_mut() {
        if s.spring_type != CLOTH_SPRING_SEWING {
            let shrink = if s.spring_type & (CLOTH_SPRING_STRUCTURAL
                |CLOTH_SPRING_SHEAR|CLOTH_SPRING_BENDING
                |CLOTH_SPRING_INTERNAL) != 0 {
                shrink_factor(sim, &cloth.verts, s.ij, s.kl)
            } else { 1.0 };
            s.restlen = dist(rest[s.kl], rest[s.ij])*shrink;
            if s.spring_type & CLOTH_SPRING_BENDING != 0 {
                if let (Some(pa),Some(pb)) = (s.pa, s.pb) {
                    s.restang = spring_angle(&rest, s.ij, s.kl, pa, pb);
                }
            }
        }
        if s.spring_type & CLOTH_SPRING_STRUCTURAL != 0 {
            sim.avg_spring_len += s.restlen;
            cloth.verts[s.ij].avg_spring_len += s.restlen;
            cloth.verts[s.kl].avg_spring_len += s.restlen;
            struct_springs += 1;
        }
    }
    if struct_springs > 0 { sim.avg_spring_len /= struct_springs as f32; }
    for v in cloth.verts.iter_mut() {
        if v.spring_count > 0 {
            v.avg_spring_len = v.avg_spring_len*0.49/v.spring_count as f32;
        }
    }
}

/// `cloth_from_mesh` + `cloth_from_object` construction path.
pub fn cloth_from_object(sim: &mut SimParams, coll: &CollParams,
                         mesh: &MeshInput) -> Result<Cloth, String> {
    if mesh.positions.is_empty() { return Err("no mesh".into()); }
    let mut cloth = Cloth {
        verts: mesh.positions.iter().map(|&p| ClothVertex {
            x:p, xold:p, xrest:p,
            struct_stiff: sim.struct_stiff, shear_stiff: sim.shear_stiff,
            bend_stiff: sim.bend_stiff, internal_stiff: sim.internal_stiff,
            mass: sim.mass, ..Default::default()
        }).collect(),
        vert_tris: mesh.corner_tris.clone(),
        primitive_num: mesh.corner_tris.len(),
        ..Default::default()
    };
    apply_vgroup(&mut cloth, sim, coll, &mesh.deform_weights);
    if !build_springs(&mut cloth, sim, mesh) {
        return Err("failed to build springs".into());
    }
    update_springs(&mut cloth, sim);
    Ok(cloth)
}
/// `cloth_to_object`: world -> object space positions.
pub fn cloth_to_object(cloth: &Cloth, world_to_object: &[[f32;4];4]) -> Vec<Vec3> {
    cloth.verts.iter().map(|v| {
        [0,1,2].map(|r| world_to_object[0][r]*v.x[0]
                       + world_to_object[1][r]*v.x[1]
                       + world_to_object[2][r]*v.x[2]
                       + world_to_object[3][r])
    }).collect()
}
pub fn free_modifier(md: &mut ClothModifier) { md.cloth = None; }
pub fn clear_cache(md: &mut ClothModifier, framenr: f32) {
    md.cache_cleared_frame = Some(framenr);
}

/// Bounds over cloth tris expanded by epsilon (`bvhtree_build_from_cloth`
/// / update; full BVH omitted, bounds + tri list retained).
pub fn bvhtree_build_from_cloth(cloth: &mut Cloth, epsilon: f32) {
    update_bounds(cloth, epsilon);
}
pub fn bvhtree_update_from_cloth(cloth: &mut Cloth, epsilon: f32) {
    update_bounds(cloth, epsilon);
}
fn update_bounds(cloth: &mut Cloth, epsilon: f32) {
    if cloth.verts.is_empty() { cloth.bounds = None; return; }
    let mut min = [f32::INFINITY;3];
    let mut max = [f32::NEG_INFINITY;3];
    for v in &cloth.verts {
        for i in 0..3 {
            min[i] = min[i].min(v.x[i]-epsilon);
            max[i] = max[i].max(v.x[i]+epsilon);
        }
    }
    cloth.bounds = Some((min,max));
}

/// Rotation matrix taking dir_old to dir_new (Rodrigues).
pub fn rotation_between_vecs(dir_old: Vec3, dir_new: Vec3) -> Mat3 {
    let a = normalize(dir_old); let b = normalize(dir_new);
    let v = cross(a,b);
    let c = dot(a,b);
    if len(v) < 1e-8 {
        if c > 0.0 { return [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]; }
        // 180 degrees about any perpendicular axis.
        let axis = normalize(cross(a, if a[0].abs() < 0.9 {
            [1.0,0.0,0.0] } else { [0.0,1.0,0.0] }));
        return axis_angle_mat3(axis, std::f32::consts::PI);
    }
    axis_angle_mat3(normalize(v), c.clamp(-1.0,1.0).acos())
}
pub fn axis_angle_mat3(axis: Vec3, angle: f32) -> Mat3 {
    let (s,c) = angle.sin_cos();
    let t = 1.0-c;
    let [x,y,z] = axis;
    // Column-major.
    [[t*x*x+c,     t*x*y+s*z,   t*x*z-s*y],
     [t*x*y-s*z,   t*y*y+c,     t*y*z+s*x],
     [t*x*z+s*y,   t*y*z-s*x,   t*z*z+c]]
}
pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0;3];3];
    for col in 0..3 { for row in 0..3 {
        r[col][row] = (0..3).map(|k| a[k][row]*b[col][k]).sum();
    } }
    r
}
/// `cloth_parallel_transport_hair_frame`.
pub fn parallel_transport_hair_frame(mat: &mut Mat3, dir_old: Vec3, dir_new: Vec3) {
    let rot = rotation_between_vecs(dir_old, dir_new);
    *mat = mat3_mul(&rot, mat);
}

/// Explicit step (Verlet + spring relaxation iterations) standing in for
/// do_step_cloth's implicit solve. Pinned verts stay at rest; goal
/// springs pull toward rest by goal weight.
pub fn do_step_cloth(cloth: &mut Cloth, sim: &SimParams, dt: f32,
                     iterations: usize) {
    let dt = dt*sim.time_scale;
    for v in cloth.verts.iter_mut() {
        if v.flags & CLOTH_VERT_FLAG_PINNED != 0 {
            v.x = v.xrest; v.xold = v.xrest; v.v = [0.0;3];
            continue;
        }
        let accel = sim.gravity;
        let next = add(add(v.x, sub(v.x, v.xold)), scale(accel, dt*dt));
        v.xold = v.x;
        v.x = next;
    }
    for _ in 0..iterations {
        for s in &cloth.springs {
            if s.flags & CLOTH_SPRING_FLAG_DEACTIVATE != 0 { continue; }
            if s.spring_type == CLOTH_SPRING_GOAL {
                let v = &mut cloth.verts[s.ij];
                if v.flags & CLOTH_VERT_FLAG_PINNED == 0 {
                    let pull = scale(sub(v.xrest, v.x), v.goal.clamp(0.0,1.0));
                    v.x = add(v.x, pull);
                }
                continue;
            }
            if s.ij == s.kl { continue; }
            let (pa,pb) = (cloth.verts[s.ij].x, cloth.verts[s.kl].x);
            let delta = sub(pb,pa);
            let d = len(delta);
            if d == 0.0 { continue; }
            let stiffness = (s.lin_stiffness/15.0).clamp(0.0,1.0);
            let diff = (d - s.restlen)/d*0.5*stiffness;
            let corr = scale(delta, diff);
            let pin_a = cloth.verts[s.ij].flags & CLOTH_VERT_FLAG_PINNED != 0;
            let pin_b = cloth.verts[s.kl].flags & CLOTH_VERT_FLAG_PINNED != 0;
            if !pin_a { cloth.verts[s.ij].x = add(pa, corr); }
            if !pin_b { cloth.verts[s.kl].x = sub(pb, corr); }
        }
        for v in cloth.verts.iter_mut() {
            if v.flags & CLOTH_VERT_FLAG_PINNED != 0 { v.x = v.xrest; }
        }
    }
    for v in cloth.verts.iter_mut() {
        v.v = if dt > 0.0 { scale(sub(v.x, v.xold), 1.0/dt) } else { [0.0;3] };
    }
    update_bounds(cloth, 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> MeshInput {
        MeshInput {
            positions: vec![[0.0,0.0,0.0],[1.0,0.0,0.0],
                            [1.0,1.0,0.0],[0.0,1.0,0.0]],
            edges: vec![[0,1],[1,2],[2,3],[3,0]],
            faces: vec![vec![0,1,2,3]],
            corner_tris: vec![[0,1,2],[0,2,3]],
            deform_weights: vec![vec![];4],
            loose_edges: vec![false;4],
        }
    }
    #[test]
    fn quad_springs() {
        let mut sim = SimParams::default();
        let cloth = cloth_from_object(&mut sim, &CollParams::default(),
                                      &quad_mesh()).unwrap();
        let count = |t:u32| cloth.springs.iter()
            .filter(|s| s.spring_type & t != 0).count();
        assert_eq!(count(CLOTH_SPRING_STRUCTURAL), 4);
        assert_eq!(count(CLOTH_SPRING_SHEAR), 2); // both diagonals
        assert!((sim.avg_spring_len-1.0).abs() < 1e-6);
        for s in &cloth.springs { assert!(s.ij <= s.kl); }
    }
    #[test]
    fn two_tri_angular_bend() {
        let mut mesh = quad_mesh();
        mesh.edges.push([0,2]);
        mesh.faces = vec![vec![0,1,2], vec![0,2,3]];
        mesh.loose_edges = vec![false;5];
        let mut sim = SimParams { bending_model: BendingModel::Angular,
                                  ..Default::default() };
        let cloth = cloth_from_object(&mut sim, &CollParams::default(),
                                      &mesh).unwrap();
        let bend: Vec<_> = cloth.springs.iter()
            .filter(|s| s.spring_type & CLOTH_SPRING_BENDING != 0
                        && s.pa.is_some()).collect();
        assert_eq!(bend.len(), 1);
        // Upstream cloth_spring_angle is the signed angle between face
        // normals (atan2), so coplanar tris have restang 0, not PI.
        assert!(bend[0].restang.abs() < 1e-4, "{}", bend[0].restang);
        // Folded 90 degrees about edge 0-1: signed +PI/2.
        let folded = [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
        let ang = spring_angle(&folded, 0, 1, 2, 3);
        assert!((ang-std::f32::consts::FRAC_PI_2).abs() < 1e-5, "{ang}");
    }
    #[test]
    fn vgroup_pin_and_goal() {
        let mut mesh = quad_mesh();
        mesh.deform_weights[0] = vec![(0,1.0)];
        mesh.deform_weights[1] = vec![(0,0.5)];
        let mut sim = SimParams { vgroup_mass:1, flags: FLAG_GOAL,
                                  ..Default::default() };
        let cloth = cloth_from_object(&mut sim, &CollParams::default(),
                                      &mesh).unwrap();
        assert!(cloth.verts[0].flags & CLOTH_VERT_FLAG_PINNED != 0);
        assert!((cloth.verts[1].goal-0.0625).abs() < 1e-6);
        let goals: Vec<_> = cloth.springs.iter()
            .filter(|s| s.spring_type == CLOTH_SPRING_GOAL).collect();
        assert_eq!(goals.len(), 4);
        assert!(goals[0].flags & CLOTH_SPRING_FLAG_DEACTIVATE != 0);
        assert!(goals[1].flags & CLOTH_SPRING_FLAG_DEACTIVATE == 0);
    }
    #[test]
    fn sewing_loose_edge() {
        let mut mesh = quad_mesh();
        mesh.edges.push([0,2]);
        mesh.loose_edges = vec![false,false,false,false,true];
        let mut sim = SimParams { flags: FLAG_SEW, ..Default::default() };
        let cloth = cloth_from_object(&mut sim, &CollParams::default(),
                                      &mesh).unwrap();
        let sew: Vec<_> = cloth.springs.iter()
            .filter(|s| s.spring_type == CLOTH_SPRING_SEWING).collect();
        assert_eq!(sew.len(), 1);
        assert_eq!(sew[0].restlen, 0.0);
    }
    #[test]
    fn shrink_factor_geometric_mean() {
        let sim = SimParams { shrink_min:0.2, shrink_max:0.0,
                              ..Default::default() };
        let mut verts = vec![ClothVertex::default(), ClothVertex::default()];
        verts[0].shrink_factor = 0.0; // k=0.8
        verts[1].shrink_factor = 1.0; // k=1.0
        assert!((shrink_factor(&sim,&verts,0,1)-(0.8f32).sqrt()).abs()<1e-6);
    }
    #[test]
    fn step_falls_and_pins() {
        let mut sim = SimParams::default();
        let mut cloth = cloth_from_object(&mut sim, &CollParams::default(),
                                          &quad_mesh()).unwrap();
        cloth.verts[0].flags |= CLOTH_VERT_FLAG_PINNED;
        cloth.verts[1].flags |= CLOTH_VERT_FLAG_PINNED;
        for _ in 0..10 { do_step_cloth(&mut cloth, &sim, 1.0/60.0, 5); }
        assert_eq!(cloth.verts[0].x, [0.0,0.0,0.0]);
        assert!(cloth.verts[2].x[2] < 0.0, "free corner falls: {:?}", cloth.verts[2].x);
        // Structural spring length roughly preserved.
        let d = dist(cloth.verts[1].x, cloth.verts[2].x);
        assert!((d-1.0).abs() < 0.2, "{d}");
    }
    #[test]
    fn parallel_transport() {
        let mut mat = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
        parallel_transport_hair_frame(&mut mat, [0.0,0.0,1.0], [0.0,1.0,0.0]);
        // Z column now points along +Y.
        assert!((mat[2][1]-1.0).abs() < 1e-5, "{mat:?}");
    }
}
