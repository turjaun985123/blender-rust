//! Paint editor API: image paint undo tiles, bucket fill, paint curves and operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_paint.hh";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str = "written-partial: undo-tile/bucket logic over stand-ins; image buffer painting recorded as actions";

/// Preprocessor constants declared by the header (name, value text).
pub const DEFINES: &[(&str, &str)] = &[
    ("ED_IMAGE_UNDO_TILE_BITS", "6"),
    ("ED_IMAGE_UNDO_TILE_SIZE", "(1 << ED_IMAGE_UNDO_TILE_BITS)"),
];
pub fn define_value(name: &str) -> Option<&'static str> {
    DEFINES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}
pub const ED_IMAGE_UNDO_TILE_BITS: i64 = 6;

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("class", "PaintMode"),
    ("struct", "bContext"),
    ("struct", "bToolRef"),
    ("struct", "Depsgraph"),
    ("struct", "Image"),
    ("struct", "ImageUndoStep"),
    ("struct", "ImageUser"),
    ("struct", "ImBuf"),
    ("struct", "Main"),
    ("struct", "Object"),
    ("struct", "PaintModeSettings"),
    ("struct", "PaintTileMap"),
    ("struct", "ReportList"),
    ("struct", "Scene"),
    ("struct", "UndoStep"),
    ("struct", "UndoType"),
    ("struct", "wmKeyConfig"),
    ("struct", "wmOperator"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_paint_cursor_start", signature: "void ED_paint_cursor_start(Paint *paint, bool (*poll)(bContext *C))", category: "editor" },
    FunctionSpec { name: "ED_operatortypes_paint", signature: "void ED_operatortypes_paint()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatormacros_paint", signature: "void ED_operatormacros_paint()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_paint", signature: "void ED_keymap_paint(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_imapaint_clear_partial_redraw", signature: "void ED_imapaint_clear_partial_redraw()", category: "draw" },
    FunctionSpec { name: "ED_imapaint_dirty_region", signature: "void ED_imapaint_dirty_region(Image *ima, ImBuf *ibuf, ImageUser *iuser, int x, int y, int w, int h)", category: "editor" },
    FunctionSpec { name: "ED_imapaint_bucket_fill", signature: "void ED_imapaint_bucket_fill(bContext *C, const float color[3], wmOperator *op, const int mouse[2])", category: "editor" },
    FunctionSpec { name: "ED_paint_data_warning", signature: "void ED_paint_data_warning(ReportList *reports, bool has_uvs, bool has_mat, bool has_tex, bool has_stencil)", category: "editor" },
    FunctionSpec { name: "ED_paint_proj_mesh_data_check", signature: "bool ED_paint_proj_mesh_data_check(Scene &scene, Object &ob, bool *r_has_uvs, bool *r_has_mat, bool *r_has_tex, bool *r_has_stencil)", category: "editor" },
    FunctionSpec { name: "ED_image_undo_push_begin", signature: "void ED_image_undo_push_begin(const char *name, PaintMode paint_mode)", category: "undo" },
    FunctionSpec { name: "ED_image_undo_push_begin_with_image", signature: "void ED_image_undo_push_begin_with_image(const char *name, Image *image, ImBuf *ibuf, ImageUser *iuser)", category: "undo" },
    FunctionSpec { name: "ED_image_undo_push_begin_with_image_all_udims", signature: "void ED_image_undo_push_begin_with_image_all_udims(const char *name, Image *image, ImageUser *iuser)", category: "undo" },
    FunctionSpec { name: "ED_image_undo_push", signature: "void ED_image_undo_push(Image *image, ImBuf *ibuf, ImageUser *iuser, ImageUndoStep *us)", category: "undo" },
    FunctionSpec { name: "ED_image_undo_push_end", signature: "void ED_image_undo_push_end()", category: "undo" },
    FunctionSpec { name: "ED_image_undo_restore", signature: "void ED_image_undo_restore(UndoStep *us)", category: "undo" },
    FunctionSpec { name: "ED_image_undosys_type", signature: "void ED_image_undosys_type(UndoType *ut)", category: "undo" },
    FunctionSpec { name: "ED_image_paint_tile_find", signature: "const ImBuf * ED_image_paint_tile_find(PaintTileMap *paint_tile_map, Image *image, ImBuf *ibuf, ImageUser *iuser, int x_tile, int y_tile, unsigned short **r_mask, bool validate)", category: "editor" },
    FunctionSpec { name: "ED_image_paint_tile_push", signature: "const ImBuf * ED_image_paint_tile_push(PaintTileMap *paint_tile_map, Image *image, ImBuf *ibuf, ImageUser *iuser, int x_tile, int y_tile, unsigned short **r_mask, bool **r_valid)", category: "editor" },
    FunctionSpec { name: "ED_image_paint_tile_map_get", signature: "PaintTileMap * ED_image_paint_tile_map_get()", category: "editor" },
    FunctionSpec { name: "ED_paintcurve_undo_push_begin", signature: "void ED_paintcurve_undo_push_begin(const char *name)", category: "undo" },
    FunctionSpec { name: "ED_paintcurve_undo_push_end", signature: "void ED_paintcurve_undo_push_end(bContext *C)", category: "undo" },
    FunctionSpec { name: "ED_paintcurve_undosys_type", signature: "void ED_paintcurve_undosys_type(UndoType *ut)", category: "undo" },
    FunctionSpec { name: "ED_paint_shading_color_override", signature: "eV3DShadingColorType ED_paint_shading_color_override(bContext *C, const PaintModeSettings *settings, Object &ob, eV3DShadingColorType orig_color_type)", category: "editor" },
    FunctionSpec { name: "ED_paint_brush_type_use_canvas", signature: "bool ED_paint_brush_type_use_canvas(bContext *C, bToolRef *tref)", category: "editor" },
    FunctionSpec { name: "ED_paint_brush_type_update_sticky_shading_color", signature: "void ED_paint_brush_type_update_sticky_shading_color(bContext *C, Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_object_vpaintmode_enter_ex", signature: "void ED_object_vpaintmode_enter_ex(Main &bmain, Depsgraph &depsgraph, Scene &scene, Object &ob)", category: "editor" },
    FunctionSpec { name: "ED_object_vpaintmode_enter", signature: "void ED_object_vpaintmode_enter(bContext *C, Depsgraph &depsgraph)", category: "editor" },
    FunctionSpec { name: "ED_object_wpaintmode_enter_ex", signature: "void ED_object_wpaintmode_enter_ex(Main &bmain, Depsgraph &depsgraph, Scene &scene, Object &ob)", category: "editor" },
    FunctionSpec { name: "ED_object_wpaintmode_enter", signature: "void ED_object_wpaintmode_enter(bContext *C, Depsgraph &depsgraph)", category: "editor" },
    FunctionSpec { name: "ED_object_vpaintmode_exit_ex", signature: "void ED_object_vpaintmode_exit_ex(Scene &scene, Object &ob)", category: "editor" },
    FunctionSpec { name: "ED_object_vpaintmode_exit", signature: "void ED_object_vpaintmode_exit(bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_object_wpaintmode_exit_ex", signature: "void ED_object_wpaintmode_exit_ex(Scene &scene, Object &ob)", category: "editor" },
    FunctionSpec { name: "ED_object_wpaintmode_exit", signature: "void ED_object_wpaintmode_exit(bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_object_texture_paint_mode_enter_ex", signature: "void ED_object_texture_paint_mode_enter_ex(Main &bmain, Scene &scene, Depsgraph &depsgraph, Object &ob)", category: "editor" },
    FunctionSpec { name: "ED_object_texture_paint_mode_enter", signature: "void ED_object_texture_paint_mode_enter(bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_object_texture_paint_mode_exit_ex", signature: "void ED_object_texture_paint_mode_exit_ex(Main &bmain, Scene &scene, Object &ob)", category: "editor" },
    FunctionSpec { name: "ED_object_texture_paint_mode_exit", signature: "void ED_object_texture_paint_mode_exit(bContext *C)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

pub fn undo_tile_size() -> i64 { 1 << ED_IMAGE_UNDO_TILE_BITS }
pub fn undo_tile_number(size: i32) -> i32 {
    let tile = undo_tile_size() as i32;
    (size + tile - 1) / tile
}
#[derive(Clone, Debug)]
pub struct ImageUndoTile { pub x: i32, pub y: i32, pub pixels: Vec<[f32; 4]> }
#[derive(Clone, Debug, Default)]
pub struct ImageUndoStep { pub image: String, pub tiles: Vec<ImageUndoTile> }
impl ImageUndoStep {
    pub fn push_tile(&mut self, tile: ImageUndoTile) {
        if let Some(existing) = self.tiles.iter_mut()
            .find(|t| t.x == tile.x && t.y == tile.y) {
            *existing = tile;
        } else { self.tiles.push(tile); }
    }
    pub fn tile_for_pixel(&self, px: i32, py: i32) -> Option<&ImageUndoTile> {
        let tile = undo_tile_size() as i32;
        self.tiles.iter().find(|t| t.x == px / tile && t.y == py / tile)
    }
}
/// Flood fill (bucket) over an RGBA buffer with colour tolerance.
pub fn bucket_fill(pixels: &mut [[f32; 4]], width: usize, start: usize,
                   fill: [f32; 4], tolerance: f32) -> usize {
    if width == 0 || start >= pixels.len() { return 0; }
    let target = pixels[start];
    let matches = |p: [f32; 4]| (0..4).all(|i| (p[i] - target[i]).abs() <= tolerance);
    let mut stack = vec![start];
    let mut seen = vec![false; pixels.len()];
    let mut filled = 0;
    while let Some(idx) = stack.pop() {
        if seen[idx] || !matches(pixels[idx]) { continue; }
        seen[idx] = true; pixels[idx] = fill; filled += 1;
        let (x, y) = (idx % width, idx / width);
        if x > 0 { stack.push(idx - 1); }
        if x + 1 < width && idx + 1 < pixels.len() { stack.push(idx + 1); }
        if y > 0 { stack.push(idx - width); }
        if idx + width < pixels.len() { stack.push(idx + width); }
    }
    filled
}
#[derive(Clone, Debug, Default)]
pub struct PaintCurve { pub points: Vec<([f32; 2], f32)> }
impl PaintCurve {
    pub fn total_length(&self) -> f32 {
        self.points.windows(2).map(|w| {
            let d = [w[1].0[0] - w[0].0[0], w[1].0[1] - w[0].0[1]];
            (d[0] * d[0] + d[1] * d[1]).sqrt()
        }).sum()
    }
}
pub fn paint_data_warning(has_image: bool, has_uv: bool, mode: &str) -> Option<&'static str> {
    if mode == "TEXTURE_PAINT" && !has_image { return Some("No image to paint on"); }
    if mode == "TEXTURE_PAINT" && !has_uv { return Some("Mesh has no UV map"); }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_paint_cursor_start").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
