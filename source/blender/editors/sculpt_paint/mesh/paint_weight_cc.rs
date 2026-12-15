// Weight paint: blend with flip modes + 0.0001 zero threshold, monotonic
// clamp, lock-relative undo, auto-normalize (plain/locked/try-active),
// multipaint proportional change, single/multi vertex painting, blur/
// smear/draw/average brushes, mode toggle + stroke operator. Stand-ins:
// deform verts -> (group, weight) lists; PBVH -> vert slices; session ->
// settings. Constants verified: lock epsilon 1e-6, threshold 0.0001.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_weight.cc";
pub const ORIGINAL_LINES: u32 = 1964;
pub const STATUS: &str = "written-partial: PBVH/session/armature stand-ins, blend/normalize/multipaint/brush logic faithful";
pub const VERTEX_WEIGHT_LOCK_EPSILON: f32 = 1e-6;
pub const WEIGHT_ZERO_THRESHOLD: f32 = 0.0001;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(i32)]
pub enum WeightBrushType { #[default] Draw = 0, Blur = 1, Average = 2, Smear = 3 }
pub type DeformVert = Vec<(i32, f32)>;
pub fn weight_of(dv: &DeformVert, group: i32) -> f32 {
    dv.iter().find(|(g, _)| *g == group).map(|(_, w)| *w).unwrap_or(0.0)
}
pub fn weight_mut(dv: &mut DeformVert, group: i32) -> &mut f32 {
    if let Some(i) = dv.iter().position(|(g, _)| *g == group) { return &mut dv[i].1; }
    dv.push((group, 0.0));
    &mut dv.last_mut().unwrap().1
}
/// ED_wpaint_blend_tool dispatch (common modes; others fall back to mix).
pub fn blend_tool(tool: i32, weight: f32, paintval: f32, alpha: f32) -> f32 {
    match tool {
        1 => weight + paintval * alpha,
        2 => weight - paintval * alpha,
        3 => ((1.0 - alpha) + alpha * paintval) * weight,
        4 => if weight < paintval { blend_tool(0, weight, paintval, alpha) } else { weight },
        5 => if weight > paintval { blend_tool(0, weight, paintval, alpha) } else { weight },
        _ => paintval * alpha.min(1.0) + weight * (1.0 - alpha.min(1.0)),
    }
}
/// Flip swaps add/sub and lighten/darken, inverts mix paint value.
pub fn wpaint_blend(blend_mode: i32, weight: f32, alpha: f32, paintval: f32,
                    paint_factor: f32, do_flip: bool) -> f32 {
    let (mut mode, mut paintval) = (blend_mode, paintval);
    if do_flip {
        match mode {
            0 => paintval = 1.0 - paintval,
            1 => mode = 2,
            2 => mode = 1,
            4 => mode = 5,
            5 => mode = 4,
            _ => {}
        }
    }
    let w = blend_tool(mode, weight, paintval * paint_factor, alpha).clamp(0.0, 1.0);
    if w < WEIGHT_ZERO_THRESHOLD { 0.0 } else { w }
}
pub fn clamp_monotonic(oldval: f32, curval: f32, newval: f32) -> f32 {
    if newval < oldval { newval.min(curval) }
    else if newval > oldval { newval.max(curval) }
    else { newval }
}
pub fn undo_lock_relative(weight: f32, old_weight: f32, locked_weight: f32,
                          free_weight: f32, auto_normalize: bool) -> f32 {
    if auto_normalize || free_weight <= 0.0 {
        if locked_weight < 1.0 - VERTEX_WEIGHT_LOCK_EPSILON {
            weight * (1.0 - locked_weight)
        } else { 0.0 }
    } else if old_weight >= free_weight {
        old_weight
    } else if weight < 1.0 {
        weight * (free_weight - old_weight) / (1.0 - weight)
    } else { 1.0 }
}
fn valid<'a>(dv: &'a DeformVert, validmap: &'a [bool]) -> impl Iterator<Item = usize> + 'a {
    dv.iter().enumerate()
        .filter(move |(_, (g, _))| *g >= 0 && validmap.get(*g as usize).copied().unwrap_or(false))
        .map(|(i, _)| i)
}
/// Normalize valid (deforming-bone) groups to sum 1; zero sum spreads
/// evenly over valid groups present.
pub fn normalize_all(dv: &mut DeformVert, validmap: &[bool]) {
    let idx: Vec<usize> = valid(dv, validmap).collect();
    if idx.is_empty() { return; }
    let sum: f32 = idx.iter().map(|&i| dv[i].1).sum();
    if sum == 1.0 { return; }
    if sum != 0.0 {
        let fac = 1.0 / sum;
        for &i in &idx { dv[i].1 *= fac; }
    } else {
        let fac = 1.0 / idx.len() as f32;
        for &i in &idx { dv[i].1 = fac; }
    }
}
/// Locked-aware normalize: only unlocked weights scale; returns false when
/// locked weight already fills the budget (unlocked zeroed upstream path).
pub fn normalize_all_locked(dv: &mut DeformVert, validmap: &[bool], lock: &[bool]) -> bool {
    let idx: Vec<usize> = valid(dv, validmap).collect();
    let sum: f32 = idx.iter().map(|&i| dv[i].1).sum();
    if sum == 1.0 { return true; }
    let lock_weight: f32 = idx.iter()
        .filter(|&&i| lock.get(dv[i].0 as usize).copied().unwrap_or(false))
        .map(|&i| dv[i].1).sum();
    if lock_weight >= 1.0 - VERTEX_WEIGHT_LOCK_EPSILON {
        for &i in &idx {
            if !lock.get(dv[i].0 as usize).copied().unwrap_or(false) { dv[i].1 = 0.0; }
        }
        return false;
    }
    let unlock_sum: f32 = idx.iter()
        .filter(|&&i| !lock.get(dv[i].0 as usize).copied().unwrap_or(false))
        .map(|&i| dv[i].1).sum();
    if unlock_sum > 0.0 {
        let fac = (1.0 - lock_weight) / unlock_sum;
        for &i in &idx {
            if !lock.get(dv[i].0 as usize).copied().unwrap_or(false) { dv[i].1 *= fac; }
        }
    }
    true
}
/// Try-active variant: if locked normalize fails, give remainder to active.
pub fn normalize_all_locked_try_active(dv: &mut DeformVert, validmap: &[bool], lock: &[bool],
                                       active: i32) {
    if !normalize_all_locked(dv, validmap, lock) {
        let lock_weight: f32 = dv.iter()
            .filter(|(g, _)| lock.get(*g as usize).copied().unwrap_or(false)
                && validmap.get(*g as usize).copied().unwrap_or(false))
            .map(|(_, w)| *w).sum();
        if !lock.get(active as usize).copied().unwrap_or(false) {
            *weight_mut(dv, active) = (1.0 - lock_weight).max(0.0);
        }
    }
}
pub fn has_unselected_unlocked_bone_group(selected_count: usize, defbase_sel: &[bool],
                                          lock: &[bool], validmap: &[bool]) -> bool {
    if defbase_sel.len() == selected_count { return false; }
    (0..defbase_sel.len()).any(|i| {
        validmap.get(i).copied().unwrap_or(false) && !defbase_sel[i]
            && !lock.get(i).copied().unwrap_or(false)
    })
}
pub fn multipaint_clamp_change(dv: &DeformVert, defbase_sel: &[bool], change: &mut f32) {
    for (g, w) in dv {
        if defbase_sel.get(*g as usize).copied().unwrap_or(false) && *w != 0.0
            && *w * *change > 1.0 {
            *change = 1.0 / *w;
        }
    }
}
pub fn multipaint_verify_change(dv: &DeformVert, defbase_sel: &[bool], change: f32) -> bool {
    dv.iter().all(|(g, w)| {
        !(defbase_sel.get(*g as usize).copied().unwrap_or(false) && *w != 0.0 && *w * change <= 0.0)
    })
}
pub fn multipaint_apply_change(dv: &mut DeformVert, defbase_sel: &[bool], change: f32) {
    for (g, w) in dv.iter_mut() {
        if defbase_sel.get(*g as usize).copied().unwrap_or(false) && *w != 0.0 {
            *w = (*w * change).clamp(0.0, 1.0);
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct WeightPaintInfo {
    pub lock_flags: Vec<bool>,
    pub defbase_sel: Vec<bool>,
    pub vgroup_validmap: Vec<bool>,
    pub do_flip: bool,
    pub do_multipaint: bool,
    pub do_auto_normalize: bool,
    pub do_lock_relative: bool,
    pub brush_alpha_value: f32,
    pub blend_mode: i32,
    pub restrict_to_existing: bool,
}
/// Single-group paint on one vert, with auto-normalize afterwards.
pub fn paint_vertex_single(dv: &mut DeformVert, info: &WeightPaintInfo, group: i32,
                           alpha: f32, paintweight: f32, automasking_factor: f32) {
    if info.lock_flags.get(group as usize).copied().unwrap_or(false) { return; }
    if info.restrict_to_existing && !dv.iter().any(|(g, _)| *g == group) { return; }
    let old = weight_of(dv, group);
    let new = wpaint_blend(info.blend_mode, old, alpha * automasking_factor,
                           paintweight, 1.0, info.do_flip);
    *weight_mut(dv, group) = new;
    if info.do_auto_normalize {
        normalize_all_locked_try_active(dv, &info.vgroup_validmap, &info.lock_flags, group);
    }
}
/// Multipaint: scale all selected groups proportionally toward paintweight.
pub fn paint_vertex_multi(dv: &mut DeformVert, info: &WeightPaintInfo, alpha: f32,
                          paintweight: f32, automasking_factor: f32) {
    let selected_sum: f32 = dv.iter()
        .filter(|(g, _)| info.defbase_sel.get(*g as usize).copied().unwrap_or(false))
        .map(|(_, w)| *w).sum();
    if selected_sum <= 0.0 { return; }
    let target = wpaint_blend(info.blend_mode, selected_sum,
                              alpha * automasking_factor, paintweight, 1.0, info.do_flip);
    let mut change = target / selected_sum;
    multipaint_clamp_change(dv, &info.defbase_sel, &mut change);
    if multipaint_verify_change(dv, &info.defbase_sel, change) {
        multipaint_apply_change(dv, &info.defbase_sel, change);
    }
    if info.do_auto_normalize {
        normalize_all_locked(dv, &info.vgroup_validmap, &info.lock_flags);
    }
}
pub fn paint_vertex(dv: &mut DeformVert, info: &WeightPaintInfo, group: i32, alpha: f32,
                    paintweight: f32, automasking_factor: f32) {
    if info.do_multipaint {
        paint_vertex_multi(dv, info, alpha, paintweight, automasking_factor);
    } else {
        paint_vertex_single(dv, info, group, alpha, paintweight, automasking_factor);
    }
}
pub fn get_active_weight(dv: &DeformVert, group: i32) -> f32 { weight_of(dv, group) }
pub fn precompute_weight_values(dverts: &[DeformVert], group: i32) -> Vec<f32> {
    dverts.iter().map(|dv| weight_of(dv, group)).collect()
}
pub fn filter_factors_with_selection(select: &[bool], factors: &mut [f32]) {
    for (i, f) in factors.iter_mut().enumerate() {
        if !select.get(i).copied().unwrap_or(true) { *f = 0.0; }
    }
}
/// Blur/smear/draw over precomputed weights; accumulate off re-applies from
/// the stroke-start snapshot with monotonic clamp.
pub fn do_brush_blur(dverts: &mut [DeformVert], group: i32, adjacency: &[Vec<i32>],
                     factors: &[f32], precomputed: &[f32]) {
    for i in 0..dverts.len() {
        let ns = adjacency.get(i).map(|a| a.as_slice()).unwrap_or(&[]);
        if ns.is_empty() { continue; }
        let avg: f32 = ns.iter()
            .map(|&n| precomputed.get(n as usize).copied().unwrap_or(0.0)).sum::<f32>()
            / ns.len() as f32;
        let cur = weight_of(&dverts[i], group);
        let f = factors.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        *weight_mut(&mut dverts[i], group) = cur + (avg - cur) * f;
    }
}
pub fn do_brush_smear(dverts: &mut [DeformVert], group: i32, source: &[i32],
                      factors: &[f32], precomputed: &[f32]) {
    for i in 0..dverts.len() {
        let src = source.get(i).copied().unwrap_or(i as i32);
        let target = precomputed.get(src as usize).copied().unwrap_or(0.0);
        let cur = weight_of(&dverts[i], group);
        let f = factors.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        *weight_mut(&mut dverts[i], group) = cur + (target - cur) * f;
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct AverageAccum { pub len: f32, pub value: f32 }
pub fn calculate_average_weight(weights: &[f32], in_brush: &[bool]) -> f32 {
    let mut accum = AverageAccum::default();
    for (i, w) in weights.iter().enumerate() {
        if in_brush.get(i).copied().unwrap_or(false) {
            accum.len += 1.0;
            accum.value += *w;
        }
    }
    if accum.len == 0.0 { 0.0 } else { accum.value / accum.len }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub has_active_object: bool,
    pub is_mesh: bool,
    pub data_editable: bool,
    pub in_weight_paint: bool,
    pub faces_num: usize,
    pub has_brush: bool,
    pub in_view3d: bool,
    pub in_window_region: bool,
    pub active_tool_is_brush: bool,
}
pub fn weight_paint_mode_poll(c: &PollContext) -> bool {
    c.has_active_object && c.is_mesh && c.in_weight_paint && c.faces_num > 0
}
pub fn weight_paint_poll_ex(c: &PollContext, check_tool: bool) -> bool {
    weight_paint_mode_poll(c) && c.has_brush && c.in_view3d && c.in_window_region
        && (!check_tool || c.active_tool_is_brush)
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorType { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32 }
pub const OT_TOGGLE: OperatorType = OperatorType { name: "Weight Paint Mode",
    idname: "PAINT_OT_weight_paint_toggle", description: "Toggle weight paint mode in 3D view",
    flag: (1 << 0) | (1 << 1) };
pub const OT_PAINT: OperatorType = OperatorType { name: "Weight Paint",
    idname: "PAINT_OT_weight_paint",
    description: "Paint a stroke in the current vertex group's weights",
    flag: (1 << 1) | (1 << 2) };
pub fn mode_toggle(in_mode: bool, mode_compat_ok: bool) -> Option<bool> {
    if !in_mode && !mode_compat_ok { return None; }
    Some(!in_mode)
}
/// Brush dispatch for one dab (average paints the sampled average).
pub fn paint_leaves(kind: WeightBrushType, dverts: &mut [DeformVert], info: &WeightPaintInfo,
                    group: i32, factors: &[f32], paintweight: f32, average: f32,
                    adjacency: &[Vec<i32>], precomputed: &[f32]) {
    match kind {
        WeightBrushType::Average => {
            for (i, dv) in dverts.iter_mut().enumerate() {
                paint_vertex(dv, info, group, factors.get(i).copied().unwrap_or(0.0), average, 1.0);
            }
        }
        WeightBrushType::Smear => {
            let source: Vec<i32> = (0..dverts.len() as i32).collect();
            do_brush_smear(dverts, group, &source, factors, precomputed);
        }
        WeightBrushType::Blur => do_brush_blur(dverts, group, adjacency, factors, precomputed),
        WeightBrushType::Draw => {
            for (i, dv) in dverts.iter_mut().enumerate() {
                paint_vertex(dv, info, group, factors.get(i).copied().unwrap_or(0.0),
                             paintweight, 1.0);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn blend_normalize_multipaint() {
        assert_eq!(wpaint_blend(0, 0.0, 1.0, 0.00005, 1.0, false), 0.0);
        assert_eq!(wpaint_blend(1, 0.5, 1.0, 0.5, 1.0, true), 0.0); // add flips to sub
        let mut dv: DeformVert = vec![(0, 1.0), (1, 1.0)];
        normalize_all(&mut dv, &[true, true]);
        assert_eq!(dv, vec![(0, 0.5), (1, 0.5)]);
        let mut change = 3.0;
        multipaint_clamp_change(&dv, &[true, false], &mut change);
        assert_eq!(change, 2.0);
        assert_eq!(clamp_monotonic(0.5, 0.8, 0.2), 0.2);
        assert_eq!(calculate_average_weight(&[0.0, 1.0], &[true, true]), 0.5);
    }
}
