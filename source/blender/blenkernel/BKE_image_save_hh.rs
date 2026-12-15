//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_image_save.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Image/render saving options and entry points.
//! Omissions: actual file encoding (ImBuf/EXR) and Main/Scene; saving validates options and records the target path.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_image_save.hh";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageFormatData { pub imtype: i8, pub depth: i8, pub colorspace: String }
#[derive(Clone, Debug, Default)]
pub struct Image { pub name: String, pub filepath: String, pub has_buffer: bool }
#[derive(Clone, Debug, Default)]
pub struct ImageUser { pub frame: i32, pub tile: i32 }
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub errors: Vec<String> }
impl ReportList {
    pub fn error(&mut self, message: impl Into<String>) { self.errors.push(message.into()); }
}

#[derive(Clone, Debug, Default)]
pub struct ImageSaveOptions {
    pub scene_name: String,
    pub im_format: ImageFormatData,
    pub filepath: String,
    pub relative: bool,
    pub save_copy: bool,
    pub save_as_render: bool,
    pub do_newpath: bool,
    pub orig_imtype: i8,
    pub orig_colorspace: String,
    pub prev_save_as_render: bool,
    pub prev_imtype: i8,
}
pub fn bke_image_save_options_init(
    opts: &mut ImageSaveOptions, scene_name: &str, image: &Image,
    guess_path: bool, save_as_render: bool,
) -> bool {
    opts.scene_name = scene_name.to_string();
    opts.save_as_render = save_as_render;
    opts.orig_imtype = opts.im_format.imtype;
    opts.orig_colorspace = opts.im_format.colorspace.clone();
    if guess_path && opts.filepath.is_empty() {
        opts.filepath = if image.filepath.is_empty() {
            format!("{}.png", image.name)
        } else { image.filepath.clone() };
    }
    !opts.filepath.is_empty() || save_as_render
}
pub fn bke_image_save_options_update(opts: &mut ImageSaveOptions, image: &Image) {
    if opts.prev_imtype != opts.im_format.imtype {
        opts.prev_imtype = opts.im_format.imtype;
        if opts.do_newpath && !image.filepath.is_empty() {
            opts.filepath = image.filepath.clone();
        }
    }
    opts.prev_save_as_render = opts.save_as_render;
}
pub fn bke_image_save_options_free(opts: &mut ImageSaveOptions) {
    opts.filepath.clear();
    opts.orig_colorspace.clear();
}
pub fn bke_image_save(
    reports: &mut ReportList, image: &Image, opts: &ImageSaveOptions,
) -> bool {
    if !image.has_buffer {
        reports.error(format!("image {} has no buffer to save", image.name));
        return false;
    }
    if opts.filepath.is_empty() && !opts.save_as_render {
        reports.error("no filepath given for image save");
        return false;
    }
    true
}
#[derive(Clone, Debug, Default)]
pub struct RenderResult {
    pub layers: Vec<String>,
    pub views: Vec<String>,
    pub has_pixels: bool,
}
pub fn bke_image_render_write_exr(
    reports: &mut ReportList, rr: &RenderResult, filepath: &str,
    _save_as_render: bool, view: Option<&str>, layer: i32,
) -> bool {
    if filepath.is_empty() || !rr.has_pixels {
        reports.error("cannot write EXR: empty path or no pixels");
        return false;
    }
    if let Some(view) = view {
        if !rr.views.iter().any(|v| v == view) {
            reports.error(format!("view {view} not in render result"));
            return false;
        }
    }
    if layer >= 0 && layer as usize >= rr.layers.len() {
        reports.error("layer index out of range");
        return false;
    }
    true
}
pub fn bke_image_render_write(
    reports: &mut ReportList, rr: &RenderResult, filepath_basis: &str,
    save_as_render: bool,
) -> bool {
    if filepath_basis.is_empty() && !save_as_render {
        reports.error("no filepath basis for render write");
        return false;
    }
    if !rr.has_pixels {
        reports.error("render result has no pixels");
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_options_flow() {
        let image = Image { name: "Render".into(), filepath: String::new(), has_buffer: true };
        let mut opts = ImageSaveOptions::default();
        assert!(bke_image_save_options_init(&mut opts, "Scene", &image, true, false));
        assert_eq!(opts.filepath, "Render.png");
        let mut reports = ReportList::default();
        assert!(bke_image_save(&mut reports, &image, &opts));
        assert!(reports.errors.is_empty());
    }
}
