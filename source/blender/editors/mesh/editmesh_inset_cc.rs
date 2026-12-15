//! Inset Faces operator (`MESH_OT_inset`), mirroring `editmesh_inset.cc`:
//! modal thickness/depth from mouse distance to the selection centre,
//! Ctrl switches to depth, Shift is precision, O/B/I toggle
//! outset/boundary/individual, numeric input edits (thickness, depth).
//! Each modal recalc restores the per-object backup, then dispatches
//! `inset_region`/`inset_individual` to the BMesh layer (stand-in here).

pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_inset.cc";
pub const ORIGINAL_LINES: u32 = 643;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled, RunningModal }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InsetProps {
    pub use_boundary: bool, pub use_even_offset: bool,
    pub use_relative_offset: bool, pub use_edge_rail: bool,
    pub thickness: f32, pub depth: f32, pub use_outset: bool,
    pub use_select_inset: bool, pub use_individual: bool,
    pub use_interpolate: bool, pub release_confirm: bool,
}
impl Default for InsetProps {
    fn default() -> Self {
        Self { use_boundary: true, use_even_offset: true, use_relative_offset: false,
            use_edge_rail: false, thickness: 0.0, depth: 0.0, use_outset: false,
            use_select_inset: false, use_individual: false, use_interpolate: true,
            release_confirm: false }
    }
}

