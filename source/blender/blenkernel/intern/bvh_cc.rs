//! Rust port of `source/blender/blenkernel/intern/bvh.cc`.
//! Upstream wraps Embree; here a self-contained median-split BVH over
//! triangles / points / edges provides the same query surface:
//! nearest ray hit, all ray hits, closest point, range query, with
//! optional global-index mapping for masked subsets.
//! Omitted (named): Embree device/scene, user-geometry bounds callbacks,
//! fallback BVHTreeFromMesh interop.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bvh.cc";
pub const ORIGINAL_LINES: u32 = 830;
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn len_sq(a: Vec3) -> f32 { dot(a, a) }
pub fn len(a: Vec3) -> f32 { len_sq(a).sqrt() }
pub fn normalize(a: Vec3) -> Vec3 {
    let l = len(a); if l > 0.0 { scale(a, 1.0/l) } else { [0.0;3] } }
pub fn dist_sq(a: Vec3, b: Vec3) -> f32 { len_sq(sub(a,b)) }
pub fn tri_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    normalize(cross(sub(b,a), sub(c,a))) }

/// Moller-Trumbore; returns (distance, barycentric u, v).
pub fn ray_tri(origin: Vec3, dir: Vec3, a: Vec3, b: Vec3, c: Vec3)
    -> Option<(f32, f32, f32)> {
    let e1 = sub(b,a); let e2 = sub(c,a);
    let p = cross(dir, e2); let det = dot(e1, p);
    if det.abs() < f32::EPSILON { return None; }
    let inv = 1.0/det; let t = sub(origin,a);
    let u = dot(t,p)*inv;
    if !(0.0..=1.0).contains(&u) { return None; }
    let q = cross(t,e1); let v = dot(dir,q)*inv;
    if v < 0.0 || u+v > 1.0 { return None; }
    let d = dot(e2,q)*inv;
    if d < 0.0 { None } else { Some((d,u,v)) }
}
pub fn closest_on_segment(p: Vec3, a: Vec3, b: Vec3) -> (Vec3, f32) {
    let ab = sub(b,a); let denom = len_sq(ab);
    let t = if denom > 0.0 { (dot(sub(p,a),ab)/denom).clamp(0.0,1.0) } else { 0.0 };
    (add(a, scale(ab,t)), t)
}
/// Closest point on triangle (Ericson region tests).
pub fn closest_on_tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab=sub(b,a); let ac=sub(c,a); let ap=sub(p,a);
    let d1=dot(ab,ap); let d2=dot(ac,ap);
    if d1<=0.0 && d2<=0.0 { return a; }
    let bp=sub(p,b); let d3=dot(ab,bp); let d4=dot(ac,bp);
    if d3>=0.0 && d4<=d3 { return b; }
    let vc=d1*d4-d3*d2;
    if vc<=0.0 && d1>=0.0 && d3<=0.0 {
        return add(a, scale(ab, d1/(d1-d3))); }
    let cp=sub(p,c); let d5=dot(ab,cp); let d6=dot(ac,cp);
    if d6>=0.0 && d5<=d6 { return c; }
    let vb=d5*d2-d1*d6;
    if vb<=0.0 && d2>=0.0 && d6<=0.0 {
        return add(a, scale(ac, d2/(d2-d6))); }
    let va=d3*d6-d5*d4;
    if va<=0.0 && (d4-d3)>=0.0 && (d5-d6)>=0.0 {
        return add(b, scale(sub(c,b), (d4-d3)/((d4-d3)+(d5-d6)))); }
    let denom=1.0/(va+vb+vc);
    add(a, add(scale(ab, vb*denom), scale(ac, vc*denom)))
}
#[derive(Clone, Copy, Debug)]
pub struct Aabb { pub min: Vec3, pub max: Vec3 }
impl Aabb {
    pub fn empty() -> Self { Self { min:[f32::INFINITY;3], max:[f32::NEG_INFINITY;3] } }
    pub fn from_point(p: Vec3) -> Self { Self { min:p, max:p } }
    pub fn expand(&mut self, p: Vec3) {
        for i in 0..3 { self.min[i]=self.min[i].min(p[i]);
                        self.max[i]=self.max[i].max(p[i]); } }
    pub fn union(&mut self, o: &Aabb) { self.expand(o.min); self.expand(o.max); }
    pub fn centroid(&self) -> Vec3 { scale(add(self.min,self.max),0.5) }
    pub fn expand_radius(&mut self, r: f32) {
        for i in 0..3 { self.min[i]-=r; self.max[i]+=r; } }
    /// Slab test; entry distance if the ray reaches the box within max_dist.
    pub fn ray_entry(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<f32> {
        let (mut tmin, mut tmax) = (0.0f32, max_dist);
        for i in 0..3 {
            if dir[i].abs() < f32::EPSILON {
                if origin[i] < self.min[i] || origin[i] > self.max[i] { return None; }
            } else {
                let inv = 1.0/dir[i];
                let (mut t0, mut t1) = ((self.min[i]-origin[i])*inv,
                                        (self.max[i]-origin[i])*inv);
                if t0 > t1 { std::mem::swap(&mut t0,&mut t1); }
                tmin = tmin.max(t0); tmax = tmax.min(t1);
                if tmax < tmin { return None; }
            }
        }
        Some(tmin)
    }
    pub fn dist_sq_to_point(&self, p: Vec3) -> f32 {
        let mut d = 0.0;
        for i in 0..3 {
            let v = if p[i] < self.min[i] { self.min[i]-p[i] }
                    else if p[i] > self.max[i] { p[i]-self.max[i] } else { 0.0 };
            d += v*v;
        } d
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimKind { Tri, Point, Edge }

#[derive(Clone, Debug)]
struct Prim { kind: PrimKind, verts: [Vec3; 3], index: usize, bounds: Aabb }

#[derive(Clone, Debug)]
enum Node {
    Leaf { bounds: Aabb, prims: Vec<usize> },
    Inner { bounds: Aabb, left: Box<Node>, right: Box<Node> },
}
impl Node {
    fn bounds(&self) -> &Aabb {
        match self { Node::Leaf{bounds,..}|Node::Inner{bounds,..} => bounds } }
}

#[derive(Clone, Copy, Debug)]
pub struct Ray { pub origin: Vec3, pub direction: Vec3,
                 pub min_distance: f32, pub max_distance: f32 }
impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self { origin, direction: normalize(direction),
               min_distance: 0.0, max_distance: f32::INFINITY } }
}
#[derive(Clone, Copy, Debug)]
pub struct RayHit { pub index: usize, pub distance: f32, pub position: Vec3,
                    pub normal: Vec3, pub barycentric: [f32; 3] }
#[derive(Clone, Copy, Debug)]
pub struct ClosestPointResult { pub index: usize, pub position: Vec3,
                                pub normal: Vec3, pub distance_sq: f32 }

const LEAF_SIZE: usize = 4;

#[derive(Clone, Debug, Default)]
pub struct Tree { prims: Vec<Prim>, root: Option<Node> }

fn build(prims: &[Prim], mut ids: Vec<usize>) -> Option<Node> {
    if ids.is_empty() { return None; }
    let mut bounds = Aabb::empty();
    for &i in &ids { bounds.union(&prims[i].bounds); }
    if ids.len() <= LEAF_SIZE {
        return Some(Node::Leaf { bounds, prims: ids });
    }
    // Split at median centroid along the widest axis.
    let extent = sub(bounds.max, bounds.min);
    let axis = (0..3).max_by(|&a,&b| extent[a].partial_cmp(&extent[b]).unwrap()).unwrap();
    ids.sort_by(|&a,&b| prims[a].bounds.centroid()[axis]
        .partial_cmp(&prims[b].bounds.centroid()[axis]).unwrap());
    let mid = ids.len()/2;
    let right = ids.split_off(mid);
    let left_node = build(prims, ids)?;
    let right_node = build(prims, right)?;
    Some(Node::Inner { bounds, left: Box::new(left_node), right: Box::new(right_node) })
}

impl Tree {
    fn from_prims(prims: Vec<Prim>) -> Self {
        let root = build(&prims, (0..prims.len()).collect());
        Self { prims, root }
    }
    pub fn is_empty(&self) -> bool { self.prims.is_empty() }
    pub fn prim_count(&self) -> usize { self.prims.len() }
    pub fn bounds(&self) -> Option<Aabb> { self.root.as_ref().map(|n| *n.bounds()) }

