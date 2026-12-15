//! BlenderFileLoader.cpp: import evaluated meshes as indexed face sets
//! in camera space, clipped to the near/far planes, with degenerate
//! triangle repair. Blender DNA/depsgraph types are stand-ins; the
//! filtering, clipping, normal, material and repair logic is upstream's.
pub const ORIGINAL_PATH: &str =
    "source/blender/freestyle/intern/blender_interface/BlenderFileLoader.cpp";
pub const ORIGINAL_LINES: u32 = 830;
pub const STATUS: &str = "written";
pub const CLIPPED_BY_NEAR: i32 = -1;
pub const NOT_CLIPPED: i32 = 0;
pub const CLIPPED_BY_FAR: i32 = 1;
pub mod face_edge_mark {
    pub const FACE_MARK: u32 = 1 << 0;
    pub const EDGE_MARK_V1V2: u32 = 1 << 1;
    pub const EDGE_MARK_V2V3: u32 = 1 << 2;
    pub const EDGE_MARK_V3V1: u32 = 1 << 3;
}
pub type Vec3f = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];
fn sub(a: Vec3f, b: Vec3f) -> Vec3f { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: Vec3f, b: Vec3f) -> Vec3f {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalize(mut v: Vec3f) -> Vec3f {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 { for c in &mut v { *c /= len; } }
    v
}
/// normal_tri_v3: normalized cross(b-a, c-a).
pub fn normal_tri(a: Vec3f, b: Vec3f, c: Vec3f) -> Vec3f {
    normalize(cross(sub(b, a), sub(c, a)))
}
/// mul_m4_v3 (column-major matrix, perspective divide).
pub fn mul_m4_v3(m: &Mat4, v: Vec3f) -> Vec3f {
    let r = [m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0],
             m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1],
             m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2]];
    let w = m[0][3] * v[0] + m[1][3] * v[1] + m[2][3] * v[2] + m[3][3];
    if w != 0.0 && w != 1.0 { [r[0] / w, r[1] / w, r[2] / w] } else { r }
}
/// mul_mat3_m4_v3: upper 3x3 only.
pub fn mul_mat3_m4_v3(m: &Mat4, v: Vec3f) -> Vec3f {
    [m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
     m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
     m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2]]
}
pub fn mul_m4_m4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for col in 0..4 { for row in 0..4 {
        r[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
    } }
    r
}
pub fn transpose_m4(m: &Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 { r[i][j] = m[j][i]; } }
    r
}
/// General 4x4 inverse (adjugate); identity when singular.
pub fn invert_m4(m: &Mat4) -> Mat4 {
    let a = |r: usize, c: usize| m[c][r] as f64;
    let mut inv = [[0.0f64; 4]; 4];
    inv[0][0] = a(1,1)*a(2,2)*a(3,3) - a(1,1)*a(2,3)*a(3,2) - a(2,1)*a(1,2)*a(3,3)
        + a(2,1)*a(1,3)*a(3,2) + a(3,1)*a(1,2)*a(2,3) - a(3,1)*a(1,3)*a(2,2);
    inv[1][0] = -a(1,0)*a(2,2)*a(3,3) + a(1,0)*a(2,3)*a(3,2) + a(2,0)*a(1,2)*a(3,3)
        - a(2,0)*a(1,3)*a(3,2) - a(3,0)*a(1,2)*a(2,3) + a(3,0)*a(1,3)*a(2,2);
    inv[2][0] = a(1,0)*a(2,1)*a(3,3) - a(1,0)*a(2,3)*a(3,1) - a(2,0)*a(1,1)*a(3,3)
        + a(2,0)*a(1,3)*a(3,1) + a(3,0)*a(1,1)*a(2,3) - a(3,0)*a(1,3)*a(2,1);
    inv[3][0] = -a(1,0)*a(2,1)*a(3,2) + a(1,0)*a(2,2)*a(3,1) + a(2,0)*a(1,1)*a(3,2)
        - a(2,0)*a(1,2)*a(3,1) - a(3,0)*a(1,1)*a(2,2) + a(3,0)*a(1,2)*a(2,1);
    let det = a(0,0)*inv[0][0] + a(0,1)*inv[1][0] + a(0,2)*inv[2][0] + a(0,3)*inv[3][0];
    if det == 0.0 {
        let mut id = [[0.0; 4]; 4];
        for i in 0..4 { id[i][i] = 1.0; }
        return id;
    }
    inv[0][1] = -a(0,1)*a(2,2)*a(3,3) + a(0,1)*a(2,3)*a(3,2) + a(2,1)*a(0,2)*a(3,3)
        - a(2,1)*a(0,3)*a(3,2) - a(3,1)*a(0,2)*a(2,3) + a(3,1)*a(0,3)*a(2,2);
    inv[1][1] = a(0,0)*a(2,2)*a(3,3) - a(0,0)*a(2,3)*a(3,2) - a(2,0)*a(0,2)*a(3,3)
        + a(2,0)*a(0,3)*a(3,2) + a(3,0)*a(0,2)*a(2,3) - a(3,0)*a(0,3)*a(2,2);
    inv[2][1] = -a(0,0)*a(2,1)*a(3,3) + a(0,0)*a(2,3)*a(3,1) + a(2,0)*a(0,1)*a(3,3)
        - a(2,0)*a(0,3)*a(3,1) - a(3,0)*a(0,1)*a(2,3) + a(3,0)*a(0,3)*a(2,1);
    inv[3][1] = a(0,0)*a(2,1)*a(3,2) - a(0,0)*a(2,2)*a(3,1) - a(2,0)*a(0,1)*a(3,2)
        + a(2,0)*a(0,2)*a(3,1) + a(3,0)*a(0,1)*a(2,2) - a(3,0)*a(0,2)*a(2,1);
    inv[0][2] = a(0,1)*a(1,2)*a(3,3) - a(0,1)*a(1,3)*a(3,2) - a(1,1)*a(0,2)*a(3,3)
        + a(1,1)*a(0,3)*a(3,2) + a(3,1)*a(0,2)*a(1,3) - a(3,1)*a(0,3)*a(1,2);
    inv[1][2] = -a(0,0)*a(1,2)*a(3,3) + a(0,0)*a(1,3)*a(3,2) + a(1,0)*a(0,2)*a(3,3)
        - a(1,0)*a(0,3)*a(3,2) - a(3,0)*a(0,2)*a(1,3) + a(3,0)*a(0,3)*a(1,2);
    inv[2][2] = a(0,0)*a(1,1)*a(3,3) - a(0,0)*a(1,3)*a(3,1) - a(1,0)*a(0,1)*a(3,3)
        + a(1,0)*a(0,3)*a(3,1) + a(3,0)*a(0,1)*a(1,3) - a(3,0)*a(0,3)*a(1,1);
    inv[3][2] = -a(0,0)*a(1,1)*a(3,2) + a(0,0)*a(1,2)*a(3,1) + a(1,0)*a(0,1)*a(3,2)
        - a(1,0)*a(0,2)*a(3,1) - a(3,0)*a(0,1)*a(1,2) + a(3,0)*a(0,2)*a(1,1);
    inv[0][3] = -a(0,1)*a(1,2)*a(2,3) + a(0,1)*a(1,3)*a(2,2) + a(1,1)*a(0,2)*a(2,3)
        - a(1,1)*a(0,3)*a(2,2) - a(2,1)*a(0,2)*a(1,3) + a(2,1)*a(0,3)*a(1,2);
    inv[1][3] = a(0,0)*a(1,2)*a(2,3) - a(0,0)*a(1,3)*a(2,2) - a(1,0)*a(0,2)*a(2,3)
        + a(1,0)*a(0,3)*a(2,2) + a(2,0)*a(0,2)*a(1,3) - a(2,0)*a(0,3)*a(1,2);
    inv[2][3] = -a(0,0)*a(1,1)*a(2,3) + a(0,0)*a(1,3)*a(2,1) + a(1,0)*a(0,1)*a(2,3)
        - a(1,0)*a(0,3)*a(2,1) - a(2,0)*a(0,1)*a(1,3) + a(2,0)*a(0,3)*a(1,1);
    inv[3][3] = a(0,0)*a(1,1)*a(2,2) - a(0,0)*a(1,2)*a(2,1) - a(1,0)*a(0,1)*a(2,2)
        + a(1,0)*a(0,2)*a(2,1) + a(2,0)*a(0,1)*a(1,2) - a(2,0)*a(0,2)*a(1,1);
    let mut r = [[0.0; 4]; 4];
    for row in 0..4 { for col in 0..4 { r[col][row] = (inv[row][col] / det) as f32; } }
    r
}
/// FrsMaterial stand-in filled from a Blender material.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrsMaterial {
    pub line: [f32; 4],
    pub diffuse: [f32; 4],
    pub specular: [f32; 4],
    pub shininess: f32,
    pub priority: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Material {
    pub line_col: [f32; 4],
    pub rgb: [f32; 3],
    pub spec_rgb: [f32; 3],
    pub line_priority: i32,
}
impl Material {
    pub fn to_frs(&self) -> FrsMaterial {
        FrsMaterial { line: self.line_col,
            diffuse: [self.rgb[0], self.rgb[1], self.rgb[2], 1.0],
            specular: [self.spec_rgb[0], self.spec_rgb[1], self.spec_rgb[2], 1.0],
            shininess: 128.0, priority: self.line_priority }
    }
}
/// Mesh stand-in with the arrays insertShapeNode reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub vert_positions: Vec<Vec3f>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub edges: Vec<[i32; 2]>,
    /// Corner-index triples.
    pub corner_tris: Vec<[i32; 3]>,
    pub corner_tri_faces: Vec<i32>,
    pub corner_normals: Vec<Vec3f>,
    pub freestyle_edge: Option<Vec<bool>>,
    pub freestyle_face: Vec<bool>,
    pub material_index: Vec<i32>,
    pub sharp_face: Vec<bool>,
}
/// Object stand-in for the depsgraph iteration in Load().
#[derive(Clone, Debug, PartialEq)]
pub struct SceneObject {
    pub name: String,
    pub library_path: String,
    pub holdout: bool,
    pub indirect_only: bool,
    pub object_holdout: bool,
    pub visible_self: bool,
    pub is_mball: bool,
    pub object_to_world: Mat4,
    pub mesh: Option<Mesh>,
    pub materials: Vec<Option<Material>>,
}
impl Default for SceneObject {
    fn default() -> Self {
        let mut id = [[0.0; 4]; 4];
        for i in 0..4 { id[i][i] = 1.0; }
        Self { name: String::new(), library_path: String::new(), holdout: false,
            indirect_only: false, object_holdout: false, visible_self: true,
            is_mball: false, object_to_world: id, mesh: None, materials: Vec::new() }
    }
}
/// IndexedFaceSet result for one object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeNode {
    pub id: i32,
    pub name: String,
    pub library_path: String,
    pub vertices: Vec<f32>,
    pub normals: Vec<f32>,
    pub materials: Vec<FrsMaterial>,
    pub shape_material: FrsMaterial,
    pub num_faces: u32,
    pub num_vertex_per_face: Vec<u32>,
    pub face_edge_marks: Vec<u32>,
    pub vertex_indices: Vec<u32>,
    pub normal_indices: Vec<u32>,
    pub material_indices: Vec<u32>,
    pub bbox_min: Vec3f,
    pub bbox_max: Vec3f,
    pub degenerate_triangles: usize,
}
#[derive(Clone, Debug, Default, PartialEq)]
struct LoaderState {
    vertices: Vec<f32>, normals: Vec<f32>, marks: Vec<u32>,
    vertex_indices: Vec<u32>, normal_indices: Vec<u32>,
    material_indices: Vec<u32>,
    current_index: u32, current_material_index: u32,
    min_bbox: Vec3f, max_bbox: Vec3f,
}
impl LoaderState {
    fn add_triangle(&mut self, v: [Vec3f; 3], n: [Vec3f; 3],
                    face_mark: bool, edge_marks: [bool; 3]) {
        if self.current_index == 0 { self.min_bbox = v[0]; self.max_bbox = v[0]; }
        for i in 0..3 {
            self.vertices.extend_from_slice(&v[i]);
            self.normals.extend_from_slice(&n[i]);
            for j in 0..3 {
                if self.min_bbox[j] > v[i][j] { self.min_bbox[j] = v[i][j]; }
                if self.max_bbox[j] < v[i][j] { self.max_bbox[j] = v[i][j]; }
            }
            self.vertex_indices.push(self.current_index);
            self.normal_indices.push(self.current_index);
            self.material_indices.push(self.current_material_index);
            self.current_index += 3;
        }
        let mut marks = 0u32;
        if face_mark { marks |= face_edge_mark::FACE_MARK; }
        if edge_marks[0] { marks |= face_edge_mark::EDGE_MARK_V1V2; }
        if edge_marks[1] { marks |= face_edge_mark::EDGE_MARK_V2V3; }
        if edge_marks[2] { marks |= face_edge_mark::EDGE_MARK_V3V1; }
        self.marks.push(marks);
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Detri { vi_a: u32, vi_b: u32, vi_p: u32, v: [f64; 3], n: u32 }
/// GeomCleaner::CleanIndexedVertexArray: dedupe exact triples; indices
/// are float offsets into the cleaned array.
pub fn clean_indexed_vertex_array(values: &[f32], indices: &[u32])
    -> (Vec<f32>, Vec<u32>) {
    let mut clean: Vec<f32> = Vec::new();
    let mut remap: Vec<u32> = Vec::with_capacity(indices.len());
    for &idx in indices {
        let tri = [values[idx as usize], values[idx as usize + 1], values[idx as usize + 2]];
        let mut found = None;
        for (i, chunk) in clean.chunks_exact(3).enumerate() {
            if chunk == tri { found = Some(i as u32 * 3); break; }
        }
        let at = found.unwrap_or_else(|| {
            clean.extend_from_slice(&tri);
            (clean.len() - 3) as u32
        });
        remap.push(at);
    }
    (clean, remap)
}
fn dist_point_segment(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let denom = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    let t = if denom > 0.0 {
        ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / denom).clamp(0.0, 1.0)
    } else { 0.0 };
    let d = [ap[0] - t * ab[0], ap[1] - t * ab[1], ap[2] - t * ab[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlenderFileLoader {
    pub num_faces_read: u32,
    pub smooth: bool,
    pub z_near: f32,
    pub z_far: f32,
    pub z_offset: f32,
    pub break_requested: bool,
}
impl BlenderFileLoader {
    pub fn new(face_smoothness_flag: bool) -> Self {
        Self { smooth: face_smoothness_flag, ..Self::default() }
    }
    pub fn set_clip_range(&mut self, clip_start: f32, clip_end: f32) {
        if clip_start < 0.0 {
            self.z_near = -0.001;
            self.z_offset = clip_start + self.z_near;
            self.z_far = -clip_end + self.z_offset;
        } else {
            self.z_near = -clip_start;
            self.z_far = -clip_end;
            self.z_offset = 0.0;
        }
    }
    /// Load(): iterate objects, skipping holdouts, invisible and metaballs;
    /// ids count only objects that produced a mesh.
    pub fn load(&mut self, objects: &[SceneObject], camera_model_matrix: &Mat4)
        -> Vec<ShapeNode> {
        let mut scene = Vec::new();
        let mut id = 0;
        for ob in objects {
            if self.break_requested { break; }
            if ob.holdout || ob.indirect_only || ob.object_holdout { continue; }
            if !ob.visible_self { continue; }
            if ob.is_mball { continue; }
            if let Some(mesh) = &ob.mesh {
                id += 1;
                if let Some(shape) = self.insert_shape_node(ob, mesh, id,
                                                            camera_model_matrix) {
                    scene.push(shape);
                }
            }
        }
        scene
    }
    /// Classify vertices against near/far; returns the fan triangle count.
    pub fn count_clipped_faces(&self, v: [Vec3f; 3]) -> (u32, [i32; 3]) {
        let mut clip = [NOT_CLIPPED; 3];
        let (mut num_clipped, mut sum) = (0, 0);
        for i in 0..3 {
            if v[i][2] > self.z_near { clip[i] = CLIPPED_BY_NEAR; num_clipped += 1; }
            else if v[i][2] < self.z_far { clip[i] = CLIPPED_BY_FAR; num_clipped += 1; }
            sum += clip[i];
        }
        let num_tris = match num_clipped {
            0 => 1,
            1 => 2,
            2 => if sum == 0 { 3 } else { 1 },
            _ => if sum == 3 || sum == -3 { 0 } else { 2 },
        };
        (num_tris, clip)
    }
    /// Intersect segment v1-v2 with plane z (ordered by z upstream).
    pub fn clip_line(v1: Vec3f, v2: Vec3f, z: f32) -> Vec3f {
        let (p, q) = if v1[2] < v2[2] { (v1, v2) } else { (v2, v1) };
        let d = [q[0] as f64 - p[0] as f64, q[1] as f64 - p[1] as f64,
                 q[2] as f64 - p[2] as f64];
        let t = (z as f64 - p[2] as f64) / d[2];
        [(p[0] as f64 + t * d[0]) as f32, (p[1] as f64 + t * d[1]) as f32, z]
    }
    /// Build the clipped polygon (2+numTris vertices) with normals/marks.
    pub fn clip_triangle(&self, v: [Vec3f; 3], n: [Vec3f; 3],
                         em: [bool; 3], clip: [i32; 3])
        -> (Vec<Vec3f>, Vec<Vec3f>, Vec<bool>) {
        let (mut coords, mut normals, mut marks) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..3 {
            let j = (i + 1) % 3;
            if clip[i] == NOT_CLIPPED {
                coords.push(v[i]); normals.push(n[i]); marks.push(em[i]);
                if clip[j] != NOT_CLIPPED {
                    let z = if clip[j] == CLIPPED_BY_NEAR { self.z_near } else { self.z_far };
                    coords.push(Self::clip_line(v[i], v[j], z));
                    normals.push(n[j]); marks.push(false);
                }
            } else if clip[i] != clip[j] {
                let z = if clip[i] == CLIPPED_BY_NEAR { self.z_near } else { self.z_far };
                coords.push(Self::clip_line(v[i], v[j], z));
                normals.push(n[i]); marks.push(em[i]);
                if clip[j] != NOT_CLIPPED {
                    let z2 = if clip[j] == CLIPPED_BY_NEAR { self.z_near } else { self.z_far };
                    coords.push(Self::clip_line(v[i], v[j], z2));
                    normals.push(n[j]); marks.push(false);
                }
            }
        }
        (coords, normals, marks)
    }
    /// 1: coincident vertices, 2: a vertex within 1e-6 of the opposite
    /// edge (squared distance < 1e-12), 0: fine.
    pub fn test_degenerate_triangle(v: [Vec3f; 3]) -> i32 {
        let eps_sq = 1.0e-6f64 * 1.0e-6;
        if v[0] == v[1] || v[1] == v[2] || v[0] == v[2] { return 1; }
        let p = |i: usize| [v[i][0] as f64, v[i][1] as f64, v[i][2] as f64];
        for (pi, ai, bi) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
            let d = dist_point_segment(p(pi), p(ai), p(bi));
            if d * d < eps_sq { return 2; }
        }
        0
    }
    fn test_edge_mark(mesh: &Mesh, fed: &[bool], tri: [i32; 3], i: usize) -> bool {
        let corner = tri[i] as usize;
        let corner_next = tri[(i + 1) % 3] as usize;
        let edge = mesh.edges[mesh.corner_edges[corner] as usize];
        if mesh.corner_verts[corner_next] != edge[0]
            && mesh.corner_verts[corner_next] != edge[1] {
            return false;
        }
        fed[mesh.corner_edges[corner] as usize]
    }
    pub fn insert_shape_node(&mut self, ob: &SceneObject, mesh: &Mesh, id: i32,
                             camera_model_matrix: &Mat4) -> Option<ShapeNode> {
        let viewmat = invert_m4(camera_model_matrix);
        let obmat = mul_m4_m4(&viewmat, &ob.object_to_world);
        let nmat = transpose_m4(&invert_m4(&obmat));
        let tri_verts = |tri: [i32; 3]| -> [Vec3f; 3] {
            let mut v = [Vec3f::default(); 3];
            for i in 0..3 {
                let pos = mesh.vert_positions[mesh.corner_verts[tri[i] as usize] as usize];
                v[i] = mul_m4_v3(&obmat, pos);
                v[i][2] += self.z_offset;
            }
            v
        };
        let mut num_faces = 0u32;
        for tri in &mesh.corner_tris {
            num_faces += self.count_clipped_faces(tri_verts(*tri)).0;
        }
        if num_faces == 0 { return None; }
        let mut ls = LoaderState::default();
        let mut mesh_materials: Vec<Option<Material>> = Vec::new();
        let mut mesh_frs_materials: Vec<FrsMaterial> = Vec::new();
        let mut shape_material = FrsMaterial::default();
        let mut tmp_mat = FrsMaterial::default();
        for (a, tri) in mesh.corner_tris.iter().enumerate() {
            let poly_i = mesh.corner_tri_faces[a] as usize;
            let mat_index = mesh.material_index.get(poly_i).copied().unwrap_or(0);
            let mat = ob.materials.get(mat_index as usize).copied().flatten();
            let v = tri_verts(*tri);
            let sharp = mesh.sharp_face.get(poly_i).copied().unwrap_or(false);
            let n = if self.smooth && !sharp {
                let mut n = [Vec3f::default(); 3];
                for i in 0..3 {
                    n[i] = normalize(mul_mat3_m4_v3(&nmat,
                        mesh.corner_normals[tri[i] as usize]));
                }
                n
            } else {
                let face_normal = normal_tri(v[2], v[1], v[0]);
                [face_normal; 3]
            };
            let (num_tris, clip) = self.count_clipped_faces(v);
            if num_tris == 0 { continue; }
            let fm = mesh.freestyle_face.get(poly_i).copied().unwrap_or(false);
            let mut em = [false; 3];
            if let Some(fed) = &mesh.freestyle_edge {
                for i in 0..3 { em[i] = Self::test_edge_mark(mesh, fed, *tri, i); }
            }
            if let Some(m) = mat { tmp_mat = m.to_frs(); }
            if mesh_materials.is_empty() {
                mesh_materials.push(mat);
                mesh_frs_materials.push(tmp_mat);
                shape_material = tmp_mat;
            } else if let Some(pos) = mesh_materials.iter().position(|&m| m == mat) {
                ls.current_material_index = pos as u32;
            } else {
                mesh_materials.push(mat);
                mesh_frs_materials.push(tmp_mat);
                ls.current_material_index = (mesh_frs_materials.len() - 1) as u32;
            }
            let (coords, normals, marks) = self.clip_triangle(v, n, em, clip);
            for i in 0..num_tris as usize {
                ls.add_triangle(
                    [coords[0], coords[i + 1], coords[i + 2]],
                    [normals[0], normals[i + 1], normals[i + 2]],
                    fm,
                    [if i == 0 { marks[0] } else { false },
                     marks[i + 1],
                     if i == num_tris as usize - 1 { marks[i + 2] } else { false }]);
                self.num_faces_read += 1;
            }
        }
        let (mut clean_vertices, clean_v_indices) =
            clean_indexed_vertex_array(&ls.vertices, &ls.vertex_indices);
        let (clean_normals, clean_n_indices) =
            clean_indexed_vertex_array(&ls.normals, &ls.normal_indices);
        // Degenerate-triangle repair: nudge the offending vertex by 1e-5
        // along the summed direction of neighbouring triangles, or snap
        // it onto vertex A when it has no neighbours.
        let vi_size = clean_v_indices.len();
        let vert = |cv: &[f32], vi: u32| -> [f64; 3] {
            [cv[vi as usize] as f64, cv[vi as usize + 1] as f64,
             cv[vi as usize + 2] as f64]
        };
        let mut detri_list: Vec<Detri> = Vec::new();
        for i in (0..vi_size).step_by(3) {
            let (vi0, vi1, vi2) = (clean_v_indices[i], clean_v_indices[i + 1],
                                   clean_v_indices[i + 2]);
            let (v0, v1, v2) = (vert(&clean_vertices, vi0), vert(&clean_vertices, vi1),
                                vert(&clean_vertices, vi2));
            if v0 == v1 || v0 == v2 || v1 == v2 { continue; }
            let mut detri = Detri::default();
            if dist_point_segment(v0, v1, v2) < 1.0e-6 {
                detri.vi_p = vi0; detri.vi_a = vi1; detri.vi_b = vi2;
            } else if dist_point_segment(v1, v2, v0) < 1.0e-6 {
                detri.vi_p = vi1; detri.vi_a = vi2; detri.vi_b = vi0;
            } else if dist_point_segment(v2, v0, v1) < 1.0e-6 {
                detri.vi_p = vi2; detri.vi_a = vi0; detri.vi_b = vi1;
            } else { continue; }
            for j in (0..vi_size).step_by(3) {
                if i == j { continue; }
                let (wj0, wj1, wj2) = (clean_v_indices[j], clean_v_indices[j + 1],
                                       clean_v_indices[j + 2]);
                let (w0, w1, w2) = (vert(&clean_vertices, wj0),
                                    vert(&clean_vertices, wj1),
                                    vert(&clean_vertices, wj2));
                let add = |detri: &mut Detri, from: [f64; 3], to: [f64; 3]| {
                    for k in 0..3 { detri.v[k] += to[k] - from[k]; }
                    detri.n += 1;
                };
                if detri.vi_p == wj0 && (detri.vi_a == wj1 || detri.vi_b == wj1) {
                    add(&mut detri, w0, w2);
                } else if detri.vi_p == wj0 && (detri.vi_a == wj2 || detri.vi_b == wj2) {
                    add(&mut detri, w0, w1);
                } else if detri.vi_p == wj1 && (detri.vi_a == wj0 || detri.vi_b == wj0) {
                    add(&mut detri, w1, w2);
                } else if detri.vi_p == wj1 && (detri.vi_a == wj2 || detri.vi_b == wj2) {
                    add(&mut detri, w1, w0);
                } else if detri.vi_p == wj2 && (detri.vi_a == wj0 || detri.vi_b == wj0) {
                    add(&mut detri, w2, w1);
                } else if detri.vi_p == wj2 && (detri.vi_a == wj1 || detri.vi_b == wj1) {
                    add(&mut detri, w2, w0);
                }
            }
            if detri.n > 0 {
                let len = (detri.v[0].powi(2) + detri.v[1].powi(2)
                           + detri.v[2].powi(2)).sqrt();
                if len > 0.0 { for k in 0..3 { detri.v[k] /= len; } }
            }
            detri_list.push(detri);
        }
        let degenerate = detri_list.len();
        for detri in &detri_list {
            let p = detri.vi_p as usize;
            if detri.n == 0 {
                let a = detri.vi_a as usize;
                clean_vertices[p] = clean_vertices[a];
                clean_vertices[p + 1] = clean_vertices[a + 1];
                clean_vertices[p + 2] = clean_vertices[a + 2];
            } else if detri.v.iter().any(|&c| c != 0.0) {
                for k in 0..3 {
                    clean_vertices[p + k] += (1.0e-5 * detri.v[k]) as f32;
                }
            }
        }
        Some(ShapeNode {
            id, name: ob.name.clone(), library_path: ob.library_path.clone(),
            vertices: clean_vertices, normals: clean_normals,
            materials: mesh_frs_materials, shape_material,
            num_faces, num_vertex_per_face: vec![3; num_faces as usize],
            face_edge_marks: ls.marks,
            vertex_indices: clean_v_indices, normal_indices: clean_n_indices,
            material_indices: ls.material_indices,
            bbox_min: ls.min_bbox, bbox_max: ls.max_bbox,
            degenerate_triangles: degenerate,
        })
    }
}
#[cfg(test)]
mod tests { use super::*;
    fn loader() -> BlenderFileLoader {
        let mut l = BlenderFileLoader::new(false);
        l.set_clip_range(0.1, 100.0); // z_near=-0.1, z_far=-100
        l
    }
    #[test] fn clipping_counts() {
        let l = loader();
        let inside = [[0.0, 0.0, -1.0], [1.0, 0.0, -1.0], [0.0, 1.0, -1.0]];
        assert_eq!(l.count_clipped_faces(inside), (1, [0, 0, 0]));
        let mut one_near = inside; one_near[0][2] = 0.0;
        assert_eq!(l.count_clipped_faces(one_near).0, 2);
        let mut mixed = inside; mixed[0][2] = 0.0; mixed[1][2] = -200.0;
        assert_eq!(l.count_clipped_faces(mixed).0, 3); // sum 0, pentagon
        let all_near = [[0.0, 0.0, 0.0]; 3];
        assert_eq!(l.count_clipped_faces(all_near).0, 0);
        let c = BlenderFileLoader::clip_line([0.0, 0.0, 0.0], [2.0, 0.0, -2.0], -1.0);
        assert_eq!(c, [1.0, 0.0, -1.0]); }
    #[test] fn degenerate_test() {
        assert_eq!(BlenderFileLoader::test_degenerate_triangle(
            [[0.0; 3], [0.0; 3], [1.0, 0.0, 0.0]]), 1);
        assert_eq!(BlenderFileLoader::test_degenerate_triangle(
            [[0.5, 0.0, 0.0], [0.0; 3], [1.0, 0.0, 0.0]]), 2);
        assert_eq!(BlenderFileLoader::test_degenerate_triangle(
            [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]), 0); }
    #[test] fn load_filters_and_imports() {
        let mut l = loader();
        let mesh = Mesh {
            vert_positions: vec![[0.0, 0.0, -1.0], [1.0, 0.0, -1.0], [0.0, 1.0, -1.0]],
            corner_verts: vec![0, 1, 2], corner_edges: vec![0, 1, 2],
            edges: vec![[0, 1], [1, 2], [2, 0]],
            corner_tris: vec![[0, 1, 2]], corner_tri_faces: vec![0],
            corner_normals: vec![[0.0, 0.0, 1.0]; 3],
            freestyle_edge: Some(vec![true, false, false]),
            freestyle_face: vec![true], material_index: vec![0],
            sharp_face: vec![false],
        };
        let mat = Material { line_col: [0.0, 0.0, 0.0, 1.0], rgb: [1.0, 0.0, 0.0],
            spec_rgb: [0.5; 3], line_priority: 3 };
        let ob = SceneObject { name: "Cube".into(), mesh: Some(mesh),
            materials: vec![Some(mat)], ..SceneObject::default() };
        let hidden = SceneObject { name: "Hidden".into(), holdout: true,
            mesh: ob.mesh.clone(), ..SceneObject::default() };
        let mut id_mat = [[0.0; 4]; 4];
        for i in 0..4 { id_mat[i][i] = 1.0; }
        let scene = l.load(&[hidden, ob], &id_mat);
        assert_eq!(scene.len(), 1);
        let s = &scene[0];
        assert_eq!(s.id, 1);
        assert_eq!(s.num_faces, 1);
        assert_eq!(l.num_faces_read, 1);
        assert_eq!(s.face_edge_marks[0],
                   face_edge_mark::FACE_MARK | face_edge_mark::EDGE_MARK_V1V2);
        assert_eq!(s.shape_material.shininess, 128.0);
        assert_eq!(s.shape_material.diffuse, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(s.bbox_max, [1.0, 1.0, -1.0]); }
    #[test] fn matrix_helpers() {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 { m[i][i] = 1.0; }
        m[3] = [1.0, 2.0, 3.0, 1.0]; // translation column
        assert_eq!(mul_m4_v3(&m, [0.0; 3]), [1.0, 2.0, 3.0]);
        let inv = invert_m4(&m);
        assert_eq!(mul_m4_v3(&inv, [1.0, 2.0, 3.0]), [0.0; 3]);
        assert_eq!(normal_tri([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
                   [0.0, 0.0, 1.0]); } }
