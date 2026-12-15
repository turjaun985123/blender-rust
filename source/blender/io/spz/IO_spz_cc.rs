//! SPZ import entry points delegating to the importer.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/IO_spz.cc";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: importer/reader modeled over stand-in records in this file";

#[derive(Debug, Clone, Default)]
pub struct ReportList { pub messages: Vec<String> }

#[derive(Debug, Clone, Default)]
pub struct SpzImportParams {
    pub filepath: String,
    pub reports: Option<ReportList>,
}

#[derive(Debug, Clone, Default)]
pub struct PointCloud { pub name: String, pub positions: Vec<[f32; 3]> }

#[derive(Debug, Clone, Default)]
pub struct BContext { pub imported_objects: Vec<String> }

fn object_name_from_filepath(filepath: &str) -> String {
    let base = filepath.rsplit(['/', '\\']).next().unwrap_or(filepath);
    match base.rfind('.') {
        Some(dot) if dot > 0 => base[..dot].to_string(),
        _ => base.to_string(),
    }
}

fn import_point_cloud(params: &SpzImportParams) -> Option<PointCloud> {
    if params.filepath.is_empty() { return None; }
    Some(PointCloud { name: object_name_from_filepath(&params.filepath),
                      positions: Vec::new() })
}

pub fn spz_import(context: &mut BContext, params: &SpzImportParams) {
    if let Some(cloud) = import_point_cloud(params) {
        context.imported_objects.push(cloud.name);
    }
}

pub fn spz_import_point_cloud(params: &SpzImportParams) -> Option<PointCloud> {
    import_point_cloud(params)
}
