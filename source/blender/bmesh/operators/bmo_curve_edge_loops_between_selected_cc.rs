//! Rust port of upstream
//! `source/blender/bmesh/operators/bmo_curve_edge_loops_between_selected.cc`.
//! Status: written-partial (written, unverified; no build run).
//! Fit unselected chain verts to a linear / natural cubic spline through
//! selected (knot) verts, parameterised by arc length or regularly.
//! Omissions: quad-share chain traversal is reduced to wire/degree
//! rules on supplied adjacency; length-parameterize helpers are local.
//! No copied upstream code.
pub const ORIGINAL_PATH: &str =
    "source/blender/bmesh/operators/bmo_curve_edge_loops_between_selected.cc";
pub const ORIGINAL_LINES: u32 = 657;
pub const STATUS: &str = "written-partial";
use std::collections::HashSet;
pub const CURVE_EPSILON: f32 = 1e-8;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct VertId(pub usize);
#[derive(Clone, Debug)]
pub struct CurveChainData { pub verts: Vec<VertId>, pub is_closed: bool }
#[derive(Clone, Copy, Debug, Default)]
pub struct SplineCoeffs { pub a: f32, pub b: f32, pub c: f32, pub d: f32, pub x: f32 }
impl SplineCoeffs {
    pub fn eval(&self, x: f32) -> f32 {
        let dt = x - self.x;
        self.a + dt*(self.b + dt*(self.c + dt*self.d))
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Interpolation { Linear, Cubic }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClampElevation { None, Raise, Lower }

fn solve_linear(mut a: Vec<Vec<f32>>, mut b: Vec<f32>) -> Vec<f32> {
    let n = b.len();
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j|
            a[i][col].abs().partial_cmp(&a[j][col].abs())
                .unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(col);
        a.swap(col, piv); b.swap(col, piv);
        let d = a[col][col];
        if d.abs() < 1e-12 { continue; }
        for row in 0..n {
            if row != col {
                let f = a[row][col] / d;
                for k in col..n { let v = a[col][k]; a[row][k] -= f*v; }
                b[row] -= f*b[col];
            }
        }
    }
    (0..n).map(|i| if a[i][i].abs() > 1e-12 { b[i]/a[i][i] } else { 0.0 }).collect()
}
/// Natural cubic spline coefficients for one axis (cyclic when closed).
pub fn spline_axis(distances: &[f32], coords: &[f32], is_closed: bool)
    -> Vec<SplineCoeffs> {
    let n = coords.len();
    if n < 2 { return Vec::new(); }
    let segs = if is_closed { n } else { n - 1 };
    let h: Vec<f32> = (0..segs).map(|i| {
        let d = distances[i+1] - distances[i];
        if d > 0.0 { d } else { CURVE_EPSILON } }).collect();
    let mut c = vec![0.0f32; n];
    if is_closed {
        let mut a = vec![vec![0.0f32; n]; n];
        let mut rhs = vec![0.0f32; n];
        for i in 0..n {
            let (p, q) = ((i+n-1)%n, (i+1)%n);
            a[i][p] += h[p]; a[i][i] += 2.0*(h[p]+h[i]); a[i][q] += h[i];
            rhs[i] = 3.0*((coords[q]-coords[i])/h[i] - (coords[i]-coords[p])/h[p]);
        }
        c = solve_linear(a, rhs);
    } else if n > 2 {
        let m = n - 2;
        let mut a = vec![vec![0.0f32; m]; m];
        let mut rhs = vec![0.0f32; m];
        for i in 0..m {
            a[i][i] = 2.0*(h[i]+h[i+1]);
            if i > 0 { a[i][i-1] = h[i]; }
            if i+1 < m { a[i][i+1] = h[i+1]; }
            rhs[i] = 3.0*((coords[i+2]-coords[i+1])/h[i+1]
                        - (coords[i+1]-coords[i])/h[i]);
        }
        let sol = solve_linear(a, rhs);
        c[1..n-1].copy_from_slice(&sol);
    }
    (0..segs).map(|i| {
        let q = if is_closed { (i+1)%n } else { i+1 };
        SplineCoeffs { a: coords[i],
            b: (coords[q]-coords[i])/h[i] - h[i]*(c[q]+2.0*c[i])/3.0,
            c: c[i], d: (c[q]-c[i])/(3.0*h[i]), x: distances[i] }
    }).collect()
}
pub fn longest_unselected_gap(selected: &[bool]) -> (i32, i32) {
    let n = selected.len();
    let idx: Vec<usize> = (0..n).filter(|&i| selected[i]).collect();
    if idx.is_empty() { return (n as i32, 0); }
    let (mut longest, mut start) = (-1i32, -1i32);
    for (k, &cur) in idx.iter().enumerate() {
        let next = idx[(k+1)%idx.len()];
        let gap = ((next + n - cur - 1) % n) as i32;
        if gap > longest { longest = gap; start = ((cur+1)%n) as i32; }
    }
    (longest, start)
}
pub fn trim_chains(chains: &mut Vec<CurveChainData>, tagged: &HashSet<VertId>) {
    for chain in chains.iter_mut() {
        if chain.is_closed {
            let sel: Vec<bool> = chain.verts.iter().map(|v| tagged.contains(v)).collect();
            let (gap, start) = longest_unselected_gap(&sel);
            if gap > 0 {
                let n = chain.verts.len();
                chain.verts.rotate_left((start as usize + gap as usize) % n);
            }
            chain.is_closed = false;
        }
        let first = chain.verts.iter().position(|v| tagged.contains(v));
        let last = chain.verts.iter().rposition(|v| tagged.contains(v));
        if let (Some(f), Some(l)) = (first, last) {
            chain.verts = chain.verts[f..=l].to_vec();
        }
    }
    chains.retain(|c| !c.verts.is_empty());
}
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub coords: Vec<[f32;3]>, pub normals: Vec<[f32;3]>,
    pub wire_verts: HashSet<VertId> }
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}

