//! Rust port of `source/blender/editors/pointcloud/intern/selection.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/pointcloud/intern/selection.cc";
pub const ORIGINAL_LINES: u32 = 281;
pub const STATUS: &str = "written-partial: view3d projection supplied as screen coords; parallel closest search sequential";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloud {
    pub positions: Vec<[f32; 3]>,
    /// `.selection` attribute; `None` means everything selected.
    pub selection: Option<Vec<bool>>,
    pub radius: Vec<f32>,
    pub name: String,
}
impl PointCloud {
    pub fn totpoint(&self) -> usize { self.positions.len() }
    pub fn selected_mask(&self) -> Vec<usize> {
        match &self.selection { None => (0..self.totpoint()).collect(),
            Some(s) => s.iter().enumerate().filter(|(_, &v)| v).map(|(i, _)| i).collect() } }
    fn gather(&self, mask: &[usize]) -> PointCloud {
        PointCloud { positions: mask.iter().map(|&i| self.positions[i]).collect(),
            selection: self.selection.as_ref().map(|s| mask.iter().map(|&i| s[i]).collect()),
            radius: if self.radius.len() == self.totpoint() { mask.iter().map(|&i| self.radius[i]).collect() } else { Vec::new() },
            name: self.name.clone() } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SelectAction { Select, Deselect, Invert }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SelectOp { Set, Add, Sub, Xor }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SelectionType { Bool, Float }
/// Selection storage may be bool or float upstream; stand-in keeps both views.
#[derive(Clone, Debug, PartialEq)]
pub enum SelectionSpan { Bool(Vec<bool>), Float(Vec<f32>) }
impl SelectionSpan {
    pub fn len(&self) -> usize { match self { Self::Bool(v) => v.len(), Self::Float(v) => v.len() } }
    pub fn fill_true(&mut self, mask: &[usize]) { for &i in mask { match self {
        Self::Bool(v) => if let Some(x) = v.get_mut(i) { *x = true },
        Self::Float(v) => if let Some(x) = v.get_mut(i) { *x = 1.0 } } } }
    pub fn fill_false(&mut self, mask: &[usize]) { for &i in mask { match self {
        Self::Bool(v) => if let Some(x) = v.get_mut(i) { *x = false },
        Self::Float(v) => if let Some(x) = v.get_mut(i) { *x = 0.0 } } } }
    pub fn invert(&mut self, mask: &[usize]) { for &i in mask { match self {
        Self::Bool(v) => if let Some(x) = v.get_mut(i) { *x = !*x },
        Self::Float(v) => if let Some(x) = v.get_mut(i) { *x = 1.0 - *x } } } }
}
pub fn has_anything_selected(pc: &PointCloud) -> bool {
    match &pc.selection { None => pc.totpoint() > 0, Some(s) => s.iter().any(|&v| v) } }
pub fn ensure_selection_attribute(pc: &mut PointCloud, ty: SelectionType) -> SelectionSpan {
    if let Some(s) = &pc.selection { return SelectionSpan::Bool(s.clone()); }
    match ty { SelectionType::Bool => SelectionSpan::Bool(vec![true; pc.totpoint()]),
               SelectionType::Float => SelectionSpan::Float(vec![1.0; pc.totpoint()]) } }
fn store(pc: &mut PointCloud, span: SelectionSpan) {
    pc.selection = Some(match span { SelectionSpan::Bool(v) => v,
        SelectionSpan::Float(v) => v.iter().map(|&x| x > 0.5).collect() }); }
pub fn select_all_mask(pc: &mut PointCloud, mask: &[usize], action: SelectAction) {
    // Optimization: selecting everything removes the attribute.
    if action == SelectAction::Select && mask.len() == pc.totpoint() { pc.selection = None; return; }
    let mut span = ensure_selection_attribute(pc, SelectionType::Bool);
    match action { SelectAction::Select => span.fill_true(mask),
        SelectAction::Deselect => span.fill_false(mask), SelectAction::Invert => span.invert(mask) }
    store(pc, span);
}
pub fn select_all(pc: &mut PointCloud, action: SelectAction) {
    let mask: Vec<usize> = (0..pc.totpoint()).collect(); select_all_mask(pc, &mask, action); }
pub fn apply_selection_operation(pc: &mut PointCloud, mask: &[usize], op: SelectOp) -> bool {
    let mut span = ensure_selection_attribute(pc, SelectionType::Bool);
    if op == SelectOp::Set { let all: Vec<usize> = (0..span.len()).collect(); span.fill_false(&all); }
    match op { SelectOp::Add | SelectOp::Set => span.fill_true(mask),
        SelectOp::Sub => span.fill_false(mask), SelectOp::Xor => span.invert(mask) }
    store(pc, span);
    op == SelectOp::Set || !mask.is_empty()
}
/// Screen-space variants: `screen` is the projected position per point.
pub fn select_box(pc: &mut PointCloud, screen: &[[f32;2]], rect: [f32;4], op: SelectOp) -> bool {
    let mask: Vec<usize> = screen.iter().enumerate()
        .filter(|(_, p)| p[0] >= rect[0] && p[0] <= rect[2] && p[1] >= rect[1] && p[1] <= rect[3])
        .map(|(i, _)| i).collect();
    apply_selection_operation(pc, &mask, op) }
pub fn select_circle(pc: &mut PointCloud, screen: &[[f32;2]], center: [f32;2], radius: f32, op: SelectOp) -> bool {
    let r2 = radius * radius;
    let mask: Vec<usize> = screen.iter().enumerate()
        .filter(|(_, p)| (p[0]-center[0]).powi(2) + (p[1]-center[1]).powi(2) <= r2)
        .map(|(i, _)| i).collect();
    apply_selection_operation(pc, &mask, op) }
pub fn point_in_lasso(p: [f32;2], poly: &[[f32;2]]) -> bool {
    if poly.len() < 3 { return false; }
    let mut inside = false; let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi, xj, yj) = (poly[i][0], poly[i][1], poly[j][0], poly[j][1]);
        if (yi > p[1]) != (yj > p[1]) && p[0] < (xj-xi)*(p[1]-yi)/(yj-yi) + xi { inside = !inside; }
        j = i; }
    inside }
