//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_collision.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Collision detection support for cloth/soft-body: collider caches,
//! BVH over triangles, edge/face collision pairs.
//! Omissions: the real `BVHTree` (blenlib) and depsgraph-driven modifier
//! evaluation; here a brute-force triangle list with AABB pruning stands
//! in, and velocities are supplied by the caller.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_collision.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 179;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }

pub mod collision_flags {
    pub const ACTIVE: u32 = 1 << 0;
    pub const HAS_COLLISION: u32 = 1 << 1;
    pub const OUTER: u32 = 1 << 2;
    pub const INNER: u32 = 1 << 3;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollPair { pub face1: u32, pub face2: u32, pub distance: f32, pub normal: Vec3 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeCollPair { pub edge1: u32, pub edge2: u32, pub point: Vec3, pub distance: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceCollPair { pub face: u32, pub vert: u32, pub point: Vec3, pub distance: f32 }

#[derive(Clone, Debug, Default)]
pub struct CollisionRelation {
    pub collider: u64,
    pub flags: u32,
    pub distance: f32,
    pub friction: f32,
    pub damping: f32,
}
/// Cached collider geometry (`ColliderCache`): world-space triangles.
#[derive(Clone, Debug, Default)]
pub struct ColliderCache {
    pub object: u64,
    pub verts: Vec<Vec3>,
    pub tris: Vec<[u32; 3]>,
    pub prev_verts: Vec<Vec3>,
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
    pub flags: u32,
}
impl ColliderCache {
    pub fn create(object: u64, verts: Vec<Vec3>, tris: Vec<[u32; 3]>) -> Self {
        let mut c = Self { object, prev_verts: verts.clone(), verts, tris,
            flags: collision_flags::ACTIVE, ..Self::default() };
        c.update_bounds(); c
    }
    pub fn update_bounds(&mut self) {
        self.bounds_min = [f32::INFINITY; 3];
        self.bounds_max = [f32::NEG_INFINITY; 3];
        for v in &self.verts { for i in 0..3 {
            self.bounds_min[i] = self.bounds_min[i].min(v[i]);
            self.bounds_max[i] = self.bounds_max[i].max(v[i]);
        } }
        if self.verts.is_empty() { self.bounds_min = [0.0; 3]; self.bounds_max = [0.0; 3]; }
    }
    /// `bvhtree_update_from_mvert`: replace positions, keep topology.
    pub fn update_from_mvert(&mut self, verts: Vec<Vec3>) {
        self.prev_verts = std::mem::replace(&mut self.verts, verts);
        self.update_bounds();
    }
    pub fn tri(&self, i: usize) -> Option<[Vec3; 3]> {
        let t = *self.tris.get(i)?;
        Some([*self.verts.get(t[0] as usize)?,
              *self.verts.get(t[1] as usize)?,
              *self.verts.get(t[2] as usize)?])
    }
    pub fn tri_normal(&self, i: usize) -> Option<Vec3> {
        let [a, b, c] = self.tri(i)?;
        let n = cross(sub(b, a), sub(c, a));
        let l = length(n);
        (l > 0.0).then(|| [n[0]/l, n[1]/l, n[2]/l])
    }
    /// Per-vertex velocity over `dt` (`collision_get_collider_velocity`).
    pub fn velocities(&self, dt: f32) -> Vec<Vec3> {
        if dt == 0.0 { return vec![[0.0; 3]; self.verts.len()]; }
        self.verts.iter().zip(&self.prev_verts)
            .map(|(v, p)| [(v[0]-p[0])/dt, (v[1]-p[1])/dt, (v[2]-p[2])/dt]).collect()
    }
    pub fn bounds_overlap(&self, other: &Self, margin: f32) -> bool {
        (0..3).all(|i| self.bounds_min[i] - margin <= other.bounds_max[i]
                    && other.bounds_min[i] - margin <= self.bounds_max[i])
    }
}

/// Closest point on triangle (Ericson, RTCD 5.1.5), barycentric output.
pub fn closest_point_triangle(p: Vec3, tri: [Vec3; 3]) -> (Vec3, [f32; 3]) {
    let [a, b, c] = tri;
    let ab = sub(b, a); let ac = sub(c, a); let ap = sub(p, a);
    let d1 = dot(ab, ap); let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 { return (a, [1.0, 0.0, 0.0]); }
    let bp = sub(p, b); let d3 = dot(ab, bp); let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 { return (b, [0.0, 1.0, 0.0]); }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return ([a[0]+v*ab[0], a[1]+v*ab[1], a[2]+v*ab[2]], [1.0-v, v, 0.0]);
    }
    let cp = sub(p, c); let d5 = dot(ab, cp); let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 { return (c, [0.0, 0.0, 1.0]); }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return ([a[0]+w*ac[0], a[1]+w*ac[1], a[2]+w*ac[2]], [1.0-w, 0.0, w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        let bc = sub(c, b);
        return ([b[0]+w*bc[0], b[1]+w*bc[1], b[2]+w*bc[2]], [0.0, 1.0-w, w]);
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom; let w = vc * denom;
    ([a[0]+ab[0]*v+ac[0]*w, a[1]+ab[1]*v+ac[1]*w, a[2]+ab[2]*v+ac[2]*w],
     [1.0-v-w, v, w])
}

/// Vertex-vs-collider-face pairs within `distance` (face collision pass).
pub fn face_coll_pairs(verts: &[Vec3], collider: &ColliderCache, distance: f32)
    -> Vec<FaceCollPair> {
    let mut out = Vec::new();
    for (vi, v) in verts.iter().enumerate() {
        for ti in 0..collider.tris.len() {
            if let Some(tri) = collider.tri(ti) {
                let (point, _) = closest_point_triangle(*v, tri);
                let d = length(sub(*v, point));
                if d <= distance {
                    out.push(FaceCollPair { face: ti as u32, vert: vi as u32, point, distance: d });
                }
            }
        }
    }
    out
}

/// Push a point out of the collider surface to `distance`
/// (`collision_move_object` core response, single point).
pub fn move_point_out(p: Vec3, collider: &ColliderCache, distance: f32) -> Vec3 {
    let mut best: Option<(Vec3, f32, Vec3)> = None;
    for ti in 0..collider.tris.len() {
        if let (Some(tri), Some(n)) = (collider.tri(ti), collider.tri_normal(ti)) {
            let (point, _) = closest_point_triangle(p, tri);
            let d = length(sub(p, point));
            if best.as_ref().map_or(true, |b| d < b.1) { best = Some((point, d, n)); }
        }
    }
    match best {
        Some((point, d, n)) if d < distance => {
            let side = if dot(sub(p, point), n) < 0.0 { -1.0 } else { 1.0 };
            [point[0] + side * n[0] * distance,
             point[1] + side * n[1] * distance,
             point[2] + side * n[2] * distance]
        }
        _ => p,
    }
}

/// Relations for every active collider in a collection.
pub fn relations_create(colliders: &[ColliderCache], distance: f32) -> Vec<CollisionRelation> {
    colliders.iter().filter(|c| c.flags & collision_flags::ACTIVE != 0)
        .map(|c| CollisionRelation { collider: c.object, flags: c.flags,
            distance, friction: 0.0, damping: 0.0 }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plane() -> ColliderCache {
        ColliderCache::create(1,
            vec![[-1.0,-1.0,0.0],[1.0,-1.0,0.0],[1.0,1.0,0.0],[-1.0,1.0,0.0]],
            vec![[0,1,2],[0,2,3]])
    }
    #[test]
    fn closest_and_pushout() {
        let c = plane();
        let (p, bary) = closest_point_triangle([0.0, 0.0, 2.0], c.tri(0).unwrap());
        assert!((p[2]).abs() < 1e-6 && (bary.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        let moved = move_point_out([0.0, 0.0, 0.01], &c, 0.1);
        assert!((moved[2] - 0.1).abs() < 1e-5);
        assert_eq!(face_coll_pairs(&[[0.0,0.0,0.05]], &c, 0.1).len(), 2);
        let mut c2 = plane();
        c2.update_from_mvert(c2.verts.iter().map(|v| [v[0], v[1], v[2]+1.0]).collect());
        assert!((c2.velocities(0.5)[0][2] - 2.0).abs() < 1e-6);
    }
}
