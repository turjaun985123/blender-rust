//! Rust equivalent of upstream `source/blender/editors/util/select_utils.cc`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/select_utils.cc";
pub const ORIGINAL_LINES: u32 = 224;
pub const STATUS: &str = "written";

/// eSelectOp values (ED_select_utils.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SelectOp { Add = 1, Sub = 2, Set = 3, And = 4, Xor = 5 }
/// eSimilarCmp values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SimilarCmp { Eq = 0, Gt = 1, Lt = 2 }

pub fn sel_op_use_outside(op: SelectOp) -> bool { op == SelectOp::And }
pub fn sel_op_use_pre_deselect(op: SelectOp) -> bool { op == SelectOp::Set }
pub fn sel_op_can_deselect(op: SelectOp) -> bool { op != SelectOp::Add }

/// 1 = select, 0 = deselect, -1 = leave unchanged.
pub fn ed_select_op_action(op: SelectOp, is_select: bool, is_inside: bool) -> i32 {
    match op {
        SelectOp::Add => if !is_select && is_inside { 1 } else { -1 },
        SelectOp::Sub => if is_select && is_inside { 0 } else { -1 },
        SelectOp::Set => if is_inside { 1 } else { 0 },
        SelectOp::And => if is_select && is_inside { -1 } else if is_select { 0 } else { -1 },
        SelectOp::Xor => if is_select && is_inside { 0 }
                          else if !is_select && is_inside { 1 } else { -1 },
    }
}
/// Variant for callers that already deselected everything: Set outside
/// the region is a no-op instead of a deselect.
pub fn ed_select_op_action_deselected(op: SelectOp, is_select: bool, is_inside: bool) -> i32 {
    if op == SelectOp::Set { return if is_inside { 1 } else { -1 }; }
    ed_select_op_action(op, is_select, is_inside)
}
/// In a modal gesture only the first step of Set replaces the selection.
pub fn ed_select_op_modal(op: SelectOp, is_first: bool) -> SelectOp {
    if op == SelectOp::Set && !is_first { SelectOp::Add } else { op }
}
pub fn ed_select_similar_compare_float(delta: f32, thresh: f32, cmp: SimilarCmp) -> bool {
    debug_assert!(thresh >= 0.0);
    match cmp {
        SimilarCmp::Eq => delta.abs() <= thresh,
        SimilarCmp::Gt => delta + thresh >= 0.0,
        SimilarCmp::Lt => delta - thresh <= 0.0,
    }
}
/// Compare `length` against the relevant extreme of a set of lengths:
/// nearest for Eq, shortest for Gt, longest for Lt.
pub fn ed_select_similar_compare_float_tree(
    lengths: &[f32], length: f32, thresh: f32, cmp: SimilarCmp) -> bool {
    if lengths.is_empty() { return false; }
    let reference = match cmp {
        SimilarCmp::Eq => *lengths.iter()
            .min_by(|a, b| (*a - length).abs().partial_cmp(&(*b - length).abs())
                .unwrap_or(std::cmp::Ordering::Equal)).unwrap(),
        SimilarCmp::Gt => lengths.iter().copied().fold(f32::INFINITY, f32::min),
        SimilarCmp::Lt => lengths.iter().copied().fold(f32::NEG_INFINITY, f32::max),
    };
    ed_select_similar_compare_float(length - reference, thresh, cmp)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct OperatorProps {
    pub extend: bool, pub deselect: bool, pub toggle: bool,
    pub deselect_all: bool, pub select_passthrough: bool, pub enumerate: bool,
    pub mode: Option<SelectOp>,
}
pub fn ed_select_op_from_operator(p: &OperatorProps) -> SelectOp {
    if p.extend { SelectOp::Add }
    else if p.deselect { SelectOp::Sub }
    else if p.toggle { SelectOp::Xor }
    else { SelectOp::Set }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectPickParams {
    pub sel_op: SelectOp, pub deselect_all: bool, pub select_passthrough: bool,
}
impl Default for SelectPickParams {
    fn default() -> Self {
        Self { sel_op: SelectOp::Set, deselect_all: false, select_passthrough: false }
    }
}
pub fn ed_select_pick_params_from_operator(p: &OperatorProps) -> SelectPickParams {
    SelectPickParams { sel_op: ed_select_op_from_operator(p),
                       deselect_all: p.deselect_all,
                       select_passthrough: p.select_passthrough }
}
pub fn ed_select_pick_get_name(p: &OperatorProps) -> &'static str {
    match (ed_select_op_from_operator(p), p.enumerate) {
        (SelectOp::Add, true) => "Select Extend (List)",
        (SelectOp::Add, false) => "Select Extend",
        (SelectOp::Sub, true) => "Deselect (List)",
        (SelectOp::Sub, false) => "Deselect",
        (SelectOp::Xor, true) => "Select Toggle (List)",
        (SelectOp::Xor, false) => "Select Toggle",
        (_, true) => "Select (List)",
        (_, false) => "Select",
    }
}
pub fn ed_select_circle_get_name(p: &OperatorProps) -> &'static str {
    match p.mode.unwrap_or(SelectOp::Set) {
        SelectOp::Add => "Circle Select (Extend)",
        SelectOp::Sub => "Circle Select (Deselect)",
        _ => "Circle Select",
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn actions() {
        assert_eq!(ed_select_op_action(SelectOp::Add, false, true), 1);
        assert_eq!(ed_select_op_action(SelectOp::Add, true, true), -1);
        assert_eq!(ed_select_op_action(SelectOp::Sub, true, true), 0);
        assert_eq!(ed_select_op_action(SelectOp::Set, true, false), 0);
        assert_eq!(ed_select_op_action_deselected(SelectOp::Set, true, false), -1);
        assert_eq!(ed_select_op_action(SelectOp::And, true, false), 0);
        assert_eq!(ed_select_op_action(SelectOp::And, true, true), -1);
        assert_eq!(ed_select_op_action(SelectOp::Xor, true, true), 0);
        assert_eq!(ed_select_op_action(SelectOp::Xor, false, true), 1);
    }
    #[test] fn modal_and_similar() {
        assert_eq!(ed_select_op_modal(SelectOp::Set, false), SelectOp::Add);
        assert_eq!(ed_select_op_modal(SelectOp::Set, true), SelectOp::Set);
        assert!(ed_select_similar_compare_float(0.05, 0.1, SimilarCmp::Eq));
        assert!(ed_select_similar_compare_float_tree(&[1.0, 2.0, 3.0], 2.9, 0.2, SimilarCmp::Eq));
        assert!(ed_select_similar_compare_float_tree(&[1.0, 2.0], 5.0, 0.0, SimilarCmp::Gt));
        assert!(!ed_select_similar_compare_float_tree(&[], 1.0, 0.0, SimilarCmp::Eq));
    }
    #[test] fn props_and_names() {
        let p = OperatorProps { extend: true, deselect_all: true, ..Default::default() };
        assert_eq!(ed_select_pick_params_from_operator(&p).sel_op, SelectOp::Add);
        assert_eq!(ed_select_pick_get_name(&p), "Select Extend");
        let c = OperatorProps { mode: Some(SelectOp::Sub), ..Default::default() };
        assert_eq!(ed_select_circle_get_name(&c), "Circle Select (Deselect)");
        assert_eq!(SelectOp::Add as i32, 1);
    }
}
