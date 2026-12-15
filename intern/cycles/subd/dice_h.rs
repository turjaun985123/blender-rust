//! Rust equivalent of upstream `intern/cycles/subd/dice.h`.
//! Edge-dicing parameters and subpatch stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/dice.h";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written-partial: mesh/camera/subpatch types are stand-ins";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
impl Float2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn len(self) -> f32 { self.len_squared().sqrt() }
    pub fn len_squared(self) -> f32 { self.x*self.x + self.y*self.y + self.z*self.z }
    pub fn normalize(self) -> Self {
        let l = self.len();
        if l > 0.0 { self.scale(1.0 / l) } else { Self::new(0.0, 0.0, 1.0) }
    }
    pub fn interp(a: Self, b: Self, t: f32) -> Self { a.add(b.sub(a).scale(t)) }
}
pub fn triangle_area(a: Float3, b: Float3, c: Float3) -> f32 {
    0.5 * b.sub(a).cross(c.sub(a)).len()
}
/// Bilinear/bicubic patch hull evaluation (patch stand-in).
#[derive(Clone, Debug, PartialEq)]
pub enum PatchKind { LinearQuad([Float3; 4]), Bicubic([Float3; 16]) }
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub patch_index: i32, pub shader: i32, pub smooth: bool, pub from_ngon: bool,
    pub kind: PatchKind,
}
impl Patch {
    pub fn linear_quad(hull: [Float3; 4]) -> Self {
        Self { patch_index: 0, shader: 0, smooth: true, from_ngon: false,
               kind: PatchKind::LinearQuad(hull) }
    }
    pub fn eval(&self, u: f32, v: f32) -> (Float3, Float3, Float3, Float3) {
        match &self.kind {
            PatchKind::LinearQuad(h) => {
                let p = Float3::interp(Float3::interp(h[0], h[1], u),
                                       Float3::interp(h[2], h[3], u), v);
                let du = Float3::interp(h[1].sub(h[0]), h[3].sub(h[2]), v);
                let dv = Float3::interp(h[2].sub(h[0]), h[3].sub(h[1]), u);
                (p, du, dv, du.cross(dv).normalize())
            }
            PatchKind::Bicubic(h) => {
                fn cubic(cp: &[Float3; 4], t: f32) -> (Float3, Float3) {
                    let d0 = Float3::interp(cp[0], cp[1], t);
                    let d1 = Float3::interp(cp[1], cp[2], t);
                    let d2 = Float3::interp(cp[2], cp[3], t);
                    let e0 = Float3::interp(d0, d1, t);
                    let e1 = Float3::interp(d1, d2, t);
                    (Float3::interp(e0, e1, t), e1.sub(e0))
                }
                let mut ucp = [Float3::default(); 4];
                let mut utn = [Float3::default(); 4];
                for row in 0..4 {
                    let c = [h[row*4], h[row*4+1], h[row*4+2], h[row*4+3]];
                    let (p, d) = cubic(&c, u);
                    ucp[row] = p; utn[row] = d;
                }
                let (p, dv) = cubic(&ucp, v);
                let (du, _) = cubic(&utn, v);
                (p, du, dv, du.cross(dv).normalize())
            }
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform { pub rows: [[f32; 4]; 3] }
impl Transform {
    pub fn identity() -> Self {
        Self { rows: [[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.]] }
    }
    pub fn apply(&self, p: Float3) -> Float3 {
        Float3::new(
            self.rows[0][0]*p.x + self.rows[0][1]*p.y + self.rows[0][2]*p.z + self.rows[0][3],
            self.rows[1][0]*p.x + self.rows[1][1]*p.y + self.rows[1][2]*p.z + self.rows[1][3],
            self.rows[2][0]*p.x + self.rows[2][1]*p.y + self.rows[2][2]*p.z + self.rows[2][3])
    }
    /// Perspective divide using row 3 as (w coefficients) stand-in: uses z.
    pub fn apply_perspective(&self, p: Float3) -> Float3 {
        let q = self.apply(p);
        if q.z != 0.0 { Float3::new(q.x / q.z, q.y / q.z, q.z) } else { q }
    }
}
#[derive(Clone, Debug)]
pub struct SubdParams {
    pub ptex: bool, pub test_steps: i32, pub split_threshold: i32,
    pub dicing_rate: f32, pub max_level: i32,
    pub camera_world_to_raster: Option<Transform>,
    pub object_to_world: Transform,
}
impl Default for SubdParams {
    fn default() -> Self { Self { ptex: false, test_steps: 3, split_threshold: 1,
        dicing_rate: 1.0, max_level: 12, camera_world_to_raster: None,
        object_to_world: Transform::identity() } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubPatchShape { Triangle, Quad }
#[derive(Clone, Debug)]
pub struct SubPatch {
    pub patch: Patch, pub face_index: i32, pub corner: i32,
    pub shape: SubPatchShape,
    /// Edge segment counts T for edges 0..4 (3 used for triangles).
    pub edge_t: [i32; 4],
    pub uvs: [Float2; 4],
}
impl SubPatch {
    pub fn quad(patch: Patch, edge_t: [i32; 4]) -> Self {
        Self { patch, face_index: 0, corner: 0, shape: SubPatchShape::Quad,
            edge_t, uvs: [Float2::new(0.,0.), Float2::new(1.,0.),
                          Float2::new(1.,1.), Float2::new(0.,1.)] }
    }
    pub fn triangle(patch: Patch, edge_t: [i32; 3]) -> Self {
        Self { patch, face_index: 0, corner: 0, shape: SubPatchShape::Triangle,
            edge_t: [edge_t[0], edge_t[1], edge_t[2], 1],
            uvs: [Float2::new(0.,0.), Float2::new(1.,0.),
                  Float2::new(0.,1.), Float2::new(0.,0.)] }
    }
    /// Map unit-square uv into patch uv (bilinear over corner uvs).
    pub fn map_uv(&self, uv: Float2) -> Float2 {
        let bottom = Float2::new(
            self.uvs[0].x + (self.uvs[1].x - self.uvs[0].x) * uv.x,
            self.uvs[0].y + (self.uvs[1].y - self.uvs[0].y) * uv.x);
        let top = Float2::new(
            self.uvs[3].x + (self.uvs[2].x - self.uvs[3].x) * uv.x,
            self.uvs[3].y + (self.uvs[2].y - self.uvs[3].y) * uv.x);
        Float2::new(bottom.x + (top.x - bottom.x) * uv.y,
                    bottom.y + (top.y - bottom.y) * uv.y)
    }
    pub fn calc_num_inner_verts(&self) -> i32 {
        match self.shape {
            SubPatchShape::Triangle => {
                let m = self.edge_t[..3].iter().max().copied().unwrap_or(1);
                if m <= 2 { 0 } else { m * (m - 1) / 2 }
            }
            SubPatchShape::Quad => {
                let mu = self.edge_t[0].max(self.edge_t[2]);
                let mv = self.edge_t[3].max(self.edge_t[1]);
                (mu - 1) * (mv - 1)
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct DicedMesh {
    pub positions: Vec<Float3>, pub normals: Vec<Float3>,
    pub triangles: Vec<[i32; 3]>, pub tri_shader: Vec<i32>,
    pub tri_smooth: Vec<bool>,
    pub ptex_face_id: Vec<f32>, pub ptex_uv: Vec<Float2>,
}
#[derive(Debug)]
pub struct EdgeDice {
    pub params: SubdParams, pub mesh: DicedMesh,
}
impl EdgeDice {
    pub fn new(params: SubdParams) -> Self {
        Self { params, mesh: DicedMesh::default() }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn param_defaults() {
        let p = SubdParams::default();
        assert_eq!(p.test_steps, 3);
        assert_eq!(p.max_level, 12);
        assert_eq!(p.dicing_rate, 1.0);
    }
    #[test] fn inner_vert_counts() {
        let patch = Patch::linear_quad([Float3::default(); 4]);
        assert_eq!(SubPatch::quad(patch.clone(), [4, 2, 4, 2]).calc_num_inner_verts(), 3);
        assert_eq!(SubPatch::triangle(patch, [3, 3, 3]).calc_num_inner_verts(), 3);
    }
}
