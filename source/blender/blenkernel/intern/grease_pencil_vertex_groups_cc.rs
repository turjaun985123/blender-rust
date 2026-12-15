//! Vertex groups on grease-pencil drawings: each drawing carries its
//! own group-name list plus per-point deform weights; the data-block
//! owns the authoritative name list used for validation.
//!
//! Self-contained: names are owned strings truncated like the DNA
//! fixed-size name field (64 bytes incl. terminator for deform groups
//! is 64; group names here use the same cap).

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/grease_pencil_vertex_groups.cc";
pub const ORIGINAL_LINES: usize = 175;
pub const STATUS: &str = "written";

/// DNA `bDeformGroup.name` capacity including the NUL terminator.
pub const MAX_VGROUP_NAME: usize = 64;

pub fn truncate_name(name: &str) -> String {
    // Truncate on a char boundary within MAX-1 bytes, mirroring a
    // UTF-8-aware copy into a fixed buffer.
    let mut end = name.len().min(MAX_VGROUP_NAME - 1);
    while end > 0 && !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].to_string()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeformWeight {
    pub def_nr: i32,
    pub weight: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeformVert {
    pub weights: Vec<DeformWeight>,
}
impl DeformVert {
    pub fn find(&self, def_nr: i32) -> Option<&DeformWeight> {
        self.weights.iter().find(|w| w.def_nr == def_nr)
    }
    pub fn find_mut(&mut self, def_nr: i32) -> Option<&mut DeformWeight> {
        self.weights.iter_mut().find(|w| w.def_nr == def_nr)
    }
    /// Return the weight entry for `def_nr`, creating it (weight 0)
    /// when absent.
    pub fn ensure(&mut self, def_nr: i32) -> &mut DeformWeight {
        if let Some(i) = self.weights.iter().position(|w| w.def_nr == def_nr) {
            return &mut self.weights[i];
        }
        self.weights.push(DeformWeight { def_nr, weight: 0.0 });
        self.weights.last_mut().unwrap()
    }
    pub fn remove_group(&mut self, def_nr: i32) -> bool {
        let before = self.weights.len();
        self.weights.retain(|w| w.def_nr != def_nr);
        self.weights.len() != before
    }
    pub fn clear(&mut self) {
        self.weights.clear();
    }
}

/// One drawing's strokes, reduced to what vertex groups touch.
#[derive(Clone, Debug, Default)]
pub struct Drawing {
    pub vertex_group_names: Vec<String>,
    pub deform_verts: Vec<DeformVert>,
    /// Point selection; empty means "everything selected" (the
    /// attribute default upstream).
    pub selection: Vec<bool>,
}
impl Drawing {
    pub fn new(points_num: usize) -> Self {
        Self {
            vertex_group_names: Vec::new(),
            deform_verts: vec![DeformVert::default(); points_num],
            selection: Vec::new(),
        }
    }
    fn is_selected(&self, point: usize) -> bool {
        self.selection.get(point).copied().unwrap_or(true)
    }
}

#[derive(Clone, Debug, Default)]
pub struct GreasePencil {
    pub vertex_group_names: Vec<String>,
    /// `None` entries stand for non-drawing entries, skipped upstream.
    pub drawings: Vec<Option<Drawing>>,
}

pub fn defgroup_name_index(names: &[String], name: &str) -> Option<usize> {
    names.iter().position(|n| n == name)
}

/// Remove weight entries for group `index` from every vertex, and
/// shift higher group indices down by one so they stay aligned with
/// the name list after the name at `index` is removed.
fn remove_defgroup_index(dverts: &mut [DeformVert], index: i32) {
    for dv in dverts {
        dv.weights.retain(|w| w.def_nr != index);
        for w in &mut dv.weights {
            if w.def_nr > index {
                w.def_nr -= 1;
            }
        }
    }
}

/// Drop drawing-local groups whose names are not in the data-block's
/// authoritative list, remapping the surviving weight indices.
pub fn validate_drawing_vertex_groups(grease_pencil: &mut GreasePencil) {
    let valid: HashSet<&str> =
        grease_pencil.vertex_group_names.iter().map(String::as_str).collect();
    for drawing in grease_pencil.drawings.iter_mut().flatten() {
        let mut index = 0usize;
        while index < drawing.vertex_group_names.len() {
            if valid.contains(drawing.vertex_group_names[index].as_str()) {
                index += 1;
            } else {
                remove_defgroup_index(&mut drawing.deform_verts, index as i32);
                drawing.vertex_group_names.remove(index);
                // Do not advance: the next name shifted into `index`,
                // and its weights were already renumbered above.
            }
        }
    }
}

/// Index of `name`, appending it (truncated) when missing.
pub fn ensure_vertex_group(name: &str, vertex_group_names: &mut Vec<String>) -> usize {
    if let Some(i) = defgroup_name_index(vertex_group_names, name) {
        return i;
    }
    vertex_group_names.push(truncate_name(name));
    vertex_group_names.len() - 1
}

/// Assign `weight` for group `name` to the masked points. The group is
/// created even before checking points, matching upstream (the mask
/// being non-empty is the only early-out).
pub fn assign_to_vertex_group_from_mask(
    drawing: &mut Drawing,
    mask: &[i32],
    name: &str,
    weight: f32,
) {
    if mask.is_empty() {
        return;
    }
    let def_nr = ensure_vertex_group(name, &mut drawing.vertex_group_names) as i32;
    for &point in mask {
        if let Some(dv) = drawing.deform_verts.get_mut(point as usize) {
            dv.ensure(def_nr).weight = weight;
        }
    }
}

/// Assign `weight` to selected points, creating the group lazily only
/// when at least one point is actually selected.
pub fn assign_to_vertex_group(drawing: &mut Drawing, name: &str, weight: f32) {
    let mut def_nr = defgroup_name_index(&drawing.vertex_group_names, name).map(|i| i as i32);
    for point in 0..drawing.deform_verts.len() {
        if !drawing.is_selected(point) {
            continue;
        }
        let nr = *def_nr.get_or_insert_with(|| {
            drawing.vertex_group_names.push(truncate_name(name));
            drawing.vertex_group_names.len() as i32 - 1
        });
        drawing.deform_verts[point].ensure(nr).weight = weight;
    }
}

/// Remove group weights from points (selected only when
/// `use_selection`). Returns whether the group existed in this
/// drawing and the removal loop ran, as upstream reports.
pub fn remove_from_vertex_group(drawing: &mut Drawing, name: &str, use_selection: bool) -> bool {
    let Some(def_nr) = defgroup_name_index(&drawing.vertex_group_names, name) else {
        return false;
    };
    let mut changed = false;
    for point in 0..drawing.deform_verts.len() {
        if !use_selection || drawing.is_selected(point) {
            drawing.deform_verts[point].remove_group(def_nr as i32);
            changed = true;
        }
    }
    changed
}

/// Clear all weights in every drawing (names are kept).
pub fn clear_vertex_groups(grease_pencil: &mut GreasePencil) {
    for drawing in grease_pencil.drawings.iter_mut().flatten() {
        for dv in &mut drawing.deform_verts {
            dv.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawing_with(names: &[&str], points: usize) -> Drawing {
        let mut d = Drawing::new(points);
        d.vertex_group_names = names.iter().map(|s| s.to_string()).collect();
        d
    }

    #[test]
    fn ensure_is_idempotent_and_truncates() {
        let mut names = Vec::new();
        assert_eq!(ensure_vertex_group("Arm", &mut names), 0);
        assert_eq!(ensure_vertex_group("Arm", &mut names), 0);
        assert_eq!(ensure_vertex_group("Leg", &mut names), 1);
        let long = "x".repeat(100);
        ensure_vertex_group(&long, &mut names);
        assert_eq!(names[2].len(), MAX_VGROUP_NAME - 1);
    }

    #[test]
    fn assign_selected_and_masked() {
        let mut d = drawing_with(&[], 3);
        d.selection = vec![true, false, true];
        assign_to_vertex_group(&mut d, "G", 0.5);
        assert_eq!(d.deform_verts[0].find(0).unwrap().weight, 0.5);
        assert!(d.deform_verts[1].weights.is_empty());
        assert_eq!(d.deform_verts[2].find(0).unwrap().weight, 0.5);

        let mut d2 = drawing_with(&[], 2);
        assign_to_vertex_group_from_mask(&mut d2, &[], "G", 1.0);
        assert!(d2.vertex_group_names.is_empty());
        assign_to_vertex_group_from_mask(&mut d2, &[1], "G", 0.25);
        assert_eq!(d2.deform_verts[1].find(0).unwrap().weight, 0.25);
    }

    #[test]
    fn assign_no_selection_creates_no_group() {
        let mut d = drawing_with(&[], 2);
        d.selection = vec![false, false];
        assign_to_vertex_group(&mut d, "G", 1.0);
        assert!(d.vertex_group_names.is_empty());
    }

    #[test]
    fn remove_and_clear() {
        let mut d = drawing_with(&["G"], 2);
        assign_to_vertex_group(&mut d, "G", 1.0);
        assert!(!remove_from_vertex_group(&mut d, "Missing", false));
        d.selection = vec![true, false];
        assert!(remove_from_vertex_group(&mut d, "G", true));
        assert!(d.deform_verts[0].weights.is_empty());
        assert_eq!(d.deform_verts[1].weights.len(), 1);

        let mut gp = GreasePencil {
            vertex_group_names: vec!["G".into()],
            drawings: vec![Some(d), None],
        };
        clear_vertex_groups(&mut gp);
        assert!(gp.drawings[0].as_ref().unwrap().deform_verts.iter().all(|v| v.weights.is_empty()));
    }

    #[test]
    fn validate_drops_unknown_and_renumbers() {
        let mut d = drawing_with(&["Keep", "Drop", "Also"], 1);
        d.deform_verts[0].weights = vec![
            DeformWeight { def_nr: 0, weight: 0.1 },
            DeformWeight { def_nr: 1, weight: 0.2 },
            DeformWeight { def_nr: 2, weight: 0.3 },
        ];
        let mut gp = GreasePencil {
            vertex_group_names: vec!["Keep".into(), "Also".into()],
            drawings: vec![Some(d)],
        };
        validate_drawing_vertex_groups(&mut gp);
        let d = gp.drawings[0].as_ref().unwrap();
        assert_eq!(d.vertex_group_names, vec!["Keep".to_string(), "Also".to_string()]);
        assert_eq!(
            d.deform_verts[0].weights,
            vec![
                DeformWeight { def_nr: 0, weight: 0.1 },
                DeformWeight { def_nr: 1, weight: 0.3 },
            ]
        );
    }
}
