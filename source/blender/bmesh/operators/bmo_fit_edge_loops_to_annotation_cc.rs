// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_fit_edge_loops_to_annotation.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Stretch selected edge-loop vertices onto annotation strokes. Chains are
// extracted from tagged edges; each chain picks the least-used stroke
// (ties: nearest centre), or falls back to the straight line between its
// endpoints when no strokes exist. Chain direction is chosen by lower
// total alignment distance. Methods: spread evenly along the stroke,
// keep relative spacing, or project along rays (from connected
// unselected verts sharing a face with a tagged edge, falling back to
// the vertex normal) onto stroke segments. `factor` blends, axis locks
// pin coordinates.
// Omissions: annotation datablock access (strokes are plain point lists),
// `BM_mesh_edgeloops_find` junction handling beyond degree-based chain
// walking, and slot plumbing. Self-contained index mesh.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_fit_edge_loops_to_annotation.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 388;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};
pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn length(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn distance(a: Vec3, b: Vec3) -> f32 { length(sub(a, b)) }
fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}
fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 { add(a, scale(sub(b, a), t)) }

const RAY_LENGTH: f32 = 1000.0;
const MAX_RAY_DISTANCE: f32 = 0.01;
const SEGMENT_EPSILON: f32 = 1e-4;
const NORMAL_LENGTH_EPSILON: f32 = 1e-3;

/// Upstream `method` slot (`TO_ANNOTATION_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitMethod { SpreadEvenly, KeepSpacing, Project }
impl FitMethod {
    pub fn from_slot(v: i32) -> Self {
        match v { 1 => Self::KeepSpacing, 2 => Self::Project, _ => Self::SpreadEvenly }
    }
}

#[derive(Clone, Debug)]
pub struct Face { pub verts: Vec<usize>, pub alive: bool }
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub vert_normals: Vec<Vec3>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Face>,
}

#[derive(Clone, Debug)]
pub struct ToAnnotationChain {
    pub verts: Vec<usize>,
    pub center: Vec3,
    /// Accumulated segment lengths, len = verts.len() - 1.
    pub accumulated_lengths: Vec<f32>,
}
#[derive(Clone, Debug)]
pub struct StrokeData {
    pub points: Vec<Vec3>,
    pub center: Vec3,
    pub use_count: i32,
    pub accumulated_lengths: Vec<f32>,
}

fn measure_positions(positions: &[Vec3]) -> (Vec3, Vec<f32>) {
    let mut center = [0.0f32; 3];
    for p in positions { center = add(center, *p); }
    if !positions.is_empty() {
        center = scale(center, 1.0 / positions.len() as f32);
    }
    let mut accumulated = Vec::with_capacity(positions.len().saturating_sub(1));
    let mut total = 0.0f32;
    for i in 1..positions.len() {
        total += distance(positions[i - 1], positions[i]);
        accumulated.push(total);
    }
    (center, accumulated)
}
fn is_total_length_valid(accumulated: &[f32]) -> bool {
    accumulated.last().copied().unwrap_or(0.0) > 0.0
}
fn calculate_chain_lengths(mesh: &Mesh, chain: &mut ToAnnotationChain) {
    let positions: Vec<Vec3> = chain.verts.iter().map(|&v| mesh.verts[v]).collect();
    let (center, accumulated) = measure_positions(&positions);
    chain.center = center;
    chain.accumulated_lengths = accumulated;
}
fn calculate_stroke_lengths(stroke: &mut StrokeData) {
    let (center, accumulated) = measure_positions(&stroke.points);
    stroke.center = center;
    stroke.accumulated_lengths = accumulated;
}

