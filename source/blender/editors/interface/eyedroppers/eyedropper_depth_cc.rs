//! Depth eyedropper (`UI_OT_eyedropper_depth`): sample distance from
//! the view point to the surface under the cursor in the 3D View
//! into a float property (by button or `prop_data_path`), with drag
//! accumulation averaging, unit-formatted cursor label, autokeyframe
//! on set, and cancel-restore.
//!
//! Depth-buffer/autodist query is a stand-in input; distance,
//! accumulation, formatting and modal logic are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/eyedroppers/eyedropper_depth.cc";
pub const ORIGINAL_LINES: u32 = 503;
pub const STATUS: &str = "written-partial: view3d depth-buffer/autodist and RNA set recorded/stand-in";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { RunningModal, Finished, Cancelled, PassThrough }

pub fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Unit length formatting (B_UNIT_LENGTH stand-in, metric/imperial).
pub fn format_length(depth: f32, imperial: bool) -> String {
    if imperial {
        let inches = depth * 39.3701;
        if inches >= 12.0 {
            format!("{:.3}'", inches / 12.0)
        } else {
            format!("{inches:.3}\"")
        }
    } else if depth >= 1.0 {
        format!("{depth:.3} m")
    } else if depth >= 0.01 {
        format!("{:.1} cm", depth * 100.0)
    } else {
        format!("{:.1} mm", depth * 1000.0)
    }
}

