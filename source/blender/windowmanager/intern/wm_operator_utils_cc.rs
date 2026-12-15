//! Rust equivalent of upstream `wm_operator_utils.cc`: pass-through-on-press
//! flag helper and the generic modal value interaction for object edit-mode
//! coordinates, over stand-in event/operator records.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_operator_utils.cc";
pub const ORIGINAL_LINES: u32 = 342;
pub const STATUS: &str =
    "written-partial: RNA property/context, modal-handler and edit-mode data-xform effects recorded, not executed";

pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 0;
pub const OPERATOR_CANCELLED: u32 = 1 << 1;
pub const OPERATOR_FINISHED: u32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: u32 = 1 << 3;
pub const KM_PRESS: i16 = 1;
pub const KM_RELEASE: i16 = 2;
pub const KM_SHIFT: i32 = 1 << 0;
pub const KM_CTRL: i32 = 1 << 1;
pub const LEFTMOUSE: i32 = 0x0001;
pub const RIGHTMOUSE: i32 = 0x0003;
pub const MOUSEMOVE: i32 = 0x0004;
pub const EVT_PADENTER: i32 = 0x00a3;
pub const EVT_LEFTCTRLKEY: i32 = 0x00d4;
pub const EVT_RIGHTCTRLKEY: i32 = 0x00d7;
pub const EVT_RIGHTSHIFTKEY: i32 = 0x00d8;
pub const EVT_LEFTSHIFTKEY: i32 = 0x00d9;
pub const EVT_ESCKEY: i32 = 0x00da;
pub const EVT_RETKEY: i32 = 0x00dc;
pub const G_TRANSFORM_EDIT: u32 = 1 << 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Event {
    pub type_: i32,
    pub val: i16,
    pub modifier: i32,
    pub mval: [i32; 2],
}

