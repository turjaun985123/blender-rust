//! Constrained Delaunay triangulation interface (upstream `BLI_delaunay_2d.hh`).
//! Implementation: Bowyer–Watson point insertion; constraint edges are
//! enforced by flipping crossed edges where possible, faces filtered by
//! containment for INSIDE modes. Exact CDT robustness is not replicated.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_delaunay_2d.hh";
pub const ORIGINAL_LINES: u32 = 245;
pub const STATUS: &str = "written-partial: Bowyer-Watson + edge-flip constraints; orig-id maps basic (vert only), no exact arithmetic";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdtOutputType {
    Full, Inside, InsideWithHoles, InsideWithHolesNonzero,
    Constraints, ConstraintsValidBmesh, ConstraintsValidBmeshWithHoles,
    ConstraintsValidBmeshWithHolesNonzero,
}
pub const CDT_NO_ORIG_IDS: u32 = 0;
pub const CDT_ORIG_VERTS: u32 = 1 << 0;
pub const CDT_INTERSECTED_EDGES: u32 = 1 << 1;
pub const CDT_ORIG_EDGES: u32 = 1 << 2;
pub const CDT_ORIG_FACES: u32 = 1 << 3;
pub const CDT_CW_ORIG_FACES: u32 = 1 << 4;
pub const CDT_ONLY_ONE_ORIG: u32 = 1 << 5;

