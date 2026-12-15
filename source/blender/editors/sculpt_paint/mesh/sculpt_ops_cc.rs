//! Sculpt operators: persistent base, BVH rebuild, symmetrize, mode toggle,
//! mask-by-color / cavity / boundary, operator registry.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_ops.cc";
pub const ORIGINAL_LINES: u32 = 1465;
pub const STATUS: &str = "written-partial: PBVH/BMesh/multires storage, automasking cache, depsgraph/notifier/undo plumbing";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PbvhType { Mesh, Grids, BMesh }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub undo: bool,
    pub depends_on_cursor: bool, pub poll: &'static str }
const fn op(idname: &'static str, name: &'static str, description: &'static str,
            undo: bool, cursor: bool, poll: &'static str) -> OperatorDef {
    OperatorDef { idname, name, description, register: true, undo,
                  depends_on_cursor: cursor, poll }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("SCULPT_OT_set_persistent_base", "Set Persistent Base",
       "Reset the copy of the mesh that is being sculpted on", true, false, "sculpt_mode_poll"),
    op("SCULPT_OT_optimize", "Rebuild BVH",
       "Recalculate the sculpt BVH to improve performance", false, false, "sculpt_mode_poll"),
    op("SCULPT_OT_symmetrize", "Symmetrize", "Symmetrize the topology modifications",
       false, false, "no_multires_poll"),
    op("SCULPT_OT_sculptmode_toggle", "Sculpt Mode", "Toggle sculpt mode in 3D view",
       true, false, "ED_operator_object_active_editable_mesh_from_view_layer"),
    op("SCULPT_OT_mask_by_color", "Mask by Color",
       "Creates a mask based on the active color attribute", true, true, "sculpt_mode_poll"),
    op("SCULPT_OT_mask_from_cavity", "Mask From Cavity",
       "Creates a mask based on the curvature of the surface", true, false, "sculpt_mode_poll"),
    op("SCULPT_OT_mask_from_boundary", "Mask From Boundary",
       "Creates a mask based on the boundaries of the surface", true, false, "sculpt_mode_poll"),
];
/// Every operator appended by `operatortypes_sculpt`, in upstream order.
pub const REGISTERED_OPERATORS: &[&str] = &[
    "SCULPT_OT_brush_stroke", "SCULPT_OT_sculptmode_toggle", "SCULPT_OT_set_persistent_base",
    "SCULPT_OT_dynamic_topology_toggle", "SCULPT_OT_optimize", "SCULPT_OT_symmetrize",
    "SCULPT_OT_detail_flood_fill", "SCULPT_OT_sample_detail_size", "SCULPT_OT_mesh_filter",
    "SCULPT_OT_mask_filter", "SCULPT_OT_set_pivot_position", "SCULPT_OT_face_sets_create",
    "SCULPT_OT_face_set_change_visibility", "SCULPT_OT_face_sets_randomize_colors",
    "SCULPT_OT_face_sets_init", "SCULPT_OT_face_sets_edit", "SCULPT_OT_cloth_filter",
    "SCULPT_OT_face_set_lasso_gesture", "SCULPT_OT_face_set_box_gesture",
    "SCULPT_OT_face_set_line_gesture", "SCULPT_OT_face_set_polyline_gesture",
    "SCULPT_OT_trim_box_gesture", "SCULPT_OT_trim_lasso_gesture",
    "SCULPT_OT_trim_line_gesture", "SCULPT_OT_trim_polyline_gesture",
    "SCULPT_OT_project_line_gesture", "SCULPT_OT_color_filter", "SCULPT_OT_mask_by_color",
    "SCULPT_OT_dyntopo_detail_size_edit", "SCULPT_OT_mask_init", "SCULPT_OT_expand",
    "SCULPT_OT_mask_from_cavity", "SCULPT_OT_mask_from_boundary",
    "SCULPT_OT_paint_mask_extract", "SCULPT_OT_face_set_extract", "SCULPT_OT_paint_mask_slice",
];
pub fn keymap_sculpt() -> &'static [&'static str] { &["filter::modal_keymap"] }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PersistentBase { pub co: Vec<[f32; 3]>, pub no: Vec<[f32; 3]>,
    pub disp: Vec<f32>, pub grid_size: i32, pub grids_num: i32 }
