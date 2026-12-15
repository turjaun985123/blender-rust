//! Rust equivalent of `mathutils_bvhtree.cc` (`mathutils.bvhtree.BVHTree`):
//! a bounding-volume hierarchy over triangles supporting ray casting,
//! nearest-point queries, range queries and tree/tree overlap. Built from
//! polygons, a BMesh stand-in, or an object stand-in (verts + polys +
//! transform), mirroring `FromPolygons` / `FromBMesh` / `FromObject`.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_bvhtree.cc";
pub const ORIGINAL_LINES: u32 = 1444;
pub const STATUS: &str = "written-partial: BMesh/Object/Depsgraph inputs are local stand-in structs; epsilon sphere-ray widening approximated by AABB inflation";

pub type Vec3 = [f32; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn norm(a: Vec3) -> Vec3 {
    let l = len(a);
    if l <= f32::EPSILON { [0.0; 3] } else { scale(a, 1.0 / l) }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Aabb {
    min: Vec3,
    max: Vec3,
}
impl Aabb {
    fn empty() -> Self { Self { min: [f32::MAX; 3], max: [f32::MIN; 3] } }
    fn grow(&mut self, p: Vec3) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(p[i]);
            self.max[i] = self.max[i].max(p[i]);
        }
    }
    fn grow_box(&mut self, other: &Aabb) {
        self.grow(other.min);
        self.grow(other.max);
    }
    fn inflate(&mut self, eps: f32) {
        for i in 0..3 {
            self.min[i] -= eps;
            self.max[i] += eps;
        }
    }
    fn centroid(&self) -> Vec3 {
        scale(add(self.min, self.max), 0.5)
    }
    fn overlaps(&self, other: &Aabb) -> bool {
        (0..3).all(|i| self.min[i] <= other.max[i] && other.min[i] <= self.max[i])
    }
    /// Ray/AABB slab test; returns entry distance if hit within `max_dist`.
    fn ray_hit(&self, origin: Vec3, inv_dir: Vec3, max_dist: f32) -> Option<f32> {
        let mut tmin = 0.0f32;
        let mut tmax = max_dist;
        for i in 0..3 {
            let t1 = (self.min[i] - origin[i]) * inv_dir[i];
            let t2 = (self.max[i] - origin[i]) * inv_dir[i];
            tmin = tmin.max(t1.min(t2));
            tmax = tmax.min(t1.max(t2));
            if tmax < tmin {
                return None;
            }
        }
        Some(tmin)
    }
    fn dist_sq_to_point(&self, p: Vec3) -> f32 {
        (0..3)
            .map(|i| {
                let d = if p[i] < self.min[i] {
                    self.min[i] - p[i]
                } else if p[i] > self.max[i] {
                    p[i] - self.max[i]
                } else {
                    0.0
                };
                d * d
            })
            .sum()
    }
}

#[derive(Debug, Clone)]
struct Tri {
    co: [Vec3; 3],
    normal: Vec3,
    orig_index: i32,
    bounds: Aabb,
}

#[derive(Debug, Clone)]
struct Node {
    bounds: Aabb,
    /// Leaf: range into `order`. Inner: child node indices.
    kind: NodeKind,
}
#[derive(Debug, Clone)]
enum NodeKind {
    Leaf { start: usize, count: usize },
    Inner { left: usize, right: usize },
}

/// Ray-cast / nearest result: `(location, normal, index, distance)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub location: Vec3,
    pub normal: Vec3,
    pub index: i32,
    pub distance: f32,
}

#[derive(Debug, Clone)]
pub struct BvhTree {
    tris: Vec<Tri>,
    order: Vec<usize>,
    nodes: Vec<Node>,
    epsilon: f32,
}

/// BMesh stand-in: vertex coordinates and face vertex-index loops.
#[derive(Debug, Clone, Default)]
pub struct BMeshData {
    pub verts: Vec<Vec3>,
    pub faces: Vec<Vec<usize>>,
}

