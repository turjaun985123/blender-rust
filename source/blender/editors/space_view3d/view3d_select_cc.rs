// Rust equivalent of 3D viewport selection: click picking, box,
// lasso and circle gestures, and object/bone selection menus, over
// local stand-in scene data. GPU selection-buffer rendering,
// depsgraph evaluation and per-data-type editors (BMesh, curves,
// grease pencil, paint, armature internals) are outside this file;
// the shared geometric and selection-operation logic lives here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_select.cc";
pub const ORIGINAL_LINES: u32 = 5741;
pub const STATUS: &str = "written-partial: GPU selection-buffer rendering, depsgraph/context, BMesh/curve/grease-pencil/paint/armature data internals, menu UI invocation";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 9;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropKind {
    Bool { default: bool },
    Int { default: i32, min: i32, max: i32 },
    Float { default: f32, min: f32, max: f32 },
    IntArray2,
    Enum { default: i32 },
    Collection,
}

#[derive(Debug, Clone, Copy)]
pub struct PropDef {
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub kind: PropKind,
    pub hidden: bool,
    pub skip_save: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: u32,
    pub poll: &'static str,
    pub exec: &'static str,
    pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>,
    pub cancel: Option<&'static str>,
    pub properties: &'static [PropDef],
}

/// Selection operation, values from `ED_select_utils.hh` (`eSelectOp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum SelectOp {
    Add = 1,
    Sub = 2,
    Set = 3,
    And = 4,
    Xor = 5,
}

impl SelectOp {
    pub fn from_value(v: i32) -> Option<Self> {
        Some(match v {
            1 => Self::Add,
            2 => Self::Sub,
            3 => Self::Set,
            4 => Self::And,
            5 => Self::Xor,
            _ => return None,
        })
    }
    pub fn use_pre_deselect(self) -> bool { self == Self::Set }
    pub fn use_outside(self) -> bool { self == Self::And }
    pub fn can_deselect(self) -> bool { self != Self::Add }
    /// Circle select only permits set/add/subtract.
    pub fn is_simple(self) -> bool {
        matches!(self, Self::Set | Self::Add | Self::Sub)
    }
}

pub const SELECT_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 3, identifier: "SET", name: "Set", description: "Set a new selection" },
    EnumItem { value: 1, identifier: "ADD", name: "Extend", description: "Extend existing selection" },
    EnumItem { value: 2, identifier: "SUB", name: "Subtract", description: "Subtract existing selection" },
    EnumItem { value: 5, identifier: "XOR", name: "Difference", description: "Invert existing selection" },
    EnumItem { value: 4, identifier: "AND", name: "Intersect", description: "Intersect existing selection" },
];
pub const SELECT_MODE_SIMPLE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 3, identifier: "SET", name: "Set", description: "Set a new selection" },
    EnumItem { value: 1, identifier: "ADD", name: "Extend", description: "Extend existing selection" },
    EnumItem { value: 2, identifier: "SUB", name: "Subtract", description: "Subtract existing selection" },
];

