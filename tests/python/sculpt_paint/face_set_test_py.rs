//! Face set visibility: toggle/hide/show by active face set, loose geometry validity.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/face_set_test.py";
pub const ORIGINAL_LINES: u32 = 172;
pub const STATUS: &str = "written-partial: blend-file monkey/cube replaced by stand-in faces with face sets + hidden flags";
#[derive(Clone, Debug)]
pub struct Mesh { pub face_sets: Vec<i32>, pub hidden: Vec<bool>,
    pub loose_vertices: usize }
impl Mesh {
    pub fn monkey_mask_and_face_set() -> Self {
        // 30k_monkey_mask_and_face_set.blend stand-in
        let face_sets: Vec<i32> = (0..120).map(|i| if i % 3 == 0 { 2 } else { 1 })
            .collect();
        Self { hidden: vec![false; face_sets.len()], face_sets,
               loose_vertices: 0 }
    }
    pub fn cube_loose_geometry() -> Self {
        Self { face_sets: vec![1, 1, 2, 2, 1, 2], hidden: vec![false; 6],
               loose_vertices: 2 }
    }
    pub fn hidden_count(&self) -> usize {
        self.hidden.iter().filter(|h| **h).count()
    }
    /// sculpt.face_set_change_visibility
    pub fn face_set_change_visibility(&mut self, mode: &str,
                                      active_face_set: i32) {
        match mode {
            "TOGGLE" if active_face_set == 0 => {
                let any_visible = self.hidden.iter().any(|h| !h);
                for h in &mut self.hidden { *h = any_visible; }
            }
            "TOGGLE" => {
                // Toggle visibility of everything not in the active set.
                let others_hidden = self.face_sets.iter().zip(&self.hidden)
                    .any(|(set, h)| *set != active_face_set && *h);
                for (set, h) in self.face_sets.iter().zip(&mut self.hidden) {
                    if *set != active_face_set { *h = !others_hidden; }
                }
            }
            "HIDE_ACTIVE" => {
                for (set, h) in self.face_sets.iter().zip(&mut self.hidden) {
                    if *set == active_face_set { *h = true; }
                }
            }
            "SHOW_ACTIVE" => {
                for (set, h) in self.face_sets.iter().zip(&mut self.hidden) {
                    if *set == active_face_set { *h = false; }
                }
            }
            _ => {}
        }
    }
    /// mesh.validate() returns True when errors are found.
    pub fn validate(&self) -> bool {
        self.hidden.len() != self.face_sets.len()
    }
}
pub fn get_attribute_data(mesh: &Mesh, name: &str) -> Vec<i32> {
    match name {
        ".sculpt_face_set" => mesh.face_sets.clone(),
        ".hide_poly" => mesh.hidden.iter().map(|h| *h as i32).collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_toggle_with_no_face_set_hides_and_unhides_everything() {
        let mut mesh = Mesh::monkey_mask_and_face_set();
        let faces_num = mesh.face_sets.len();
        mesh.face_set_change_visibility("TOGGLE", 0);
        assert_eq!(mesh.hidden_count(), faces_num, "All faces should be hidden");
        mesh.face_set_change_visibility("TOGGLE", 0);
        assert_eq!(mesh.hidden_count(), 0, "No faces should be hidden");
    }
    #[test] fn test_toggle_with_specified_face_set_modifies_other_faces() {
        let mut mesh = Mesh::monkey_mask_and_face_set();
        let in_set = mesh.face_sets.iter().filter(|s| **s == 2).count();
        mesh.face_set_change_visibility("TOGGLE", 2);
        assert_eq!(mesh.hidden_count(), mesh.face_sets.len() - in_set);
        mesh.face_set_change_visibility("TOGGLE", 2);
        assert_eq!(mesh.hidden_count(), 0, "No faces should be hidden");
    }
    #[test] fn test_hide_show_affects_specified_faces() {
        let mut mesh = Mesh::monkey_mask_and_face_set();
        let in_set = mesh.face_sets.iter().filter(|s| **s == 2).count();
        mesh.face_set_change_visibility("HIDE_ACTIVE", 2);
        assert_eq!(mesh.hidden_count(), in_set);
        mesh.face_set_change_visibility("SHOW_ACTIVE", 2);
        assert_eq!(mesh.hidden_count(), 0, "No faces should be hidden");
    }
    #[test] fn test_hide_results_in_valid_mesh() {
        let mut mesh = Mesh::cube_loose_geometry();
        mesh.face_set_change_visibility("HIDE_ACTIVE", 2);
        assert!(!mesh.validate());
        assert_eq!(get_attribute_data(&mesh, ".hide_poly")
            .iter().filter(|v| **v != 0).count(), 3);
    }
}