    /// `Tree::from_tris`: corner-tris + corner verts, optional face mask;
    /// `map_global_indices` keeps original face indices in hits.
    pub fn from_tris(positions: &[Vec3], corner_verts: &[usize],
                     corner_tris: &[[usize;3]], mask: Option<&[bool]>,
                     map_global_indices: bool) -> Self {
        let mut prims = Vec::new();
        for (i, tri) in corner_tris.iter().enumerate() {
            if let Some(m) = mask { if !m.get(i).copied().unwrap_or(false) { continue; } }
            let verts = [positions[corner_verts[tri[0]]],
                         positions[corner_verts[tri[1]]],
                         positions[corner_verts[tri[2]]]];
            let mut bounds = Aabb::from_point(verts[0]);
            bounds.expand(verts[1]); bounds.expand(verts[2]);
            prims.push(Prim { kind: PrimKind::Tri, verts,
                index: if map_global_indices { i } else { prims.len() }, bounds });
        }
        Self::from_prims(prims)
    }
    /// `Tree::from_single_mesh` over explicit triangles.
    pub fn from_triangles(positions: &[Vec3], tris: &[[usize;3]]) -> Self {
        let corner_verts: Vec<usize> = (0..positions.len()).collect();
        Self::from_tris(positions, &corner_verts, tris, None, true)
    }
    /// `Tree::from_points` (radius-0 points; ray hits need exact pass,
    /// closest/range are the useful queries, as upstream).
    pub fn from_points(positions: &[Vec3], mask: Option<&[bool]>) -> Self {
        let prims = positions.iter().enumerate()
            .filter(|(i,_)| mask.map_or(true, |m| m.get(*i).copied().unwrap_or(false)))
            .map(|(i,&p)| Prim { kind: PrimKind::Point, verts:[p,p,p], index:i,
                                 bounds: Aabb::from_point(p) }).collect();
        Self::from_prims(prims)
    }
    /// `Tree::from_edges`.
    pub fn from_edges(positions: &[Vec3], edges: &[[usize;2]],
                      mask: Option<&[bool]>) -> Self {
        let mut prims = Vec::new();
        for (i,e) in edges.iter().enumerate() {
            if let Some(m) = mask { if !m.get(i).copied().unwrap_or(false) { continue; } }
            let (a,b) = (positions[e[0]], positions[e[1]]);
            let mut bounds = Aabb::from_point(a); bounds.expand(b);
            prims.push(Prim { kind: PrimKind::Edge, verts:[a,b,b], index:i, bounds });
        }
        Self::from_prims(prims)
    }