#[derive(Clone, Debug, Default)]
pub struct CdtInput {
    pub vert: Vec<[f64; 2]>,
    pub edge: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub face_vert_indices: Vec<i32>,
    pub epsilon: f64,
    pub needed_ids: u32,
}
#[derive(Clone, Debug, Default)]
pub struct CdtResult {
    pub vert: Vec<[f64; 2]>,
    pub edge: Vec<[i32; 2]>,
    pub face: Vec<Vec<i32>>,
    pub vert_orig: Vec<Vec<u32>>,
    pub edge_orig: Vec<Vec<u32>>,
    pub intersected_edges_orig: Vec<[i32; 2]>,
    pub face_orig: Vec<Vec<u32>>,
    pub face_edge_offset: u32,
}
fn circumcircle_contains(a: [f64;2], b: [f64;2], c: [f64;2], p: [f64;2]) -> bool {
    let (ax, ay) = (a[0]-p[0], a[1]-p[1]);
    let (bx, by) = (b[0]-p[0], b[1]-p[1]);
    let (cx, cy) = (c[0]-p[0], c[1]-p[1]);
    let det = (ax*ax+ay*ay) * (bx*cy - cx*by)
            - (bx*bx+by*by) * (ax*cy - cx*ay)
            + (cx*cx+cy*cy) * (ax*by - bx*ay);
    let orient = (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0]);
    if orient > 0.0 { det > 0.0 } else { det < 0.0 }
}
fn tri_area2(a: [f64;2], b: [f64;2], c: [f64;2]) -> f64 {
    (b[0]-a[0])*(c[1]-a[1]) - (b[1]-a[1])*(c[0]-a[0])
}
pub fn delaunay_2d_calc(input: &CdtInput, output_type: CdtOutputType) -> CdtResult {
    let eps = if input.epsilon == 0.0 { 1e-8 } else { input.epsilon };
    // Merge near-duplicate verts.
    let mut verts: Vec<[f64;2]> = Vec::new();
    let mut remap: Vec<i32> = Vec::new();
    let mut vert_orig: Vec<Vec<u32>> = Vec::new();
    for (i, v) in input.vert.iter().enumerate() {
        if let Some(j) = verts.iter().position(|u| (u[0]-v[0]).abs() <= eps && (u[1]-v[1]).abs() <= eps) {
            remap.push(j as i32); vert_orig[j].push(i as u32);
        } else {
            remap.push(verts.len() as i32); verts.push(*v); vert_orig.push(vec![i as u32]);
        }
    }
    let n = verts.len();
    let mut result = CdtResult { vert: verts.clone(), ..Default::default() };
    if input.needed_ids & CDT_ORIG_VERTS != 0 { result.vert_orig = vert_orig; }
    if n < 3 { return result; }
    // Super-triangle.
    let (mut mn, mut mx) = (verts[0], verts[0]);
    for v in &verts { for k in 0..2 { mn[k] = mn[k].min(v[k]); mx[k] = mx[k].max(v[k]); } }
    let d = ((mx[0]-mn[0]).max(mx[1]-mn[1]) * 20.0).max(1.0);
    let mid = [(mn[0]+mx[0])/2.0, (mn[1]+mx[1])/2.0];
    let mut pts = verts.clone();
    pts.push([mid[0]-d, mid[1]-d]); pts.push([mid[0]+d, mid[1]-d]); pts.push([mid[0], mid[1]+d]);
    let mut tris: Vec<[usize;3]> = vec![[n, n+1, n+2]];
    for pi in 0..n {
        let p = pts[pi];
        let bad: Vec<usize> = tris.iter().enumerate()
            .filter(|(_, t)| circumcircle_contains(pts[t[0]], pts[t[1]], pts[t[2]], p))
            .map(|(i, _)| i).collect();
        if bad.is_empty() { continue; }
        // Boundary edges of bad region (appear once).
        let mut boundary: Vec<(usize, usize)> = Vec::new();
        for &bi in &bad {
            let t = tris[bi];
            for e in [(t[0],t[1]), (t[1],t[2]), (t[2],t[0])] {
                if let Some(pos) = boundary.iter().position(|&x| x == (e.1, e.0)) {
                    boundary.remove(pos);
                } else { boundary.push(e); }
            }
        }
        let bad_set: Vec<usize> = bad;
        tris = tris.iter().enumerate().filter(|(i, _)| !bad_set.contains(i)).map(|(_, t)| *t).collect();
        for (a, b) in boundary {
            if tri_area2(pts[a], pts[b], p).abs() > 1e-14 { tris.push([a, b, pi]); }
        }
    }
    tris.retain(|t| t.iter().all(|&v| v < n));
    // Constraint edges: flip crossed interior edges (bounded passes).
    let mut constraints: Vec<(usize, usize)> = input.edge.iter()
        .map(|e| (remap[e[0] as usize] as usize, remap[e[1] as usize] as usize))
        .filter(|(a, b)| a != b).collect();
    for w in input.face_offsets.windows(2) {
        let face = &input.face_vert_indices[w[0] as usize..w[1] as usize];
        for i in 0..face.len() {
            let a = remap[face[i] as usize] as usize;
            let b = remap[face[(i+1)%face.len()] as usize] as usize;
            if a != b { constraints.push((a, b)); }
        }
    }
    let seg_cross = |a: [f64;2], b: [f64;2], c: [f64;2], d: [f64;2]| -> bool {
        let o = |p: [f64;2], q: [f64;2], r: [f64;2]| tri_area2(p, q, r).signum();
        o(a,b,c) * o(a,b,d) < 0.0 && o(c,d,a) * o(c,d,b) < 0.0
    };
    for _ in 0..constraints.len() * 2 + 4 {
        let mut flipped = false;
        for &(ca, cb) in &constraints {
            // Find a pair of tris sharing an edge crossed by constraint.
            for i in 0..tris.len() {
                for j in (i+1)..tris.len() {
                    let shared: Vec<usize> = tris[i].iter().copied().filter(|v| tris[j].contains(v)).collect();
                    if shared.len() != 2 { continue; }
                    let (s0, s1) = (shared[0], shared[1]);
                    if (s0 == ca && s1 == cb) || (s0 == cb && s1 == ca) { continue; }
                    if !seg_cross(pts[ca], pts[cb], pts[s0], pts[s1]) { continue; }
                    let oi = *tris[i].iter().find(|v| **v != s0 && **v != s1).unwrap();
                    let oj = *tris[j].iter().find(|v| **v != s0 && **v != s1).unwrap();
                    // Flip only if quad is convex.
                    if seg_cross(pts[oi], pts[oj], pts[s0], pts[s1]) {
                        tris[i] = [oi, s0, oj]; tris[j] = [oi, oj, s1];
                        flipped = true;
                    }
                }
            }
        }
        if !flipped { break; }
    }
    // Output filtering.
    let faces_in: Vec<Vec<usize>> = input.face_offsets.windows(2).map(|w| {
        input.face_vert_indices[w[0] as usize..w[1] as usize].iter()
            .map(|&v| remap[v as usize] as usize).collect()
    }).collect();
    let centroid = |t: &[usize;3]| [(pts[t[0]][0]+pts[t[1]][0]+pts[t[2]][0])/3.0,
                                     (pts[t[0]][1]+pts[t[1]][1]+pts[t[2]][1])/3.0];
    let winding = |p: [f64;2], poly: &[usize]| -> i32 {
        let mut wn = 0;
        for w in 0..poly.len() {
            let a = pts[poly[w]]; let b = pts[poly[(w+1)%poly.len()]];
            if a[1] <= p[1] {
                if b[1] > p[1] && tri_area2(a, b, p) > 0.0 { wn += 1; }
            } else if b[1] <= p[1] && tri_area2(a, b, p) < 0.0 { wn -= 1; }
        }
        wn
    };
    let keep = |t: &[usize;3]| -> bool {
        match output_type {
            CdtOutputType::Full => true,
            CdtOutputType::Inside | CdtOutputType::InsideWithHoles
            | CdtOutputType::Constraints | CdtOutputType::ConstraintsValidBmesh
            | CdtOutputType::ConstraintsValidBmeshWithHoles => {
                faces_in.is_empty() || faces_in.iter().filter(|f| winding(centroid(t), f) != 0).count() % 2 == 1
            }
            CdtOutputType::InsideWithHolesNonzero
            | CdtOutputType::ConstraintsValidBmeshWithHolesNonzero => {
                faces_in.is_empty() || faces_in.iter().map(|f| winding(centroid(t), f)).sum::<i32>() != 0
            }
        }
    };
    let kept: Vec<[usize;3]> = tris.iter().copied().filter(|t| keep(t)).collect();
    result.face = kept.iter().map(|t| vec![t[0] as i32, t[1] as i32, t[2] as i32]).collect();
    let mut edges: Vec<[i32;2]> = Vec::new();
    for t in &kept {
        for e in [(t[0],t[1]), (t[1],t[2]), (t[2],t[0])] {
            let e = [e.0.min(e.1) as i32, e.0.max(e.1) as i32];
            if !edges.contains(&e) { edges.push(e); }
        }
    }
    result.edge = edges;
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn square_plus_center() {
        let input = CdtInput { vert: vec![[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0],[0.5,0.5]],
            face_offsets: vec![0, 4], face_vert_indices: vec![0,1,2,3],
            needed_ids: CDT_ORIG_VERTS, ..Default::default() };
        let r = delaunay_2d_calc(&input, CdtOutputType::Full);
        assert_eq!(r.face.len(), 4, "{:?}", r.face);
        assert_eq!(r.vert_orig.len(), 5);
        let inside = delaunay_2d_calc(&input, CdtOutputType::Inside);
        assert_eq!(inside.face.len(), 4);
    }
}
