//! Graph editor keyframe selection operators.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_select.cc";
pub const ORIGINAL_LINES: u32 = 2187;
pub const STATUS: &str = "written-partial: modal box/lasso/circle gizmos, exact bezier-curve intersection and channel flushing omitted; sampled curve test used";

pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const DEPENDS_ON_CURSOR: u32 = 1 << 2;
}
#[derive(Clone, Copy, Debug)]
pub struct PropDef { pub name: &'static str, pub kind: &'static str,
                     pub label: &'static str, pub default: &'static str }
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32, pub poll: &'static str,
    pub props: &'static [PropDef] }
const fn p(n: &'static str, k: &'static str, l: &'static str, d: &'static str) -> PropDef {
    PropDef { name: n, kind: k, label: l, default: d }
}
const HANDLES_CURVES: &[PropDef] = &[
    p("include_handles", "bool", "Include Handles", "true"),
    p("use_curve_selection", "bool", "Select Curves", "true"),
];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Select All", idname: "GRAPH_OT_select_all",
        description: "Toggle selection of all keyframes",
        flag: optype::REGISTER | optype::UNDO,
        poll: "graphop_visible_keyframes_poll",
        props: &[p("action", "enum", "Action", "TOGGLE")] },
    OperatorDef { name: "Box Select", idname: "GRAPH_OT_select_box",
        description: "Select all keyframes within the specified region",
        flag: optype::UNDO, poll: "graphop_visible_keyframes_poll",
        props: &[p("axis_range", "bool", "Axis Range", "false"),
                 p("include_handles", "bool", "Include Handles", "true"),
                 p("tweak", "bool", "Tweak", "false"),
                 p("use_curve_selection", "bool", "Select Curves", "true")] },
    OperatorDef { name: "Lasso Select", idname: "GRAPH_OT_select_lasso",
        description: "Select keyframe points using lasso selection",
        flag: optype::UNDO | optype::DEPENDS_ON_CURSOR,
        poll: "graphop_visible_keyframes_poll", props: HANDLES_CURVES },
    OperatorDef { name: "Circle Select", idname: "GRAPH_OT_select_circle",
        description: "Select keyframe points using circle selection",
        flag: optype::UNDO, poll: "graphop_visible_keyframes_poll",
        props: HANDLES_CURVES },
    OperatorDef { name: "Select All", idname: "GRAPH_OT_select_column",
        description: "Select all keyframes on the specified frame(s)",
        flag: optype::REGISTER | optype::UNDO,
        poll: "graphop_visible_keyframes_poll",
        props: &[p("mode", "enum", "Mode", "KEYS")] },
    OperatorDef { name: "Select Linked", idname: "GRAPH_OT_select_linked",
        description: "Select keyframes occurring in the same F-Curves as selected ones",
        flag: optype::REGISTER | optype::UNDO,
        poll: "graphop_visible_keyframes_poll", props: &[] },
    OperatorDef { name: "Select More", idname: "GRAPH_OT_select_more",
        description: "Select keyframes beside already selected ones",
        flag: optype::REGISTER | optype::UNDO,
        poll: "graphop_visible_keyframes_poll", props: &[] },
    OperatorDef { name: "Select Less", idname: "GRAPH_OT_select_less",
        description: "Deselect keyframes on ends of selection islands",
        flag: optype::REGISTER | optype::UNDO,
        poll: "graphop_visible_keyframes_poll", props: &[] },
    OperatorDef { name: "Select Left/Right", idname: "GRAPH_OT_select_leftright",
        description: "Select keyframes to the left or the right of the current frame",
        flag: optype::REGISTER | optype::UNDO,
        poll: "graphop_visible_keyframes_poll",
        props: &[p("mode", "enum", "Mode", "CHECK"),
                 p("extend", "bool", "Extend Select", "false")] },
    OperatorDef { name: "Select Keyframes", idname: "GRAPH_OT_clickselect",
        description: "Select keyframes by clicking on them",
        flag: optype::UNDO, poll: "graphop_visible_keyframes_poll",
        props: &[p("extend", "bool", "Extend Select", "false"),
                 p("deselect_all", "bool", "Deselect On Nothing", "false"),
                 p("column", "bool", "Column Select", "false"),
                 p("curves", "bool", "Only Curves", "false")] },
    OperatorDef { name: "Select Key / Handles", idname: "GRAPH_OT_select_key_handles",
        description: "Select or deselect keyframes and their handles",
        flag: optype::UNDO | optype::REGISTER,
        poll: "graphop_visible_keyframes_poll",
        props: &[p("left_handle_action", "enum", "Left Handle", "SELECT"),
                 p("right_handle_action", "enum", "Right Handle", "SELECT"),
                 p("key_action", "enum", "Key", "KEEP")] },
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Key {
    pub frame: f32, pub value: f32,
    pub left: [f32; 2], pub right: [f32; 2],
    pub sel_key: bool, pub sel_left: bool, pub sel_right: bool,
    pub handle_type: i32,
}
impl Key {
    pub fn new(frame: f32, value: f32) -> Self {
        Self { frame, value, left: [frame - 1.0, value],
               right: [frame + 1.0, value], ..Default::default() }
    }
    pub fn any_selected(&self) -> bool { self.sel_key || self.sel_left || self.sel_right }
    pub fn set_all(&mut self, sel: bool) {
        self.sel_key = sel; self.sel_left = sel; self.sel_right = sel;
    }
}
#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub keys: Vec<Key>, pub selected: bool, pub visible: bool, pub editable: bool,
}
impl FCurve {
    pub fn new(keys: Vec<Key>) -> Self {
        Self { keys, visible: true, editable: true, ..Default::default() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphVertIndex { LeftHandle = 0, Key = 1, RightHandle = 2 }
#[derive(Clone, Copy, Debug)]
pub struct NearestVertInfo {
    pub curve: usize, pub key: usize, pub part: GraphVertIndex,
    pub distance_sq: f32, pub co: [f32; 2],
}

/// Handles are only pickable for free/aligned handle types (HD_FREE=0,
/// HD_ALIGN=2 in DNA curve enums; auto/vector handles are not).
pub fn fcurve_handle_sel_check(handle_type: i32) -> bool {
    matches!(handle_type, 0 | 2)
}

pub fn nearest_fcurve_vert_store(best: &mut Option<NearestVertInfo>,
                                 candidate: NearestVertInfo) {
    if best.is_none_or(|b| candidate.distance_sq < b.distance_sq) {
        *best = Some(candidate);
    }
}
pub fn get_nearest_fcurve_verts_list(curves: &[FCurve], mouse: [f32; 2],
                                     scale: [f32; 2]) -> Vec<NearestVertInfo> {
    let mut out = Vec::new();
    for (ci, fcu) in curves.iter().enumerate() {
        if !fcu.visible { continue; }
        for (ki, key) in fcu.keys.iter().enumerate() {
            let parts = [(GraphVertIndex::LeftHandle, key.left),
                         (GraphVertIndex::Key, [key.frame, key.value]),
                         (GraphVertIndex::RightHandle, key.right)];
            for (part, co) in parts {
                if part != GraphVertIndex::Key
                    && !fcurve_handle_sel_check(key.handle_type) { continue; }
                let dx = (co[0] - mouse[0]) * scale[0];
                let dy = (co[1] - mouse[1]) * scale[1];
                out.push(NearestVertInfo { curve: ci, key: ki, part,
                    distance_sq: dx * dx + dy * dy, co });
            }
        }
    }
    out
}
pub fn get_best_nearest_fcurve_vert(list: &[NearestVertInfo],
                                    threshold_sq: f32) -> Option<NearestVertInfo> {
    list.iter().copied()
        .filter(|v| v.distance_sq <= threshold_sq)
        .min_by(|a, b| a.distance_sq.total_cmp(&b.distance_sq))
}
pub fn find_nearest_fcurve_vert(curves: &[FCurve], mouse: [f32; 2],
                                scale: [f32; 2], threshold: f32)
    -> Option<NearestVertInfo>
{
    let list = get_nearest_fcurve_verts_list(curves, mouse, scale);
    get_best_nearest_fcurve_vert(&list, threshold * threshold)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAction { Deselect, Select, Invert, Toggle }
impl SelectAction {
    fn apply(self, cur: bool) -> bool {
        match self { Self::Deselect => false, Self::Select => true,
                     Self::Invert | Self::Toggle => !cur }
    }
}

/// Core of select-all: `test` first checks whether anything is selected
/// (toggle then deselects), mirroring upstream deselect_graph_keys.
pub fn deselect_graph_keys(curves: &mut [FCurve], test: bool,
                           action: SelectAction, do_channels: bool) {
    let effective = if test && action == SelectAction::Toggle {
        let any = curves.iter().flat_map(|c| &c.keys).any(|k| k.any_selected());
        if any { SelectAction::Deselect } else { SelectAction::Select }
    } else { action };
    for fcu in curves.iter_mut() {
        if !fcu.visible { continue; }
        for key in &mut fcu.keys {
            key.sel_key = effective.apply(key.sel_key);
            key.sel_left = effective.apply(key.sel_left);
            key.sel_right = effective.apply(key.sel_right);
        }
        if do_channels {
            fcu.selected = fcu.keys.iter().any(|k| k.any_selected());
        }
    }
}
pub fn graphkeys_deselectall_exec(curves: &mut [FCurve],
                                  action: SelectAction) -> bool {
    deselect_graph_keys(curves, true, action, true);
    true
}

#[derive(Clone, Copy, Debug)]
pub struct Rect { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }
impl Rect {
    pub fn contains(&self, co: [f32; 2]) -> bool {
        co[0] >= self.xmin && co[0] <= self.xmax
            && co[1] >= self.ymin && co[1] <= self.ymax
    }
}
pub fn initialize_box_select_coords(a: [f32; 2], b: [f32; 2]) -> Rect {
    Rect { xmin: a[0].min(b[0]), ymin: a[1].min(b[1]),
           xmax: a[0].max(b[0]), ymax: a[1].max(b[1]) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionMode { Set, Extend, Subtract, Invert }
fn apply_mode(mode: SelectionMode, cur: bool, hit: bool) -> bool {
    match mode {
        SelectionMode::Set => hit,
        SelectionMode::Extend => cur || hit,
        SelectionMode::Subtract => cur && !hit,
        SelectionMode::Invert => cur ^ hit,
    }
}

pub fn box_select_graphkeys(curves: &mut [FCurve], rect: Rect,
                            mode: SelectionMode, include_handles: bool,
                            axis_range: bool) {
    for fcu in curves.iter_mut() {
        if !fcu.visible { continue; }
        for key in &mut fcu.keys {
            let key_hit = if axis_range {
                key.frame >= rect.xmin && key.frame <= rect.xmax
            } else { rect.contains([key.frame, key.value]) };
            key.sel_key = apply_mode(mode, key.sel_key, key_hit);
            if include_handles {
                key.sel_left = apply_mode(mode, key.sel_left, rect.contains(key.left));
                key.sel_right = apply_mode(mode, key.sel_right, rect.contains(key.right));
            } else {
                key.sel_left = key.sel_key;
                key.sel_right = key.sel_key;
            }
        }
    }
}

/// Y range of a curve segment inside the rect x-range (sampled).
pub fn rectf_curve_zone_y(fcu: &FCurve, rect: Rect,
                          eval: &dyn Fn(&FCurve, f32) -> f32) -> Option<(f32, f32)> {
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for i in 0..=32 {
        let x = rect.xmin + (rect.xmax - rect.xmin) * i as f32 / 32.0;
        let y = eval(fcu, x);
        lo = lo.min(y); hi = hi.max(y);
    }
    if lo.is_finite() { Some((lo, hi)) } else { None }
}
pub fn rectf_curve_intersection(fcu: &FCurve, rect: Rect,
                                eval: &dyn Fn(&FCurve, f32) -> f32) -> bool {
    match rectf_curve_zone_y(fcu, rect, eval) {
        Some((lo, hi)) => hi >= rect.ymin && lo <= rect.ymax,
        None => false,
    }
}
/// Selecting the curve body selects all of its keys.
pub fn box_select_graphcurves(curves: &mut [FCurve], rect: Rect,
                              mode: SelectionMode,
                              eval: &dyn Fn(&FCurve, f32) -> f32) {
    for fcu in curves.iter_mut() {
        if !fcu.visible { continue; }
        if rectf_curve_intersection(fcu, rect, eval) {
            for key in &mut fcu.keys {
                key.sel_key = apply_mode(mode, key.sel_key, true);
                key.sel_left = key.sel_key;
                key.sel_right = key.sel_key;
            }
            fcu.selected = true;
        }
    }
}
pub fn graphkeys_box_select_exec(curves: &mut [FCurve], rect: Rect,
                                 mode: SelectionMode, include_handles: bool,
                                 axis_range: bool, use_curve_selection: bool,
                                 eval: &dyn Fn(&FCurve, f32) -> f32) -> bool {
    box_select_graphkeys(curves, rect, mode, include_handles, axis_range);
    if use_curve_selection { box_select_graphcurves(curves, rect, mode, eval); }
    true
}

fn point_in_polygon(pt: [f32; 2], poly: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 { return false; }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        if (yi > pt[1]) != (yj > pt[1]) {
            let x = xi + (pt[1] - yi) / (yj - yi) * (xj - xi);
            if pt[0] < x { inside = !inside; }
        }
        j = i;
    }
    inside
}
pub fn graphkeys_lassoselect_exec(curves: &mut [FCurve], poly: &[[f32; 2]],
                                  mode: SelectionMode,
                                  include_handles: bool) -> bool {
    for fcu in curves.iter_mut() {
        if !fcu.visible { continue; }
        for key in &mut fcu.keys {
            key.sel_key = apply_mode(mode, key.sel_key,
                                     point_in_polygon([key.frame, key.value], poly));
            if include_handles {
                key.sel_left = apply_mode(mode, key.sel_left,
                                          point_in_polygon(key.left, poly));
                key.sel_right = apply_mode(mode, key.sel_right,
                                           point_in_polygon(key.right, poly));
            } else {
                key.sel_left = key.sel_key; key.sel_right = key.sel_key;
            }
        }
    }
    true
}
pub fn graph_circle_select_exec(curves: &mut [FCurve], center: [f32; 2],
                                radius: f32, mode: SelectionMode,
                                include_handles: bool) -> bool {
    let hit = |co: [f32; 2]| {
        let dx = co[0] - center[0];
        let dy = co[1] - center[1];
        dx * dx + dy * dy <= radius * radius
    };
    for fcu in curves.iter_mut() {
        if !fcu.visible { continue; }
        for key in &mut fcu.keys {
            key.sel_key = apply_mode(mode, key.sel_key, hit([key.frame, key.value]));
            if include_handles {
                key.sel_left = apply_mode(mode, key.sel_left, hit(key.left));
                key.sel_right = apply_mode(mode, key.sel_right, hit(key.right));
            } else {
                key.sel_left = key.sel_key; key.sel_right = key.sel_key;
            }
        }
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum ColumnSelectMode { Keys = 0, CurrentFrame = 1,
                            MarkersColumn = 2, MarkersBetween = 3 }
pub fn markers_selectkeys_between(curves: &mut [FCurve],
                                  marker_frames: &[f32]) {
    if marker_frames.len() < 2 { return; }
    let lo = marker_frames.iter().copied().fold(f32::INFINITY, f32::min);
    let hi = marker_frames.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    for fcu in curves.iter_mut() {
        for key in &mut fcu.keys {
            if key.frame >= lo && key.frame <= hi { key.set_all(true); }
        }
    }
}
pub fn columnselect_graph_keys(curves: &mut [FCurve], mode: ColumnSelectMode,
                               current_frame: f32, marker_frames: &[f32]) {
    let frames: Vec<f32> = match mode {
        ColumnSelectMode::Keys => curves.iter().flat_map(|c| &c.keys)
            .filter(|k| k.sel_key).map(|k| k.frame).collect(),
        ColumnSelectMode::CurrentFrame => vec![current_frame],
        ColumnSelectMode::MarkersColumn => marker_frames.to_vec(),
        ColumnSelectMode::MarkersBetween => {
            markers_selectkeys_between(curves, marker_frames);
            return;
        }
    };
    for fcu in curves.iter_mut() {
        if !fcu.visible { continue; }
        for key in &mut fcu.keys {
            if frames.iter().any(|f| (f - key.frame).abs() < 0.001) {
                key.set_all(true);
            }
        }
    }
}
pub fn graphkeys_columnselect_exec(curves: &mut [FCurve],
                                   mode: ColumnSelectMode,
                                   current_frame: f32,
                                   marker_frames: &[f32]) -> bool {
    columnselect_graph_keys(curves, mode, current_frame, marker_frames);
    true
}

pub fn graphkeys_select_linked_exec(curves: &mut [FCurve]) -> bool {
    for fcu in curves.iter_mut() {
        if fcu.keys.iter().any(|k| k.any_selected()) {
            for key in &mut fcu.keys { key.set_all(true); }
            fcu.selected = true;
        }
    }
    true
}
pub fn graphkeys_select_more_exec(curves: &mut [FCurve]) -> bool {
    for fcu in curves.iter_mut() {
        let sel: Vec<bool> = fcu.keys.iter().map(|k| k.sel_key).collect();
        for i in 0..fcu.keys.len() {
            if sel[i] || (i > 0 && sel[i - 1])
                || (i + 1 < sel.len() && sel[i + 1]) {
                fcu.keys[i].set_all(true);
            }
        }
    }
    true
}
pub fn graphkeys_select_less_exec(curves: &mut [FCurve]) -> bool {
    for fcu in curves.iter_mut() {
        let sel: Vec<bool> = fcu.keys.iter().map(|k| k.sel_key).collect();
        for i in 0..fcu.keys.len() {
            let left = i > 0 && sel[i - 1];
            let right = i + 1 < sel.len() && sel[i + 1];
            if sel[i] && !(left && right) { fcu.keys[i].set_all(false); }
        }
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum LeftRightMode { Test = 0, Left = 1, Right = 2 }
pub fn graphkeys_select_leftright(curves: &mut [FCurve], mode: LeftRightMode,
                                  current_frame: f32, mouse_frame: f32,
                                  extend: bool) {
    let side = match mode {
        LeftRightMode::Left => LeftRightMode::Left,
        LeftRightMode::Right => LeftRightMode::Right,
        LeftRightMode::Test => if mouse_frame < current_frame {
            LeftRightMode::Left
        } else { LeftRightMode::Right },
    };
    for fcu in curves.iter_mut() {
        if !fcu.visible { continue; }
        for key in &mut fcu.keys {
            let hit = match side {
                LeftRightMode::Left => key.frame < current_frame,
                _ => key.frame > current_frame,
            };
            let sel = if extend { key.sel_key || hit } else { hit };
            key.sel_key = sel; key.sel_left = sel; key.sel_right = sel;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum KeyHandlesAction { Select = 0, Deselect = 1, Keep = 2 }
impl KeyHandlesAction {
    fn apply(self, cur: bool) -> bool {
        match self { Self::Select => true, Self::Deselect => false, Self::Keep => cur }
    }
}
pub fn graphkeys_select_key_handles_exec(curves: &mut [FCurve],
                                         left: KeyHandlesAction,
                                         right: KeyHandlesAction,
                                         key_action: KeyHandlesAction) -> bool {
    for fcu in curves.iter_mut() {
        for key in &mut fcu.keys {
            if !key.any_selected() { continue; }
            key.sel_left = left.apply(key.sel_left);
            key.sel_right = right.apply(key.sel_right);
            key.sel_key = key_action.apply(key.sel_key);
        }
    }
    true
}

/// Click select: nearest vertex within threshold; options for extend,
/// column (same frame everywhere) and whole-curve selection.
pub fn graphkeys_clickselect_exec(curves: &mut [FCurve], mouse: [f32; 2],
                                  scale: [f32; 2], threshold: f32,
                                  extend: bool, deselect_all: bool,
                                  column: bool, whole_curve: bool) -> bool {
    let hit = find_nearest_fcurve_vert(curves, mouse, scale, threshold);
    match hit {
        None => {
            if deselect_all && !extend {
                deselect_graph_keys(curves, false, SelectAction::Deselect, true);
            }
            false
        }
        Some(v) => {
            if !extend {
                deselect_graph_keys(curves, false, SelectAction::Deselect, true);
            }
            if whole_curve {
                for key in &mut curves[v.curve].keys { key.set_all(true); }
                curves[v.curve].selected = true;
            } else if column {
                let frame = curves[v.curve].keys[v.key].frame;
                columnselect_graph_keys(curves, ColumnSelectMode::Keys, frame, &[]);
                // Column mode above reads selected frames; select directly:
                for fcu in curves.iter_mut() {
                    for key in &mut fcu.keys {
                        if (key.frame - frame).abs() < 0.001 { key.set_all(true); }
                    }
                }
            } else {
                let key = &mut curves[v.curve].keys[v.key];
                match v.part {
                    GraphVertIndex::Key => key.set_all(true),
                    GraphVertIndex::LeftHandle => key.sel_left = true,
                    GraphVertIndex::RightHandle => key.sel_right = true,
                }
                curves[v.curve].selected = true;
            }
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn curves() -> Vec<FCurve> {
        vec![FCurve::new(vec![Key::new(0.0, 0.0), Key::new(10.0, 1.0),
                              Key::new(20.0, 0.0)]),
             FCurve::new(vec![Key::new(10.0, 5.0)])]
    }
    #[test] fn nearest_and_click() {
        let mut c = curves();
        let v = find_nearest_fcurve_vert(&c, [10.1, 1.0], [1.0, 1.0], 2.0).unwrap();
        assert_eq!((v.curve, v.key), (0, 1));
        assert!(graphkeys_clickselect_exec(&mut c, [10.0, 1.0], [1.0, 1.0],
                                           2.0, false, true, false, false));
        assert!(c[0].keys[1].sel_key && !c[0].keys[0].sel_key);
    }
    #[test] fn box_lasso_circle() {
        let mut c = curves();
        let rect = initialize_box_select_coords([-1.0, -1.0], [11.0, 2.0]);
        box_select_graphkeys(&mut c, rect, SelectionMode::Set, true, false);
        assert!(c[0].keys[0].sel_key && c[0].keys[1].sel_key);
        assert!(!c[0].keys[2].sel_key && !c[1].keys[0].sel_key);
        graph_circle_select_exec(&mut c, [20.0, 0.0], 0.5,
                                 SelectionMode::Set, false);
        assert!(c[0].keys[2].sel_key && !c[0].keys[0].sel_key);
        let poly = [[-1.0, -1.0], [11.0, -1.0], [11.0, 2.0], [-1.0, 2.0]];
        graphkeys_lassoselect_exec(&mut c, &poly, SelectionMode::Set, false);
        assert!(c[0].keys[1].sel_key);
    }
    #[test] fn column_more_less_linked() {
        let mut c = curves();
        c[0].keys[1].set_all(true);
        graphkeys_columnselect_exec(&mut c, ColumnSelectMode::Keys, 0.0, &[]);
        assert!(c[1].keys[0].sel_key);
        let mut c = curves();
        c[0].keys[1].set_all(true);
        graphkeys_select_more_exec(&mut c);
        assert!(c[0].keys.iter().all(|k| k.sel_key));
        graphkeys_select_less_exec(&mut c);
        assert!(c[0].keys[1].sel_key && !c[0].keys[0].sel_key);
        graphkeys_select_linked_exec(&mut c);
        assert!(c[0].keys.iter().all(|k| k.sel_key));
    }
    #[test] fn leftright_and_handles() {
        let mut c = curves();
        graphkeys_select_leftright(&mut c, LeftRightMode::Left, 15.0, 0.0, false);
        assert!(c[0].keys[0].sel_key && !c[0].keys[2].sel_key);
        graphkeys_select_key_handles_exec(&mut c, KeyHandlesAction::Deselect,
                                          KeyHandlesAction::Keep,
                                          KeyHandlesAction::Keep);
        assert!(!c[0].keys[0].sel_left && c[0].keys[0].sel_key);
        graphkeys_deselectall_exec(&mut c, SelectAction::Toggle);
        assert!(c.iter().flat_map(|f| &f.keys).all(|k| !k.any_selected()));
    }
}