const fn bool_prop(id: &'static str, name: &'static str, desc: &'static str) -> PropDef {
    PropDef {
        identifier: id, name, description: desc,
        kind: PropKind::Bool { default: false }, hidden: false, skip_save: true,
    }
}
const fn hidden_int(id: &'static str, name: &'static str) -> PropDef {
    PropDef {
        identifier: id, name, description: "",
        kind: PropKind::Int { default: 0, min: i32::MIN, max: i32::MAX },
        hidden: true, skip_save: true,
    }
}
const MODE_PROP: PropDef = PropDef {
    identifier: "mode", name: "Mode", description: "",
    kind: PropKind::Enum { default: 3 }, hidden: false, skip_save: true,
};
const WAIT_PROP: PropDef = PropDef {
    identifier: "wait_for_input", name: "Wait for Input", description: "",
    kind: PropKind::Bool { default: true }, hidden: true, skip_save: true,
};
const BORDER_PROPS: &[PropDef] = &[
    hidden_int("xmin", "X Min"), hidden_int("xmax", "X Max"),
    hidden_int("ymin", "Y Min"), hidden_int("ymax", "Y Max"),
    WAIT_PROP, MODE_PROP,
];
const LASSO_PROPS: &[PropDef] = &[
    PropDef { identifier: "path", name: "Path", description: "", kind: PropKind::Collection, hidden: true, skip_save: true },
    PropDef { identifier: "use_smooth_stroke", name: "Stabilize Stroke", description: "Selection lags behind mouse and follows a smoother path", kind: PropKind::Bool { default: false }, hidden: false, skip_save: false },
    PropDef { identifier: "smooth_stroke_factor", name: "Smooth Stroke Factor", description: "Higher values give a smoother stroke", kind: PropKind::Float { default: 0.75, min: 0.5, max: 0.99 }, hidden: false, skip_save: false },
    PropDef { identifier: "smooth_stroke_radius", name: "Smooth Stroke Radius", description: "Minimum distance from last point before selection continues", kind: PropKind::Int { default: 35, min: 0, max: i32::MAX }, hidden: false, skip_save: false },
    MODE_PROP,
];
const CIRCLE_PROPS: &[PropDef] = &[
    hidden_int("x", "X"), hidden_int("y", "Y"),
    PropDef { identifier: "radius", name: "Radius", description: "", kind: PropKind::Int { default: 25, min: 1, max: i32::MAX }, hidden: false, skip_save: false },
    WAIT_PROP, MODE_PROP,
];
const MENU_PROPS: &[PropDef] = &[
    PropDef { identifier: "name", name: "Object Name", description: "", kind: PropKind::Enum { default: 0 }, hidden: true, skip_save: false },
    bool_prop("extend", "Extend", ""),
    bool_prop("deselect", "Deselect", ""),
    bool_prop("toggle", "Toggle", ""),
];
const BONE_MENU_PROPS: &[PropDef] = &[
    PropDef { identifier: "name", name: "Bone Name", description: "", kind: PropKind::Enum { default: 0 }, hidden: true, skip_save: false },
    bool_prop("extend", "Extend", ""),
    bool_prop("deselect", "Deselect", ""),
    bool_prop("toggle", "Toggle", ""),
];
const PICK_PROPS: &[PropDef] = &[
    bool_prop("extend", "Extend", "Extend selection instead of deselecting everything first"),
    bool_prop("deselect", "Deselect", "Remove from selection"),
    bool_prop("toggle", "Toggle Selection", "Toggle the selection"),
    bool_prop("deselect_all", "Deselect On Nothing", "Deselect all when nothing under the cursor"),
    bool_prop("select_passthrough", "Only Select Unselected", "Ignore the select action when the element is already selected"),
    bool_prop("center", "Center", "Use the object center when selecting, in edit mode used to extend object selection"),
    bool_prop("enumerate", "Enumerate", "List objects under the mouse (object mode only)"),
    bool_prop("object", "Object", "Use object selection (edit mode only)"),
    PropDef { identifier: "location", name: "Location", description: "Mouse location", kind: PropKind::IntArray2, hidden: true, skip_save: false },
];

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
        idname: "VIEW3D_OT_select_lasso", name: "Lasso Select",
        description: "Select items using lasso selection",
        flags: OPTYPE_UNDO | OPTYPE_DEPENDS_ON_CURSOR,
        poll: "view3d_selectable_data", exec: "view3d_lasso_select_exec",
        invoke: Some("WM_gesture_lasso_invoke"),
        modal: Some("WM_gesture_lasso_modal"),
        cancel: Some("WM_gesture_lasso_cancel"), properties: LASSO_PROPS,
    },
    OperatorDef {
        idname: "VIEW3D_OT_select_menu", name: "Select Menu",
        description: "Menu object selection",
        flags: OPTYPE_REGISTER | OPTYPE_UNDO, poll: "",
        exec: "object_select_menu_exec", invoke: Some("WM_menu_invoke"),
        modal: None, cancel: None, properties: MENU_PROPS,
    },
    OperatorDef {
        idname: "VIEW3D_OT_bone_select_menu", name: "Select Menu",
        description: "Menu bone selection",
        flags: OPTYPE_REGISTER | OPTYPE_UNDO, poll: "",
        exec: "bone_select_menu_exec", invoke: Some("WM_menu_invoke"),
        modal: None, cancel: None, properties: BONE_MENU_PROPS,
    },
    OperatorDef {
        idname: "VIEW3D_OT_select", name: "Select",
        description: "Select and activate item(s)", flags: OPTYPE_UNDO,
        poll: "ED_operator_view3d_active", exec: "view3d_select_exec",
        invoke: Some("view3d_select_invoke"), modal: None, cancel: None,
        properties: PICK_PROPS,
    },
    OperatorDef {
        idname: "VIEW3D_OT_select_box", name: "Box Select",
        description: "Select items using box selection", flags: OPTYPE_UNDO,
        poll: "view3d_selectable_data", exec: "view3d_box_select_exec",
        invoke: Some("WM_gesture_box_invoke"),
        modal: Some("WM_gesture_box_modal"),
        cancel: Some("WM_gesture_box_cancel"), properties: BORDER_PROPS,
    },
    OperatorDef {
        idname: "VIEW3D_OT_select_circle", name: "Circle Select",
        description: "Select items using circle selection",
        flags: OPTYPE_UNDO, poll: "view3d_selectable_data",
        exec: "view3d_circle_select_exec",
        invoke: Some("WM_gesture_circle_invoke"),
        modal: Some("view3d_circle_select_modal"),
        cancel: Some("view3d_circle_select_cancel"),
        properties: CIRCLE_PROPS,
    },
];

pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}

// ---------------------------------------------------------------------------
// Stand-in items and the selection-operation core
// ---------------------------------------------------------------------------

/// Mesh select-mode bits (`SCE_SELECT_*`, DNA scene types).
pub const SCE_SELECT_VERTEX: u8 = 1 << 0;
pub const SCE_SELECT_EDGE: u8 = 1 << 1;
pub const SCE_SELECT_FACE: u8 = 1 << 2;

/// Pick radius in pixels, scaled by UI pixel size.
pub fn ed_view3d_select_dist_px(pixel_size: f32) -> f32 {
    75.0 * pixel_size
}

#[derive(Debug, Clone, PartialEq)]
pub struct Selectable {
    pub name: String,
    pub selected: bool,
    pub visible: bool,
    pub screen_pos: Option<[f32; 2]>,
    /// View depth; smaller is nearer.
    pub depth: f32,
}

impl Selectable {
    pub fn new(name: &str, screen_pos: [f32; 2]) -> Self {
        Self {
            name: name.to_string(), selected: false, visible: true,
            screen_pos: Some(screen_pos), depth: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelAction {
    Select,
    Deselect,
    Pass,
}

/// Truth table shared by all gesture selectors. `pre_deselected`
/// records that a `Set` operation already cleared everything.
pub fn select_op_action(
    op: SelectOp,
    was_selected: bool,
    inside: bool,
    pre_deselected: bool,
) -> SelAction {
    match op {
        SelectOp::Set | SelectOp::Add => {
            if inside {
                SelAction::Select
            } else if op == SelectOp::Set && !pre_deselected {
                SelAction::Deselect
            } else {
                SelAction::Pass
            }
        }
        SelectOp::Sub => {
            if inside { SelAction::Deselect } else { SelAction::Pass }
        }
        SelectOp::And => {
            if inside { SelAction::Pass } else { SelAction::Deselect }
        }
        SelectOp::Xor => {
            if inside {
                if was_selected { SelAction::Deselect } else { SelAction::Select }
            } else {
                SelAction::Pass
            }
        }
    }
}

/// Apply `op` to every visible item by an inside test; returns changed.
pub fn apply_select_op<F: Fn(&Selectable) -> bool>(
    items: &mut [Selectable],
    op: SelectOp,
    inside: F,
) -> bool {
    let pre_deselected = op.use_pre_deselect();
    let mut changed = false;
    if pre_deselected {
        changed |= object_deselect_all_visible(items);
    }
    for item in items.iter_mut().filter(|i| i.visible) {
        let new_state = match select_op_action(op, item.selected, inside(item), pre_deselected) {
            SelAction::Select => true,
            SelAction::Deselect => false,
            SelAction::Pass => continue,
        };
        if item.selected != new_state {
            item.selected = new_state;
            changed = true;
        }
    }
    changed
}

pub fn object_deselect_all_visible(items: &mut [Selectable]) -> bool {
    let mut changed = false;
    for item in items.iter_mut().filter(|i| i.visible && i.selected) {
        item.selected = false;
        changed = true;
    }
    changed
}

pub fn object_deselect_all_except(items: &mut [Selectable], keep: usize) -> bool {
    let mut changed = false;
    for (i, item) in items.iter_mut().enumerate() {
        if i != keep && item.selected {
            item.selected = false;
            changed = true;
        }
    }
    changed
}

// ---------------------------------------------------------------------------
// Gesture geometry
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}

impl Rect {
    pub fn from_corners(a: [f32; 2], b: [f32; 2]) -> Self {
        Self {
            xmin: a[0].min(b[0]), ymin: a[1].min(b[1]),
            xmax: a[0].max(b[0]), ymax: a[1].max(b[1]),
        }
    }
    pub fn contains(&self, p: [f32; 2]) -> bool {
        p[0] >= self.xmin && p[0] <= self.xmax && p[1] >= self.ymin && p[1] <= self.ymax
    }
    pub fn segment_fully_inside(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        self.contains(a) && self.contains(b)
    }
    pub fn segment_inside(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        if self.contains(a) || self.contains(b) {
            return true;
        }
        let corners = [
            [self.xmin, self.ymin], [self.xmax, self.ymin],
            [self.xmax, self.ymax], [self.xmin, self.ymax],
        ];
        (0..4).any(|i| segments_intersect(a, b, corners[i], corners[(i + 1) % 4]))
    }
}

fn orient(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

pub fn segments_intersect(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let (o1, o2, o3, o4) =
        (orient(a, b, c), orient(a, b, d), orient(c, d, a), orient(c, d, b));
    o1.signum() != o2.signum() && o3.signum() != o4.signum()
}

/// Even-odd point-in-polygon test for lasso paths.
pub fn point_in_lasso(p: [f32; 2], path: &[[f32; 2]]) -> bool {
    if path.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = path.len() - 1;
    for i in 0..path.len() {
        let (xi, yi) = (path[i][0], path[i][1]);
        let (xj, yj) = (path[j][0], path[j][1]);
        if (yi > p[1]) != (yj > p[1]) {
            let x_cross = xi + (p[1] - yi) * (xj - xi) / (yj - yi);
            if p[0] < x_cross {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

pub fn point_in_circle(p: [f32; 2], center: [f32; 2], radius: f32) -> bool {
    let dx = p[0] - center[0];
    let dy = p[1] - center[1];
    dx * dx + dy * dy <= radius * radius
}

pub fn edge_inside_circle(a: [f32; 2], b: [f32; 2], center: [f32; 2], radius: f32) -> bool {
    if point_in_circle(a, center, radius) || point_in_circle(b, center, radius) {
        return true;
    }
    let ab = [b[0] - a[0], b[1] - a[1]];
    let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
    if len_sq == 0.0 {
        return false;
    }
    let t = (((center[0] - a[0]) * ab[0] + (center[1] - a[1]) * ab[1]) / len_sq)
        .clamp(0.0, 1.0);
    point_in_circle([a[0] + t * ab[0], a[1] + t * ab[1]], center, radius)
}

pub fn box_select(items: &mut [Selectable], rect: Rect, op: SelectOp) -> bool {
    apply_select_op(items, op, |i| i.screen_pos.map_or(false, |p| rect.contains(p)))
}

pub fn lasso_select(items: &mut [Selectable], path: &[[f32; 2]], op: SelectOp) -> bool {
    if path.len() < 3 {
        return false;
    }
    apply_select_op(items, op, |i| {
        i.screen_pos.map_or(false, |p| point_in_lasso(p, path))
    })
}

pub fn circle_select(
    items: &mut [Selectable],
    center: [f32; 2],
    radius: f32,
    op: SelectOp,
) -> bool {
    // Upstream asserts the simple operation set for circle select.
    let op = if op.is_simple() { op } else { SelectOp::Set };
    apply_select_op(items, op, |i| {
        i.screen_pos.map_or(false, |p| point_in_circle(p, center, radius))
    })
}

// ---------------------------------------------------------------------------
// Click picking and selection menus
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickParams {
    pub sel_op: SelectOp,
    pub deselect_all: bool,
    pub select_passthrough: bool,
}

impl Default for PickParams {
    fn default() -> Self {
        Self { sel_op: SelectOp::Set, deselect_all: false, select_passthrough: false }
    }
}

impl PickParams {
    pub fn from_bools(extend: bool, deselect: bool, toggle: bool) -> Self {
        let sel_op = if extend {
            SelectOp::Add
        } else if deselect {
            SelectOp::Sub
        } else if toggle {
            SelectOp::Xor
        } else {
            SelectOp::Set
        };
        Self { sel_op, ..Self::default() }
    }
}

/// Maximum entries in an object/bone selection menu.
pub const SEL_MENU_SIZE: usize = 22;

/// Hits near the cursor, nearest depth first, capped at menu size.
pub fn pick_hits(items: &[Selectable], cursor: [f32; 2], dist_px: f32) -> Vec<usize> {
    let mut hits: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, i)| {
            i.visible
                && i.screen_pos
                    .map_or(false, |p| point_in_circle(p, cursor, dist_px))
        })
        .map(|(idx, _)| idx)
        .collect();
    hits.sort_by(|&a, &b| {
        items[a]
            .depth
            .partial_cmp(&items[b].depth)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    hits.truncate(SEL_MENU_SIZE);
    hits
}

/// Apply a click pick; returns (changed, new active, all hits).
pub fn mouse_pick(
    items: &mut [Selectable],
    cursor: [f32; 2],
    dist_px: f32,
    params: PickParams,
    enumerate: bool,
) -> (bool, Option<usize>, Vec<usize>) {
    let hits = pick_hits(items, cursor, dist_px);
    if enumerate {
        return (false, None, hits);
    }
    let Some(&hit) = hits.first() else {
        let changed = if params.deselect_all || params.sel_op == SelectOp::Set {
            object_deselect_all_visible(items)
        } else {
            false
        };
        return (changed, None, hits);
    };
    if params.select_passthrough && items[hit].selected {
        return (false, Some(hit), hits);
    }
    let mut changed = false;
    match params.sel_op {
        SelectOp::Set => {
            changed |= object_deselect_all_except(items, hit);
            if !items[hit].selected {
                items[hit].selected = true;
                changed = true;
            }
        }
        SelectOp::Add => {
            if !items[hit].selected {
                items[hit].selected = true;
                changed = true;
            }
        }
        SelectOp::Sub => {
            if items[hit].selected {
                items[hit].selected = false;
                changed = true;
            }
        }
        SelectOp::Xor => {
            items[hit].selected = !items[hit].selected;
            changed = true;
        }
        SelectOp::And => {
            changed |= object_deselect_all_except(items, hit);
        }
    }
    let active = if items[hit].selected { Some(hit) } else { None };
    (changed, active, hits)
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelMenuItem {
    pub value: i32,
    pub identifier: String,
    pub name: String,
}

pub fn select_menu_items(items: &[Selectable], hits: &[usize]) -> Vec<SelMenuItem> {
    hits.iter()
        .take(SEL_MENU_SIZE)
        .enumerate()
        .map(|(i, &idx)| SelMenuItem {
            value: i as i32,
            identifier: items[idx].name.clone(),
            name: items[idx].name.clone(),
        })
        .collect()
}

pub fn select_menu_get_name(
    extend: bool,
    deselect: bool,
    toggle: bool,
    bone: bool,
) -> &'static str {
    let _ = extend;
    if deselect {
        if bone { "Deselect Bone" } else { "Deselect Object" }
    } else if toggle {
        if bone { "Toggle Bone Selection" } else { "Toggle Object Selection" }
    } else if bone {
        "Select Bone"
    } else {
        "Select Object"
    }
}

// ---------------------------------------------------------------------------
// Edit-mesh back-buffer cache stand-in
// ---------------------------------------------------------------------------

/// Cached projected positions plus a selection bitmap, avoiding
/// re-projection on every gesture step.
#[derive(Debug, Clone, Default)]
pub struct EditSelectBufCache {
    pub select_mode: u8,
    pub screen_coords: Vec<Option<[f32; 2]>>,
    pub select_bitmap: Vec<bool>,
}

impl EditSelectBufCache {
    pub fn init(select_mode: u8, screen_coords: Vec<Option<[f32; 2]>>) -> Self {
        let n = screen_coords.len();
        Self { select_mode, screen_coords, select_bitmap: vec![false; n] }
    }
    pub fn clear_bitmap(&mut self) {
        self.select_bitmap.iter_mut().for_each(|b| *b = false);
    }
    pub fn check_and_select_in_rect(&mut self, rect: Rect) -> usize {
        let mut count = 0;
        for (coord, mark) in
            self.screen_coords.iter().zip(self.select_bitmap.iter_mut())
        {
            if coord.map_or(false, |p| rect.contains(p)) && !*mark {
                *mark = true;
                count += 1;
            }
        }
        count
    }
}

/// Mesh element selection honoring the active select-mode mask.
pub fn mesh_select_apply_op(
    verts: &mut [Selectable],
    edges: &mut [Selectable],
    faces: &mut [Selectable],
    select_mode: u8,
    op: SelectOp,
    inside: &dyn Fn(&Selectable) -> bool,
) -> bool {
    let mut changed = false;
    if select_mode & SCE_SELECT_VERTEX != 0 {
        changed |= apply_select_op(verts, op, inside);
    }
    if select_mode & SCE_SELECT_EDGE != 0 {
        changed |= apply_select_op(edges, op, inside);
    }
    if select_mode & SCE_SELECT_FACE != 0 {
        changed |= apply_select_op(faces, op, inside);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<Selectable> {
        vec![
            Selectable::new("A", [10.0, 10.0]),
            Selectable::new("B", [50.0, 50.0]),
            Selectable::new("C", [90.0, 90.0]),
        ]
    }

    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 6);
        let circle = operator_by_idname("VIEW3D_OT_select_circle").unwrap();
        assert!(circle.properties.iter().any(|p| p.identifier == "radius"));
        assert_eq!(SelectOp::from_value(3), Some(SelectOp::Set));
        assert_eq!(SELECT_MODE_ITEMS.len(), 5);
        assert_eq!(SELECT_MODE_SIMPLE_ITEMS.len(), 3);
    }

    #[test]
    fn box_set_and_subtract() {
        let mut it = items();
        it[2].selected = true;
        assert!(box_select(
            &mut it,
            Rect::from_corners([0.0, 0.0], [60.0, 60.0]),
            SelectOp::Set
        ));
        assert!(it[0].selected && it[1].selected && !it[2].selected);
        assert!(box_select(
            &mut it,
            Rect::from_corners([0.0, 0.0], [20.0, 20.0]),
            SelectOp::Sub
        ));
        assert!(!it[0].selected && it[1].selected);
    }

    #[test]
    fn lasso_and_circle() {
        let mut it = items();
        let path = [[0.0, 0.0], [60.0, 0.0], [60.0, 60.0], [0.0, 60.0]];
        assert!(lasso_select(&mut it, &path, SelectOp::Set));
        assert!(it[0].selected && it[1].selected && !it[2].selected);
        assert!(circle_select(&mut it, [90.0, 90.0], 5.0, SelectOp::Add));
        assert!(it[2].selected);
        assert!(edge_inside_circle([0.0, 0.0], [10.0, 0.0], [5.0, 1.0], 2.0));
    }

    #[test]
    fn pick_and_menu() {
        let mut it = items();
        it[0].depth = 2.0;
        it[1].depth = 1.0;
        let (changed, active, hits) =
            mouse_pick(&mut it, [30.0, 30.0], 40.0, PickParams::default(), false);
        assert!(changed);
        assert_eq!(active, Some(1));
        assert_eq!(select_menu_items(&it, &hits).len(), 2);
        assert_eq!(ed_view3d_select_dist_px(2.0), 150.0);
        assert_eq!(select_menu_get_name(false, true, false, false), "Deselect Object");
    }

    #[test]
    fn xor_and_and_ops() {
        let mut it = items();
        it[0].selected = true;
        apply_select_op(&mut it, SelectOp::Xor, |i| i.name != "C");
        assert!(!it[0].selected && it[1].selected);
        apply_select_op(&mut it, SelectOp::And, |i| i.name == "B");
        assert!(it[1].selected && !it[2].selected);
        let mut cache = EditSelectBufCache::init(
            SCE_SELECT_VERTEX,
            vec![Some([1.0, 1.0]), Some([50.0, 50.0]), None],
        );
        assert_eq!(
            cache.check_and_select_in_rect(Rect::from_corners([0.0, 0.0], [10.0, 10.0])),
            1
        );
    }
}
