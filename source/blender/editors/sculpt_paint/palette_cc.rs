//! Palette operators: HSV-order sorting, add/delete/move/join colors and
//! extracting a palette from image pixels.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/palette.cc";
pub const ORIGINAL_LINES: u32 = 623;
pub const STATUS: &str = "written-partial: DNA Palette ID storage, image buffer/color-management access, RNA properties";
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub undo: bool }
const fn op(idname: &'static str, name: &'static str, description: &'static str) -> OperatorDef {
    OperatorDef { idname, name, description, register: true, undo: true }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("PALETTE_OT_new", "Add New Palette", "Add new palette"),
    op("PALETTE_OT_color_add", "New Palette Color", "Add new color to active palette"),
    op("PALETTE_OT_color_delete", "Delete Palette Color", "Remove active color from palette"),
    op("PALETTE_OT_extract_from_image", "Extract Palette from Image",
       "Extract all colors used in Image and create a Palette"),
    op("PALETTE_OT_sort", "Sort Palette", "Sort Palette Colors"),
    op("PALETTE_OT_color_move", "Move Palette Color", "Move the active Color up/down in the list"),
    op("PALETTE_OT_join", "Join Palette Swatches", "Join Palette Swatches"),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteSortType { Hsv = 1, Svh = 2, Vhs = 3, Luminance = 4 }
pub const SORT_TYPE_ITEMS: &[(i32, &str, &str)] = &[
    (1, "HSV", "Hue, Saturation, Value"), (2, "SVH", "Saturation, Value, Hue"),
    (3, "VHS", "Value, Hue, Saturation"), (4, "LUMINANCE", "Luminance"),
];
pub const SLOT_MOVE_ITEMS: &[(i32, &str, &str)] = &[(-1, "UP", "Up"), (1, "DOWN", "Down")];
pub const EXTRACT_THRESHOLD_DEFAULT: i32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaletteColor { pub rgb: [f32; 3] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Palette { pub name: String, pub colors: Vec<PaletteColor>, pub active_color: i32 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaletteColorHsv { pub index: usize, pub h: f32, pub s: f32, pub v: f32, pub luminance: f32 }
pub fn rgb_to_hsv(rgb: [f32; 3]) -> (f32, f32, f32) {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let d = max - min;
    let h = if d == 0.0 { 0.0 }
        else if max == rgb[0] { ((rgb[1] - rgb[2]) / d).rem_euclid(6.0) / 6.0 }
        else if max == rgb[1] { ((rgb[2] - rgb[0]) / d + 2.0) / 6.0 }
        else { ((rgb[0] - rgb[1]) / d + 4.0) / 6.0 };
    let s = if max == 0.0 { 0.0 } else { d / max };
    (h, s, max)
}
pub fn luminance(rgb: [f32; 3]) -> f32 { 0.2126*rgb[0] + 0.7152*rgb[1] + 0.0722*rgb[2] }
fn hsv_entries(palette: &Palette) -> Vec<PaletteColorHsv> {
    palette.colors.iter().enumerate().map(|(index, c)| {
        let (h, s, v) = rgb_to_hsv(c.rgb);
        PaletteColorHsv { index, h, s, v, luminance: luminance(c.rgb) }
    }).collect()
}
fn cmp_f32(a: f32, b: f32) -> std::cmp::Ordering {
    a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
}
pub fn palette_sort(palette: &mut Palette, sort_type: PaletteSortType) {
    let mut entries = hsv_entries(palette);
    entries.sort_by(|a, b| {
        let keys = |e: &PaletteColorHsv| match sort_type {
            PaletteSortType::Hsv => [e.h, e.s, e.v],
            PaletteSortType::Svh => [e.s, e.v, e.h],
            PaletteSortType::Vhs => [e.v, e.h, e.s],
            PaletteSortType::Luminance => [e.luminance, e.h, e.s],
        };
        let (ka, kb) = (keys(a), keys(b));
        cmp_f32(ka[0], kb[0]).then(cmp_f32(ka[1], kb[1])).then(cmp_f32(ka[2], kb[2]))
    });
    let old = palette.colors.clone();
    palette.colors = entries.iter().map(|e| old[e.index]).collect();
}
pub fn palette_poll(has_palette: bool) -> bool { has_palette }
pub fn palette_new_exec(palettes: &mut Vec<Palette>, name: &str) -> OpStatus {
    palettes.push(Palette { name: name.to_string(), colors: Vec::new(), active_color: 0 });
    OpStatus::Finished
}
pub fn palette_color_add_exec(palette: &mut Palette, rgb: [f32; 3]) -> OpStatus {
    palette.colors.push(PaletteColor { rgb });
    palette.active_color = palette.colors.len() as i32 - 1;
    OpStatus::Finished
}
pub fn palette_color_delete_exec(palette: &mut Palette) -> OpStatus {
    if palette.colors.is_empty() { return OpStatus::Cancelled; }
    let idx = palette.active_color.clamp(0, palette.colors.len() as i32 - 1) as usize;
    palette.colors.remove(idx);
    palette.active_color = palette.active_color.min(palette.colors.len() as i32 - 1).max(0);
    OpStatus::Finished
}
/// Quantized unique-color extraction: bucket size 10^threshold per channel.
pub fn palette_from_hash(pixels: &[[f32; 3]], threshold: i32) -> Vec<PaletteColor> {
    let range = 10f32.powi(threshold.max(0));
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for p in pixels {
        let key = [(p[0]*range) as i32, (p[1]*range) as i32, (p[2]*range) as i32];
        if seen.insert(key) { out.push(PaletteColor { rgb: *p }); }
    }
    out
}
pub fn palette_extract_img_poll(has_image: bool) -> bool { has_image }
pub fn palette_extract_img_exec(palettes: &mut Vec<Palette>, pixels: &[[f32; 3]],
                                threshold: i32, name: &str) -> OpStatus {
    if pixels.is_empty() { return OpStatus::Cancelled; }
    palettes.push(Palette { name: name.to_string(),
        colors: palette_from_hash(pixels, threshold), active_color: 0 });
    OpStatus::Finished
}
pub fn palette_sort_exec(palette: Option<&mut Palette>, sort_type: PaletteSortType) -> OpStatus {
    match palette { Some(p) => { palette_sort(p, sort_type); OpStatus::Finished }
        None => OpStatus::Cancelled }
}
pub fn palette_color_move_exec(palette: &mut Palette, direction: i32) -> OpStatus {
    if ![-1, 0, 1].contains(&direction) || palette.colors.is_empty() { return OpStatus::Cancelled; }
    let from = palette.active_color;
    let to = from + direction;
    if to < 0 || to >= palette.colors.len() as i32 { return OpStatus::Finished; }
    palette.colors.swap(from as usize, to as usize);
    palette.active_color += direction;
    OpStatus::Finished
}
pub fn palette_join_exec(palette: &mut Palette, other: Option<&Palette>) -> OpStatus {
    match other {
        Some(o) if !o.name.is_empty() => {
            palette.colors.extend(o.colors.iter().copied()); OpStatus::Finished
        }
        _ => OpStatus::Cancelled,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hsv_and_sort() {
        let (h, s, v) = rgb_to_hsv([1.0, 0.0, 0.0]);
        assert_eq!((h, s, v), (0.0, 1.0, 1.0));
        let mut p = Palette { name: "p".into(), active_color: 0, colors: vec![
            PaletteColor { rgb: [0.0, 0.0, 1.0] }, PaletteColor { rgb: [1.0, 0.0, 0.0] }] };
        palette_sort(&mut p, PaletteSortType::Hsv);
        assert_eq!(p.colors[0].rgb, [1.0, 0.0, 0.0]);
    }
    #[test] fn add_move_delete_join() {
        let mut p = Palette::default();
        palette_color_add_exec(&mut p, [1.0,0.0,0.0]);
        palette_color_add_exec(&mut p, [0.0,1.0,0.0]);
        assert_eq!(p.active_color, 1);
        palette_color_move_exec(&mut p, -1);
        assert_eq!(p.colors[0].rgb, [0.0,1.0,0.0]); assert_eq!(p.active_color, 0);
        let other = Palette { name: "q".into(), colors: vec![PaletteColor { rgb: [0.0,0.0,1.0] }], active_color: 0 };
        assert_eq!(palette_join_exec(&mut p, Some(&other)), OpStatus::Finished);
        assert_eq!(p.colors.len(), 3);
        palette_color_delete_exec(&mut p); assert_eq!(p.colors.len(), 2);
    }
    #[test] fn extract_quantizes() {
        let px = [[0.11,0.0,0.0],[0.19,0.0,0.0],[0.91,0.0,0.0]];
        assert_eq!(palette_from_hash(&px, 1).len(), 2);
        assert_eq!(OPERATORS.len(), 7);
    }
}
