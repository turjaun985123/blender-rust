//! STL exporter interface: context entry and per-frame export.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/exporter/stl_export.hh";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: Depsgraph/bContext modeled as stand-in object records";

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

#[derive(Debug, Clone)]
pub struct ExportObject {
    pub name: String,
    pub is_mesh: bool,
    pub selected: bool,
    pub positions: Vec<[f32; 3]>,
    pub corner_verts: Vec<i32>,
    pub corner_tris: Vec<[i32; 3]>,
    /// Column-major object-to-world matrix.
    pub object_to_world: [[f32; 4]; 4],
}
