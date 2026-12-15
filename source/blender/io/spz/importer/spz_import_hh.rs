//! SPZ importer interface: scene import and point-cloud-only import.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/importer/spz_import.hh";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: bContext/PointCloud/params modeled as stand-in records";

#[derive(Debug, Clone, Default)]
pub struct SpzImportParams { pub filepath: String, pub reports: Vec<String> }

#[derive(Debug, Clone, Default)]
pub struct PointCloud { pub name: String, pub positions: Vec<[f32; 3]> }

#[derive(Debug, Clone, Default)]
pub struct BContext {
    pub has_editable_collection: bool,
    pub imported_objects: Vec<String>,
    pub selected_object: Option<String>,
    pub warnings: Vec<String>,
    pub depsgraph_tags: Vec<String>,
}