pub fn set_persistent_base_exec(visible: bool, has_session: bool, kind: PbvhType,
    positions: &[[f32; 3]], normals: &[[f32; 3]], grid_size: i32, grids_num: i32,
    out: &mut PersistentBase) -> OpStatus {
    if !visible || !has_session || kind == PbvhType::BMesh { return OpStatus::Cancelled; }
    out.co = positions.to_vec(); out.no = normals.to_vec();
    out.disp = if kind == PbvhType::Grids { vec![0.0; positions.len()] } else { Vec::new() };
    if kind == PbvhType::Grids { out.grid_size = grid_size; out.grids_num = grids_num; }
    OpStatus::Finished
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptimizeState { pub pbvh_freed: bool, pub geometry_tagged: bool, pub draw_notified: bool }
pub fn optimize_exec(state: &mut OptimizeState) -> OpStatus {
    *state = OptimizeState { pbvh_freed: true, geometry_tagged: true, draw_notified: true };
    OpStatus::Finished
}
pub fn no_multires_poll(has_object: bool, is_mesh: bool, sculpt_poll: bool,
                       has_session: bool, pbvh: Option<PbvhType>) -> bool {
    has_object && is_mesh && sculpt_poll && has_session
        && matches!(pbvh, Some(PbvhType::Mesh | PbvhType::BMesh))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SymmetrizeProps { pub merge_tolerance: f32 }
impl Default for SymmetrizeProps { fn default() -> Self { Self { merge_tolerance: 0.0005 } } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymmetrizePlan { BMeshDyntopo, MeshMirror, Cancelled }
pub fn symmetrize_exec(visible: bool, pbvh: Option<PbvhType>,
                       props: SymmetrizeProps) -> (OpStatus, SymmetrizePlan, f32) {
    let dist = props.merge_tolerance.max(0.0);
    if !visible { return (OpStatus::Cancelled, SymmetrizePlan::Cancelled, dist); }
    match pbvh {
        Some(PbvhType::BMesh) => (OpStatus::Finished, SymmetrizePlan::BMeshDyntopo, dist),
        Some(PbvhType::Mesh) => (OpStatus::Finished, SymmetrizePlan::MeshMirror, dist),
        _ => (OpStatus::Cancelled, SymmetrizePlan::Cancelled, dist),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DyntopoWarning { #[default] None, Attributes, Modifier }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModeEnterPlan { pub warnings: Vec<&'static str>, pub init_face_sets: bool,
    pub enable_dyntopo: bool, pub dyntopo_disabled_reason: Option<&'static str>,
    pub clear_dyntopo_flag: bool, pub sync_tagged: bool }
pub fn object_sculpt_mode_enter(scale: [f32; 3], negative_scale: bool, has_face_sets: bool,
    dyntopo_flag: bool, all_triangles: bool, has_multires: bool,
    warning: DyntopoWarning, force_dyntopo: bool) -> ModeEnterPlan {
    let mut plan = ModeEnterPlan { init_face_sets: has_face_sets, sync_tagged: true, ..Default::default() };
    let uniform = (scale[0] - scale[1]).abs() < 1e-4 && (scale[1] - scale[2]).abs() < 1e-4;
    if !uniform {
        plan.warnings.push("Object has non-uniform scale, sculpting may be unpredictable");
    } else if negative_scale {
        plan.warnings.push("Object has negative scale, sculpting may be unpredictable");
    }
    if dyntopo_flag {
        let unsupported = if !all_triangles { Some("non-triangle face") }
            else if has_multires { Some("multi-res modifier") }
            else if warning == DyntopoWarning::Modifier { Some("constructive modifier") }
            else { None };
        if warning == DyntopoWarning::Attributes && unsupported.is_none() {
            plan.warnings.push("Dyntopo will not preserve face sets, colors, UVs, or other attributes");
        }
        if unsupported.is_none() || force_dyntopo { plan.enable_dyntopo = true; }
        else { plan.dyntopo_disabled_reason = unsupported; plan.clear_dyntopo_flag = true; }
    }
    plan
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModeExitPlan { pub disable_dyntopo_with_undo: bool, pub restore_dyntopo_flag: bool,
    pub geometry_tagged: bool }
pub fn object_sculpt_mode_exit(dyntopo_flag: bool) -> ModeExitPlan {
    ModeExitPlan { disable_dyntopo_with_undo: dyntopo_flag,
                   restore_dyntopo_flag: dyntopo_flag, geometry_tagged: true }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TogglePlan { Enter, Exit, Cancelled }
pub fn sculpt_mode_toggle_exec(is_sculpt: bool, mode_compat_ok: bool) -> (OpStatus, TogglePlan) {
    if !is_sculpt && !mode_compat_ok { return (OpStatus::Cancelled, TogglePlan::Cancelled); }
    (OpStatus::Finished, if is_sculpt { TogglePlan::Exit } else { TogglePlan::Enter })
}
/// Undo step is pushed on enter only without dyntopo and at undo depth <= 1.
pub fn toggle_pushes_enter_undo(is_sculpt_after: bool, dyntopo_flag: bool, op_undo_depth: i32) -> bool {
    is_sculpt_after && !dyntopo_flag && op_undo_depth <= 1
}

pub mod mask {
    use super::OpStatus;
    pub const MASK_BY_COLOR_SLOPE: f32 = 0.25;
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct MaskByColorProps { pub contiguous: bool, pub invert: bool,
        pub preserve_previous_mask: bool, pub threshold: f32, pub location: [i32; 2] }
    impl MaskByColorProps { pub fn new() -> Self { Self { threshold: 0.35, ..Default::default() } } }
    pub fn color_delta_get(a: [f32; 3], b: [f32; 3], threshold: f32, invert: bool) -> f32 {
        let d = ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt()
            / std::f32::consts::SQRT_2.max(3.0f32.sqrt());
        let len = if d < threshold - MASK_BY_COLOR_SLOPE { 1.0 }
            else if d >= threshold { 0.0 }
            else { (threshold - d) / MASK_BY_COLOR_SLOPE };
        if invert { 1.0 - len } else { len }
    }
    pub fn final_mask_get(current: f32, new: f32, invert: bool, preserve: bool) -> f32 {
        if preserve { if invert { current.min(new) } else { current.max(new) } } else { new }
    }
    fn normalized_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt() / 3.0f32.sqrt()
    }
    pub fn mask_by_color_full_mesh(colors: &[[f32; 3]], active: usize, props: MaskByColorProps,
                                   mask: &mut [f32]) {
        let Some(&active_color) = colors.get(active) else { return };
        for (i, c) in colors.iter().enumerate() {
            if let Some(m) = mask.get_mut(i) {
                let new = color_delta_get(active_color, *c, props.threshold, props.invert);
                *m = final_mask_get(*m, new, props.invert, props.preserve_previous_mask);
            }
        }
    }
    pub fn mask_by_color_contiguous_mesh(colors: &[[f32; 3]], neighbors: &[Vec<usize>],
        active: usize, props: MaskByColorProps, mask: &mut [f32]) {
        let Some(&active_color) = colors.get(active) else { return };
        let mut new_mask = vec![if props.invert { 1.0 } else { 0.0 }; colors.len()];
        let mut seen = vec![false; colors.len()];
        let mut stack = vec![active]; seen[active] = true;
        while let Some(v) = stack.pop() {
            new_mask[v] = color_delta_get(colors[v], active_color, props.threshold, props.invert);
            if normalized_distance(colors[v], active_color) <= props.threshold {
                if let Some(ns) = neighbors.get(v) {
                    for &n in ns { if n < colors.len() && !seen[n] { seen[n] = true; stack.push(n); } }
                }
            }
        }
        for (i, m) in mask.iter_mut().enumerate() {
            if i < new_mask.len() {
                *m = final_mask_get(*m, new_mask[i], props.invert, props.preserve_previous_mask);
            }
        }
    }
    pub fn mask_by_color(visible: bool, color_supported: bool, active_vert: Option<usize>,
        colors: &[[f32; 3]], neighbors: &[Vec<usize>], props: MaskByColorProps,
        mask: &mut [f32]) -> OpStatus {
        if !visible || !color_supported { return OpStatus::Cancelled; }
        let Some(active) = active_vert else { return OpStatus::Cancelled };
        if props.contiguous {
            mask_by_color_contiguous_mesh(colors, neighbors, active, props, mask);
        } else { mask_by_color_full_mesh(colors, active, props, mask); }
        OpStatus::Finished
    }
    pub fn mask_by_color_invoke(props: &mut MaskByColorProps, mval: [i32; 2]) -> [i32; 2] {
        props.location = mval; mval
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    #[repr(i8)]
    pub enum ApplyMaskMode { #[default] Mix = 0, Multiply = 1, Divide = 2, Add = 3, Subtract = 4 }
    pub const MIX_MODES: &[(i8, &str, &str)] = &[(0,"MIX","Mix"),(1,"MULTIPLY","Multiply"),
        (2,"DIVIDE","Divide"),(3,"ADD","Add"),(4,"SUBTRACT","Subtract")];
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    #[repr(i8)]
    pub enum MaskSettingsSource { #[default] Operator = 0, Scene = 1, Brush = 2 }
    pub const SETTINGS_SOURCES: &[(i8, &str, &str, &str)] = &[
        (0,"OPERATOR","Operator","Use settings from operator properties"),
        (2,"BRUSH","Brush","Use settings from brush"),
        (1,"SCENE","Scene","Use settings from scene")];
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct LocalData { pub mask: Vec<f32>, pub factors: Vec<f32>, pub new_mask: Vec<f32> }
    pub fn clamp_mask(mask: &mut [f32]) { for m in mask { *m = m.clamp(0.0, 1.0); } }
    pub fn calc_new_masks(mode: ApplyMaskMode, node_mask: &[f32], new_mask: &mut [f32]) {
        for (i, n) in new_mask.iter_mut().enumerate() {
            let cur = node_mask.get(i).copied().unwrap_or(0.0);
            *n = match mode {
                ApplyMaskMode::Mix => *n,
                ApplyMaskMode::Multiply => cur * *n,
                ApplyMaskMode::Divide => if *n > 0.00001 { cur / *n } else { 0.0 },
                ApplyMaskMode::Add => cur + *n,
                ApplyMaskMode::Subtract => cur - *n,
            };
        }
        clamp_mask(new_mask);
    }
    /// Shared mesh/grids/bmesh apply: invert automask factors, combine, mix by hide*factor.
    pub fn apply_mask_from_settings(mask: &mut [f32], automask_factors: &[f32],
        hide_factors: &[f32], mode: ApplyMaskMode, factor: f32, tls: &mut LocalData) {
        let n = mask.len();
        tls.factors = (0..n).map(|i| hide_factors.get(i).copied().unwrap_or(1.0) * factor).collect();
        tls.new_mask = (0..n).map(|i| 1.0 - automask_factors.get(i).copied().unwrap_or(1.0)).collect();
        tls.mask = mask.to_vec();
        calc_new_masks(mode, &tls.mask.clone(), &mut tls.new_mask);
        for i in 0..n {
            let f = tls.factors[i].clamp(0.0, 1.0);
            mask[i] = tls.mask[i] + (tls.new_mask[i] - tls.mask[i]) * f;
        }
        clamp_mask(mask);
    }
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct CavityProps { pub mix_mode: ApplyMaskMode, pub mix_factor: f32,
        pub settings_source: MaskSettingsSource, pub factor: f32, pub blur_steps: i32,
        pub use_curve: bool, pub invert: bool }
    impl Default for CavityProps {
        fn default() -> Self { Self { mix_mode: ApplyMaskMode::Mix, mix_factor: 1.0,
            settings_source: MaskSettingsSource::Operator, factor: 0.5, blur_steps: 2,
            use_curve: false, invert: false } }
    }
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    #[repr(i8)]
    pub enum MaskBoundaryMode { #[default] Mesh = 0, FaceSets = 1 }
    pub const MASK_BOUNDARY_MODES: &[(i8, &str, &str, &str)] = &[
        (0,"MESH","Mesh","Calculate the boundary mask based on disconnected mesh topology islands"),
        (1,"FACE_SETS","Face Sets","Calculate the boundary mask between face sets")];
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct BoundaryProps { pub mix_mode: ApplyMaskMode, pub mix_factor: f32,
        pub settings_source: MaskSettingsSource, pub boundary_mode: MaskBoundaryMode,
        pub propagation_steps: i32 }
    impl Default for BoundaryProps {
        fn default() -> Self { Self { mix_mode: ApplyMaskMode::Mix, mix_factor: 1.0,
            settings_source: MaskSettingsSource::Operator,
            boundary_mode: MaskBoundaryMode::Mesh, propagation_steps: 1 } }
    }
    /// Layout/draw plan for the redo panels (property-split, no decorate).
    pub fn mask_from_cavity_ui(source: MaskSettingsSource, use_curve: bool,
                               has_sculpt: bool) -> Vec<&'static str> {
        let source = if has_sculpt { source } else { MaskSettingsSource::Operator };
        let mut rows = vec!["mix_mode", "mix_factor"];
        if source == MaskSettingsSource::Operator {
            rows.extend(["factor", "blur_steps", "invert", "use_curve"]);
            if use_curve && has_sculpt { rows.push("automasking_cavity_curve_op"); }
        }
        rows
    }
    pub fn mask_from_boundary_ui(source: MaskSettingsSource, has_sculpt: bool) -> Vec<&'static str> {
        let source = if has_sculpt { source } else { MaskSettingsSource::Operator };
        let mut rows = vec!["mix_mode", "mix_factor"];
        if source == MaskSettingsSource::Operator {
            rows.extend(["boundary_mode", "propagation_steps"]);
        }
        rows
    }
    pub fn mask_from_cavity_exec(visible: bool, has_brush: bool, source: MaskSettingsSource,
        mask: &mut [f32], factors: &[f32], hide: &[f32], props: CavityProps) -> OpStatus {
        if !visible || (source == MaskSettingsSource::Brush && !has_brush) {
            return OpStatus::Cancelled;
        }
        let mut tls = LocalData::default();
        apply_mask_from_settings(mask, factors, hide, props.mix_mode, props.mix_factor, &mut tls);
        OpStatus::Finished
    }
    pub fn mask_from_boundary_exec(visible: bool, has_brush: bool, source: MaskSettingsSource,
        mask: &mut [f32], factors: &[f32], hide: &[f32], props: BoundaryProps) -> OpStatus {
        if !visible || (source == MaskSettingsSource::Brush && !has_brush) {
            return OpStatus::Cancelled;
        }
        let mut tls = LocalData::default();
        apply_mask_from_settings(mask, factors, hide, props.mix_mode, props.mix_factor, &mut tls);
        OpStatus::Finished
    }
}

#[cfg(test)]
mod tests {
    use super::mask::*;
    use super::*;
    #[test] fn registry_and_defaults() {
        assert_eq!(OPERATORS.len(), 7); assert_eq!(REGISTERED_OPERATORS.len(), 36);
        assert_eq!(SymmetrizeProps::default().merge_tolerance, 0.0005);
        assert_eq!(MaskByColorProps::new().threshold, 0.35);
        assert_eq!(CavityProps::default().blur_steps, 2);
        assert_eq!(BoundaryProps::default().propagation_steps, 1);
    }
    #[test] fn color_mask_math() {
        assert_eq!(color_delta_get([0.0;3],[0.0;3],0.35,false), 1.0);
        assert_eq!(color_delta_get([0.0;3],[1.0;3],0.35,false), 0.0);
        assert_eq!(final_mask_get(0.8,0.2,false,true), 0.8);
        assert_eq!(final_mask_get(0.8,0.2,true,true), 0.2);
        let colors = [[0.0;3],[0.0;3],[1.0;3]];
        let nb = vec![vec![1],vec![0,2],vec![1]];
        let mut m = vec![0.0;3];
        mask_by_color_contiguous_mesh(&colors,&nb,0,MaskByColorProps::new(),&mut m);
        assert_eq!(m, vec![1.0,1.0,0.0]);
    }
    #[test] fn apply_modes_and_polls() {
        let mut n = vec![0.5, 0.0];
        calc_new_masks(ApplyMaskMode::Divide, &[1.0,1.0], &mut n);
        assert_eq!(n, vec![1.0,0.0]);
        assert!(no_multires_poll(true,true,true,true,Some(PbvhType::Mesh)));
        assert!(!no_multires_poll(true,true,true,true,Some(PbvhType::Grids)));
        assert_eq!(mask_from_cavity_ui(MaskSettingsSource::Brush,false,true).len(), 2);
    }
}
