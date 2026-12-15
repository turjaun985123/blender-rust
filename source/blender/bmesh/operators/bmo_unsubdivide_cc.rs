// Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_unsubdivide.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Upstream tags the input verts and delegates to
// `BM_mesh_decimate_unsubdivide_ex(bm, iterations, true)` (pattern-based
// reduction undoing a subdivide). That decimator lives elsewhere upstream;
// here the same idea runs on a local indexed quad mesh: each iteration
// dissolves tagged vertices whose incident quads form a simple fan with a
// quad outer ring (valence-4 centre of a subdivided quad, or valence-2
// edge midpoint), replacing the fan with the single outer-ring face.
// Omissions: BMOperator slot plumbing, non-quad patterns, custom data,
// isolated-vertex preservation (unreferenced verts are compacted away).
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_unsubdivide.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
}

fn faces_of(mesh: &Mesh, v: usize) -> Vec<usize> {
    mesh.faces.iter().enumerate().filter(|(_, f)| f.contains(&v)).map(|(i, _)| i).collect()
}

/// Dissolve `v` if its incident quads' outer ring is a single quad cycle.
fn dissolve_vert(mesh: &mut Mesh, v: usize) -> bool {
    let incident = faces_of(mesh, v);
    if incident.len() < 2 || incident.iter().any(|&fi| mesh.faces[fi].len() != 4) {
        return false;
    }
    // Each incident quad contributes the two ring edges opposite v.
    let mut ring_edges: Vec<(usize, usize)> = Vec::new();
    for &fi in &incident {
        let face = &mesh.faces[fi];
        let i = face.iter().position(|&x| x == v).unwrap();
        ring_edges.push((face[(i + 1) % 4], face[(i + 2) % 4]));
        ring_edges.push((face[(i + 2) % 4], face[(i + 3) % 4]));
    }
    // Chain ring edges into a loop; require one simple cycle using
    // every edge. A subdivided quad's centre has an 8-vert outer ring
    // (corners alternating with edge midpoints), so the ring is not
    // required to be a quad here: straight midpoints on the ring are
    // dissolved afterwards by `dissolve_straight_vert`, leaving the
    // original quad. (For a valence-2 midpoint the ring edges do not
    // form a cycle, so only true centres dissolve this way.)
    let mut ring: Vec<usize> = vec![ring_edges[0].0];
    let mut used = vec![false; ring_edges.len()];
    loop {
        let cur = *ring.last().unwrap();
        let mut advanced = false;
        for (ei, &(a, b)) in ring_edges.iter().enumerate() {
            if used[ei] {
                continue;
            }
            let next = if a == cur { Some(b) } else if b == cur { Some(a) } else { None };
            if let Some(n) = next {
                used[ei] = true;
                advanced = true;
                if n == ring[0] {
                    if used.iter().all(|&u| u) && ring.len() >= 3 {
                        let mut keep: Vec<Vec<usize>> = mesh
                            .faces
                            .iter()
                            .enumerate()
                            .filter(|(fi, _)| !incident.contains(fi))
                            .map(|(_, f)| f.clone())
                            .collect();
                        keep.push(ring);
                        mesh.faces = keep;
                        return true;
                    }
                    return false;
                }
                if ring.contains(&n) {
                    return false;
                }
                ring.push(n);
                break;
            }
        }
        if !advanced {
            return false;
        }
    }
}