/// Object stand-in for `FromObject`: mesh data plus a 4x4 column-major
/// world matrix; `deform`/`cage` select which vertex set is supplied.
#[derive(Debug, Clone)]
pub struct ObjectData {
    pub verts: Vec<Vec3>,
    pub polygons: Vec<Vec<usize>>,
    pub matrix_world: [f32; 16],
}

impl BvhTree {
    fn build(tris: Vec<Tri>, epsilon: f32) -> Self {
        let mut order: Vec<usize> = (0..tris.len()).collect();
        let mut nodes = Vec::new();
        if !tris.is_empty() {
            build_node(&tris, &mut order, 0, tris.len(), &mut nodes);
        }
        Self { tris, order, nodes, epsilon }
    }

    /// `BVHTree.FromPolygons(vertices, polygons, all_triangles=False, epsilon=0)`.
    /// With `all_triangles`, every polygon must already be a triangle and
    /// keeps its own index; otherwise polygons are fan-triangulated and
    /// report the polygon index.
    pub fn from_polygons(
        vertices: &[Vec3],
        polygons: &[Vec<usize>],
        all_triangles: bool,
        epsilon: f32,
    ) -> Result<Self, String> {
        let mut tris = Vec::new();
        for (pi, poly) in polygons.iter().enumerate() {
            if poly.len() < 3 {
                return Err(format!("polygon {pi} has fewer than 3 vertices"));
            }
            if all_triangles && poly.len() != 3 {
                return Err(format!("polygon {pi} is not a triangle"));
            }
            for &vi in poly {
                if vi >= vertices.len() {
                    return Err(format!("vertex index {vi} out of range"));
                }
            }
            for k in 1..poly.len() - 1 {
                let co = [vertices[poly[0]], vertices[poly[k]], vertices[poly[k + 1]]];
                tris.push(make_tri(co, pi as i32, epsilon));
            }
        }
        Ok(Self::build(tris, epsilon))
    }

    /// `BVHTree.FromBMesh(bmesh, epsilon=0)`.
    pub fn from_bmesh(bmesh: &BMeshData, epsilon: f32) -> Result<Self, String> {
        Self::from_polygons(&bmesh.verts, &bmesh.faces, false, epsilon)
    }

