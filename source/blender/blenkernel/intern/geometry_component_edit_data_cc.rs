//! Rust port of upstream Blender file `source/blender/blenkernel/intern/geometry_component_edit_data.cc` (commit 7d892b4e).
//! Self-contained: edit-hint payloads and shared-attribute storage are
//! modelled locally (shared data is cloned, same observable values).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_component_edit_data.cc";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written";
/// Saved attribute values (upstream implicit-shared span or materialized copy).
pub type SharedPositions = Option<Vec<[f32; 3]>>;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoEditHints { pub transforms: Vec<[[f32; 4]; 4]> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesEditHints {
    pub orig_point_num: usize,
    pub positions_data: SharedPositions,
}
impl CurvesEditHints {
    pub fn positions(&self) -> Option<&Vec<[f32; 3]>> { self.positions_data.as_ref() }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilDrawingEditHints {
    /// Index of the original drawing, if matched.
    pub drawing_orig: Option<usize>,
    pub positions_data: SharedPositions,
    pub handle_positions_left_data: SharedPositions,
    pub handle_positions_right_data: SharedPositions,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilEditHints {
    pub orig_layer_names: Vec<String>,
    pub drawing_hints: Option<Vec<GreasePencilDrawingEditHints>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshEditHints { pub orig_vert_num: usize }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryComponentEditData {
    pub gizmo_edit_hints: Option<GizmoEditHints>,
    pub curves_edit_hints: Option<CurvesEditHints>,
    pub grease_pencil_edit_hints: Option<GreasePencilEditHints>,
    pub mesh_edit_hints: Option<MeshEditHints>,
    mutable: bool, expired: bool,
}
impl GeometryComponentEditData {
    pub fn new() -> Self { Self { mutable: true, ..Self::default() } }
    pub fn is_mutable(&self) -> bool { self.mutable }
    pub fn is_expired(&self) -> bool { self.expired }
    pub fn set_mutable(&mut self, v: bool) { self.mutable = v; }
    pub fn set_expired(&mut self, v: bool) { self.expired = v; }
    /// Deep-copy whichever hint sets are present.
    pub fn copy(&self) -> Self { Self {
        gizmo_edit_hints: self.gizmo_edit_hints.clone(),
        curves_edit_hints: self.curves_edit_hints.clone(),
        grease_pencil_edit_hints: self.grease_pencil_edit_hints.clone(),
        mesh_edit_hints: self.mesh_edit_hints.clone(),
        mutable: true, expired: false } }
    pub fn owns_direct_data(&self) -> bool { true }
    pub fn ensure_owns_direct_data(&mut self) { /* Nothing to do. */ }
    pub fn clear(&mut self) {
        debug_assert!(self.mutable || self.expired);
        self.curves_edit_hints = None;
        self.grease_pencil_edit_hints = None;
        self.gizmo_edit_hints = None;
        self.mesh_edit_hints = None; }
    /// Remember deformed positions from evaluated curves / grease pencil,
    /// when this edit component exists. `geometry` is the minimal view of
    /// the evaluated geometry set this file needs.
    pub fn remember_deformed_positions_if_necessary(geometry: &mut GeometryView) {
        let Some(edit) = geometry.edit_component.as_mut() else { return };
        remember_deformed_curve_positions_if_necessary(geometry.curves.as_ref(), edit);
        remember_deformed_grease_pencil_if_necessary(geometry.grease_pencil.as_ref(), edit);
    }
}
/// Evaluated curves view: point count plus "position" attribute values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesView { pub points_num: usize, pub positions: SharedPositions }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilLayerView {
    pub orig_layer_index: i32, // -1 when the layer has no original
    pub drawing: Option<GreasePencilDrawingView>,
    pub orig_drawing: Option<GreasePencilDrawingView>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilDrawingView {
    pub points_num: usize,
    pub positions: SharedPositions,
    pub handle_left: SharedPositions,
    pub handle_right: SharedPositions,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencilView { pub layers: Vec<GreasePencilLayerView> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryView {
    pub edit_component: Option<GeometryComponentEditData>,
    pub curves: Option<CurvesView>,
    pub grease_pencil: Option<GreasePencilView>,
}
/// Save an attribute for later: missing attribute stays missing, otherwise
/// the values are retained (shared upstream, cloned here).
pub fn save_shared_attribute(attribute: &SharedPositions) -> SharedPositions {
    attribute.clone() }
fn remember_deformed_curve_positions_if_necessary(
    curves: Option<&CurvesView>, edit: &mut GeometryComponentEditData) {
    let Some(hints) = edit.curves_edit_hints.as_mut() else { return };
    let Some(curves) = curves else { return };
    if hints.positions().is_some() { return; }
    if curves.points_num != hints.orig_point_num { return; }
    hints.positions_data = save_shared_attribute(&curves.positions);
}
fn remember_deformed_grease_pencil_if_necessary(
    grease_pencil: Option<&GreasePencilView>, edit: &mut GeometryComponentEditData) {
    let Some(hints) = edit.grease_pencil_edit_hints.as_mut() else { return };
    if hints.drawing_hints.is_some() { return; }
    let Some(gp) = grease_pencil else { return };
    let mut all_hints = vec![GreasePencilDrawingEditHints::default(); gp.layers.len()];
    for (eval_i, layer) in gp.layers.iter().enumerate() {
        if layer.orig_layer_index == -1 { continue; }
        let (Some(drawing), Some(orig)) = (&layer.drawing, &layer.orig_drawing) else {
            continue };
        let drawing_hints = &mut all_hints[eval_i];
        drawing_hints.drawing_orig = Some(layer.orig_layer_index as usize);
        if drawing.points_num != orig.points_num { continue; }
        if drawing.points_num == 0 { continue; }
        drawing_hints.positions_data = save_shared_attribute(&drawing.positions);
        drawing_hints.handle_positions_left_data = save_shared_attribute(&drawing.handle_left);
        drawing_hints.handle_positions_right_data = save_shared_attribute(&drawing.handle_right);
    }
    hints.drawing_hints = Some(all_hints);
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn remember_positions_guards() {
        let mut view = GeometryView {
            edit_component: Some(GeometryComponentEditData {
                curves_edit_hints: Some(CurvesEditHints { orig_point_num: 2, positions_data: None }),
                ..GeometryComponentEditData::new() }),
            curves: Some(CurvesView { points_num: 2,
                positions: Some(vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]) }),
            grease_pencil: None };
        GeometryComponentEditData::remember_deformed_positions_if_necessary(&mut view);
        let hints = view.edit_component.as_ref().unwrap().curves_edit_hints.as_ref().unwrap();
        assert_eq!(hints.positions().unwrap().len(), 2);
        // Point-count mismatch: nothing remembered.
        let mut view2 = view.clone();
        view2.edit_component.as_mut().unwrap().curves_edit_hints.as_mut().unwrap()
            .positions_data = None;
        view2.curves.as_mut().unwrap().points_num = 3;
        GeometryComponentEditData::remember_deformed_positions_if_necessary(&mut view2);
        assert!(view2.edit_component.unwrap().curves_edit_hints.unwrap().positions().is_none());
        let mut c = GeometryComponentEditData::new();
        assert!(c.owns_direct_data()); c.ensure_owns_direct_data(); c.clear(); } }
