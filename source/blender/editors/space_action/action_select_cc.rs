//! Keyframe selection operators for the Action editor.
//! Original: `source/blender/editors/space_action/action_select.cc` (2481 lines).
//! STATUS: written-partial — operator table + selection logic over keyframe
//! stand-ins; omitted: live animfilter channels, gesture/modal handling,
//! Grease-Pencil/mask channel specifics, notifier dispatch.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_action/action_select.cc";
pub const ORIGINAL_LINES: u32 = 2481;
pub const STATUS: &str = "written-partial";
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpResult { Finished, Cancelled, PassThrough, RunningModal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorSpec {
    pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub flag: u32,
    pub poll: &'static str, pub invoke: Option<&'static str>,
}
const fn spec(idname:&'static str,name:&'static str,description:&'static str,
              flag:u32,poll:&'static str,invoke:Option<&'static str>) -> OperatorSpec {
    OperatorSpec { idname, name, description, flag, poll, invoke }
}
pub const OPERATORS: &[OperatorSpec] = &[
    spec("ACTION_OT_select_all","Select All","Toggle selection of all keyframes",
        OPTYPE_REGISTER|OPTYPE_UNDO,"ED_operator_action_active",None),
    spec("ACTION_OT_select_box","Box Select",
        "Select all keyframes within the specified region",OPTYPE_UNDO,
        "ED_operator_region_action_active",Some("actkeys_box_select_invoke")),
    spec("ACTION_OT_select_lasso","Lasso Select",
        "Select keyframe points using lasso selection",
        OPTYPE_UNDO|OPTYPE_DEPENDS_ON_CURSOR,"ED_operator_region_action_active",
        Some("WM_gesture_lasso_invoke")),
    spec("ACTION_OT_select_circle","Circle Select",
        "Select keyframe points using circle selection",OPTYPE_UNDO,
        "ED_operator_region_action_active",Some("WM_gesture_circle_invoke")),
    spec("ACTION_OT_select_column","Select All",
        "Select all keyframes on the specified frame(s)",
        OPTYPE_REGISTER|OPTYPE_UNDO,"ED_operator_action_active",None),
    spec("ACTION_OT_select_linked","Select Linked",
        "Select keyframes occurring in the same F-Curves as selected ones",
        OPTYPE_REGISTER|OPTYPE_UNDO,"ED_operator_action_active",None),
    spec("ACTION_OT_select_more","Select More",
        "Select keyframes beside already selected ones",
        OPTYPE_REGISTER|OPTYPE_UNDO,"ED_operator_action_active",None),
    spec("ACTION_OT_select_less","Select Less",
        "Deselect keyframes on ends of selection islands",
        OPTYPE_REGISTER|OPTYPE_UNDO,"ED_operator_action_active",None),
    spec("ACTION_OT_select_leftright","Select Left/Right",
        "Select keyframes to the left or the right of the current frame",
        OPTYPE_REGISTER|OPTYPE_UNDO,"ED_operator_action_active",
        Some("actkeys_select_leftright_invoke")),
    spec("ACTION_OT_clickselect","Select Keyframes",
        "Select keyframes by clicking on them",OPTYPE_UNDO,
        "ED_operator_region_action_active",Some("WM_generic_select_invoke")),
    spec("ACTION_OT_select_by_type","Select by Type",
        "Select all keyframes of the given type",
        OPTYPE_REGISTER|OPTYPE_UNDO,"select_by_type_poll",None),
];
pub fn operator_spec(idname: &str) -> Option<&'static OperatorSpec> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectOp { Replace, Add, Subtract, Invert, Toggle }
impl SelectOp {
    /// Apply to one key's selection state; returns new state.
    pub fn apply(self, was: bool, hit: bool) -> bool {
        match self {
            Self::Replace => hit,
            Self::Add => was || hit,
            Self::Subtract => was && !hit,
            Self::Invert => if hit { !was } else { was },
            Self::Toggle => if hit { !was } else { was },
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType { Keyframe, Breakdown, MovingHold, Extreme, Jitter, Generated }

#[derive(Clone, Debug, PartialEq)]
pub struct Key { pub frame: f32, pub selected: bool, pub key_type: KeyType }
impl Key { pub fn new(frame: f32) -> Self {
    Self { frame, selected: false, key_type: KeyType::Keyframe } } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Channel {
    pub name: String, pub keys: Vec<Key>, pub visible: bool, pub editable: bool,
}
impl Channel {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), keys: Vec::new(), visible: true, editable: true }
    }
    pub fn sort_keys(&mut self) {
        self.keys.sort_by(|a, b| a.frame.partial_cmp(&b.frame).unwrap());
    }
}
#[derive(Clone, Debug, Default)]
pub struct SelectContext {
    pub channels: Vec<Channel>, pub current_frame: f32,
    pub markers: Vec<f32>, pub has_action: bool, pub in_region: bool,
}
impl SelectContext {
    pub fn poll_action_active(&self) -> bool { self.has_action }
    pub fn poll_region_action_active(&self) -> bool { self.has_action && self.in_region }
    pub fn selected_count(&self) -> usize {
        self.channels.iter().flat_map(|c| c.keys.iter()).filter(|k| k.selected).count()
    }
    pub fn total_count(&self) -> usize {
        self.channels.iter().map(|c| c.keys.len()).sum()
    }
    fn apply_where(&mut self, op: SelectOp, hit: impl Fn(usize, &Key) -> bool) {
        for (ci, chan) in self.channels.iter_mut().enumerate() {
            if !chan.visible { continue; }
            for k in chan.keys.iter_mut() {
                k.selected = op.apply(k.selected, hit(ci, k));
            }
        }
    }
}

/// is_any_data_selected / deselect_action_keys.
pub fn is_any_data_selected(ctx: &SelectContext) -> bool { ctx.selected_count() > 0 }
pub fn deselect_all(ctx: &mut SelectContext) {
    for chan in &mut ctx.channels { for k in &mut chan.keys { k.selected = false; } }
}
/// actkeys_deselectall_exec: select-all toggles (all selected -> deselect).
pub fn select_all_exec(ctx: &mut SelectContext, action: SelectOp) -> OpResult {
    match action {
        SelectOp::Toggle if ctx.selected_count() == ctx.total_count()
            && ctx.total_count() > 0 => deselect_all(ctx),
        _ => ctx.apply_where(action, |_, _| true),
    }
    OpResult::Finished
}
/// Box select over frame range x channel-index range (BoxSelectData modes:
/// all keys / channels / frame range collapse to these bounds).
pub fn box_select_exec(ctx: &mut SelectContext, frame_lo: f32, frame_hi: f32,
                       chan_lo: usize, chan_hi: usize, op: SelectOp) -> OpResult {
    let (lo, hi) = (frame_lo.min(frame_hi), frame_lo.max(frame_hi));
    ctx.apply_where(op, |ci, k| ci >= chan_lo && ci <= chan_hi
                      && k.frame >= lo && k.frame <= hi);
    OpResult::Finished
}
/// Lasso: point-in-polygon over (frame, channel index) points.
pub fn point_in_polygon(x: f32, y: f32, poly: &[(f32, f32)]) -> bool {
    if poly.len() < 3 { return false; }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i]; let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) {
            let x_int = xi + (y - yi) / (yj - yi) * (xj - xi);
            if x < x_int { inside = !inside; }
        }
        j = i;
    }
    inside
}
pub fn lasso_select_exec(ctx: &mut SelectContext, poly: &[(f32, f32)],
                         op: SelectOp) -> OpResult {
    ctx.apply_where(op, |ci, k| point_in_polygon(k.frame, ci as f32, poly));
    OpResult::Finished
}
/// Circle select in (frame, channel) space with anisotropic radius.
pub fn circle_select_exec(ctx: &mut SelectContext, centre_frame: f32,
                          centre_chan: f32, radius: f32, op: SelectOp) -> OpResult {
    ctx.apply_where(op, |ci, k| {
        let dx = k.frame - centre_frame; let dy = ci as f32 - centre_chan;
        dx * dx + dy * dy <= radius * radius
    });
    OpResult::Finished
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnMode { Keys, CurrentFrame, MarkersColumn, MarkersBetween }
/// actkeys_columnselect_exec.
pub fn column_select_exec(ctx: &mut SelectContext, mode: ColumnMode,
                          op: SelectOp) -> OpResult {
    let cfra = ctx.current_frame;
    let markers = ctx.markers.clone();
    let selected_frames: Vec<f32> = ctx.channels.iter()
        .flat_map(|c| c.keys.iter()).filter(|k| k.selected).map(|k| k.frame).collect();
    ctx.apply_where(op, |_, k| match mode {
        ColumnMode::Keys => selected_frames.iter().any(|f| (f - k.frame).abs() < 0.001),
        ColumnMode::CurrentFrame => (k.frame - cfra).abs() < 0.001,
        ColumnMode::MarkersColumn => markers.iter().any(|m| (m - k.frame).abs() < 0.001),
        ColumnMode::MarkersBetween => {
            let mut sorted = markers.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            sorted.windows(2).any(|w| k.frame > w[0] && k.frame < w[1])
        }
    });
    OpResult::Finished
}
/// select_linked: whole channels containing a selected key.
pub fn select_linked_exec(ctx: &mut SelectContext) -> OpResult {
    let linked: Vec<bool> = ctx.channels.iter()
        .map(|c| c.keys.iter().any(|k| k.selected)).collect();
    for (chan, &is_linked) in ctx.channels.iter_mut().zip(&linked) {
        if is_linked { for k in &mut chan.keys { k.selected = true; } }
    }
    OpResult::Finished
}
/// select_more / select_less over per-channel key order.
pub fn select_more_exec(ctx: &mut SelectContext) -> OpResult {
    for chan in ctx.channels.iter_mut().filter(|c| c.visible) {
        chan.sort_keys();
        let was: Vec<bool> = chan.keys.iter().map(|k| k.selected).collect();
        for i in 0..chan.keys.len() {
            let neighbour = (i > 0 && was[i - 1]) || (i + 1 < was.len() && was[i + 1]);
            if neighbour { chan.keys[i].selected = true; }
        }
    }
    OpResult::Finished
}
pub fn select_less_exec(ctx: &mut SelectContext) -> OpResult {
    for chan in ctx.channels.iter_mut().filter(|c| c.visible) {
        chan.sort_keys();
        let was: Vec<bool> = chan.keys.iter().map(|k| k.selected).collect();
        for i in 0..chan.keys.len() {
            if !was[i] { continue; }
            let edge = i == 0 || i + 1 == was.len() || !was[i - 1] || !was[i + 1];
            if edge { chan.keys[i].selected = false; }
        }
    }
    OpResult::Finished
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftRightMode { Test, Left, Right }
/// actkeys_select_leftright: Test resolves by cursor side of current frame.
pub fn select_leftright_exec(ctx: &mut SelectContext, mode: LeftRightMode,
                             cursor_frame: f32, op: SelectOp) -> OpResult {
    let cfra = ctx.current_frame;
    let mode = match mode {
        LeftRightMode::Test =>
            if cursor_frame < cfra { LeftRightMode::Left } else { LeftRightMode::Right },
        m => m,
    };
    ctx.apply_where(op, |_, k| match mode {
        LeftRightMode::Left => k.frame < cfra,
        LeftRightMode::Right => k.frame > cfra,
        LeftRightMode::Test => false,
    });
    OpResult::Finished
}
/// actkeys_find_key_at_position: nearest key within threshold.
pub fn find_key_at_position(ctx: &SelectContext, frame: f32, channel: usize,
                            threshold: f32) -> Option<usize> {
    let chan = ctx.channels.get(channel)?;
    chan.keys.iter().enumerate()
        .filter(|(_, k)| (k.frame - frame).abs() <= threshold)
        .min_by(|(_, a), (_, b)| (a.frame - frame).abs()
            .partial_cmp(&(b.frame - frame).abs()).unwrap())
        .map(|(i, _)| i)
}
pub fn is_key_at_position(ctx: &SelectContext, frame: f32, channel: usize,
                          threshold: f32) -> bool {
    find_key_at_position(ctx, frame, channel, threshold).is_some()
}
/// clickselect: hit key (extend = add/toggle), miss clears unless extending.
pub fn click_select_exec(ctx: &mut SelectContext, frame: f32, channel: usize,
                         threshold: f32, extend: bool) -> OpResult {
    match find_key_at_position(ctx, frame, channel, threshold) {
        Some(idx) => {
            if !extend { deselect_all(ctx); }
            let k = &mut ctx.channels[channel].keys[idx];
            k.selected = if extend { !k.selected } else { true };
            OpResult::Finished
        }
        None => {
            if !extend { deselect_all(ctx); }
            OpResult::PassThrough
        }
    }
}
/// select_by_type poll/exec.
pub fn select_by_type_poll(ctx: &SelectContext) -> bool {
    ctx.has_action && ctx.total_count() > 0
}
pub fn select_by_type_exec(ctx: &mut SelectContext, key_type: KeyType,
                           op: SelectOp) -> OpResult {
    if !select_by_type_poll(ctx) { return OpResult::Cancelled; }
    ctx.apply_where(op, |_, k| k.key_type == key_type);
    OpResult::Finished
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> SelectContext {
        let mut a = Channel::new("a");
        a.keys = vec![Key::new(1.0), Key::new(5.0), Key::new(10.0)];
        let mut b = Channel::new("b");
        b.keys = vec![Key::new(5.0), Key::new(15.0)];
        b.keys[1].key_type = KeyType::Extreme;
        SelectContext { channels: vec![a, b], current_frame: 5.0,
            markers: vec![0.0, 12.0], has_action: true, in_region: true }
    }
    #[test] fn table_and_toggle_all() {
        assert_eq!(OPERATORS.len(), 11);
        let mut c = ctx();
        select_all_exec(&mut c, SelectOp::Toggle);
        assert_eq!(c.selected_count(), 5);
        select_all_exec(&mut c, SelectOp::Toggle);
        assert_eq!(c.selected_count(), 0);
    }
    #[test] fn box_circle_lasso() {
        let mut c = ctx();
        box_select_exec(&mut c, 4.0, 11.0, 0, 0, SelectOp::Replace);
        assert_eq!(c.selected_count(), 2);
        circle_select_exec(&mut c, 5.0, 1.0, 0.5, SelectOp::Replace);
        assert_eq!(c.selected_count(), 1);
        lasso_select_exec(&mut c, &[(0.0,-0.5),(6.0,-0.5),(6.0,0.5),(0.0,0.5)],
                          SelectOp::Replace);
        assert_eq!(c.selected_count(), 2);
    }
    #[test] fn column_linked_more_less() {
        let mut c = ctx();
        column_select_exec(&mut c, ColumnMode::CurrentFrame, SelectOp::Replace);
        assert_eq!(c.selected_count(), 2);
        select_linked_exec(&mut c);
        assert_eq!(c.selected_count(), 5);
        let mut c2 = ctx();
        c2.channels[0].keys[1].selected = true;
        select_more_exec(&mut c2);
        assert_eq!(c2.channels[0].keys.iter().filter(|k| k.selected).count(), 3);
        select_less_exec(&mut c2);
        assert_eq!(c2.channels[0].keys.iter().filter(|k| k.selected).count(), 1);
        let mut c3 = ctx();
        column_select_exec(&mut c3, ColumnMode::MarkersBetween, SelectOp::Replace);
        assert_eq!(c3.selected_count(), 4); // all except frame 15
    }
    #[test] fn leftright_click_type() {
        let mut c = ctx();
        select_leftright_exec(&mut c, LeftRightMode::Left, 0.0, SelectOp::Replace);
        assert_eq!(c.selected_count(), 1);
        assert_eq!(click_select_exec(&mut c, 15.2, 1, 0.5, false), OpResult::Finished);
        assert_eq!(c.selected_count(), 1);
        assert_eq!(click_select_exec(&mut c, 99.0, 1, 0.5, false), OpResult::PassThrough);
        assert_eq!(c.selected_count(), 0);
        select_by_type_exec(&mut c, KeyType::Extreme, SelectOp::Replace);
        assert_eq!(c.selected_count(), 1);
    }
}
