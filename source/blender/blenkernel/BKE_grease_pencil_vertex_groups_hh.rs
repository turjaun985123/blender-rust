//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_grease_pencil_vertex_groups.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Vertex-group utilities for grease-pencil drawings.
//! Omissions: Drawing/CurvesGeometry reduced to per-point group weights; selection is an index mask.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_grease_pencil_vertex_groups.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Drawing {
    pub points_num: usize,
    /// group name -> per-point weight (0 = not in group)
    pub vertex_groups: HashMap<String, Vec<f32>>,
    pub selected: Vec<bool>,
}
impl Drawing {
    pub fn new(points_num: usize) -> Self {
        Self { points_num, vertex_groups: HashMap::new(), selected: vec![false; points_num] }
    }
    fn ensure_group(&mut self, name: &str) -> &mut Vec<f32> {
        let n = self.points_num;
        self.vertex_groups.entry(name.to_string()).or_insert_with(|| vec![0.0; n])
    }
}
#[derive(Clone, Debug, Default)]
pub struct GreasePencil {
    pub vertex_group_names: Vec<String>,
    pub drawings: Vec<Drawing>,
}

/// Find or create a vertex group name; returns its index.
pub fn ensure_vertex_group(name: &str, vertex_group_names: &mut Vec<String>) -> i32 {
    if let Some(i) = vertex_group_names.iter().position(|n| n == name) { return i as i32; }
    vertex_group_names.push(name.to_string());
    vertex_group_names.len() as i32 - 1
}
/// Drop drawing groups that the grease-pencil ID does not declare.
pub fn validate_drawing_vertex_groups(grease_pencil: &mut GreasePencil) {
    let allowed = grease_pencil.vertex_group_names.clone();
    for drawing in &mut grease_pencil.drawings {
        drawing.vertex_groups.retain(|name, _| allowed.contains(name));
    }
}
pub fn assign_to_vertex_group(drawing: &mut Drawing, name: &str, weight: f32) {
    let selected = drawing.selected.clone();
    let group = drawing.ensure_group(name);
    for (i, w) in group.iter_mut().enumerate() {
        if selected.get(i).copied().unwrap_or(false) { *w = weight; }
    }
}
pub fn assign_to_vertex_group_from_mask(drawing: &mut Drawing, mask: &[usize], name: &str, weight: f32) {
    let group = drawing.ensure_group(name);
    for &i in mask {
        if let Some(w) = group.get_mut(i) { *w = weight; }
    }
}
/// Remove selected (or all, when `use_selection` is false) points from a
/// group; true when at least one point was removed.
pub fn remove_from_vertex_group(drawing: &mut Drawing, name: &str, use_selection: bool) -> bool {
    let selected = drawing.selected.clone();
    let Some(group) = drawing.vertex_groups.get_mut(name) else { return false };
    let mut removed = false;
    for (i, w) in group.iter_mut().enumerate() {
        if *w != 0.0 && (!use_selection || selected.get(i).copied().unwrap_or(false)) {
            *w = 0.0; removed = true;
        }
    }
    removed
}
pub fn clear_vertex_groups(grease_pencil: &mut GreasePencil) {
    for drawing in &mut grease_pencil.drawings { drawing.vertex_groups.clear(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assign_remove_validate() {
        let mut gp = GreasePencil { vertex_group_names: vec!["A".into()],
            drawings: vec![Drawing::new(3)] };
        gp.drawings[0].selected = vec![true, false, true];
        assign_to_vertex_group(&mut gp.drawings[0], "A", 0.5);
        assign_to_vertex_group(&mut gp.drawings[0], "Stale", 1.0);
        validate_drawing_vertex_groups(&mut gp);
        assert!(!gp.drawings[0].vertex_groups.contains_key("Stale"));
        assert_eq!(gp.drawings[0].vertex_groups["A"], vec![0.5, 0.0, 0.5]);
        assert!(remove_from_vertex_group(&mut gp.drawings[0], "A", true));
        assert_eq!(ensure_vertex_group("B", &mut gp.vertex_group_names), 1);
    }
}
