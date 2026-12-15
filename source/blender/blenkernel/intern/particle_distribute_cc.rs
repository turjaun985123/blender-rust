//! Particle distribution: choosing where particles are born on a mesh.
//!
//! Rust counterpart of Blender's `particle_distribute.cc`. Parents are
//! assigned to emitter elements (verts, tessellated faces, volume, grid)
//! by cumulative-weight sampling, then given face-interpolation weights;
//! children are either scattered in a sphere around a parent or placed on
//! faces with nearest-parent interpolation weights. Self-contained: mesh,
//! RNG and nearest-neighbour search are local copies (the original uses
//! CustomData layers, BLI_rng and a KD-tree; threading is sequential here).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/particle_distribute.cc";
pub const ORIGINAL_LINES: usize = 1390;
pub const STATUS: &str = "written-partial: depsgraph/modifier-stack mesh acquisition, CustomData origindex/orco layers and task-pool threading replaced by caller-supplied mesh data and sequential execution; BLI_rng replaced by a local xorshift RNG (same seeding scheme, not bit-identical streams); KD-tree nearest search is exact brute force; BLI jitter relaxation is a simplified repulsion pass";

// ---------------------------------------------------------------------------
// DNA constants (verified against DNA_particle_types.h / BKE_particle.h)
// ---------------------------------------------------------------------------

pub mod part_from {
    pub const VERT: i16 = 0;
    pub const FACE: i16 = 1;
    pub const VOLUME: i16 = 2;
    pub const CHILD: i16 = 4;
}
pub mod part_distr {
    pub const JIT: i16 = 0;
    pub const RAND: i16 = 1;
    pub const GRID: i16 = 2;
}
pub mod part_flag {
    pub const TRAND: i32 = 1 << 7;
    pub const EDISTR: i32 = 1 << 8;
    pub const GRID_HEXAGONAL: i32 = 1 << 24;
    pub const GRID_INVERT: i32 = 1 << 26;
}
pub mod child_type {
    pub const PARTICLES: i16 = 1;
    pub const FACES: i16 = 2;
}
pub const PARS_UNEXIST: i16 = 1 << 0;
pub const DMCACHE_NOTFOUND: i32 = -1;
pub const DMCACHE_ISCHILD: i32 = -2;
/// RNG draws reserved per particle so threaded ranges stay reproducible.
pub const PSYS_RND_DIST_SKIP: usize = 3;

// ---------------------------------------------------------------------------
// Local types
// ---------------------------------------------------------------------------

pub type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParticleData {
    /// Emitter element index (vert or tessellated face), -1 when invalid.
    pub num: i32,
    pub num_dmcache: i32,
    /// Face interpolation weights (or grid position for grid distribution).
    pub fuv: [f32; 4],
    /// Depth below the surface for volume emission.
    pub foffset: f32,
    pub flag: i16,
    /// Reused as intersection counter during grid volume tests.
    pub hair_index: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChildParticle {
    pub num: i32,
    pub parent: i32,
    pub pa: [i32; 4],
    pub w: [f32; 4],
    pub fuv: [f32; 4],
    pub foffset: f32,
}
impl Default for ChildParticle {
    fn default() -> Self {
        Self { num: 0, parent: 0, pa: [0; 4], w: [0.0; 4], fuv: [0.0; 4], foffset: 0.0 }
    }
}

/// Tessellated face; `v4 == 0` marks a triangle (Blender convention).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MFace {
    pub v1: u32,
    pub v2: u32,
    pub v3: u32,
    pub v4: u32,
}
impl MFace {
    pub fn is_quad(&self) -> bool { self.v4 != 0 }
    pub fn verts(&self) -> [u32; 4] { [self.v1, self.v2, self.v3, self.v4] }
}

/// The emitter geometry distribution needs.
#[derive(Clone, Debug, Default)]
pub struct EmitterMesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub faces: Vec<MFace>,
    /// Original-element index per face/vert, for hair ordering.
    pub orig_index_face: Option<Vec<i32>>,
    pub orig_index_vert: Option<Vec<i32>>,
    /// Original coordinates per vert (already in object space).
    pub orco: Option<Vec<Vec3>>,
}

/// Subset of `ParticleSettings` used by distribution.
#[derive(Clone, Copy, Debug)]
pub struct DistributeSettings {
    pub flag: i32,
    pub from: i16,
    pub distr: i16,
    pub childtype: i16,
    pub is_hair: bool,
    pub parents: f32,
    pub userjit: i32,
    pub jitfac: f32,
    pub grid_res: i32,
    pub grid_rand: f32,
}
impl Default for DistributeSettings {
    fn default() -> Self {
        Self {
            flag: part_flag::EDISTR | part_flag::TRAND, from: part_from::FACE,
            distr: part_distr::JIT, childtype: 0, is_hair: false, parents: 0.0,
            userjit: 0, jitfac: 1.0, grid_res: 10, grid_rand: 0.0,
        }
    }
}

