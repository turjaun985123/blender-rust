//! Paint utilities: pivot init, texture pixel lookup, stroke operator
//! properties and face/vertex selection operators over index sets.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/paint_utils.cc";
pub const ORIGINAL_LINES: u32 = 708;
pub const STATUS: &str = "written-partial: DNA mesh/curves/GP access, BMesh-style adjacency, RNA property registration";
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub undo: bool }
const fn op(idname: &'static str, name: &'static str, description: &'static str) -> OperatorDef {
    OperatorDef { idname, name, description, register: true, undo: true }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("PAINT_OT_face_select_linked", "Select Linked", "Select linked faces"),
    op("PAINT_OT_face_select_linked_pick", "Select Linked Pick", "Select linked faces under the cursor"),
    op("PAINT_OT_face_select_all", "(De)select All", "Change selection for all faces"),
    op("PAINT_OT_face_select_more", "Select More", "Select Faces connected to existing selection"),
    op("PAINT_OT_face_select_less", "Select Less", "Deselect Faces connected to existing selection"),
    op("PAINT_OT_face_select_loop", "Select Loop", "Select face loop under the cursor"),
    op("PAINT_OT_vert_select_loop", "Select Loop", "Select vertex loop under the cursor"),
    op("PAINT_OT_vert_select_all", "(De)select All", "Change selection for all vertices"),
    op("PAINT_OT_vert_select_ungrouped", "Select Ungrouped", "Select vertices without a group"),
    op("PAINT_OT_vert_select_linked", "Select Linked Vertices", "Select linked vertices"),
    op("PAINT_OT_vert_select_linked_pick", "Select Linked Vertices Pick", "Select linked vertices under the cursor"),
    op("PAINT_OT_vert_select_more", "Select More", "Select Vertices connected to existing selection"),
    op("PAINT_OT_vert_select_less", "Select Less", "Deselect Vertices connected to existing selection"),
    op("PAINT_OT_face_select_hide", "Face Select Hide", "Hide selected faces"),
    op("PAINT_OT_vert_select_hide", "Vertex Select Hide", "Hide selected vertices"),
    op("PAINT_OT_face_vert_reveal", "Reveal Faces/Vertices", "Reveal hidden faces and vertices"),
];
/// Common stroke operator properties (name, kind) as registered upstream.
pub const STROKE_OPERATOR_PROPERTIES: &[(&str, &str)] = &[
    ("stroke", "collection"), ("mode", "enum"), ("pen_flip", "boolean"),
];

