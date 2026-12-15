//! SPZ importer: reads the file, names object/data from the file basename, links into the active editable collection, selects it and tags depsgraph updates.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/importer/spz_import.cc";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written-partial: Main/Scene/ViewLayer/depsgraph modeled as stand-in records; file reading injected as a callback";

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

pub const NO_EDITABLE_COLLECTION_WARNING: &str =
    "Could not find an editable collection in current scene, imported data will not be instantiated";

pub fn object_name_from_filepath(filepath: &str) -> String {
    let base = filepath.rsplit(['/', '\\']).next().unwrap_or(filepath);
    match base.rfind('.') {
        Some(dot) if dot > 0 => base[..dot].to_string(),
        _ => base.to_string(),
    }
}

pub fn importer_main(
    context: &mut BContext,
    params: &SpzImportParams,
    read_spz_file: &dyn Fn(&str) -> Option<PointCloud>,
) {
    let Some(_point_cloud) = read_spz_file(&params.filepath) else { return; };
    // Name used for both object and its data.
    let object_name = object_name_from_filepath(&params.filepath);
    if !context.has_editable_collection {
        context.warnings.push(NO_EDITABLE_COLLECTION_WARNING.to_string());
    }
    context.imported_objects.push(object_name.clone());
    if context.has_editable_collection {
        context.selected_object = Some(object_name);
    }
    for tag in ["collection:SYNC_TO_EVAL",
                "object:TRANSFORM|GEOMETRY|ANIMATION|BASE_FLAGS",
                "scene:BASE_FLAGS", "relations"] {
        context.depsgraph_tags.push(tag.to_string());
    }
}

pub fn import_point_cloud(
    params: &SpzImportParams,
    read_spz_file: &dyn Fn(&str) -> Option<PointCloud>,
) -> Option<PointCloud> {
    read_spz_file(&params.filepath)
}
