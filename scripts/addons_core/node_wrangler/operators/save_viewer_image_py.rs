//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/save_viewer_image.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 88;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_save_viewer";
pub const BL_LABEL: &str = "Save Viewer Image";
/// `filepath` StringProperty subtype; the operator mixes in
/// `ExportHelper` for the file dialog.
pub const FILEPATH_SUBTYPE: &str = "FILE_PATH";
/// `filename_ext` enum items: (extension, name, description).
pub const FILENAME_EXT_ITEMS: &[(&str, &str, &str)] = &[
    (".bmp", "BMP", ""), (".rgb", "IRIS", ""), (".png", "PNG", ""),
    (".jpg", "JPEG", ""), (".jp2", "JPEG2000", ""), (".tga", "TARGA", ""),
    (".cin", "CINEON", ""), (".dpx", "DPX", ""), (".exr", "OPEN_EXR", ""),
    (".hdr", "HDR", ""), (".tif", "TIFF", ""), (".webp", "WEBP", ""),
];
pub const FILENAME_EXT_DEFAULT: &str = ".png";
/// Extension to `image_settings.file_format` mapping used in execute
/// (note the extra `.jpeg`/`.tiff` aliases not in the enum).
pub const FORMAT_MAP: &[(&str, &str)] = &[
    (".bmp", "BMP"), (".rgb", "IRIS"), (".png", "PNG"), (".jpg", "JPEG"),
    (".jpeg", "JPEG"), (".jp2", "JPEG2000"), (".tga", "TARGA"),
    (".cin", "CINEON"), (".dpx", "DPX"), (".exr", "OPEN_EXR"),
    (".hdr", "HDR"), (".tiff", "TIFF"), (".tif", "TIFF"), (".webp", "WEBP"),
];
pub const POLL_TREE_TYPES: &[&str] = &["CompositorNodeTree"];

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            tree_type: &str, viewer_image_found: bool) -> bool {
    is_node_editor && has_tree && !tree_is_library
        && POLL_TREE_TYPES.contains(&tree_type) && viewer_image_found
}

pub fn file_format_for_ext(ext: &str) -> Option<&'static str> {
    FORMAT_MAP.iter().find(|(k, _)| *k == ext).map(|(_, v)| *v)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Set media_type IMAGE and the mapped format, save the viewer
    /// image, then restore the previous settings (even on error,
    /// which is reported but still returns FINISHED upstream).
    Finished { filepath: String, media_type: &'static str, file_format: &'static str },
    /// Empty filepath.
    Cancelled,
}

pub fn execute(filepath: &str, filename_ext: &str) -> Outcome {
    if filepath.is_empty() { return Outcome::Cancelled; }
    match file_format_for_ext(filename_ext) {
        Some(format) => Outcome::Finished { filepath: filepath.to_string(),
            media_type: "IMAGE", file_format: format },
        None => Outcome::Cancelled,
    }
}

/// Error report text when `save_render` raises.
pub fn save_error_message(error: &str) -> String {
    format!("Could not write image: {}", error)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_extensions_and_aliases() {
        assert_eq!(file_format_for_ext(".exr"), Some("OPEN_EXR"));
        assert_eq!(file_format_for_ext(".jpeg"), Some("JPEG"));
        assert_eq!(execute("", ".png"), Outcome::Cancelled);
    }
}