/// Sample the stroke polyline at the given arc lengths.
fn sample_at_lengths(stroke: &StrokeData, sample_lengths: &[f32]) -> Vec<Vec3> {
    sample_lengths.iter().map(|&target| {
        let total = stroke.accumulated_lengths.last().copied().unwrap_or(0.0);
        let target = target.clamp(0.0, total);
        // Find segment containing target.
        let mut seg = 0usize;
        while seg + 1 < stroke.accumulated_lengths.len()
            && stroke.accumulated_lengths[seg] < target
        {
            seg += 1;
        }
        if stroke.points.len() < 2 { return stroke.points.first().copied().unwrap_or([0.0; 3]); }
        let seg_start_len = if seg == 0 { 0.0 } else { stroke.accumulated_lengths[seg - 1] };
        let seg_len = stroke.accumulated_lengths[seg] - seg_start_len;
        let factor = if seg_len > 0.0 { (target - seg_start_len) / seg_len } else { 0.0 };
        lerp(stroke.points[seg], stroke.points[seg + 1], factor.clamp(0.0, 1.0))
    }).collect()
}

fn sample_stroke_positions(stroke: &StrokeData, chain: &ToAnnotationChain,
                           method: FitMethod) -> Vec<Vec3> {
    let verts_num = chain.verts.len();
    let stroke_total = stroke.accumulated_lengths.last().copied().unwrap_or(0.0);
    let sample_lengths: Vec<f32> = match method {
        FitMethod::SpreadEvenly => {
            // Uniform samples including both ends.
            (0..verts_num).map(|i| {
                if verts_num <= 1 { 0.0 }
                else { stroke_total * i as f32 / (verts_num - 1) as f32 }
            }).collect()
        }
        _ => {
            let chain_total = chain.accumulated_lengths.last().copied().unwrap_or(0.0);
            (0..verts_num).map(|i| {
                let f = if i == 0 || chain_total == 0.0 { 0.0 }
                    else { chain.accumulated_lengths[i - 1] / chain_total };
                f * stroke_total
            }).collect()
        }
    };
    sample_at_lengths(stroke, &sample_lengths)
}

fn calculate_alignment_distance(mesh: &Mesh, chain: &ToAnnotationChain,
                                stroke: &StrokeData, method: FitMethod) -> f32 {
    let positions = sample_stroke_positions(stroke, chain, method);
    chain.verts.iter().zip(&positions)
        .map(|(&v, &p)| distance(mesh.verts[v], p)).sum()
}

/// Does edge `e` share a face with a tagged edge at vertex `v` (the other
/// edge of some loop of `e` at `v` is tagged)?
fn edge_shares_face_with_tagged_edge(mesh: &Mesh, tagged: &HashSet<usize>,
                                     e: usize, v: usize) -> bool {
    let [a, b] = mesh.edges[e];
    for face in mesh.faces.iter().filter(|f| f.alive) {
        let n = face.verts.len();
        for i in 0..n {
            let (x, y) = (face.verts[i], face.verts[(i + 1) % n]);
            if (x == a && y == b) || (x == b && y == a) {
                // Other edge at v in this face.
                let other = if x == v {
                    (face.verts[(i + n - 1) % n], v)
                } else if y == v {
                    (v, face.verts[(i + 2) % n])
                } else { continue };
                if mesh.edges.iter().enumerate().any(|(ei, ed)| {
                    tagged.contains(&ei)
                        && ((ed[0] == other.0 && ed[1] == other.1)
                            || (ed[0] == other.1 && ed[1] == other.0))
                }) {
                    return true;
                }
            }
        }
    }
    false
}

