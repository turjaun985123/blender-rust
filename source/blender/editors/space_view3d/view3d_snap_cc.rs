//! Rust equivalent of the 3D viewport snap operators: selection to
//! grid/cursor/active, and cursor to grid/selected/active/origin.
//! Logic runs over local stand-in objects; depsgraph, edit-mode
//! transverts, pose bones and notifiers are outside this file.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_snap.cc";
pub const ORIGINAL_LINES: u32 = 1275;
pub const STATUS: &str = "written-partial: depsgraph/context, edit-mode transvert creation, pose-bone/armature and tracking-bundle internals, notifiers/undo";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

#[derive(Debug, Clone, Copy)]
pub struct PropDef {
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub default: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: u32,
    pub poll: &'static str,
    pub exec: &'static str,
    pub properties: &'static [PropDef],
}

const NO_PROPS: &[PropDef] = &[];
const CURSOR_PROPS: &[PropDef] = &[
    PropDef {
        identifier: "use_offset", name: "Offset",
        description: "If the selection should be snapped as a whole or by each object center",
        default: true,
    },
    PropDef {
        identifier: "use_rotation", name: "Rotation",
        description: "If the selection should be rotated to match the cursor",
        default: false,
    },
];

const fn op(
    idname: &'static str, name: &'static str, description: &'static str,
    flags: u32, poll: &'static str, exec: &'static str,
    properties: &'static [PropDef],
) -> OperatorDef {
    OperatorDef { idname, name, description, flags, poll, exec, properties }
}

pub const OPERATORS: &[OperatorDef] = &[
    op("VIEW3D_OT_snap_selected_to_grid", "Snap Selection to Grid",
       "Snap selected item(s) to their nearest grid division",
       OPTYPE_REGISTER | OPTYPE_UNDO, "ED_operator_region_view3d_active",
       "snap_sel_to_grid_exec", NO_PROPS),
    op("VIEW3D_OT_snap_selected_to_cursor", "Snap Selection to Cursor",
       "Snap selected item(s) to the 3D cursor",
       OPTYPE_REGISTER | OPTYPE_UNDO, "ED_operator_view3d_active",
       "snap_selected_to_cursor_exec", CURSOR_PROPS),
    op("VIEW3D_OT_snap_selected_to_active", "Snap Selection to Active",
       "Snap selected item(s) to the active item",
       OPTYPE_REGISTER | OPTYPE_UNDO, "ED_operator_view3d_active",
       "snap_selected_to_active_exec", NO_PROPS),
    op("VIEW3D_OT_snap_cursor_to_grid", "Snap Cursor to Grid",
       "Snap 3D cursor to the nearest grid division",
       OPTYPE_REGISTER, "ED_operator_region_view3d_active",
       "snap_curs_to_grid_exec", NO_PROPS),
    op("VIEW3D_OT_snap_cursor_to_selected", "Snap Cursor to Selected",
       "Snap 3D cursor to the middle of the selected item(s)",
       OPTYPE_REGISTER, "ED_operator_view3d_active",
       "snap_curs_to_sel_exec", NO_PROPS),
    op("VIEW3D_OT_snap_cursor_to_active", "Snap Cursor to Active",
       "Snap 3D cursor to the active item",
       OPTYPE_REGISTER, "ED_operator_view3d_active",
       "snap_curs_to_active_exec", NO_PROPS),
    op("VIEW3D_OT_snap_cursor_to_center", "Snap Cursor to World Origin",
       "Snap 3D cursor to the world origin",
       OPTYPE_REGISTER, "ED_operator_view3d_active",
       "snap_curs_to_center_exec", NO_PROPS),
];

pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

// ---------------------------------------------------------------------------
// Vector helpers and stand-in scene types
// ---------------------------------------------------------------------------

pub type Vec3 = [f32; 3];

pub fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn scale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }

#[derive(Debug, Clone, PartialEq)]
pub struct SnapObject {
    pub name: String,
    pub location: Vec3,
    /// Euler rotation, radians.
    pub rotation: Vec3,
    pub selected: bool,
    pub is_active: bool,
    /// Local-space points (edit-mode vertices etc.), when applicable.
    pub points: Vec<Vec3>,
    pub point_selected: Vec<bool>,
}

