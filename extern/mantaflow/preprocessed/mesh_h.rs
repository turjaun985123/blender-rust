//! Triangle mesh types (MantaFlow `mesh.h`, preprocessor-generated).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/mesh.h";
pub const ORIGINAL_LINES: u32 = 1690;
pub const STATUS: &str = "written-partial: Python _W_* wrappers, \
    advectInGrid/computeLevelset/applyMeshToGrid bodies (mesh_cpp.rs), \
    load/save formats not ported";
pub type Real = f32;
pub type IndexInt = i64;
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
        let n = self.norm();
        if n > 1e-12 { self * (1.0 / n) } else { Self::ZERO }
    }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<Real> for Vec3 { type Output = Self;
    fn mul(self, s: Real) -> Self { Self::new(self.x*s, self.y*s, self.z*s) } }
impl std::ops::Mul<Vec3> for Vec3 { type Output = Self;
    fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) } }
pub mod node_flags {
    pub const NONE: i32 = 0; pub const FIXED: i32 = 1; pub const MARKED: i32 = 2;
    pub const KILLME: i32 = 4; pub const COLLIDE: i32 = 8;
}
pub mod face_flags {
    pub const NONE: i32 = 0; pub const DOUBLED: i32 = 1; pub const MARKED: i32 = 2;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum MeshType { Normal = 0, VortexSheet = 1 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Node { pub flags: i32, pub pos: Vec3, pub normal: Vec3 }
impl Node { pub fn new(pos: Vec3) -> Self { Self { flags: 0, pos, normal: Vec3::ZERO } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Triangle { pub c: [i32; 3], pub flags: i32 }
impl Triangle {
    pub fn new(n0: i32, n1: i32, n2: i32) -> Self { Self { c: [n0, n1, n2], flags: 0 } }
}
/// Half-edge-like corner: tri/node plus opposite/next/prev corner indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corner { pub tri: i32, pub node: i32, pub opposite: i32,
                    pub next: i32, pub prev: i32 }
impl Default for Corner {
    fn default() -> Self { Self { tri: -1, node: -1, opposite: -1, next: -1, prev: -1 } }
}
impl Corner {
    pub fn new(tri: i32, node: i32) -> Self { Self { tri, node, ..Self::default() } }
}
/// Upstream SimpleNodeChannel<T>: per-node data kept in sync on edits.
#[derive(Clone, Debug, Default)]
pub struct SimpleNodeChannel<T> { pub data: Vec<T> }
impl<T: Copy + Default> SimpleNodeChannel<T> {
    pub fn resize(&mut self, num: usize) { self.data.resize(num, T::default()); }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn renumber(&mut self, new_index: &[i32], new_size: usize) {
        let mut out = vec![T::default(); new_size];
        for (old, &new) in new_index.iter().enumerate() {
            if new >= 0 && (new as usize) < new_size && old < self.data.len() {
                out[new as usize] = self.data[old];
            }
        }
        self.data = out;
    }
}
impl SimpleNodeChannel<Real> {
    pub fn add_interpol(&mut self, a: usize, b: usize, alpha: Real) {
        let v = self.data[a] * (1.0 - alpha) + self.data[b] * alpha;
        self.data.push(v);
    }
    pub fn merge_with(&mut self, node: usize, del: usize, alpha: Real) {
        self.data[node] = self.data[node] * (1.0 - alpha) + self.data[del] * alpha;
    }
}
/// Upstream SimpleTriChannel<T>: per-triangle data, swap-remove semantics.
#[derive(Clone, Debug, Default)]
pub struct SimpleTriChannel<T> { pub data: Vec<T> }
impl<T: Copy + Default> SimpleTriChannel<T> {
    pub fn resize(&mut self, num: usize) { self.data.resize(num, T::default()); }
    pub fn size(&self) -> usize { self.data.len() }
    pub fn remove(&mut self, tri: usize) {
        if tri + 1 != self.data.len() {
            let last = *self.data.last().unwrap();
            self.data[tri] = last;
        }
        self.data.pop();
    }
    pub fn add_split(&mut self, from: usize) { let v = self.data[from]; self.data.push(v); }
    pub fn add_new(&mut self) { self.data.push(T::default()); }
}
#[derive(Clone, Debug, Default)]
pub struct OneRing {
    pub nodes: std::collections::BTreeSet<i32>,
    pub tris: std::collections::BTreeSet<i32>,
}
/// Upstream `Mesh`.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub nodes: Vec<Node>, pub tris: Vec<Triangle>, pub corners: Vec<Corner>,
    pub one_ring: Vec<OneRing>, pub mesh_type: MeshType,
}
impl Default for MeshType { fn default() -> Self { MeshType::Normal } }
impl Mesh {
    pub fn new() -> Self { Self::default() }
    pub fn clear(&mut self) {
        self.nodes.clear(); self.tris.clear();
        self.corners.clear(); self.one_ring.clear();
    }
    pub fn add_node(&mut self, node: Node) -> i32 {
        self.nodes.push(node);
        self.one_ring.push(OneRing::default());
        self.nodes.len() as i32 - 1
    }
    pub fn add_tri(&mut self, tri: Triangle) -> i32 {
        self.tris.push(tri);
        self.tris.len() as i32 - 1
    }
    pub fn resize_nodes(&mut self, num: usize) {
        self.nodes.resize(num, Node::default());
        self.one_ring.resize_with(num, OneRing::default);
    }
    pub fn resize_tris(&mut self, num: usize) {
        self.tris.resize(num, Triangle::default());
    }
    /// Swap-remove a triangle (upstream removeTri).
    pub fn remove_tri(&mut self, tri: usize) {
        let last = self.tris.len() - 1;
        if tri != last { self.tris[tri] = self.tris[last]; }
        self.tris.pop();
    }
    /// Rebuild corner table with opposite links across shared edges.
    pub fn rebuild_corners(&mut self) {
        self.corners.clear();
        let mut edge_map: std::collections::HashMap<(i32, i32), i32> =
            Default::default();
        for (t, tri) in self.tris.iter().enumerate() {
            for e in 0..3 {
                let base = (t * 3) as i32;
                let mut corner = Corner::new(t as i32, tri.c[e]);
                corner.next = base + (e as i32 + 1) % 3;
                corner.prev = base + (e as i32 + 2) % 3;
                let key = (tri.c[e], tri.c[(e + 1) % 3]);
                if let Some(&opp) = edge_map.get(&(key.1, key.0)) {
                    corner.opposite = opp;
                    self.corners[opp as usize].opposite = base + e as i32;
                } else {
                    edge_map.insert(key, base + e as i32);
                }
                self.corners.push(corner);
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
    pub fn tri_normal(&self, tri: &Triangle) -> Vec3 {
        let (a, b, c) = (self.nodes[tri.c[0] as usize].pos,
                         self.nodes[tri.c[1] as usize].pos,
                         self.nodes[tri.c[2] as usize].pos);
        (b - a).cross(c - a)
    }
    pub fn tri_area(&self, tri: &Triangle) -> Real {
        0.5 * self.tri_normal(tri).norm()
    }
    /// Area-weighted vertex normals (upstream computeVertexNormals).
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
    /// Returns total area; writes area-weighted centroid (upstream
    /// computeCenterOfMass returns Real, cm by reference).
    pub fn compute_center_of_mass(&self) -> (Real, Vec3) {
        let (mut area, mut cm) = (0.0, Vec3::ZERO);
        for tri in &self.tris {
            let a = self.tri_area(tri);
            let centroid = (self.nodes[tri.c[0] as usize].pos
                + self.nodes[tri.c[1] as usize].pos
                + self.nodes[tri.c[2] as usize].pos) * (1.0 / 3.0);
            cm = cm + centroid * a;
            area += a;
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
    /// Rotate by Euler angles (radians, x then y then z).
    pub fn rotate(&mut self, thetas: Vec3) {
        let (sx, cx) = thetas.x.sin_cos();
        let (sy, cy) = thetas.y.sin_cos();
        let (sz, cz) = thetas.z.sin_cos();
        for n in &mut self.nodes {
            let p = n.pos;
            let p = Vec3::new(p.x, cx * p.y - sx * p.z, sx * p.y + cx * p.z);
            let p = Vec3::new(cy * p.x + sy * p.z, p.y, -sy * p.x + cy * p.z);
            n.pos = Vec3::new(cz * p.x - sz * p.y, sz * p.x + cz * p.y, p.z);
        }
    }
    /// Merge `delnode` into `node`: retarget triangles, drop degenerates.
    pub fn merge_node(&mut self, node: i32, delnode: i32) {
        for tri in &mut self.tris {
            for c in &mut tri.c { if *c == delnode { *c = node; } }
        }
        self.tris.retain(|t| t.c[0] != t.c[1] && t.c[1] != t.c[2]
                           && t.c[0] != t.c[2]);
        if delnode >= 0 && (delnode as usize) < self.nodes.len() {
            self.nodes[delnode as usize].flags |= node_flags::KILLME;
        }
    }
    /// Remove flagged nodes, renumbering triangles (upstream removeNodes).
    pub fn remove_nodes(&mut self, deleted: &[i32]) {
        let dead: std::collections::HashSet<i32> = deleted.iter().cloned().collect();
        let mut remap = vec![-1i32; self.nodes.len()];
        let mut nodes = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            if !dead.contains(&(i as i32)) {
                remap[i] = nodes.len() as i32;
                nodes.push(*n);
            }
        }
        self.tris.retain(|t| t.c.iter().all(|c| !dead.contains(c)));
        for tri in &mut self.tris {
            for c in &mut tri.c { *c = remap[*c as usize]; }
        }
        self.nodes = nodes;
        self.rebuild_lookup();
    }
}
/// Upstream `MeshDataBase::MdataType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum MdataType { None = 0, Real = 1, Int = 2, Vec3 = 4 }
/// Upstream `MeshDataImpl<T>`: per-node attribute attached to a mesh.
#[derive(Clone, Debug, Default)]
pub struct MeshDataImpl<T> { pub data: Vec<T>, pub has_mesh: bool }
impl<T: Copy + Default> MeshDataImpl<T> {
    pub fn new() -> Self { Self { data: Vec::new(), has_mesh: false } }
    pub fn clear(&mut self) { self.data.iter_mut().for_each(|v| *v = T::default()); }
    pub fn resize(&mut self, size: usize) { self.data.resize(size, T::default()); }
    pub fn add_entry(&mut self) { self.data.push(T::default()); }
    pub fn size_slow(&self) -> IndexInt { self.data.len() as IndexInt }
    pub fn copy_value_slow(&mut self, from: usize, to: usize) {
        self.data[to] = self.data[from];
    }
    pub fn copy_from(&mut self, other: &Self) { self.data = other.data.clone(); }
    pub fn set_const(&mut self, v: T) { self.data.iter_mut().for_each(|d| *d = v); }
    pub fn set_const_range(&mut self, v: T, begin: usize, end: usize) {
        let end = end.min(self.data.len());
        for d in &mut self.data[begin.min(end)..end] { *d = v; }
    }
}
impl MeshDataImpl<Real> {
    pub fn mdata_type(&self) -> MdataType { MdataType::Real }
    pub fn sum(&self) -> Real { self.data.iter().sum() }
    pub fn get_max(&self) -> Real { self.data.iter().cloned().fold(Real::MIN, Real::max) }
    pub fn get_min(&self) -> Real { self.data.iter().cloned().fold(Real::MAX, Real::min) }
}
impl MeshDataImpl<i32> {
    pub fn mdata_type(&self) -> MdataType { MdataType::Int }
}
impl MeshDataImpl<Vec3> {
    pub fn mdata_type(&self) -> MdataType { MdataType::Vec3 }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn mesh_basics() {
        let mut m = Mesh::new();
        m.add_node(Node::new(Vec3::new(0.0, 0.0, 0.0)));
        m.add_node(Node::new(Vec3::new(1.0, 0.0, 0.0)));
        m.add_node(Node::new(Vec3::new(0.0, 1.0, 0.0)));
        m.add_node(Node::new(Vec3::new(1.0, 1.0, 0.0)));
        m.add_tri(Triangle::new(0, 1, 2));
        m.add_tri(Triangle::new(1, 3, 2));
        m.rebuild_corners(); m.rebuild_lookup();
        assert_eq!(m.corners.len(), 6);
        assert!(m.corners.iter().any(|c| c.opposite >= 0));
        m.compute_vertex_normals();
        assert!((m.nodes[0].normal.z - 1.0).abs() < 1e-6);
        let (area, cm) = m.compute_center_of_mass();
        assert!((area - 1.0).abs() < 1e-6);
        assert!((cm.x - 0.5).abs() < 1e-6 && (cm.y - 0.5).abs() < 1e-6);
        m.remove_nodes(&[3]);
        assert_eq!(m.nodes.len(), 3); assert_eq!(m.tris.len(), 1);
    } }
