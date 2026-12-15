//! Rust mirror of upstream `intern/cycles/scene/mesh_displace.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/mesh_displace.cpp";
pub const ORIGINAL_LINES: u32 = 458;
pub const STATUS: &str = "written-partial: device shader-eval replaced by caller-supplied displaced positions";

//! Mesh displacement: shader input/output records and normal
//! recomputation after displacement.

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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShaderFacts {
    pub has_displacement: bool, pub displacement_method_true: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub name: String, pub positions: Vec<Float3>,
    pub motion_steps: Vec<Vec<Float3>>,
    pub triangles: Vec<i32>, pub shader: Vec<i32>,
    pub used_shaders: Vec<ShaderFacts>, pub prim_offset: i32,
    pub vertex_normals: Vec<Float3>, pub corner_normals: Vec<Float3>,
    pub undisplaced: Vec<Float3>, pub use_motion_blur: bool,
    pub transform_negative_scaled: bool }
impl Mesh {
    pub fn num_verts(&self) -> usize { self.positions.len() }
    pub fn num_triangles(&self) -> usize { self.triangles.len() / 3 }
    pub fn get_triangle(&self, i: usize) -> Triangle {
        Triangle { v: [self.triangles[i*3], self.triangles[i*3+1],
                       self.triangles[i*3+2]] } }
    pub fn has_true_displacement(&self) -> bool {
        self.used_shaders.iter().any(|s| s.has_displacement
            && s.displacement_method_true) }
    pub fn has_motion_blur(&self) -> bool {
        self.use_motion_blur && self.motion_steps.len() > 1 }
    pub fn add_undisplaced(&mut self) {
        if self.undisplaced.is_empty() {
            self.undisplaced = self.positions.clone(); } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShaderEvalInput {
    pub object: usize, pub prim: i32, pub u: f32, pub v: f32 }
/// One input per vertex, prim from first triangle using it.
pub fn fill_shader_input(mesh: &Mesh, object_index: usize)
    -> Vec<ShaderEvalInput> {
    let mut prim_of_vert = vec![mesh.prim_offset; mesh.num_verts()];
    for i in 0..mesh.num_triangles() {
        for v in mesh.get_triangle(i).v {
            prim_of_vert[v as usize] = mesh.prim_offset + i as i32; } }
    (0..mesh.num_verts()).map(|i| ShaderEvalInput {
        object: object_index, prim: prim_of_vert[i],
        u: 0.0, v: 0.0 }).collect()
}
/// Apply displaced positions (3 floats per vertex) from shader output.
pub fn read_shader_output(mesh: &mut Mesh, output: &[f32]) {
    for i in 0..mesh.num_verts() {
        if i * 3 + 2 < output.len() {
            mesh.positions[i] = Float3::new(output[i*3], output[i*3+1],
                                            output[i*3+2]); } }
}
pub fn compute_vertex_normals(mesh: &Mesh, verts: &[Float3],
                              tri_recompute: &[bool]) -> Vec<Float3> {
    let mut normals = vec![Float3::default(); mesh.num_verts()];
    for i in 0..mesh.num_triangles() {
        if !tri_recompute.get(i).copied().unwrap_or(true) { continue; }
        let tri = mesh.get_triangle(i);
        let (a, b, c) = (verts[tri.v[0] as usize],
            verts[tri.v[1] as usize], verts[tri.v[2] as usize]);
        let n = b.sub(a).cross(c.sub(a));
        for v in tri.v {
            normals[v as usize] = normals[v as usize].add(n); }
    }
    normals
}
pub fn store_vertex_normals(mesh: &Mesh, v_normals: &[Float3],
    tri_recompute: &[bool], flip: bool, out: &mut [Float3]) {
    let mut touched = vec![false; mesh.num_verts()];
    for i in 0..mesh.num_triangles() {
        if tri_recompute.get(i).copied().unwrap_or(true) {
            for v in mesh.get_triangle(i).v {
                touched[v as usize] = true; } } }
    for i in 0..mesh.num_verts().min(out.len()) {
        if touched[i] {
            let n = v_normals[i].normalized();
            out[i] = if flip { n.scale(-1.0) } else { n };
        }
    }
}
pub fn apply_corner_normal_delta(mesh: &Mesh, verts: &[Float3],
    post_v_normals: &[Float3], pre_v_normals: &[Float3],
    tri_recompute: &[bool], flip: bool, corner_normals: &mut [Float3]) {
    let _ = verts;
    for i in 0..mesh.num_triangles() {
        if !tri_recompute.get(i).copied().unwrap_or(true) { continue; }
        let tri = mesh.get_triangle(i);
        for (j, v) in tri.v.iter().enumerate() {
            let vert = *v as usize;
            let post = post_v_normals[vert].normalized();
            let delta = post.sub(pre_v_normals[vert]);
            let idx = i * 3 + j;
            if idx < corner_normals.len() {
                let n = corner_normals[idx].add(delta).normalized();
                corner_normals[idx] = if flip { n.scale(-1.0) } else { n };
            }
        }
    }
}
pub fn save_pre_displacement_normals(mesh: &Mesh)
    -> (Vec<Float3>, Vec<Vec<Float3>>) {
    let all = vec![true; mesh.num_triangles()];
    let flip = mesh.transform_negative_scaled;
    let compute = |verts: &[Float3]| -> Vec<Float3> {
        compute_vertex_normals(mesh, verts, &all).iter()
            .map(|n| { let n = n.normalized();
                       if flip { n.scale(-1.0) } else { n } })
            .collect() };
    let pre = compute(&mesh.positions);
    let mut motion = Vec::new();
    if mesh.has_motion_blur() && !mesh.corner_normals.is_empty() {
        for step in mesh.motion_steps.iter().skip(1) {
            motion.push(compute(step)); } }
    (pre, motion)
}
pub fn recompute_displaced_corner_normals(mesh: &mut Mesh,
    v_normals: &[Float3], pre: &[Float3],
    tri_recompute: &[bool], flip: bool) {
    let positions = mesh.positions.clone();
    let mut corners = std::mem::take(&mut mesh.corner_normals);
    apply_corner_normal_delta(mesh, &positions, v_normals, pre,
                              tri_recompute, flip, &mut corners);
    mesh.corner_normals = corners;
}
pub fn recompute_displaced_vertex_normals(mesh: &mut Mesh,
    v_normals: &[Float3], tri_recompute: &[bool], flip: bool) {
    if mesh.vertex_normals.len() < mesh.num_verts() {
        mesh.vertex_normals.resize(mesh.num_verts(), Float3::default()); }
    let mut out = std::mem::take(&mut mesh.vertex_normals);
    store_vertex_normals(mesh, v_normals, tri_recompute, flip, &mut out);
    mesh.vertex_normals = out;
}
/// `GeometryManager::displace` over caller-supplied displaced output.
pub fn displace(mesh: &mut Mesh, displaced_output: Option<&[f32]>) -> bool {
    if !mesh.has_true_displacement() { return false; }
    if mesh.num_triangles() == 0 { return false; }
    let has_corner_normals = !mesh.corner_normals.is_empty();
    let mut need_recompute = false;
    let mut need_recompute_all = false;
    let (pre, _pre_motion) = if has_corner_normals {
        need_recompute = true;
        need_recompute_all = true;
        save_pre_displacement_normals(mesh)
    } else { (Vec::new(), Vec::new()) };
    mesh.add_undisplaced();
    let Some(output) = displaced_output else { return false };
    read_shader_output(mesh, output);
    if mesh.used_shaders.iter().any(|s| s.has_displacement
        && s.displacement_method_true) {
        need_recompute = true;
    }
    if need_recompute {
        let flip = mesh.transform_negative_scaled;
        let tri_recompute: Vec<bool> = if need_recompute_all {
            vec![true; mesh.num_triangles()]
        } else {
            (0..mesh.num_triangles()).map(|i| {
                let idx = mesh.shader.get(i).copied().unwrap_or(0);
                mesh.used_shaders.get(idx.max(0) as usize)
                    .map(|s| s.has_displacement
                         && s.displacement_method_true)
                    .unwrap_or(false) }).collect()
        };
        let positions = mesh.positions.clone();
        let v_normals = compute_vertex_normals(mesh, &positions,
                                               &tri_recompute);
        if has_corner_normals {
            recompute_displaced_corner_normals(mesh, &v_normals, &pre,
                                               &tri_recompute, flip);
        } else {
            recompute_displaced_vertex_normals(mesh, &v_normals,
                                               &tri_recompute, flip);
        }
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn displace_recomputes_normals() {
        let mut mesh = Mesh { positions: vec![
                Float3::new(0.0,0.0,0.0), Float3::new(1.0,0.0,0.0),
                Float3::new(0.0,1.0,0.0)],
            triangles: vec![0, 1, 2], shader: vec![0],
            used_shaders: vec![ShaderFacts { has_displacement: true,
                displacement_method_true: true }],
            ..Default::default() };
        let inputs = fill_shader_input(&mesh, 2);
        assert_eq!(inputs.len(), 3);
        assert!(displace(&mut mesh,
            Some(&[0.0,0.0,1.0, 1.0,0.0,1.0, 0.0,1.0,1.0])));
        assert_eq!(mesh.undisplaced[0].z, 0.0);
        assert!((mesh.vertex_normals[0].z - 1.0).abs() < 1e-6);
        let mut no_shader = Mesh::default();
        assert!(!displace(&mut no_shader, Some(&[])));
    }
}
