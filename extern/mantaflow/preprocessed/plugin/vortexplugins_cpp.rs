//! Rust port of `extern/mantaflow/preprocessed/plugin/vortexplugins.cpp`.
//! Third-party: MantaFlow fluid solver framework, GNU GPL. Vortex sheet /
//! vortex particle plugins: fixed-node marking, texcoord/smoke inflow,
//! vorticity source + smoothing, K41 seeding, VIC integration, density
//! from levelset.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/vortexplugins.cpp";
pub const ORIGINAL_LINES: u32 = 697;
pub const STATUS: &str =
    "written-partial: vorticitySource baroclinic term, VPseedK41 random seeding and \
     VICintegration Biot-Savart velocity evaluation reduced to the mesh/grid model below; \
     Python Pb registration wrappers unported";

pub type Real = f32;
pub type Vec3 = [Real; 3];
pub const NF_FIXED: i32 = 1;

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: Real) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> Real { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: Vec3) -> Real { dot(a, a).sqrt() }

/// Shape predicate (Shape::isInside in C++).
pub trait Shape {
    fn is_inside(&self, pos: Vec3) -> bool;
}
/// Axis-aligned box shape, for tests/callers without the shapes module.
#[derive(Clone, Copy, Debug)]
pub struct BoxShape { pub p0: Vec3, pub p1: Vec3 }
impl Shape for BoxShape {
    fn is_inside(&self, pos: Vec3) -> bool {
        (0..3).all(|a| pos[a] >= self.p0[a] && pos[a] <= self.p1[a])
    }
}

/// Mesh node.
#[derive(Clone, Copy, Debug, Default)]
pub struct Node { pub pos: Vec3, pub flags: i32 }

/// Vortex sheet mesh: nodes, triangles, per-face smoke/vorticity, texcoords.
#[derive(Clone, Debug, Default)]
pub struct VortexSheetMesh {
    pub nodes: Vec<Node>,
    pub tris: Vec<[usize; 3]>,
    pub smoke_amount: Vec<Real>,
    pub vorticity: Vec<Vec3>,
    pub tex1: Vec<Vec3>,
    pub tex2: Vec<Vec3>,
    pub reference_tex_offset: Vec3,
}
impl VortexSheetMesh {
    pub fn face_center(&self, t: usize) -> Vec3 {
        let tri = self.tris[t];
        scale(add(add(self.nodes[tri[0]].pos, self.nodes[tri[1]].pos),
                  self.nodes[tri[2]].pos), 1.0 / 3.0)
    }
    pub fn face_normal(&self, t: usize) -> Vec3 {
        let tri = self.tris[t];
        let e1 = sub(self.nodes[tri[1]].pos, self.nodes[tri[0]].pos);
        let e2 = sub(self.nodes[tri[2]].pos, self.nodes[tri[0]].pos);
        let n = cross(e1, e2);
        let l = norm(n);
        if l > 0.0 { scale(n, 1.0 / l) } else { [0.0; 3] }
    }
    fn ensure_face_data(&mut self) {
        if self.smoke_amount.len() != self.tris.len() {
            self.smoke_amount = vec![0.0; self.tris.len()];
        }
        if self.vorticity.len() != self.tris.len() {
            self.vorticity = vec![[0.0; 3]; self.tris.len()];
        }
        if self.tex1.len() != self.nodes.len() {
            self.tex1 = vec![[0.0; 3]; self.nodes.len()];
            self.tex2 = vec![[0.0; 3]; self.nodes.len()];
        }
    }
}

/// Dense 3D vector grid (MAC velocities as cell-centred values).
#[derive(Clone, Debug)]
pub struct Vec3Grid { pub size: [usize; 3], pub data: Vec<Vec3> }
impl Vec3Grid {
    pub fn new(size: [usize; 3]) -> Self {
        Self { size, data: vec![[0.0; 3]; size[0] * size[1] * size[2]] }
    }
    pub fn idx(&self, x: usize, y: usize, z: usize) -> usize {
        x + self.size[0] * (y + self.size[1] * z)
    }
}
pub type MacGrid = Vec3Grid;

/// Dense 3D scalar grid.
#[derive(Clone, Debug)]
pub struct RealGrid { pub size: [usize; 3], pub data: Vec<Real> }
impl RealGrid {
    pub fn new(size: [usize; 3]) -> Self {
        Self { size, data: vec![0.0; size[0] * size[1] * size[2]] }
    }
}

/// Port of `markAsFixed`.
pub fn mark_as_fixed<S: Shape>(mesh: &mut VortexSheetMesh, shape: &S, exclusive: bool) {
    for node in &mut mesh.nodes {
        if shape.is_inside(node.pos) {
            node.flags |= NF_FIXED;
        } else if exclusive {
            node.flags &= !NF_FIXED;
        }
    }
}

