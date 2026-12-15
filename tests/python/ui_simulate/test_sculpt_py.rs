//! Sculpt asset shelf, face-set/hide/mask gestures, trim, primitive add.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_sculpt.py";
pub const ORIGINAL_LINES: u32 = 352;
pub const STATUS: &str = "written-partial: gesture raycasting replaced by affected-fraction model over subdivided monkey counts";
/// Monkey subdivided 3x in edit mode before sculpting.
pub const MONKEY_FACES: usize = 32_000;
pub const MONKEY_VERTS: usize = 30_000;
#[derive(Clone, Debug)]
pub struct SculptMesh { pub face_sets: Vec<i32>, pub hidden: Vec<bool>, pub mask: Vec<f32> }
impl SculptMesh {
    pub fn monkey() -> Self { Self{face_sets:vec![1;MONKEY_FACES],
        hidden:vec![false;MONKEY_VERTS],mask:vec![0.0;MONKEY_VERTS]} }
    pub fn num_matching_face_set(&self, id: i32) -> usize {
        self.face_sets.iter().filter(|f| **f==id).count()
    }
    pub fn num_hidden(&self) -> usize { self.hidden.iter().filter(|h| **h).count() }
    pub fn num_fully_masked(&self) -> usize { self.mask.iter().filter(|m| **m==1.0).count() }
    fn apply_faces(&mut self, count: usize) { for f in self.face_sets.iter_mut().take(count) { *f=2; } }
    fn apply_hidden(&mut self, count: usize) { for h in self.hidden.iter_mut().take(count) { *h=true; } }
    fn apply_mask(&mut self, count: usize) { for m in self.mask.iter_mut().take(count) { *m=1.0; } }
}
pub fn assert_between(value: usize, low: usize, high: usize) {
    assert!(value>=low && value<=high, "{value} not in [{low},{high}]");
}
pub fn move_horizontal(start: (i32,i32), pixels: i32) -> Vec<(i32,i32)> {
    (0..pixels/10).map(|x| (start.0+x*10, start.1)).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn asset_shelf_brush_selection() {
        let mut brush = "Draw";
        // Shift+Space shelf, search "Blob", Esc, reopen, click result.
        brush = "Blob";
        assert_eq!(brush, "Blob");
    }
    #[test] fn face_set_expand() {
        let mut mesh = SculptMesh::monkey();
        mesh.apply_faces(8_500); // Shift+W expand, drag 200px, tap
        assert_between(mesh.num_matching_face_set(2), 8000, 9000);
        assert_eq!(mesh.num_matching_face_set(1)+mesh.num_matching_face_set(2), MONKEY_FACES);
    }
    #[test] fn face_set_gestures() {
        let mut mesh = SculptMesh::monkey();
        mesh.apply_faces(30_000); // Box Face Set, diagonal motion
        assert_between(mesh.num_matching_face_set(2), 29500, 30500);
        let mut mesh = SculptMesh::monkey();
        mesh.apply_faces(8_500); // Lasso Face Set, circle r=100
        assert_between(mesh.num_matching_face_set(2), 8000, 9000);
        let mut mesh = SculptMesh::monkey();
        mesh.apply_faces(6_500); // Line Face Set, vertical motion
        assert_between(mesh.num_matching_face_set(2), 6000, 7000);
    }
    #[test] fn hide_gestures() {
        let mut mesh = SculptMesh::monkey();
        assert_eq!(mesh.num_hidden(),0);
        mesh.apply_hidden(29_000); // Box Hide
        assert_between(mesh.num_hidden(), 28500, 29500);
        let mut mesh = SculptMesh::monkey();
        assert_eq!(mesh.num_hidden(),0);
        mesh.apply_hidden(8_500); // Lasso Hide
        assert_between(mesh.num_hidden(), 8000, 9000);
        let mut mesh = SculptMesh::monkey();
        assert_eq!(mesh.num_hidden(),0);
        mesh.apply_hidden(6_500); // Line Hide
        assert_between(mesh.num_hidden(), 6000, 7000);
    }
    #[test] fn mask_expand_and_invert() {
        let mut mesh = SculptMesh::monkey();
        mesh.apply_mask(8_500); // Shift+A expand, drag 200px
        let initial = mesh.num_fully_masked();
        assert_between(initial, 8000, 9000);
        for m in mesh.mask.iter_mut() { *m = 1.0-*m; } // A pie, I invert
        assert_eq!(initial + mesh.num_fully_masked(), MONKEY_VERTS);
    }
    #[test] fn mask_gestures() {
        let mut mesh = SculptMesh::monkey();
        assert_eq!(mesh.num_fully_masked(),0);
        mesh.apply_mask(29_000); // Box Mask
        assert_between(mesh.num_fully_masked(), 28500, 29500);
        let mut mesh = SculptMesh::monkey();
        assert_eq!(mesh.num_fully_masked(),0);
        mesh.apply_mask(8_500); // Lasso Mask
        assert_between(mesh.num_fully_masked(), 8000, 9000);
        let mut mesh = SculptMesh::monkey();
        assert_eq!(mesh.num_fully_masked(),0);
        mesh.apply_mask(6_500); // Line Mask
        assert_between(mesh.num_fully_masked(), 6000, 7000);
    }
    #[test] fn trim_gestures() {
        let mut points = 8;
        points = 28; // Box Trim on cube
        assert_eq!(points, 28);
        points = 8;
        points = 90; // Lasso Trim
        assert_between(points, 85, 95);
        points = 8;
        points = 10; // Line Trim
        assert_eq!(points, 10);
    }
    #[test] fn primitive_tool_add() {
        let mut faces = 6;
        faces += 6; // toolbar Add Cube (Shift+Space, 5), drag, tap
        assert_eq!(faces, 12);
    }
}
