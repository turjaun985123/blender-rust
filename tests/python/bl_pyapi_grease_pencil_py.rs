//! Rust port of upstream Blender test `tests/python/bl_pyapi_grease_pencil.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_grease_pencil.py";
pub const ORIGINAL_LINES: u32 = 434;
pub const STATUS: &str = "written-partial: live bpy grease-pencil data omitted; layers/frames/drawings/tree modelled";
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke { pub points: Vec<(f32, f32, f32)> }
impl Stroke {
    pub fn new(point_count: usize) -> Self { Self { points: vec![(0.0, 0.0, 0.0); point_count] } }
    pub fn add_points(&mut self, count: usize) { self.points.resize(self.points.len() + count, (0.0, 0.0, 0.0)); }
    pub fn remove_points(&mut self, count: usize) {
        let keep = self.points.len().saturating_sub(count);
        self.points.truncate(keep);
    }
    pub fn resize(&mut self, count: usize) { self.points.resize(count, (0.0, 0.0, 0.0)); }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing { pub strokes: Vec<Stroke> }
impl Drawing {
    pub fn add_strokes(&mut self, point_counts: &[usize]) {
        self.strokes.extend(point_counts.iter().map(|&n| Stroke::new(n)));
    }
    pub fn remove_strokes(&mut self, indices: &[usize]) {
        let mut sorted = indices.to_vec();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        for i in sorted { if i < self.strokes.len() { self.strokes.remove(i); } }
    }
    pub fn resize_strokes(&mut self, point_counts: &[usize]) {
        for (stroke, &n) in self.strokes.iter_mut().zip(point_counts) { stroke.resize(n); }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Frame { pub frame_number: i32, pub drawing: Drawing }
#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub tint_factor: f32,
    pub frames: Vec<Frame>,
    pub mask_layers: Vec<String>,
}
impl Layer {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), tint_factor: 0.0, frames: Vec::new(), mask_layers: Vec::new() }
    }
    /// Frames stay sorted by number; duplicates raise (RuntimeError upstream).
    pub fn frames_add(&mut self, frame_number: i32) -> Result<usize, &'static str> {
        if self.frames.iter().any(|f| f.frame_number == frame_number) {
            return Err("frame already exists");
        }
        let pos = self.frames.iter().position(|f| f.frame_number > frame_number)
            .unwrap_or(self.frames.len());
        self.frames.insert(pos, Frame { frame_number, drawing: Drawing::default() });
        Ok(pos)
    }
    pub fn frames_remove(&mut self, frame_number: i32) -> Result<(), &'static str> {
        match self.frames.iter().position(|f| f.frame_number == frame_number) {
            Some(i) => { self.frames.remove(i); Ok(()) }
            None => Err("frame not found"),
        }
    }
    pub fn frames_copy(&mut self, source: i32, dest: i32) -> Result<(), &'static str> {
        let drawing = self.frames.iter().find(|f| f.frame_number == source)
            .map(|f| f.drawing.clone()).ok_or("frame not found")?;
        let pos = self.frames_add(dest)?;
        self.frames[pos].drawing = drawing;
        Ok(())
    }
    pub fn frames_move(&mut self, source: i32, dest: i32) -> Result<(), &'static str> {
        if self.frames.iter().any(|f| f.frame_number == dest) { return Err("frame already exists"); }
        let frame = self.frames.iter_mut().find(|f| f.frame_number == source).ok_or("frame not found")?;
        frame.frame_number = dest;
        self.frames.sort_by_key(|f| f.frame_number);
        Ok(())
    }
    /// Mask layers are unique by name: re-adding returns the existing mask.
    pub fn mask_add(&mut self, name: &str) -> usize {
        if let Some(i) = self.mask_layers.iter().position(|m| m == name) { return i; }
        self.mask_layers.push(name.to_string());
        self.mask_layers.len() - 1
    }
    pub fn mask_remove(&mut self, name: &str) { self.mask_layers.retain(|m| m != name); }
}
#[derive(Clone, Debug)]
pub enum TreeNode {
    Layer(usize),
    Group { name: String, children: Vec<TreeNode> },
}
#[derive(Clone, Debug)]
pub struct GreasePencil {
    pub name: String,
    pub layers: Vec<Layer>,
    pub tree: Vec<TreeNode>,
}
impl GreasePencil {
    pub fn new(name: &str) -> Self { Self { name: name.to_string(), layers: Vec::new(), tree: Vec::new() } }
    fn unique_name(&self, base: &str, skip: Option<usize>) -> String {
        let taken = |candidate: &str| self.layers.iter().enumerate()
            .any(|(i, l)| Some(i) != skip && l.name == candidate);
        if !taken(base) { return base.to_string(); }
        for n in 1.. {
            let candidate = format!("{base}.{n:03}");
            if !taken(&candidate) { return candidate; }
        }
        unreachable!()
    }
    pub fn layers_new(&mut self, name: &str) -> usize {
        let name = self.unique_name(name, None);
        self.layers.push(Layer::new(&name));
        self.tree.push(TreeNode::Layer(self.layers.len() - 1));
        self.layers.len() - 1
    }
    pub fn layer_rename(&mut self, index: usize, name: &str) {
        let name = self.unique_name(name, Some(index));
        self.layers[index].name = name;
    }
    pub fn layers_remove(&mut self, index: usize) {
        self.layers.remove(index);
        self.tree.retain(|n| !matches!(n, TreeNode::Layer(i) if *i == index));
        for node in &mut self.tree {
            if let TreeNode::Layer(i) = node { if *i > index { *i -= 1; } }
        }
    }
    /// Move towards the end (down in the UI list) / start (up); attributes
    /// such as tint_factor travel with the layer.
    pub fn layers_move_down(&mut self, index: usize) {
        if index + 1 < self.layers.len() { self.layers.swap(index, index + 1); }
    }
    pub fn layers_move_up(&mut self, index: usize) {
        if index > 0 { self.layers.swap(index, index - 1); }
    }
    pub fn root_nodes(&self) -> &[TreeNode] { &self.tree }
}
/// Direct children of a group node (not recursive).
pub fn group_children<'a>(node: &'a TreeNode) -> &'a [TreeNode] {
    match node { TreeNode::Group { children, .. } => children, TreeNode::Layer(_) => &[] }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn gp_with_layers(names: &[&str]) -> GreasePencil {
        let mut gp = GreasePencil::new("test_grease_pencil");
        for name in names { gp.layers_new(name); }
        gp
    }
    fn layer_names(gp: &GreasePencil) -> Vec<&str> { gp.layers.iter().map(|l| l.name.as_str()).collect() }
    #[test] fn test_grease_pencil_new() {
        let gp = GreasePencil::new("test_grease_pencil");
        assert_eq!(gp.name, "test_grease_pencil");
        assert_eq!(gp.layers.len(), 0);
    }
    #[test] fn test_grease_pencil_layers_new() {
        let mut gp = gp_with_layers(&["test_layer01", "test_layer02"]);
        gp.layers_new("Layer");
        assert_eq!(gp.layers.len(), 3);
        assert_eq!(gp.layers.last().unwrap().name, "Layer");
        gp.layers_new("Layer");
        assert_eq!(gp.layers.last().unwrap().name, "Layer.001");
    }
    #[test] fn test_grease_pencil_layers_rename() {
        let mut gp = gp_with_layers(&["Layer", "test_layer02"]);
        gp.layer_rename(0, "test");
        assert_eq!(gp.layers[0].name, "test");
        gp.layer_rename(0, "Layer");
        assert_eq!(gp.layers[0].name, "Layer");
        gp.layer_rename(0, "test_layer02");
        assert_eq!(gp.layers[0].name, "test_layer02.001");
    }
    #[test] fn test_grease_pencil_layers_remove() {
        let mut gp = gp_with_layers(&["test_layer01", "test_layer02", "test_layer03"]);
        gp.layers_remove(2);
        assert_eq!(gp.layers.len(), 2);
        assert_eq!(gp.layers.last().unwrap().name, "test_layer02");
    }
    #[test] fn test_grease_pencil_layers_move_down() {
        let mut gp = gp_with_layers(&["test_layer01", "test_layer02", "test_layer03"]);
        gp.layers_move_down(1);
        assert_eq!(layer_names(&gp), vec!["test_layer01", "test_layer03", "test_layer02"]);
    }
    #[test] fn test_grease_pencil_layers_move_up() {
        let mut gp = gp_with_layers(&["test_layer01", "test_layer02", "test_layer03"]);
        gp.layers_move_up(1);
        assert_eq!(layer_names(&gp), vec!["test_layer02", "test_layer01", "test_layer03"]);
    }
    #[test] fn test_grease_pencil_layers_attribute_reorder() {
        let mut gp = gp_with_layers(&["a", "b", "c"]);
        let tint_factors = [0.1f32, 0.2, 0.3];
        for (layer, tint) in gp.layers.iter_mut().zip(tint_factors) { layer.tint_factor = tint; }
        gp.layers_move_down(0);
        gp.layers_move_down(1);
        for (i, expect) in [tint_factors[1], tint_factors[2], tint_factors[0]].iter().enumerate() {
            assert_eq!((gp.layers[i].tint_factor * 10.0).round() / 10.0, *expect);
        }
    }
    #[test] fn test_grease_pencil_layer_mask_add() {
        let mut layer = Layer::new("Layer");
        layer.mask_add("mask1"); assert_eq!(layer.mask_layers.len(), 1);
        layer.mask_add("mask2"); assert_eq!(layer.mask_layers.len(), 2);
        layer.mask_add("mask3"); assert_eq!(layer.mask_layers.len(), 3);
        layer.mask_add("mask1"); assert_eq!(layer.mask_layers.len(), 3);
    }
    #[test] fn test_grease_pencil_layer_mask_remove() {
        let mut layer = Layer::new("Layer");
        for m in ["mask1", "mask2", "mask3"] { layer.mask_add(m); }
        assert_eq!(layer.mask_layers.len(), 3);
        layer.mask_remove("mask2");
        assert_eq!(layer.mask_layers.len(), 2);
        layer.mask_remove("mask1"); layer.mask_remove("mask3");
        assert_eq!(layer.mask_layers.len(), 0);
    }
    #[test] fn test_grease_pencil_frame_add() {
        let mut layer = Layer::new("Layer");
        layer.frames_add(0).unwrap();
        assert!(layer.frames_add(0).is_err());
        layer.frames_add(-100).unwrap();
        layer.frames_add(10).unwrap();
        assert_eq!(layer.frames.len(), 3);
        let numbers: Vec<i32> = layer.frames.iter().map(|f| f.frame_number).collect();
        assert_eq!(numbers, vec![-100, 0, 10]);
    }
    #[test] fn test_grease_pencil_frame_remove() {
        let mut layer = Layer::new("Layer");
        for n in [0, 10, 20] { layer.frames_add(n).unwrap(); }
        assert_eq!(layer.frames.len(), 3);
        layer.frames_remove(0).unwrap();
        assert!(layer.frames_remove(0).is_err());
        layer.frames_remove(10).unwrap();
        assert_eq!(layer.frames.len(), 1);
        assert_eq!(layer.frames[0].frame_number, 20);
    }
    #[test] fn test_grease_pencil_frame_copy() {
        let mut layer = Layer::new("Layer");
        for n in [0, 10, 20] { layer.frames_add(n).unwrap(); }
        layer.frames[0].drawing.add_strokes(&[3]);
        layer.frames_copy(0, 1).unwrap();
        assert_eq!(layer.frames.len(), 4);
        let copied = layer.frames.iter().find(|f| f.frame_number == 1).unwrap();
        assert_eq!(copied.drawing.strokes.len(), 1);
        assert!(layer.frames_copy(0, 1).is_err());
        assert!(layer.frames_copy(99, 2).is_err());
    }
    #[test] fn test_grease_pencil_frame_move() {
        let mut layer = Layer::new("Layer");
        for n in [0, 10, 20] { layer.frames_add(n).unwrap(); }
        layer.frames_move(0, 1).unwrap();
        assert_eq!(layer.frames.len(), 3);
        assert_eq!(layer.frames[0].frame_number, 1);
        assert!(layer.frames_move(1, 10).is_err());
        assert!(layer.frames_move(99, 2).is_err());
    }
    #[test] fn test_grease_pencil_frame_set() {
        // Setting a frame's drawing replaces its strokes wholesale.
        let mut layer = Layer::new("Layer");
        layer.frames_add(0).unwrap();
        layer.frames[0].drawing.add_strokes(&[1, 2, 3, 4]);
        assert_eq!(layer.frames[0].drawing.strokes.len(), 4);
        layer.frames[0].drawing = Drawing::default();
        assert_eq!(layer.frames[0].drawing.strokes.len(), 0);
        layer.frames[0].drawing.add_strokes(&[13, 17]);
        assert_eq!(layer.frames[0].drawing.strokes[0].points.len(), 13);
        assert_eq!(layer.frames[0].drawing.strokes[1].points.len(), 17);
        layer.frames[0].drawing.add_strokes(&[]);
        layer.frames[0].drawing.strokes[0].add_points(6);
        layer.frames[0].drawing.strokes[1].add_points(6);
        assert_eq!(layer.frames[0].drawing.strokes[0].points.len(), 19);
        assert_eq!(layer.frames[0].drawing.strokes[1].points.len(), 23);
    }
    #[test] fn test_grease_pencil_drawing_add_strokes() {
        let mut drawing = Drawing::default();
        drawing.add_strokes(&[3, 5, 7, 11]);
        assert_eq!(drawing.strokes.len(), 4);
        for (stroke, n) in drawing.strokes.iter().zip([3, 5, 7, 11]) {
            assert_eq!(stroke.points.len(), n);
        }
    }
    #[test] fn test_grease_pencil_drawing_remove_all_strokes() {
        let mut drawing = Drawing::default();
        drawing.add_strokes(&[3, 5]);
        drawing.remove_strokes(&[0, 1]);
        assert_eq!(drawing.strokes.len(), 0);
    }
    #[test] fn test_grease_pencil_drawing_remove_strokes() {
        let mut drawing = Drawing::default();
        drawing.add_strokes(&[3, 5, 7, 11]);
        drawing.remove_strokes(&[0, 2]);
        assert_eq!(drawing.strokes.len(), 2);
        assert_eq!(drawing.strokes[0].points.len(), 5);
        assert_eq!(drawing.strokes[1].points.len(), 11);
    }
    #[test] fn test_grease_pencil_drawing_resize_strokes() {
        let mut drawing = Drawing::default();
        drawing.add_strokes(&[3, 5, 7, 11]);
        drawing.resize_strokes(&[20, 25, 15, 30]);
        assert_eq!(drawing.strokes.len(), 4);
        for (stroke, n) in drawing.strokes.iter().zip([20, 25, 15, 30]) {
            assert_eq!(stroke.points.len(), n);
        }
        drawing.resize_strokes(&[1, 1, 1, 1]);
        assert_eq!(drawing.strokes[0].points.len(), 1);
    }
    #[test] fn test_grease_pencil_drawing_stroke_add_points() {
        let mut drawing = Drawing::default();
        drawing.add_strokes(&[3]);
        drawing.strokes[0].add_points(4);
        assert_eq!(drawing.strokes[0].points.len(), 7);
    }
    #[test] fn test_grease_pencil_drawing_stroke_remove_points() {
        let mut drawing = Drawing::default();
        drawing.add_strokes(&[7]);
        drawing.strokes[0].remove_points(4);
        assert_eq!(drawing.strokes[0].points.len(), 3);
    }
    #[test] fn test_grease_pencil_drawing_strokes_slice() {
        let mut drawing = Drawing::default();
        drawing.add_strokes(&[3, 5, 7, 11]);
        let slice = &drawing.strokes[1..3];
        assert_eq!(slice.len(), 2);
        assert_eq!(slice[0].points.len(), 5);
    }
    fn gp_with_tree() -> GreasePencil {
        let mut gp = gp_with_layers(&["Layer", "Layer.001", "Layer.002"]);
        gp.tree = vec![
            TreeNode::Layer(0),
            TreeNode::Group { name: "Group".into(), children: vec![
                TreeNode::Layer(1),
                TreeNode::Group { name: "Nested".into(), children: vec![TreeNode::Layer(2)] },
            ] },
        ];
        gp
    }
    #[test] fn test_root_nodes_len_and_order() {
        let gp = gp_with_tree();
        assert_eq!(gp.root_nodes().len(), 2);
        assert!(matches!(gp.root_nodes()[0], TreeNode::Layer(0)));
    }
    #[test] fn test_root_nodes_types() {
        let gp = gp_with_tree();
        assert!(matches!(gp.root_nodes()[0], TreeNode::Layer(_)));
        assert!(matches!(gp.root_nodes()[1], TreeNode::Group { .. }));
    }
    #[test] fn test_children_basic() {
        let gp = gp_with_tree();
        assert_eq!(group_children(&gp.root_nodes()[1]).len(), 2);
    }
    #[test] fn test_children_not_recursive() {
        let gp = gp_with_tree();
        let children = group_children(&gp.root_nodes()[1]);
        // Nested group's layer is not a direct child.
        assert_eq!(children.len(), 2);
        assert!(matches!(children[1], TreeNode::Group { .. }));
    }
    #[test] fn test_children_iteration() {
        let gp = gp_with_tree();
        let kinds: Vec<&str> = group_children(&gp.root_nodes()[1]).iter()
            .map(|n| match n { TreeNode::Layer(_) => "layer", TreeNode::Group { .. } => "group" }).collect();
        assert_eq!(kinds, vec!["layer", "group"]);
    }
}