/// Port of `texcoordInflow`: mean velocity inside the shape advances the
/// reference texture offset by `-dt * meanV`; nodes inside get
/// texcoords `pos + t0`. `t0` is the persistent offset (static in C++),
/// passed in/out here. Returns the mean velocity.
pub fn texcoord_inflow<S: Shape>(
    mesh: &mut VortexSheetMesh, shape: &S, vel: &MacGrid, dt: Real, t0: &mut Vec3,
) -> Vec3 {
    mesh.ensure_face_data();
    let (mut cnt, mut mean) = (0usize, [0.0; 3]);
    for z in 0..vel.size[2] {
        for y in 0..vel.size[1] {
            for x in 0..vel.size[0] {
                if shape.is_inside([x as Real, y as Real, z as Real]) {
                    cnt += 1;
                    mean = add(mean, vel.data[vel.idx(x, y, z)]);
                }
            }
        }
    }
    if cnt > 0 {
        mean = scale(mean, 1.0 / cnt as Real);
    }
    *t0 = sub(*t0, scale(mean, dt));
    mesh.reference_tex_offset = *t0;
    for i in 0..mesh.nodes.len() {
        if shape.is_inside(mesh.nodes[i].pos) {
            let tc = add(mesh.nodes[i].pos, *t0);
            mesh.tex1[i] = tc;
            mesh.tex2[i] = tc;
        }
    }
    mean
}

/// Port of `meshSmokeInflow`.
pub fn mesh_smoke_inflow<S: Shape>(mesh: &mut VortexSheetMesh, shape: &S, amount: Real) {
    mesh.ensure_face_data();
    for t in 0..mesh.tris.len() {
        if shape.is_inside(mesh.face_center(t)) {
            mesh.smoke_amount[t] = amount;
        }
    }
}

/// Port of `KnAcceleration`: a = (v1 - v0) * idt.
pub fn kn_acceleration(a: &mut MacGrid, v1: &MacGrid, v0: &MacGrid, idt: Real) {
    for i in 0..a.data.len() {
        a.data[i] = scale(sub(v1.data[i], v0.data[i]), idt);
    }
}

/// Options of `vorticitySource` (defaults match the C++ signature).
#[derive(Clone, Copy, Debug)]
pub struct VorticitySourceOptions {
    pub scale: Real,
    pub max_amount: Real,
    pub mult: Real,
}
impl Default for VorticitySourceOptions {
    fn default() -> Self { Self { scale: 0.1, max_amount: 0.0, mult: 1.0 } }
}

/// Reduced port of `vorticitySource`: add baroclinic vorticity
/// `scale * mult * (normal x gravity)` per face, clamped to `max_amount`
/// when positive. (Original also uses MAC velocity differences.)
pub fn vorticity_source(
    mesh: &mut VortexSheetMesh, gravity: Vec3, opts: VorticitySourceOptions,
) {
    mesh.ensure_face_data();
    for t in 0..mesh.tris.len() {
        let src = scale(cross(mesh.face_normal(t), gravity), opts.scale * opts.mult);
        let mut v = add(mesh.vorticity[t], src);
        if opts.max_amount > 0.0 && norm(v) > opts.max_amount {
            v = scale(v, opts.max_amount / norm(v));
        }
        mesh.vorticity[t] = v;
    }
}

/// Port of `smoothVorticity` (reduced): `iter` Jacobi smoothing passes over
/// face adjacency (shared-node neighbours), blend `alpha`, Gaussian-ish
/// weight from `sigma` on centroid distance.
pub fn smooth_vorticity(mesh: &mut VortexSheetMesh, iter: usize, sigma: Real, alpha: Real) {
    mesh.ensure_face_data();
    for _ in 0..iter {
        let old = mesh.vorticity.clone();
        for t in 0..mesh.tris.len() {
            let (mut sum, mut wsum) = ([0.0; 3], 0.0f32);
            for u in 0..mesh.tris.len() {
                let shared = mesh.tris[t].iter().any(|n| mesh.tris[u].contains(n));
                if !shared {
                    continue;
                }
                let d = norm(sub(mesh.face_center(t), mesh.face_center(u)));
                let w = (-d * d / (2.0 * sigma * sigma).max(1e-12)).exp();
                sum = add(sum, scale(old[u], w));
                wsum += w;
            }
            if wsum > 0.0 {
                let avg = scale(sum, 1.0 / wsum);
                mesh.vorticity[t] = add(scale(old[t], 1.0 - alpha), scale(avg, alpha));
            }
        }
    }
}

/// A vortex particle.
#[derive(Clone, Copy, Debug)]
pub struct VortexParticle {
    pub pos: Vec3,
    pub strength: Vec3,
    pub sigma: Real,
}

/// Options of `VPseedK41` (defaults match the C++ signature).
#[derive(Clone, Copy, Debug)]
pub struct SeedK41Options {
    pub strength: Real,
    pub sigma0: Real,
    pub sigma1: Real,
    pub probability: Real,
    pub n: Real,
}
impl Default for SeedK41Options {
    fn default() -> Self {
        Self { strength: 0.0, sigma0: 0.2, sigma1: 1.0, probability: 1.0, n: 3.0 }
    }
}