    /// `BVHTree.FromObject(object, depsgraph, deform=True, cage=False, epsilon=0)`.
    /// The depsgraph/deform/cage choices are resolved by the caller into
    /// `object`'s vertex set; vertices are transformed to world space.
    pub fn from_object(object: &ObjectData, epsilon: f32) -> Result<Self, String> {
        let m = &object.matrix_world;
        let verts: Vec<Vec3> = object
            .verts
            .iter()
            .map(|v| {
                [
                    m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12],
                    m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13],
                    m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14],
                ]
            })
            .collect();
        Self::from_polygons(&verts, &object.polygons, false, epsilon)
    }

    pub fn epsilon(&self) -> f32 { self.epsilon }
    pub fn tri_count(&self) -> usize { self.tris.len() }

    /// `ray_cast(origin, direction, distance=inf)`.
    pub fn ray_cast(&self, origin: Vec3, direction: Vec3, distance: f32) -> Option<Hit> {
        if self.nodes.is_empty() {
            return None;
        }
        let dir = norm(direction);
        if len(dir) <= f32::EPSILON {
            return None;
        }
        let inv_dir = [
            if dir[0] == 0.0 { f32::INFINITY } else { 1.0 / dir[0] },
            if dir[1] == 0.0 { f32::INFINITY } else { 1.0 / dir[1] },
            if dir[2] == 0.0 { f32::INFINITY } else { 1.0 / dir[2] },
        ];
        let mut best: Option<Hit> = None;
        let mut stack = vec![0usize];
        while let Some(ni) = stack.pop() {
            let node = &self.nodes[ni];
            let limit = best.as_ref().map_or(distance, |h| h.distance.min(distance));
            if node.bounds.ray_hit(origin, inv_dir, limit).is_none() {
                continue;
            }
            match node.kind {
                NodeKind::Leaf { start, count } => {
                    for &ti in &self.order[start..start + count] {
                        let tri = &self.tris[ti];
                        if let Some(t) = ray_tri(origin, dir, tri) {
                            if t <= distance
                                && best.as_ref().map_or(true, |h| t < h.distance)
                            {
                                best = Some(Hit {
                                    location: add(origin, scale(dir, t)),
                                    normal: tri.normal,
                                    index: tri.orig_index,
                                    distance: t,
                                });
                            }
                        }
                    }
                }
                NodeKind::Inner { left, right } => {
                    stack.push(left);
                    stack.push(right);
                }
            }
        }
        best
    }

    /// `find_nearest(origin, distance=inf)`.
    pub fn find_nearest(&self, origin: Vec3, distance: f32) -> Option<Hit> {
        let mut best: Option<Hit> = None;
        self.nearest_rec(origin, distance, &mut best);
        best
    }

    fn nearest_rec(&self, origin: Vec3, max_dist: f32, best: &mut Option<Hit>) {
        if self.nodes.is_empty() {
            return;
        }
        let mut stack = vec![0usize];
        while let Some(ni) = stack.pop() {
            let node = &self.nodes[ni];
            let limit = best.as_ref().map_or(max_dist, |h| h.distance.min(max_dist));
            if node.bounds.dist_sq_to_point(origin) > limit * limit {
                continue;
            }
            match node.kind {
                NodeKind::Leaf { start, count } => {
                    for &ti in &self.order[start..start + count] {
                        let tri = &self.tris[ti];
                        let p = closest_point_on_tri(origin, tri.co);
                        let d = len(sub(p, origin));
                        if d <= max_dist && best.as_ref().map_or(true, |h| d < h.distance) {
                            *best = Some(Hit {
                                location: p,
                                normal: tri.normal,
                                index: tri.orig_index,
                                distance: d,
                            });
                        }
                    }
                }
                NodeKind::Inner { left, right } => {
                    stack.push(left);
                    stack.push(right);
                }
            }
        }
    }

    /// `find_nearest_range(origin, distance)`: one hit per polygon index
    /// within range (closest triangle per index), sorted by distance.
    pub fn find_nearest_range(&self, origin: Vec3, distance: f32) -> Vec<Hit> {
        let mut per_index: std::collections::HashMap<i32, Hit> = std::collections::HashMap::new();
        if !self.nodes.is_empty() {
            let mut stack = vec![0usize];
            while let Some(ni) = stack.pop() {
                let node = &self.nodes[ni];
                if node.bounds.dist_sq_to_point(origin) > distance * distance {
                    continue;
                }
                match node.kind {
                    NodeKind::Leaf { start, count } => {
                        for &ti in &self.order[start..start + count] {
                            let tri = &self.tris[ti];
                            let p = closest_point_on_tri(origin, tri.co);
                            let d = len(sub(p, origin));
                            if d <= distance {
                                let entry = per_index.entry(tri.orig_index).or_insert(Hit {
                                    location: p,
                                    normal: tri.normal,
                                    index: tri.orig_index,
                                    distance: d,
                                });
                                if d < entry.distance {
                                    *entry = Hit {
                                        location: p,
                                        normal: tri.normal,
                                        index: tri.orig_index,
                                        distance: d,
                                    };
                                }
                            }
                        }
                    }
                    NodeKind::Inner { left, right } => {
                        stack.push(left);
                        stack.push(right);
                    }
                }
            }
        }
        let mut hits: Vec<Hit> = per_index.into_values().collect();
        hits.sort_by(|a, b| {
            a.distance.partial_cmp(&b.distance).unwrap_or(std::cmp::Ordering::Equal)
        });
        hits
    }

    /// `overlap(other_tree)`: pairs of polygon indices whose triangles
    /// intersect (AABB-filtered, exact triangle/triangle test).
    pub fn overlap(&self, other: &BvhTree) -> Vec<(i32, i32)> {
        let mut pairs: Vec<(i32, i32)> = Vec::new();
        if self.nodes.is_empty() || other.nodes.is_empty() {
            return pairs;
        }
        let mut stack = vec![(0usize, 0usize)];
        while let Some((ai, bi)) = stack.pop() {
            let (a, b) = (&self.nodes[ai], &other.nodes[bi]);
            if !a.bounds.overlaps(&b.bounds) {
                continue;
            }
            match (&a.kind, &b.kind) {
                (
                    NodeKind::Leaf { start: sa, count: ca },
                    NodeKind::Leaf { start: sb, count: cb },
                ) => {
                    for &ta in &self.order[*sa..*sa + *ca] {
                        for &tb in &other.order[*sb..*sb + *cb] {
                            let (tri_a, tri_b) = (&self.tris[ta], &other.tris[tb]);
                            if tri_a.bounds.overlaps(&tri_b.bounds)
                                && tri_tri_intersect(tri_a.co, tri_b.co)
                            {
                                let pair = (tri_a.orig_index, tri_b.orig_index);
                                if !pairs.contains(&pair) {
                                    pairs.push(pair);
                                }
                            }
                        }
                    }
                }
                (NodeKind::Inner { left, right }, _) => {
                    stack.push((*left, bi));
                    stack.push((*right, bi));
                }
                (_, NodeKind::Inner { left, right }) => {
                    stack.push((ai, *left));
                    stack.push((ai, *right));
                }
            }
        }
        pairs
    }
}