#[derive(Clone, Debug, Default)]
pub struct InsetObjectStore {
    pub selected_faces: Vec<usize>, pub hidden_faces: Vec<usize>,
    pub backup_selected: Vec<usize>, pub restores: u32, pub updated: bool,
}
impl InsetObjectStore {
    pub fn new(selected_faces: Vec<usize>, hidden_faces: Vec<usize>) -> Self {
        let backup_selected = selected_faces.clone();
        Self { selected_faces, hidden_faces, backup_selected, restores: 0, updated: false }
    }
    fn restore(&mut self) { self.selected_faces = self.backup_selected.clone(); self.restores += 1; }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InsetDispatch {
    Region { use_boundary: bool, use_even_offset: bool, use_relative_offset: bool,
        use_interpolate: bool, thickness: f32, depth: f32, use_outset: bool,
        use_edge_rail: bool, exclude_hidden: bool },
    Individual { use_even_offset: bool, use_relative_offset: bool,
        use_interpolate: bool, thickness: f32, depth: f32 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultSelection { InsetFaces, OriginalFaces }

#[derive(Clone, Debug, Default)]
pub struct InsetData {
    pub props: InsetProps, pub old_thickness: f32, pub old_depth: f32,
    pub modify_depth: bool, pub initial_length: f32, pub pixel_size: f32,
    pub is_modal: bool, pub shift: bool, pub shift_amount: f32,
    pub max_obj_scale: f32, pub num_input: Option<[f32; 2]>,
    pub ob_store: Vec<InsetObjectStore>, pub launch_event: i32,
    pub mcenter: [f32; 2], pub dispatches: Vec<InsetDispatch>,
    pub result_selection: Option<ResultSelection>,
}

pub fn edbm_inset_init(objects: Vec<InsetObjectStore>, mut props: InsetProps,
    is_modal: bool, max_obj_scale: f32) -> Option<InsetData> {
    if objects.is_empty() { return None; }
    if is_modal { props.thickness = 0.0; props.depth = 0.0; }
    Some(InsetData { props, is_modal, pixel_size: 1.0,
        max_obj_scale: if max_obj_scale > 0.0 { max_obj_scale } else { 1.0 },
        ob_store: objects, ..Default::default() })
}

pub fn edbm_inset_calc(data: &mut InsetData) -> bool {
    let p = data.props;
    let mut changed = false;
    for ob in &mut data.ob_store {
        if data.is_modal { ob.restore(); }
        if ob.selected_faces.is_empty() { continue; }
        data.dispatches.push(if p.use_individual {
            InsetDispatch::Individual { use_even_offset: p.use_even_offset,
                use_relative_offset: p.use_relative_offset,
                use_interpolate: p.use_interpolate, thickness: p.thickness, depth: p.depth }
        } else {
            InsetDispatch::Region { use_boundary: p.use_boundary,
                use_even_offset: p.use_even_offset,
                use_relative_offset: p.use_relative_offset,
                use_interpolate: p.use_interpolate, thickness: p.thickness, depth: p.depth,
                use_outset: p.use_outset, use_edge_rail: p.use_edge_rail,
                exclude_hidden: p.use_outset }
        });
        ob.updated = true;
        changed = true;
    }
    data.result_selection = Some(if p.use_select_inset {
        ResultSelection::InsetFaces } else { ResultSelection::OriginalFaces });
    changed
}

pub fn edbm_inset_exec(objects: Vec<InsetObjectStore>, props: InsetProps) -> OperatorStatus {
    match edbm_inset_init(objects, props, false, 1.0) {
        None => OperatorStatus::Cancelled,
        Some(mut d) => if edbm_inset_calc(&mut d) { OperatorStatus::Finished }
            else { OperatorStatus::Cancelled },
    }
}

pub fn edbm_inset_invoke(objects: Vec<InsetObjectStore>, props: InsetProps,
    mcenter: [f32; 2], mouse: [f32; 2], pixel_size: f32, max_obj_scale: f32,
    launch_event: i32) -> Option<InsetData> {
    let mut data = edbm_inset_init(objects, props, true, max_obj_scale)?;
    data.mcenter = mcenter;
    data.launch_event = launch_event;
    let d = [mcenter[0] - mouse[0], mcenter[1] - mouse[1]];
    data.initial_length = (d[0] * d[0] + d[1] * d[1]).sqrt();
    data.pixel_size = if pixel_size > 0.0 { pixel_size } else { 1.0 };
    edbm_inset_calc(&mut data);
    Some(data)
}

pub fn edbm_inset_update_header(data: &InsetData) -> String {
    if let Some([t, d]) = data.num_input {
        return format!("Inset: {t:.4} Depth: {d:.4}");
    }
    let on = |b: bool| if b { "On" } else { "Off" };
    format!("Inset: {:.4} Depth: {:.4} (Ctrl)  Outset (O): {}  Boundary (B): {}  Individual (I): {}",
        data.props.thickness, data.props.depth, on(data.props.use_outset),
        on(data.props.use_boundary), on(data.props.use_individual))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InsetEvent {
    MouseMove([f32; 2]), Confirm, Cancel, Shift(bool), Ctrl(bool),
    ToggleOutset, ToggleBoundary, ToggleIndividual, LaunchReleased, NumInput([f32; 2]),
}

fn modal_amount(data: &InsetData, mouse: [f32; 2]) -> f32 {
    let d = [data.mcenter[0] - mouse[0], data.mcenter[1] - mouse[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
    let mut delta = (len - data.initial_length) * data.pixel_size / data.max_obj_scale;
    if data.shift { delta *= 0.1; }
    if data.modify_depth {
        (if data.shift { data.shift_amount } else { data.old_depth }) + delta
    } else {
        ((if data.shift { data.shift_amount } else { data.old_thickness }) - delta).max(0.0)
    }
}

fn recalc_or_cancel(data: &mut InsetData) -> OperatorStatus {
    if edbm_inset_calc(data) { OperatorStatus::RunningModal }
    else { edbm_inset_cancel(data); OperatorStatus::Cancelled }
}

pub fn edbm_inset_modal(data: &mut InsetData, event: InsetEvent) -> OperatorStatus {
    match event {
        InsetEvent::Cancel => { edbm_inset_cancel(data); OperatorStatus::Cancelled }
        InsetEvent::Confirm => OperatorStatus::Finished,
        InsetEvent::LaunchReleased => if data.props.release_confirm {
            OperatorStatus::Finished } else { OperatorStatus::RunningModal },
        InsetEvent::MouseMove(mouse) => {
            if data.num_input.is_some() { return OperatorStatus::RunningModal; }
            let amount = modal_amount(data, mouse);
            if data.modify_depth { data.props.depth = amount; }
            else { data.props.thickness = amount; }
            recalc_or_cancel(data)
        }
        InsetEvent::Shift(pressed) => {
            data.shift = pressed;
            if pressed { data.shift_amount = if data.modify_depth {
                data.props.depth } else { data.props.thickness }; }
            OperatorStatus::RunningModal
        }
        InsetEvent::Ctrl(pressed) => {
            if pressed && !data.modify_depth {
                data.old_thickness = data.props.thickness;
                if data.shift { data.shift_amount = data.old_thickness; }
                data.modify_depth = true;
            } else if !pressed && data.modify_depth {
                data.old_depth = data.props.depth;
                if data.shift { data.shift_amount = data.old_depth; }
                data.modify_depth = false;
            }
            OperatorStatus::RunningModal
        }
        InsetEvent::ToggleOutset => { data.props.use_outset = !data.props.use_outset; recalc_or_cancel(data) }
        InsetEvent::ToggleBoundary => { data.props.use_boundary = !data.props.use_boundary; recalc_or_cancel(data) }
        InsetEvent::ToggleIndividual => { data.props.use_individual = !data.props.use_individual; recalc_or_cancel(data) }
        InsetEvent::NumInput([t, d]) => {
            data.num_input = Some([t.max(0.0), d]);
            data.props.thickness = t.max(0.0);
            data.props.depth = d;
            recalc_or_cancel(data)
        }
    }
}

pub fn edbm_inset_cancel(data: &mut InsetData) {
    for ob in &mut data.ob_store { ob.restore(); ob.updated = false; }
    data.dispatches.clear();
    data.num_input = None;
}
pub fn edbm_inset_exit(data: &mut InsetData) { data.num_input = None; }

#[derive(Clone, Copy, Debug)]
pub struct PropDef { pub id: &'static str, pub label: &'static str,
    pub kind: &'static str, pub default_bool: bool, pub hidden: bool }
pub const INSET_PROPS: &[PropDef] = &[
    PropDef { id: "use_boundary", label: "Boundary", kind: "bool", default_bool: true, hidden: false },
    PropDef { id: "use_even_offset", label: "Offset Even", kind: "bool", default_bool: true, hidden: false },
    PropDef { id: "use_relative_offset", label: "Offset Relative", kind: "bool", default_bool: false, hidden: false },
    PropDef { id: "use_edge_rail", label: "Edge Rail", kind: "bool", default_bool: false, hidden: false },
    PropDef { id: "thickness", label: "Thickness", kind: "float-distance 0..1e12 soft 0..1", default_bool: false, hidden: false },
    PropDef { id: "depth", label: "Depth", kind: "float-distance -1e12..1e12 soft -10..10", default_bool: false, hidden: false },
    PropDef { id: "use_outset", label: "Outset", kind: "bool", default_bool: false, hidden: false },
    PropDef { id: "use_select_inset", label: "Select Outer", kind: "bool", default_bool: false, hidden: false },
    PropDef { id: "use_individual", label: "Individual", kind: "bool", default_bool: false, hidden: false },
    PropDef { id: "use_interpolate", label: "Interpolate", kind: "bool", default_bool: true, hidden: false },
    PropDef { id: "release_confirm", label: "Confirm on Release", kind: "bool", default_bool: false, hidden: true },
];
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flags: &'static str }
pub const MESH_OT_INSET: OperatorDef = OperatorDef {
    name: "Inset Faces", idname: "MESH_OT_inset",
    description: "Inset new faces into selected faces",
    poll: "ED_operator_editmesh", flags: "REGISTER|UNDO|GRAB_CURSOR_XY|BLOCKING" };

#[cfg(test)]
mod tests {
    use super::*;
    fn obj() -> Vec<InsetObjectStore> { vec![InsetObjectStore::new(vec![0, 1], vec![2])] }
    #[test]
    fn region_dispatch_outset_excludes_hidden() {
        let mut p = InsetProps::default(); p.thickness = 0.2; p.use_outset = true;
        let mut d = edbm_inset_init(obj(), p, false, 1.0).unwrap();
        assert!(edbm_inset_calc(&mut d));
        assert!(matches!(d.dispatches[0], InsetDispatch::Region { exclude_hidden: true, .. }));
    }
    #[test]
    fn modal_mouse_ctrl_and_toggle() {
        let mut d = edbm_inset_invoke(obj(), InsetProps::default(),
            [100.0, 100.0], [90.0, 100.0], 0.01, 1.0, 0).unwrap();
        edbm_inset_modal(&mut d, InsetEvent::MouseMove([100.0, 100.0]));
        assert!(d.props.thickness > 0.0);
        edbm_inset_modal(&mut d, InsetEvent::Ctrl(true));
        assert!(d.modify_depth);
        edbm_inset_modal(&mut d, InsetEvent::ToggleIndividual);
        assert!(matches!(d.dispatches.last().unwrap(), InsetDispatch::Individual { .. }));
        assert_eq!(edbm_inset_modal(&mut d, InsetEvent::Cancel), OperatorStatus::Cancelled);
    }
    #[test]
    fn exec_empty_cancelled() {
        assert_eq!(edbm_inset_exec(vec![], InsetProps::default()), OperatorStatus::Cancelled);
        assert_eq!(edbm_inset_exec(obj(), InsetProps::default()), OperatorStatus::Finished);
    }
}
