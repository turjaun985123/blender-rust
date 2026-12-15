//! Mask filter operator (smooth/sharpen/grow/shrink/contrast).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_filter_mask.cc";
pub const ORIGINAL_LINES: u32 = 1124;
pub const STATUS: &str = "written-partial: PBVH node tasks, SubdivCCG/BMesh neighbor gathering, automasking and undo replaced by adjacency-list kernels";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum FilterType {
    #[default] Smooth = 0, Sharpen = 1, Grow = 2, Shrink = 3,
    ContrastIncrease = 5, ContrastDecrease = 6,
}
impl FilterType {
    pub fn identifier(self) -> &'static str {
        match self {
            FilterType::Smooth => "SMOOTH", FilterType::Sharpen => "SHARPEN",
            FilterType::Grow => "GROW", FilterType::Shrink => "SHRINK",
            FilterType::ContrastIncrease => "CONTRAST_INCREASE",
            FilterType::ContrastDecrease => "CONTRAST_DECREASE",
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct FilterLocalData {
    pub old_mask: Vec<f32>,
    pub new_mask: Vec<f32>,
}
fn neighbor_average(mask: &[f32], neighbors: &[Vec<usize>], i: usize) -> f32 {
    match neighbors.get(i) {
        Some(ns) if !ns.is_empty() => {
            ns.iter().map(|&n| mask.get(n).copied().unwrap_or(0.0)).sum::<f32>()
                / ns.len() as f32
        }
        _ => mask.get(i).copied().unwrap_or(0.0),
    }
}
fn apply_new_mask(mask: &mut [f32], new_mask: &[f32], hide: &[bool], factors: &[f32]) {
    for (i, m) in mask.iter_mut().enumerate() {
        if hide.get(i).copied().unwrap_or(false) { continue; }
        let factor = factors.get(i).copied().unwrap_or(1.0);
        *m = (*m + (new_mask.get(i).copied().unwrap_or(*m) - *m) * factor).clamp(0.0, 1.0);
    }
}
fn kernel(filter: FilterType, mask: &[f32], neighbors: &[Vec<usize>]) -> Vec<f32> {
    (0..mask.len()).map(|i| {
        let avg = neighbor_average(mask, neighbors, i);
        let value = match filter {
            FilterType::Smooth => avg,
            FilterType::Sharpen => mask[i] + (mask[i] - avg),
            FilterType::Grow => neighbors.get(i).map_or(mask[i], |ns| {
                ns.iter().map(|&n| mask.get(n).copied().unwrap_or(0.0))
                    .fold(mask[i], f32::max)
            }),
            FilterType::Shrink => neighbors.get(i).map_or(mask[i], |ns| {
                ns.iter().map(|&n| mask.get(n).copied().unwrap_or(1.0))
                    .fold(mask[i], f32::min)
            }),
            FilterType::ContrastIncrease => {
                if mask[i] > 0.5 { mask[i] + (1.0 - mask[i]) * 0.5 }
                else { mask[i] * 0.5 }
            }
            FilterType::ContrastDecrease => mask[i] + (0.5 - mask[i]) * 0.5,
        };
        value.clamp(0.0, 1.0)
    }).collect()
}
// Named kernels mirroring the upstream mesh/grids/bmesh triplets; all share
// the adjacency shape over stand-ins.
macro_rules! kernels {
    ($($name:ident => $filter:expr),* $(,)?) => {$(
        pub fn $name(mask: &[f32], neighbors: &[Vec<usize>]) -> Vec<f32> {
            kernel($filter, mask, neighbors)
        }
    )*};
}
kernels! {
    smooth_mask_mesh => FilterType::Smooth,
    sharpen_mask_mesh => FilterType::Sharpen,
    grow_mask_mesh => FilterType::Grow,
    shrink_mask_mesh => FilterType::Shrink,
    increase_contrast_mask_mesh => FilterType::ContrastIncrease,
    decrease_contrast_mask_mesh => FilterType::ContrastDecrease,
    smooth_mask_grids => FilterType::Smooth,
    sharpen_mask_grids => FilterType::Sharpen,
    grow_mask_grids => FilterType::Grow,
    shrink_mask_grids => FilterType::Shrink,
    increase_contrast_mask_grids => FilterType::ContrastIncrease,
    decrease_contrast_mask_grids => FilterType::ContrastDecrease,
    smooth_mask_bmesh => FilterType::Smooth,
    sharpen_mask_bmesh => FilterType::Sharpen,
    grow_mask_bmesh => FilterType::Grow,
    shrink_mask_bmesh => FilterType::Shrink,
    increase_contrast_mask_bmesh => FilterType::ContrastIncrease,
    decrease_contrast_mask_bmesh => FilterType::ContrastDecrease,
}
pub fn apply_new_mask_mesh(mask: &mut [f32], new_mask: &[f32], hide: &[bool],
    factors: &[f32]) {
    apply_new_mask(mask, new_mask, hide, factors);
}
pub fn apply_new_mask_grids(mask: &mut [f32], new_mask: &[f32], hide: &[bool],
    factors: &[f32]) {
    apply_new_mask(mask, new_mask, hide, factors);
}
pub fn apply_new_mask_bmesh(mask: &mut [f32], new_mask: &[f32], hide: &[bool],
    factors: &[f32]) {
    apply_new_mask(mask, new_mask, hide, factors);
}
/// Automatic iteration count: one per 50k verts, at least one.
pub fn auto_iterations(vertex_count: usize) -> i32 {
    (vertex_count as f32 / 50000.0) as i32 + 1
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext { pub sculpt_mode: bool, pub has_object: bool }
pub fn poll(ctx: &PollContext) -> bool { ctx.sculpt_mode && ctx.has_object }
pub fn sculpt_mask_filter_exec(filter: FilterType, iterations: i32,
    auto_iteration_count: bool, mask: &mut [f32], neighbors: &[Vec<usize>],
    hide: &[bool], factors: &[f32]) -> bool {
    let count = if auto_iteration_count { auto_iterations(mask.len()) }
        else { iterations.max(1) };
    for _ in 0..count {
        let new_mask = kernel(filter, mask, neighbors);
        apply_new_mask(mask, &new_mask, hide, factors);
    }
    true
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub type_items: &'static [(i32, &'static str)],
    pub iterations_default: i32,
    pub iterations_range: (i32, i32),
    pub auto_iteration_count_default: bool,
}
pub fn sculpt_ot_mask_filter() -> OperatorType {
    OperatorType {
        name: "Mask Filter", idname: "SCULPT_OT_mask_filter",
        description: "Applies a filter to modify the current mask",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
        type_items: &[(0, "SMOOTH"), (1, "SHARPEN"), (2, "GROW"), (3, "SHRINK"),
            (5, "CONTRAST_INCREASE"), (6, "CONTRAST_DECREASE")],
        iterations_default: 1, iterations_range: (1, 100),
        auto_iteration_count_default: true,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grow_shrink_contrast() {
        let nb = vec![vec![1], vec![0, 2], vec![1]];
        let mut mask = vec![0.0, 0.5, 1.0];
        sculpt_mask_filter_exec(FilterType::Grow, 1, false, &mut mask, &nb, &[], &[]);
        assert_eq!(mask, vec![0.5, 1.0, 1.0]);
        assert_eq!(auto_iterations(120_000), 3);
        assert_eq!(sculpt_ot_mask_filter().type_items[4].0, 5);
    }
}
