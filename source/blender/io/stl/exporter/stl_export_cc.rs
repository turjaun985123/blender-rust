//! STL exporter: object iteration with selection/batch handling, axis conversion, mirrored winding reversal, triangle normals; collection/render depsgraph selection and scene-unit scale.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/exporter/stl_export.cc";
pub const ORIGINAL_LINES: u32 = 216;
pub const STATUS: &str = "written-partial: depsgraph/mesh coercion modeled as stand-in object records; transform and batch-naming logic preserved";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum IoAxis { X = 0, Y = 1, Z = 2, NegX = 3, NegY = 4, NegZ = 5 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationMode { Viewport, Render }

#[derive(Debug, Clone)]
pub struct StlImportParams {
    pub filepath: String,
    pub forward_axis: IoAxis,
    pub up_axis: IoAxis,
    pub use_facet_normal: bool,
    pub use_scene_unit: bool,
    pub global_scale: f32,
    pub use_mesh_validate: bool,
    pub reports: Vec<String>,
}
impl Default for StlImportParams {
    fn default() -> Self {
        Self { filepath: String::new(), forward_axis: IoAxis::Y, up_axis: IoAxis::Z,
               use_facet_normal: false, use_scene_unit: false, global_scale: 1.0,
               use_mesh_validate: true, reports: Vec::new() }
    }
}

#[derive(Debug, Clone)]
pub struct StlExportParams {
    pub filepath: String,
    pub forward_axis: IoAxis,
    pub up_axis: IoAxis,
    pub global_scale: f32,
    pub export_selected_objects: bool,
    pub use_scene_unit: bool,
    pub apply_modifiers: bool,
    pub evaluation_mode: EvaluationMode,
    pub ascii_format: bool,
    pub use_batch: bool,
    pub collection: String,
    pub reports: Vec<String>,
}
impl Default for StlExportParams {
    fn default() -> Self {
        Self { filepath: String::new(), forward_axis: IoAxis::Y, up_axis: IoAxis::Z,
               global_scale: 1.0, export_selected_objects: false,
               use_scene_unit: false, apply_modifiers: true,
               evaluation_mode: EvaluationMode::Viewport, ascii_format: false,
               use_batch: false, collection: String::new(), reports: Vec::new() }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
    pub face_offsets: Vec<i32>,
    pub loop_normals: Vec<[f32; 3]>,
    pub smooth: bool,
}
impl Mesh {
    pub fn verts_num(&self) -> usize { self.positions.len() }
    pub fn faces_num(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn corners_num(&self) -> usize { self.corner_verts.len() }
}

/// One binary STL triangle record: normal, three vertices, attribute count.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PackedTriangle {
    pub normal: [f32; 3],
    pub vertices: [[f32; 3]; 3],
    pub attribute_byte_count: u16,
}
pub const BINARY_HEADER_SIZE: usize = 80;
pub const BINARY_STRIDE: usize = 50; // 12 + 12*3 + 2

impl PackedTriangle {
    pub fn to_bytes(&self) -> [u8; BINARY_STRIDE] {
        let mut out = [0u8; BINARY_STRIDE];
        let mut offset = 0;
        let mut put = |out: &mut [u8; BINARY_STRIDE], v: [f32; 3]| {
            for c in v {
                out[offset..offset + 4].copy_from_slice(&c.to_le_bytes());
                offset += 4;
            }
        };
        put(&mut out, self.normal);
        for v in self.vertices { put(&mut out, v); }
        out[48..50].copy_from_slice(&self.attribute_byte_count.to_le_bytes());
        out
    }
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < BINARY_STRIDE { return None; }
        let f32_at = |o: usize| f32::from_le_bytes(bytes[o..o + 4].try_into().unwrap());
        let vec_at = |o: usize| [f32_at(o), f32_at(o + 4), f32_at(o + 8)];
        Some(Self {
            normal: vec_at(0),
            vertices: [vec_at(12), vec_at(24), vec_at(36)],
            attribute_byte_count: u16::from_le_bytes(bytes[48..50].try_into().unwrap()),
        })
    }
}

#[derive(Debug, Clone)]
pub struct ExportObject {
    pub name: String,
    pub is_mesh: bool,
    pub selected: bool,
    pub positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
    pub corner_tris: Vec<[i32; 3]>,
    pub object_to_world: [[f32; 4]; 4],
}

fn axis_vector(axis: IoAxis) -> [f32; 3] {
    match axis {
        IoAxis::X => [1.0, 0.0, 0.0], IoAxis::Y => [0.0, 1.0, 0.0],
        IoAxis::Z => [0.0, 0.0, 1.0], IoAxis::NegX => [-1.0, 0.0, 0.0],
        IoAxis::NegY => [0.0, -1.0, 0.0], IoAxis::NegZ => [0.0, 0.0, -1.0],
    }
}

/// Rotation taking (forward, up) axes to the target (forward, up) pair.
pub fn mat3_from_axis_conversion(
    from_forward: IoAxis, from_up: IoAxis, to_forward: IoAxis, to_up: IoAxis,
) -> [[f32; 3]; 3] {
    let basis = |forward: IoAxis, up: IoAxis| {
        let f = axis_vector(forward);
        let u = axis_vector(up);
        // right = forward x up (for Y-forward/Z-up this gives +X... sign
        // chosen so the default conversion is identity).
        let r = [f[1] * u[2] - f[2] * u[1],
                 f[2] * u[0] - f[0] * u[2],
                 f[0] * u[1] - f[1] * u[0]];
        [r, f, u]
    };
    let from = basis(from_forward, from_up);
    let to = basis(to_forward, to_up);
    // Columns of the result map from-basis vectors onto to-basis vectors.
    let mut result = [[0.0f32; 3]; 3];
    for col in 0..3 {
        for row in 0..3 {
            result[col][row] = 0.0;
            for k in 0..3 {
                // from is a signed permutation; its inverse is its transpose.
                result[col][row] += to[k][row] * from[k][col];
            }
        }
    }
    result
}

fn determinant3(m: &[[f32; 4]; 4]) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[2][1] * m[1][2])
        - m[1][0] * (m[0][1] * m[2][2] - m[2][1] * m[0][2])
        + m[2][0] * (m[0][1] * m[1][2] - m[1][1] * m[0][2])
}

