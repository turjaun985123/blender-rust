//! Rust equivalent of `source/blender/editors/space_image/space_image.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_image/space_image.cc";

pub const ORIGINAL_LINES: u32 = 1513;

pub const STATUS: &str = "written-partial: GPU region drawing, panels, asset shelf and gizmo internals omitted; space/region/operator/keymap registration and view logic modelled";

pub const SPACE_IMAGE: i32 = 6;

pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_HEADER: i32 = 1;

pub const RGN_TYPE_UI: i32 = 4;
pub const RGN_TYPE_TOOLS: i32 = 5;

pub const RGN_TYPE_TOOL_HEADER: i32 = 12;
pub const RGN_TYPE_ASSET_SHELF: i32 = 14;

pub const RGN_TYPE_ASSET_SHELF_HEADER: i32 = 15;

pub const ND_SPACE_IMAGE: i32 = 4 << 16;

pub const OPERATOR_REGISTRATION_ORDER: &[&str] = &["IMAGE_OT_view_all", "IMAGE_OT_view_pan", "IMAGE_OT_view_selected", "IMAGE_OT_view_center_cursor", "IMAGE_OT_view_cursor_center", "IMAGE_OT_view_zoom", "IMAGE_OT_view_zoom_in", "IMAGE_OT_view_zoom_out", "IMAGE_OT_view_zoom_ratio", "IMAGE_OT_view_zoom_border", "IMAGE_OT_view_ndof", "IMAGE_OT_new", "IMAGE_OT_open", "IMAGE_OT_file_browse", "IMAGE_OT_match_movie_length", "IMAGE_OT_replace", "IMAGE_OT_reload", "IMAGE_OT_save", "IMAGE_OT_save_as", "IMAGE_OT_save_sequence", "IMAGE_OT_save_all_modified", "IMAGE_OT_pack", "IMAGE_OT_unpack", "IMAGE_OT_clipboard_copy", "IMAGE_OT_clipboard_paste", "IMAGE_OT_flip", "IMAGE_OT_rotate_orthogonal", "IMAGE_OT_invert", "IMAGE_OT_resize", "IMAGE_OT_cycle_render_slot", "IMAGE_OT_clear_render_slot", "IMAGE_OT_add_render_slot", "IMAGE_OT_remove_render_slot", "IMAGE_OT_sample", "IMAGE_OT_sample_line", "IMAGE_OT_curves_point_set", "IMAGE_OT_change_frame", "IMAGE_OT_read_viewlayers", "IMAGE_OT_render_border", "IMAGE_OT_clear_render_border", "IMAGE_OT_tile_add", "IMAGE_OT_tile_remove", "IMAGE_OT_tile_fill"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageMode {
View, Paint, Mask, Uv
}

impl ImageMode {
pub fn subtype_name(self) -> &'static str {
match self {
Self::View=>"VIEW", Self::Paint=>"PAINT", Self::Mask=>"MASK", Self::Uv=>"UV"
}

}

}

#[derive(Clone, Debug, PartialEq)]
pub struct SpaceImage {
pub spacetype: i32, pub mode: ImageMode, pub mode_prev: ImageMode, pub image_name: Option<String>, pub show_scopes: bool, pub scopes_dirty: bool, pub cursor: [f32;
2], pub zoom: f32, pub view_offset: [f32;
2], pub render_slot: i32, pub show_render_border: bool
}

impl Default for SpaceImage {
fn default() -> Self {
Self {
spacetype: SPACE_IMAGE, mode: ImageMode::View, mode_prev: ImageMode::View, image_name: None, show_scopes: false, scopes_dirty: false, cursor: [0.0,0.0], zoom: 1.0, view_offset: [0.0,0.0], render_slot: 0, show_render_border: false
}

}

}

impl SpaceImage {

    pub fn create() -> (Self, Vec<RegionDef>) {
(Self::default(), default_regions())
}

    pub fn set_mode(&mut self, mode: ImageMode) {
self.mode_prev = self.mode;
self.mode = mode;

}

