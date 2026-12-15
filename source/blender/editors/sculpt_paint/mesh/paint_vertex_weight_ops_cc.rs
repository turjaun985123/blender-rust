//! Weight-paint operators: from-bones, sample weight/group, set weight,
//! linear/radial weight gradient. Stand-ins: deform verts -> per-vert
//! (group, weight) lists; picking -> supplied vertex/face index; gesture ->
//! start/end screen coords. Operator metadata verified from the original.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_vertex_weight_ops.cc";
pub const ORIGINAL_LINES: u32 = 943;
pub const STATUS: &str = "written-partial: picking/armature/gesture stand-ins, operator and gradient logic faithful";
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 2;
#[derive(Clone, Copy, Debug)]
pub struct OperatorType { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32 }
pub const OT_FROM_BONES: OperatorType = OperatorType { name: "Weight from Bones",
    idname: "PAINT_OT_weight_from_bones",
    description: "Set weights of groups matching deform bones by distance",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO };
pub const OT_SAMPLE: OperatorType = OperatorType { name: "Weight Paint Sample Weight",
    idname: "PAINT_OT_weight_sample", description: "Use the mouse to sample a weight in the 3D view",
    flag: OPTYPE_UNDO | OPTYPE_DEPENDS_ON_CURSOR };
pub const OT_SAMPLE_GROUP: OperatorType = OperatorType { name: "Weight Paint Sample Group",
    idname: "PAINT_OT_weight_sample_group",
    description: "Select one of the vertex groups available under current mouse position",
    flag: OPTYPE_UNDO | OPTYPE_DEPENDS_ON_CURSOR };
pub const OT_SET: OperatorType = OperatorType { name: "Set Weight", idname: "PAINT_OT_weight_set",
    description: "Fill the active vertex group with the current paint weight",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO };
pub const OT_GRADIENT: OperatorType = OperatorType { name: "Weight Gradient",
    idname: "PAINT_OT_weight_gradient",
    description: "Draw a line to apply a weight gradient to selected vertices",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_DEPENDS_ON_CURSOR };
/// ARM_GROUPS_* type items for weight-from-bones.
pub const ARM_GROUPS_AUTO: i32 = 0;
pub const ARM_GROUPS_ENVELOPE: i32 = 1;

