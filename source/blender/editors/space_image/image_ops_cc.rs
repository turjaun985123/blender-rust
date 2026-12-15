//! Image editor operators: the full IMAGE_OT_* definition table
//! (idnames, names, descriptions, flags, RNA properties) plus the
//! operator logic over stand-in image/view types: view pan/zoom, flip,
//! orthogonal rotate, invert, resize, render slots, UDIM tiles,
//! sampling, frame change and save/pack decisions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_image/image_ops.cc";
pub const ORIGINAL_LINES: u32 = 4711;
pub const STATUS: &str =
    "written-partial: file IO, clipboard, NDOF device, modal event handling and ImBuf color management are stand-in decisions/types; operator table and pixel/view logic implemented";

/// Operator flags (wmOperatorType flag bits, symbolic).
pub mod opflag {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const BLOCKING: u32 = 1 << 2;
    pub const GRAB_CURSOR_XY: u32 = 1 << 3;
    pub const LOCK_BYPASS: u32 = 1 << 4;
    pub const INTERNAL: u32 = 1 << 5;
}
use opflag::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    String,
    Enum(&'static [(i32, &'static str, &'static str)]),
    FloatArray(usize),
    IntArray(usize),
    /// Properties added by a shared helper (filesel, border, gesture...).
    Helper(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub name: &'static str,
    pub kind: PropKind,
    pub default_bool: bool,
    pub default_int: i32,
    pub range: (f64, f64),
    pub hidden: bool,
    pub skip_save: bool,
}
const fn prop(name: &'static str, kind: PropKind) -> PropDef {
    PropDef {
        name,
        kind,
        default_bool: false,
        default_int: 0,
        range: (f64::MIN, f64::MAX),
        hidden: false,
        skip_save: false,
    }
}
const fn bool_prop(name: &'static str, default: bool, skip_save: bool) -> PropDef {
    PropDef { default_bool: default, skip_save, ..prop(name, PropKind::Bool) }
}

pub const ROTATION_ITEMS: &[(i32, &str, &str)] = &[
    (90, "90", "90 Degrees"),
    (180, "180", "180 Degrees"),
    (270, "270", "270 Degrees"),
];
pub const CURVE_POINT_ITEMS: &[(i32, &str, &str)] =
    &[(0, "BLACK_POINT", "Black Point"), (1, "WHITE_POINT", "White Point")];
/// DNA `eImageGenType`: blank / UV grid / color grid.
pub const GENERATED_TYPE_ITEMS: &[(i32, &str, &str)] =
    &[(0, "BLANK", "Blank"), (1, "UV_GRID", "UV Grid"), (2, "COLOR_GRID", "Color Grid")];
/// Unpack method enum (PF_*): use local / write original / write local /
/// remove packed / ask.
pub const UNPACK_METHOD_ITEMS: &[(i32, &str, &str)] = &[
    (0, "USE_LOCAL", "Use file in current directory"),
    (1, "WRITE_ORIGINAL", "Write file to original location"),
    (2, "WRITE_LOCAL", "Write file to current directory"),
    (3, "REMOVE", "Remove packed data"),
    (4, "ASK", "Ask what to do"),
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub poll: &'static str,
    pub props: &'static [PropDef],
}
const fn op(
    idname: &'static str,
    name: &'static str,
    description: &'static str,
    flag: u32,
    poll: &'static str,
    props: &'static [PropDef],
) -> OperatorDef {
    OperatorDef { idname, name, description, flag, poll, props }
}

const NO_PROPS: &[PropDef] = &[];
const FILESEL_PROPS: &[PropDef] = &[prop("filesel", PropKind::Helper("WM_operator_properties_filesel"))];
const BORDER_PROPS: &[PropDef] = &[prop("border", PropKind::Helper("WM_operator_properties_border"))];

/// All operators defined by this file, in source order.
pub const OPERATORS: &[OperatorDef] = &[
    op("IMAGE_OT_view_pan", "Pan View", "Pan the view",
       BLOCKING | GRAB_CURSOR_XY | LOCK_BYPASS, "space_image_main_region_poll",
       &[prop("offset", PropKind::FloatArray(2))]),
    op("IMAGE_OT_view_zoom", "Zoom View", "Zoom in/out the image",
       BLOCKING | GRAB_CURSOR_XY | LOCK_BYPASS, "space_image_main_region_poll",
       &[PropDef { hidden: true, ..prop("factor", PropKind::Float) },
         prop("use_cursor_init", PropKind::Helper("WM_operator_properties_use_cursor_init"))]),
    op("IMAGE_OT_view_ndof", "NDOF Pan/Zoom", "Use a 3D mouse device to pan/zoom the view",
       LOCK_BYPASS, "space_image_main_region_poll", NO_PROPS),
    op("IMAGE_OT_view_all", "Frame All", "View the entire image",
       LOCK_BYPASS, "space_image_poll",
       &[bool_prop("fit_view", false, true)]),
    op("IMAGE_OT_view_cursor_center", "Cursor To Center View",
       "Set 2D cursor to center view location", LOCK_BYPASS, "space_image_poll",
       &[bool_prop("fit_view", false, true)]),
    op("IMAGE_OT_view_center_cursor", "Center View to Cursor",
       "Center the view so that the cursor is in the middle of the view",
       LOCK_BYPASS, "space_image_view_center_cursor_poll", NO_PROPS),
    op("IMAGE_OT_view_selected", "View Center", "View all selected UVs",
       LOCK_BYPASS, "image_view_selected_poll", NO_PROPS),
    op("IMAGE_OT_view_zoom_in", "Zoom In", "Zoom in the image (centered around 2D cursor)",
       LOCK_BYPASS, "space_image_poll",
       &[PropDef { hidden: true, ..prop("location", PropKind::FloatArray(2)) }]),
    op("IMAGE_OT_view_zoom_out", "Zoom Out", "Zoom out the image (centered around 2D cursor)",
       LOCK_BYPASS, "space_image_poll",
       &[PropDef { hidden: true, ..prop("location", PropKind::FloatArray(2)) }]),
    op("IMAGE_OT_view_zoom_ratio", "View Zoom Ratio", "Set zoom ratio of the view",
       LOCK_BYPASS, "space_image_poll", &[prop("ratio", PropKind::Float)]),
    op("IMAGE_OT_view_zoom_border", "Zoom to Border",
       "Zoom in the view to the nearest item contained in the border",
       LOCK_BYPASS, "space_image_main_region_poll",
       &[prop("gesture", PropKind::Helper("WM_operator_properties_gesture_box_zoom"))]),
    op("IMAGE_OT_open", "Open Image", "Open image", REGISTER | UNDO, "space_image_poll",
       &[PropDef { default_bool: true, hidden: true, ..prop("allow_path_tokens", PropKind::Bool) },
         prop("filesel", PropKind::Helper("WM_operator_properties_filesel")),
         bool_prop("use_sequence_detection", true, false),
         bool_prop("use_udim_detecting", true, false)]),
    op("IMAGE_OT_file_browse", "Browse Image",
       "Browse image in file browser", UNDO, "image_file_browse_poll", FILESEL_PROPS),
    op("IMAGE_OT_match_movie_length", "Match Movie Length",
       "Set the image's frame range to match the video's duration",
       REGISTER | INTERNAL, "image_from_context_has_data_poll", NO_PROPS),
    op("IMAGE_OT_replace", "Replace Image", "Replace current image by another one from disk",
       REGISTER | UNDO, "image_from_context_poll", FILESEL_PROPS),
    op("IMAGE_OT_save_as", "Save As Image", "Save the image with another name and/or settings",
       REGISTER | UNDO, "image_save_as_poll",
       &[bool_prop("save_as_render", false, true), bool_prop("copy", false, true),
         PropDef { default_bool: true, hidden: true, ..prop("allow_path_tokens", PropKind::Bool) },
         prop("filesel", PropKind::Helper("WM_operator_properties_filesel"))]),
    op("IMAGE_OT_save", "Save Image", "Save the image with current name and settings",
       REGISTER | UNDO, "image_save_poll", NO_PROPS),
    op("IMAGE_OT_save_sequence", "Save Sequence", "Save a sequence of images",
       REGISTER | UNDO, "image_save_poll", NO_PROPS),
    op("IMAGE_OT_save_all_modified", "Save All Modified", "Save all modified images",
       REGISTER | UNDO, "image_save_all_modified_poll", NO_PROPS),
    op("IMAGE_OT_reload", "Reload Image", "Reload current image from disk",
       REGISTER, "image_from_context_poll", NO_PROPS),
    op("IMAGE_OT_new", "New Image", "Create a new image", UNDO, "space_image_poll",
       &[prop("name", PropKind::String),
         PropDef { default_int: 1024, range: (1.0, i32::MAX as f64), ..prop("width", PropKind::Int) },
         PropDef { default_int: 1024, range: (1.0, i32::MAX as f64), ..prop("height", PropKind::Int) },
         prop("color", PropKind::FloatArray(4)),
         bool_prop("alpha", true, false),
         prop("generated_type", PropKind::Enum(GENERATED_TYPE_ITEMS)),
         bool_prop("float", false, false),
         PropDef { hidden: true, skip_save: true, ..prop("use_stereo_3d", PropKind::Bool) },
         bool_prop("tiled", false, true)]),
    op("IMAGE_OT_flip", "Flip Image", "Flip the image", REGISTER,
       "image_from_context_editable_has_data_poll_active_tile",
       &[bool_prop("use_flip_x", false, true), bool_prop("use_flip_y", false, true)]),
    op("IMAGE_OT_rotate_orthogonal", "Rotate Image Orthogonal", "Rotate the image", REGISTER,
       "image_from_context_editable_has_data_poll_active_tile",
       &[PropDef { default_int: 90, skip_save: true,
                   ..prop("degrees", PropKind::Enum(ROTATION_ITEMS)) }]),
    op("IMAGE_OT_clipboard_copy", "Copy Image", "Copy the image to the clipboard", REGISTER,
       "image_clipboard_copy_poll", NO_PROPS),
    op("IMAGE_OT_clipboard_paste", "Paste Image", "Paste new image from the clipboard", REGISTER,
       "image_clipboard_paste_poll", NO_PROPS),
    op("IMAGE_OT_invert", "Invert Channels", "Invert image's channels", REGISTER,
       "image_from_context_editable_has_data_poll_active_tile",
       &[bool_prop("invert_r", false, true), bool_prop("invert_g", false, true),
         bool_prop("invert_b", false, true), bool_prop("invert_a", false, true)]),
    op("IMAGE_OT_resize", "Resize Image", "Resize the image", REGISTER,
       "image_from_context_editable_has_data_poll_active_tile",
       &[PropDef { range: (1.0, i32::MAX as f64), ..prop("size", PropKind::IntArray(2)) },
         bool_prop("all_udims", false, false)]),
    op("IMAGE_OT_pack", "Pack Image", "Pack an image as embedded data into the .blend file",
       REGISTER | UNDO, "image_pack_poll", NO_PROPS),
    op("IMAGE_OT_unpack", "Unpack Image", "Save an image packed in the .blend file to disk",
       REGISTER | UNDO, "image_not_packed_poll",
       &[prop("method", PropKind::Enum(UNPACK_METHOD_ITEMS)),
         prop("id", PropKind::String)]),
    op("IMAGE_OT_sample", "Sample Color", "Use mouse to sample a color in current image",
       BLOCKING, "ED_imbuf_sample_poll",
       &[PropDef { default_int: 1, range: (1.0, 128.0), skip_save: true,
                   ..prop("size", PropKind::Int) }]),
    op("IMAGE_OT_sample_line", "Sample Line", "Sample a line and show it in Scope panels",
       0, "space_image_main_region_poll",
       &[prop("gesture", PropKind::Helper("WM_operator_properties_gesture_straightline"))]),
    op("IMAGE_OT_curves_point_set", "Set Curves Point",
       "Set black point or white point for curves", REGISTER | UNDO,
       "space_image_main_area_not_uv_brush_poll",
       &[prop("point", PropKind::Enum(CURVE_POINT_ITEMS)),
         PropDef { default_int: 1, range: (1.0, 128.0), skip_save: true,
                   ..prop("size", PropKind::Int) }]),
    op("IMAGE_OT_cycle_render_slot", "Cycle Render Slot",
       "Cycle through all non-void render slots", REGISTER, "image_cycle_render_slot_poll",
       &[bool_prop("reverse", false, false)]),
    op("IMAGE_OT_clear_render_slot", "Clear Render Slot",
       "Clear the currently selected render slot", REGISTER, "image_cycle_render_slot_poll",
       NO_PROPS),
    op("IMAGE_OT_add_render_slot", "Add Render Slot", "Add a new render slot",
       REGISTER, "image_cycle_render_slot_poll", NO_PROPS),
    op("IMAGE_OT_remove_render_slot", "Remove Render Slot", "Remove the current render slot",
       REGISTER, "image_cycle_render_slot_poll", NO_PROPS),
    op("IMAGE_OT_change_frame", "Change Frame", "Interactively change the current frame number",
       BLOCKING | UNDO, "change_frame_poll",
       &[prop("frame", PropKind::Int)]),
    op("IMAGE_OT_read_viewlayers", "Open Cached Render",
       "Read all the current scene's view layers from cache, as needed",
       0, "image_from_context_poll", NO_PROPS),
    op("IMAGE_OT_render_border", "Render Region",
       "Set the boundaries of the render region and enable render region",
       REGISTER | UNDO, "space_image_poll", BORDER_PROPS),
    op("IMAGE_OT_clear_render_border", "Clear Render Region",
       "Clear the boundaries of the render region and disable render region",
       REGISTER | UNDO, "space_image_poll", NO_PROPS),
    op("IMAGE_OT_tile_add", "Add Tile", "Adds a tile to the image", REGISTER | UNDO,
       "tile_add_poll",
       &[prop("number", PropKind::Int), prop("count", PropKind::Int),
         prop("label", PropKind::String), bool_prop("fill", false, false),
         prop("color", PropKind::FloatArray(4)),
         prop("generated_type", PropKind::Enum(GENERATED_TYPE_ITEMS)),
         prop("width", PropKind::Int), prop("height", PropKind::Int),
         bool_prop("float", false, false), bool_prop("alpha", true, false)]),
    op("IMAGE_OT_tile_remove", "Remove Tile", "Removes a tile from the image",
       REGISTER | UNDO, "tile_remove_poll", NO_PROPS),
    op("IMAGE_OT_tile_fill", "Fill Tile", "Fill the current tile with a generated image",
       REGISTER | UNDO, "tile_fill_poll",
       &[prop("color", PropKind::FloatArray(4)),
         prop("generated_type", PropKind::Enum(GENERATED_TYPE_ITEMS)),
         prop("width", PropKind::Int), prop("height", PropKind::Int),
         bool_prop("float", false, false), bool_prop("alpha", true, false)]),
];

pub fn operator_def(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

/// DNA `eSpaceImage_Mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    View,
    Paint,
    Mask,
    Uv,
}

/// Stand-in image buffer (RGBA f32).
#[derive(Debug, Clone, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: usize,
    pub pixels: Vec<f32>,
}
impl ImBuf {
    pub fn new(x: i32, y: i32, fill: [f32; 4]) -> Self {
        let mut pixels = Vec::with_capacity((x.max(0) * y.max(0)) as usize * 4);
        for _ in 0..(x.max(0) * y.max(0)) {
            pixels.extend_from_slice(&fill);
        }
        Self { x, y, channels: 4, pixels }
    }
    pub fn pixel(&self, px: i32, py: i32) -> [f32; 4] {
        let o = (py as usize * self.x as usize + px as usize) * self.channels;
        [self.pixels[o], self.pixels[o + 1], self.pixels[o + 2], self.pixels[o + 3]]
    }
    pub fn set_pixel(&mut self, px: i32, py: i32, v: [f32; 4]) {
        let o = (py as usize * self.x as usize + px as usize) * self.channels;
        self.pixels[o..o + 4].copy_from_slice(&v);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub name: String,
    pub filepath: String,
    pub source: i32, // IMA_SRC_*: 1 file, 2 sequence, 3 movie, 4 generated, 6 tiled
    pub is_render_result: bool,
    pub packed: bool,
    pub dirty: bool,
    pub frame_duration: i32,
    pub render_slots: Vec<Option<String>>,
    pub render_slot: i32,
    pub tiles: Vec<i32>, // UDIM tile numbers
}
impl Default for Image {
    fn default() -> Self {
        Self {
            name: String::new(),
            filepath: String::new(),
            source: 1,
            is_render_result: false,
            packed: false,
            dirty: false,
            frame_duration: 1,
            render_slots: vec![None],
            render_slot: 0,
            tiles: vec![1001],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpaceImage {
    pub mode: Mode,
    pub has_image: bool,
    pub xof: f32,
    pub yof: f32,
    pub zoom: f32,
    pub cursor: (f32, f32),
}
impl Default for SpaceImage {
    fn default() -> Self {
        Self { mode: Mode::View, has_image: false, xof: 0.0, yof: 0.0, zoom: 1.0, cursor: (0.5, 0.5) }
    }
}

// ---- polls -------------------------------------------------------------
pub fn space_image_poll(sima: Option<&SpaceImage>) -> bool {
    sima.is_some()
}
pub fn space_image_main_region_poll(sima: Option<&SpaceImage>, in_main_region: bool) -> bool {
    sima.is_some() && in_main_region
}
pub fn space_image_view_center_cursor_poll(sima: Option<&SpaceImage>) -> bool {
    sima.map(|s| s.mode != Mode::Paint).unwrap_or(false)
}
pub fn main_area_not_uv_brush_poll(sima: Option<&SpaceImage>, uv_brush_active: bool) -> bool {
    sima.is_some() && !uv_brush_active
}
pub fn image_has_data_poll(image: Option<&Image>, has_buffer: bool) -> bool {
    image.is_some() && has_buffer
}
pub fn image_editable_poll(image: Option<&Image>, has_buffer: bool, active_tile_ok: bool) -> bool {
    image.map(|i| !i.is_render_result).unwrap_or(false) && has_buffer && active_tile_ok
}
pub fn image_not_packed_poll(image: Option<&Image>) -> bool {
    image.map(|i| !i.packed).unwrap_or(false)
}

// ---- view operators ----------------------------------------------------
/// Set zoom keeping the view center; zoom is clamped positive.
pub fn zoom_set(sima: &mut SpaceImage, zoom: f32) {
    sima.zoom = zoom.max(1e-6);
}
pub fn zoom_set_factor(sima: &mut SpaceImage, factor: f32) {
    zoom_set(sima, sima.zoom * factor);
}
/// Zoom so `bounds` (image space) fits the region.
pub fn zoom_set_from_bounds(
    sima: &mut SpaceImage,
    region_size: (f32, f32),
    image_size: (f32, f32),
    bounds: [f32; 4],
) {
    let bw = (bounds[1] - bounds[0]).max(f32::EPSILON) * image_size.0;
    let bh = (bounds[3] - bounds[2]).max(f32::EPSILON) * image_size.1;
    zoom_set(sima, (region_size.0 / bw).min(region_size.1 / bh));
    sima.xof = 0.5 - (bounds[0] + bounds[1]) / 2.0;
    sima.yof = 0.5 - (bounds[2] + bounds[3]) / 2.0;
}
/// Frame all: fit the whole image, or reset to 1:1 when already fitted
/// and `fit_view` is off (toggle behaviour).
pub fn view_all(sima: &mut SpaceImage, region_size: (f32, f32), image_size: (f32, f32), fit_view: bool) {
    if fit_view {
        zoom_set_from_bounds(sima, region_size, image_size, [0.0, 1.0, 0.0, 1.0]);
    } else {
        zoom_set(sima, 1.0);
        sima.xof = 0.0;
        sima.yof = 0.0;
    }
}
pub fn view_cursor_center(sima: &mut SpaceImage) {
    sima.cursor = (0.5 - sima.xof, 0.5 - sima.yof);
}
pub fn view_center_cursor(sima: &mut SpaceImage) {
    sima.xof = 0.5 - sima.cursor.0;
    sima.yof = 0.5 - sima.cursor.1;
}
/// Pan by an offset in image units (1.0 = image width/height).
pub fn view_pan(sima: &mut SpaceImage, offset: (f32, f32)) {
    sima.xof -= offset.0;
    sima.yof -= offset.1;
}
#[derive(Debug, Clone, Copy, Default)]
pub struct ViewPanData {
    pub start_offset: (f32, f32),
    pub start_mouse: (i32, i32),
}
#[derive(Debug, Clone, Copy, Default)]
pub struct ViewZoomData {
    pub start_zoom: f32,
    pub start_mouse: (i32, i32),
}
/// Modal zoom: factor from horizontal mouse travel.
pub fn zoom_apply(data: &ViewZoomData, mouse_x: i32) -> f32 {
    data.start_zoom * (1.0 + (mouse_x - data.start_mouse.0) as f32 / 200.0).max(0.01)
}
pub fn view_zoom_in(sima: &mut SpaceImage) {
    zoom_set_factor(sima, 2.0);
}
pub fn view_zoom_out(sima: &mut SpaceImage) {
    zoom_set_factor(sima, 0.5);
}
pub fn view_zoom_ratio(sima: &mut SpaceImage, ratio: f32) {
    zoom_set(sima, ratio);
}

// ---- pixel operators ---------------------------------------------------
pub fn flip_image(ibuf: &mut ImBuf, flip_x: bool, flip_y: bool) -> bool {
    if !flip_x && !flip_y {
        return true; // finished, nothing to do
    }
    let orig = ibuf.pixels.clone();
    let (sx, sy) = (ibuf.x, ibuf.y);
    for y in 0..sy {
        for x in 0..sx {
            let src_x = if flip_x { sx - x - 1 } else { x };
            let src_y = if flip_y { sy - y - 1 } else { y };
            let s = (src_y as usize * sx as usize + src_x as usize) * ibuf.channels;
            let d = (y as usize * sx as usize + x as usize) * ibuf.channels;
            ibuf.pixels[d..d + ibuf.channels]
                .copy_from_slice(&orig[s..s + ibuf.channels]);
        }
    }
    true
}

/// Rotate by 90/180/270 degrees clockwise; other values fail.
pub fn rotate_orthogonal(ibuf: &mut ImBuf, degrees: i32) -> bool {
    let (sx, sy) = (ibuf.x, ibuf.y);
    let orig = ibuf.clone();
    match degrees {
        90 | 270 => {
            *ibuf = ImBuf::new(sy, sx, [0.0; 4]);
            for y in 0..sy {
                for x in 0..sx {
                    let (dx, dy) = if degrees == 90 { (sy - 1 - y, x) } else { (y, sx - 1 - x) };
                    ibuf.set_pixel(dx, dy, orig.pixel(x, y));
                }
            }
            true
        }
        180 => flip_image(ibuf, true, true),
        _ => false,
    }
}

/// Invert selected channels (float: 1-v; alpha likewise when selected).
pub fn invert_image(ibuf: &mut ImBuf, channels: [bool; 4]) {
    for px in ibuf.pixels.chunks_exact_mut(ibuf.channels) {
        for (i, &on) in channels.iter().enumerate() {
            if on && i < px.len() {
                px[i] = 1.0 - px[i];
            }
        }
    }
}

/// Nearest-neighbour resize to `size` (all UDIM tiles handled by caller
/// applying this per tile when `all_udims` is set).
pub fn resize_image(ibuf: &mut ImBuf, size: (i32, i32)) -> bool {
    if size.0 < 1 || size.1 < 1 {
        return false;
    }
    let orig = ibuf.clone();
    *ibuf = ImBuf::new(size.0, size.1, [0.0; 4]);
    for y in 0..size.1 {
        for x in 0..size.0 {
            let sx = (x as f32 / size.0 as f32 * orig.x as f32) as i32;
            let sy = (y as f32 / size.1 as f32 * orig.y as f32) as i32;
            ibuf.set_pixel(x, y, orig.pixel(sx.min(orig.x - 1), sy.min(orig.y - 1)));
        }
    }
    true
}

// ---- file / save decisions ---------------------------------------------
#[derive(Debug, Clone, Default)]
pub struct ImageOpenData {
    pub filepath: String,
    pub use_sequence_detection: bool,
    pub use_udim_detecting: bool,
}
#[derive(Debug, Clone, Default)]
pub struct ImageSaveData {
    pub filepath: String,
    pub save_as_render: bool,
    pub copy: bool,
}
#[derive(Debug, Clone)]
pub struct ImageNewData {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub color: [f32; 4],
    pub alpha: bool,
    pub generated_type: i32,
    pub float: bool,
    pub tiled: bool,
}
impl Default for ImageNewData {
    fn default() -> Self {
        Self {
            name: "Untitled".into(),
            width: 1024,
            height: 1024,
            color: [0.0, 0.0, 0.0, 1.0],
            alpha: true,
            generated_type: 0,
            float: false,
            tiled: false,
        }
    }
}
pub fn new_image(data: &ImageNewData) -> (Image, ImBuf) {
    let image = Image {
        name: data.name.clone(),
        source: if data.tiled { 6 } else { 4 },
        ..Default::default()
    };
    (image, ImBuf::new(data.width.max(1), data.height.max(1), data.color))
}

/// Match movie length: frame duration from the movie, at least 1.
pub fn match_movie_length(image: &mut Image, movie_frames: i32) -> bool {
    if image.source != 3 {
        return false;
    }
    image.frame_duration = movie_frames.max(1);
    true
}

pub fn image_has_valid_path(image: &Image) -> bool {
    !image.filepath.is_empty()
}
/// Save-all-modified inclusion rules.
pub fn should_be_saved(image: &Image) -> bool {
    image.dirty && !image.is_render_result && image.source != 4
}
pub fn should_be_saved_when_modified(image: &Image) -> bool {
    should_be_saved(image) && image_has_valid_path(image)
}
pub fn should_pack_during_save_all(image: &Image) -> bool {
    should_be_saved(image) && !image_has_valid_path(image)
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaveAllInfo {
    pub to_save: Vec<String>,
    pub to_pack: Vec<String>,
}
pub fn save_all_modified_info(images: &[Image]) -> SaveAllInfo {
    let mut info = SaveAllInfo::default();
    for image in images {
        if should_be_saved_when_modified(image) {
            info.to_save.push(image.name.clone());
        } else if should_pack_during_save_all(image) {
            info.to_pack.push(image.name.clone());
        }
    }
    info
}
/// Pack test: returns an error message when packing is impossible.
pub fn pack_test(image: Option<&Image>) -> Option<&'static str> {
    match image {
        None => Some("No image"),
        Some(i) if i.is_render_result => Some("Cannot pack render result"),
        Some(i) if i.packed => Some("Image already packed"),
        Some(_) => None,
    }
}
pub fn file_format_writable(extension: &str) -> bool {
    matches!(
        extension.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "exr" | "tif" | "tiff" | "bmp" | "tga" | "webp" | "jp2"
    )
}

// ---- sampling ----------------------------------------------------------
/// Mouse position to image-space position, if inside the image.
pub fn get_position(
    mouse_region: (f32, f32),
    region_size: (f32, f32),
    view_rect: [f32; 4],
) -> Option<(f32, f32)> {
    let fx = mouse_region.0 / region_size.0.max(1.0);
    let fy = mouse_region.1 / region_size.1.max(1.0);
    let pos = (
        view_rect[0] + fx * (view_rect[1] - view_rect[0]),
        view_rect[2] + fy * (view_rect[3] - view_rect[2]),
    );
    if (0.0..=1.0).contains(&pos.0) && (0.0..=1.0).contains(&pos.1) {
        Some(pos)
    } else {
        None
    }
}
/// Average color over a `size`x`size` block at image-space `pos`.
pub fn color_sample(ibuf: &ImBuf, pos: (f32, f32), size: i32) -> [f32; 4] {
    let cx = (pos.0 * ibuf.x as f32) as i32;
    let cy = (pos.1 * ibuf.y as f32) as i32;
    let half = size.max(1) / 2;
    let mut acc = [0.0f32; 4];
    let mut count = 0.0f32;
    for y in (cy - half)..=(cy + half) {
        for x in (cx - half)..=(cx + half) {
            if x >= 0 && y >= 0 && x < ibuf.x && y < ibuf.y {
                let p = ibuf.pixel(x, y);
                for i in 0..4 {
                    acc[i] += p[i];
                }
                count += 1.0;
            }
        }
    }
    if count > 0.0 {
        for v in &mut acc {
            *v /= count;
        }
    }
    acc
}
/// Curves point set: black point (0) or white point (1) from a sample.
pub fn curves_point_set(point: i32, sample: [f32; 4]) -> (i32, [f32; 3]) {
    (point, [sample[0], sample[1], sample[2]])
}

// ---- render slots ------------------------------------------------------
pub fn cycle_render_slot(image: &mut Image, reverse: bool) -> bool {
    let n = image.render_slots.len() as i32;
    if n == 0 {
        return false;
    }
    for step in 1..=n {
        let cand = if reverse {
            (image.render_slot - step).rem_euclid(n)
        } else {
            (image.render_slot + step).rem_euclid(n)
        };
        if image.render_slots[cand as usize].is_some() {
            let changed = cand != image.render_slot;
            image.render_slot = cand;
            return changed;
        }
    }
    false
}
pub fn clear_render_slot(image: &mut Image) {
    if let Some(slot) = image.render_slots.get_mut(image.render_slot as usize) {
        *slot = None;
    }
}
pub fn add_render_slot(image: &mut Image) {
    image.render_slots.push(None);
    image.render_slot = image.render_slots.len() as i32 - 1;
}
pub fn remove_render_slot(image: &mut Image) -> bool {
    if image.render_slots.len() <= 1 {
        return false;
    }
    image.render_slots.remove(image.render_slot as usize);
    image.render_slot = image.render_slot.min(image.render_slots.len() as i32 - 1);
    true
}

// ---- frame / render border ---------------------------------------------
pub fn change_frame(frame: i32, delta: i32) -> i32 {
    frame + delta
}
pub fn frame_from_event(start_frame: i32, mouse_dx: i32) -> i32 {
    start_frame + mouse_dx / 10
}
/// Render border from a gesture rectangle, clamped to 0..1.
pub fn render_border(rect: [f32; 4]) -> Option<[f32; 4]> {
    let clamped = [
        rect[0].clamp(0.0, 1.0),
        rect[1].clamp(0.0, 1.0),
        rect[2].clamp(0.0, 1.0),
        rect[3].clamp(0.0, 1.0),
    ];
    if clamped[1] > clamped[0] && clamped[3] > clamped[2] {
        Some(clamped)
    } else {
        None
    }
}

// ---- UDIM tiles ----------------------------------------------------------
/// Add `count` tiles starting at `number`, skipping existing ones.
pub fn tile_add(image: &mut Image, number: i32, count: i32, _label: &str) -> usize {
    let mut added = 0;
    for i in 0..count.max(1) {
        let tile = number + i;
        if !image.tiles.contains(&tile) {
            image.tiles.push(tile);
            added += 1;
        }
    }
    image.tiles.sort_unstable();
    added
}
pub fn tile_remove(image: &mut Image, number: i32) -> bool {
    if image.tiles.len() <= 1 {
        return false;
    }
    let before = image.tiles.len();
    image.tiles.retain(|t| *t != number);
    image.tiles.len() != before
}
/// Fill a tile with a generated image of the given size/color.
pub fn tile_fill(width: i32, height: i32, color: [f32; 4], generated_type: i32) -> ImBuf {
    let mut ibuf = ImBuf::new(width.max(1), height.max(1), color);
    if generated_type == 1 {
        // UV grid: checker of 8x8 cells over the fill color.
        for y in 0..ibuf.y {
            for x in 0..ibuf.x {
                if ((x * 8 / ibuf.x.max(1)) + (y * 8 / ibuf.y.max(1))) % 2 == 0 {
                    ibuf.set_pixel(x, y, [0.2, 0.2, 0.2, color[3]]);
                }
            }
        }
    }
    ibuf
}
pub fn tile_add_poll(image: Option<&Image>) -> bool {
    image.map(|i| i.source == 6).unwrap_or(false)
}
pub fn tile_remove_poll(image: Option<&Image>) -> bool {
    image.map(|i| i.source == 6 && i.tiles.len() > 1).unwrap_or(false)
}
pub fn tile_fill_poll(image: Option<&Image>) -> bool {
    tile_add_poll(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn operator_table_complete() {
        assert_eq!(OPERATORS.len(), 41);
        let ids: HashSet<_> = OPERATORS.iter().map(|o| o.idname).collect();
        assert_eq!(ids.len(), 41);
        let new = operator_def("IMAGE_OT_new").unwrap();
        assert_eq!(new.props.iter().find(|p| p.name == "width").unwrap().default_int, 1024);
        let rot = operator_def("IMAGE_OT_rotate_orthogonal").unwrap();
        assert_eq!(rot.props[0].default_int, 90);
        assert_eq!(operator_def("IMAGE_OT_flip").unwrap().flag, REGISTER);
    }

    #[test]
    fn pixel_ops() {
        let mut ibuf = ImBuf::new(2, 1, [0.0; 4]);
        ibuf.set_pixel(0, 0, [1.0, 0.0, 0.0, 1.0]);
        flip_image(&mut ibuf, true, false);
        assert_eq!(ibuf.pixel(1, 0)[0], 1.0);
        invert_image(&mut ibuf, [true, false, false, false]);
        assert_eq!(ibuf.pixel(1, 0)[0], 0.0);
        assert!(rotate_orthogonal(&mut ibuf, 90));
        assert_eq!((ibuf.x, ibuf.y), (1, 2));
        assert!(!rotate_orthogonal(&mut ibuf, 45));
        assert!(resize_image(&mut ibuf, (4, 4)));
        assert_eq!((ibuf.x, ibuf.y), (4, 4));
    }

    #[test]
    fn view_and_slots_and_tiles() {
        let mut sima = SpaceImage::default();
        view_zoom_in(&mut sima);
        assert_eq!(sima.zoom, 2.0);
        view_pan(&mut sima, (0.25, 0.0));
        assert_eq!(sima.xof, -0.25);
        let mut image = Image {
            render_slots: vec![Some("a".into()), None, Some("c".into())],
            source: 6,
            ..Default::default()
        };
        assert!(cycle_render_slot(&mut image, false));
        assert_eq!(image.render_slot, 2);
        add_render_slot(&mut image);
        assert_eq!(image.render_slot, 3);
        assert!(remove_render_slot(&mut image));
        assert_eq!(tile_add(&mut image, 1001, 3, ""), 2);
        assert!(tile_remove(&mut image, 1002));
        assert!(tile_add_poll(Some(&image)));
    }

    #[test]
    fn save_decisions_and_sample() {
        let dirty = Image {
            name: "d".into(),
            filepath: "/tmp/d.png".into(),
            dirty: true,
            ..Default::default()
        };
        let generated = Image { name: "g".into(), source: 4, dirty: true, ..Default::default() };
        let info = save_all_modified_info(&[dirty, generated]);
        assert_eq!(info.to_save, vec!["d".to_string()]);
        assert!(info.to_pack.is_empty());
        assert_eq!(pack_test(None), Some("No image"));
        let ibuf = ImBuf::new(4, 4, [0.5, 0.25, 0.0, 1.0]);
        assert_eq!(color_sample(&ibuf, (0.5, 0.5), 1), [0.5, 0.25, 0.0, 1.0]);
        assert!(file_format_writable("PNG"));
        assert!(!file_format_writable("blend"));
    }
}