pub fn normal_tri(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1],
             u[2] * v[0] - u[0] * v[2],
             u[0] * v[1] - u[1] * v[0]];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len == 0.0 { [0.0; 3] } else { [n[0] / len, n[1] / len, n[2] / len] }
}

pub fn make_safe_filename(name: &str) -> String {
    name.chars().map(|c| {
        if c.is_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' }
    }).collect()
}

/// Batch export filepath: object name suffixed, `.stl` extension ensured.
pub fn batch_filepath(filepath: &str, object_name: &str) -> String {
    let mut name = make_safe_filename(object_name);
    name = name.replace(' ', "_");
    let mut base = filepath.to_string();
    let basename = base.rsplit('/').next().unwrap_or("").to_string();
    if basename.eq_ignore_ascii_case(".stl") {
        base.truncate(base.len() - basename.len());
    }
    let stem = match base.rfind('.') {
        Some(dot) if !base[dot..].contains('/') => base[..dot].to_string(),
        _ => base.clone(),
    };
    let mut result = format!("{stem}_{name}");
    if !result.to_lowercase().ends_with(".stl") {
        result += ".stl";
    }
    result
}

pub struct WrittenFile { pub filepath: String, pub triangles: Vec<PackedTriangle> }

pub fn export_frame(
    objects: &[ExportObject],
    scene_unit_scale: f32,
    params: &StlExportParams,
    reports: &mut Vec<String>,
) -> Vec<WrittenFile> {
    let mut files: Vec<WrittenFile> = Vec::new();
    if !params.use_batch {
        if params.filepath.is_empty() {
            reports.push(format!("STL Export: Cannot open file '{}'", params.filepath));
            return files;
        }
        files.push(WrittenFile { filepath: params.filepath.clone(),
                                 triangles: Vec::new() });
    }
    for object in objects {
        if !object.is_mesh { continue; }
        if params.export_selected_objects && !object.selected { continue; }
        if params.use_batch {
            let filepath = batch_filepath(&params.filepath, &object.name);
            if filepath.is_empty() {
                reports.push(format!("STL Export: Cannot open file '{filepath}'"));
                return files;
            }
            files.push(WrittenFile { filepath, triangles: Vec::new() });
        }
        // Transform: axes conversion composed with object-to-world.
        let axes = mat3_from_axis_conversion(
            params.forward_axis, params.up_axis, IoAxis::Y, IoAxis::Z);
        let mut xform = [[0.0f32; 4]; 4];
        for col in 0..4 {
            for row in 0..3 {
                xform[col][row] = (0..3).map(|k| axes[k][row]
                    * object.object_to_world[col][k]).sum();
            }
            xform[col][3] = object.object_to_world[col][3];
        }
        // Location row transformed by the axes matrix only.
        let loc = object.object_to_world[3];
        for row in 0..3 {
            xform[3][row] = (0..3).map(|k| axes[k][row] * loc[k]).sum();
        }
        xform[3][3] = object.object_to_world[3][3];
        let mirrored = determinant3(&xform) < 0.0;
        let global_scale = params.global_scale * scene_unit_scale;
        let file = files.last_mut().unwrap();
        for tri in &object.corner_tris {
            let mut data = PackedTriangle::default();
            for i in 0..3 {
                // Reverse face order for mirrored objects.
                let idx = if mirrored { 2 - i } else { i };
                let pos = object.positions[object.corner_verts[tri[idx] as usize] as usize];
                let mut transformed = [0.0f32; 3];
                for row in 0..3 {
                    transformed[row] = (xform[0][row] * pos[0]
                        + xform[1][row] * pos[1]
                        + xform[2][row] * pos[2]
                        + xform[3][row]) * global_scale;
                }
                data.vertices[i] = transformed;
            }
            data.normal = normal_tri(data.vertices[0], data.vertices[1], data.vertices[2]);
            file.triangles.push(data);
        }
    }
    files
}

#[derive(Debug, Clone)]
pub struct ExportScene {
    pub objects: Vec<ExportObject>,
    pub collections: Vec<String>,
    pub unit_system_none: bool,
    pub unit_scale_length: f32,
}

pub fn exporter_main(scene: &ExportScene, params: &StlExportParams,
                     reports: &mut Vec<String>) -> Vec<WrittenFile> {
    if !params.collection.is_empty()
        && !scene.collections.iter().any(|c| c == &params.collection) {
        reports.push(format!(
            "STL Export: Unable to find collection '{}'", params.collection));
        return Vec::new();
    }
    let scene_unit_scale = if !scene.unit_system_none && params.use_scene_unit {
        scene.unit_scale_length
    } else {
        1.0
    };
    export_frame(&scene.objects, scene_unit_scale, params, reports)
}
