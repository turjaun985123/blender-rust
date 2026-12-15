//! UV sculpt tools (grab/relax/pinch): adjacency, strength falloff,
//! laplacian/HC relaxation iterations and the operator table.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/sculpt_uv.cc";
pub const ORIGINAL_LINES: u32 = 1003;
pub const STATUS: &str = "written-partial: DNA mesh/UV layer access, UvElementMap construction, RNA properties, region redraw";
pub const MARK_BOUNDARY: u8 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrushUvSculptTool { #[default] Grab = 0, Relax = 1, Pinch = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub undo: bool, pub tool: BrushUvSculptTool }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "SCULPT_OT_uv_sculpt_grab", name: "Grab UVs", description: "Grab UVs",
        register: true, undo: true, tool: BrushUvSculptTool::Grab },
    OperatorDef { idname: "SCULPT_OT_uv_sculpt_relax", name: "Relax UVs", description: "Relax UVs",
        register: true, undo: true, tool: BrushUvSculptTool::Relax },
    OperatorDef { idname: "SCULPT_OT_uv_sculpt_pinch", name: "Pinch UVs", description: "Pinch UVs",
        register: true, undo: true, tool: BrushUvSculptTool::Pinch },
];
/// Common operator properties registered for all three tools.
pub const COMMON_PROPERTIES: &[&str] = &["use_invert", "relax_method"];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RelaxMethod { #[default] Laplacian, Hc }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UvAdjacencyElement { pub uv_index: usize, pub flag: u8 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UvEdge { pub a: usize, pub b: usize }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UvInitialStrokeElement { pub uv_index: usize, pub initial_uv: [f32; 2], pub strength: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UvInitialStroke { pub selection: Vec<UvInitialStrokeElement> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UvSculptData {
    pub uvs: Vec<[f32; 2]>, pub adjacency: Vec<Vec<usize>>, pub edges: Vec<UvEdge>,
    pub tool: BrushUvSculptTool, pub strength: f32, pub size: f32, pub invert: bool,
    pub relax_method: RelaxMethod, pub initial_stroke: Option<UvInitialStroke>,
    pub boundary: Vec<bool>,
}
pub fn set_element_flag(el: &mut UvAdjacencyElement, flag: u8) { el.flag |= flag; }
pub fn uv_element_offset_from_face_get(face_offsets: &[usize], face: usize) -> Option<usize> {
    face_offsets.get(face).copied()
}
pub fn apply_sculpt_data_constraints(data: &UvSculptData, uv: &mut [f32; 2]) {
    let _ = data;
    // UV sculpt keeps coordinates finite; no hard 0..1 clamp upstream.
    for v in uv.iter_mut() { if !v.is_finite() { *v = 0.0; } }
}
/// Brush falloff: full at center, zero at radius (smooth curve stand-in).
pub fn calc_strength(data: &UvSculptData, dist: f32, radius: f32) -> f32 {
    if radius <= 0.0 || dist >= radius { return 0.0; }
    let t = 1.0 - dist / radius;
    (data.strength * t * t * (3.0 - 2.0 * t)).clamp(0.0, 1.0)
}
fn dist2(a: [f32; 2], b: [f32; 2]) -> f32 { let d = [a[0]-b[0], a[1]-b[1]]; d[0]*d[0]+d[1]*d[1] }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TempUvData { pub p: [f32; 2] }
pub fn tri_weight_v3(method: RelaxMethod, v1: [f32; 2], v2: [f32; 2], v3: [f32; 2]) -> f32 {
    match method {
        RelaxMethod::Laplacian => 1.0,
        RelaxMethod::Hc => {
            let area = ((v2[0]-v1[0])*(v3[1]-v1[1]) - (v3[0]-v1[0])*(v2[1]-v1[1])).abs() / 2.0;
            area.max(f32::EPSILON)
        }
    }
}
fn relaxation_targets(data: &UvSculptData, method: RelaxMethod) -> Vec<[f32; 2]> {
    data.uvs.iter().enumerate().map(|(i, uv)| {
        let neighbors = match data.adjacency.get(i) { Some(n) if !n.is_empty() => n, _ => return *uv };
        let mut sum = [0.0f32; 2]; let mut wsum = 0.0f32;
        for &j in neighbors {
            if let Some(nuv) = data.uvs.get(j) {
                let w = tri_weight_v3(method, *uv, *nuv, *uv);
                sum[0] += nuv[0] * w; sum[1] += nuv[1] * w; wsum += w;
            }
        }
        if wsum == 0.0 { *uv } else { [sum[0]/wsum, sum[1]/wsum] }
    }).collect()
}
pub fn laplacian_relaxation_iteration_uv(data: &mut UvSculptData, mouse: [f32; 2],
                                          alpha: f32, radius_sq: f32) {
    let targets = relaxation_targets(data, RelaxMethod::Laplacian);
    apply_relax(data, &targets, mouse, alpha, radius_sq);
}
pub fn hc_relaxation_iteration_uv(data: &mut UvSculptData, mouse: [f32; 2],
                                   alpha: f32, radius_sq: f32) {
    let targets = relaxation_targets(data, RelaxMethod::Hc);
    apply_relax(data, &targets, mouse, alpha, radius_sq);
}
fn apply_relax(data: &mut UvSculptData, targets: &[[f32; 2]], mouse: [f32; 2],
               alpha: f32, radius_sq: f32) {
    let radius = radius_sq.sqrt();
    for i in 0..data.uvs.len() {
        if data.boundary.get(i).copied().unwrap_or(false) { continue; }
        let d2 = dist2(data.uvs[i], mouse);
        if d2 <= radius_sq {
            let strength = alpha * calc_strength(data, d2.sqrt(), radius);
            data.uvs[i][0] = (1.0-strength)*data.uvs[i][0] + strength*targets[i][0];
            data.uvs[i][1] = (1.0-strength)*data.uvs[i][1] + strength*targets[i][1];
            let mut uv = data.uvs[i];
            apply_sculpt_data_constraints(data, &mut uv);
            data.uvs[i] = uv;
        }
    }
}
pub fn relaxation_iteration_uv(data: &mut UvSculptData, mouse: [f32; 2], alpha: f32,
                               radius_sq: f32, method: RelaxMethod) {
    match method {
        RelaxMethod::Laplacian => laplacian_relaxation_iteration_uv(data, mouse, alpha, radius_sq),
        RelaxMethod::Hc => hc_relaxation_iteration_uv(data, mouse, alpha, radius_sq),
    }
}
pub fn uv_sculpt_radius(data: &UvSculptData, width: f32, zoomx: f32) -> f32 {
    if width == 0.0 || zoomx == 0.0 { return 0.0; }
    (data.size / 2.0) / (width * zoomx)
}
pub fn uv_sculpt_stroke_init(uvs: Vec<[f32; 2]>, adjacency: Vec<Vec<usize>>,
                             tool: BrushUvSculptTool, strength: f32, size: f32,
                             invert: bool, mouse: [f32; 2], width: f32, zoomx: f32)
                             -> UvSculptData {
    let mut data = UvSculptData { uvs, adjacency, tool, strength, size, invert,
        boundary: Vec::new(), ..Default::default() };
    data.boundary = vec![false; data.uvs.len()];
    if tool == BrushUvSculptTool::Grab {
        let radius = uv_sculpt_radius(&data, width, zoomx);
        let radius_sq = radius * radius;
        let selection = data.uvs.iter().enumerate()
            .filter(|(_, uv)| dist2(**uv, mouse) <= radius_sq)
            .map(|(i, uv)| UvInitialStrokeElement { uv_index: i, initial_uv: *uv,
                strength: strength * calc_strength(&data, dist2(*uv, mouse).sqrt(), radius) })
            .collect();
        data.initial_stroke = Some(UvInitialStroke { selection });
    }
    data
}
pub fn uv_sculpt_stroke_apply(data: &mut UvSculptData, mouse: [f32; 2], diff: [f32; 2],
                              width: f32, zoomx: f32) {
    let alpha = data.strength;
    let radius = uv_sculpt_radius(data, width, zoomx);
    let radius_sq = radius * radius;
    match data.tool {
        BrushUvSculptTool::Pinch => {
            let sign = if data.invert { -1.0 } else { 1.0 };
            for i in 0..data.uvs.len() {
                let d2 = dist2(data.uvs[i], mouse);
                if d2 <= radius_sq {
                    let strength = alpha * calc_strength(data, d2.sqrt(), radius);
                    let delta = [mouse[0]-data.uvs[i][0], mouse[1]-data.uvs[i][1]];
                    data.uvs[i][0] += sign * strength * delta[0] * 0.001;
                    data.uvs[i][1] += sign * strength * delta[1] * 0.001;
                }
            }
            let _ = diff;
        }
        BrushUvSculptTool::Relax => {
            relaxation_iteration_uv(data, mouse, alpha, radius_sq, data.relax_method);
        }
        BrushUvSculptTool::Grab => {
            if let Some(initial) = data.initial_stroke.clone() {
                for el in &initial.selection {
                    if let Some(uv) = data.uvs.get_mut(el.uv_index) {
                        uv[0] = el.initial_uv[0] + el.strength * diff[0];
                        uv[1] = el.initial_uv[1] + el.strength * diff[1];
                    }
                }
            }
        }
    }
}
pub fn uv_sculpt_stroke_exit(data: &mut UvSculptData) { data.initial_stroke = None; }
pub fn uv_sculpt_stroke_invoke(data: &UvSculptData) -> OpStatus {
    if data.uvs.is_empty() { OpStatus::Cancelled } else { OpStatus::RunningModal }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvEvent { MouseMove, Confirm, Cancel }
pub fn uv_sculpt_stroke_modal(data: &mut UvSculptData, event: UvEvent, mouse: [f32; 2],
                              diff: [f32; 2], width: f32, zoomx: f32) -> OpStatus {
    match event {
        UvEvent::MouseMove => { uv_sculpt_stroke_apply(data, mouse, diff, width, zoomx);
            OpStatus::RunningModal }
        UvEvent::Confirm => { uv_sculpt_stroke_exit(data); OpStatus::Finished }
        UvEvent::Cancel => { uv_sculpt_stroke_exit(data); OpStatus::Cancelled }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn data(tool: BrushUvSculptTool) -> UvSculptData {
        uv_sculpt_stroke_init(vec![[0.0,0.0],[1.0,0.0],[0.5,0.5]],
            vec![vec![1,2], vec![0,2], vec![0,1]], tool, 1.0, 200.0, false,
            [0.5,0.5], 100.0, 1.0)
    }
    #[test] fn grab_moves_selection() {
        let mut d = data(BrushUvSculptTool::Grab);
        assert!(d.initial_stroke.as_ref().unwrap().selection.len() >= 1);
        uv_sculpt_stroke_apply(&mut d, [0.5,0.5], [0.1, 0.0], 100.0, 1.0);
        assert!(d.uvs[2][0] > 0.5);
    }
    #[test] fn relax_pulls_to_neighbors() {
        let mut d = data(BrushUvSculptTool::Relax);
        let before = d.uvs[2];
        uv_sculpt_stroke_apply(&mut d, [0.5,0.5], [0.0,0.0], 100.0, 1.0);
        // Neighbors average to (0.5, 0); center y must decrease toward 0.
        assert!(d.uvs[2][1] < before[1]);
    }
    #[test] fn strength_and_table() {
        let d = data(BrushUvSculptTool::Pinch);
        assert_eq!(calc_strength(&d, 2.0, 1.0), 0.0);
        assert!(calc_strength(&d, 0.0, 1.0) > 0.0);
        assert_eq!(OPERATORS.len(), 3);
        assert_eq!(BrushUvSculptTool::Pinch as i32, 2);
    }
}