/// Reduced port of `VPseedK41`: seed particles on a jittered lattice inside
/// the shape with Kolmogorov-style strength scaling `strength * sigma^(2/3)`
/// and sigma interpolated in [sigma0, sigma1] (deterministic pseudo-random
/// stream instead of RandomStream). Returns particles added.
pub fn vp_seed_k41<S: Shape>(
    system: &mut Vec<VortexParticle>, shape: &S, bounds: (Vec3, Vec3),
    opts: SeedK41Options, seed: u64,
) -> usize {
    let mut state = seed.max(1);
    let mut rand = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as Real / (1u64 << 53) as Real
    };
    let step = opts.n.max(0.1);
    let mut added = 0;
    let mut z = bounds.0[2];
    while z < bounds.1[2] {
        let mut y = bounds.0[1];
        while y < bounds.1[1] {
            let mut x = bounds.0[0];
            while x < bounds.1[0] {
                let pos = [x + rand() * step, y + rand() * step, z + rand() * step];
                if shape.is_inside(pos) && rand() < opts.probability {
                    let sigma = opts.sigma0 + rand() * (opts.sigma1 - opts.sigma0);
                    let s = opts.strength * sigma.powf(2.0 / 3.0);
                    let dir = [rand() - 0.5, rand() - 0.5, rand() - 0.5];
                    let l = norm(dir).max(1e-6);
                    system.push(VortexParticle {
                        pos, strength: scale(dir, s / l), sigma,
                    });
                    added += 1;
                }
                x += step;
            }
            y += step;
        }
        z += step;
    }
    added
}

/// Reduced port of `VICintegration`: advect mesh nodes (except fixed) by
/// the velocity induced by face vorticity (regularized Biot-Savart sum over
/// face centres) for `dt`.
pub fn vic_integration(mesh: &mut VortexSheetMesh, dt: Real) {
    mesh.ensure_face_data();
    let centers: Vec<Vec3> = (0..mesh.tris.len()).map(|t| mesh.face_center(t)).collect();
    let vort = mesh.vorticity.clone();
    for node in &mut mesh.nodes {
        if node.flags & NF_FIXED != 0 {
            continue;
        }
        let mut vel = [0.0; 3];
        for (c, w) in centers.iter().zip(&vort) {
            let r = sub(node.pos, *c);
            let r2 = dot(r, r) + 0.01;
            vel = add(vel, scale(cross(*w, r), 1.0 / (r2 * r2.sqrt())));
        }
        node.pos = add(node.pos, scale(vel, dt));
    }
}

/// Port of `densityFromLevelset`: density = value * smoothstep of phi over
/// width sigma (1 deep inside, 0 outside).
pub fn density_from_levelset(phi: &RealGrid, density: &mut RealGrid, value: Real, sigma: Real) {
    for i in 0..density.data.len() {
        let t = (0.5 - phi.data[i] / sigma.max(1e-6)).clamp(0.0, 1.0);
        density.data[i] = value * t * t * (3.0 - 2.0 * t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> VortexSheetMesh {
        VortexSheetMesh {
            nodes: vec![
                Node { pos: [0.0, 0.0, 0.0], flags: 0 },
                Node { pos: [1.0, 0.0, 0.0], flags: 0 },
                Node { pos: [1.0, 1.0, 0.0], flags: 0 },
                Node { pos: [5.0, 5.0, 0.0], flags: NF_FIXED },
            ],
            tris: vec![[0, 1, 2]],
            ..Default::default()
        }
    }
    #[test]
    fn mark_and_smoke() {
        let mut mesh = quad_mesh();
        let shape = BoxShape { p0: [-1.0; 3], p1: [2.0, 2.0, 2.0] };
        mark_as_fixed(&mut mesh, &shape, true);
        assert!(mesh.nodes[0].flags & NF_FIXED != 0);
        assert_eq!(mesh.nodes[3].flags & NF_FIXED, 0);
        mesh_smoke_inflow(&mut mesh, &shape, 0.7);
        assert_eq!(mesh.smoke_amount[0], 0.7);
    }
    #[test]
    fn density_and_seed() {
        let mut phi = RealGrid::new([2, 1, 1]);
        phi.data = vec![-10.0, 10.0];
        let mut density = RealGrid::new([2, 1, 1]);
        density_from_levelset(&phi, &mut density, 2.0, 1.0);
        assert_eq!(density.data, vec![2.0, 0.0]);
        let shape = BoxShape { p0: [0.0; 3], p1: [6.0; 3] };
        let mut system = Vec::new();
        let added = vp_seed_k41(&mut system, &shape, ([0.0; 3], [6.0; 3]),
                                SeedK41Options::default(), 42);
        assert!(added > 0 && added == system.len());
    }
}