#[derive(Clone, Copy, Debug)]
pub struct CurveParams { pub factor: f32, pub clamp: ClampElevation,
    pub extend_loop: bool, pub regular: bool, pub lock: [bool;3],
    pub interpolation: Interpolation }

pub fn execute_chain(mesh: &mut Mesh, input: &[VertId], mut is_closed: bool,
    tagged: &HashSet<VertId>, params: &CurveParams) {
    let total = input.len();
    if total < 3 { return; }
    let (mut start, mut count) = (0usize, total);
    if is_closed {
        let sel: Vec<bool> = input.iter().map(|v| tagged.contains(v)).collect();
        let (gap, gap_start) = longest_unselected_gap(&sel);
        let offset = total / 4;
        if gap > 2*offset as i32 {
            is_closed = false;
            let trim_start = (gap_start + gap - offset as i32).rem_euclid(total as i32);
            let trim_end = (gap_start - 1 + offset as i32).rem_euclid(total as i32);
            start = trim_start as usize;
            count = (trim_end - trim_start).rem_euclid(total as i32) as usize + 1;
        } else {
            start = sel.iter().position(|s| *s).unwrap_or(0);
        }
    }
    let verts: Vec<VertId> = (0..count).map(|i| input[(i+start)%total]).collect();
    let mut knots: Vec<usize> = (0..count)
        .filter(|&i| tagged.contains(&verts[i])).collect();
    if !is_closed {
        if knots.first() != Some(&0) { knots.insert(0, 0); }
        if knots.last() != Some(&(count-1)) { knots.push(count-1); }
    }
    if knots.len() < 2 { return; }
    let points: Vec<usize> = (0..count).filter(|i| !knots.contains(i)).collect();
    if points.is_empty() { return; }
    // Cumulative arc length (closing segment included when closed).
    let mut cumulative = vec![0.0f32; count + usize::from(is_closed)];
    for i in 1..cumulative.len() {
        let a = mesh.coords[verts[(i-1)%count].0];
        let b = mesh.coords[verts[i%count].0];
        cumulative[i] = cumulative[i-1] + dot(sub(b,a), sub(b,a)).sqrt();
    }
    let total_len = *cumulative.last().unwrap();
    let mut knot_dist: Vec<f32> = knots.iter().map(|&i| cumulative[i]).collect();
    if is_closed { knot_dist.push(total_len); }
    let mut point_dist: Vec<f32> = points.iter().map(|&i| cumulative[i]).collect();
    if params.regular && total_len > CURVE_EPSILON {
        let spacing = total_len / if is_closed { count } else { count-1 } as f32;
        for (k, &i) in points.iter().enumerate() { point_dist[k] = i as f32*spacing; }
        for (k, &i) in knots.iter().enumerate() { knot_dist[k] = i as f32*spacing; }
        if is_closed { *knot_dist.last_mut().unwrap() = total_len; }
    }
    let knot_pos: Vec<[f32;3]> = knots.iter().map(|&i| mesh.coords[verts[i].0]).collect();
    // Segment + factor per point (sample_at_lengths).
    let locate = |d: f32| -> (usize, f32) {
        let seg = knot_dist.windows(2).position(|w| d <= w[1])
            .unwrap_or(knot_dist.len()-2);
        let span = knot_dist[seg+1]-knot_dist[seg];
        (seg, if span > 0.0 { (d-knot_dist[seg])/span } else { 0.0 })
    };
    let coeffs: [Vec<SplineCoeffs>;3] = if params.interpolation == Interpolation::Cubic {
        [0,1,2].map(|axis| spline_axis(&knot_dist,
            &knot_pos.iter().map(|p| p[axis]).collect::<Vec<_>>(), is_closed))
    } else { [Vec::new(), Vec::new(), Vec::new()] };
    for (k, &pi) in points.iter().enumerate() {
        let (seg, fac) = locate(point_dist[k]);
        let new_pos = match params.interpolation {
            Interpolation::Cubic => [0,1,2].map(|axis|
                coeffs[axis][seg.min(coeffs[axis].len()-1)].eval(point_dist[k])),
            Interpolation::Linear => {
                let a = knot_pos[seg % knot_pos.len()];
                let b = knot_pos[(seg+1) % knot_pos.len()];
                [0,1,2].map(|axis| a[axis] + (b[axis]-a[axis])*fac)
            }
        };
        let vert = verts[pi];
        let old = mesh.coords[vert.0];
        let delta = sub(new_pos, old);
        if params.clamp != ClampElevation::None && !mesh.wire_verts.contains(&vert)
            && dot(delta, delta) > CURVE_EPSILON*CURVE_EPSILON {
            let d = dot(delta, mesh.normals.get(vert.0).copied().unwrap_or([0.;3]));
            if params.clamp == ClampElevation::Raise && d < -CURVE_EPSILON { continue; }
            if params.clamp == ClampElevation::Lower && d > CURVE_EPSILON { continue; }
        }
        let mut pos = new_pos;
        for axis in 0..3 { if params.lock[axis] { pos[axis] = old[axis]; } }
        mesh.coords[vert.0] = [0,1,2].map(|axis|
            old[axis] + (pos[axis]-old[axis])*params.factor);
    }
}
pub fn curve_exec(mesh: &mut Mesh, chains: &mut Vec<CurveChainData>,
    tagged: &HashSet<VertId>, params: &CurveParams) {
    if !params.extend_loop { trim_chains(chains, tagged); }
    for chain in chains.iter() {
        execute_chain(mesh, &chain.verts, chain.is_closed, tagged, params);
    }
}
/// Build chains from adjacency: walk degree-2 paths / cycles through
/// tagged verts (simplified stand-in for quad edge-loop traversal).
pub fn chains_from_adjacency(adj: &std::collections::HashMap<VertId, Vec<VertId>>,
    tagged: &HashSet<VertId>) -> Vec<CurveChainData> {
    let mut visited: HashSet<(VertId, VertId)> = HashSet::new();
    let mut chains = Vec::new();
    let key = |a: VertId, b: VertId| if a <= b { (a,b) } else { (b,a) };
    for &start in tagged {
        for &next in adj.get(&start).into_iter().flatten() {
            if !visited.insert(key(start, next)) { continue; }
            let mut chain = vec![start, next];
            let (mut prev, mut cur) = (start, next);
            let mut closed = false;
            loop {
                let nbrs = adj.get(&cur).cloned().unwrap_or_default();
                if nbrs.len() != 2 { break; }
                let nxt = if nbrs[0] == prev { nbrs[1] } else { nbrs[0] };
                if nxt == start { closed = true; break; }
                if !visited.insert(key(cur, nxt)) { break; }
                chain.push(nxt); prev = cur; cur = nxt;
            }
            if chain.len() >= 3 && chain.iter().any(|v| tagged.contains(v)) {
                chains.push(CurveChainData { verts: chain, is_closed: closed });
            }
        }
    }
    chains
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn spline_through_knots_and_linear_midpoint() {
        let coeffs = spline_axis(&[0.,1.,2.], &[0.,1.,0.], false);
        assert!((coeffs[0].eval(0.0)).abs() < 1e-6);
        assert!((coeffs[0].eval(1.0)-1.0).abs() < 1e-5);
        assert!((coeffs[1].eval(2.0)).abs() < 1e-5);
        let mut m = Mesh { coords: vec![[0.,0.,0.],[1.,5.,0.],[2.,0.,0.]],
            normals: vec![[0.,0.,1.];3], wire_verts: HashSet::new() };
        let tagged: HashSet<VertId> = [VertId(0), VertId(2)].into_iter().collect();
        let p = CurveParams { factor: 1.0, clamp: ClampElevation::None,
            extend_loop: true, regular: false, lock: [false;3],
            interpolation: Interpolation::Linear };
        execute_chain(&mut m, &[VertId(0),VertId(1),VertId(2)], false, &tagged, &p);
        assert!(m.coords[1][1].abs() < 1e-5);
        assert_eq!(longest_unselected_gap(&[true,false,false,true]), (2,1));
    }
}
