//! Rust port of `source/blender/blenkernel/intern/bvhutils.cc`.
//! Mesh BVH construction (verts / edges / legacy faces / corner tris)
//! with nearest-point and sphere-cast queries, plus loose-geometry
//! masks. Self-contained linear/BVH search over element bounds.
//! Omitted (named): kdop BVH tree internals, Mesh/PointCloud runtime
//! caches, watertight ray-triangle variant.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bvhutils.cc";
pub const ORIGINAL_LINES: u32 = 812;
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

#[derive(Clone, Copy, Debug)]
pub struct Ray { pub origin: Vec3, pub direction: Vec3, pub radius: f32 }
#[derive(Clone, Copy, Debug)]
pub struct RayHit { pub index: i32, pub dist: f32, pub co: Vec3, pub no: Vec3 }
impl Default for RayHit {
    fn default() -> Self { Self { index:-1, dist:f32::MAX, co:[0.0;3], no:[0.0;3] } }
}
#[derive(Clone, Copy, Debug)]
pub struct Nearest { pub index: i32, pub dist_sq: f32, pub co: Vec3, pub no: Vec3 }
impl Default for Nearest {
    fn default() -> Self { Self { index:-1, dist_sq:f32::MAX, co:[0.0;3], no:[0.0;3] } }
}

