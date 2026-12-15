//! Vertex-color operators: from-weight, smooth (equalize corners to verts),
//! brightness/contrast, HSV, invert, levels. Stand-ins: mesh color attribute
//! -> Vec<[f32;4]> with selection/hide masks; PBVH tagging -> flags.
//! Operator names/flags/property ranges verified from the original.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_vertex_color_ops.cc";
pub const ORIGINAL_LINES: u32 = 533;
pub const STATUS: &str = "written-partial: attribute/PBVH/notifier stand-ins, operator logic and formulas faithful";
pub type Color4f = [f32; 4];
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
#[derive(Clone, Copy, Debug)]
pub struct OperatorType { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32 }
pub const OT_FROM_WEIGHT: OperatorType = OperatorType { name: "Vertex Color from Weight",
    idname: "PAINT_OT_vertex_color_from_weight",
    description: "Convert active weight into gray scale vertex colors",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO };
pub const OT_SMOOTH: OperatorType = OperatorType { name: "Smooth Vertex Colors",
    idname: "PAINT_OT_vertex_color_smooth", description: "Smooth colors across vertices",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO };
pub const OT_BRIGHTNESS_CONTRAST: OperatorType = OperatorType {
    name: "Vertex Paint Brightness/Contrast", idname: "PAINT_OT_vertex_color_brightness_contrast",
    description: "Adjust vertex color brightness/contrast", flag: OPTYPE_REGISTER | OPTYPE_UNDO };
pub const OT_HSV: OperatorType = OperatorType { name: "Vertex Paint Hue/Saturation/Value",
    idname: "PAINT_OT_vertex_color_hsv", description: "Adjust vertex color Hue/Saturation/Value",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO };
pub const OT_INVERT: OperatorType = OperatorType { name: "Vertex Paint Invert",
    idname: "PAINT_OT_vertex_color_invert", description: "Invert RGB values",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO };
pub const OT_LEVELS: OperatorType = OperatorType { name: "Vertex Paint Levels",
    idname: "PAINT_OT_vertex_color_levels", description: "Adjust levels of vertex colors",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ObjectMode { VertexPaint, WeightPaint, Other }
#[derive(Clone, Debug, Default)]
pub struct ColorMesh {
    pub mode: Option<ObjectMode>,
    pub faces_num: usize,
    pub has_deform_verts: bool,
    pub colors: Vec<Color4f>,
    pub hide: Vec<bool>,
    pub select: Vec<bool>,
    pub paint_face_sel: bool,
    pub paint_vert_sel: bool,
    pub tagged: bool,
}
pub fn vertex_weight_paint_mode_poll(m: &ColorMesh) -> bool {
    matches!(m.mode, Some(ObjectMode::VertexPaint | ObjectMode::WeightPaint))
        && m.faces_num > 0 && m.has_deform_verts
}
/// Hidden never counts as selected; face/vert paint selection narrows it.
pub fn get_selected_indices(m: &ColorMesh) -> Vec<usize> {
    (0..m.colors.len()).filter(|&i| {
        if m.hide.get(i).copied().unwrap_or(false) { return false; }
        if m.paint_face_sel || m.paint_vert_sel {
            return m.select.get(i).copied().unwrap_or(false);
        }
        true
    }).collect()
}
pub fn transform_active_color(m: &mut ColorMesh, f: impl Fn(&mut Color4f)) -> bool {
    if m.colors.is_empty() { return false; }
    for i in get_selected_indices(m) { f(&mut m.colors[i]); }
    m.tagged = true;
    true
}
/// Active weight -> grayscale color (alpha untouched upstream via adapt).
pub fn vertex_paint_from_weight(m: &mut ColorMesh, weights: &[f32]) -> bool {
    if m.colors.is_empty() || weights.is_empty() { return false; }
    for (c, w) in m.colors.iter_mut().zip(weights.iter().cycle()) {
        c[0] = *w; c[1] = *w; c[2] = *w;
    }
    m.tagged = true;
    true
}
/// Equalize corner colors to their vertex color for selected corners.
pub fn vertex_color_smooth(m: &mut ColorMesh, corner_verts: &[i32], vert_colors: &[Color4f]) -> bool {
    if m.colors.is_empty() { return false; }
    for i in get_selected_indices(m) {
        if let Some(&v) = corner_verts.get(i) {
            if let Some(c) = vert_colors.get(v as usize) { m.colors[i] = *c; }
        }
    }
    m.tagged = true;
    true
}
/// Streidt/OpenCV brightness-contrast gain+offset (props -100..100).
pub fn brightness_contrast_gain_offset(brightness: f32, contrast: f32) -> (f32, f32) {
    let brightness = brightness / 100.0;
    let mut delta = contrast / 200.0;
    if contrast > 0.0 {
        let gain = 1.0 / (1.0 - delta * 2.0).max(f32::EPSILON);
        (gain, gain * (brightness - delta))
    } else {
        delta = -delta;
        let gain = (1.0 - delta * 2.0).max(0.0);
        (gain, gain * brightness + delta)
    }
}
pub fn apply_brightness_contrast(m: &mut ColorMesh, brightness: f32, contrast: f32) -> bool {
    let (gain, offset) = brightness_contrast_gain_offset(brightness, contrast);
    transform_active_color(m, |c| for i in 0..3 { c[i] = gain * c[i] + offset; })
}
pub fn rgb_to_hsv(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == rgb[0] {
        ((rgb[1] - rgb[2]) / d).rem_euclid(6.0) / 6.0
    } else if max == rgb[1] { ((rgb[2] - rgb[0]) / d + 2.0) / 6.0 }
    else { ((rgb[0] - rgb[1]) / d + 4.0) / 6.0 };
    let s = if max == 0.0 { 0.0 } else { d / max };
    [h, s, max]
}
pub fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let (h, s, v) = (hsv[0].rem_euclid(1.0) * 6.0, hsv[1], hsv[2]);
    let i = h.floor() as i32;
    let f = h - i as f32;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i.rem_euclid(6) {
        0 => [v, t, p], 1 => [q, v, p], 2 => [p, v, t],
        3 => [p, q, v], 4 => [t, p, v], _ => [v, p, q],
    }
}
/// h prop default 0.5 (0..1), s/v default 1 (0..2).
pub fn apply_hsv(m: &mut ColorMesh, hue: f32, sat: f32, val: f32) -> bool {
    transform_active_color(m, |c| {
        let mut hsv = rgb_to_hsv([c[0], c[1], c[2]]);
        hsv[0] += hue - 0.5;
        if hsv[0] > 1.0 { hsv[0] -= 1.0; } else if hsv[0] < 0.0 { hsv[0] += 1.0; }
        hsv[1] *= sat;
        hsv[2] *= val;
        let rgb = hsv_to_rgb(hsv);
        c[0] = rgb[0]; c[1] = rgb[1]; c[2] = rgb[2];
    })
}
pub fn apply_invert(m: &mut ColorMesh) -> bool {
    transform_active_color(m, |c| for i in 0..3 { c[i] = 1.0 - c[i]; })
}
/// offset -1..1, gain default 1 (soft range 0..10).
pub fn apply_levels(m: &mut ColorMesh, gain: f32, offset: f32) -> bool {
    transform_active_color(m, |c| for i in 0..3 { c[i] = gain * (c[i] + offset); })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn mesh() -> ColorMesh {
        ColorMesh { mode: Some(ObjectMode::VertexPaint), faces_num: 1, has_deform_verts: true,
            colors: vec![[1.0, 0.0, 0.0, 1.0], [0.5, 0.5, 0.5, 1.0]], ..Default::default() }
    }
    #[test] fn ops() {
        let mut m = mesh();
        assert!(vertex_weight_paint_mode_poll(&m));
        assert!(apply_invert(&mut m));
        assert_eq!(m.colors[0], [0.0, 1.0, 1.0, 1.0]);
        let (g, o) = brightness_contrast_gain_offset(0.0, 0.0);
        assert_eq!((g, o), (1.0, 0.0));
        let mut m2 = mesh();
        assert!(apply_hsv(&mut m2, 0.5, 1.0, 1.0));
        assert!((m2.colors[0][0] - 1.0).abs() < 1e-6);
        m2.hide = vec![true, false];
        assert_eq!(get_selected_indices(&m2), vec![1]);
    }
}