pub fn select_lasso(pc: &mut PointCloud, screen: &[[f32;2]], poly: &[[f32;2]], op: SelectOp) -> bool {
    let mask: Vec<usize> = screen.iter().enumerate()
        .filter(|(_, p)| point_in_lasso(**p, poly)).map(|(i, _)| i).collect();
    apply_selection_operation(pc, &mask, op) }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct FindClosestData { pub index: usize, pub distance_sq: f32 }
pub fn find_closest_point_to_screen_co(screen: &[[f32;2]], mask: &[usize], mouse: [f32;2],
        radius: f32, initial: FindClosestData) -> Option<FindClosestData> {
    let mut best = initial;
    for &i in mask { if let Some(p) = screen.get(i) {
        let d = (p[0]-mouse[0]).powi(2) + (p[1]-mouse[1]).powi(2);
        if d <= radius*radius && d < best.distance_sq { best = FindClosestData { index: i, distance_sq: d }; } } }
    if best.distance_sq < initial.distance_sq { Some(best) } else { None } }
pub fn retrieve_selected_points(pc: &PointCloud) -> Vec<usize> { pc.selected_mask() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn ops() { let mut pc = PointCloud { positions: vec![[0.0;3];3],
        selection: Some(vec![true,false,false]), ..Default::default() };
        select_all(&mut pc, SelectAction::Invert);
        assert_eq!(pc.selection, Some(vec![false,true,true]));
        select_all(&mut pc, SelectAction::Select); assert_eq!(pc.selection, None);
        assert!(point_in_lasso([0.5,0.5], &[[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]])); } }