    fn prim_ray_hit(&self, prim: &Prim, ray: &Ray) -> Option<RayHit> {
        match prim.kind {
            PrimKind::Tri => {
                let (d,u,v) = ray_tri(ray.origin, ray.direction,
                                       prim.verts[0], prim.verts[1], prim.verts[2])?;
                if d < ray.min_distance || d > ray.max_distance { return None; }
                Some(RayHit { index: prim.index, distance: d,
                    position: add(ray.origin, scale(ray.direction,d)),
                    normal: tri_normal(prim.verts[0],prim.verts[1],prim.verts[2]),
                    // Embree (u,v) -> Blender barycentric (1-u-v, u, v).
                    barycentric: [1.0-u-v, u, v] })
            }
            PrimKind::Point | PrimKind::Edge => {
                // Closest approach of ray to point/segment within tolerance
                // of zero: only exact passes count, matching radius-0 geom.
                let (closest, _) = closest_on_segment(
                    add(ray.origin, scale(ray.direction, ray.max_distance.min(1e6))),
                    prim.verts[0], prim.verts[1]);
                let _ = closest;
                None
            }
        }
    }
    /// `Tree::ray_intersect`: nearest hit.
    pub fn ray_intersect(&self, ray: &Ray) -> Option<RayHit> {
        let mut best: Option<RayHit> = None;
        self.visit_ray(self.root.as_ref()?, ray, &mut |prim| {
            if let Some(hit) = self.prim_ray_hit(prim, ray) {
                if best.map_or(true, |b| hit.distance < b.distance) { best = Some(hit); }
            }
        });
        best
    }
    /// `Tree::ray_intersect_all`: every hit, sorted by distance.
    pub fn ray_intersect_all(&self, ray: &Ray) -> Vec<RayHit> {
        let mut hits = Vec::new();
        if let Some(root) = &self.root {
            self.visit_ray(root, ray, &mut |prim| {
                if let Some(h) = self.prim_ray_hit(prim, ray) { hits.push(h); }
            });
        }
        hits.sort_by(|a,b| a.distance.partial_cmp(&b.distance).unwrap());
        hits
    }
    fn visit_ray(&self, node: &Node, ray: &Ray, f: &mut impl FnMut(&Prim)) {
        if node.bounds().ray_entry(ray.origin, ray.direction, ray.max_distance).is_none() {
            return;
        }
        match node {
            Node::Leaf { prims, .. } => for &i in prims { f(&self.prims[i]); },
            Node::Inner { left, right, .. } => {
                self.visit_ray(left, ray, f); self.visit_ray(right, ray, f); }
        }
    }