/// Dissolve `v` from every incident face when it lies on a straight
/// run in all of them (an edge midpoint left on the outer ring after
/// its centre dissolved). Corners (non-straight in some face) and
/// verts still inside a subdivided fan (neighbours not collinear)
/// are kept.
fn dissolve_straight_vert(mesh: &mut Mesh, v: usize) -> bool {
    let incident = faces_of(mesh, v);
    if incident.is_empty() || incident.iter().any(|&fi| mesh.faces[fi].len() <= 3) {
        return false;
    }
    let co = mesh.verts[v];
    for &fi in &incident {
        let face = &mesh.faces[fi];
        let n = face.len();
        let i = face.iter().position(|&x| x == v).unwrap();
        let prev = mesh.verts[face[(i + n - 1) % n]];
        let next = mesh.verts[face[(i + 1) % n]];
        // Straight iff prev->v and v->next point the same way.
        let d1 = [co[0] - prev[0], co[1] - prev[1], co[2] - prev[2]];
        let d2 = [next[0] - co[0], next[1] - co[1], next[2] - co[2]];
        let cross = [
            d1[1] * d2[2] - d1[2] * d2[1],
            d1[2] * d2[0] - d1[0] * d2[2],
            d1[0] * d2[1] - d1[1] * d2[0],
        ];
        let dot = d1[0] * d2[0] + d1[1] * d2[1] + d1[2] * d2[2];
        let scale = (d1[0] * d1[0] + d1[1] * d1[1] + d1[2] * d1[2]).sqrt()
            * (d2[0] * d2[0] + d2[1] * d2[1] + d2[2] * d2[2]).sqrt();
        if scale == 0.0 || dot <= 0.0
            || cross.iter().any(|&c| c.abs() > 1e-6 * scale)
        {
            return false;
        }
    }
    for &fi in &incident {
        mesh.faces[fi].retain(|&x| x != v);
    }
    true
}

/// `bmo_unsubdivide_exec` equivalent: `iterations` clamped to at least 1
/// (upstream `max_ii(1, ...)`); only `verts` are removal candidates.
/// Returns how many vertices were dissolved.
pub fn unsubdivide(mesh: &mut Mesh, verts: &[usize], iterations: i32) -> usize {
    let mut tagged = vec![false; mesh.verts.len()];
    for &v in verts {
        if v < tagged.len() {
            tagged[v] = true;
        }
    }
    let mut removed = 0;
    for _ in 0..iterations.max(1) {
        // One iteration = one subdivision level: first dissolve the
        // level's centres (single scan; centres are not adjacent),
        // then the straight edge midpoints they leave on the outer
        // rings. Midpoints are not centres, so this cannot cascade
        // into the next level within the same iteration.
        let mut progressed = false;
        for v in 0..mesh.verts.len() {
            if tagged[v] && dissolve_vert(mesh, v) {
                tagged[v] = false;
                removed += 1;
                progressed = true;
            }
        }
        loop {
            let mut straight_progressed = false;
            for v in 0..mesh.verts.len() {
                if tagged[v] && dissolve_straight_vert(mesh, v) {
                    tagged[v] = false;
                    removed += 1;
                    progressed = true;
                    straight_progressed = true;
                }
            }
            if !straight_progressed {
                break;
            }
        }
        if !progressed {
            break;
        }
    }
    // Compact unreferenced vertices (upstream kills dissolved verts).
    let mut remap = vec![usize::MAX; mesh.verts.len()];
    let mut new_verts = Vec::new();
    for face in &mesh.faces {
        for &v in face {
            if remap[v] == usize::MAX {
                remap[v] = new_verts.len();
                new_verts.push(mesh.verts[v]);
            }
        }
    }
    mesh.verts = new_verts;
    for face in &mut mesh.faces {
        for v in face.iter_mut() {
            *v = remap[*v];
        }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn subdivided_quad() -> Mesh {
        let mut verts = Vec::new();
        for y in 0..3 {
            for x in 0..3 {
                verts.push([x as f32 * 0.5, y as f32 * 0.5, 0.0]);
            }
        }
        Mesh {
            verts,
            faces: vec![vec![0, 1, 4, 3], vec![1, 2, 5, 4], vec![3, 4, 7, 6], vec![4, 5, 8, 7]],
        }
    }

    #[test]
    fn centre_dissolves_back_to_one_quad() {
        let mut mesh = subdivided_quad();
        let all: Vec<usize> = (0..9).collect();
        assert!(unsubdivide(&mut mesh, &all, 1) >= 1);
        assert_eq!(mesh.faces.len(), 1);
        assert_eq!(mesh.faces[0].len(), 4);
    }

    #[test]
    fn iterations_clamped_to_one() {
        let mut mesh = subdivided_quad();
        assert!(unsubdivide(&mut mesh, &[4], 0) >= 1);
    }
}