fn centroid(points: &[[f32; 3]]) -> [f32; 3] {
    if points.is_empty() { return [0.0; 3]; }
    let mut sum = [0.0f32; 3];
    for p in points { for i in 0..3 { sum[i] += p[i]; } }
    let n = points.len() as f32;
    [sum[0]/n, sum[1]/n, sum[2]/n]
}
pub fn paint_init_pivot_mesh(vertices: &[[f32; 3]]) -> [f32; 3] { centroid(vertices) }
pub fn paint_init_pivot_curves(points: &[[f32; 3]]) -> [f32; 3] { centroid(points) }
pub fn paint_init_pivot_grease_pencil(points: &[[f32; 3]], _frame: i32) -> [f32; 3] { centroid(points) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PivotObjectKind { Mesh, Curves, GreasePencil, Other }
pub fn paint_init_pivot(kind: PivotObjectKind, points: &[[f32; 3]], frame: i32) -> [f32; 3] {
    match kind {
        PivotObjectKind::Mesh => paint_init_pivot_mesh(points),
        PivotObjectKind::Curves => paint_init_pivot_curves(points),
        PivotObjectKind::GreasePencil => paint_init_pivot_grease_pencil(points, frame),
        PivotObjectKind::Other => [0.0; 3],
    }
}
/// Object-space radius from pixel radius and view scale.
pub fn paint_calc_object_space_radius(pixel_radius: f32, view_scale: f32, object_scale: f32) -> f32 {
    if view_scale == 0.0 || object_scale == 0.0 { return 0.0; }
    (pixel_radius / view_scale / object_scale).abs()
}
pub fn paint_get_tex_pixel(pixels: &[[f32; 4]], width: usize, height: usize,
                           uv: [f32; 2]) -> Option<[f32; 4]> {
    if width == 0 || height == 0 || pixels.len() < width * height { return None; }
    let x = (uv[0].rem_euclid(1.0) * width as f32) as usize;
    let y = (uv[1].rem_euclid(1.0) * height as f32) as usize;
    pixels.get(y.min(height-1) * width + x.min(width-1)).copied()
}

/// Selection state over faces or vertices with adjacency lists.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectState {
    pub selected: BTreeSet<usize>, pub hidden: BTreeSet<usize>, pub count: usize,
}
impl SelectState {
    pub fn new(count: usize) -> Self { Self { count, ..Default::default() } }
    pub fn select_all(&mut self, action: SelectAction) -> OpStatus {
        match action {
            SelectAction::Select => { self.selected = (0..self.count)
                .filter(|i| !self.hidden.contains(i)).collect(); }
            SelectAction::Deselect => self.selected.clear(),
            SelectAction::Invert => {
                self.selected = (0..self.count)
                    .filter(|i| !self.hidden.contains(i) && !self.selected.contains(i)).collect();
            }
            SelectAction::Toggle => {
                if self.selected.len() == self.count - self.hidden.len() { self.selected.clear(); }
                else { return self.select_all(SelectAction::Select); }
            }
        }
        OpStatus::Finished
    }
    pub fn select_more(&mut self, adjacency: &[Vec<usize>]) -> OpStatus {
        let mut add = BTreeSet::new();
        for &i in &self.selected {
            if let Some(n) = adjacency.get(i) {
                for &j in n { if !self.hidden.contains(&j) { add.insert(j); } }
            }
        }
        self.selected.extend(add); OpStatus::Finished
    }
    pub fn select_less(&mut self, adjacency: &[Vec<usize>]) -> OpStatus {
        let border: Vec<usize> = self.selected.iter().copied().filter(|&i| {
            adjacency.get(i).map_or(false, |n| n.iter().any(|j| !self.selected.contains(j)))
        }).collect();
        for i in border { self.selected.remove(&i); }
        OpStatus::Finished
    }
    /// Flood-fill connected component containing `seed` (linked select).
    pub fn select_linked(&mut self, adjacency: &[Vec<usize>], seed: usize, extend: bool) -> OpStatus {
        if seed >= self.count || self.hidden.contains(&seed) { return OpStatus::Cancelled; }
        if !extend { self.selected.clear(); }
        let mut stack = vec![seed];
        while let Some(i) = stack.pop() {
            if self.hidden.contains(&i) || !self.selected.insert(i) { continue; }
            if let Some(n) = adjacency.get(i) { stack.extend(n.iter().copied()); }
        }
        OpStatus::Finished
    }
    pub fn select_loop(&mut self, loop_indices: &[usize], extend: bool) -> OpStatus {
        if loop_indices.is_empty() { return OpStatus::Cancelled; }
        if !extend { self.selected.clear(); }
        for &i in loop_indices { if i < self.count && !self.hidden.contains(&i) { self.selected.insert(i); } }
        OpStatus::Finished
    }
    pub fn select_ungrouped(&mut self, grouped: &BTreeSet<usize>) -> OpStatus {
        self.selected = (0..self.count)
            .filter(|i| !grouped.contains(i) && !self.hidden.contains(i)).collect();
        OpStatus::Finished
    }
    pub fn select_hide(&mut self, invert: bool) -> OpStatus {
        let targets: Vec<usize> = if invert {
            (0..self.count).filter(|i| !self.selected.contains(i)).collect()
        } else { self.selected.iter().copied().collect() };
        for i in targets { self.hidden.insert(i); self.selected.remove(&i); }
        OpStatus::Finished
    }
    pub fn reveal(&mut self) -> OpStatus { self.hidden.clear(); OpStatus::Finished }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAction { Select, Deselect, Invert, Toggle }
pub fn face_vert_reveal_poll(has_object: bool, paint_mode: bool) -> bool { has_object && paint_mode }
#[cfg(test)]
mod tests {
    use super::*;
    fn adj() -> Vec<Vec<usize>> { vec![vec![1], vec![0,2], vec![1,3], vec![2], vec![]] }
    #[test] fn linked_more_less() {
        let mut s = SelectState::new(5);
        s.select_linked(&adj(), 0, false);
        assert_eq!(s.selected.len(), 4);
        s.select_less(&adj());
        assert_eq!(s.selected, BTreeSet::from([0,1,2]));
        let mut t = SelectState::new(5); t.selected.insert(0);
        t.select_more(&adj());
        assert_eq!(t.selected, BTreeSet::from([0,1]));
    }
    #[test] fn hide_reveal_all() {
        let mut s = SelectState::new(3);
        s.select_all(SelectAction::Select); assert_eq!(s.selected.len(), 3);
        s.select_hide(false); assert_eq!(s.hidden.len(), 3); assert!(s.selected.is_empty());
        s.reveal(); assert!(s.hidden.is_empty());
        assert_eq!(OPERATORS.len(), 16);
    }
    #[test] fn pivot_and_pixel() {
        assert_eq!(paint_init_pivot_mesh(&[[0.0,0.0,0.0],[2.0,2.0,2.0]]), [1.0,1.0,1.0]);
        assert_eq!(paint_get_tex_pixel(&[[1.0,0.0,0.0,1.0]], 1, 1, [0.5,0.5]),
            Some([1.0,0.0,0.0,1.0]));
        assert_eq!(paint_calc_object_space_radius(100.0, 10.0, 2.0), 5.0);
    }
}
