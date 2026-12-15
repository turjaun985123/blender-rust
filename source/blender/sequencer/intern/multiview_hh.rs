//! Rust port of upstream Blender file `source/blender/sequencer/intern/multiview.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/multiview.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

//! Declarations for the multi-view helpers (see multiview_cc).

pub const R_IMF_VIEWS_INDIVIDUAL: u32 = 0;
pub const R_IMF_VIEWS_STEREO_3D: u32 = 1;
pub const R_IMF_VIEWS_MULTIVIEW: u32 = 2;

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub view_suffixes: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct MovieReader {
    pub filepath: String,
    pub multiview_suffix: String,
}

/// Function-pointer table mirroring the header's free functions.
pub struct MultiviewApi {
    pub seq_anim_add_suffix: fn(&Scene, &mut MovieReader, i32),
    pub seq_multiview_name: fn(&Scene, i32, &str, &str) -> String,
    pub seq_multiview_view_filepath_get: fn(&Scene, &str, i32) -> Option<(String, String)>,
    pub seq_multiview_num_files_get: fn(&Scene, u32) -> i32,
}

fn anim_add_suffix(scene: &Scene, anim: &mut MovieReader, view_id: i32) {
    anim.multiview_suffix = scene.view_suffixes
        .get(view_id.max(0) as usize).cloned().unwrap_or_default();
}
fn multiview_name(scene: &Scene, view_id: i32, prefix: &str, ext: &str) -> String {
    let suffix = scene.view_suffixes.get(view_id.max(0) as usize).map_or("", String::as_str);
    format!("{prefix}{suffix}{ext}")
}
fn view_filepath_get(scene: &Scene, filepath: &str, view_id: i32) -> Option<(String, String)> {
    let (stem, ext) = match filepath.rfind('.') {
        Some(i) => (&filepath[..i], &filepath[i..]),
        None => (filepath, ""),
    };
    for suffix in &scene.view_suffixes {
        if let Some(prefix) = stem.strip_suffix(suffix.as_str()) {
            if prefix.is_empty() { return None; }
            let new_suffix = scene.view_suffixes
                .get(view_id.max(0) as usize).cloned().unwrap_or_default();
            return Some((format!("{prefix}{new_suffix}{ext}"), new_suffix));
        }
    }
    None
}
fn num_files_get(scene: &Scene, views_format: u32) -> i32 {
    match views_format {
        R_IMF_VIEWS_INDIVIDUAL => scene.view_suffixes.len() as i32,
        _ => 1,
    }
}

pub const MULTIVIEW_API: MultiviewApi = MultiviewApi {
    seq_anim_add_suffix: anim_add_suffix,
    seq_multiview_name: multiview_name,
    seq_multiview_view_filepath_get: view_filepath_get,
    seq_multiview_num_files_get: num_files_get,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn api_table_works() {
        let scene = Scene { view_suffixes: vec!["_L".into(), "_R".into()] };
        assert_eq!((MULTIVIEW_API.seq_multiview_name)(&scene, 1, "shot", ".png"), "shot_R.png");
        assert_eq!((MULTIVIEW_API.seq_multiview_num_files_get)(&scene, R_IMF_VIEWS_INDIVIDUAL), 2);
    }
}
