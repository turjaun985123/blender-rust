//! Rust mirror of upstream `intern/cycles/scene/mesh.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/mesh.cpp";
pub const ORIGINAL_LINES: u32 = 939;
pub const STATUS: &str = "written-partial: MikkTSpace tangents replaced by UV-gradient tangent estimate; subdivision tessellation is parameter record only";

//! Mesh implementation: resize/clear, bounds, transform, packing,
//! generated coordinates, normals and tangents.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z,
                  self.x*o.y-self.y*o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l > 0.0 { self.scale(1.0/l) } else { self } }
    pub fn lerp(self, o: Self, t: f32) -> Self {
        self.scale(1.0-t).add(o.scale(t)) }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl Default for BoundBox { fn default() -> Self { Self::empty() } }
impl BoundBox {
    pub fn empty() -> Self {
        Self { min: Float3::new(f32::MAX, f32::MAX, f32::MAX),
               max: Float3::new(f32::MIN, f32::MIN, f32::MIN) } }
    pub fn valid(&self) -> bool {
        self.min.is_finite() && self.max.is_finite()
            && self.min.x <= self.max.x }
    pub fn grow_point(&mut self, p: Float3) {
        self.min = Float3::new(self.min.x.min(p.x), self.min.y.min(p.y),
                               self.min.z.min(p.z));
        self.max = Float3::new(self.max.x.max(p.x), self.max.y.max(p.y),
                               self.max.z.max(p.z)); }
    pub fn grow_safe(&mut self, p: Float3) {
        if p.is_finite() { self.grow_point(p); } }
    pub fn size(&self) -> Float3 {
        if self.valid() { self.max.sub(self.min) }
        else { Float3::default() } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub cols: [Float3; 3], pub trans: Float3 }
impl Default for Transform {
    fn default() -> Self {
        Self { cols: [Float3::new(1.0,0.0,0.0), Float3::new(0.0,1.0,0.0),
                      Float3::new(0.0,0.0,1.0)], trans: Float3::default() } } }
impl Transform {
    pub fn point(&self, p: Float3) -> Float3 {
        self.cols[0].scale(p.x).add(self.cols[1].scale(p.y))
            .add(self.cols[2].scale(p.z)).add(self.trans) }
    pub fn direction(&self, d: Float3) -> Float3 {
        self.cols[0].scale(d.x).add(self.cols[1].scale(d.y))
            .add(self.cols[2].scale(d.z)) }
    pub fn determinant(&self) -> f32 {
        self.cols[0].cross(self.cols[1]).dot(self.cols[2]) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Triangle { pub v: [i32; 3] }
impl Triangle {
    pub fn bounds_grow(&self, verts: &[Float3], bounds: &mut BoundBox) {
        for i in self.v { bounds.grow_point(verts[i as usize]); } }
    pub fn compute_normal(&self, verts: &[Float3]) -> Float3 {
        let (a, b, c) = (verts[self.v[0] as usize],
            verts[self.v[1] as usize], verts[self.v[2] as usize]);
        b.sub(a).cross(c.sub(a)).normalized() }
    pub fn valid(&self, verts: &[Float3]) -> bool {
        let (a, b, c) = (verts[self.v[0] as usize],
            verts[self.v[1] as usize], verts[self.v[2] as usize]);
        b.sub(a).cross(c.sub(a)).len() > 0.0 }
    pub fn area(&self, verts: &[Float3]) -> f32 {
        let (a, b, c) = (verts[self.v[0] as usize],
            verts[self.v[1] as usize], verts[self.v[2] as usize]);
        0.5 * b.sub(a).cross(c.sub(a)).len() }
    pub fn verts_for_step(&self, steps: &[Vec<Float3>], step: usize)
        -> [Float3; 3] {
        [steps[step][self.v[0] as usize],
         steps[step][self.v[1] as usize],
         steps[step][self.v[2] as usize]] }
    pub fn motion_verts(&self, steps: &[Vec<Float3>], time: f32)
        -> [Float3; 3] {
        if steps.len() < 2 { return self.verts_for_step(steps, 0); }
        let max_step = (steps.len() - 1) as f32;
        let step = ((time * max_step) as usize).min(steps.len() - 2);
        let t = time * max_step - step as f32;
        let a = self.verts_for_step(steps, step);
        let b = self.verts_for_step(steps, step + 1);
        [a[0].lerp(b[0], t), a[1].lerp(b[1], t), a[2].lerp(b[2], t)]
    }
}

use std::collections::HashSet;
pub const PRIMITIVE_TRIANGLE: u32 = 1 << 0;
pub const PRIMITIVE_MOTION: u32 = 1 << 7;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubdFace {
    pub start_corner: i32, pub num_corners: i32, pub shader: i32,
    pub smooth: bool, pub ptex_offset: i32 }
impl SubdFace {
    pub fn is_quad(&self) -> bool { self.num_corners == 4 }
    pub fn num_ptex_faces(&self) -> i32 {
        if self.num_corners == 4 { 1 } else { self.num_corners } }
    pub fn normal(&self, mesh: &Mesh) -> Float3 {
        let c = &mesh.subd_face_corners;
        let s = self.start_corner as usize;
        if self.num_corners < 3 || s + 2 >= c.len() {
            return Float3::default(); }
        let (a, b, d) = (mesh.positions[c[s] as usize],
            mesh.positions[c[s+1] as usize],
            mesh.positions[c[s+2] as usize]);
        b.sub(a).cross(d.sub(a)).normalized()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh {
    pub name: String, pub positions: Vec<Float3>,
    pub motion_steps: Vec<Vec<Float3>>,
    pub vertex_normals: Vec<Float3>, pub corner_normals: Vec<Float3>,
    pub triangles: Vec<i32>, pub shader: Vec<i32>, pub smooth: Vec<bool>,
    pub subdivision_type: i32,
    pub subd_start_corner: Vec<i32>, pub subd_num_corners: Vec<i32>,
    pub subd_shader: Vec<i32>, pub subd_smooth: Vec<bool>,
    pub subd_ptex_offset: Vec<i32>, pub subd_face_corners: Vec<i32>,
    pub subd_creases_edge: Vec<i32>, pub subd_creases_weight: Vec<f32>,
    pub subd_vert_creases: Vec<i32>, pub subd_vert_creases_weight: Vec<f32>,
    pub subd_dicing_rate: f32, pub subd_max_level: i32,
    pub bounds: BoundBox, pub face_offset: usize, pub corner_offset: usize,
    pub prim_offset: i32, pub use_motion_blur: bool,
    pub transform_applied: bool, pub transform_negative_scaled: bool,
    pub generated: Vec<Float3>, pub undisplaced: Vec<Float3>,
    pub tangents: Vec<Float3>, pub tangent_signs: Vec<f32>,
    pub uv: Vec<Float2>, pub uv_per_corner: bool,
    pub uv_tiles: HashSet<i32>, pub used_shader_kernel_ids: Vec<i32>,
    pub num_subd_faces: usize, pub num_subd_added_verts: usize,
}
impl Default for Mesh {
    fn default() -> Self {
        Self { name: String::new(), positions: Vec::new(),
            motion_steps: Vec::new(), vertex_normals: Vec::new(),
            corner_normals: Vec::new(), triangles: Vec::new(),
            shader: Vec::new(), smooth: Vec::new(), subdivision_type: 0,
            subd_start_corner: Vec::new(), subd_num_corners: Vec::new(),
            subd_shader: Vec::new(), subd_smooth: Vec::new(),
            subd_ptex_offset: Vec::new(), subd_face_corners: Vec::new(),
            subd_creases_edge: Vec::new(), subd_creases_weight: Vec::new(),
            subd_vert_creases: Vec::new(),
            subd_vert_creases_weight: Vec::new(),
            subd_dicing_rate: 1.0, subd_max_level: 1,
            bounds: BoundBox::empty(), face_offset: 0, corner_offset: 0,
            prim_offset: 0, use_motion_blur: false,
            transform_applied: false, transform_negative_scaled: false,
            generated: Vec::new(), undisplaced: Vec::new(),
            tangents: Vec::new(), tangent_signs: Vec::new(),
            uv: Vec::new(), uv_per_corner: false, uv_tiles: HashSet::new(),
            used_shader_kernel_ids: Vec::new(), num_subd_faces: 0,
            num_subd_added_verts: 0 } } }
impl Mesh {
    pub fn new() -> Self { Self::default() }
    pub fn add_builtin_attributes(&mut self) {
        if self.motion_steps.is_empty() && !self.positions.is_empty() {
            self.motion_steps.push(self.positions.clone()); } }
    pub fn num_verts(&self) -> usize { self.positions.len() }
    pub fn num_triangles(&self) -> usize { self.triangles.len() / 3 }
    pub fn get_triangle(&self, i: usize) -> Triangle {
        Triangle { v: [self.triangles[i*3], self.triangles[i*3+1],
                       self.triangles[i*3+2]] } }
    pub fn need_tessellation(&self) -> bool {
        self.subdivision_type != 0 && self.num_subd_faces > 0 }
    pub fn resize_mesh(&mut self, num_verts: usize, num_tris: usize) {
        self.positions.resize(num_verts, Float3::default());
        self.triangles.resize(num_tris * 3, 0);
        self.shader.resize(num_tris, 0);
        self.smooth.resize(num_tris, false);
        self.motion_steps = vec![self.positions.clone()];
    }
    pub fn resize_subd_faces(&mut self, num_faces: usize,
                             num_corners: usize) {
        self.subd_start_corner.resize(num_faces, 0);
        self.subd_num_corners.resize(num_faces, 0);
        self.subd_shader.resize(num_faces, 0);
        self.subd_smooth.resize(num_faces, false);
        self.subd_ptex_offset.resize(num_faces, 0);
        self.subd_face_corners.resize(num_corners, 0);
        self.num_subd_faces = num_faces;
    }
    pub fn reserve_subd_creases(&mut self, num_creases: usize) {
        self.subd_creases_edge.reserve(num_creases * 2);
        self.subd_creases_weight.reserve(num_creases);
    }
    pub fn clear_non_sockets(&mut self) {
        self.vertex_normals.clear(); self.corner_normals.clear();
        self.generated.clear(); self.undisplaced.clear();
        self.tangents.clear(); self.tangent_signs.clear();
    }
    pub fn clear(&mut self, preserve_shaders: bool) {
        self.triangles.clear(); self.shader.clear(); self.smooth.clear();
        self.subd_start_corner.clear(); self.subd_num_corners.clear();
        self.subd_shader.clear(); self.subd_smooth.clear();
        self.subd_ptex_offset.clear(); self.subd_face_corners.clear();
        self.subd_creases_edge.clear(); self.subd_creases_weight.clear();
        self.positions.clear(); self.motion_steps.clear();
        self.num_subd_faces = 0;
        if !preserve_shaders { self.used_shader_kernel_ids.clear(); }
        self.clear_non_sockets();
        self.add_builtin_attributes();
    }
    pub fn get_subd_face(&self, index: usize) -> SubdFace {
        SubdFace { start_corner: self.subd_start_corner[index],
            num_corners: self.subd_num_corners[index],
            shader: self.subd_shader[index],
            smooth: self.subd_smooth[index],
            ptex_offset: self.subd_ptex_offset[index] } }
    pub fn add_edge_crease(&mut self, v0: i32, v1: i32, weight: f32) {
        self.subd_creases_edge.push(v0);
        self.subd_creases_edge.push(v1);
        self.subd_creases_weight.push(weight);
    }
    pub fn add_vertex_crease(&mut self, v: i32, weight: f32) {
        self.subd_vert_creases.push(v);
        self.subd_vert_creases_weight.push(weight);
    }
    pub fn copy_center_to_motion_step(&mut self, motion_step: usize) {
        let attr_step = motion_step + 1;
        if attr_step < self.motion_steps.len() {
            self.motion_steps[attr_step] = self.positions.clone(); } }
    pub fn get_uv_tiles(&self, tiles: &mut HashSet<i32>) {
        tiles.extend(self.uv_tiles.iter().copied());
        for uv in &self.uv {
            let u = uv.x.floor() as i32;
            let v = uv.y.floor() as i32;
            if u >= 0 && v >= 0 { tiles.insert(1001 + u + v * 10); }
        }
    }
    pub fn compute_bounds(&mut self) {
        let mut bnds = BoundBox::empty();
        for p in &self.positions { bnds.grow_point(*p); }
        if self.use_motion_blur {
            for step in self.motion_steps.iter().skip(1) {
                for p in step { bnds.grow_point(*p); } } }
        if !bnds.valid() {
            bnds = BoundBox::empty();
            for p in &self.positions { bnds.grow_safe(*p); }
            if self.use_motion_blur {
                for step in self.motion_steps.iter().skip(1) {
                    for p in step { bnds.grow_safe(*p); } } }
        }
        if !bnds.valid() { bnds.grow_point(Float3::default()); }
        self.bounds = bnds;
    }
    pub fn apply_transform(&mut self, tfm: &Transform,
                           apply_to_motion: bool) {
        for p in self.positions.iter_mut() { *p = tfm.point(*p); }
        for n in self.vertex_normals.iter_mut()
            .chain(self.corner_normals.iter_mut()) {
            *n = tfm.direction(*n).normalized(); }
        if tfm.determinant() < 0.0 {
            self.transform_negative_scaled =
                !self.transform_negative_scaled; }
        if apply_to_motion {
            for step in self.motion_steps.iter_mut().skip(1) {
                for p in step.iter_mut() { *p = tfm.point(*p); } } }
        self.transform_applied = true;
    }
    pub fn add_vertex_normals(&mut self) {
        let mut normals = vec![Float3::default(); self.num_verts()];
        for i in 0..self.num_triangles() {
            let tri = self.get_triangle(i);
            let (a, b, c) = (self.positions[tri.v[0] as usize],
                self.positions[tri.v[1] as usize],
                self.positions[tri.v[2] as usize]);
            let n = b.sub(a).cross(c.sub(a));
            for v in tri.v {
                normals[v as usize] = normals[v as usize].add(n); }
        }
        self.vertex_normals =
            normals.iter().map(|n| n.normalized()).collect();
    }
    pub fn add_undisplaced(&mut self) {
        if self.undisplaced.is_empty() {
            self.undisplaced = self.positions.clone(); } }
    /// Generated coordinates: position normalized into bounds [0,1].
    pub fn update_generated(&mut self) {
        self.compute_bounds();
        let size = self.bounds.size();
        self.generated = self.positions.iter().map(|p| Float3::new(
            if size.x > 0.0 { (p.x - self.bounds.min.x) / size.x }
                else { 0.0 },
            if size.y > 0.0 { (p.y - self.bounds.min.y) / size.y }
                else { 0.0 },
            if size.z > 0.0 { (p.z - self.bounds.min.z) / size.z }
                else { 0.0 })).collect();
    }
    /// Tangent estimate from UV gradients (MikkTSpace stand-in).
    pub fn update_tangents(&mut self, undisplaced: bool) {
        let positions = if undisplaced && !self.undisplaced.is_empty() {
            self.undisplaced.clone() } else { self.positions.clone() };
        let num_corners = self.num_triangles() * 3;
        self.tangents = vec![Float3::new(1.0, 0.0, 0.0); num_corners];
        self.tangent_signs = vec![1.0; num_corners];
        for i in 0..self.num_triangles() {
            let tri = self.get_triangle(i);
            let uv_of = |corner: usize, vert: i32| -> Float2 {
                let idx = if self.uv_per_corner { corner }
                          else { vert as usize };
                self.uv.get(idx).copied().unwrap_or_default() };
            let (p0, p1, p2) = (positions[tri.v[0] as usize],
                positions[tri.v[1] as usize], positions[tri.v[2] as usize]);
            let (uv0, uv1, uv2) = (uv_of(i*3, tri.v[0]),
                uv_of(i*3+1, tri.v[1]), uv_of(i*3+2, tri.v[2]));
            let e1 = p1.sub(p0); let e2 = p2.sub(p0);
            let du1 = uv1.x - uv0.x; let dv1 = uv1.y - uv0.y;
            let du2 = uv2.x - uv0.x; let dv2 = uv2.y - uv0.y;
            let det = du1 * dv2 - du2 * dv1;
            if det.abs() < 1e-12 { continue; }
            let tangent = e1.scale(dv2).sub(e2.scale(dv1))
                .scale(1.0 / det).normalized();
            let normal = e1.cross(e2).normalized();
            let bitangent = e2.scale(du1).sub(e1.scale(du2))
                .scale(1.0 / det);
            let sign = if normal.cross(tangent).dot(bitangent) < 0.0 {
                -1.0 } else { 1.0 };
            for j in 0..3 {
                self.tangents[i*3+j] = tangent;
                self.tangent_signs[i*3+j] = sign;
            }
        }
    }
    pub fn pack_shaders(&self, default_shader_id: i32) -> Vec<i32> {
        (0..self.num_triangles()).map(|i| {
            let idx = self.shader.get(i).copied().unwrap_or(0);
            self.used_shader_kernel_ids.get(idx.max(0) as usize)
                .copied().unwrap_or(default_shader_id) }).collect() }
    pub fn pack_triangles(&self) -> Vec<[i32; 3]> {
        (0..self.num_triangles())
            .map(|i| self.get_triangle(i).v).collect() }
    pub fn has_motion_blur(&self) -> bool {
        self.use_motion_blur && self.motion_steps.len() > 1 }
    pub fn primitive_type(&self) -> u32 {
        if self.has_motion_blur() {
            PRIMITIVE_TRIANGLE | PRIMITIVE_MOTION
        } else { PRIMITIVE_TRIANGLE } }
}
/// Spherical UV fallback used by the tangent wrapper.
pub fn map_to_sphere(p: Float3) -> Float2 {
    let n = p.normalized();
    Float2 { x: 0.5 + n.z.atan2(n.x) / (2.0 * std::f32::consts::PI),
             y: 0.5 - n.y.clamp(-1.0, 1.0).asin() / std::f32::consts::PI } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn mesh_ops() {
        let mut m = Mesh::new();
        m.resize_mesh(3, 1);
        m.positions = vec![Float3::new(0.0,0.0,0.0),
            Float3::new(1.0,0.0,0.0), Float3::new(0.0,1.0,0.0)];
        m.triangles = vec![0, 1, 2];
        m.uv = vec![Float2{x:0.0,y:0.0}, Float2{x:1.0,y:0.0},
                    Float2{x:0.0,y:1.0}];
        m.add_vertex_normals();
        assert!((m.vertex_normals[0].z - 1.0).abs() < 1e-6);
        m.update_generated();
        assert_eq!(m.generated[1].x, 1.0);
        m.update_tangents(false);
        assert!((m.tangents[0].x - 1.0).abs() < 1e-6);
        assert_eq!(m.pack_triangles(), vec![[0, 1, 2]]);
        m.add_edge_crease(0, 1, 0.5);
        assert_eq!(m.subd_creases_weight, vec![0.5]);
        let mut tiles = HashSet::new();
        m.get_uv_tiles(&mut tiles);
        assert!(tiles.contains(&1001));
    }
}
