//! Curves pen tool: closest-element picking (point/handle/edge with
//! priority factors), extrude/insert/add/close, handle dragging with
//! modal modifiers, operator + modal keymap definitions.
//! Screen projection inputs arrive precomputed per point/handle.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_pen.cc";
pub const ORIGINAL_LINES: u32 = 1556;
pub const STATUS: &str =
    "written-partial: view3d projection, drawing/status text and evaluated deformation recorded as inputs/actions";

pub const SELECTION_DISTANCE_FACTOR: f32 = 0.3;
pub const SELECTION_DISTANCE_FACTOR_EDGE: f32 = 0.2;
pub const DEFAULT_HANDLE_PX_DISTANCE: f32 = 16.0;
pub const CURVE_HANDLE_TYPES_NUM: usize = 4;
pub const SELECTION_EDGE_PRIORITY_FACTOR: f32 = 0.1;
pub const SELECTION_POINT_OVERWRITE_EDGE_DISTANCE_FACTOR: f32 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Vector, Aligned, Auto }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementMode { None, Point, HandleLeft, HandleRight, Edge }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClosestElement {
    pub element_mode: ElementMode,
    pub curve_index: usize,
    pub point_index: usize,
    pub distance_squared: f32,
}
impl Default for ClosestElement {
    fn default() -> Self {
        Self { element_mode: ElementMode::None, curve_index: 0, point_index: 0,
               distance_squared: f32::INFINITY }
    }
}
impl ClosestElement {
    /// Priority rules: edges are deprioritized; a point inside 70% of
    /// the threshold overwrites an edge outright (and vice versa).
    pub fn is_closer(&self, new_distance_squared: f32, new_mode: ElementMode,
                     threshold_distance: f32) -> bool {
        let threshold_sq = threshold_distance * threshold_distance;
        if new_distance_squared > threshold_sq { return false; }
        if self.element_mode == ElementMode::None { return true; }
        let overwrite_sq = threshold_sq
            * SELECTION_POINT_OVERWRITE_EDGE_DISTANCE_FACTOR
            * SELECTION_POINT_OVERWRITE_EDGE_DISTANCE_FACTOR;
        let (mut old_priority, mut new_priority) = (1.0f32, 1.0f32);
        if self.element_mode == ElementMode::Edge {
            if new_mode != ElementMode::Edge {
                old_priority = SELECTION_EDGE_PRIORITY_FACTOR;
                if new_distance_squared < overwrite_sq { return true; }
            }
        } else if new_mode == ElementMode::Edge {
            new_priority = SELECTION_EDGE_PRIORITY_FACTOR;
            if self.distance_squared < overwrite_sq { return false; }
        }
        new_distance_squared * old_priority < self.distance_squared * new_priority
    }
    fn consider(&mut self, dist_sq: f32, mode: ElementMode, curve: usize,
                point: usize, threshold: f32) {
        if self.is_closer(dist_sq, mode, threshold) {
            *self = ClosestElement { element_mode: mode, curve_index: curve,
                                     point_index: point, distance_squared: dist_sq };
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PenCurves {
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub handle_left: Vec<[f32; 3]>,
    pub handle_right: Vec<[f32; 3]>,
    pub handle_types: Vec<(HandleType, HandleType)>,
    pub cyclic: Vec<bool>,
    pub point_selection: Vec<bool>,
    pub radius: Vec<f32>,
}
impl Default for PenCurves {
    fn default() -> Self {
        Self { offsets: vec![0], positions: Vec::new(), handle_left: Vec::new(),
               handle_right: Vec::new(), handle_types: Vec::new(),
               cyclic: Vec::new(), point_selection: Vec::new(), radius: Vec::new() }
    }
}
impl PenCurves {
    pub fn curves_num(&self) -> usize { self.cyclic.len() }
    pub fn points_num(&self) -> usize { self.positions.len() }
    pub fn curve_range(&self, c: usize) -> (usize, usize) {
        (self.offsets[c] as usize, self.offsets[c + 1] as usize)
    }
    pub fn add_point_to_curve(&mut self, curve: usize, pos: [f32; 3]) -> usize {
        let (_, e) = self.curve_range(curve);
        self.positions.insert(e, pos);
        self.handle_left.insert(e, pos);
        self.handle_right.insert(e, pos);
        self.handle_types.insert(e, (HandleType::Vector, HandleType::Vector));
        self.point_selection.insert(e, true);
        self.radius.insert(e, 0.01);
        for o in &mut self.offsets[curve + 1..] { *o += 1; }
        e
    }
    pub fn add_curve(&mut self, points: &[[f32; 3]], cyclic: bool) {
        for p in points {
            self.positions.push(*p);
            self.handle_left.push(*p);
            self.handle_right.push(*p);
            self.handle_types.push((HandleType::Vector, HandleType::Vector));
            self.point_selection.push(false);
            self.radius.push(0.01);
        }
        self.offsets.push(self.positions.len() as i32);
        self.cyclic.push(cyclic);
    }
}
fn dist_sq2(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}
pub fn line_segment_closest_point(pos1: [f32; 2], pos2: [f32; 2], mouse: [f32; 2]) -> [f32; 2] {
    let ab = [pos2[0] - pos1[0], pos2[1] - pos1[1]];
    let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if len_sq > 0.0 {
        (((mouse[0] - pos1[0]) * ab[0] + (mouse[1] - pos1[1]) * ab[1]) / len_sq).clamp(0.0, 1.0)
    } else { 0.0 };
    [pos1[0] + t * ab[0], pos1[1] + t * ab[1]]
}
/// Screen-space positions for points and both handles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScreenPositions {
    pub points: Vec<[f32; 2]>,
    pub handle_left: Vec<[f32; 2]>,
    pub handle_right: Vec<[f32; 2]>,
}
pub fn pen_find_closest_point(
    curves: &PenCurves, screen: &ScreenPositions, mouse: [f32; 2],
    threshold: f32, closest: &mut ClosestElement,
) {
    for c in 0..curves.curves_num() {
        let (s, e) = curves.curve_range(c);
        for p in s..e {
            closest.consider(dist_sq2(screen.points[p], mouse),
                             ElementMode::Point, c, p, threshold);
        }
    }
}
pub fn pen_find_closest_handle(
    curves: &PenCurves, screen: &ScreenPositions, mouse: [f32; 2],
    threshold: f32, closest: &mut ClosestElement,
) {
    for c in 0..curves.curves_num() {
        let (s, e) = curves.curve_range(c);
        for p in s..e {
            closest.consider(dist_sq2(screen.handle_left[p], mouse),
                             ElementMode::HandleLeft, c, p, threshold);
            closest.consider(dist_sq2(screen.handle_right[p], mouse),
                             ElementMode::HandleRight, c, p, threshold);
        }
    }
}
pub fn pen_find_closest_edge_point(
    curves: &PenCurves, screen: &ScreenPositions, mouse: [f32; 2],
    threshold: f32, closest: &mut ClosestElement,
) {
    for c in 0..curves.curves_num() {
        let (s, e) = curves.curve_range(c);
        let n = e - s;
        if n < 2 { continue; }
        let segs = if curves.cyclic[c] { n } else { n - 1 };
        for k in 0..segs {
            let a = screen.points[s + k % n];
            let b = screen.points[s + (k + 1) % n];
            let closest_pt = line_segment_closest_point(a, b, mouse);
            closest.consider(dist_sq2(closest_pt, mouse), ElementMode::Edge,
                             c, s + k % n, threshold);
        }
    }
}
pub fn find_closest_element(
    curves: &PenCurves, screen: &ScreenPositions, mouse: [f32; 2],
    select_distance_px: f32,
) -> ClosestElement {
    let mut closest = ClosestElement::default();
    let threshold = select_distance_px * SELECTION_DISTANCE_FACTOR;
    pen_find_closest_point(curves, screen, mouse, threshold, &mut closest);
    pen_find_closest_handle(curves, screen, mouse, threshold, &mut closest);
    pen_find_closest_edge_point(
        curves, screen, mouse,
        select_distance_px * SELECTION_DISTANCE_FACTOR_EDGE, &mut closest);
    closest
}
/// Snap a 2D direction to multiples of 45 degrees, keeping length.
pub fn snap_8_angles(p: [f32; 2]) -> [f32; 2] {
    let len = (p[0] * p[0] + p[1] * p[1]).sqrt();
    if len == 0.0 { return p; }
    let step = std::f32::consts::FRAC_PI_4;
    let angle = (p[1].atan2(p[0]) / step).round() * step;
    [len * angle.cos(), len * angle.sin()]
}
/// Move both points of a segment (and their handles) by delta.
pub fn move_segment(curves: &mut PenCurves, curve: usize, point: usize, delta: [f32; 3]) {
    let (s, e) = curves.curve_range(curve);
    let n = e - s;
    if n == 0 { return; }
    let i = point - s;
    let j = if curves.cyclic[curve] { (i + 1) % n } else { (i + 1).min(n - 1) };
    for idx in [s + i, s + j] {
        for a in 0..3 {
            curves.positions[idx][a] += delta[a];
            curves.handle_left[idx][a] += delta[a];
            curves.handle_right[idx][a] += delta[a];
        }
    }
}
/// Drag one handle; aligned handles mirror the opposite handle.
pub fn move_handles_in_curve(
    curves: &mut PenCurves, point: usize, left: bool, new_pos: [f32; 3],
) -> bool {
    if point >= curves.points_num() { return false; }
    let center = curves.positions[point];
    if left {
        curves.handle_left[point] = new_pos;
        if curves.handle_types[point].0 == HandleType::Aligned {
            curves.handle_right[point] =
                [2.0 * center[0] - new_pos[0], 2.0 * center[1] - new_pos[1],
                 2.0 * center[2] - new_pos[2]];
        }
    } else {
        curves.handle_right[point] = new_pos;
        if curves.handle_types[point].1 == HandleType::Aligned {
            curves.handle_left[point] =
                [2.0 * center[0] - new_pos[0], 2.0 * center[1] - new_pos[1],
                 2.0 * center[2] - new_pos[2]];
        }
    }
    true
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenProperties {
    pub extrude_point: bool,
    pub extrude_handle: HandleType,
    pub delete_point: bool,
    pub insert_point: bool,
    pub move_segment: bool,
    pub select_point: bool,
    pub move_point: bool,
    pub cycle_handle_type: bool,
    pub size: f32,
}
impl Default for PenProperties {
    fn default() -> Self {
        Self { extrude_point: false, extrude_handle: HandleType::Vector,
               delete_point: false, insert_point: false, move_segment: false,
               select_point: false, move_point: false, cycle_handle_type: false,
               size: 0.01 }
    }
}
/// Extrude from the last selected end point of each selected curve.
pub fn extrude_curves(
    curves: &mut PenCurves, new_pos: [f32; 3], props: &PenProperties,
) -> Option<usize> {
    let mut added = None;
    for c in 0..curves.curves_num() {
        let (s, e) = curves.curve_range(c);
        if e > s && curves.point_selection[e - 1] && !curves.cyclic[c] {
            let idx = curves.add_point_to_curve(c, new_pos);
            curves.radius[idx] = props.size;
            curves.handle_types[idx] = (props.extrude_handle, props.extrude_handle);
            added = Some(idx);
            break;
        }
    }
    added
}
/// Insert a point into the segment starting at `point`, at the
/// position closest to the cursor (caller supplies layer position).
pub fn insert_point_to_curve(
    curves: &mut PenCurves, curve: usize, point: usize, pos: [f32; 3],
) -> usize {
    let (s, e) = curves.curve_range(curve);
    let insert_at = (point + 1).min(e).max(s);
    curves.positions.insert(insert_at, pos);
    curves.handle_left.insert(insert_at, pos);
    curves.handle_right.insert(insert_at, pos);
    curves.handle_types.insert(insert_at, (HandleType::Vector, HandleType::Vector));
    curves.point_selection.insert(insert_at, true);
    curves.radius.insert(insert_at, 0.01);
    for o in &mut curves.offsets[curve + 1..] { *o += 1; }
    insert_at
}
pub fn add_single_point_and_curve(
    curves: &mut PenCurves, pos: [f32; 3], props: &PenProperties,
) -> usize {
    curves.add_curve(&[pos], false);
    let idx = curves.points_num() - 1;
    curves.radius[idx] = props.size;
    curves.point_selection[idx] = true;
    idx
}
/// Clicking the first point of an open curve closes and selects it.
pub fn close_curve_and_select(curves: &mut PenCurves, closest: &ClosestElement) -> bool {
    if closest.element_mode != ElementMode::Point { return false; }
    let (s, e) = curves.curve_range(closest.curve_index);
    if closest.point_index != s || e - s < 3 || curves.cyclic[closest.curve_index] {
        return false;
    }
    curves.cyclic[closest.curve_index] = true;
    for p in s..e { curves.point_selection[p] = true; }
    true
}
pub fn calculate_center_of_mass(curves: &PenCurves, ends_only: bool) -> Option<[f32; 3]> {
    let mut sum = [0.0f32; 3];
    let mut count = 0usize;
    for c in 0..curves.curves_num() {
        let (s, e) = curves.curve_range(c);
        let indices: Vec<usize> = if ends_only && e > s {
            vec![s, e - 1]
        } else { (s..e).collect() };
        for p in indices {
            if curves.point_selection.get(p).copied().unwrap_or(false) {
                for a in 0..3 { sum[a] += curves.positions[p][a]; }
                count += 1;
            }
        }
    }
    if count == 0 { None }
    else { Some([sum[0] / count as f32, sum[1] / count as f32, sum[2] / count as f32]) }
}
pub fn cycle_handle_type(curves: &mut PenCurves, point: usize) {
    if point >= curves.points_num() { return; }
    let next = |t: HandleType| match t {
        HandleType::Free => HandleType::Vector,
        HandleType::Vector => HandleType::Aligned,
        HandleType::Aligned => HandleType::Auto,
        HandleType::Auto => HandleType::Free,
    };
    let (l, r) = curves.handle_types[point];
    curves.handle_types[point] = (next(l), next(r));
}
pub fn retrieve_visible_bezier_handle_points(curves: &PenCurves) -> Vec<usize> {
    (0..curves.points_num())
        .filter(|&p| curves.point_selection.get(p).copied().unwrap_or(false))
        .collect()
}
// ---- modal operation ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenModal { MoveHandle = 0, MoveEntire = 1, SnapAngle = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalResult { Running, Finished, Cancelled }
#[derive(Clone, Debug, PartialEq)]
pub struct PenToolOperation {
    pub props: PenProperties,
    pub closest: ClosestElement,
    pub dragging: bool,
    pub modal: Option<PenModal>,
    pub last_mouse: [f32; 2],
}
impl PenToolOperation {
    pub fn new(props: PenProperties) -> Self {
        Self { props, closest: ClosestElement::default(), dragging: false,
               modal: None, last_mouse: [0.0, 0.0] }
    }
    /// Invoke decision: what a click does given properties + closest.
    pub fn invoke_action(&self) -> &'static str {
        if self.props.delete_point { "delete_point" }
        else if self.props.cycle_handle_type { "cycle_handle_type" }
        else if self.props.insert_point && self.closest.element_mode == ElementMode::Edge {
            "insert_point"
        } else if self.closest.element_mode == ElementMode::Point
            && self.props.extrude_point { "extrude_or_close" }
        else if self.props.move_segment && self.closest.element_mode == ElementMode::Edge {
            "move_segment"
        } else if self.closest.element_mode != ElementMode::None { "select_or_move" }
        else if self.props.extrude_point { "extrude" }
        else { "add_single_point" }
    }
    pub fn modal_event(&mut self, event: &str) -> ModalResult {
        match event {
            "release" => { self.dragging = false; ModalResult::Finished }
            "cancel" => { self.dragging = false; ModalResult::Cancelled }
            "move_handle" => { self.modal = Some(PenModal::MoveHandle); ModalResult::Running }
            "move_entire" => { self.modal = Some(PenModal::MoveEntire); ModalResult::Running }
            "snap_angle" => { self.modal = Some(PenModal::SnapAngle); ModalResult::Running }
            _ => ModalResult::Running,
        }
    }
}
pub fn pen_status_indicators(op: &PenToolOperation) -> Vec<&'static str> {
    let mut out = vec!["LMB: add/move point"];
    if op.dragging {
        out.push("Move Handle");
        out.push("Move Entire Point");
        out.push("Snap Angle");
    }
    out
}
// ---- operator / keymap definitions ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32,
}
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub fn curves_ot_pen() -> OperatorType {
    OperatorType { name: "Curves Pen", idname: "CURVES_OT_pen",
                   description: "Construct and edit Bézier curves", flag: OPTYPE_UNDO }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropertyDef {
    pub identifier: &'static str, pub label: &'static str,
    pub description: &'static str, pub kind: &'static str,
}
pub const PEN_PROPERTIES: [PropertyDef; 9] = [
    PropertyDef { identifier: "extrude_point", label: "Extrude Point",
        description: "Add a point connected to the last selected point", kind: "bool" },
    PropertyDef { identifier: "extrude_handle", label: "Extrude Handle Type",
        description: "Type of the extruded handle", kind: "enum:AUTO,VECTOR" },
    PropertyDef { identifier: "delete_point", label: "Delete Point",
        description: "Delete an existing point", kind: "bool" },
    PropertyDef { identifier: "insert_point", label: "Insert Point",
        description: "Insert Point into a curve segment", kind: "bool" },
    PropertyDef { identifier: "move_segment", label: "Move Segment",
        description: "Move an existing curve segment", kind: "bool" },
    PropertyDef { identifier: "select_point", label: "Select Point",
        description: "Select a point or its handles", kind: "bool" },
    PropertyDef { identifier: "move_point", label: "Move Point",
        description: "Move a point or its handles", kind: "bool" },
    PropertyDef { identifier: "cycle_handle_type", label: "Cycle Handle Type",
        description: "Cycle between all four handle types", kind: "bool" },
    PropertyDef { identifier: "size", label: "Size",
        description: "Diameter of new points", kind: "float:0.01" },
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModalKeymapItem {
    pub value: i32, pub identifier: &'static str,
    pub name: &'static str, pub description: &'static str,
}
pub const MODAL_KEYMAP_NAME: &str = "Pen Tool Modal Map";
pub const MODAL_ITEMS: [ModalKeymapItem; 3] = [
    ModalKeymapItem { value: 0, identifier: "MOVE_HANDLE", name: "Move Current Handle",
        description: "Move the current handle of the control point freely" },
    ModalKeymapItem { value: 1, identifier: "MOVE_ENTIRE", name: "Move Entire Point",
        description: "Move the entire point using its handles" },
    ModalKeymapItem { value: 2, identifier: "SNAP_ANGLE", name: "Snap Angle",
        description: "Snap the handle angle to 45 degrees" },
];
pub fn ed_operatortypes_curves_pen() -> [&'static str; 1] { ["CURVES_OT_pen"] }
#[cfg(test)]
mod tests {
    use super::*;
    fn curves_and_screen() -> (PenCurves, ScreenPositions) {
        let mut curves = PenCurves::default();
        curves.add_curve(&[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], false);
        let screen = ScreenPositions {
            points: vec![[0.0, 0.0], [100.0, 0.0]],
            handle_left: vec![[-20.0, 0.0], [80.0, 0.0]],
            handle_right: vec![[20.0, 0.0], [120.0, 0.0]],
        };
        (curves, screen)
    }
    #[test]
    fn point_overwrites_edge() {
        let (curves, screen) = curves_and_screen();
        let closest = find_closest_element(&curves, &screen, [2.0, 1.0], 100.0);
        assert_eq!(closest.element_mode, ElementMode::Point);
    }
    #[test]
    fn edge_found_mid_segment() {
        let (curves, screen) = curves_and_screen();
        let closest = find_closest_element(&curves, &screen, [50.0, 3.0], 100.0);
        assert_eq!(closest.element_mode, ElementMode::Edge);
    }
    #[test]
    fn snap_45() {
        let snapped = snap_8_angles([1.0, 0.2]);
        assert!(snapped[1].abs() < 1e-6);
    }
    #[test]
    fn extrude_and_close() {
        let mut curves = PenCurves::default();
        curves.add_curve(&[[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]], false);
        curves.point_selection[2] = true;
        let props = PenProperties::default();
        assert!(extrude_curves(&mut curves, [0.0, 1.0, 0.0], &props).is_some());
        let closest = ClosestElement { element_mode: ElementMode::Point,
            curve_index: 0, point_index: 0, distance_squared: 0.0 };
        assert!(close_curve_and_select(&mut curves, &closest));
        assert!(curves.cyclic[0]);
    }
    #[test]
    fn aligned_handle_mirrors() {
        let mut curves = PenCurves::default();
        curves.add_curve(&[[1.0, 1.0, 0.0]], false);
        curves.handle_types[0] = (HandleType::Aligned, HandleType::Aligned);
        move_handles_in_curve(&mut curves, 0, true, [0.0, 1.0, 0.0]);
        assert_eq!(curves.handle_right[0], [2.0, 1.0, 0.0]);
    }
}
