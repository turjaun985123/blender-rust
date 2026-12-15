//! Rust port of upstream `source/blender/bmesh/operators/bmo_circularize.cc`.
//! Status: written-partial (written, unverified; no build run).
//! Circularize boundary chains: Newell plane, Gauss-Newton least-squares
//! or contract (inside) circle fit, regular/irregular targets, factor,
//! custom radius, rotation, axis locks, mirror-plane handling, inner
//! loop falloff, projection back onto the mesh. Omissions: BVH nearest
//! search (brute-force triangles here), edgeloop discovery (chains are
//! supplied / extracted from boundary edges), tessellation cache.
//! No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_circularize.cc";
pub const ORIGINAL_LINES: u32 = 795;
pub const STATUS: &str = "written-partial";
use std::collections::HashSet;
pub const MAX_ITERATIONS: usize = 500;
pub const MIRROR_LIMIT: f32 = 0.001;
pub const EPSILON: f32 = 1e-6;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FitMethod { LeastSquare = 0, Contract = 1 }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct VertId(pub usize);
#[derive(Clone, Debug)]
pub struct VertChain { pub verts: Vec<VertId>, pub is_closed: bool,
    pub is_wire: bool, pub interior_depth: i32 }
#[derive(Clone, Debug)]
pub struct CircleVert { pub v: VertId, pub co_2d: [f32;2], pub target_2d: [f32;2] }
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub coords: Vec<[f32;3]>, pub normals: Vec<[f32;3]>,
    pub faces: Vec<Vec<VertId>> }
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn add(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
fn scale(a:[f32;3],s:f32)->[f32;3]{[a[0]*s,a[1]*s,a[2]*s]}
fn cross(a:[f32;3],b:[f32;3])->[f32;3]{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn len(a:[f32;3])->f32{dot(a,a).sqrt()}
fn normalize(a:[f32;3])->[f32;3]{let l=len(a); if l>0.0 {scale(a,1.0/l)} else {a}}
fn len2(a:[f32;2])->f32{(a[0]*a[0]+a[1]*a[1]).sqrt()}

/// Valid boundary edge test (selection/hidden/wire/mirror rules).
pub fn is_valid_boundary_edge(v1: [f32;3], v2: [f32;3], selected: bool,
    hidden: bool, has_face: bool, selected_face_count: usize,
    check_axis: [bool;3], extract_wire: bool) -> bool {
    if !selected || hidden { return false; }
    if extract_wire == has_face { return false; }
    if selected_face_count > 1 { return false; }
    for i in 0..3 {
        if check_axis[i] && v1[i].abs() < MIRROR_LIMIT && v2[i].abs() < MIRROR_LIMIT {
            return false;
        }
    }
    true
}
/// Chain boundary edges (undirected pairs) into ordered chains.
pub fn chains_from_edges(edges: &[(VertId, VertId)], is_wire: bool) -> Vec<VertChain> {
    let mut unused: Vec<(VertId, VertId)> = edges.to_vec();
    let mut chains = Vec::new();
    while let Some((a, b)) = unused.pop() {
        let mut chain = vec![a, b];
        loop {
            let tail = *chain.last().unwrap();
            if let Some(i) = unused.iter().position(|e| e.0 == tail || e.1 == tail) {
                let e = unused.remove(i);
                chain.push(if e.0 == tail { e.1 } else { e.0 });
            } else { break; }
        }
        loop {
            let head = chain[0];
            if let Some(i) = unused.iter().position(|e| e.0 == head || e.1 == head) {
                let e = unused.remove(i);
                chain.insert(0, if e.0 == head { e.1 } else { e.0 });
            } else { break; }
        }
        let closed = chain.len() > 2 && chain.first() == chain.last();
        if closed { chain.pop(); }
        if chain.len() >= 3 {
            chains.push(VertChain { verts: chain, is_closed: closed,
                is_wire, interior_depth: 0 });
        }
    }
    chains
}
/// Centre + orthonormal basis (x, y, z=Newell normal); None if degenerate.
pub fn orientation(mesh: &Mesh, chain: &[VertId])
    -> Option<([f32;3], [[f32;3];3])> {
    let mut center = [0.0f32;3];
    for v in chain { center = add(center, mesh.coords[v.0]); }
    center = scale(center, 1.0 / chain.len() as f32);
    let mut normal = [0.0f32;3];
    let mut prev = mesh.coords[*chain.last().unwrap()];
    for v in chain {
        let cur = mesh.coords[v.0];
        // Newell cross term.
        normal = add(normal, [(prev[1]-cur[1])*(prev[2]+cur[2]),
                              (prev[2]-cur[2])*(prev[0]+cur[0]),
                              (prev[0]-cur[0])*(prev[1]+cur[1])]);
        prev = cur;
    }
    if len(normal) < EPSILON { return None; }
    let z = normalize(normal);
    let axis = if z[0].abs() < 0.9 { [1.,0.,0.] } else { [0.,1.,0.] };
    let x = normalize(cross(axis, z));
    let y = cross(z, x);
    Some((center, [x, y, z]))
}
fn invert3(m: [[f32;3];3]) -> Option<[[f32;3];3]> {
    let (a,b,c) = (m[0], m[1], m[2]);
    let det = a[0]*(b[1]*c[2]-b[2]*c[1]) - a[1]*(b[0]*c[2]-b[2]*c[0])
        + a[2]*(b[0]*c[1]-b[1]*c[0]);
    if det.abs() < 1e-12 { return None; }
    let inv = 1.0/det;
    Some([
        [(b[1]*c[2]-b[2]*c[1])*inv, (a[2]*c[1]-a[1]*c[2])*inv, (a[1]*b[2]-a[2]*b[1])*inv],
        [(b[2]*c[0]-b[0]*c[2])*inv, (a[0]*c[2]-a[2]*c[0])*inv, (a[2]*b[0]-a[0]*b[2])*inv],
        [(b[0]*c[1]-b[1]*c[0])*inv, (a[1]*c[0]-a[0]*c[1])*inv, (a[0]*b[1]-a[1]*b[0])*inv],
    ])
}
pub fn circle_best_fit(verts: &[CircleVert], fixed_center: Option<[f32;2]>)
    -> ([f32;2], f32) {
    if let Some(c) = fixed_center {
        // Upstream averages |co_2d| (centre is origin in that case).
        let r = verts.iter().map(|v| len2(v.co_2d)).sum::<f32>() / verts.len() as f32;
        return (c, r);
    }
    let (mut center, mut radius, mut converged) = ([0.0f32;2], 1.0f32, false);
    for _ in 0..MAX_ITERATIONS {
        let mut normal_m = [[0.0f32;3];3];
        let mut jtr = [0.0f32;3];
        for v in verts {
            let d = [center[0]-v.co_2d[0], center[1]-v.co_2d[1]];
            let dist = len2(d);
            if dist < EPSILON { continue; }
            let row = [d[0]/dist, d[1]/dist, -1.0];
            let residual = radius - dist;
            for r in 0..3 { for c in 0..3 { normal_m[r][c] += row[r]*row[c]; }
                            jtr[r] += row[r]*residual; }
        }
        let Some(inv) = invert3(normal_m) else { break };
        let delta = [0,1,2].map(|r| inv[r][0]*jtr[0]+inv[r][1]*jtr[1]+inv[r][2]*jtr[2]);
        center[0] += delta[0]; center[1] += delta[1]; radius += delta[2];
        if delta.iter().all(|d| d.abs() < EPSILON) { converged = true; break; }
    }
    if !converged {
        center = [0.0;2];
        radius = verts.iter().map(|v| len2(v.co_2d)).sum::<f32>() / verts.len() as f32;
    }
    (center, radius)
}
pub fn circle_inside_fit(verts: &[CircleVert], fixed_center: Option<[f32;2]>)
    -> ([f32;2], f32) {
    let center = fixed_center.unwrap_or_else(|| {
        let (mut c, mut total) = ([0.0f32;2], 0.0f32);
        let mut prev = verts.last().unwrap().co_2d;
        for v in verts {
            let e = len2([v.co_2d[0]-prev[0], v.co_2d[1]-prev[1]]);
            c = [c[0]+(prev[0]+v.co_2d[0])*e, c[1]+(prev[1]+v.co_2d[1])*e];
            total += e; prev = v.co_2d;
        }
        if total != 0.0 { c = [c[0]*0.5/total, c[1]*0.5/total]; }
        c
    });
    let r = verts.iter()
        .map(|v| len2([v.co_2d[0]-center[0], v.co_2d[1]-center[1]]))
        .fold(f32::MAX, f32::min);
    (center, r)
}
pub fn target_locations(verts: &mut [CircleVert], center: [f32;2], radius: f32,
    regular: bool, is_closed: bool, rotation: f32) {
    let (mut step, mut start) = (0.0f32, 0.0f32);
    if regular {
        let mut total = 2.0*std::f32::consts::PI;
        let mut divisions = verts.len();
        if !is_closed && divisions > 1 {
            total = 0.0; divisions -= 1;
            let mut prev = normalize2([verts[0].co_2d[0]-center[0],
                                       verts[0].co_2d[1]-center[1]]);
            for v in &verts[1..] {
                let cur = normalize2([v.co_2d[0]-center[0], v.co_2d[1]-center[1]]);
                total -= signed_angle(prev, cur); prev = cur;
            }
            total = total.clamp(-2.0*std::f32::consts::PI, 2.0*std::f32::consts::PI);
        }
        step = total / divisions as f32;
        let (mut ss, mut sc) = (0.0f32, 0.0f32);
        for (i, v) in verts.iter().enumerate() {
            let d = [v.co_2d[0]-center[0], v.co_2d[1]-center[1]];
            let diff = d[1].atan2(d[0]) - step * i as f32;
            ss += diff.sin(); sc += diff.cos();
        }
        start = ss.atan2(sc);
    }
    for (i, v) in verts.iter_mut().enumerate() {
        let angle = if regular { start + step * i as f32 - rotation }
            else { let d = [v.co_2d[0]-center[0], v.co_2d[1]-center[1]];
                   d[1].atan2(d[0]) - rotation };
        v.target_2d = [center[0] + angle.cos()*radius,
                       center[1] + angle.sin()*radius];
    }
}
fn normalize2(a:[f32;2])->[f32;2]{let l=len2(a); if l>0.0 {[a[0]/l,a[1]/l]} else {a}}
fn signed_angle(a:[f32;2],b:[f32;2])->f32{
    (a[0]*b[1]-a[1]*b[0]).atan2(a[0]*b[0]+a[1]*b[1]) }
/// Closest point on any mesh triangle (brute force; upstream BVH).
pub fn project_on_mesh(mesh: &Mesh, point: [f32;3]) -> [f32;3] {
    let mut best = point; let mut best_d = f32::MAX;
    for f in &mesh.faces {
        for t in 1..f.len().saturating_sub(1) {
            let tri = [mesh.coords[f[0].0], mesh.coords[f[t].0], mesh.coords[f[t+1].0]];
            let p = closest_on_tri(point, tri);
            let d = dot(sub(point,p), sub(point,p));
            if d < best_d { best_d = d; best = p; }
        }
    }
    best
}
fn closest_on_tri(p:[f32;3], t:[[f32;3];3])->[f32;3]{
    // Barycentric clamp via edge/vertex candidates + face projection.
    let n = normalize(cross(sub(t[1],t[0]), sub(t[2],t[0])));
    let proj = sub(p, scale(n, dot(sub(p,t[0]), n)));
    let bary = |q:[f32;3]| {
        let (v0,v1,v2) = (sub(t[1],t[0]), sub(t[2],t[0]), sub(q,t[0]));
        let (d00,d01,d11) = (dot(v0,v0),dot(v0,v1),dot(v1,v1));
        let (d20,d21) = (dot(v2,v0),dot(v2,v1));
        let den = d00*d11-d01*d01;
        if den.abs()<1e-12 { return (-1.0,-1.0); }
        ((d11*d20-d01*d21)/den, (d00*d21-d01*d20)/den)
    };
    let (u,v) = bary(proj);
    if u>=0.0 && v>=0.0 && u+v<=1.0 { return proj; }
    let mut best = t[0]; let mut bd = f32::MAX;
    for i in 0..3 {
        let (a,b) = (t[i], t[(i+1)%3]);
        let ab = sub(b,a); let tt = (dot(sub(p,a),ab)/dot(ab,ab).max(1e-12)).clamp(0.0,1.0);
        let q = add(a, scale(ab,tt)); let d = dot(sub(p,q),sub(p,q));
        if d<bd { bd=d; best=q; }
    }
    best
}
#[derive(Clone, Copy, Debug)]
pub struct CircularizeParams {
    pub factor: f32, pub custom_radius: f32, pub angle: f32,
    pub fit_method: FitMethod, pub flatten: f32, pub regular: bool,
    pub inner_strength: f32, pub inner_falloff: f32,
    pub mirror: [bool;3], pub lock: [bool;3], pub interior_depth_count: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CircularizeError { Collinear }
pub fn circularize_exec(mesh: &mut Mesh, chains: &mut [VertChain],
    params: &CircularizeParams) -> Result<(), CircularizeError> {
    for chain in chains.iter_mut() {
        let mut normal_accum = [0.0f32;3];
        for v in &chain.verts {
            if v.0 < mesh.normals.len() { normal_accum = add(normal_accum, mesh.normals[v.0]); }
        }
        let (mut center, mut basis) = orientation(mesh, &chain.verts)
            .ok_or(CircularizeError::Collinear)?;
        if dot(basis[2], normal_accum) < 0.0 {
            chain.verts.reverse();
            let (c, b) = orientation(mesh, &chain.verts)
                .ok_or(CircularizeError::Collinear)?;
            center = c; basis = b;
        }
        let (mut mirrored, mut mirror_axis) = (false, usize::MAX);
        if !chain.is_closed {
            let (s, e) = (mesh.coords[chain.verts[0].0],
                          mesh.coords[*chain.verts.last().unwrap()]);
            for i in 0..3 {
                if params.mirror[i] && s[i].abs() < MIRROR_LIMIT && e[i].abs() < MIRROR_LIMIT {
                    mirrored = true; mirror_axis = i;
                }
            }
            if mirrored {
                center = scale(add(s, e), 0.5);
                let p = normalize(sub(s, center));
                let q = normalize(cross(basis[2], p));
                basis[0] = p; basis[1] = q;
            }
        }
        let mut cvs: Vec<CircleVert> = chain.verts.iter().map(|&v| {
            let d = sub(mesh.coords[v.0], center);
            CircleVert { v, co_2d: [dot(d, basis[0]), dot(d, basis[1])],
                         target_2d: [0.0;2] }
        }).collect();
        let fixed = if mirrored { Some([0.0;2]) } else { None };
        let (cc, mut radius) = match params.fit_method {
            FitMethod::Contract => circle_inside_fit(&cvs, fixed),
            FitMethod::LeastSquare => circle_best_fit(&cvs, fixed),
        };
        let mut factor = params.factor;
        if chain.interior_depth > 0 && params.interior_depth_count > 0 {
            let radial = 1.0 - chain.interior_depth as f32
                / params.interior_depth_count as f32;
            if params.custom_radius > 0.0 { radius = params.custom_radius * radial; }
            if params.inner_falloff > 0.0 {
                let w = radial.powf((1.0-params.inner_falloff)/params.inner_falloff);
                factor = params.factor * params.inner_strength * w;
            }
        } else if params.custom_radius > 0.0 {
            radius = params.custom_radius;
        }
        target_locations(&mut cvs, cc, radius, params.regular, chain.is_closed,
            params.angle);
        let first = chain.verts[0]; let last = *chain.verts.last().unwrap();
        for cv in &cvs {
            let mut pos = add(center, add(scale(basis[0], cv.target_2d[0]),
                                          scale(basis[1], cv.target_2d[1])));
            if params.flatten < 1.0 && !chain.is_wire && !mesh.faces.is_empty() {
                let projected = project_on_mesh(mesh, pos);
                pos = add(projected, scale(sub(pos, projected), params.flatten));
            }
            if mirrored && (cv.v == first || cv.v == last) { pos[mirror_axis] = 0.0; }
            let orig = mesh.coords[cv.v.0];
            for i in 0..3 { if params.lock[i] { pos[i] = orig[i]; } }
            mesh.coords[cv.v.0] = add(orig, scale(sub(pos, orig), factor));
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn square_becomes_circle_and_fits() {
        let mut m = Mesh { coords: vec![[1.,1.,0.],[-1.,1.,0.],[-1.,-1.,0.],[1.,-1.,0.]],
            normals: vec![[0.,0.,1.];4], faces: vec![] };
        let mut chains = vec![VertChain { verts: (0..4).map(VertId).collect(),
            is_closed: true, is_wire: true, interior_depth: 0 }];
        let p = CircularizeParams { factor: 1.0, custom_radius: 2.0, angle: 0.0,
            fit_method: FitMethod::LeastSquare, flatten: 1.0, regular: true,
            inner_strength: 0.0, inner_falloff: 0.0, mirror: [false;3],
            lock: [false;3], interior_depth_count: 0 };
        circularize_exec(&mut m, &mut chains, &p).unwrap();
        for c in &m.coords { assert!((len(*c)-2.0).abs() < 1e-4, "{c:?}"); }
        let cvs: Vec<CircleVert> = (0..8).map(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            CircleVert { v: VertId(i), co_2d: [1.0+a.cos()*3.0, 2.0+a.sin()*3.0],
                         target_2d: [0.;2] } }).collect();
        let (c, r) = circle_best_fit(&cvs, None);
        assert!((c[0]-1.0).abs()<1e-3 && (c[1]-2.0).abs()<1e-3 && (r-3.0).abs()<1e-3);
        let (_, ri) = circle_inside_fit(&cvs, None);
        assert!(ri <= 3.0 + 1e-4);
        let _set: HashSet<VertId> = HashSet::new();
    }
}
