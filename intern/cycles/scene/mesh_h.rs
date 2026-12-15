//! Rust mirror of upstream `intern/cycles/scene/mesh.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/mesh.h";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written";

//! Mesh geometry declaration: triangles, subdivision faces, sockets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z,
                  self.x*o.y-self.y*o.x) }
    pub fn len(self) -> f32 {
        (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l > 0.0 { Self::new(self.x/l, self.y/l, self.z/l) } else { self } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Triangle { pub v: [i32; 3] }
impl Triangle {
    pub fn compute_normal(&self, verts: &[Float3]) -> Float3 {
        let (a, b, c) = (verts[self.v[0] as usize], verts[self.v[1] as usize],
                         verts[self.v[2] as usize]);
        b.sub(a).cross(c.sub(a)).normalized()
    }
    pub fn valid(&self, verts: &[Float3]) -> bool {
        let (a, b, c) = (verts[self.v[0] as usize], verts[self.v[1] as usize],
                         verts[self.v[2] as usize]);
        b.sub(a).cross(c.sub(a)).len() > 0.0
    }
    pub fn area(&self, verts: &[Float3]) -> f32 {
        let (a, b, c) = (verts[self.v[0] as usize], verts[self.v[1] as usize],
                         verts[self.v[2] as usize]);
        0.5 * b.sub(a).cross(c.sub(a)).len()
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubdFace {
    pub start_corner: i32, pub num_corners: i32, pub shader: i32,
    pub smooth: bool, pub ptex_offset: i32,
}
impl SubdFace {
    pub fn is_quad(&self) -> bool { self.num_corners == 4 }
    pub fn num_ptex_faces(&self) -> i32 {
        if self.num_corners == 4 { 1 } else { self.num_corners } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubdEdgeCrease { pub v: [i32; 2], pub crease: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum SubdivisionType {
    #[default] None = 0, Linear = 1, CatmullClark = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum SubdivisionBoundaryInterpolation {
    #[default] None = 0, EdgeOnly = 1, EdgeAndCorner = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum SubdivisionFVarInterpolation {
    #[default] LinearNone = 0, LinearCornersOnly = 1,
    LinearCornersPlus1 = 2, LinearCornersPlus2 = 3,
    LinearBoundaries = 4, LinearAll = 5 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum SubdivisionAdaptiveSpace { #[default] Pixel = 0, Object = 1 }
pub const MESH_NODE_TYPE: &str = "mesh";
pub const PRIMITIVE_TRIANGLE: u32 = 1 << 0;
pub const PRIMITIVE_MOTION: u32 = 1 << 7;
/// Enum socket tables.
pub const MESH_ENUM_SOCKETS: &[(&str, &[(&str, i32)])] = &[
    ("subdivision_type", &[("none", 0), ("linear", 1), ("catmull_clark", 2)]),
    ("subdivision_boundary_interpolation",
        &[("none", 0), ("edge_only", 1), ("edge_and_corner", 2)]),
    ("subdivision_fvar_interpolation", &[("none", 0), ("corners_only", 1),
        ("corners_plus1", 2), ("corners_plus2", 3), ("boundaries", 4),
        ("all", 5)]),
    ("subd_adaptive_space", &[("pixel", 0), ("object", 1)]),
];
/// `Mesh` geometry node record.
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh {
    pub name: String,
    pub subdivision_type: SubdivisionType,
    pub subdivision_boundary_interpolation: SubdivisionBoundaryInterpolation,
    pub subdivision_fvar_interpolation: SubdivisionFVarInterpolation,
    pub triangles: Vec<i32>, pub shader: Vec<i32>, pub smooth: Vec<bool>,
    pub subd_start_corner: Vec<i32>, pub subd_num_corners: Vec<i32>,
    pub subd_shader: Vec<i32>, pub subd_smooth: Vec<bool>,
    pub subd_ptex_offset: Vec<i32>, pub subd_face_corners: Vec<i32>,
    pub subd_creases_edge: Vec<i32>, pub subd_creases_weight: Vec<f32>,
    pub subd_vert_creases: Vec<i32>, pub subd_vert_creases_weight: Vec<f32>,
    pub subd_adaptive_space: SubdivisionAdaptiveSpace,
    pub subd_dicing_rate: f32, pub subd_max_level: i32,
    pub subd_objecttoworld: [f32; 16],
    pub positions: Vec<Float3>,
    pub face_offset: usize, pub corner_offset: usize,
    pub num_subd_added_verts: usize, pub num_subd_faces: usize,
    pub motion_steps: usize, pub use_motion_blur: bool,
    pub transform_applied: bool,
}
impl Default for Mesh {
    fn default() -> Self {
        let mut tfm = [0.0f32; 16];
        tfm[0] = 1.0; tfm[5] = 1.0; tfm[10] = 1.0; tfm[15] = 1.0;
        Self { name: String::new(), subdivision_type: SubdivisionType::None,
            subdivision_boundary_interpolation:
                SubdivisionBoundaryInterpolation::None,
            subdivision_fvar_interpolation:
                SubdivisionFVarInterpolation::LinearNone,
            triangles: Vec::new(), shader: Vec::new(), smooth: Vec::new(),
            subd_start_corner: Vec::new(), subd_num_corners: Vec::new(),
            subd_shader: Vec::new(), subd_smooth: Vec::new(),
            subd_ptex_offset: Vec::new(), subd_face_corners: Vec::new(),
            subd_creases_edge: Vec::new(), subd_creases_weight: Vec::new(),
            subd_vert_creases: Vec::new(),
            subd_vert_creases_weight: Vec::new(),
            subd_adaptive_space: SubdivisionAdaptiveSpace::Pixel,
            subd_dicing_rate: 1.0, subd_max_level: 1,
            subd_objecttoworld: tfm, positions: Vec::new(),
            face_offset: 0, corner_offset: 0, num_subd_added_verts: 0,
            num_subd_faces: 0, motion_steps: 1, use_motion_blur: false,
            transform_applied: false }
    }
}
impl Mesh {
    pub fn new() -> Self { Self::default() }
    pub fn node_type_name(&self) -> &'static str { MESH_NODE_TYPE }
    pub fn num_verts(&self) -> usize { self.positions.len() }
    pub fn num_triangles(&self) -> usize { self.triangles.len() / 3 }
    pub fn get_triangle(&self, i: usize) -> Triangle {
        Triangle { v: [self.triangles[i*3], self.triangles[i*3+1],
                       self.triangles[i*3+2]] }
    }
    pub fn get_subd_crease(&self, i: usize) -> SubdEdgeCrease {
        SubdEdgeCrease { v: [self.subd_creases_edge[i*2],
                             self.subd_creases_edge[i*2+1]],
                         crease: self.subd_creases_weight[i] }
    }
    pub fn need_tessellation(&self) -> bool {
        self.subdivision_type != SubdivisionType::None
            && self.num_subd_faces > 0
    }
    pub fn get_num_subd_faces(&self) -> usize { self.num_subd_faces }
    pub fn set_num_subd_faces(&mut self, n: usize) { self.num_subd_faces = n; }
    pub fn get_num_subd_base_verts(&self) -> usize {
        self.num_verts().saturating_sub(self.num_subd_added_verts) }
    pub fn has_motion_blur(&self) -> bool {
        self.use_motion_blur && self.motion_steps > 1 }
    pub fn primitive_type(&self) -> u32 {
        if self.has_motion_blur() {
            PRIMITIVE_TRIANGLE | PRIMITIVE_MOTION
        } else { PRIMITIVE_TRIANGLE }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn triangle_and_defaults() {
        let mut m = Mesh::new();
        m.positions = vec![Float3::new(0.0,0.0,0.0), Float3::new(1.0,0.0,0.0),
                           Float3::new(0.0,1.0,0.0)];
        m.triangles = vec![0, 1, 2];
        assert_eq!(m.num_triangles(), 1);
        assert_eq!(m.get_triangle(0).area(&m.positions), 0.5);
        assert_eq!(m.subd_max_level, 1);
        assert_eq!(SubdFace { num_corners: 5, ..Default::default() }
            .num_ptex_faces(), 5);
    }
}
