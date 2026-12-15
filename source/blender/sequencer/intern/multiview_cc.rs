//! Rust port of upstream Blender file `source/blender/sequencer/intern/multiview.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/multiview.cc";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";

//! Multi-view (stereo) filename helpers.

// eImageFormat_ViewsFormat values (DNA_image_types.h order).
pub const R_IMF_VIEWS_INDIVIDUAL: u32 = 0;
pub const R_IMF_VIEWS_STEREO_3D: u32 = 1;
pub const R_IMF_VIEWS_MULTIVIEW: u32 = 2;

#[derive(Clone, Debug, Default)]
pub struct Scene {
    /// Per-view filename suffixes, e.g. ["_L", "_R"].
    pub view_suffixes: Vec<String>,
}
impl Scene {
    pub fn num_views(&self) -> i32 { self.view_suffixes.len() as i32 }
    pub fn view_suffix(&self, view_id: i32) -> &str {
        self.view_suffixes.get(view_id.max(0) as usize).map_or("", String::as_str)
    }
}

#[derive(Clone, Debug, Default)]
pub struct MovieReader {
    pub filepath: String,
    pub multiview_suffix: String,
}

pub fn seq_anim_add_suffix(scene: &Scene, anim: &mut MovieReader, view_id: i32) {
    anim.multiview_suffix = scene.view_suffix(view_id).to_owned();
}

pub fn seq_multiview_num_files_get(scene: &Scene, views_format: u32) -> i32 {
    match views_format {
        // Unsupported pass-through and single combined stereo image.
        R_IMF_VIEWS_MULTIVIEW | R_IMF_VIEWS_STEREO_3D => 1,
        R_IMF_VIEWS_INDIVIDUAL => scene.num_views(),
        _ => 1,
    }
}

pub fn seq_multiview_name(scene: &Scene, view_id: i32, prefix: &str, ext: &str) -> String {
    format!("{prefix}{}{ext}", scene.view_suffix(view_id))
}

/// Split `filepath` into prefix/ext by stripping a known view suffix from
/// the stem; mirrors the scene multiview prefix lookup.
pub fn multiview_view_prefix_get(scene: &Scene, filepath: &str) -> (String, String) {
    let (stem, ext) = match filepath.rfind('.') {
        Some(i) if !filepath[i..].contains('/') => (&filepath[..i], &filepath[i..]),
        _ => (filepath, ""),
    };
    for suffix in &scene.view_suffixes {
        if !suffix.is_empty() {
            if let Some(prefix) = stem.strip_suffix(suffix.as_str()) {
                return (prefix.to_owned(), ext.to_owned());
            }
        }
    }
    (String::new(), ext.to_owned())
}

/// Returns (filepath for view, suffix) or None when no prefix could be found.
pub fn seq_multiview_view_filepath_get(
    scene: &Scene, filepath: &str, view_id: i32,
) -> Option<(String, String)> {
    let (prefix, ext) = multiview_view_prefix_get(scene, filepath);
    if prefix.is_empty() { return None; }
    let suffix = scene.view_suffix(view_id).to_owned();
    Some((format!("{prefix}{suffix}{ext}"), suffix))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_filepath_swaps_suffix() {
        let scene = Scene { view_suffixes: vec!["_L".into(), "_R".into()] };
        assert_eq!(seq_multiview_num_files_get(&scene, R_IMF_VIEWS_INDIVIDUAL), 2);
        assert_eq!(seq_multiview_num_files_get(&scene, R_IMF_VIEWS_STEREO_3D), 1);
        let (path, suffix) = seq_multiview_view_filepath_get(&scene, "/a/shot_L.png", 1).unwrap();
        assert_eq!(path, "/a/shot_R.png");
        assert_eq!(suffix, "_R");
        assert!(seq_multiview_view_filepath_get(&scene, "/a/shot.png", 1).is_none());
        let mut anim = MovieReader::default();
        seq_anim_add_suffix(&scene, &mut anim, 0);
        assert_eq!(anim.multiview_suffix, "_L");
    }
}