    pub fn space_name(&self) -> &'static str {
match self.mode {
ImageMode::Uv=>"UV Editor", ImageMode::Paint=>"Image Paint", _=>"Image"
}

}

    pub fn tag_scopes_refresh(&mut self) {
if self.show_scopes {
self.scopes_dirty = true;

}

}

    pub fn refresh_scene(&mut self, scene_frame_changed: bool) {
if scene_frame_changed {
self.tag_scopes_refresh();

}

}

    pub fn cycle_render_slot(&mut self, slots: i32, direction: i32) {
if slots > 0 {
self.render_slot = (self.render_slot + direction).rem_euclid(slots);

}

}

    pub fn view_all(&mut self, image_w: f32, image_h: f32, region_w: f32, region_h: f32) {

        if image_w > 0.0 && image_h > 0.0 {
self.zoom = (region_w/image_w).min(region_h/image_h);
self.view_offset=[0.0,0.0];

}

}

    pub fn zoom_by(&mut self, factor: f32) {
self.zoom = (self.zoom*factor).clamp(0.001, 100.0);

}

    pub fn center_cursor(&mut self) {
self.view_offset = self.cursor;

}

}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionDef {
pub region_type: i32, pub init: &'static str, pub draw: &'static str, pub listener: &'static str
}

pub fn default_regions() -> Vec<RegionDef> {
vec![
    RegionDef{
region_type:RGN_TYPE_HEADER,init:"image_header_region_init",draw:"image_header_region_draw",listener:"image_header_region_listener"
}
,
    RegionDef{
region_type:RGN_TYPE_ASSET_SHELF,init:"image_asset_shelf_region_init",draw:"asset_shelf_region_draw",listener:"asset_shelf_region_listen"
}
,
    RegionDef{
region_type:RGN_TYPE_ASSET_SHELF_HEADER,init:"asset_shelf_header_region_init",draw:"asset_shelf_header_region",listener:"asset_shelf_header_region_listen"
}
,
    RegionDef{
region_type:RGN_TYPE_TOOL_HEADER,init:"image_header_region_init",draw:"image_tools_header_region_draw",listener:"image_header_region_listener"
}
,
    RegionDef{
region_type:RGN_TYPE_UI,init:"image_buttons_region_init",draw:"image_buttons_region_draw",listener:"image_buttons_region_listener"
}
,
    RegionDef{
region_type:RGN_TYPE_TOOLS,init:"image_tools_region_init",draw:"image_tools_region_draw",listener:"image_tools_region_listener"
}
,
    RegionDef{
region_type:RGN_TYPE_WINDOW,init:"image_main_region_init",draw:"image_main_region_draw",listener:"image_main_region_listener"
}
,
]
}

pub const SPACE_TYPE_CALLBACKS: &[(&str,&str)] = &[("create","image_create"),("free","image_free"),("init","image_init"),("duplicate","image_duplicate"),("operatortypes","image_operatortypes"),("keymap","image_keymap"),("dropboxes","image_dropboxes"),("refresh","image_refresh"),("listener","image_listener"),("context","image_context"),("gizmos","image_widgets"),("id_remap","image_id_remap"),("foreach_id","image_foreach_id"),("blend_read_data","image_space_blend_read_data"),("blend_write","image_space_blend_write")];

pub const KEYMAPS: &[(&str,i32,i32)] = &[("Image Generic",SPACE_IMAGE,RGN_TYPE_WINDOW),("Image",SPACE_IMAGE,RGN_TYPE_WINDOW)];

pub const GIZMO_GROUPS: &[&str] = &["IMAGE_GGT_gizmo2d","IMAGE_GGT_gizmo2d_translate","IMAGE_GGT_gizmo2d_resize","IMAGE_GGT_gizmo2d_rotate","IMAGE_GGT_navigate","IMAGE_GGT_compositor_box_mask","IMAGE_GGT_compositor_crop","IMAGE_GGT_compositor_glare","IMAGE_GGT_compositor_corner_pin","IMAGE_GGT_compositor_ellipse_mask","IMAGE_GGT_compositor_split","IMAGE_GGT_compositor_translate","IMAGE_GGT_compositor_transform","IMAGE_GGT_compositor_scale"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifyCategory {
Space, Image, Scene, Other
}

pub fn listener_action(cat: NotifyCategory, data: i32) -> &'static str {

    match cat {
NotifyCategory::Space if data==ND_SPACE_IMAGE=>"tag_redraw", NotifyCategory::Image=>"tag_redraw_and_scopes", NotifyCategory::Scene=>"refresh_user", _=>"ignore"
}

}

pub fn dropbox_poll(has_image_file: bool) -> bool {
has_image_file
}

#[cfg(test)] mod tests {
use super::*;

    #[test] fn registration_and_regions() {
assert_eq!(OPERATOR_REGISTRATION_ORDER.len(),43);
assert_eq!(default_regions().len(),7);
assert_eq!(SPACE_IMAGE,6);

}

    #[test] fn view_math() {
let mut s=SpaceImage::default();
s.view_all(100.0,50.0,200.0,200.0);
assert_eq!(s.zoom,2.0);
s.cycle_render_slot(4,-1);
assert_eq!(s.render_slot,3);

}

}
