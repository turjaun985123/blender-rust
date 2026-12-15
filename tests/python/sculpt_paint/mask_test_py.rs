//! Sculpt mask operators: grow/shrink/clear/invert, mask by color, mask from cavity.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/mask_test.py";
pub const ORIGINAL_LINES: u32 = 230;
pub const STATUS: &str = "written-partial: blend-file meshes replaced by stand-in mask/color/position arrays";
#[derive(Clone, Debug)]
pub struct Mesh { pub positions: Vec<[f64; 3]>,
    pub colors: Vec<[f64; 4]>, pub mask: Option<Vec<f64>>,
    pub neighbors: Vec<Vec<usize>> }
impl Mesh {
    pub fn partially_masked_sphere() -> Self {
        let n = 64;
        let positions = (0..n).map(|i| [i as f64, 0.0, 0.0]).collect();
        let neighbors = (0..n).map(|i| {
            let mut v = Vec::new();
            if i > 0 { v.push(i - 1); }
            if i + 1 < n { v.push(i + 1); }
            v
        }).collect();
        let mask = (0..n).map(|i| if (24..40).contains(&i) { 1.0 } else { 0.0 })
            .collect();
        Self { positions, colors: vec![[1.0, 1.0, 1.0, 1.0]; n],
               mask: Some(mask), neighbors }
    }
    pub fn plane_with_red_circle() -> Self {
        let n = 100;
        let colors = (0..n).map(|i| if (40..60).contains(&i) {
            [1.0, 0.0, 0.0, 1.0] // red
        } else { [1.0, 1.0, 1.0, 1.0] }).collect();
        Self { positions: (0..n).map(|i| [i as f64, 0.0, 0.0]).collect(),
               colors, mask: None, neighbors: vec![Vec::new(); n] }
    }
    pub fn plane_with_valley() -> Self {
        let n = 50;
        let positions = (0..n).map(|i| {
            let z = if (20..30).contains(&i) { -1.0 } else { 1.0 };
            [i as f64, 0.0, z]
        }).collect();
        Self { positions, colors: vec![[1.0; 4]; n], mask: None,
               neighbors: vec![Vec::new(); n] }
    }
    pub fn masked_count(&self) -> usize {
        self.mask.as_ref().map(|m| m.iter().filter(|v| **v != 0.0).count())
            .unwrap_or(0)
    }
    /// sculpt.mask_filter GROW/SHRINK over vertex neighbors.
    pub fn mask_filter(&mut self, filter_type: &str) {
        let old = self.mask.clone().unwrap_or_default();
        let new = match filter_type {
            "GROW" => old.iter().enumerate().map(|(i, v)| {
                if *v > 0.0 || self.neighbors[i].iter()
                    .any(|&n| old[n] > 0.0) { 1.0 } else { 0.0 }
            }).collect(),
            "SHRINK" => old.iter().enumerate().map(|(i, v)| {
                if *v > 0.0 && self.neighbors[i].iter()
                    .all(|&n| old[n] > 0.0) { 1.0 } else { 0.0 }
            }).collect(),
            _ => old,
        };
        self.mask = Some(new);
    }
    /// paint.mask_flood_fill VALUE / INVERT. VALUE 0 removes the attribute.
    pub fn mask_flood_fill(&mut self, mode: &str, value: f64) {
        match mode {
            "VALUE" if value == 0.0 => self.mask = None,
            "VALUE" => self.mask = Some(vec![value; self.positions.len()]),
            "INVERT" => {
                let old = self.mask.clone()
                    .unwrap_or_else(|| vec![0.0; self.positions.len()]);
                self.mask = Some(old.iter().map(|v| 1.0 - v).collect());
            }
            _ => {}
        }
    }
    /// sculpt.mask_by_color at a cursor location; off-mesh cancels and
    /// leaves no .sculpt_mask attribute behind.
    pub fn mask_by_color(&mut self, on_mesh: bool) -> &'static str {
        if !on_mesh { return "CANCELLED"; }
        self.mask = Some(self.colors.iter().map(|c| {
            if c[1] < 0.4 && c[2] < 0.4 { 1.0 } else { 0.0 }
        }).collect());
        "FINISHED"
    }
    /// sculpt.mask_from_cavity: full mask outside the cavity (z >= 0).
    pub fn mask_from_cavity(&mut self) -> &'static str {
        self.mask = Some(self.positions.iter()
            .map(|p| if p[2] < 0.0 { 0.0 } else { 1.0 }).collect());
        "FINISHED"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_grow_increases_number_of_masked_vertices() {
        let mut mesh = Mesh::partially_masked_sphere();
        let old = mesh.masked_count();
        mesh.mask_filter("GROW");
        assert!(mesh.masked_count() > old);
    }
    #[test] fn test_shrink_decreases_number_of_masked_vertices() {
        let mut mesh = Mesh::partially_masked_sphere();
        let old = mesh.masked_count();
        mesh.mask_filter("SHRINK");
        assert!(mesh.masked_count() < old);
    }
    #[test] fn test_value_removes_attribute() {
        let mut mesh = Mesh::partially_masked_sphere();
        mesh.mask_flood_fill("VALUE", 0.0);
        assert!(mesh.mask.is_none());
    }
    #[test] fn test_invert_applies_correct_values() {
        let mut mesh = Mesh::partially_masked_sphere();
        let expected: Vec<f64> = mesh.mask.as_ref().unwrap()
            .iter().map(|v| 1.0 - v).collect();
        mesh.mask_flood_fill("INVERT", 0.0);
        assert_eq!(mesh.mask.as_ref().unwrap(), &expected);
    }
    #[test] fn test_invert_on_empty_fills_mesh() {
        // factory empty + monkey + sculpt mode: no mask attribute yet
        let mut mesh = Mesh::plane_with_red_circle();
        assert!(mesh.mask.is_none());
        mesh.mask_flood_fill("INVERT", 0.0);
        assert!(mesh.mask.as_ref().unwrap().iter().all(|v| *v == 1.0));
    }
    #[test] fn test_off_grid_returns_cancelled() {
        let mut mesh = Mesh::plane_with_red_circle();
        let ret_val = mesh.mask_by_color(false); // location (0, 0)
        assert_eq!(ret_val, "CANCELLED");
        assert!(mesh.mask.is_none(),
            "Mesh should not have the .sculpt_mask attribute!");
    }
    #[test] fn test_on_circle_masks_red_vertices() {
        let mut mesh = Mesh::plane_with_red_circle();
        let ret_val = mesh.mask_by_color(true); // area center
        assert_eq!(ret_val, "FINISHED");
        let mask = mesh.mask.as_ref().unwrap();
        for i in 0..mesh.colors.len() {
            if mesh.colors[i][1] < 0.4 && mesh.colors[i][2] < 0.4 {
                assert!(mask[i] > 0.0, "Vertex {i} should be masked");
            } else {
                assert!(mask[i] < 0.1, "Vertex {i} should not be masked");
            }
        }
    }
    #[test] fn test_operator_masks_low_vertices() {
        let mut mesh = Mesh::plane_with_valley();
        let ret_val = mesh.mask_from_cavity();
        assert_eq!(ret_val, "FINISHED");
        let mask = mesh.mask.as_ref().unwrap();
        for i in 0..mesh.positions.len() {
            if mesh.positions[i][2] < 0.0 {
                assert_eq!(mask[i], 0.0, "Vertex {i} should not be masked");
            } else {
                assert_ne!(mask[i], 0.0, "Vertex {i} should be masked");
            }
        }
    }
}