/// xorshift64* RNG standing in for BLI_rng.
#[derive(Clone, Copy, Debug)]
pub struct Rng {
    state: u64,
}
impl Rng {
    pub fn new(seed: u32) -> Self {
        let mut state = (seed as u64) | 1;
        state ^= state << 13;
        Self { state }
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn float(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn double(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn skip(&mut self, n: usize) {
        for _ in 0..n { self.next_u64(); }
    }
}

/// Per-particle random table access (`psys_frand`) for grid jitter.
pub fn psys_frand(seed: i32, n: i32) -> f32 {
    let mut h = (seed as u32).wrapping_mul(0x9E37_79B1) ^ (n as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    (h >> 8) as f32 / (1u32 << 24) as f32
}

// Vector helpers
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}
pub fn area_tri(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    0.5 * length(cross(sub(b, a), sub(c, a)))
}
pub fn area_quad(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> f32 {
    area_tri(a, b, c) + area_tri(a, c, d)
}

/// Ray/triangle intersection (Möller–Trumbore); returns distance along the
/// (not necessarily normalised) direction, or None.
pub fn ray_tri(origin: Vec3, dir: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    let e1 = sub(v1, v0);
    let e2 = sub(v2, v0);
    let p = cross(dir, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 { return None; }
    let inv = 1.0 / det;
    let t = sub(origin, v0);
    let u = dot(t, p) * inv;
    if !(0.0..=1.0).contains(&u) { return None; }
    let q = cross(t, e1);
    let v = dot(dir, q) * inv;
    if v < 0.0 || u + v > 1.0 { return None; }
    let dist = dot(e2, q) * inv;
    if dist >= 0.0 { Some(dist) } else { None }
}

// ---------------------------------------------------------------------------
// Children allocation and simple (spherical) children
// ---------------------------------------------------------------------------

/// Resize/reset the child array; empty when children are disabled.
pub fn alloc_child_particles(children: &mut Vec<ChildParticle>, childtype: i16, tot: usize) {
    if childtype == 0 {
        children.clear();
        return;
    }
    children.clear();
    children.resize(tot, ChildParticle::default());
}

/// Scatter `child_num` children per parent uniformly inside the unit
/// sphere (rejection sampling); the offset lives in `fuv`.
pub fn distribute_simple_children(
    children: &mut Vec<ChildParticle>,
    totpart: usize,
    child_num: usize,
    seed: i32,
    child_seed: i32,
) {
    alloc_child_particles(children, child_type::PARTICLES, child_num * totpart);
    let mut rng = Rng::new((31415926 + seed + child_seed) as u32);
    let mut idx = 0;
    for _ in 0..child_num {
        for p in 0..totpart {
            let cpa = &mut children[idx];
            idx += 1;
            cpa.parent = p as i32;
            loop {
                cpa.fuv = [
                    2.0 * rng.float() - 1.0,
                    2.0 * rng.float() - 1.0,
                    2.0 * rng.float() - 1.0,
                    0.0,
                ];
                if length([cpa.fuv[0], cpa.fuv[1], cpa.fuv[2]]) < 1.0 {
                    break;
                }
            }
            cpa.num = -1;
        }
    }
}

// ---------------------------------------------------------------------------
// Grid distribution
// ---------------------------------------------------------------------------

/// Fill `particles` (expected `res^3` entries) with a regular grid over the
/// mesh bounding box, flagging cells that touch the emitter as existing.
pub fn distribute_grid(mesh: &EmitterMesh, settings: &DistributeSettings, seed: i32,
                       particles: &mut [ParticleData]) {
    let res = settings.grid_res.max(1) as usize;
    let from = settings.from;
    let (mut min, mut max) = ([0.0f32; 3], [0.0f32; 3]);
    if !mesh.positions.is_empty() {
        min = mesh.positions[0];
        max = mesh.positions[0];
        for p in &mesh.positions[1..] {
            for a in 0..3 {
                min[a] = min[a].min(p[a]);
                max[a] = max[a].max(p[a]);
            }
        }
    }
    let delta = sub(max, min);
    // Dominant axis drives the cell size.
    let axis = (0..3).max_by(|&a, &b| delta[a].partial_cmp(&delta[b]).unwrap()).unwrap();
    let d = if res > 0 { delta[axis] / res as f32 } else { 0.0 };
    let mut size = [1usize; 3];
    if d > 0.0 {
        size[axis] = res;
        for a in 0..3 {
            if a != axis {
                size[a] = ((delta[a] / d).ceil() as usize).min(res).max(1);
            }
        }
    }
    for a in 0..3 {
        min[a] += if d < delta[a] { d * 0.5 } else { delta[a] * 0.5 };
    }

    let idx = |i: usize, j: usize, k: usize| (i * res + j) * res + k;
    for i in 0..res {
        for j in 0..res {
            for k in 0..res {
                if let Some(pa) = particles.get_mut(idx(i, j, k)) {
                    pa.fuv = [
                        min[0] + i as f32 * d,
                        min[1] + j as f32 * d,
                        min[2] + k as f32 * d,
                        0.0,
                    ];
                    pa.flag |= PARS_UNEXIST;
                    pa.hair_index = 0;
                }
            }
        }
    }

    if from == part_from::VERT {
        let base = [min[0] - d * 0.5, min[1] - d * 0.5, min[2] - d * 0.5];
        for pos in &mesh.positions {
            let mut cell = [0usize; 3];
            for a in 0..3 {
                let rel = if delta[a] != 0.0 { (pos[a] - base[a]) / delta[a] } else { 0.0 };
                cell[a] = ((rel * (size[a].saturating_sub(1)) as f32) as i32)
                    .clamp(0, res as i32 - 1) as usize;
            }
            if let Some(pa) = particles.get_mut(idx(cell[0], cell[1], cell[2])) {
                pa.flag &= !PARS_UNEXIST;
            }
        }
    } else if from == part_from::FACE || from == part_from::VOLUME {
        // Cast rays along each axis (face) or one axis (volume parity).
        let amax = if from == part_from::FACE { 3 } else { 1 };
        for a in 0..amax {
            let (a0mul, a1mul, a2mul) = match a {
                0 => (res * res, res, 1),
                1 => (res, 1, res * res),
                _ => (1, res * res, res),
            };
            for a1 in 0..size[(a + 1) % 3] {
                for a2 in 0..size[(a + 2) % 3] {
                    let base_idx = a1 * a1mul + a2 * a2mul;
                    if base_idx >= particles.len() { continue; }
                    let mut co1 = [particles[base_idx].fuv[0],
                                   particles[base_idx].fuv[1],
                                   particles[base_idx].fuv[2]];
                    co1[a] -= if d < delta[a] { d * 0.5 } else { delta[a] * 0.5 };
                    let mut co2 = co1;
                    co2[a] += delta[a] + 0.001 * d;
                    co1[a] -= 0.001 * d;
                    let dir = sub(co2, co1);

                    for face in &mesh.faces {
                        let v = face.verts();
                        let pos = |i: u32| mesh.positions[i as usize];
                        let mut hits: [Option<usize>; 2] = [None, None];
                        if let Some(lambda) = ray_tri(co1, dir, pos(v[0]), pos(v[1]), pos(v[2])) {
                            hits[0] = Some(base_idx + (lambda * size[a] as f32) as usize * a0mul);
                        }
                        if face.is_quad() && (hits[0].is_none() || from == part_from::VOLUME) {
                            if let Some(lambda) = ray_tri(co1, dir, pos(v[0]), pos(v[2]), pos(v[3])) {
                                hits[1] = Some(base_idx + (lambda * size[a] as f32) as usize * a0mul);
                            }
                        }
                        for (n, hit) in hits.iter().enumerate() {
                            if let Some(h) = hit {
                                if n == 1 && hits[0] == hits[1] { continue; }
                                if let Some(pa) = particles.get_mut(*h) {
                                    if from == part_from::FACE {
                                        pa.flag &= !PARS_UNEXIST;
                                    } else {
                                        pa.hair_index += 1;
                                    }
                                }
                            }
                        }
                    }

                    if from == part_from::VOLUME {
                        // Odd crossing count toggles inside/outside.
                        let mut inside = particles[base_idx].hair_index % 2;
                        if inside != 0 {
                            particles[base_idx].hair_index += 1;
                        }
                        for i in 0..size[0] {
                            let cell = base_idx + i * a0mul;
                            if cell >= particles.len() { break; }
                            if inside != 0 || particles[cell].hair_index % 2 != 0 {
                                particles[cell].flag &= !PARS_UNEXIST;
                            }
                            inside = (inside + particles[cell].hair_index) % 2;
                        }
                    }
                }
            }
        }
    }

    if settings.flag & part_flag::GRID_HEXAGONAL != 0 {
        for i in 0..res {
            for j in 0..res {
                for k in 0..res {
                    if let Some(pa) = particles.get_mut(idx(i, j, k)) {
                        if j % 2 == 1 { pa.fuv[0] += d * 0.5; }
                        if k % 2 == 1 {
                            pa.fuv[0] += d * 0.5;
                            pa.fuv[1] += d * 0.5;
                        }
                    }
                }
            }
        }
    }
    if settings.flag & part_flag::GRID_INVERT != 0 {
        for i in 0..size[0] {
            for j in 0..size[1] {
                for k in 0..size[2] {
                    if let Some(pa) = particles.get_mut(idx(i, j, k)) {
                        pa.flag ^= PARS_UNEXIST;
                    }
                }
            }
        }
    }
    if settings.grid_rand > 0.0 {
        let rfac = d * settings.grid_rand;
        for (p, pa) in particles.iter_mut().enumerate() {
            if pa.flag & PARS_UNEXIST != 0 { continue; }
            for a in 0..3 {
                pa.fuv[a] += rfac * (psys_frand(seed, p as i32 + 31 + a as i32) - 0.5);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Jitter sequences
// ---------------------------------------------------------------------------

/// Radical inverse in base 2 (van der Corput), the Hammersley second axis.
pub fn hammersley_1d(k: usize) -> f64 {
    let mut bits = k as u32;
    bits = bits.reverse_bits();
    bits as f64 / 4294967296.0
}

/// Hammersley point set with a random offset, `amount` added to the offset.
pub fn hammersley_create(n: usize, seed: i32, amount: f32) -> Vec<[f32; 2]> {
    let mut rng = Rng::new((31415926 + n as i32 + seed) as u32);
    let ofs = [rng.double() + amount as f64, rng.double() + amount as f64];
    (0..n).map(|k| [
        ((k as f64 / n.max(1) as f64 + ofs[0]) % 1.0) as f32,
        ((hammersley_1d(k) + ofs[1]) % 1.0) as f32,
    ]).collect()
}

/// Stratified jitter points relaxed by repulsion (simplified BLI jitter).
pub fn init_mv_jit(num: usize, seed2: i32, amount: f32) -> Vec<[f32; 2]> {
    if num == 0 { return Vec::new(); }
    let rad1 = 1.0 / (num as f32).sqrt();
    let rad3 = (num as f32).sqrt() / num as f32;
    let mut rng = Rng::new((31415926 + num as i32 + seed2) as u32);
    let mut jit = Vec::with_capacity(num);
    let mut x = 0.0f32;
    for i in 0..num {
        let mut p = [
            x + amount * rad1 * (0.5 - rng.float()),
            i as f32 / (2.0 * num as f32) + amount * rad1 * (0.5 - rng.float()),
        ];
        p[0] -= p[0].floor();
        p[1] -= p[1].floor();
        jit.push(p);
        x += rad3;
        x -= x.floor();
    }
    // Relaxation: push points apart (toroidal distance) a few rounds.
    for _ in 0..8 {
        let old = jit.clone();
        for i in 0..num {
            let mut push = [0.0f32; 2];
            for j in 0..num {
                if i == j { continue; }
                let mut d = [old[i][0] - old[j][0], old[i][1] - old[j][1]];
                for a in 0..2 {
                    if d[a] > 0.5 { d[a] -= 1.0; }
                    if d[a] < -0.5 { d[a] += 1.0; }
                }
                let dist2 = d[0] * d[0] + d[1] * d[1];
                if dist2 > 1e-9 && dist2 < rad1 * rad1 {
                    let w = (rad1 - dist2.sqrt()) / dist2.sqrt() * 0.25;
                    push[0] += d[0] * w;
                    push[1] += d[1] * w;
                }
            }
            jit[i][0] = (old[i][0] + push[0]).rem_euclid(1.0);
            jit[i][1] = (old[i][1] + push[1]).rem_euclid(1.0);
        }
    }
    jit
}

/// Convert a (u, v) sample on the unit square/triangle to face weights.
/// Triangles fold the square along the diagonal first, as upstream does.
pub fn psys_uv_to_w(u_in: f32, v_in: f32, quad: bool) -> [f32; 4] {
    let (mut u, mut v) = (u_in, v_in);
    if !quad {
        if u + v > 1.0 { v = 1.0 - v; } else { u = 1.0 - u; }
        // Barycentric weights on (0,0), (1,0), (1,1).
        return [1.0 - u, u - v, v, 0.0];
    }
    // Inverse bilinear interpolation on the unit square via Newton steps
    // from the centre; the square case converges immediately.
    let (mut s, mut t) = (u, v);
    for _ in 0..4 {
        // Bilinear point: ((1-s)(1-t), s(1-t), st, (1-s)t) over corners
        // (0,0),(1,0),(1,1),(0,1) gives position (s, t) exactly.
        let (px, py) = (s, t);
        let (dx, dy) = (u - px, v - py);
        s += dx;
        t += dy;
        if dx.abs() < 1e-7 && dy.abs() < 1e-7 { break; }
    }
    u = s;
    v = t;
    [(1.0 - u) * (1.0 - v), u * (1.0 - v), u * v, (1.0 - u) * v]
}

/// First index whose cumulative weight reaches `value`.
pub fn distribute_binary_search(sum: &[f32], value: f32) -> usize {
    let n = sum.len();
    if n <= 1 { return 0; }
    if sum[0] >= value { return 0; }
    if sum[n - 2] < value { return n - 1; }
    let (mut low, mut high) = (0usize, n - 1);
    while low < high {
        let mid = (low + high) / 2;
        if mid > 0 && sum[mid] >= value && sum[mid - 1] < value {
            return mid;
        }
        if sum[mid] > value {
            high = mid.saturating_sub(1);
        } else {
            low = mid + 1;
        }
    }
    low.min(n - 1)
}

// ---------------------------------------------------------------------------
// Per-particle emission placement
// ---------------------------------------------------------------------------

/// Shared distribution context (the original's ParticleThreadContext).
#[derive(Clone, Debug, Default)]
pub struct DistributeContext {
    pub distr: i16,
    pub cfrom: i16,
    /// Element index assigned to each particle/child.
    pub index: Vec<i32>,
    pub jit: Vec<[f32; 2]>,
    pub jitlevel: usize,
    pub jitoff: Vec<f32>,
    /// Parent positions in original space, for child nearest search.
    pub tree_positions: Vec<Vec3>,
}

fn face_uv_weights(ctx: &DistributeContext, mesh: &EmitterMesh, p: usize,
                   rng: &mut Rng, skip: &mut usize) -> [f32; 4] {
    let i = ctx.index[p] as usize;
    let quad = mesh.faces.get(i).map_or(false, |f| f.is_quad());
    match ctx.distr {
        part_distr::JIT => {
            if ctx.jitlevel <= 1 {
                if quad { psys_uv_to_w(0.5, 0.5, true) }
                else { psys_uv_to_w(1.0 / 3.0, 1.0 / 3.0, false) }
            } else {
                let offset = (ctx.jitoff.get(i).copied().unwrap_or(0.0) + p as f32)
                    % ctx.jitlevel as f32;
                if offset.is_nan() || ctx.jit.is_empty() {
                    [0.0; 4]
                } else {
                    let j = ctx.jit[(offset as usize).min(ctx.jit.len() - 1)];
                    psys_uv_to_w(j[0], j[1], quad)
                }
            }
        }
        part_distr::RAND => {
            let (u, v) = (rng.float(), rng.float());
            *skip = skip.saturating_sub(2);
            psys_uv_to_w(u, v, quad)
        }
        _ => [0.0; 4],
    }
}

pub fn distribute_from_verts_exec(ctx: &DistributeContext, mesh: &EmitterMesh,
                                  pa: &mut ParticleData, p: usize, rng: &mut Rng) {
    let mut skip = PSYS_RND_DIST_SKIP;
    pa.num = ctx.index[p];
    pa.fuv = [0.0; 4];
    if pa.num != DMCACHE_NOTFOUND && (pa.num as usize) < mesh.positions.len() {
        // First face containing the vertex gives its corner weight.
        for face in &mesh.faces {
            let verts = face.verts();
            if verts.contains(&(pa.num as u32)) {
                for (j, v) in verts.iter().enumerate() {
                    if *v == pa.num as u32 {
                        pa.fuv[j] = 1.0;
                        break;
                    }
                }
                break;
            }
        }
    }
    rng.skip(skip);
    skip = 0;
    let _ = skip;
}

pub fn distribute_from_faces_exec(ctx: &DistributeContext, mesh: &EmitterMesh,
                                  pa: &mut ParticleData, p: usize, rng: &mut Rng) {
    let mut skip = PSYS_RND_DIST_SKIP;
    pa.num = ctx.index[p];
    pa.fuv = face_uv_weights(ctx, mesh, p, rng, &mut skip);
    pa.foffset = 0.0;
    rng.skip(skip);
}

/// Interpolate position/normal on a face from weights.
pub fn interpolate_face(mesh: &EmitterMesh, face: &MFace, w: [f32; 4]) -> (Vec3, Vec3) {
    let verts = face.verts();
    let n = if face.is_quad() { 4 } else { 3 };
    let (mut co, mut nor) = ([0.0f32; 3], [0.0f32; 3]);
    for i in 0..n {
        let vi = verts[i] as usize;
        if vi < mesh.positions.len() {
            co = add(co, scale(mesh.positions[vi], w[i]));
        }
        if vi < mesh.normals.len() {
            nor = add(nor, scale(mesh.normals[vi], w[i]));
        }
    }
    (co, nor)
}

pub fn distribute_from_volume_exec(ctx: &DistributeContext, mesh: &EmitterMesh,
                                   pa: &mut ParticleData, p: usize, rng: &mut Rng) {
    let mut skip = PSYS_RND_DIST_SKIP;
    pa.num = ctx.index[p];
    pa.fuv = face_uv_weights(ctx, mesh, p, rng, &mut skip);
    pa.foffset = 0.0;
    let Some(face) = mesh.faces.get(pa.num as usize).copied() else {
        rng.skip(skip);
        return;
    };
    let (co, nor) = interpolate_face(mesh, &face, pa.fuv);
    let dir = scale(normalize(nor), -1.0);
    // Nearest opposite surface along the inward normal; birth halfway in.
    let mut min_d = f32::MAX;
    let mut intersect = false;
    for (i, f) in mesh.faces.iter().enumerate() {
        if i as i32 == pa.num { continue; }
        let v = f.verts();
        let pos = |j: u32| mesh.positions[j as usize];
        // Winding flipped so front faces point back at the emitter.
        if let Some(d) = ray_tri(co, dir, pos(v[1]), pos(v[2]), pos(v[0])) {
            if d < min_d { min_d = d; pa.foffset = d * 0.5; intersect = true; }
        }
        if f.is_quad() {
            if let Some(d) = ray_tri(co, dir, pos(v[3]), pos(v[0]), pos(v[2])) {
                if d < min_d { min_d = d; pa.foffset = d * 0.5; intersect = true; }
            }
        }
    }
    if !intersect {
        pa.foffset = 0.0;
    } else {
        match ctx.distr {
            part_distr::JIT => {
                if !ctx.jit.is_empty() && ctx.jitlevel > 0 {
                    pa.foffset *= ctx.jit[p % ctx.jit.len()][0];
                }
            }
            part_distr::RAND => {
                pa.foffset *= rng.float();
                skip = skip.saturating_sub(1);
            }
            _ => {}
        }
    }
    rng.skip(skip);
}

/// Nearest `n` points to `co`, as (index, squared distance), sorted.
pub fn find_nearest_n(positions: &[Vec3], co: Vec3, n: usize) -> Vec<(usize, f32)> {
    let mut all: Vec<(usize, f32)> = positions.iter().enumerate()
        .map(|(i, p)| (i, dot(sub(*p, co), sub(*p, co))))
        .collect();
    all.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    all.truncate(n);
    all
}

pub fn distribute_children_exec(ctx: &DistributeContext, mesh: &EmitterMesh,
                                cpa: &mut ChildParticle, p: usize, rng: &mut Rng) {
    let mut skip = PSYS_RND_DIST_SKIP;
    if ctx.index[p] < 0 {
        cpa.num = 0;
        cpa.fuv = [0.0; 4];
        cpa.pa = [0; 4];
        return;
    }
    let face = mesh.faces[ctx.index[p] as usize];
    let (u, v) = (rng.float(), rng.float());
    skip = skip.saturating_sub(2);
    cpa.fuv = psys_uv_to_w(u, v, face.is_quad());
    cpa.num = ctx.index[p];

    if !ctx.tree_positions.is_empty() {
        let (co, _) = interpolate_face(mesh, &face, cpa.fuv);
        let nearest = find_nearest_n(&ctx.tree_positions, co, 3);
        if !nearest.is_empty() {
            let maxd = nearest[nearest.len() - 1].1.sqrt();
            let mut totw = 0.0f32;
            for i in 0..4 {
                if i < nearest.len() {
                    cpa.pa[i] = nearest[i].0 as i32;
                    // Sharply falling weights favour the closest parent.
                    cpa.w[i] = if maxd > 0.0 {
                        2.0f32.powf(-6.0 * nearest[i].1.sqrt() / maxd)
                    } else { 1.0 };
                    totw += cpa.w[i];
                } else {
                    cpa.pa[i] = -1;
                    cpa.w[i] = 0.0;
                }
            }
            if totw > 0.0 {
                for w in &mut cpa.w { *w /= totw; }
            }
            cpa.parent = cpa.pa[0];
        }
    }
    rng.skip(skip);
}

pub fn exec_distribute_parent(ctx: &DistributeContext, mesh: &EmitterMesh, from: i16,
                              particles: &mut [ParticleData], begin: usize, seed: i32) {
    let mut rng = Rng::new((31415926 + seed) as u32);
    rng.skip(PSYS_RND_DIST_SKIP * begin);
    for p in begin..particles.len() {
        let mut pa = particles[p];
        match from {
            part_from::FACE => distribute_from_faces_exec(ctx, mesh, &mut pa, p, &mut rng),
            part_from::VOLUME => distribute_from_volume_exec(ctx, mesh, &mut pa, p, &mut rng),
            part_from::VERT => distribute_from_verts_exec(ctx, mesh, &mut pa, p, &mut rng),
            _ => {}
        }
        particles[p] = pa;
    }
}

pub fn exec_distribute_child(ctx: &DistributeContext, mesh: &EmitterMesh,
                             children: &mut [ChildParticle], begin: usize, seed: i32) {
    let mut rng = Rng::new((31415926 + seed) as u32);
    rng.skip(PSYS_RND_DIST_SKIP * begin);
    for p in begin..children.len() {
        let mut cpa = children[p];
        distribute_children_exec(ctx, mesh, &mut cpa, p, &mut rng);
        children[p] = cpa;
    }
}

/// Mark every particle/child as not emitted from anywhere.
pub fn distribute_invalid(particles: &mut [ParticleData], children: Option<&mut [ChildParticle]>) {
    if let Some(children) = children {
        for cpa in children.iter_mut() {
            cpa.fuv = [0.0; 4];
            cpa.foffset = 0.0;
            cpa.parent = 0;
            cpa.pa = [0; 4];
            cpa.num = -1;
        }
    } else {
        for pa in particles.iter_mut() {
            pa.fuv = [0.0; 4];
            pa.foffset = 0.0;
            pa.num = -1;
        }
    }
}

// ---------------------------------------------------------------------------
// Context initialisation: weights and element assignment
// ---------------------------------------------------------------------------

/// Inputs the caller resolves from the scene/depsgraph.
pub struct DistributeInput<'a> {
    pub settings: &'a DistributeSettings,
    pub mesh: &'a EmitterMesh,
    pub seed: i32,
    pub child_seed: i32,
    /// Density vertex-group weights per vert, when present.
    pub vgroup_density: Option<&'a [f32]>,
    /// Parent positions in original space (child-from-faces only).
    pub parent_orcos: Vec<Vec3>,
    pub totchild: usize,
}

pub enum DistributeOutcome {
    /// Context ready for exec_distribute_parent/child.
    Ready(DistributeContext),
    /// Nothing to distribute (already handled / invalid).
    Done,
}

/// Build the distribution context for `from`, assigning each of `totpart`
/// particles (or children) an emitter element by weight.
pub fn psys_thread_context_init_distribute(
    input: &DistributeInput,
    from_in: i16,
    totpart_in: usize,
    particles: &mut [ParticleData],
    children: &mut Vec<ChildParticle>,
) -> DistributeOutcome {
    let settings = input.settings;
    let mesh = input.mesh;
    if totpart_in == 0 {
        return DistributeOutcome::Done;
    }

    // Special cases first.
    if from_in == part_from::CHILD && settings.childtype != child_type::FACES {
        let child_num = if totpart_in > 0 && !particles.is_empty() {
            input.totchild / particles.len().max(1)
        } else { 0 };
        distribute_simple_children(children, particles.len(), child_num,
                                   input.seed, input.child_seed);
        return DistributeOutcome::Done;
    }
    if from_in != part_from::CHILD
        && settings.distr == part_distr::GRID
        && from_in != part_from::VERT
    {
        distribute_grid(mesh, settings, input.seed, particles);
        return DistributeOutcome::Done;
    }

    let children_mode = from_in == part_from::CHILD;
    let from = if children_mode { part_from::FACE } else { from_in };
    let distr = if children_mode { part_distr::RAND } else { settings.distr };
    let totpart = if children_mode { input.totchild } else { totpart_in };
    let mut rng = Rng::new(if children_mode {
        (31415926 + input.seed + input.child_seed) as u32
    } else {
        (31415926 + input.seed) as u32
    });

    let totelem = if from == part_from::VERT { mesh.positions.len() } else { mesh.faces.len() };
    if totelem == 0 {
        if children_mode {
            distribute_invalid(particles, Some(children));
        } else {
            distribute_invalid(particles, None);
        }
        return DistributeOutcome::Done;
    }

    // Element weights: face area (even distribution) or uniform.
    let mut element_weight = vec![0.0f32; totelem];
    if (settings.flag & part_flag::EDISTR != 0 || children_mode) && from != part_from::VERT {
        let positions = mesh.orco.as_ref().unwrap_or(&mesh.positions);
        let mut totarea = 0.0f32;
        for (i, face) in mesh.faces.iter().enumerate() {
            let v = face.verts();
            let pos = |j: u32| positions.get(j as usize).copied().unwrap_or([0.0; 3]);
            let cur = if face.is_quad() {
                area_quad(pos(v[0]), pos(v[1]), pos(v[2]), pos(v[3]))
            } else {
                area_tri(pos(v[0]), pos(v[1]), pos(v[2]))
            };
            element_weight[i] = cur;
            totarea += cur;
        }
        if totarea > 0.0 {
            for w in &mut element_weight { *w /= totarea; }
        }
    } else {
        let min = 1.0 / totelem.min(totpart).max(1) as f32;
        for w in &mut element_weight { *w = min; }
    }

    // Density vertex group scales the weights.
    if let Some(vweight) = input.vgroup_density {
        if from == part_from::VERT {
            for i in 0..totelem {
                element_weight[i] *= vweight.get(i).copied().unwrap_or(0.0);
            }
        } else {
            for (i, face) in mesh.faces.iter().enumerate() {
                let v = face.verts();
                let get = |j: u32| vweight.get(j as usize).copied().unwrap_or(0.0);
                let mut tweight = get(v[0]) + get(v[1]) + get(v[2]);
                if face.is_quad() {
                    tweight = (tweight + get(v[3])) / 4.0;
                } else {
                    tweight /= 3.0;
                }
                element_weight[i] *= tweight;
            }
        }
    }

    let totweight: f32 = element_weight.iter().filter(|w| **w > 0.0).sum();
    if totweight <= 0.0 {
        return DistributeOutcome::Done;
    }
    let inv_totweight = 1.0 / totweight;

    // Cumulative weights over positive elements only.
    let mut element_sum: Vec<f32> = Vec::new();
    let mut element_map: Vec<i32> = Vec::new();
    for (i, w) in element_weight.iter().enumerate() {
        if *w > 0.0 {
            let sum = element_sum.last().copied().unwrap_or(0.0) + w * inv_totweight;
            if element_sum.last().map_or(true, |prev| sum > *prev) {
                element_sum.push(sum);
                element_map.push(i as i32);
            }
        }
    }
    let totmapped = element_map.len();
    if totmapped == 0 {
        return DistributeOutcome::Done;
    }

    let mut particle_element = vec![0i32; totpart];
    let mut jitter_offset = vec![0.0f32; totelem];
    if settings.flag & part_flag::TRAND != 0 {
        for p in 0..totpart {
            let pos = rng.float() * element_sum[totmapped - 1];
            let eidx = distribute_binary_search(&element_sum, pos);
            particle_element[p] = element_map[eidx];
            jitter_offset[particle_element[p] as usize] = pos;
        }
    } else {
        // Even stepping, offset by half a step so exact 1:1 vert/particle
        // distributions land on the intended elements.
        let step = if totpart < 2 { 0.5 } else { 1.0 / totpart as f64 };
        let mut pos = if totpart < totmapped {
            0.5 / totmapped as f64
        } else {
            step * 0.5
        };
        let mut i = 0usize;
        for p in 0..totpart {
            while i < totmapped - 1 && pos > element_sum[i] as f64 {
                i += 1;
            }
            particle_element[p] = element_map[i];
            jitter_offset[particle_element[p] as usize] = pos as f32;
            pos += step;
        }
    }

    // Hair sorts by original index for render locality, unless virtual
    // parents need children in random order.
    if settings.is_hair
        && !(settings.childtype == child_type::FACES && settings.parents != 0.0)
    {
        let orig = if from == part_from::VERT {
            mesh.orig_index_vert.as_ref()
        } else {
            mesh.orig_index_face.as_ref()
        };
        if let Some(orig) = orig {
            particle_element.sort_by_key(|e| orig.get(*e as usize).copied().unwrap_or(0));
        }
    }

    // Jitter table for face/volume jittered distribution.
    let mut jit: Vec<[f32; 2]> = Vec::new();
    let mut jitlevel = 1usize;
    if distr == part_distr::JIT && (from == part_from::FACE || from == part_from::VOLUME) {
        let mut level = settings.userjit;
        if level == 0 {
            level = (totpart / totelem.max(1)) as i32;
            if settings.flag & part_flag::EDISTR != 0 {
                level *= 2;
            }
            level = level.max(3);
        }
        jitlevel = level as usize;
        jit = if jitlevel < 25 {
            init_mv_jit(jitlevel, input.seed, settings.jitfac)
        } else {
            hammersley_create(jitlevel + 1, input.seed, settings.jitfac)
        };
        // Deterministic shuffle, as upstream randomises the table order.
        let mut shuffle_rng = Rng::new(input.seed as u32);
        for i in (1..jit.len().min(jitlevel)).rev() {
            let j = (shuffle_rng.float() * (i + 1) as f32) as usize;
            jit.swap(i, j.min(i));
        }
    }

    if children_mode {
        alloc_child_particles(children, settings.childtype, totpart);
    }

    DistributeOutcome::Ready(DistributeContext {
        distr,
        cfrom: if children_mode { part_from::CHILD } else { 0 },
        index: particle_element,
        jit,
        jitlevel,
        jitoff: jitter_offset,
        tree_positions: input.parent_orcos.clone(),
    })
}

/// Top-level entry: distribute parents or children onto the emitter.
/// `has_modifier_mesh` false mirrors the missing-derived-mesh error path.
pub fn distribute_particles(
    input: &DistributeInput,
    from: i16,
    has_modifier_mesh: bool,
    particles: &mut [ParticleData],
    children: &mut Vec<ChildParticle>,
) {
    if !has_modifier_mesh {
        // Shape emission is not implemented upstream either.
        distribute_invalid(particles, None);
        return;
    }
    let totpart = particles.len();
    match psys_thread_context_init_distribute(input, from, totpart, particles, children) {
        DistributeOutcome::Ready(ctx) => {
            if from == part_from::CHILD {
                exec_distribute_child(&ctx, input.mesh, children, 0, input.seed);
            } else {
                exec_distribute_parent(&ctx, input.mesh, from, particles, 0, input.seed);
            }
        }
        DistributeOutcome::Done => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> EmitterMesh {
        EmitterMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            faces: vec![MFace { v1: 0, v2: 1, v3: 2, v4: 3 }],
            ..Default::default()
        }
    }

    #[test]
    fn uv_weights_sum_to_one() {
        for quad in [true, false] {
            let w = psys_uv_to_w(0.3, 0.7, quad);
            assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-6, "{w:?}");
        }
    }

    #[test]
    fn binary_search_finds_bucket() {
        let sum = [0.25, 0.5, 1.0];
        assert_eq!(distribute_binary_search(&sum, 0.1), 0);
        assert_eq!(distribute_binary_search(&sum, 0.4), 1);
        assert_eq!(distribute_binary_search(&sum, 0.9), 2);
    }

    #[test]
    fn simple_children_inside_sphere() {
        let mut children = Vec::new();
        distribute_simple_children(&mut children, 4, 3, 7, 1);
        assert_eq!(children.len(), 12);
        for c in &children {
            assert!(length([c.fuv[0], c.fuv[1], c.fuv[2]]) < 1.0);
            assert_eq!(c.num, -1);
        }
    }

    #[test]
    fn face_distribution_assigns_face() {
        let mesh = quad_mesh();
        let settings = DistributeSettings::default();
        let input = DistributeInput {
            settings: &settings, mesh: &mesh, seed: 3, child_seed: 0,
            vgroup_density: None, parent_orcos: Vec::new(), totchild: 0,
        };
        let mut particles = vec![ParticleData::default(); 16];
        let mut children = Vec::new();
        distribute_particles(&input, part_from::FACE, true, &mut particles, &mut children);
        assert!(particles.iter().all(|p| p.num == 0));
        assert!(particles.iter().all(|p| (p.fuv.iter().sum::<f32>() - 1.0).abs() < 1e-5));
    }

    #[test]
    fn grid_marks_surface_cells() {
        let mesh = quad_mesh();
        let settings = DistributeSettings { grid_res: 4, ..Default::default() };
        let mut particles = vec![ParticleData::default(); 64];
        distribute_grid(&mesh, &settings, 0, &mut particles);
        assert!(particles.iter().any(|p| p.flag & PARS_UNEXIST == 0));
    }

    #[test]
    fn hammersley_in_unit_square() {
        for p in hammersley_create(32, 5, 0.5) {
            assert!((0.0..1.0).contains(&p[0]) && (0.0..1.0).contains(&p[1]));
        }
    }

    #[test]
    fn invalid_clears_assignment() {
        let mut particles = vec![ParticleData { num: 3, ..Default::default() }];
        distribute_invalid(&mut particles, None);
        assert_eq!(particles[0].num, -1);
    }
}