impl SnapObject {
    pub fn new(name: &str, location: Vec3) -> Self {
        Self {
            name: name.to_string(), location, rotation: [0.0; 3],
            selected: false, is_active: false,
            points: Vec::new(), point_selected: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cursor {
    pub location: Vec3,
    pub rotation: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpStatus {
    Finished,
    Cancelled,
}

/// Round one coordinate to the nearest grid division. A non-positive
/// grid step leaves the value untouched.
pub fn snap_scalar_to_grid(value: f32, grid: f32) -> f32 {
    if grid <= 0.0 || !grid.is_finite() {
        return value;
    }
    grid * (0.5 + value / grid).floor()
}

pub fn snap_vec_to_grid(v: Vec3, grid: f32) -> Vec3 {
    [
        snap_scalar_to_grid(v[0], grid),
        snap_scalar_to_grid(v[1], grid),
        snap_scalar_to_grid(v[2], grid),
    ]
}

// ---------------------------------------------------------------------------
// Selection snapping
// ---------------------------------------------------------------------------

/// Snap every selected object center (and selected edit points, treated
/// as world offsets from the object origin) to the grid.
pub fn snap_selected_to_grid(objects: &mut [SnapObject], grid: f32) -> OpStatus {
    let mut any = false;
    for ob in objects.iter_mut().filter(|o| o.selected) {
        ob.location = snap_vec_to_grid(ob.location, grid);
        for (point, sel) in ob.points.iter_mut().zip(ob.point_selected.iter()) {
            if *sel {
                let world = add(ob.location, *point);
                *point = sub(snap_vec_to_grid(world, grid), ob.location);
            }
        }
        any = true;
    }
    if any { OpStatus::Finished } else { OpStatus::Cancelled }
}

/// Center of the selected objects (mean of locations).
pub fn selected_center(objects: &[SnapObject]) -> Option<Vec3> {
    let mut sum = [0.0; 3];
    let mut count = 0usize;
    for ob in objects.iter().filter(|o| o.selected) {
        sum = add(sum, ob.location);
        count += 1;
    }
    if count == 0 { None } else { Some(scale(sum, 1.0 / count as f32)) }
}

/// Move the selection to a target location. With `use_offset` the whole
/// selection keeps its relative layout around its center; without it
/// every selected object lands on the target. Optionally adopts the
/// target rotation for each object.
pub fn snap_selected_to_location_rotation(
    objects: &mut [SnapObject],
    target: Vec3,
    target_rotation: Option<Vec3>,
    use_offset: bool,
    use_rotation: bool,
) -> OpStatus {
    let Some(center) = selected_center(objects) else {
        return OpStatus::Cancelled;
    };
    let offset = sub(target, center);
    for ob in objects.iter_mut().filter(|o| o.selected) {
        if use_offset {
            ob.location = add(ob.location, offset);
        } else {
            ob.location = target;
        }
        if use_rotation {
            if let Some(rot) = target_rotation {
                ob.rotation = rot;
            }
        }
    }
    OpStatus::Finished
}

pub fn ed_view3d_snap_selected_to_location(
    objects: &mut [SnapObject],
    target: Vec3,
    use_offset: bool,
) -> OpStatus {
    snap_selected_to_location_rotation(objects, target, None, use_offset, false)
}

pub fn snap_selected_to_cursor(
    objects: &mut [SnapObject],
    cursor: &Cursor,
    use_offset: bool,
    use_rotation: bool,
) -> OpStatus {
    snap_selected_to_location_rotation(
        objects, cursor.location, Some(cursor.rotation), use_offset, use_rotation,
    )
}

/// Active object's center; with `select_only`, only when it is selected.
pub fn snap_calc_active_center(objects: &[SnapObject], select_only: bool) -> Option<Vec3> {
    objects
        .iter()
        .find(|o| o.is_active && (!select_only || o.selected))
        .map(|o| o.location)
}

pub fn snap_selected_to_active(objects: &mut [SnapObject]) -> (OpStatus, Option<&'static str>) {
    let Some(target) = snap_calc_active_center(objects, false) else {
        return (OpStatus::Cancelled, Some("No active element found!"));
    };
    // Upstream snaps without offset and without rotation here.
    let status = snap_selected_to_location_rotation(objects, target, None, false, false);
    (status, None)
}

// ---------------------------------------------------------------------------
// Cursor snapping
// ---------------------------------------------------------------------------

pub fn snap_cursor_to_grid(cursor: &mut Cursor, grid: f32) -> OpStatus {
    cursor.location = snap_vec_to_grid(cursor.location, grid);
    OpStatus::Finished
}

/// Midpoint of a set of points (tracking bundles upstream).
pub fn bundle_midpoint(points: &[Vec3]) -> Option<Vec3> {
    if points.is_empty() {
        return None;
    }
    let mut sum = [0.0; 3];
    for p in points {
        sum = add(sum, *p);
    }
    Some(scale(sum, 1.0 / points.len() as f32))
}

/// Cursor to the middle of the selection. Selected edit points, when
/// present on selected objects, contribute their world positions.
pub fn snap_cursor_to_selected(objects: &[SnapObject], cursor: &mut Cursor) -> OpStatus {
    let mut points: Vec<Vec3> = Vec::new();
    for ob in objects.iter().filter(|o| o.selected) {
        let mut used_points = false;
        for (point, sel) in ob.points.iter().zip(ob.point_selected.iter()) {
            if *sel {
                points.push(add(ob.location, *point));
                used_points = true;
            }
        }
        if !used_points {
            points.push(ob.location);
        }
    }
    match bundle_midpoint(&points) {
        Some(mid) => {
            cursor.location = mid;
            OpStatus::Finished
        }
        None => OpStatus::Cancelled,
    }
}

pub fn snap_cursor_to_active(objects: &[SnapObject], cursor: &mut Cursor) -> OpStatus {
    match snap_calc_active_center(objects, false) {
        Some(center) => {
            cursor.location = center;
            OpStatus::Finished
        }
        None => OpStatus::Cancelled,
    }
}

/// Cursor to world origin, rotation cleared.
pub fn snap_cursor_to_center(cursor: &mut Cursor) -> OpStatus {
    *cursor = Cursor::default();
    OpStatus::Finished
}

// ---------------------------------------------------------------------------
// Bounds utility
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}

impl Bounds {
    pub fn from_point(p: Vec3) -> Self {
        Self { min: p, max: p }
    }
    pub fn expand(&mut self, p: Vec3) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(p[i]);
            self.max[i] = self.max[i].max(p[i]);
        }
    }
    pub fn center(&self) -> Vec3 {
        scale(add(self.min, self.max), 0.5)
    }
}

/// Bounds of masked positions after a translation+uniform-scale transform
/// (the upstream version takes a full 4x4 matrix).
pub fn bounds_min_max_with_transform(
    translation: Vec3,
    uniform_scale: f32,
    positions: &[Vec3],
    mask: &[bool],
) -> Option<Bounds> {
    let mut bounds: Option<Bounds> = None;
    for (pos, keep) in positions.iter().zip(mask.iter()) {
        if !keep {
            continue;
        }
        let world = add(translation, scale(*pos, uniform_scale));
        match &mut bounds {
            Some(b) => b.expand(world),
            None => bounds = Some(Bounds::from_point(world)),
        }
    }
    bounds
}

/// World-space min/max of an edit object's selected points, folded into
/// running bounds. Returns whether anything contributed.
pub fn ed_view3d_minmax_verts(object: &SnapObject, bounds: &mut Option<Bounds>) -> bool {
    let mask: Vec<bool> = if object.point_selected.len() == object.points.len() {
        object.point_selected.clone()
    } else {
        vec![true; object.points.len()]
    };
    match bounds_min_max_with_transform(object.location, 1.0, &object.points, &mask) {
        Some(found) => {
            match bounds {
                Some(b) => {
                    b.expand(found.min);
                    b.expand(found.max);
                }
                None => *bounds = Some(found),
            }
            true
        }
        None => false,
    }
}

/// Recursive runtime-flag test over a pose-bone-like tree.
#[derive(Debug, Clone, Default)]
pub struct PoseBoneNode {
    pub runtime_flags: u32,
    pub children: Vec<PoseBoneNode>,
}

pub fn pose_bone_runtime_flag_test_recursive(node: &PoseBoneNode, flag: u32) -> bool {
    node.runtime_flags & flag != 0
        || node.children.iter().any(|c| pose_bone_runtime_flag_test_recursive(c, flag))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> Vec<SnapObject> {
        let mut a = SnapObject::new("A", [1.2, 2.6, -0.4]);
        a.selected = true;
        let mut b = SnapObject::new("B", [3.0, 0.0, 0.0]);
        b.selected = true;
        b.is_active = true;
        vec![a, b, SnapObject::new("C", [9.0, 9.0, 9.0])]
    }

    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 7);
        let cur = operator_by_idname("VIEW3D_OT_snap_selected_to_cursor").unwrap();
        assert_eq!(cur.properties.len(), 2);
        assert!(cur.properties[0].default);
        assert!(!cur.properties[1].default);
        assert_eq!(operator_by_idname("VIEW3D_OT_snap_cursor_to_grid").unwrap().flags, OPTYPE_REGISTER);
    }

    #[test]
    fn grid_snapping() {
        assert_eq!(snap_scalar_to_grid(1.2, 1.0), 1.0);
        assert_eq!(snap_scalar_to_grid(2.6, 1.0), 3.0);
        assert_eq!(snap_scalar_to_grid(-0.4, 1.0), 0.0);
        assert_eq!(snap_scalar_to_grid(1.2, 0.0), 1.2);
        let mut objects = scene();
        assert_eq!(snap_selected_to_grid(&mut objects, 1.0), OpStatus::Finished);
        assert_eq!(objects[0].location, [1.0, 3.0, 0.0]);
        assert_eq!(objects[2].location, [9.0, 9.0, 9.0]);
    }

    #[test]
    fn cursor_and_active() {
        let mut objects = scene();
        let mut cursor = Cursor { location: [0.0; 3], rotation: [0.1, 0.0, 0.0] };
        assert_eq!(snap_cursor_to_selected(&objects, &mut cursor), OpStatus::Finished);
        assert!((cursor.location[0] - 2.1).abs() < 1e-6);
        assert_eq!(snap_cursor_to_active(&objects, &mut cursor), OpStatus::Finished);
        assert_eq!(cursor.location, [3.0, 0.0, 0.0]);
        assert_eq!(snap_cursor_to_center(&mut cursor), OpStatus::Finished);
        assert_eq!(cursor, Cursor::default());
        let (status, err) = snap_selected_to_active(&mut objects);
        assert_eq!(status, OpStatus::Finished);
        assert!(err.is_none());
        assert_eq!(objects[0].location, [3.0, 0.0, 0.0]);
    }

    #[test]
    fn offset_preserves_layout() {
        let mut objects = scene();
        let cursor = Cursor { location: [10.0, 10.0, 10.0], rotation: [0.0; 3] };
        assert_eq!(snap_selected_to_cursor(&mut objects, &cursor, true, false), OpStatus::Finished);
        let delta = sub(objects[1].location, objects[0].location);
        assert!((delta[0] - 1.8).abs() < 1e-6);
    }

    #[test]
    fn bounds_and_pose_flags() {
        let mut ob = SnapObject::new("M", [1.0, 0.0, 0.0]);
        ob.points = vec![[0.0; 3], [2.0, 1.0, 0.0], [5.0, 5.0, 5.0]];
        ob.point_selected = vec![true, true, false];
        let mut bounds = None;
        assert!(ed_view3d_minmax_verts(&ob, &mut bounds));
        assert_eq!(bounds.unwrap().max, [3.0, 1.0, 0.0]);
        let tree = PoseBoneNode {
            runtime_flags: 0,
            children: vec![PoseBoneNode { runtime_flags: 4, children: vec![] }],
        };
        assert!(pose_bone_runtime_flag_test_recursive(&tree, 4));
        assert!(!pose_bone_runtime_flag_test_recursive(&tree, 2));
    }
}
