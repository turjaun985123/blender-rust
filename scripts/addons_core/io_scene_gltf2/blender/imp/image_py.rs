//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! glTF image creation: file, embedded data, KTX and placeholder paths.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/image.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 113;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy image datablock load/pack omitted (source selection, naming, placeholder and relative-path decisions modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_image_before_hook";
pub const HOOK_AFTER: &str = "gather_import_image_after_hook";
pub const ALPHA_MODE: &str = "CHANNEL_PACKED";
pub const PLACEHOLDER_SIZE: u32 = 128;
pub const EMBEDDED_DUMMY_SIZE: u32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSource { File, EmbeddedData }

/// External URI (not a data: URI) loads from file; everything else is
/// treated as embedded data (bufferView or data URI).
pub fn image_source(uri: Option<&str>) -> ImageSource {
    match uri {
        Some(u) if !u.starts_with("data:") => ImageSource::File,
        _ => ImageSource::EmbeddedData,
    }
}

pub fn embedded_name(name: Option<&str>, img_idx: usize) -> String {
    name.map(|n| n.to_string()).unwrap_or_else(|| format!("Image_{img_idx}"))
}
pub fn file_name(name: Option<&str>, path: &str) -> String {
    if let Some(n) = name { return n.to_string(); }
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}

/// Join the glTF file's directory with the decoded URI path, normalising
/// `.`/`..` segments lexically (os.path.abspath equivalent for the
/// decision logic; symlinks are not resolved).
pub fn resolve_image_path(gltf_filename: &str, uri_path: &str) -> String {
    let dir = match gltf_filename.rfind(['/', '\\']) {
        Some(i) => &gltf_filename[..i],
        None => "",
    };
    let joined = if uri_path.starts_with('/') || dir.is_empty() {
        uri_path.to_string()
    } else {
        format!("{dir}/{uri_path}")
    };
    normalize_path(&joined)
}

pub fn normalize_path(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => { if parts.last().is_some_and(|p| *p != "..") { parts.pop(); }
                      else if !absolute { parts.push(".."); } }
            s => parts.push(s),
        }
    }
    let body = parts.join("/");
    if absolute { format!("/{body}") } else if body.is_empty() { ".".into() } else { body }
}

/// Relative paths are only attempted for saved files with the preference
/// on, and never for the KTX loader path.
pub fn try_relative_path(is_saved: bool, use_relative_pref: bool, use_ktx_loader: bool) -> bool {
    is_saved && use_relative_pref && !use_ktx_loader
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaceholderPlan { pub name: String, pub width: u32, pub height: u32,
                             pub filepath: String, pub source: &'static str }
pub fn placeholder_image(name: &str, absolute_path: &str) -> PlaceholderPlan {
    PlaceholderPlan { name: name.to_string(), width: PLACEHOLDER_SIZE,
                      height: PLACEHOLDER_SIZE, filepath: absolute_path.to_string(),
                      source: "FILE" }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddedPlan { pub name: String, pub width: u32, pub height: u32,
                          pub source: &'static str, pub packed_len: usize }
pub fn embedded_image(name: Option<&str>, img_idx: usize, data_len: usize)
    -> Option<EmbeddedPlan> {
    Some(EmbeddedPlan { name: embedded_name(name, img_idx),
                        width: EMBEDDED_DUMMY_SIZE, height: EMBEDDED_DUMMY_SIZE,
                        source: "FILE", packed_len: data_len })
}

/// A freshly created image is renamed to the glTF name; a reused
/// (check_existing) image keeps its Blender name.
pub fn should_rename(image_count_before: usize, image_count_after: usize) -> bool {
    image_count_before != image_count_after
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_selection() {
        assert_eq!(image_source(Some("tex/a.png")), ImageSource::File);
        assert_eq!(image_source(Some("data:image/png;base64,AA==")), ImageSource::EmbeddedData);
        assert_eq!(image_source(None), ImageSource::EmbeddedData);
    }
    #[test]
    fn path_resolution() {
        assert_eq!(resolve_image_path("/a/b/model.gltf", "../tex/a.png"), "/a/tex/a.png");
        assert_eq!(file_name(None, "/a/b/wood.png"), "wood.png");
    }
}
