//! Public SPZ import interface: import parameters and entry points.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/IO_spz.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written-partial: bContext/PointCloud/ReportList modeled as stand-in records";

#[derive(Debug, Clone, Default)]
pub struct ReportList { pub messages: Vec<String> }

#[derive(Debug, Clone, Default)]
pub struct SpzImportParams {
    /// Full path to the source SPZ file to import.
    pub filepath: String,
    pub reports: Option<ReportList>,
}

#[derive(Debug, Clone, Default)]
pub struct PointCloud {
    pub name: String,
    pub positions: Vec<[f32; 3]>,
}

#[derive(Debug, Clone, Default)]
pub struct BContext {
    pub scene_name: String,
    pub has_editable_collection: bool,
    pub imported_objects: Vec<String>,
    pub warnings: Vec<String>,
}