/// `bvhtree_ray_tri_intersection`: distance or f32::MAX.
pub fn bvhtree_ray_tri_intersection(ray: &Ray, v0: Vec3, v1: Vec3, v2: Vec3) -> f32 {
    ray_tri(ray.origin, ray.direction, v0, v1, v2).map_or(f32::MAX, |(d,_,_)| d)
}
/// `bvhtree_sphereray_tri_intersection`: swept-sphere vs triangle,
/// approximated by closest approach between the swept segment and the
/// triangle (exact for face/edge/vertex features via sampling the
/// segment's closest point on the triangle iteratively).
pub fn bvhtree_sphereray_tri_intersection(ray: &Ray, radius: f32, max_dist: f32,
                                          v0: Vec3, v1: Vec3, v2: Vec3) -> f32 {
    if radius == 0.0 { return bvhtree_ray_tri_intersection(ray, v0, v1, v2); }
    // Distance from moving sphere centre to triangle as function of t is
    // convex-ish; ternary search for first contact via bisection on the
    // signed gap after locating the minimum.
    let gap = |t: f32| -> f32 {
        let centre = add(ray.origin, scale(ray.direction, t));
        len(sub(centre, closest_on_tri(centre, v0, v1, v2))) - radius
    };
    if gap(0.0) <= 0.0 { return 0.0; }
    let (mut lo, mut hi) = (0.0f32, max_dist);
    // Find minimum gap sample.
    let mut best_t = 0.0; let mut best_g = f32::MAX;
    for i in 0..=32 {
        let t = max_dist * i as f32 / 32.0;
        let g = gap(t);
        if g < best_g { best_g = g; best_t = t; }
    }
    if best_g > 0.0 { return f32::MAX; }
    hi = best_t;
    for _ in 0..40 {
        let mid = 0.5*(lo+hi);
        if gap(mid) <= 0.0 { hi = mid; } else { lo = mid; }
    }
    hi
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKind { Verts, Edges, Faces, CornerTris }

/// `BVHTreeFromMesh`: element bounds + source geometry for callbacks.
#[derive(Clone, Debug)]
pub struct BvhTreeFromMesh {
    pub kind: TreeKind,
    pub vert_positions: Vec<Vec3>,
    pub edges: Vec<[usize;2]>,
    /// Legacy faces; v4 == usize::MAX for triangles.
    pub faces: Vec<[usize;4]>,
    pub corner_verts: Vec<usize>,
    pub corner_tris: Vec<[usize;3]>,
    pub elem_bounds: Vec<Aabb>,
    /// Original element index per tree element (mask support).
    pub elem_index: Vec<usize>,
}
impl BvhTreeFromMesh {
    fn tri_verts(&self, elem: usize) -> [Vec3;3] {
        match self.kind {
            TreeKind::CornerTris => {
                let t = self.corner_tris[self.elem_index[elem]];
                [self.vert_positions[self.corner_verts[t[0]]],
                 self.vert_positions[self.corner_verts[t[1]]],
                 self.vert_positions[self.corner_verts[t[2]]]]
            }
            _ => { let f = self.faces[self.elem_index[elem]];
                   [self.vert_positions[f[0]], self.vert_positions[f[1]],
                    self.vert_positions[f[2]]] }
        }
    }
    pub fn nearest_point(&self, co: Vec3, max_dist_sq: f32) -> Nearest {
        let mut nearest = Nearest { dist_sq: max_dist_sq, ..Default::default() };
        for elem in 0..self.elem_index.len() {
            if self.elem_bounds[elem].dist_sq_to_point(co) >= nearest.dist_sq { continue; }
            let idx = self.elem_index[elem] as i32;
            match self.kind {
                TreeKind::Verts => {
                    let p = self.vert_positions[self.elem_index[elem]];
                    let d = dist_sq(co, p);
                    if d < nearest.dist_sq {
                        nearest = Nearest { index: idx, dist_sq: d, co: p,
                                            no: normalize(sub(co, p)) };
                    }
                }
                TreeKind::Edges => {
                    let e = self.edges[self.elem_index[elem]];
                    let (a,b) = (self.vert_positions[e[0]], self.vert_positions[e[1]]);
                    let (p,_) = closest_on_segment(co, a, b);
                    let d = dist_sq(co, p);
                    if d < nearest.dist_sq {
                        nearest = Nearest { index: idx, dist_sq: d, co: p,
                                            no: normalize(sub(a,b)) };
                    }
                }
                TreeKind::Faces | TreeKind::CornerTris => {
                    let mut tris = vec![self.tri_verts(elem)];
                    if self.kind == TreeKind::Faces {
                        let f = self.faces[self.elem_index[elem]];
                        if f[3] != usize::MAX {
                            tris.push([self.vert_positions[f[0]],
                                       self.vert_positions[f[2]],
                                       self.vert_positions[f[3]]]);
                        }
                    }
                    for t in tris {
                        let p = closest_on_tri(co, t[0], t[1], t[2]);
                        let d = dist_sq(co, p);
                        if d < nearest.dist_sq {
                            nearest = Nearest { index: idx, dist_sq: d, co: p,
                                                no: tri_normal(t[0],t[1],t[2]) };
                        }
                    }
                }
            }
        }
        nearest
    }
    /// Sphere-cast (radius 0 = ray-cast) against all elements.
    pub fn spherecast(&self, ray: &Ray, max_dist: f32) -> RayHit {
        let mut hit = RayHit { dist: max_dist, ..Default::default() };
        for elem in 0..self.elem_index.len() {
            let mut bounds = self.elem_bounds[elem];
            bounds.expand_radius(ray.radius);
            if bounds.ray_entry(ray.origin, ray.direction, hit.dist).is_none() { continue; }
            let idx = self.elem_index[elem] as i32;
            match self.kind {
                TreeKind::Verts => {
                    let p = self.vert_positions[self.elem_index[elem]];
                    if let Some(d) = sphere_ray_dist(ray, p) {
                        if d >= 0.0 && d < hit.dist {
                            hit = RayHit { index: idx, dist: d,
                                co: add(ray.origin, scale(ray.direction,d)),
                                no: normalize(sub(hit_co(ray,d), p)) };
                        }
                    }
                }
                TreeKind::Edges => {
                    let e = self.edges[self.elem_index[elem]];
                    let (a,b) = (self.vert_positions[e[0]], self.vert_positions[e[1]]);
                    // Sample-free: distance ray-to-segment via closest params.
                    if let Some(d) = ray_segment_dist(ray, a, b) {
                        if d >= 0.0 && d < hit.dist {
                            hit = RayHit { index: idx, dist: d,
                                co: add(ray.origin, scale(ray.direction,d)),
                                no: normalize(sub(a,b)) };
                        }
                    }
                }
                TreeKind::Faces | TreeKind::CornerTris => {
                    let mut tris = vec![self.tri_verts(elem)];
                    if self.kind == TreeKind::Faces {
                        let f = self.faces[self.elem_index[elem]];
                        if f[3] != usize::MAX {
                            tris.push([self.vert_positions[f[0]],
                                       self.vert_positions[f[2]],
                                       self.vert_positions[f[3]]]);
                        }
                    }
                    for t in tris {
                        let d = if ray.radius == 0.0 {
                            bvhtree_ray_tri_intersection(ray, t[0], t[1], t[2])
                        } else {
                            bvhtree_sphereray_tri_intersection(
                                ray, ray.radius, hit.dist, t[0], t[1], t[2])
                        };
                        if d >= 0.0 && d < hit.dist {
                            hit = RayHit { index: idx, dist: d,
                                co: add(ray.origin, scale(ray.direction,d)),
                                no: tri_normal(t[0],t[1],t[2]) };
                        }
                    }
                }
            }
        }
        hit
    }
}
fn hit_co(ray: &Ray, d: f32) -> Vec3 { add(ray.origin, scale(ray.direction,d)) }
fn sphere_ray_dist(ray: &Ray, centre: Vec3) -> Option<f32> {
    let oc = sub(ray.origin, centre);
    let b = dot(oc, ray.direction);
    let c = dot(oc,oc) - ray.radius*ray.radius;
    let disc = b*b - c;
    if disc < 0.0 { return None; }
    let d = -b - disc.sqrt();
    if d >= 0.0 { Some(d) } else { Some((-b + disc.sqrt()).max(0.0)) }
}
fn ray_segment_dist(ray: &Ray, a: Vec3, b: Vec3) -> Option<f32> {
    // Closest points between ray (t>=0) and segment; hit if within radius.
    let u = ray.direction; let v = sub(b,a); let w = sub(ray.origin,a);
    let (uu,uv,vv,uw,vw) = (dot(u,u),dot(u,v),dot(v,v),dot(u,w),dot(v,w));
    let denom = uu*vv-uv*uv;
    let (mut t, mut s) = if denom > f32::EPSILON {
        ((uv*vw-vv*uw)/denom, (uu*vw-uv*uw)/denom)
    } else { (0.0, 0.0) };
    s = s.clamp(0.0,1.0);
    t = (dot(sub(add(a,scale(v,s)), ray.origin), u)/uu).max(0.0);
    let on_ray = hit_co(ray,t);
    let on_seg = add(a, scale(v,s));
    if len(sub(on_ray,on_seg)) <= ray.radius.max(1e-6) {
        // Back off along ray by sphere contact offset.
        let back = (ray.radius*ray.radius
            - len_sq(sub(on_ray,on_seg))).max(0.0).sqrt();
        Some((t-back).max(0.0))
    } else { None }
}

fn bounds_of(positions: &[Vec3], verts: &[usize]) -> Aabb {
    let mut b = Aabb::from_point(positions[verts[0]]);
    for &v in &verts[1..] { b.expand(positions[v]); }
    b
}
pub fn bvhtree_from_mesh_verts_ex(positions: &[Vec3], mask: Option<&[bool]>)
    -> BvhTreeFromMesh {
    let mut t = BvhTreeFromMesh { kind: TreeKind::Verts,
        vert_positions: positions.to_vec(), edges: vec![], faces: vec![],
        corner_verts: vec![], corner_tris: vec![], elem_bounds: vec![],
        elem_index: vec![] };
    for i in 0..positions.len() {
        if mask.map_or(false, |m| !m.get(i).copied().unwrap_or(false)) { continue; }
        t.elem_bounds.push(Aabb::from_point(positions[i]));
        t.elem_index.push(i);
    } t
}
pub fn bvhtree_from_mesh_edges_ex(positions: &[Vec3], edges: &[[usize;2]],
                                  mask: Option<&[bool]>) -> BvhTreeFromMesh {
    let mut t = BvhTreeFromMesh { kind: TreeKind::Edges,
        vert_positions: positions.to_vec(), edges: edges.to_vec(), faces: vec![],
        corner_verts: vec![], corner_tris: vec![], elem_bounds: vec![],
        elem_index: vec![] };
    for (i,e) in edges.iter().enumerate() {
        if mask.map_or(false, |m| !m.get(i).copied().unwrap_or(false)) { continue; }
        t.elem_bounds.push(bounds_of(positions, e));
        t.elem_index.push(i);
    } t
}
pub fn bvhtree_from_mesh_corner_tris_ex(positions: &[Vec3], corner_verts: &[usize],
                                        corner_tris: &[[usize;3]],
                                        mask: Option<&[bool]>) -> BvhTreeFromMesh {
    let mut t = BvhTreeFromMesh { kind: TreeKind::CornerTris,
        vert_positions: positions.to_vec(), edges: vec![], faces: vec![],
        corner_verts: corner_verts.to_vec(), corner_tris: corner_tris.to_vec(),
        elem_bounds: vec![], elem_index: vec![] };
    for (i,tri) in corner_tris.iter().enumerate() {
        if mask.map_or(false, |m| !m.get(i).copied().unwrap_or(false)) { continue; }
        let verts: Vec<usize> = tri.iter().map(|&c| corner_verts[c]).collect();
        t.elem_bounds.push(bounds_of(positions, &verts));
        t.elem_index.push(i);
    } t
}
pub fn bvhtree_from_mesh_faces(positions: &[Vec3], faces: &[[usize;4]],
                               mask: Option<&[bool]>) -> BvhTreeFromMesh {
    let mut t = BvhTreeFromMesh { kind: TreeKind::Faces,
        vert_positions: positions.to_vec(), edges: vec![], faces: faces.to_vec(),
        corner_verts: vec![], corner_tris: vec![], elem_bounds: vec![],
        elem_index: vec![] };
    for (i,f) in faces.iter().enumerate() {
        if mask.map_or(false, |m| !m.get(i).copied().unwrap_or(false)) { continue; }
        let verts: Vec<usize> = f.iter().copied()
            .filter(|&v| v != usize::MAX).collect();
        t.elem_bounds.push(bounds_of(positions, &verts));
        t.elem_index.push(i);
    } t
}

/// Loose verts: not used by any edge; optionally excluding hidden.
pub fn loose_verts_mask(vert_count: usize, edges: &[[usize;2]],
                        hidden: Option<&[bool]>) -> Vec<bool> {
    let mut used = vec![false; vert_count];
    for e in edges { used[e[0]] = true; used[e[1]] = true; }
    (0..vert_count).map(|i| !used[i]
        && !hidden.map_or(false, |h| h.get(i).copied().unwrap_or(false))).collect()
}
/// Loose edges: not used by any face corner; optionally excluding hidden.
pub fn loose_edges_mask(edges: &[[usize;2]], corner_edges: &[usize],
                        hidden: Option<&[bool]>) -> Vec<bool> {
    let mut used = vec![false; edges.len()];
    for &ce in corner_edges { if ce < edges.len() { used[ce] = true; } }
    (0..edges.len()).map(|i| !used[i]
        && !hidden.map_or(false, |h| h.get(i).copied().unwrap_or(false))).collect()
}
pub fn bvh_loose_verts(positions: &[Vec3], edges: &[[usize;2]]) -> BvhTreeFromMesh {
    let mask = loose_verts_mask(positions.len(), edges, None);
    bvhtree_from_mesh_verts_ex(positions, Some(&mask))
}
pub fn bvh_loose_edges(positions: &[Vec3], edges: &[[usize;2]],
                       corner_edges: &[usize]) -> BvhTreeFromMesh {
    let mask = loose_edges_mask(edges, corner_edges, None);
    bvhtree_from_mesh_edges_ex(positions, edges, Some(&mask))
}
/// Corner-tris tree excluding hidden faces (face index per tri given).
pub fn bvh_corner_tris_no_hidden(positions: &[Vec3], corner_verts: &[usize],
                                 corner_tris: &[[usize;3]], tri_face: &[usize],
                                 hidden_faces: &[bool]) -> BvhTreeFromMesh {
    let mask: Vec<bool> = tri_face.iter()
        .map(|&f| !hidden_faces.get(f).copied().unwrap_or(false)).collect();
    bvhtree_from_mesh_corner_tris_ex(positions, corner_verts, corner_tris, Some(&mask))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> (Vec<Vec3>, Vec<[usize;4]>) {
        (vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
         vec![[0,1,2,3]])
    }
    #[test]
    fn face_nearest_and_ray() {
        let (pos, faces) = quad();
        let t = bvhtree_from_mesh_faces(&pos, &faces, None);
        let n = t.nearest_point([0.5,0.5,1.0], f32::MAX);
        assert_eq!(n.index, 0); assert!((n.dist_sq-1.0).abs() < 1e-6);
        let ray = Ray { origin:[0.5,0.5,1.0], direction:[0.0,0.0,-1.0], radius:0.0 };
        let h = t.spherecast(&ray, f32::MAX);
        assert_eq!(h.index, 0); assert!((h.dist-1.0).abs() < 1e-6);
        let miss = Ray { origin:[2.0,2.0,1.0], ..ray };
        assert_eq!(t.spherecast(&miss, f32::MAX).index, -1);
    }
    #[test]
    fn sphere_cast_hits_earlier() {
        let (pos, faces) = quad();
        let t = bvhtree_from_mesh_faces(&pos, &faces, None);
        let ray = Ray { origin:[0.5,0.5,1.0], direction:[0.0,0.0,-1.0], radius:0.25 };
        let h = t.spherecast(&ray, 10.0);
        assert!((h.dist-0.75).abs() < 1e-3, "{}", h.dist);
    }
    #[test]
    fn loose_masks() {
        let pos = vec![[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0]];
        let edges = vec![[0,1]];
        assert_eq!(loose_verts_mask(3,&edges,None), vec![false,false,true]);
        assert_eq!(bvh_loose_verts(&pos,&edges).elem_index, vec![2]);
        assert_eq!(loose_edges_mask(&edges,&[],None), vec![true]);
        assert_eq!(loose_edges_mask(&edges,&[0],None), vec![false]);
    }
    #[test]
    fn edge_nearest() {
        let pos = vec![[0.0;3],[2.0,0.0,0.0]];
        let t = bvhtree_from_mesh_edges_ex(&pos, &[[0,1]], None);
        let n = t.nearest_point([1.0,1.0,0.0], f32::MAX);
        assert!((n.co[0]-1.0).abs() < 1e-6 && (n.dist_sq-1.0).abs() < 1e-6);
    }
}