/// Closest points between two segments; returns (on_first, on_second).
fn isect_line_line(p1: Vec3, p2: Vec3, p3: Vec3, p4: Vec3) -> Option<(Vec3, Vec3)> {
    let d1 = sub(p2, p1);
    let d2 = sub(p4, p3);
    let r = sub(p1, p3);
    let a = dot(d1, d1);
    let e = dot(d2, d2);
    let f = dot(d2, r);
    if a <= f32::EPSILON && e <= f32::EPSILON { return None; }
    let (s, t);
    if a <= f32::EPSILON {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = dot(d1, r);
        if e <= f32::EPSILON {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = dot(d1, d2);
            let denom = a * e - b * b;
            s = if denom > f32::EPSILON {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else { 0.0 };
            t = (b * s + f) / e;
            let t_clamped = t.clamp(0.0, 1.0);
            // Recompute s for clamped t.
            let s2 = ((b * t_clamped - c) / a).clamp(0.0, 1.0);
            return Some((add(p1, scale(d1, s2)), add(p3, scale(d2, t_clamped))));
        }
    }
    Some((add(p1, scale(d1, s)), add(p3, scale(d2, t))))
}

fn apply_locks(new_co: &mut Vec3, old_co: Vec3, lock: [bool; 3]) {
    for k in 0..3 {
        if lock[k] { new_co[k] = old_co[k]; }
    }
}

fn calculate_verts(mesh: &mut Mesh, tagged: &HashSet<usize>, stroke: &StrokeData,
                   method: FitMethod, factor: f32, lock: [bool; 3],
                   chain: &ToAnnotationChain) {
    if method == FitMethod::Project {
        for &v in &chain.verts {
            let v_co = mesh.verts[v];
            let mut best: Option<Vec3> = None;
            let mut dist_sq_best = f32::MAX;
            let mut check_ray = |ray_dir: Vec3, best: &mut Option<Vec3>,
                                 dist_sq_best: &mut f32| {
                let ray_end = add(v_co, scale(ray_dir, RAY_LENGTH));
                let ray_start = sub(v_co, scale(ray_dir, RAY_LENGTH));
                for j in 0..stroke.points.len().saturating_sub(1) {
                    let (seg_start, seg_end) = (stroke.points[j], stroke.points[j + 1]);
                    if let Some((on_ray, on_stroke)) =
                        isect_line_line(ray_start, ray_end, seg_start, seg_end)
                    {
                        if dot(sub(on_ray, on_stroke), sub(on_ray, on_stroke))
                            < MAX_RAY_DISTANCE * MAX_RAY_DISTANCE
                        {
                            let dist_seg = distance(seg_start, seg_end);
                            if distance(seg_start, on_stroke) <= dist_seg + SEGMENT_EPSILON
                                && distance(seg_end, on_stroke) <= dist_seg + SEGMENT_EPSILON
                            {
                                let d = dot(sub(v_co, on_stroke), sub(v_co, on_stroke));
                                if d < *dist_sq_best {
                                    *dist_sq_best = d;
                                    *best = Some(on_stroke);
                                }
                            }
                        }
                    }
                }
            };
            for (ei, e) in mesh.edges.iter().enumerate() {
                if tagged.contains(&ei) || !e.contains(&v) { continue; }
                if edge_shares_face_with_tagged_edge(mesh, tagged, ei, v) {
                    let other = if e[0] == v { e[1] } else { e[0] };
                    let ray_dir = normalize(sub(mesh.verts[other], v_co));
                    if ray_dir != [0.0; 3] {
                        check_ray(ray_dir, &mut best, &mut dist_sq_best);
                    }
                }
            }
            if best.is_none() {
                if let Some(&no) = mesh.vert_normals.get(v) {
                    if dot(no, no) > NORMAL_LENGTH_EPSILON * NORMAL_LENGTH_EPSILON {
                        check_ray(normalize(no), &mut best, &mut dist_sq_best);
                    }
                }
            }
            if let Some(target) = best {
                let mut new_co = lerp(v_co, target, factor);
                apply_locks(&mut new_co, v_co, lock);
                mesh.verts[v] = new_co;
            }
        }
    } else {
        let positions = sample_stroke_positions(stroke, chain, method);
        for (i, &v) in chain.verts.iter().enumerate() {
            let v_co = mesh.verts[v];
            let mut new_co = lerp(v_co, positions[i], factor);
            apply_locks(&mut new_co, v_co, lock);
            mesh.verts[v] = new_co;
        }
    }
}

/// Extract ordered chains from tagged edges (junction verts split chains).
fn calc_chains(mesh: &Mesh, tagged: &HashSet<usize>) -> Vec<ToAnnotationChain> {
    let mut adjacency: HashMap<usize, Vec<usize>> = HashMap::new();
    for &ei in tagged {
        for v in mesh.edges[ei] {
            adjacency.entry(v).or_default().push(ei);
        }
    }
    let mut visited: HashSet<usize> = HashSet::new();
    let mut chains = Vec::new();
    // Start at endpoints (degree != 2) first, then closed loops.
    let mut starts: Vec<usize> = tagged.iter().copied().collect();
    starts.sort_by_key(|&ei| {
        let [a, b] = mesh.edges[ei];
        (adjacency[&a].len() == 2 && adjacency[&b].len() == 2) as usize
    });
    for start_edge in starts {
        if visited.contains(&start_edge) { continue; }
        // Orient: begin at an endpoint vert if possible.
        let [a, b] = mesh.edges[start_edge];
        let (mut v, mut e) = if adjacency[&a].len() != 2 {
            (a, start_edge)
        } else if adjacency[&b].len() != 2 {
            (b, start_edge)
        } else {
            (a, start_edge)
        };
        let mut verts = vec![v];
        loop {
            visited.insert(e);
            let [x, y] = mesh.edges[e];
            v = if x == v { y } else { x };
            if v == verts[0] { break; }
            verts.push(v);
            let next = adjacency[&v].iter().copied()
                .find(|&ei| ei != e && !visited.contains(&ei));
            match next {
                Some(next_e) => {
                    if adjacency[&v].len() != 2 && verts.len() > 1 {
                        // Junction: end chain here, leave rest for later.
                        // (The next edge remains unvisited.)
                        break;
                    }
                    e = next_e;
                }
                None => break,
            }
        }
        if verts.len() >= 2 {
            chains.push(ToAnnotationChain {
                verts, center: [0.0; 3], accumulated_lengths: Vec::new(),
            });
        }
    }
    chains
}

/// Slots: `geom` (edges), `factor`, `method`, `lock_x/y/z`, `strokes`.
#[derive(Clone, Debug)]
pub struct FitEdgeLoopsParams {
    pub edges: Vec<usize>,
    pub factor: f32,
    pub method: FitMethod,
    pub lock: [bool; 3],
    pub strokes: Vec<Vec<Vec3>>,
}

/// `bmo_fit_edge_loops_to_annotation_exec`.
pub fn fit_edge_loops_to_annotation_exec(mesh: &mut Mesh, params: &FitEdgeLoopsParams) {
    let tagged: HashSet<usize> = params.edges.iter().copied()
        .filter(|&e| e < mesh.edges.len()).collect();
    let mut chains = calc_chains(mesh, &tagged);
    let mut strokes: Vec<StrokeData> = params.strokes.iter().map(|points| {
        let mut s = StrokeData {
            points: points.clone(), center: [0.0; 3],
            use_count: 0, accumulated_lengths: Vec::new(),
        };
        calculate_stroke_lengths(&mut s);
        s
    }).collect();

    for chain in chains.iter_mut() {
        calculate_chain_lengths(mesh, chain);
        if !is_total_length_valid(&chain.accumulated_lengths) { continue; }

        let stroke_best: StrokeData = if strokes.is_empty() {
            // Fallback: straight line first -> last vert.
            let start = mesh.verts[chain.verts[0]];
            let end = mesh.verts[*chain.verts.last().unwrap()];
            StrokeData {
                points: vec![start, end],
                center: scale(add(start, end), 0.5),
                use_count: 0,
                accumulated_lengths: vec![distance(start, end)],
            }
        } else {
            let mut index_best = 0usize;
            let mut use_count_best = i32::MAX;
            let mut dist_sq_best = f32::MAX;
            for (i, s) in strokes.iter().enumerate() {
                let d = dot(sub(chain.center, s.center), sub(chain.center, s.center));
                if s.use_count < use_count_best
                    || (s.use_count == use_count_best && d < dist_sq_best)
                {
                    use_count_best = s.use_count;
                    dist_sq_best = d;
                    index_best = i;
                }
            }
            strokes[index_best].use_count += 1;
            strokes[index_best].clone()
        };

        let forward = calculate_alignment_distance(mesh, chain, &stroke_best, params.method);
        let mut reversed = chain.clone();
        reversed.verts.reverse();
        calculate_chain_lengths(mesh, &mut reversed);
        let reversed_dist =
            calculate_alignment_distance(mesh, &reversed, &stroke_best, params.method);
        if reversed_dist < forward {
            *chain = reversed;
        }
        calculate_verts(mesh, &tagged, &stroke_best, params.method,
                        params.factor, params.lock, chain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chain_mesh() -> Mesh {
        Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.1, 0.0], [2.0, 0.0, 0.0], [3.0, 0.1, 0.0]],
            vert_normals: vec![[0.0, 1.0, 0.0]; 4],
            edges: vec![[0, 1], [1, 2], [2, 3]],
            faces: vec![],
        }
    }
    #[test]
    fn spread_evenly_onto_stroke() {
        let mut mesh = chain_mesh();
        fit_edge_loops_to_annotation_exec(&mut mesh, &FitEdgeLoopsParams {
            edges: vec![0, 1, 2], factor: 1.0, method: FitMethod::SpreadEvenly,
            lock: [false; 3],
            strokes: vec![vec![[0.0, 2.0, 0.0], [3.0, 2.0, 0.0]]],
        });
        assert!(mesh.verts.iter().all(|v| (v[1] - 2.0).abs() < 1e-6));
        assert!((mesh.verts[1][0] - 1.0).abs() < 1e-6);
    }
    #[test]
    fn reversed_stroke_does_not_twist() {
        let mut mesh = chain_mesh();
        fit_edge_loops_to_annotation_exec(&mut mesh, &FitEdgeLoopsParams {
            edges: vec![0, 1, 2], factor: 1.0, method: FitMethod::KeepSpacing,
            lock: [false; 3],
            // Drawn right-to-left; chain must reverse to match.
            strokes: vec![vec![[3.0, 2.0, 0.0], [0.0, 2.0, 0.0]]],
        });
        // Upstream picks the chain direction with the lower alignment
        // distance precisely so verts are NOT twisted onto the stroke
        // (bmo_fit_edge_loops_to_annotation.cc, calculate_alignment_distance
        // and the reversed-chain choice in the exec): the leftmost vert
        // stays left, the rightmost stays right. The previous assertions
        // demanded the twisted result.
        assert!(mesh.verts[0][0] < 0.1);
        assert!(mesh.verts[3][0] > 2.9);
        assert!(mesh.verts.iter().all(|v| (v[1] - 2.0).abs() < 1e-6));
    }
    #[test]
    fn no_stroke_falls_back_to_straight_line_with_lock() {
        let mut mesh = chain_mesh();
        fit_edge_loops_to_annotation_exec(&mut mesh, &FitEdgeLoopsParams {
            edges: vec![0, 1, 2], factor: 1.0, method: FitMethod::SpreadEvenly,
            lock: [false, false, true], strokes: vec![],
        });
        // On segment (0,0)-(3,0.1): y approx x/30.
        for v in &mesh.verts {
            assert!((v[1] - v[0] / 30.0).abs() < 0.02, "{v:?}");
        }
    }
    #[test]
    fn project_along_normal() {
        let mut mesh = chain_mesh();
        fit_edge_loops_to_annotation_exec(&mut mesh, &FitEdgeLoopsParams {
            edges: vec![0, 1, 2], factor: 1.0, method: FitMethod::Project,
            lock: [false; 3],
            strokes: vec![vec![[-1.0, 1.0, 0.0], [4.0, 1.0, 0.0]]],
        });
        assert!(mesh.verts.iter().all(|v| (v[1] - 1.0).abs() < 1e-5));
    }
}