/// Non-press finished/cancelled results lose pass-through.
pub fn flag_only_pass_through_on_press(mut retval: u32, event: &Event) -> u32 {
    if event.val != KM_PRESS && retval & OPERATOR_PASS_THROUGH != 0 {
        debug_assert_ne!(retval & !OPERATOR_PASS_THROUGH, 0);
        if retval & (OPERATOR_FINISHED | OPERATOR_CANCELLED) != 0 {
            retval &= !OPERATOR_PASS_THROUGH;
        }
    }
    retval
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValueInteraction {
    pub init_mval: [f32; 2],
    pub init_value: f32,
    pub prev_value: f32,
    pub prev_is_snap: bool,
    pub prev_is_precise: bool,
    pub range: [f32; 2],
    pub area: Option<u64>,
    pub region: Option<u64>,
    pub region_winx: i32,
}

impl ValueInteraction {
    pub fn init(
        area: Option<u64>,
        region: Option<u64>,
        region_winx: i32,
        event: &Event,
        value_final: f32,
        range: [f32; 2],
    ) -> Self {
        Self {
            init_mval: [event.mval[0] as f32, event.mval[1] as f32],
            init_value: value_final,
            prev_value: value_final,
            prev_is_snap: false,
            prev_is_precise: false,
            range,
            area,
            region,
            region_winx,
        }
    }
    /// Returns (changed, value, status text when changed).
    /// Formula preserved from upstream, including its scaling shape:
    /// delta = (init + dx/winx * range) * 4, ctrl snaps delta to 0.1,
    /// shift scales delta by 0.1, final = init + delta.
    pub fn update(&mut self, event: &Event) -> (bool, f32, Option<String>) {
        let value_scale = 4.0f32;
        let value_range = self.range[1] - self.range[0];
        let dx = event.mval[0] - self.init_mval[0] as i32;
        let mut value_delta =
            (self.init_value + (dx as f32 / self.region_winx as f32) * value_range) * value_scale;
        if event.modifier & KM_CTRL != 0 {
            let snap = 0.1f64;
            value_delta = ((f64::from(value_delta) / snap).round() * snap) as f32;
        }
        if event.modifier & KM_SHIFT != 0 {
            value_delta *= 0.1;
        }
        let value_final = self.init_value + value_delta;
        let changed = value_final != self.prev_value;
        let status = changed.then(|| format!("{value_final:.4}"));
        self.prev_value = value_final;
        self.prev_is_snap = event.modifier & KM_CTRL != 0;
        self.prev_is_precise = event.modifier & KM_SHIFT != 0;
        (changed, value_final, status)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UtilsAction {
    StatusText { area: Option<u64>, text: Option<String> },
    RestoreObject { index: usize },
    TagObjectUpdate { index: usize },
    AddModalHandler,
    SetMovingEdit { on: bool },
    CallExec,
    CallNotest,
    SetProperty { value: f32 },
}

#[derive(Clone, Debug, Default)]
pub struct ObCustomData {
    pub launch_event: i32,
    pub wait_for_input: bool,
    pub is_active: bool,
    pub is_first: bool,
    pub inter: ValueInteraction,
    pub object_count: usize,
}

#[derive(Clone, Debug, Default)]
pub struct GenericValueOp {
    pub customdata: Option<ObCustomData>,
    pub prop_value: f32,
    pub prop_is_set: bool,
    pub wait_for_input_prop: bool,
    pub undo_depth: i32,
    pub actions: Vec<UtilsAction>,
}

impl GenericValueOp {
    fn exit(&mut self) {
        if let Some(cd) = self.customdata.take() {
            self.actions.push(UtilsAction::StatusText { area: cd.inter.area, text: None });
        }
        self.actions.push(UtilsAction::SetMovingEdit { on: false });
    }
    fn restore(&mut self) {
        if let Some(cd) = &self.customdata {
            for index in 0..cd.object_count {
                self.actions.push(UtilsAction::RestoreObject { index });
                self.actions.push(UtilsAction::TagObjectUpdate { index });
            }
        }
    }
    pub fn cancel(&mut self) {
        self.exit();
    }

    /// `objects` = edit-mode objects with unique data; empty cancels.
    /// Property already set runs exec directly (`WM_operator_call_notest`).
    #[allow(clippy::too_many_arguments)]
    pub fn invoke(
        &mut self,
        event: &Event,
        launch_event: i32,
        objects: usize,
        area: Option<u64>,
        region: Option<u64>,
        region_winx: i32,
        range: [f32; 2],
        exec: impl FnOnce(&mut Self) -> u32,
    ) -> u32 {
        if self.prop_is_set {
            self.actions.push(UtilsAction::CallNotest);
            return exec(self);
        }
        if objects == 0 {
            return OPERATOR_CANCELLED;
        }
        let wait = self.wait_for_input_prop;
        let mut cd = ObCustomData {
            launch_event,
            wait_for_input: wait,
            is_active: !wait,
            is_first: true,
            inter: ValueInteraction::default(),
            object_count: objects,
        };
        if !wait {
            cd.inter =
                ValueInteraction::init(area, region, region_winx, event, self.prop_value, range);
        } else {
            cd.inter.area = area;
            cd.inter.region = region;
            cd.inter.region_winx = region_winx;
            cd.inter.range = range;
        }
        self.customdata = Some(cd);
        self.actions.push(UtilsAction::AddModalHandler);
        self.actions.push(UtilsAction::SetMovingEdit { on: true });
        OPERATOR_RUNNING_MODAL
    }

    pub fn modal(
        &mut self,
        event: &Event,
        mut exec: impl FnMut(&mut Self) -> u32,
    ) -> u32 {
        let Some(cd) = &self.customdata else {
            return OPERATOR_RUNNING_MODAL;
        };
        if event.type_ == cd.launch_event && event.val == KM_RELEASE && !cd.wait_for_input {
            self.exit();
            return OPERATOR_FINISHED;
        }
        match event.type_ {
            MOUSEMOVE | EVT_LEFTCTRLKEY | EVT_RIGHTCTRLKEY | EVT_LEFTSHIFTKEY
            | EVT_RIGHTSHIFTKEY => {
                let (changed, value, status) = {
                    let cd = self.customdata.as_mut().unwrap();
                    if cd.is_active {
                        cd.inter.update(event)
                    } else {
                        (false, cd.inter.prev_value, None)
                    }
                };
                if changed {
                    if let Some(text) = status {
                        let area = self.customdata.as_ref().unwrap().inter.area;
                        self.actions.push(UtilsAction::StatusText { area, text: Some(text) });
                    }
                    self.prop_value = value;
                    self.actions.push(UtilsAction::SetProperty { value });
                    if !self.customdata.as_ref().unwrap().is_first {
                        self.restore();
                    }
                    self.undo_depth += 1;
                    self.actions.push(UtilsAction::CallExec);
                    let retval = exec(self);
                    self.undo_depth -= 1;
                    self.customdata.as_mut().unwrap().is_first = false;
                    if retval & OPERATOR_FINISHED == 0 {
                        self.exit();
                        return OPERATOR_CANCELLED;
                    }
                }
            }
            EVT_RETKEY | EVT_PADENTER | LEFTMOUSE => {
                let cd = self.customdata.as_mut().unwrap();
                if cd.wait_for_input {
                    if event.val == KM_PRESS {
                        if !cd.is_active {
                            cd.is_active = true;
                            let (area, region, winx, range) =
                                (cd.inter.area, cd.inter.region, cd.inter.region_winx, cd.inter.range);
                            cd.inter = ValueInteraction::init(
                                area,
                                region,
                                winx,
                                event,
                                self.prop_value,
                                range,
                            );
                        }
                    } else if event.val == KM_RELEASE && cd.is_active {
                        self.exit();
                        return OPERATOR_FINISHED;
                    }
                } else if event.val == KM_RELEASE {
                    self.exit();
                    return OPERATOR_FINISHED;
                }
            }
            EVT_ESCKEY | RIGHTMOUSE => {
                if event.val == KM_PRESS {
                    if self.customdata.as_ref().unwrap().is_active {
                        self.restore();
                    }
                    self.exit();
                    return OPERATOR_CANCELLED;
                }
            }
            _ => {}
        }
        OPERATOR_RUNNING_MODAL
    }
}

/// Operator-type wiring stand-in: invoke/modal/cancel installed and the
/// hidden, skip-save `wait_for_input` bool (default true) added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModalFromExecWiring {
    pub invoke: &'static str,
    pub modal: &'static str,
    pub cancel: &'static str,
    pub wait_for_input_default: bool,
    pub wait_for_input_hidden: bool,
    pub wait_for_input_skip_save: bool,
}
pub fn type_modal_from_exec_for_object_edit_coords(
    has_modal: bool,
    has_invoke: bool,
    has_cancel: bool,
    has_prop: bool,
) -> ModalFromExecWiring {
    debug_assert!(!has_modal && !has_invoke && !has_cancel && has_prop);
    ModalFromExecWiring {
        invoke: "op_generic_value_invoke",
        modal: "op_generic_value_modal",
        cancel: "op_generic_value_cancel",
        wait_for_input_default: true,
        wait_for_input_hidden: true,
        wait_for_input_skip_save: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pass_through_rule() {
        let press = Event { val: KM_PRESS, ..Default::default() };
        let release = Event { val: KM_RELEASE, ..Default::default() };
        assert_eq!(
            flag_only_pass_through_on_press(OPERATOR_FINISHED | OPERATOR_PASS_THROUGH, &press),
            OPERATOR_FINISHED | OPERATOR_PASS_THROUGH
        );
        assert_eq!(
            flag_only_pass_through_on_press(OPERATOR_FINISHED | OPERATOR_PASS_THROUGH, &release),
            OPERATOR_FINISHED
        );
        assert_eq!(
            flag_only_pass_through_on_press(OPERATOR_RUNNING_MODAL | OPERATOR_PASS_THROUGH, &release),
            OPERATOR_RUNNING_MODAL | OPERATOR_PASS_THROUGH
        );
    }
    #[test]
    fn value_update_formula() {
        let ev = Event { mval: [100, 0], ..Default::default() };
        let mut inter = ValueInteraction::init(Some(1), Some(2), 200, &ev, 0.0, [0.0, 1.0]);
        let moved = Event { mval: [150, 0], modifier: 0, ..Default::default() };
        let (changed, value, status) = inter.update(&moved);
        assert!(changed);
        assert_eq!(value, 1.0); // (0 + 50/200*1)*4 + 0
        assert_eq!(status.as_deref(), Some("1.0000"));
    }
    #[test]
    fn modal_flow_wait_and_cancel() {
        let mut op = GenericValueOp { wait_for_input_prop: true, ..Default::default() };
        let ev = Event { type_: LEFTMOUSE, val: KM_PRESS, mval: [10, 10], ..Default::default() };
        assert_eq!(
            op.invoke(&ev, LEFTMOUSE, 2, Some(1), Some(2), 100, [0.0, 1.0], |_| OPERATOR_FINISHED),
            OPERATOR_RUNNING_MODAL
        );
        // Press activates, release finishes.
        assert_eq!(op.modal(&ev, |_| OPERATOR_FINISHED), OPERATOR_RUNNING_MODAL);
        let rel = Event { val: KM_RELEASE, ..ev };
        assert_eq!(op.modal(&rel, |_| OPERATOR_FINISHED), OPERATOR_FINISHED);
        assert!(op.customdata.is_none());
        // No objects cancels; set property execs directly.
        let mut op2 = GenericValueOp::default();
        assert_eq!(
            op2.invoke(&ev, LEFTMOUSE, 0, None, None, 100, [0.0, 1.0], |_| OPERATOR_FINISHED),
            OPERATOR_CANCELLED
        );
        op2.prop_is_set = true;
        assert_eq!(
            op2.invoke(&ev, LEFTMOUSE, 0, None, None, 100, [0.0, 1.0], |_| OPERATOR_FINISHED),
            OPERATOR_FINISHED
        );
    }
}