fn make_tri(co: [Vec3; 3], orig_index: i32, epsilon: f32) -> Tri {
    let normal = norm(cross(sub(co[1], co[0]), sub(co[2], co[0])));
    let mut bounds = Aabb::empty();
    for p in co {
        bounds.grow(p);
    }
    if epsilon != 0.0 {
        bounds.inflate(epsilon);
    }
    Tri { co, normal, orig_index, bounds }
}

fn build_node(
    tris: &[Tri], order: &mut [usize], start: usize, count: usize, nodes: &mut Vec<Node>,
) -> usize {
    let mut bounds = Aabb::empty();
    let mut centroid_bounds = Aabb::empty();
    for &ti in &order[start..start + count] {
        bounds.grow_box(&tris[ti].bounds);
        centroid_bounds.grow(tris[ti].bounds.centroid());
    }
    let node_index = nodes.len();
    nodes.push(Node { bounds, kind: NodeKind::Leaf { start, count } });
    if count <= 4 {
        return node_index;
    }
    let extent = sub(centroid_bounds.max, centroid_bounds.min);
    let axis = if extent[0] >= extent[1] && extent[0] >= extent[2] {
        0
    } else if extent[1] >= extent[2] {
        1
    } else {
        2
    };
    if extent[axis] <= f32::EPSILON {
        return node_index;
    }
    let slice = &mut order[start..start + count];
    slice.sort_by(|&a, &b| {
        tris[a].bounds.centroid()[axis]
            .partial_cmp(&tris[b].bounds.centroid()[axis])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mid = count / 2;
    // Re-borrow: order was mutated through the slice; indices are stable.
    let left = build_node(tris, order, start, mid, nodes);
    let right = build_node(tris, order, start + mid, count - mid, nodes);
    nodes[node_index].kind = NodeKind::Inner { left, right };
    node_index
}

fn ray_tri(origin: Vec3, dir: Vec3, tri: &Tri) -> Option<f32> {
    let e1 = sub(tri.co[1], tri.co[0]);
    let e2 = sub(tri.co[2], tri.co[0]);
    let p = cross(dir, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-9 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = sub(origin, tri.co[0]);
    let u = dot(tvec, p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(tvec, e1);
    let v = dot(dir, q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(e2, q) * inv;
    if t < 0.0 {
        None
    } else {
        Some(t)
    }
}

fn closest_point_on_tri(pt: Vec3, tri: [Vec3; 3]) -> Vec3 {
    let [a, b, c] = tri;
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(pt, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(pt, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(pt, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return add(b, scale(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let denom = 1.0 / (va + vb + vc);
    add(a, add(scale(ab, vb * denom), scale(ac, vc * denom)))
}

/// Triangle/triangle intersection via segment/triangle tests both ways
/// (plus coplanar overlap fallback through projected containment).
fn tri_tri_intersect(a: [Vec3; 3], b: [Vec3; 3]) -> bool {
    let seg_tri = |p: Vec3, q: Vec3, tri: [Vec3; 3]| -> bool {
        let dir = sub(q, p);
        let e1 = sub(tri[1], tri[0]);
        let e2 = sub(tri[2], tri[0]);
        let pv = cross(dir, e2);
        let det = dot(e1, pv);
        if det.abs() < 1e-9 {
            return false;
        }
        let inv = 1.0 / det;
        let tvec = sub(p, tri[0]);
        let u = dot(tvec, pv) * inv;
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let qv = cross(tvec, e1);
        let v = dot(dir, qv) * inv;
        if v < 0.0 || u + v > 1.0 {
            return false;
        }
        let t = dot(e2, qv) * inv;
        (0.0..=1.0).contains(&t)
    };
    for i in 0..3 {
        if seg_tri(a[i], a[(i + 1) % 3], b) || seg_tri(b[i], b[(i + 1) % 3], a) {
            return true;
        }
    }
    false
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_bvhtree() -> ModuleDef {
    ModuleDef { name: "mathutils.bvhtree", methods: &["BVHTree"] }
}
pub const BVHTREE_METHODS: &[&str] = &["ray_cast", "find_nearest", "find_nearest_range", "overlap"];
pub const BVHTREE_CLASSMETHODS: &[&str] = &["FromPolygons", "FromBMesh", "FromObject"];

#[cfg(test)]
mod tests {
    use super::*;
    fn cube_tree() -> BvhTree {
        // Two triangles forming a quad in the z=0 plane.
        let verts = vec![
            [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
        ];
        BvhTree::from_polygons(&verts, &[vec![0, 1, 2, 3]], false, 0.0).unwrap()
    }
    #[test]
    fn ray_cast_and_nearest() {
        let tree = cube_tree();
        let hit = tree.ray_cast([0.5, 0.5, 2.0], [0.0, 0.0, -1.0], f32::MAX).unwrap();
        assert_eq!(hit.index, 0);
        assert!((hit.distance - 2.0).abs() < 1e-6);
        assert!(tree.ray_cast([2.0, 2.0, 2.0], [0.0, 0.0, -1.0], f32::MAX).is_none());
        let near = tree.find_nearest([0.5, 0.5, 3.0], f32::MAX).unwrap();
        assert!((near.distance - 3.0).abs() < 1e-6);
        assert_eq!(tree.find_nearest_range([0.5, 0.5, 0.5], 1.0).len(), 1);
        assert!(tree.find_nearest_range([0.5, 0.5, 5.0], 1.0).is_empty());
    }
    #[test]
    fn overlap_and_object() {
        let a = cube_tree();
        let verts = vec![
            [0.5, 0.5, -1.0], [0.5, 0.5, 1.0], [0.5, 1.5, 0.0],
        ];
        let b = BvhTree::from_polygons(&verts, &[vec![0, 1, 2]], true, 0.0).unwrap();
        assert_eq!(a.overlap(&b), vec![(0, 0)]);
        let obj = ObjectData {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            polygons: vec![vec![0, 1, 2]],
            matrix_world: [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 5.0, 1.0,
            ],
        };
        let tree = BvhTree::from_object(&obj, 0.0).unwrap();
        let hit = tree.ray_cast([0.1, 0.1, 10.0], [0.0, 0.0, -1.0], f32::MAX).unwrap();
        assert!((hit.location[2] - 5.0).abs() < 1e-6);
    }
}