pub type DeformVert = Vec<(i32, f32)>;
pub fn defvert_weight(dv: &DeformVert, group: i32) -> f32 {
    dv.iter().find(|(g, _)| *g == group).map(|(_, w)| *w).unwrap_or(0.0)
}
pub fn defvert_ensure(dv: &mut DeformVert, group: i32) -> &mut f32 {
    if let Some(i) = dv.iter().position(|(g, _)| *g == group) { return &mut dv[i].1; }
    dv.push((group, 0.0));
    &mut dv.last_mut().unwrap().1
}
/// Previous-weights snapshot avoiding mirrored-edit feedback loops.
#[derive(Clone, Debug, Default)]
pub struct WPaintPrev { pub prev: Vec<DeformVert> }
impl WPaintPrev {
    pub fn create(dverts: &[DeformVert]) -> Self { Self { prev: dverts.to_vec() } }
    pub fn destroy(&mut self) { self.prev.clear(); }
    pub fn tot(&self) -> usize { self.prev.len() }
}
pub fn weight_from_bones_poll(in_weight_paint: bool, deformed_by_armature: bool) -> bool {
    in_weight_paint && deformed_by_armature
}
/// Sample: closest vertex weight becomes the brush weight.
pub fn weight_sample(dverts: &[DeformVert], vert: usize, group: i32) -> Option<f32> {
    dverts.get(vert).map(|dv| defvert_weight(dv, group))
}
pub fn sample_mark_groups(dv: &DeformVert, groups: &mut [bool]) -> bool {
    let mut found = false;
    for (def_nr, _) in dv {
        if *def_nr < 0 || *def_nr as usize >= groups.len() { continue; }
        groups[*def_nr as usize] = true;
        found = true;
    }
    found
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PaintSelMode { #[default] None, Face, Vertex }
/// Fill selected faces/verts with paint weight; X-mirror copies to the
/// mirror vert/group instead of painting again. Each vert processed once.
#[allow(clippy::too_many_arguments)]
pub fn weight_paint_set(dverts: &mut [DeformVert], faces: &[Vec<i32>], paintweight: f32,
    vgroup_active: i32, vgroup_mirror: i32, sel_mode: PaintSelMode,
    select_vert: &[bool], select_poly: &[bool], mirror_vert: &[i32]) -> bool {
    if faces.is_empty() || dverts.is_empty() { return false; }
    let mut done = vec![false; dverts.len()];
    let mut prev = WPaintPrev::create(dverts);
    for (fi, face) in faces.iter().enumerate() {
        if sel_mode == PaintSelMode::Face && !select_poly.get(fi).copied().unwrap_or(false) {
            continue;
        }
        for &vert in face {
            let v = vert as usize;
            if v >= dverts.len() || done[v] { continue; }
            if sel_mode == PaintSelMode::Vertex
                && !select_vert.get(v).copied().unwrap_or(false) { continue; }
            *defvert_ensure(&mut prev.prev[v], vgroup_active) =
                defvert_weight(&dverts[v], vgroup_active);
            *defvert_ensure(&mut dverts[v], vgroup_active) = paintweight;
            if let Some(&j) = mirror_vert.get(v) {
                if j >= 0 && (j as usize) < dverts.len() {
                    let group = if vgroup_mirror != -1 { vgroup_mirror } else { vgroup_active };
                    *defvert_ensure(&mut dverts[j as usize], group) = paintweight;
                    done[j as usize] = true;
                }
            }
            done[v] = true;
        }
    }
    prev.destroy();
    true
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum GradientType { #[default] Linear = 0, Radial = 1 }
#[derive(Clone, Debug, Default)]
pub struct GradientVertStore {
    pub sco: [f32; 2],
    pub weight_orig: f32,
    pub is_selected: bool,
    pub has_group: bool,
}
#[derive(Clone, Debug)]
pub struct GradientData {
    pub use_select: bool,
    pub use_vgroup_restrict: bool,
    pub kind: GradientType,
    pub weightpaint: f32,
    pub brush_alpha: f32,
    pub blend_tool: i32,
    pub sco_start: [f32; 2],
    pub sco_end: [f32; 2],
}
pub fn line_point_factor(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let len2 = ab[0] * ab[0] + ab[1] * ab[1];
    if len2 == 0.0 { return 0.0; }
    ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / len2
}
/// Gradient alpha: linear projection, or radial distance ratio; then brush
/// curve (identity stand-in) over clamped alpha.
pub fn gradient_alpha(data: &GradientData, sco: [f32; 2]) -> f32 {
    let alpha = match data.kind {
        GradientType::Linear => line_point_factor(sco, data.sco_start, data.sco_end),
        GradientType::Radial => {
            let d = |a: [f32; 2], b: [f32; 2]| ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2)).sqrt();
            let radius = d(data.sco_start, data.sco_end);
            if radius == 0.0 { 0.0 } else { d(sco, data.sco_start) / radius }
        }
    };
    alpha.max(0.0).clamp(0.0, 1.0)
}
fn blend(tool: i32, w: f32, paint: f32, alpha: f32) -> f32 {
    // Mirrors ED_wpaint_blend_tool dispatch for the common tools.
    match tool {
        1 => w + paint * alpha,
        2 => w - paint * alpha,
        3 => ((1.0 - alpha) + alpha * paint) * w,
        _ => paint * alpha.min(1.0) + w * (1.0 - alpha.min(1.0)),
    }
}
/// Apply gradient to stored verts; unselected/restricted verts restore orig.
pub fn gradient_update(data: &GradientData, stores: &[GradientVertStore],
                       dverts: &mut [DeformVert], group: i32) {
    for (i, vs) in stores.iter().enumerate() {
        if i >= dverts.len() { break; }
        if data.use_vgroup_restrict && !vs.has_group { continue; }
        if data.use_select && !vs.is_selected {
            *defvert_ensure(&mut dverts[i], group) = vs.weight_orig;
            continue;
        }
        let alpha = gradient_alpha(data, vs.sco);
        let w = blend(data.blend_tool, vs.weight_orig, data.weightpaint,
                      alpha * data.brush_alpha);
        *defvert_ensure(&mut dverts[i], group) = w.clamp(0.0, 1.0);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn set_and_gradient() {
        let mut dv: Vec<DeformVert> = vec![vec![], vec![], vec![]];
        assert!(weight_paint_set(&mut dv, &[vec![0, 1, 2]], 0.7, 0, -1,
            PaintSelMode::None, &[], &[], &[-1, -1, -1]));
        assert_eq!(defvert_weight(&dv[1], 0), 0.7);
        let mut groups = vec![false; 2];
        assert!(sample_mark_groups(&dv[0], &mut groups));
        assert!(groups[0]);
        let data = GradientData { use_select: false, use_vgroup_restrict: false,
            kind: GradientType::Linear, weightpaint: 1.0, brush_alpha: 1.0, blend_tool: 0,
            sco_start: [0.0, 0.0], sco_end: [10.0, 0.0] };
        assert_eq!(gradient_alpha(&data, [5.0, 3.0]), 0.5);
        assert_eq!(gradient_alpha(&data, [20.0, 0.0]), 1.0);
    }
}
