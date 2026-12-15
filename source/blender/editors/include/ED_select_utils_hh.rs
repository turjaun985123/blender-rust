//! Selection-operation utilities shared by pick/circle/box tools:
//! select-op algebra (add/sub/set/and/xor), similar-value comparison,
//! modal op downgrading, and operator-property decoding into pick
//! parameters plus status-bar names.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_select_utils.hh";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SelAction { Toggle = 0, Select = 1, Deselect = 2, Invert = 3 }
impl SelAction {
    pub fn apply(self, selected: bool) -> bool {
        match self { Self::Toggle | Self::Invert => !selected,
            Self::Select => true, Self::Deselect => false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum WalkSelectDirection { Up = 0, Down = 1, Left = 2, Right = 3 }
impl WalkSelectDirection {
    pub fn delta(self) -> (i32, i32) {
        match self { Self::Up => (0, 1), Self::Down => (0, -1),
            Self::Left => (-1, 0), Self::Right => (1, 0) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum SelectOp { Add = 1, Sub = 2, Set = 3, And = 4, Xor = 5 }
impl SelectOp {
    pub fn from_raw(v: i8) -> Option<Self> {
        Some(match v { 1 => Self::Add, 2 => Self::Sub, 3 => Self::Set,
            4 => Self::And, 5 => Self::Xor, _ => return None })
    }
    pub fn use_outside(self) -> bool { self == Self::And }
    pub fn use_pre_deselect(self) -> bool { self == Self::Set }
    pub fn can_deselect(self) -> bool { self != Self::Add }
    /// Resulting selection for one element, given its current state and
    /// whether the tool region covers it. `None` = leave untouched.
    pub fn apply(self, is_selected: bool, is_inside: bool) -> Option<bool> {
        match select_op_action(self, is_selected, is_inside) {
            1 => Some(true), 0 => Some(false), _ => None,
        }
    }
}

/// 1 = select, 0 = deselect, -1 = pass (no change).
pub fn select_op_action(op: SelectOp, is_select: bool, is_inside: bool) -> i32 {
    match op {
        SelectOp::Add => if is_inside { 1 } else { -1 },
        SelectOp::Sub => if is_inside { 0 } else { -1 },
        SelectOp::Set => if is_inside { 1 } else { 0 },
        SelectOp::And => if is_inside && is_select { 1 } else { 0 },
        SelectOp::Xor => if is_inside { if is_select { 0 } else { 1 } } else { -1 },
    }
}

/// Variant for callers that already deselected everything first:
/// outside elements stay deselected without an explicit action.
pub fn select_op_action_deselected(op: SelectOp, is_select: bool, is_inside: bool) -> i32 {
    match op {
        SelectOp::Set | SelectOp::And => if is_inside && (op == SelectOp::Set || is_select) { 1 } else { -1 },
        _ => select_op_action(op, is_select, is_inside),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SimilarCmp { Eq = 0, Gt = 1, Lt = 2 }

pub fn select_similar_compare_float(delta: f32, thresh: f32, compare: SimilarCmp) -> bool {
    match compare {
        SimilarCmp::Eq => delta.abs() <= thresh,
        SimilarCmp::Gt => delta > thresh,
        SimilarCmp::Lt => delta < -thresh,
    }
}

/// Similar-compare against a sorted value set (stand-in for the KD-tree
/// of candidate lengths): true when any stored value matches `length`
/// under the comparison within `thresh`.
pub fn select_similar_compare_float_tree(sorted: &[f32], length: f32, thresh: f32,
                                         compare: SimilarCmp) -> bool {
    // Binary-search the neighbourhood instead of scanning everything.
    let start = sorted.partition_point(|&v| v < length - thresh.max(0.0) - 1.0);
    sorted[start..].iter()
        .take_while(|&&v| compare == SimilarCmp::Gt || v <= length + thresh.max(0.0) + 1.0)
        .any(|&v| select_similar_compare_float(length - v, thresh, compare))
}

/// Repeated modal application (circle select): after the first pass a
/// SET becomes ADD so dragging does not clear earlier hits.
pub fn select_op_modal(op: SelectOp, is_first: bool) -> SelectOp {
    if !is_first && op == SelectOp::Set { SelectOp::Add } else { op }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectPickParams {
    pub sel_op: SelectOp,
    pub deselect_all: bool,
    pub select_passthrough: bool,
}
impl Default for SelectPickParams {
    fn default() -> Self {
        Self { sel_op: SelectOp::Set, deselect_all: false, select_passthrough: false }
    }
}

/// Operator boolean properties (extend/deselect/toggle) as decoded
/// from RNA by the caller.
#[derive(Clone, Copy, Debug, Default)]
pub struct MouseSelectProps {
    pub extend: bool,
    pub deselect: bool,
    pub toggle: bool,
    pub deselect_all: bool,
    pub select_passthrough: bool,
}

pub fn select_op_from_operator(props: &MouseSelectProps) -> SelectOp {
    if props.deselect { SelectOp::Sub }
    else if props.extend { SelectOp::Add }
    else if props.toggle { SelectOp::Xor }
    else { SelectOp::Set }
}

pub fn select_pick_params_from_operator(props: &MouseSelectProps) -> SelectPickParams {
    SelectPickParams {
        sel_op: select_op_from_operator(props),
        deselect_all: props.deselect_all,
        select_passthrough: props.select_passthrough,
    }
}

fn op_verb(op: SelectOp) -> &'static str {
    match op { SelectOp::Add => "Extend", SelectOp::Sub => "Deselect",
        SelectOp::Set => "Select", SelectOp::And => "Intersect", SelectOp::Xor => "Toggle" }
}
pub fn select_pick_get_name(operator_name: &str, props: &MouseSelectProps) -> String {
    format!("{} ({})", operator_name, op_verb(select_op_from_operator(props)))
}
pub fn select_circle_get_name(operator_name: &str, props: &MouseSelectProps) -> String {
    format!("{} Circle ({})", operator_name, op_verb(select_op_from_operator(props)))
}

/// Apply an op to a whole selection mask in place; returns changed count.
pub fn apply_to_mask(op: SelectOp, selected: &mut [bool], inside: &[bool]) -> usize {
    let mut changed = 0;
    for (sel, &ins) in selected.iter_mut().zip(inside.iter()) {
        if let Some(new) = op.apply(*sel, ins) {
            if new != *sel { changed += 1; }
            *sel = new;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn op_algebra() {
        assert_eq!(select_op_action(SelectOp::And, true, false), 0);
        assert_eq!(select_op_action(SelectOp::Xor, true, true), 0);
        assert_eq!(select_op_action(SelectOp::Add, false, false), -1);
        assert_eq!(select_op_modal(SelectOp::Set, false), SelectOp::Add);
    }
    #[test]
    fn similar_and_mask() {
        assert!(select_similar_compare_float(0.05, 0.1, SimilarCmp::Eq));
        assert!(select_similar_compare_float_tree(&[1.0, 2.0, 3.0], 2.05, 0.1, SimilarCmp::Eq));
        let mut mask = [true, false, true];
        assert_eq!(apply_to_mask(SelectOp::Set, &mut mask, &[false, true, true]), 2);
        assert_eq!(mask, [false, true, true]);
    }
}
