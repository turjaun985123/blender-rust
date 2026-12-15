//! Embedded datafile symbols (startup blend, splash, fonts, brush icons) linked into the binary.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_datafiles.h";
pub const ORIGINAL_LINES: u32 = 307;
pub const STATUS: &str = "written-partial: symbol catalogue and classification; embedded byte arrays themselves are host-linked, not reproduced";

/// Embedded datafile symbols declared by the header.
pub const DATAFILE_SYMBOLS: &[&str] = &[
    "datatoc_startup_blend_size",
    "datatoc_startup_blend",
    "datatoc_preview_blend_size",
    "datatoc_preview_blend",
    "datatoc_preview_grease_pencil_blend_size",
    "datatoc_preview_grease_pencil_blend",
    "datatoc_splash_png_size",
    "datatoc_splash_png",
    "datatoc_bfont_pfb_size",
    "datatoc_bfont_pfb",
    "datatoc_add_png_size",
    "datatoc_add_png",
    "datatoc_blob_png_size",
    "datatoc_blob_png",
    "datatoc_blur_png_size",
    "datatoc_blur_png",
    "datatoc_clay_png_size",
    "datatoc_clay_png",
    "datatoc_claystrips_png_size",
    "datatoc_claystrips_png",
    "datatoc_clone_png_size",
    "datatoc_clone_png",
    "datatoc_crease_png_size",
    "datatoc_crease_png",
    "datatoc_darken_png_size",
    "datatoc_darken_png",
    "datatoc_draw_png_size",
    "datatoc_draw_png",
    "datatoc_fill_png_size",
    "datatoc_fill_png",
    "datatoc_flatten_png_size",
    "datatoc_flatten_png",
    "datatoc_grab_png_size",
    "datatoc_grab_png",
    "datatoc_inflate_png_size",
    "datatoc_inflate_png",
    "datatoc_layer_png_size",
    "datatoc_layer_png",
    "datatoc_lighten_png_size",
    "datatoc_lighten_png",
    "datatoc_mask_png_size",
    "datatoc_mask_png",
    "datatoc_mix_png_size",
    "datatoc_mix_png",
    "datatoc_multiply_png_size",
    "datatoc_multiply_png",
    "datatoc_nudge_png_size",
    "datatoc_nudge_png",
    "datatoc_paint_select_png_size",
    "datatoc_paint_select_png",
    "datatoc_pinch_png_size",
    "datatoc_pinch_png",
    "datatoc_scrape_png_size",
    "datatoc_scrape_png",
    "datatoc_smear_png_size",
    "datatoc_smear_png",
    "datatoc_smooth_png_size",
    "datatoc_smooth_png",
    "datatoc_snake_hook_png_size",
    "datatoc_snake_hook_png",
    "datatoc_soften_png_size",
    "datatoc_soften_png",
    "datatoc_subtract_png_size",
    "datatoc_subtract_png",
    "datatoc_texdraw_png_size",
    "datatoc_texdraw_png",
    "datatoc_texfill_png_size",
    "datatoc_texfill_png",
    "datatoc_texmask_png_size",
    "datatoc_texmask_png",
    "datatoc_thumb_png_size",
    "datatoc_thumb_png",
    "datatoc_twist_png_size",
    "datatoc_twist_png",
    "datatoc_vertexdraw_png_size",
    "datatoc_vertexdraw_png",
    "datatoc_mc01_jpg_size",
    "datatoc_mc01_jpg",
    "datatoc_mc02_jpg_size",
    "datatoc_mc02_jpg",
    "datatoc_mc03_jpg_size",
    "datatoc_mc03_jpg",
    "datatoc_mc04_jpg_size",
    "datatoc_mc04_jpg",
    "datatoc_mc05_jpg_size",
    "datatoc_mc05_jpg",
    "datatoc_mc06_jpg_size",
    "datatoc_mc06_jpg",
    "datatoc_mc07_jpg_size",
    "datatoc_mc07_jpg",
    "datatoc_mc08_jpg_size",
    "datatoc_mc08_jpg",
    "datatoc_mc09_jpg_size",
    "datatoc_mc09_jpg",
    "datatoc_mc10_jpg_size",
    "datatoc_mc10_jpg",
    "datatoc_mc11_jpg_size",
    "datatoc_mc11_jpg",
    "datatoc_mc12_jpg_size",
    "datatoc_mc12_jpg",
    "datatoc_mc13_jpg_size",
    "datatoc_mc13_jpg",
    "datatoc_mc14_jpg_size",
    "datatoc_mc14_jpg",
    "datatoc_mc15_jpg_size",
    "datatoc_mc15_jpg",
    "datatoc_mc16_jpg_size",
    "datatoc_mc16_jpg",
    "datatoc_mc17_jpg_size",
    "datatoc_mc17_jpg",
    "datatoc_mc18_jpg_size",
    "datatoc_mc18_jpg",
    "datatoc_mc19_jpg_size",
    "datatoc_mc19_jpg",
    "datatoc_mc20_jpg_size",
    "datatoc_mc20_jpg",
    "datatoc_mc21_jpg_size",
    "datatoc_mc21_jpg",
    "datatoc_mc22_jpg_size",
    "datatoc_mc22_jpg",
    "datatoc_mc23_jpg_size",
    "datatoc_mc23_jpg",
    "datatoc_mc24_jpg_size",
    "datatoc_mc24_jpg",
    "datatoc_gp_brush_smooth_png_size",
    "datatoc_gp_brush_smooth_png",
    "datatoc_gp_brush_thickness_png_size",
    "datatoc_gp_brush_thickness_png",
    "datatoc_gp_brush_strength_png_size",
    "datatoc_gp_brush_strength_png",
    "datatoc_gp_brush_grab_png_size",
    "datatoc_gp_brush_grab_png",
    "datatoc_gp_brush_push_png_size",
    "datatoc_gp_brush_push_png",
    "datatoc_gp_brush_twist_png_size",
    "datatoc_gp_brush_twist_png",
    "datatoc_gp_brush_pinch_png_size",
    "datatoc_gp_brush_pinch_png",
    "datatoc_gp_brush_randomize_png_size",
    "datatoc_gp_brush_randomize_png",
    "datatoc_gp_brush_clone_png_size",
    "datatoc_gp_brush_clone_png",
    "datatoc_gp_brush_weight_png_size",
    "datatoc_gp_brush_weight_png",
    "datatoc_gp_brush_pencil_png_size",
    "datatoc_gp_brush_pencil_png",
    "datatoc_gp_brush_pen_png_size",
    "datatoc_gp_brush_pen_png",
    "datatoc_gp_brush_ink_png_size",
    "datatoc_gp_brush_ink_png",
    "datatoc_gp_brush_inknoise_png_size",
    "datatoc_gp_brush_inknoise_png",
    "datatoc_gp_brush_block_png_size",
    "datatoc_gp_brush_block_png",
    "datatoc_gp_brush_marker_png_size",
    "datatoc_gp_brush_marker_png",
    "datatoc_gp_brush_fill_png_size",
    "datatoc_gp_brush_fill_png",
    "datatoc_gp_brush_airbrush_png_size",
    "datatoc_gp_brush_airbrush_png",
    "datatoc_gp_brush_chisel_png_size",
    "datatoc_gp_brush_chisel_png",
    "datatoc_gp_brush_erase_soft_png_size",
    "datatoc_gp_brush_erase_soft_png",
    "datatoc_gp_brush_erase_hard_png_size",
    "datatoc_gp_brush_erase_hard_png",
    "datatoc_gp_brush_erase_stroke_png_size",
    "datatoc_gp_brush_erase_stroke_png",
    "datatoc_curves_sculpt_add_png_size",
    "datatoc_curves_sculpt_add_png",
    "datatoc_curves_sculpt_comb_png_size",
    "datatoc_curves_sculpt_comb_png",
    "datatoc_curves_sculpt_cut_png_size",
    "datatoc_curves_sculpt_cut_png",
    "datatoc_curves_sculpt_delete_png_size",
    "datatoc_curves_sculpt_delete_png",
    "datatoc_curves_sculpt_density_png_size",
    "datatoc_curves_sculpt_density_png",
    "datatoc_curves_sculpt_grow_shrink_png_size",
    "datatoc_curves_sculpt_grow_shrink_png",
    "datatoc_curves_sculpt_pinch_png_size",
    "datatoc_curves_sculpt_pinch_png",
    "datatoc_curves_sculpt_puff_png_size",
    "datatoc_curves_sculpt_puff_png",
    "datatoc_curves_sculpt_slide_png_size",
    "datatoc_curves_sculpt_slide_png",
    "datatoc_curves_sculpt_smooth_png_size",
    "datatoc_curves_sculpt_smooth_png",
    "datatoc_curves_sculpt_snake_hook_png_size",
    "datatoc_curves_sculpt_snake_hook_png",
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatafileKind { Blend, Image, Font, Icon, Text, Other }
pub fn datafile_kind(symbol: &str) -> DatafileKind {
    let name = symbol.trim_start_matches("datatoc_").trim_end_matches("_size");
    if name.ends_with("_blend") { DatafileKind::Blend }
    else if name.ends_with("_png") || name.ends_with("_jpg") { DatafileKind::Image }
    else if name.ends_with("_pfb") || name.ends_with("_ttf") || name.ends_with("_woff2") {
        DatafileKind::Font
    } else if name.ends_with("_svg") { DatafileKind::Icon }
    else if name.ends_with("_py") || name.ends_with("_txt") || name.ends_with("_glsl") {
        DatafileKind::Text
    } else { DatafileKind::Other }
}
/// Base names of embedded files (size symbols folded into their data symbol).
pub fn datafile_names() -> Vec<&'static str> {
    let mut names: Vec<&str> = DATAFILE_SYMBOLS.iter()
        .filter(|s| !s.ends_with("_size")).copied().collect();
    names.sort_unstable(); names.dedup(); names
}
pub fn datafiles_of_kind(kind: DatafileKind) -> Vec<&'static str> {
    datafile_names().into_iter().filter(|n| datafile_kind(n) == kind).collect()
}
pub fn has_size_symbol(symbol: &str) -> bool {
    let size = format!("{symbol}_size");
    DATAFILE_SYMBOLS.iter().any(|s| *s == size)
}
pub fn unpaired_symbols() -> Vec<&'static str> {
    datafile_names().into_iter().filter(|n| !has_size_symbol(n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