/// Depth sample input: view point + surface point under cursor,
/// camera-view alignment flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthHit {
    pub view_co: [f32; 3],
    pub surface_co: Option<[f32; 3]>,
    /// Align surface point to view plane (camera view upstream).
    pub align_to_view: bool,
    pub view_dir: [f32; 3],
}
impl DepthHit {
    pub fn depth(&self) -> Option<f32> {
        let co = self.surface_co?;
        let co = if self.align_to_view {
            // Project onto view direction through view point.
            let d = [co[0] - self.view_co[0], co[1] - self.view_co[1], co[2] - self.view_co[2]];
            let t = d[0] * self.view_dir[0] + d[1] * self.view_dir[1] + d[2] * self.view_dir[2];
            [self.view_co[0] + self.view_dir[0] * t,
             self.view_co[1] + self.view_dir[1] * t,
             self.view_co[2] + self.view_dir[2] * t]
        } else { co };
        Some(distance(self.view_co, co))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DepthAction {
    CursorModalSetEyedropper,
    CursorModalRestore,
    AddModalHandler,
    SetPropertyFloat { depth: f32 },
    PropertyUpdate,
    Autokeyframe { only_when_keyed: bool },
    DrawCursorText { pos: (i32, i32), name: String },
    UndoPush { name: String },
    ReportError { message: String },
}

#[derive(Clone, Debug)]
pub struct DepthDropper {
    pub owner: String,
    pub prop: String,
    pub is_undo: bool,
    pub is_set: bool,
    pub init_depth: f32,
    pub accum_start: bool,
    pub accum_depth: f32,
    pub accum_tot: i32,
    pub name_pos: (i32, i32),
    pub name: String,
    pub autokey_only_when_keyed: bool,
    pub imperial_units: bool,
    pub actions: Vec<DepthAction>,
}

impl DepthDropper {
    pub fn new(owner: &str, prop: &str, init_depth: f32) -> Self {
        Self { owner: owner.into(), prop: prop.into(), is_undo: false, is_set: false,
            init_depth, accum_start: false, accum_depth: 0.0, accum_tot: 0,
            name_pos: (0, 0), name: String::new(), autokey_only_when_keyed: false,
            imperial_units: false, actions: Vec::new() }
    }
    pub fn draw_cb(&mut self) {
        if !self.name.is_empty() {
            self.actions.push(DepthAction::DrawCursorText {
                pos: self.name_pos, name: self.name.clone() });
        }
    }
    pub fn depth_set(&mut self, depth: f32) {
        self.actions.push(DepthAction::SetPropertyFloat { depth });
        self.actions.push(DepthAction::PropertyUpdate);
        self.actions.push(DepthAction::Autokeyframe {
            only_when_keyed: self.autokey_only_when_keyed });
        self.is_set = true;
    }
    fn set_accum(&mut self) {
        if self.accum_tot > 0 {
            let depth = self.accum_depth / self.accum_tot as f32;
            self.depth_set(depth);
        }
    }
    /// Single point sample; label shows formatted depth or nothing-hit.
    pub fn sample_pt(&mut self, hit: &DepthHit, xy: (i32, i32)) -> Option<f32> {
        self.name_pos = xy;
        match hit.depth() {
            Some(depth) => {
                self.name = format_length(depth, self.imperial_units);
                Some(depth)
            }
            None => {
                self.name = "Nothing under cursor".to_string();
                None
            }
        }
    }
    pub fn sample(&mut self, hit: &DepthHit, xy: (i32, i32)) -> bool {
        match self.sample_pt(hit, xy) {
            Some(depth) => { self.depth_set(depth); true }
            None => false,
        }
    }
    pub fn sample_accum(&mut self, hit: &DepthHit, xy: (i32, i32)) {
        if let Some(depth) = self.sample_pt(hit, xy) {
            self.accum_depth += depth;
            self.accum_tot += 1;
            self.set_accum();
        }
    }
    pub fn invoke(&mut self, can_execute: bool) -> OperatorStatus {
        if !can_execute {
            // Don't consume the event when the operator can't run.
            return OperatorStatus::PassThrough;
        }
        self.actions.push(DepthAction::CursorModalSetEyedropper);
        self.actions.push(DepthAction::AddModalHandler);
        OperatorStatus::RunningModal
    }
    pub fn cancel(&mut self) {
        if self.is_set {
            let init = self.init_depth;
            self.depth_set(init);
        }
        self.exit();
    }
    fn exit(&mut self) {
        self.actions.push(DepthAction::CursorModalRestore);
    }
    pub fn modal(&mut self, modal_value: Option<i32>, mouse_move: bool,
                 hit: &DepthHit, xy: (i32, i32)) -> OperatorStatus {
        match modal_value {
            Some(1) => { self.cancel(); OperatorStatus::Cancelled }
            Some(2) => {
                if self.accum_start { self.sample_accum(hit, xy); }
                else { self.sample(hit, xy); }
                self.exit();
                if self.is_undo {
                    self.actions.push(DepthAction::UndoPush { name: "Eyedropper Depth".into() });
                }
                OperatorStatus::Finished
            }
            Some(3) => {
                self.accum_start = true;
                self.accum_depth = 0.0;
                self.accum_tot = 0;
                self.sample_accum(hit, xy);
                OperatorStatus::RunningModal
            }
            Some(4) => {
                self.accum_start = false;
                self.accum_tot = 0;
                let init = self.init_depth;
                self.depth_set(init);
                OperatorStatus::RunningModal
            }
            _ if mouse_move => {
                if self.accum_start { self.sample_accum(hit, xy); }
                else { self.sample(hit, xy); }
                OperatorStatus::RunningModal
            }
            _ => OperatorStatus::PassThrough,
        }
    }
    pub fn exec(&mut self, hit: &DepthHit) -> OperatorStatus {
        if self.sample(hit, (0, 0)) { OperatorStatus::Finished }
        else { OperatorStatus::Cancelled }
    }
}

/// Resolve `prop_data_path`: must be non-empty, resolvable, float.
pub fn depthdropper_get_path(prop_path: &str, resolved: bool, prop_is_float: bool)
    -> Result<(), String>
{
    if prop_path.is_empty() { return Err(String::new()); }
    if !resolved {
        return Err(format!("Could not resolve path '{prop_path}'"));
    }
    if !prop_is_float {
        return Err(format!("Property from path '{prop_path}' is not a float"));
    }
    Ok(())
}

/// Poll: float property button (not the eyedropper's own button).
pub fn depthdropper_poll(button_is_float: bool, button_operator_idname: Option<&str>) -> bool {
    button_is_float && button_operator_idname != Some("UI_OT_eyedropper_depth")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub invoke: &'static str, pub modal: &'static str, pub cancel: &'static str,
    pub exec: &'static str, pub poll: &'static str, pub flag: &'static str,
    pub properties: &'static [(&'static str, &'static str)],
}
pub fn operator_type() -> OperatorType {
    OperatorType { name: "Eyedropper Depth", idname: "UI_OT_eyedropper_depth",
        description: "Sample depth from the 3D view",
        invoke: "depthdropper_invoke", modal: "depthdropper_modal",
        cancel: "depthdropper_cancel", exec: "depthdropper_exec", poll: "depthdropper_poll",
        flag: "OPTYPE_UNDO | OPTYPE_BLOCKING | OPTYPE_INTERNAL",
        properties: &[("prop_data_path", "string")] }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hit(depth: f32) -> DepthHit {
        DepthHit { view_co: [0.0, 0.0, 0.0], surface_co: Some([0.0, 0.0, -depth]),
                   align_to_view: false, view_dir: [0.0, 0.0, -1.0] }
    }
    #[test]
    fn sample_accumulate_and_cancel() {
        let mut d = DepthDropper::new("Camera", "dof.focus_distance", 10.0);
        assert_eq!(d.invoke(true), OperatorStatus::RunningModal);
        d.modal(Some(3), false, &hit(4.0), (0, 0));
        d.modal(None, true, &hit(6.0), (0, 0));
        let last = d.actions.iter().rev().find_map(|a| match a {
            DepthAction::SetPropertyFloat { depth } => Some(*depth), _ => None }).unwrap();
        assert_eq!(last, 5.0);
        assert_eq!(d.name, "6.000 m");
        d.modal(Some(1), false, &hit(1.0), (0, 0));
        let restored = d.actions.iter().rev().find_map(|a| match a {
            DepthAction::SetPropertyFloat { depth } => Some(*depth), _ => None }).unwrap();
        assert_eq!(restored, 10.0);
    }
    #[test]
    fn nothing_under_cursor_and_path() {
        let mut d = DepthDropper::new("C", "p", 1.0);
        let miss = DepthHit { surface_co: None, ..hit(1.0) };
        assert!(!d.sample(&miss, (0, 0)));
        assert_eq!(d.name, "Nothing under cursor");
        assert!(depthdropper_get_path("a.b", true, false).is_err());
        assert!(depthdropper_get_path("a.b", true, true).is_ok());
        assert_eq!(format_length(0.5, false), "50.0 cm");
        assert!(!depthdropper_poll(true, Some("UI_OT_eyedropper_depth")));
    }
}
