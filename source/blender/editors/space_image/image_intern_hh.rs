//! Internal interface shared between the image editor translation units:
//! draw helpers, operator polls and operator registration entry points.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_image/image_intern.hh";
pub const ORIGINAL_LINES: u32 = 103;
pub const STATUS: &str = "written";

/// Opaque handles for the forward-declared types of the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ARegion(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ARegionType(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageUserRef(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpaceImageRef(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BContext(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BNodeTree(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WmOperatorType(pub u64);

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}
impl Rctf {
    pub fn width(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn height(&self) -> f32 {
        self.ymax - self.ymin
    }
    pub fn is_empty(&self) -> bool {
        self.width() <= 0.0 || self.height() <= 0.0
    }
}

/// Context directory exposed for documentation lookup.
pub const IMAGE_CONTEXT_DIR: &[&str] = &["space_data", "image", "edit_image"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawHelper {
    MainHelpers,
    Cache,
    SampleLine,
    UvCustomRegion,
}
impl DrawHelper {
    pub const ALL: [Self; 4] =
        [Self::MainHelpers, Self::Cache, Self::SampleLine, Self::UvCustomRegion];
    pub fn symbol_name(self) -> &'static str {
        match self {
            Self::MainHelpers => "draw_image_main_helpers",
            Self::Cache => "draw_image_cache",
            Self::SampleLine => "draw_image_sample_line",
            Self::UvCustomRegion => "draw_image_uv_custom_region",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImagePoll {
    MainRegion,
    SpaceImage,
    ViewCenterCursor,
}
impl ImagePoll {
    pub fn symbol_name(self) -> &'static str {
        match self {
            Self::MainRegion => "space_image_main_region_poll",
            Self::SpaceImage => "space_image_poll",
            Self::ViewCenterCursor => "space_image_view_center_cursor_poll",
        }
    }
}

pub const VIEW_OPERATORS: &[&str] = &[
    "IMAGE_OT_view_all",
    "IMAGE_OT_view_pan",
    "IMAGE_OT_view_selected",
    "IMAGE_OT_view_center_cursor",
    "IMAGE_OT_view_cursor_center",
    "IMAGE_OT_view_zoom",
    "IMAGE_OT_view_zoom_in",
    "IMAGE_OT_view_zoom_out",
    "IMAGE_OT_view_zoom_ratio",
    "IMAGE_OT_view_zoom_border",
];
/// Registered only when NDOF input support is compiled in.
pub const NDOF_OPERATOR: &str = "IMAGE_OT_view_ndof";
pub const FILE_OPERATORS: &[&str] = &[
    "IMAGE_OT_new",
    "IMAGE_OT_open",
    "IMAGE_OT_file_browse",
    "IMAGE_OT_match_movie_length",
    "IMAGE_OT_replace",
    "IMAGE_OT_reload",
    "IMAGE_OT_save",
    "IMAGE_OT_save_as",
    "IMAGE_OT_save_sequence",
    "IMAGE_OT_save_all_modified",
    "IMAGE_OT_pack",
    "IMAGE_OT_unpack",
    "IMAGE_OT_clipboard_copy",
    "IMAGE_OT_clipboard_paste",
];
pub const EDIT_OPERATORS: &[&str] =
    &["IMAGE_OT_flip", "IMAGE_OT_rotate_orthogonal", "IMAGE_OT_invert", "IMAGE_OT_resize"];
pub const RENDER_SLOT_OPERATORS: &[&str] = &[
    "IMAGE_OT_cycle_render_slot",
    "IMAGE_OT_clear_render_slot",
    "IMAGE_OT_add_render_slot",
    "IMAGE_OT_remove_render_slot",
];
pub const SAMPLE_OPERATORS: &[&str] =
    &["IMAGE_OT_sample", "IMAGE_OT_sample_line", "IMAGE_OT_curves_point_set"];
pub const MISC_OPERATORS: &[&str] = &[
    "IMAGE_OT_change_frame",
    "IMAGE_OT_read_viewlayers",
    "IMAGE_OT_render_border",
    "IMAGE_OT_clear_render_border",
];
pub const TILE_OPERATORS: &[&str] =
    &["IMAGE_OT_tile_add", "IMAGE_OT_tile_remove", "IMAGE_OT_tile_fill"];

pub fn operator_registrations(with_ndof: bool) -> Vec<&'static str> {
    let mut out = Vec::new();
    out.extend_from_slice(VIEW_OPERATORS);
    if with_ndof {
        out.push(NDOF_OPERATOR);
    }
    for group in [
        FILE_OPERATORS,
        EDIT_OPERATORS,
        RENDER_SLOT_OPERATORS,
        SAMPLE_OPERATORS,
        MISC_OPERATORS,
        TILE_OPERATORS,
    ] {
        out.extend_from_slice(group);
    }
    out
}

pub const BUTTONS_REGISTER_SYMBOL: &str = "image_buttons_register";

pub trait ImageIntern {
    fn draw_main_helpers(&mut self, ctx: BContext, region: ARegion);
    fn draw_cache(&mut self, ctx: BContext, region: ARegion);
    fn draw_sample_line(&mut self, space: SpaceImageRef);
    fn draw_uv_custom_region(&mut self, region: ARegion, custom: Rctf);
    fn poll(&self, poll: ImagePoll, ctx: BContext) -> bool;
    fn register_buttons(&mut self, region_type: ARegionType);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn operator_table() {
        let with = operator_registrations(true);
        assert_eq!(with.len(), 41);
        assert_eq!(operator_registrations(false).len(), 40);
        let uniq: HashSet<_> = with.iter().collect();
        assert_eq!(uniq.len(), with.len());
        assert!(with.iter().all(|s| s.starts_with("IMAGE_OT_")));
    }
    #[test]
    fn rect() {
        let r = Rctf { xmin: 0.0, xmax: 2.0, ymin: -1.0, ymax: 1.0 };
        assert_eq!((r.width(), r.height()), (2.0, 2.0));
        assert!(Rctf::default().is_empty());
    }
}
