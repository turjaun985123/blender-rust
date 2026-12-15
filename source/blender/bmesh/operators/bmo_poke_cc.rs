//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_poke.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Pokes faces: each input face is replaced by a triangle fan around a new
//! centre vertex, optionally pushed along the face normal by `offset`
//! (absolute, or scaled by mean centre-to-vertex distance when
//! `use_relative_offset`). Centre follows `center_mode`.
//! Omissions: loop/face custom-data interpolation (UVs, colours, multires
//! displacement) and operator slot plumbing; self-contained index mesh
//! carrying position, normal, material, smooth flag only.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_poke.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 135;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: Vec3) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn normalize(a: Vec3) -> Vec3 {
    let l = length(a);
    if l > 0.0 { scale(a, 1.0 / l) } else { [0.0; 3] }
}

/// Upstream `center_mode` slot values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenterMode {
    MedianWeighted,
    Bounds,
    Median,
}
impl CenterMode {
    /// Unknown values assert-and-return upstream; here `None`.
    pub fn from_slot(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::MedianWeighted),
            1 => Some(Self::Bounds),
            2 => Some(Self::Median),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Vert { pub co: Vec3, pub no: Vec3 }
#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    pub mat_nr: i16,
    pub smooth: bool,
    pub alive: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh { pub verts: Vec<Vert>, pub faces: Vec<Face> }

impl Mesh {
    pub fn face_normal(&self, face: &Face) -> Vec3 {
        let mut n = [0.0f32; 3];
        for i in 0..face.verts.len() {
            let a = self.verts[face.verts[i]].co;
            let b = self.verts[face.verts[(i + 1) % face.verts.len()]].co;
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        normalize(n)
    }
    pub fn face_center(&self, face: &Face, mode: CenterMode) -> Vec3 {
        match mode {
            CenterMode::Median => {
                let mut c = [0.0f32; 3];
                for &v in &face.verts { c = add(c, self.verts[v].co); }
                scale(c, 1.0 / face.verts.len().max(1) as f32)
            }
            CenterMode::Bounds => {
                let mut lo = [f32::INFINITY; 3];
                let mut hi = [f32::NEG_INFINITY; 3];
                for &v in &face.verts {
                    for k in 0..3 {
                        lo[k] = lo[k].min(self.verts[v].co[k]);
                        hi[k] = hi[k].max(self.verts[v].co[k]);
                    }
                }
                scale(add(lo, hi), 0.5)
            }
            CenterMode::MedianWeighted => {
                let origin = self.verts[face.verts[0]].co;
                let mut accum = [0.0f32; 3];
                let mut total = 0.0f32;
                for i in 1..face.verts.len().saturating_sub(1) {
                    let a = self.verts[face.verts[i]].co;
                    let b = self.verts[face.verts[i + 1]].co;
                    let area = 0.5 * length(cross(sub(a, origin), sub(b, origin)));
                    let centroid = scale(add(add(origin, a), b), 1.0 / 3.0);
                    accum = add(accum, scale(centroid, area));
                    total += area;
                }
                if total > 0.0 { scale(accum, 1.0 / total) }
                else { self.face_center(face, CenterMode::Median) }
            }
        }
    }
}

/// Slots: `faces`, `offset`, `use_relative_offset`, `center_mode`.
#[derive(Clone, Debug)]
pub struct PokeParams {
    pub faces: Vec<usize>,
    pub offset: f32,
    pub use_relative_offset: bool,
    pub center_mode: CenterMode,
}
/// Slots out: `verts.out`, `faces.out`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PokeOutput { pub verts_out: Vec<usize>, pub faces_out: Vec<usize> }

/// `bmo_poke_exec`.
pub fn poke_exec(mesh: &mut Mesh, params: &PokeParams) -> PokeOutput {
    let mut out = PokeOutput::default();
    for &face_index in &params.faces {
        let Some(face) = mesh.faces.get(face_index).cloned() else { continue };
        if !face.alive || face.verts.len() < 3 { continue; }
        let center = mesh.face_center(&face, params.center_mode);
        let normal = mesh.face_normal(&face);
        let offset_fac = if params.use_relative_offset {
            face.verts.iter().map(|&v| length(sub(center, mesh.verts[v].co))).sum::<f32>()
                / face.verts.len() as f32
        } else { 1.0 };
        let center_vert = mesh.verts.len();
        mesh.verts.push(Vert {
            co: add(center, scale(normal, params.offset * offset_fac)),
            no: normal,
        });
        out.verts_out.push(center_vert);
        for i in 0..face.verts.len() {
            let new_face = mesh.faces.len();
            mesh.faces.push(Face {
                verts: vec![face.verts[i], face.verts[(i + 1) % face.verts.len()], center_vert],
                mat_nr: face.mat_nr, smooth: face.smooth, alive: true,
            });
            out.faces_out.push(new_face);
        }
        mesh.faces[face_index].alive = false;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> Mesh {
        Mesh {
            verts: vec![
                Vert { co: [0.0, 0.0, 0.0], no: [0.0, 0.0, 1.0] },
                Vert { co: [2.0, 0.0, 0.0], no: [0.0, 0.0, 1.0] },
                Vert { co: [2.0, 2.0, 0.0], no: [0.0, 0.0, 1.0] },
                Vert { co: [0.0, 2.0, 0.0], no: [0.0, 0.0, 1.0] },
            ],
            faces: vec![Face { verts: vec![0, 1, 2, 3], mat_nr: 3, smooth: true, alive: true }],
        }
    }
    #[test]
    fn poke_quad_makes_four_triangles() {
        let mut mesh = quad_mesh();
        let out = poke_exec(&mut mesh, &PokeParams {
            faces: vec![0], offset: 0.0, use_relative_offset: false,
            center_mode: CenterMode::Median,
        });
        assert_eq!(out.faces_out.len(), 4);
        assert!(!mesh.faces[0].alive);
        assert_eq!(mesh.verts[out.verts_out[0]].co, [1.0, 1.0, 0.0]);
        assert!(out.faces_out.iter().all(|&f| mesh.faces[f].mat_nr == 3));
    }
    #[test]
    fn relative_offset_scales_by_mean_radius() {
        let mut mesh = quad_mesh();
        let out = poke_exec(&mut mesh, &PokeParams {
            faces: vec![0], offset: 0.5, use_relative_offset: true,
            center_mode: CenterMode::Bounds,
        });
        let z = mesh.verts[out.verts_out[0]].co[2];
        assert!((z - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    }
    #[test]
    fn bad_mode_and_dead_faces_skipped() {
        assert_eq!(CenterMode::from_slot(99), None);
        let mut mesh = quad_mesh();
        mesh.faces[0].alive = false;
        let out = poke_exec(&mut mesh, &PokeParams {
            faces: vec![0, 42], offset: 1.0, use_relative_offset: false,
            center_mode: CenterMode::MedianWeighted,
        });
        assert!(out.faces_out.is_empty());
    }
}
