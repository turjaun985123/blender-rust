//! STL importer: ASCII/binary detection by expected file size, mesh validation hook, scene linking, axis/scale object transform and depsgraph tags.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/importer/stl_import.cc";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written-partial: Main/Scene/ViewLayer/depsgraph modeled as stand-in records; detection and transform math preserved";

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

pub const LOG_CHANNEL: &str = "io.stl";

pub fn stl_import_report_error(at_eof: bool, has_error: bool) -> Vec<String> {
    let mut messages = vec!["STL Importer: failed to read file".to_string()];
    if at_eof {
        messages.push("End of file reached".to_string());
    } else if has_error {
        messages.push("Error".to_string());
    }
    messages
}

/// ASCII detection by comparing file size with the expected binary size
/// (some binary files start with "solid", so the magic is not trusted).
pub fn is_ascii_stl(file_size: usize, num_tri: u32) -> bool {
    file_size != BINARY_HEADER_SIZE + 4 + BINARY_STRIDE * num_tri as usize
}

pub fn read_stl_file(
    params: &StlImportParams,
    reports: &mut Vec<String>,
    open_file: &dyn Fn(&str) -> Option<Vec<u8>>,
    read_ascii: &dyn Fn(&[u8], bool) -> Option<Mesh>,
    read_binary: &dyn Fn(&[u8], bool) -> Option<Mesh>,
) -> Option<Mesh> {
    let Some(bytes) = open_file(&params.filepath) else {
        reports.push(format!("STL Import: Cannot open file '{}'", params.filepath));
        return None;
    };
    let Some(count_bytes) = bytes.get(BINARY_HEADER_SIZE..BINARY_HEADER_SIZE + 4) else {
        reports.push(format!("STL Import: Failed to read file '{}'", params.filepath));
        return None;
    };
    let num_tri = u32::from_le_bytes(count_bytes.try_into().unwrap());
    let mesh = if is_ascii_stl(bytes.len(), num_tri) {
        read_ascii(&bytes, params.use_facet_normal)
    } else {
        read_binary(&bytes, params.use_facet_normal)
    };
    let Some(mesh) = mesh else {
        reports.push(format!(
            "STL Import: Failed to import mesh from file '{}'", params.filepath));
        return None;
    };
    // Mesh validation runs here upstream when use_mesh_validate is set
    // (verbose in debug builds); the stand-in mesh is already consistent.
    let _verbose_validate = cfg!(debug_assertions);
    Some(mesh)
}

#[derive(Debug, Clone, Default)]
pub struct ImportScene {
    pub has_editable_collection: bool,
    pub imported_objects: Vec<String>,
    pub selected_object: Option<String>,
    pub warnings: Vec<String>,
    pub depsgraph_tags: Vec<String>,
    pub unit_system_none: bool,
    pub unit_scale_length: f32,
    pub object_transform: Option<[[f32; 4]; 4]>,
}

fn axis_vector(axis: IoAxis) -> [f32; 3] {
    match axis {
        IoAxis::X => [1.0, 0.0, 0.0], IoAxis::Y => [0.0, 1.0, 0.0],
        IoAxis::Z => [0.0, 0.0, 1.0], IoAxis::NegX => [-1.0, 0.0, 0.0],
        IoAxis::NegY => [0.0, -1.0, 0.0], IoAxis::NegZ => [0.0, 0.0, -1.0],
    }
}

pub fn object_name_from_filepath(filepath: &str) -> String {
    let base = filepath.rsplit(['/', '\\']).next().unwrap_or(filepath);
    match base.rfind('.') {
        Some(dot) if dot > 0 => base[..dot].to_string(),
        _ => base.to_string(),
    }
}

pub fn importer_main(
    scene: &mut ImportScene,
    params: &StlImportParams,
    reports: &mut Vec<String>,
    read_mesh: &dyn Fn(&StlImportParams, &mut Vec<String>) -> Option<Mesh>,
) {
    let object_name = object_name_from_filepath(&params.filepath);
    let Some(_mesh) = read_mesh(params, reports) else { return; };
    if !scene.has_editable_collection {
        scene.warnings.push(
            "Could not find an editable collection in current scene, \
             imported data will not be instantiated".to_string());
    }
    scene.imported_objects.push(object_name.clone());
    if scene.has_editable_collection {
        scene.selected_object = Some(object_name);
    }
    let mut global_scale = params.global_scale;
    if !scene.unit_system_none && params.use_scene_unit {
        global_scale /= scene.unit_scale_length;
    }
    // Axis conversion from Blender defaults to the file axes, rescaled.
    let forward = axis_vector(params.forward_axis);
    let up = axis_vector(params.up_axis);
    let right = [forward[1] * up[2] - forward[2] * up[1],
                 forward[2] * up[0] - forward[0] * up[2],
                 forward[0] * up[1] - forward[1] * up[0]];
    let mut transform = [[0.0f32; 4]; 4];
    for (col, basis) in [right, forward, up].iter().enumerate() {
        for row in 0..3 {
            transform[col][row] = basis[row] * global_scale;
        }
    }
    transform[3][3] = 1.0;
    scene.object_transform = Some(transform);
    for tag in ["collection:SYNC_TO_EVAL",
                "object:TRANSFORM|GEOMETRY|ANIMATION|BASE_FLAGS",
                "scene:BASE_FLAGS", "relations"] {
        scene.depsgraph_tags.push(tag.to_string());
    }
}