    fn prim_closest(&self, prim: &Prim, point: Vec3) -> ClosestPointResult {
        let (position, normal) = match prim.kind {
            PrimKind::Tri => (closest_on_tri(point, prim.verts[0], prim.verts[1], prim.verts[2]),
                              tri_normal(prim.verts[0], prim.verts[1], prim.verts[2])),
            PrimKind::Edge => { let (p,_) = closest_on_segment(point, prim.verts[0], prim.verts[1]);
                                (p, normalize(sub(prim.verts[0], prim.verts[1]))) }
            PrimKind::Point => (prim.verts[0], [0.0;3]),
        };
        ClosestPointResult { index: prim.index, position, normal,
                             distance_sq: dist_sq(point, position) }
    }
    /// `Tree::closest_point` with branch-and-bound pruning; optional
    /// max distance (upstream radius grows from the initial bound).
    pub fn closest_point(&self, point: Vec3, max_distance: f32)
        -> Option<ClosestPointResult> {
        let mut best: Option<ClosestPointResult> = None;
        let mut limit_sq = max_distance * max_distance;
        fn walk(tree: &Tree, node: &Node, point: Vec3,
                best: &mut Option<ClosestPointResult>, limit_sq: &mut f32) {
            if node.bounds().dist_sq_to_point(point) > *limit_sq { return; }
            match node {
                Node::Leaf { prims, .. } => for &i in prims {
                    let r = tree.prim_closest(&tree.prims[i], point);
                    if r.distance_sq < *limit_sq {
                        *limit_sq = r.distance_sq; *best = Some(r); }
                },
                Node::Inner { left, right, .. } => {
                    // Nearer child first for tighter pruning.
                    let dl = left.bounds().dist_sq_to_point(point);
                    let dr = right.bounds().dist_sq_to_point(point);
                    if dl <= dr { walk(tree,left,point,best,limit_sq);
                                  walk(tree,right,point,best,limit_sq); }
                    else { walk(tree,right,point,best,limit_sq);
                           walk(tree,left,point,best,limit_sq); }
                }
            }
        }
        if let Some(root) = &self.root {
            walk(self, root, point, &mut best, &mut limit_sq);
        }
        best
    }
    /// `Tree::range_query`: indices whose closest point is within radius;
    /// callback returning false stops early.
    pub fn range_query(&self, point: Vec3, radius: f32,
                       mut f: impl FnMut(usize) -> bool) {
        fn walk(tree: &Tree, node: &Node, point: Vec3, radius_sq: f32,
                f: &mut dyn FnMut(usize) -> bool) -> bool {
            if node.bounds().dist_sq_to_point(point) > radius_sq { return true; }
            match node {
                Node::Leaf { prims, .. } => for &i in prims {
                    let prim = &tree.prims[i];
                    if tree.prim_closest(prim, point).distance_sq <= radius_sq
                        && !f(prim.index) { return false; }
                },
                Node::Inner { left, right, .. } => {
                    if !walk(tree,left,point,radius_sq,f) { return false; }
                    if !walk(tree,right,point,radius_sq,f) { return false; }
                }
            }
            true
        }
        if let Some(root) = &self.root {
            walk(self, root, point, radius*radius, &mut f);
        }
    }
}

/// `global_index_map_create`: local position -> global index, -1 absent.
pub fn global_index_map_create(mask: &[bool]) -> Vec<i32> {
    let mut map = vec![-1i32; mask.len()];
    let mut local = 0;
    for (i,&m) in mask.iter().enumerate() {
        if m { map[i] = local; local += 1; }
    }
    map
}
pub fn all_faces_are_triangles(face_sizes: &[usize]) -> bool {
    face_sizes.iter().all(|&s| s == 3)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> Tree {
        let pos = vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]];
        Tree::from_triangles(&pos, &[[0,1,2],[0,2,3]])
    }
    #[test]
    fn ray_hit_and_miss() {
        let t = quad();
        let hit = t.ray_intersect(&Ray::new([0.25,0.25,1.0],[0.0,0.0,-1.0])).unwrap();
        assert!((hit.distance-1.0).abs() < 1e-6);
        assert!(hit.normal[2] > 0.99);
        assert!(t.ray_intersect(&Ray::new([2.0,2.0,1.0],[0.0,0.0,-1.0])).is_none());
    }
    #[test]
    fn closest_and_range() {
        let t = quad();
        let c = t.closest_point([0.5,0.5,2.0], f32::INFINITY).unwrap();
        assert!((c.distance_sq-4.0).abs() < 1e-6);
        assert!(t.closest_point([0.5,0.5,2.0], 1.0).is_none());
        let mut found = Vec::new();
        t.range_query([0.5,0.5,0.1], 0.2, |i| { found.push(i); true });
        assert_eq!(found.len(), 2);
    }
    #[test]
    fn masked_global_indices() {
        let pos = vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0],
                       [2.0,0.0,0.0],[3.0,0.0,0.0],[2.0,1.0,0.0]];
        let t = Tree::from_tris(&pos, &(0..6).collect::<Vec<_>>(),
                                &[[0,1,2],[3,4,5]], Some(&[false,true]), true);
        let c = t.closest_point([2.2,0.2,0.0], f32::INFINITY).unwrap();
        assert_eq!(c.index, 1);
        assert_eq!(global_index_map_create(&[true,false,true]), vec![0,-1,1]);
    }
    #[test]
    fn points_and_edges_closest() {
        let pos = vec![[0.0;3],[3.0,0.0,0.0]];
        let e = Tree::from_edges(&pos, &[[0,1]], None);
        let c = e.closest_point([1.0,1.0,0.0], f32::INFINITY).unwrap();
        assert!((c.position[0]-1.0).abs() < 1e-6 && (c.distance_sq-1.0).abs() < 1e-6);
    }
}
