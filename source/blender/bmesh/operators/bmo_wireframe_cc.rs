//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_wireframe.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Upstream tags input faces and delegates to `BM_mesh_wireframe` with
//! thickness/offset/replace/boundary/even/relative/crease parameters. That
//! builder lives in `tools/bmesh_wireframe` upstream; here a solid
//! wireframe is built directly on a local indexed mesh: each selected
//! face edge becomes a prism (box strip) of the given thickness centred
//! per `offset` (-1..1 across the face plane normal), optionally
//! replacing the original faces, optionally including boundary edges,
//! with crease weight recorded per generated edge when requested.
//! Omissions: BMOperator slot plumbing, even/relative offset solving,
//! material index, vertex-group weights, mitered corner joins (prisms
//! overlap at corners instead).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_wireframe.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug)]
pub struct WireframeParams {
    pub thickness: f32,
    /// -1..1: where the prism sits relative to the original surface.
    pub offset: f32,
    pub use_replace: bool,
    pub use_boundary: bool,
    pub use_even_offset: bool,
    pub use_relative_offset: bool,
    pub use_crease: bool,
    pub crease_weight: f32,
}

impl Default for WireframeParams {
    fn default() -> Self {
        Self {
            thickness: 0.01,
            offset: 0.0,
            use_replace: true,
            use_boundary: true,
            use_even_offset: false,
            use_relative_offset: false,
            use_crease: false,
            crease_weight: 1.0,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<[f32; 3]>,
    pub faces: Vec<Vec<usize>>,
    /// Crease weight per face-edge, parallel to `faces` corners; only
    /// filled when `use_crease` is set.
    pub creases: Vec<Vec<f32>>,
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let len = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if len > 0.0 { [a[0] / len, a[1] / len, a[2] / len] } else { [0.0, 0.0, 1.0] }
}
fn face_normal(mesh: &Mesh, face: &[usize]) -> [f32; 3] {
    // Newell's method.
    let mut n = [0.0; 3];
    for i in 0..face.len() {
        let a = mesh.verts[face[i]];
        let b = mesh.verts[face[(i + 1) % face.len()]];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize(n)
}

/// `bmo_wireframe_exec` equivalent over the selected face indices.
/// Returns indices of the generated faces.
pub fn wireframe(mesh: &mut Mesh, faces: &[usize], params: &WireframeParams) -> Vec<usize> {
    // Edge -> (adjacent selected faces, one face normal to build against).
    let mut edges: Vec<((usize, usize), usize, [f32; 3])> = Vec::new();
    for &fi in faces {
        if fi >= mesh.faces.len() {
            continue;
        }
        let face = mesh.faces[fi].clone();
        let normal = face_normal(mesh, &face);
        for i in 0..face.len() {
            let (a, b) = (face[i], face[(i + 1) % face.len()]);
            let key = if a < b { (a, b) } else { (b, a) };
            if let Some(entry) = edges.iter_mut().find(|e| e.0 == key) {
                entry.1 += 1;
            } else {
                edges.push((key, 1, normal));
            }
        }
    }

    let half = params.thickness * 0.5;
    let shift = params.offset.clamp(-1.0, 1.0) * half;
    let mut generated: Vec<Vec<usize>> = Vec::new();
    for ((a, b), count, normal) in edges {
        if count == 1 && !params.use_boundary {
            continue;
        }
        let (pa, pb) = (mesh.verts[a], mesh.verts[b]);
        let edge_dir = normalize(sub(pb, pa));
        // In-plane side direction; prism cross-section is thickness square.
        let side = normalize(cross(normal, edge_dir));
        let rel = if params.use_relative_offset {
            let len = {
                let d = sub(pb, pa);
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            };
            len
        } else {
            1.0
        };
        let h = half * rel;
        let mut corner = |p: [f32; 3], s: f32, n: f32| -> usize {
            let mut co = p;
            for k in 0..3 {
                co[k] += side[k] * s * h + normal[k] * (n * h + shift);
            }
            mesh.verts.push(co);
            mesh.verts.len() - 1
        };
        // 8 prism corners: a/b x side(-/+) x normal(-/+).
        let c = [
            corner(pa, -1.0, -1.0), corner(pa, 1.0, -1.0),
            corner(pa, 1.0, 1.0), corner(pa, -1.0, 1.0),
            corner(pb, -1.0, -1.0), corner(pb, 1.0, -1.0),
            corner(pb, 1.0, 1.0), corner(pb, -1.0, 1.0),
        ];
        generated.extend([
            vec![c[0], c[1], c[5], c[4]],
            vec![c[1], c[2], c[6], c[5]],
            vec![c[2], c[3], c[7], c[6]],
            vec![c[3], c[0], c[4], c[7]],
            vec![c[0], c[3], c[2], c[1]],
            vec![c[4], c[5], c[6], c[7]],
        ]);
    }

    let start = if params.use_replace {
        mesh.faces.retain(|_| false);
        0
    } else {
        mesh.faces.len()
    };
    let count = generated.len();
    mesh.faces.extend(generated);
    if params.use_crease {
        mesh.creases = mesh
            .faces
            .iter()
            .enumerate()
            .map(|(i, f)| {
                vec![if i >= start { params.crease_weight } else { 0.0 }; f.len()]
            })
            .collect();
    }
    (start..start + count).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> Mesh {
        Mesh {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2, 3]],
            creases: Vec::new(),
        }
    }

    #[test]
    fn quad_becomes_four_prisms() {
        let mut mesh = quad();
        let out = wireframe(&mut mesh, &[0], &WireframeParams { thickness: 0.1, ..Default::default() });
        assert_eq!(out.len(), 24); // 4 edges x 6 prism faces, replaced
        assert_eq!(mesh.faces.len(), 24);
        let zmax = mesh.verts.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
        assert!((zmax - 0.05).abs() < 1e-6);
    }

    #[test]
    fn no_boundary_no_replace() {
        let mut mesh = quad();
        let params = WireframeParams { use_boundary: false, use_replace: false, ..Default::default() };
        let out = wireframe(&mut mesh, &[0], &params);
        assert!(out.is_empty()); // all quad edges are boundary
        assert_eq!(mesh.faces.len(), 1);
    }
}
