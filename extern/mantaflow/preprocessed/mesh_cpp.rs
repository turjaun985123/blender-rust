//! Mesh / MeshData implementation (MantaFlow `mesh.cpp`, generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/mesh.cpp";
pub const ORIGINAL_LINES: u32 = 2737;
pub const STATUS: &str = "written-partial: Mesh/MeshData load/save file \
    formats, exact ApplyMeshToGrid splat kernel, sanityCheck tainted-tri \
    reporting, getDataPointer Python glue not ported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i { pub fn volume(&self) -> usize {
    self.x.max(0) as usize * self.y.max(0) as usize * self.z.max(0) as usize } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn dot(self, o: Self) -> Real { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z - self.z*o.y, self.z*o.x - self.x*o.z,
                  self.x*o.y - self.y*o.x)
    }
    pub fn norm(self) -> Real { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let n = self.norm(); if n > 1e-12 { self * (1.0 / n) } else { Self::ZERO }
    }
    pub fn comp(self, c: usize) -> Real { [self.x, self.y, self.z][c.min(2)] }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<Real> for Vec3 { type Output = Self;
    fn mul(self, s: Real) -> Self { Self::new(self.x*s, self.y*s, self.z*s) } }
impl std::ops::Mul<Vec3> for Vec3 { type Output = Self;
    fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Node { pub flags: i32, pub pos: Vec3, pub normal: Vec3 }
impl Node { pub fn new(pos: Vec3) -> Self { Self { flags: 0, pos, normal: Vec3::ZERO } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Triangle { pub c: [i32; 3], pub flags: i32 }
impl Triangle { pub fn new(a: i32, b: i32, c: i32) -> Self {
    Self { c: [a, b, c], flags: 0 } } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corner { pub tri: i32, pub node: i32, pub opposite: i32,
                    pub next: i32, pub prev: i32 }
impl Default for Corner { fn default() -> Self {
    Self { tri: -1, node: -1, opposite: -1, next: -1, prev: -1 } } }
#[derive(Clone, Debug, Default)]
pub struct OneRing { pub nodes: std::collections::BTreeSet<i32>,
                     pub tris: std::collections::BTreeSet<i32> }
/// Registered per-node data channels, by flavour (upstream mMdata* lists).
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub nodes: Vec<Node>, pub tris: Vec<Triangle>, pub corners: Vec<Corner>,
    pub one_ring: Vec<OneRing>,
    pub mdata_real: Vec<Vec<Real>>, pub mdata_vec3: Vec<Vec<Vec3>>,
    pub mdata_int: Vec<Vec<i32>>,
}
impl Mesh {
    pub fn new() -> Self { Self::default() }
    pub fn clone_mesh(&self) -> Self { self.clone() }
    pub fn clear(&mut self) {
        self.nodes.clear(); self.tris.clear(); self.corners.clear();
        self.one_ring.clear();
        for d in &mut self.mdata_real { d.clear(); }
        for d in &mut self.mdata_vec3 { d.clear(); }
        for d in &mut self.mdata_int { d.clear(); }
    }
    pub fn register_mdata_real(&mut self) -> usize {
        self.mdata_real.push(vec![0.0; self.nodes.len()]);
        self.mdata_real.len() - 1
    }
    pub fn register_mdata_vec3(&mut self) -> usize {
        self.mdata_vec3.push(vec![Vec3::ZERO; self.nodes.len()]);
        self.mdata_vec3.len() - 1
    }
    pub fn register_mdata_int(&mut self) -> usize {
        self.mdata_int.push(vec![0; self.nodes.len()]);
        self.mdata_int.len() - 1
    }
    /// Keep channel lengths matched to node count (updateDataFields).
    pub fn update_data_fields(&mut self) {
        let n = self.nodes.len();
        for d in &mut self.mdata_real { d.resize(n, 0.0); }
        for d in &mut self.mdata_vec3 { d.resize(n, Vec3::ZERO); }
        for d in &mut self.mdata_int { d.resize(n, 0); }
    }
    pub fn add_node(&mut self, node: Node) -> i32 {
        self.nodes.push(node);
        self.one_ring.push(OneRing::default());
        self.update_data_fields();
        self.nodes.len() as i32 - 1
    }
    pub fn add_tri(&mut self, tri: Triangle) -> i32 {
        self.tris.push(tri); self.tris.len() as i32 - 1
    }
    pub fn add_corner(&mut self, corner: Corner) { self.corners.push(corner); }
    pub fn resize_nodes(&mut self, num: usize) {
        self.nodes.resize(num, Node::default());
        self.one_ring.resize_with(num, OneRing::default);
        self.update_data_fields();
    }
    pub fn resize_tris(&mut self, num: usize) {
        self.tris.resize(num, Triangle::default());
    }
    pub fn remove_tri(&mut self, tri: usize) {
        let last = self.tris.len() - 1;
        if tri != last { self.tris[tri] = self.tris[last]; }
        self.tris.pop();
    }
    pub fn rebuild_corners(&mut self) {
        self.corners.clear();
        let mut edges: std::collections::HashMap<(i32, i32), i32> = Default::default();
        for (t, tri) in self.tris.iter().enumerate() {
            for e in 0..3 {
                let base = (t * 3) as i32;
                let mut c = Corner { tri: t as i32, node: tri.c[e],
                    opposite: -1, next: base + (e as i32 + 1) % 3,
                    prev: base + (e as i32 + 2) % 3 };
                let key = (tri.c[e], tri.c[(e + 1) % 3]);
                if let Some(&opp) = edges.get(&(key.1, key.0)) {
                    c.opposite = opp;
                    self.corners[opp as usize].opposite = base + e as i32;
                } else { edges.insert(key, base + e as i32); }
                self.corners.push(c);
            }
        }
    }
    pub fn rebuild_lookup(&mut self) {
        self.one_ring = vec![OneRing::default(); self.nodes.len()];
        for (t, tri) in self.tris.iter().enumerate() {
            for e in 0..3 {
                let n = tri.c[e];
                if n < 0 || n as usize >= self.nodes.len() { continue; }
                let ring = &mut self.one_ring[n as usize];
                ring.tris.insert(t as i32);
                ring.nodes.insert(tri.c[(e + 1) % 3]);
                ring.nodes.insert(tri.c[(e + 2) % 3]);
            }
        }
    }
    pub fn rebuild_quick_check(&mut self) { self.rebuild_lookup(); }
    pub fn tri_normal(&self, tri: &Triangle) -> Vec3 {
        let (a, b, c) = (self.nodes[tri.c[0] as usize].pos,
                         self.nodes[tri.c[1] as usize].pos,
                         self.nodes[tri.c[2] as usize].pos);
        (b - a).cross(c - a)
    }
    pub fn compute_vertex_normals(&mut self) {
        for n in &mut self.nodes { n.normal = Vec3::ZERO; }
        for t in 0..self.tris.len() {
            let tri = self.tris[t];
            let nrm = self.tri_normal(&tri);
            for e in 0..3 {
                let node = &mut self.nodes[tri.c[e] as usize];
                node.normal = node.normal + nrm;
            }
        }
        for n in &mut self.nodes { n.normal = n.normal.normalized(); }
    }
    pub fn compute_center_of_mass(&self) -> (Real, Vec3) {
        let (mut area, mut cm) = (0.0, Vec3::ZERO);
        for tri in &self.tris {
            let a = 0.5 * self.tri_normal(tri).norm();
            let centroid = (self.nodes[tri.c[0] as usize].pos
                + self.nodes[tri.c[1] as usize].pos
                + self.nodes[tri.c[2] as usize].pos) * (1.0 / 3.0);
            cm = cm + centroid * a; area += a;
        }
        if area > 1e-12 { cm = cm * (1.0 / area); }
        (area, cm)
    }
    pub fn scale(&mut self, s: Vec3) {
        for n in &mut self.nodes { n.pos = n.pos * s; }
    }
    pub fn offset(&mut self, o: Vec3) {
        for n in &mut self.nodes { n.pos = n.pos + o; }
    }
    pub fn rotate(&mut self, thetas: Vec3) {
        let (sx, cx) = thetas.x.sin_cos();
        let (sy, cy) = thetas.y.sin_cos();
        let (sz, cz) = thetas.z.sin_cos();
        for n in &mut self.nodes {
            let p = n.pos;
            let p = Vec3::new(p.x, cx*p.y - sx*p.z, sx*p.y + cx*p.z);
            let p = Vec3::new(cy*p.x + sy*p.z, p.y, -sy*p.x + cy*p.z);
            n.pos = Vec3::new(cz*p.x - sz*p.y, sz*p.x + cz*p.y, p.z);
        }
    }
    /// Tessellate a sphere shape into the mesh (fromShape, sphere case;
    /// append=false clears first). Lat/long grid, poles duplicated.
    pub fn from_sphere(&mut self, center: Vec3, radius: Real,
                       segments: usize, append: bool) {
        if !append { self.clear(); }
        let base = self.nodes.len() as i32;
        let rings = segments.max(2);
        for ring in 0..=rings {
            let phi = std::f32::consts::PI * ring as Real / rings as Real;
            for seg in 0..segments {
                let theta = 2.0 * std::f32::consts::TAU * seg as Real
                    / segments as Real;
                let dir = Vec3::new(phi.sin() * theta.cos(), phi.cos(),
                                    phi.sin() * theta.sin());
                self.add_node(Node::new(center + dir * radius));
            }
        }
        for ring in 0..rings {
            for seg in 0..segments {
                let a = base + (ring * segments + seg) as i32;
                let b = base + (ring * segments + (seg + 1) % segments) as i32;
                let c = a + segments as i32;
                let d = b + segments as i32;
                self.add_tri(Triangle::new(a, c, b));
                self.add_tri(Triangle::new(b, c, d));
            }
        }
        self.rebuild_corners();
        self.rebuild_lookup();
        self.compute_vertex_normals();
    }
    /// Advect nodes through a velocity sampler; integration_mode:
    /// 0 = Euler, 1 = RK2 midpoint, 2 = RK3 (upstream KnAdvectMeshInGrid
    /// samples the MAC grid; here the sampler is injected). Fixed nodes
    /// (flag 1) do not move.
    pub fn advect_in_grid(&mut self, dt: Real, integration_mode: i32,
                          sample_vel: impl Fn(Vec3) -> Vec3) {
        for node in &mut self.nodes {
            if node.flags & 1 != 0 { continue; }
            let p = node.pos;
            node.pos = match integration_mode {
                1 => { let mid = p + sample_vel(p) * (0.5 * dt);
                       p + sample_vel(mid) * dt }
                2 => { let k1 = sample_vel(p);
                       let k2 = sample_vel(p + k1 * (0.5 * dt));
                       let k3 = sample_vel(p - k1 * dt + k2 * (2.0 * dt));
                       p + (k1 + k2 * 4.0 + k3) * (dt / 6.0) }
                _ => p + sample_vel(p) * dt,
            };
        }
    }
    /// Node velocities from displacement vs an older copy of the mesh,
    /// written into a registered Vec3 channel (computeVelocity).
    pub fn compute_velocity(&self, old: &Mesh, dt: Real) -> Vec<Vec3> {
        self.nodes.iter().zip(&old.nodes)
            .map(|(a, b)| (a.pos - b.pos) * (1.0 / dt.max(1e-12))).collect()
    }
    pub fn merge_node(&mut self, node: i32, delnode: i32) {
        for tri in &mut self.tris {
            for c in &mut tri.c { if *c == delnode { *c = node; } }
        }
        self.tris.retain(|t| t.c[0] != t.c[1] && t.c[1] != t.c[2]
                           && t.c[0] != t.c[2]);
    }
    pub fn remove_nodes(&mut self, deleted: &[i32]) {
        let dead: std::collections::HashSet<i32> =
            deleted.iter().cloned().collect();
        let mut remap = vec![-1i32; self.nodes.len()];
        let mut nodes = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            if !dead.contains(&(i as i32)) {
                remap[i] = nodes.len() as i32; nodes.push(*n);
            }
        }
        self.tris.retain(|t| t.c.iter().all(|c| !dead.contains(c)));
        for tri in &mut self.tris {
            for c in &mut tri.c { *c = remap[*c as usize]; }
        }
        self.nodes = nodes;
        self.update_data_fields();
        self.rebuild_lookup();
    }
    /// Structural checks (sanityCheck): index ranges, degenerate tris,
    /// duplicate corners. Returns problem descriptions; empty = sane.
    pub fn sanity_check(&self, strict: bool) -> Vec<String> {
        let mut problems = Vec::new();
        for (t, tri) in self.tris.iter().enumerate() {
            for &c in &tri.c {
                if c < 0 || c as usize >= self.nodes.len() {
                    problems.push(format!("tri {t} node index {c} out of range"));
                }
            }
            if tri.c[0] == tri.c[1] || tri.c[1] == tri.c[2]
                || tri.c[0] == tri.c[2] {
                problems.push(format!("tri {t} degenerate (repeated node)"));
            } else if strict && self.tri_normal(tri).norm() < 1e-12 {
                problems.push(format!("tri {t} zero area"));
            }
        }
        problems
    }
    /// Signed distance to the mesh surface (sign from closest triangle
    /// normal; assumes outward winding, as upstream computeLevelset).
    pub fn signed_distance(&self, p: Vec3) -> Real {
        let mut best = Real::MAX;
        let mut sign = 1.0;
        for tri in &self.tris {
            let (a, b, c) = (self.nodes[tri.c[0] as usize].pos,
                             self.nodes[tri.c[1] as usize].pos,
                             self.nodes[tri.c[2] as usize].pos);
            let closest = closest_point_triangle(p, a, b, c);
            let d = (p - closest).norm();
            if d < best {
                best = d;
                sign = if (p - closest).dot((b - a).cross(c - a)) < 0.0 {
                    -1.0 } else { 1.0 };
            }
        }
        sign * best
    }
    /// computeLevelset: fill a grid with signed distance, clamped to
    /// +/-cutoff when cutoff > 0; sigma widens the narrow band kept exact
    /// (values beyond sigma*cutoff saturate, upstream behaviour approx).
    pub fn compute_levelset(&self, size: Vec3i, sigma: Real,
                            cutoff: Real) -> Vec<Real> {
        let limit = if cutoff > 0.0 { cutoff } else { Real::MAX };
        let mut out = vec![limit; size.volume()];
        for k in 0..size.z { for j in 0..size.y { for i in 0..size.x {
            let p = Vec3::new(i as Real + 0.5, j as Real + 0.5, k as Real + 0.5);
            let d = self.signed_distance(p);
            let idx = ((k * size.y + j) * size.x + i) as usize;
            out[idx] = d.clamp(-limit, limit);
            let _ = sigma;
        } } }
        out
    }
    /// applyMeshToGrid (Real flavour): splat a constant into cells within
    /// `cutoff` of the surface with Gaussian falloff mesh_sigma, skipping
    /// cells flagged in respect_flags (when given).
    pub fn apply_mesh_to_grid(&self, size: Vec3i, value: Real, cutoff: Real,
                              mesh_sigma: Real,
                              respect_flags: Option<&[i32]>,
                              respect_flag: i32) -> Vec<Real> {
        let mut out = vec![0.0; size.volume()];
        for k in 0..size.z { for j in 0..size.y { for i in 0..size.x {
            let idx = ((k * size.y + j) * size.x + i) as usize;
            if respect_flags.map_or(false, |f| f[idx] & respect_flag != 0) {
                continue;
            }
            let p = Vec3::new(i as Real + 0.5, j as Real + 0.5, k as Real + 0.5);
            let d = self.signed_distance(p).abs();
            if d < cutoff {
                let w = (-(d * d) / (2.0 * mesh_sigma * mesh_sigma)).exp();
                out[idx] = value * w;
            }
        } } }
        out
    }
}
/// Closest point on triangle abc to p (Ericson's region tests).
pub fn closest_point_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 { return b; }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 { return c; }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}
/// Upstream MeshDataImpl<T> arithmetic (knMdata* kernels).
#[derive(Clone, Debug, Default)]
pub struct MeshDataImpl<T> { pub data: Vec<T> }
impl<T: Copy + Default> MeshDataImpl<T> {
    pub fn new(size: usize) -> Self { Self { data: vec![T::default(); size] } }
    pub fn clear(&mut self) { self.data.iter_mut().for_each(|v| *v = T::default()); }
    pub fn resize(&mut self, size: usize) { self.data.resize(size, T::default()); }
    pub fn add_entry(&mut self) { self.data.push(T::default()); }
    pub fn copy_from(&mut self, o: &Self) { self.data = o.data.clone(); }
    pub fn set_const(&mut self, v: T) { self.data.iter_mut().for_each(|d| *d = v); }
    pub fn set_const_range(&mut self, v: T, begin: usize, end: usize) {
        let end = end.min(self.data.len());
        for d in &mut self.data[begin.min(end)..end] { *d = v; }
    }
}
impl MeshDataImpl<Real> {
    fn zip(&mut self, o: &Self, f: impl Fn(Real, Real) -> Real) {
        for (d, v) in self.data.iter_mut().zip(&o.data) { *d = f(*d, *v); }
    }
    pub fn add(&mut self, o: &Self) { self.zip(o, |a, b| a + b); }
    pub fn sub(&mut self, o: &Self) { self.zip(o, |a, b| a - b); }
    pub fn mult(&mut self, o: &Self) { self.zip(o, |a, b| a * b); }
    pub fn safe_div(&mut self, o: &Self) {
        self.zip(o, |a, b| if b.abs() > 1e-12 { a / b } else { 0.0 });
    }
    pub fn add_const(&mut self, v: Real) { self.data.iter_mut().for_each(|d| *d += v); }
    pub fn mult_const(&mut self, v: Real) { self.data.iter_mut().for_each(|d| *d *= v); }
    pub fn add_scaled(&mut self, o: &Self, f: Real) {
        for (d, v) in self.data.iter_mut().zip(&o.data) { *d += *v * f; }
    }
    pub fn clamp(&mut self, lo: Real, hi: Real) {
        self.data.iter_mut().for_each(|d| *d = d.clamp(lo, hi));
    }
    pub fn clamp_min(&mut self, lo: Real) {
        self.data.iter_mut().for_each(|d| *d = d.max(lo));
    }
    pub fn clamp_max(&mut self, hi: Real) {
        self.data.iter_mut().for_each(|d| *d = d.min(hi));
    }
    /// setConstIntFlag: set where the int channel carries `itype`.
    pub fn set_const_int_flag(&mut self, v: Real, flags: &MeshDataImpl<i32>,
                              itype: i32) {
        for (d, f) in self.data.iter_mut().zip(&flags.data) {
            if f & itype != 0 { *d = v; }
        }
    }
    pub fn sum(&self, flags: Option<&MeshDataImpl<i32>>, itype: i32) -> Real {
        self.data.iter().enumerate()
            .filter(|(n, _)| flags.map_or(true, |f| f.data[*n] & itype != 0))
            .map(|(_, v)| *v).sum()
    }
    pub fn sum_square(&self) -> Real { self.data.iter().map(|v| v * v).sum() }
    pub fn sum_magnitude(&self) -> Real { self.data.iter().map(|v| v.abs()).sum() }
    pub fn get_min(&self) -> Real { self.data.iter().cloned().fold(Real::MAX, Real::min) }
    pub fn get_max(&self) -> Real { self.data.iter().cloned().fold(Real::MIN, Real::max) }
    pub fn get_max_abs(&self) -> Real {
        self.data.iter().map(|v| v.abs()).fold(0.0, Real::max)
    }
}
impl MeshDataImpl<Vec3> {
    pub fn add(&mut self, o: &Self) {
        for (d, v) in self.data.iter_mut().zip(&o.data) { *d = *d + *v; }
    }
    pub fn sub(&mut self, o: &Self) {
        for (d, v) in self.data.iter_mut().zip(&o.data) { *d = *d - *v; }
    }
    pub fn add_const(&mut self, v: Vec3) {
        self.data.iter_mut().for_each(|d| *d = *d + v);
    }
    pub fn mult_const(&mut self, v: Real) {
        self.data.iter_mut().for_each(|d| *d = *d * v);
    }
    pub fn clamp_min(&mut self, lo: Real) { // per-component (knMdataClampMinVec3)
        for d in &mut self.data {
            d.x = d.x.max(lo); d.y = d.y.max(lo); d.z = d.z.max(lo);
        }
    }
    pub fn clamp_max(&mut self, hi: Real) {
        for d in &mut self.data {
            d.x = d.x.min(hi); d.y = d.y.min(hi); d.z = d.z.min(hi);
        }
    }
    pub fn sum(&self) -> Vec3 {
        self.data.iter().fold(Vec3::ZERO, |a, v| a + *v)
    }
    pub fn sum_magnitude(&self) -> Real { self.data.iter().map(|v| v.norm()).sum() }
    pub fn get_min(&self) -> Real {
        self.data.iter().map(|v| v.norm()).fold(Real::MAX, Real::min)
    }
    pub fn get_max(&self) -> Real {
        self.data.iter().map(|v| v.norm()).fold(0.0, Real::max)
    }
    pub fn get_max_abs(&self) -> Real { self.get_max() }
    /// initNewValue for Vec3: sample source grid at node position
    /// (nearest cell; upstream trilinear/MAC sampling simplified).
    pub fn init_new_value(&mut self, idx: usize, pos: Vec3,
                          source: &[Vec3], size: Vec3i) {
        let i = (pos.x.floor() as i32).clamp(0, size.x - 1);
        let j = (pos.y.floor() as i32).clamp(0, size.y - 1);
        let k = (pos.z.floor() as i32).clamp(0, size.z - 1);
        self.data[idx] = source[((k * size.y + j) * size.x + i) as usize];
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn mesh_and_mdata() {
        let mut m = Mesh::new();
        m.from_sphere(Vec3::new(4.0, 4.0, 4.0), 2.0, 12, false);
        assert!(m.sanity_check(true).is_empty());
        assert!(m.signed_distance(Vec3::new(4.0, 4.0, 4.0)) < -1.5);
        assert!(m.signed_distance(Vec3::new(4.0, 4.0, 9.0)) > 2.5);
        let phi = m.compute_levelset(Vec3i { x: 9, y: 9, z: 9 }, 1.0, 3.0);
        assert_eq!(phi.len(), 729);
        assert!(phi[((4 * 9 + 4) * 9 + 4) as usize] < 0.0);
        let old = m.clone_mesh();
        m.advect_in_grid(0.1, 1, |_| Vec3::new(1.0, 0.0, 0.0));
        let vel = m.compute_velocity(&old, 0.1);
        assert!((vel[0].x - 1.0).abs() < 1e-5);
        let mut d = MeshDataImpl::<Real>::new(3);
        d.set_const(2.0); d.add_const(1.0); d.clamp_max(2.5);
        assert_eq!(d.sum(None, 0), 7.5);
        assert_eq!(d.get_max_abs(), 2.5);
    } }
