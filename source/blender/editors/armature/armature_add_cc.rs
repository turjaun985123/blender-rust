// Adding bones: primitive add, click-extrude, extrude, duplicate (with
// constraint/custom-shape reference remapping), symmetrize, subdivide.
// RNA/depsgraph/notifier side effects are recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/armature_add.cc";
pub const ORIGINAL_LINES: u32 = 2198;
pub const STATUS: &str =
    "written-partial: full constraint-type remap matrix, custom bone shape \
     transform baking, pose-channel copy internals and cursor/view \
     placement recorded as actions/inputs";

pub mod flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const ROOTSEL: u32 = 1 << 1;
    pub const TIPSEL: u32 = 1 << 2;
    pub const CONNECTED: u32 = 1 << 4;
    pub const HIDDEN_A: u32 = 1 << 10;
    pub const RELATIVE_PARENTING: u32 = 1 << 18;
    pub const SELECT_MASK: u32 = SELECTED | ROOTSEL | TIPSEL;
}
use flag::*;
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 2;

#[derive(Clone, Debug, PartialEq)]
pub struct EditBone {
    pub name: String,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub parent: Option<usize>,
    pub flag: u32,
    pub rad_head: f32,
    pub rad_tail: f32,
    pub collections: Vec<String>,
    pub color: Option<[f32; 3]>,
    /// Pose-channel constraint subtargets owned by this bone.
    pub constraints: Vec<Constraint>,
}
impl EditBone {
    pub fn new(name: &str, head: [f32; 3], tail: [f32; 3]) -> Self {
        Self { name: name.into(), head, tail, roll: 0.0, parent: None, flag: 0,
               rad_head: 0.1, rad_tail: 0.1, collections: vec![], color: None,
               constraints: vec![] }
    }
    pub fn selected(&self) -> bool { self.flag & SELECTED != 0 }
    pub fn visible(&self) -> bool { self.flag & HIDDEN_A == 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintKind {
    Action, Kinematic, LocRot, Transform, TrackTo, LockTrack, DampTrack,
    Shrinkwrap, Other,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Constraint {
    pub kind: ConstraintKind,
    /// Subtarget bone name on the same object, if any.
    pub subtarget: Option<String>,
    /// Track axis for track-family constraints (0..5 = +X,-X,+Y,-Y,+Z,-Z).
    pub track_axis: i32,
    /// Head/tail factor for action/kinematic style constraints.
    pub headtail: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    TagDepsgraph,
    NotifyRename,
    SetActiveBone { name: String },
    CopyPoseChannel { from: String, to: String },
    RemapCustomShape { bone: String },
    Report { message: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32,
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Extrude to Cursor", idname: "ARMATURE_OT_click_extrude",
        description: "Create a new bone going from the last selected joint to the mouse position",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO | OPTYPE_DEPENDS_ON_CURSOR },
    OperatorDef { name: "Duplicate Selected Bone(s)", idname: "ARMATURE_OT_duplicate",
        description: "Make copies of the selected bones within the same armature",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO },
    OperatorDef { name: "Duplicate and Rename", idname: "ARMATURE_OT_duplicate_rename",
        description: "Duplicate selected bones and rename them",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO },
    OperatorDef { name: "Symmetrize", idname: "ARMATURE_OT_symmetrize",
        description: "Enforce symmetry, make copies of the selection or use existing",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO },
    OperatorDef { name: "Extrude", idname: "ARMATURE_OT_extrude",
        description: "Create new bones from the selected joints",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO },
    OperatorDef { name: "Add Bone", idname: "ARMATURE_OT_bone_primitive_add",
        description: "Add a new bone located at the 3D cursor",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO },
    OperatorDef { name: "Subdivide", idname: "ARMATURE_OT_subdivide",
        description: "Break selected bones into chains of smaller bones",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO },
];
/// Symmetrize `direction` enum: (value, identifier, label).
pub const SYMMETRIZE_DIRECTION_ITEMS: &[(i32, &str, &str)] = &[
    (-1, "NEGATIVE_X", "-X to +X"),
    (1, "POSITIVE_X", "+X to -X"),
];
/// Primitive-add `align` / `space` enums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoneAlign { Up = 0, Axes = 1, Cursor3d = 2, View3d = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoneSpace { Object = 0, World = 1 }

pub fn unique_name(bones: &[EditBone], name: &str) -> String {
    if !bones.iter().any(|b| b.name == name) { return name.to_string(); }
    let (stem, mut num) = match name.rsplit_once('.') {
        Some((s, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) =>
            (s.to_string(), n.parse::<u32>().unwrap_or(0)),
        _ => (name.to_string(), 0),
    };
    loop {
        num += 1;
        let cand = format!("{stem}.{num:03}");
        if !bones.iter().any(|b| b.name == cand) { return cand; }
    }
}

/// `ED_armature_ebone_add`: append a bone with a unique name; the new
/// bone becomes active and solely selected.
pub fn ed_armature_ebone_add(bones: &mut Vec<EditBone>, name: &str,
                             head: [f32; 3], tail: [f32; 3]) -> usize {
    for b in bones.iter_mut() { b.flag &= !SELECT_MASK; }
    let mut bone = EditBone::new(&unique_name(bones, name), head, tail);
    bone.flag = SELECT_MASK;
    bones.push(bone);
    bones.len() - 1
}

/// `add_points_bone`: bone between two points in armature space.
pub fn add_points_bone(bones: &mut Vec<EditBone>, head: [f32; 3], tail: [f32; 3]) -> usize {
    ed_armature_ebone_add(bones, "Bone", head, tail)
}

/// `ED_armature_ebone_add_primitive`: one bone at the cursor; direction
/// from the align mode (up = +Z, axes/cursor/view supplied by caller as
/// a unit direction), length 1 in object space scaled by `scale`.
pub fn ed_armature_ebone_add_primitive(bones: &mut Vec<EditBone>, cursor: [f32; 3],
                                       align: BoneAlign, direction: [f32; 3],
                                       scale: f32) -> usize {
    let dir = match align {
        BoneAlign::Up => [0.0, 0.0, 1.0],
        _ => {
            let l = (direction[0].powi(2) + direction[1].powi(2) + direction[2].powi(2)).sqrt();
            if l == 0.0 { [0.0, 0.0, 1.0] }
            else { [direction[0]/l, direction[1]/l, direction[2]/l] }
        }
    };
    let tail = [cursor[0] + dir[0]*scale, cursor[1] + dir[1]*scale, cursor[2] + dir[2]*scale];
    ed_armature_ebone_add(bones, "Bone", cursor, tail)
}

/// `armature_click_extrude_exec`: new bone from the active bone's
/// selected joint (tip preferred, else root, else a fresh bone at the
/// cursor) to the cursor point. Parenting: tip extrude parents to the
/// active bone connected; root extrude takes its parent unconnected.
pub fn armature_click_extrude_exec(bones: &mut Vec<EditBone>, active: Option<usize>,
                                   cursor: [f32; 3]) -> Option<usize> {
    let Some(act) = active.filter(|i| *i < bones.len()) else {
        return Some(ed_armature_ebone_add(bones, "Bone", cursor,
                                          [cursor[0], cursor[1], cursor[2] + 1.0]));
    };
    let (head, parent, connected) = if bones[act].flag & TIPSEL != 0 || bones[act].selected() {
        (bones[act].tail, Some(act), true)
    } else if bones[act].flag & ROOTSEL != 0 {
        (bones[act].head, bones[act].parent, false)
    } else {
        (bones[act].tail, Some(act), true)
    };
    if head == cursor { return None; } // zero-length bone refused
    let idx = ed_armature_ebone_add(bones, "Bone", head, cursor);
    bones[idx].parent = parent;
    if connected { bones[idx].flag |= CONNECTED; }
    Some(idx)
}

/// `track_axis_x_swap`: mirroring flips the X track axis sign.
pub fn track_axis_x_swap(axis: i32) -> i32 {
    match axis { 0 => 1, 1 => 0, other => other }
}

/// `update_duplicate_subtarget` and friends: after duplication, a
/// constraint subtarget that named a duplicated bone is remapped to the
/// copy; track-family constraints on mirrored copies swap their X axis.
pub fn update_duplicate_constraint_settings(bone: &mut EditBone,
                                            name_map: &[(String, String)],
                                            mirrored: bool) {
    for con in bone.constraints.iter_mut() {
        if let Some(sub) = &con.subtarget {
            if let Some((_, new)) = name_map.iter().find(|(old, _)| old == sub) {
                con.subtarget = Some(new.clone());
            }
        }
        if mirrored && matches!(con.kind, ConstraintKind::TrackTo
            | ConstraintKind::LockTrack | ConstraintKind::DampTrack) {
            con.track_axis = track_axis_x_swap(con.track_axis);
        }
    }
}

/// `ED_armature_ebone_copy` / `duplicateEditBone`: copy one bone under a
/// new unique name, keeping parent only if the parent is also copied
/// (handled by the caller through `parent_map`).
pub fn duplicate_edit_bone(bones: &mut Vec<EditBone>, src: usize,
                           name: Option<&str>) -> usize {
    let mut copy = bones[src].clone();
    copy.name = unique_name(bones, name.unwrap_or(&bones[src].name.clone()));
    bones.push(copy);
    bones.len() - 1
}

/// `armature_duplicate_selected`: duplicate every selected bone;
/// parent links among the copies are preserved, links to unselected
/// parents are dropped; originals are deselected, copies selected.
/// Constraint subtargets are remapped through the name map.
pub fn armature_duplicate_selected(bones: &mut Vec<EditBone>) -> (Vec<usize>, Vec<Action>) {
    let selected: Vec<usize> = bones.iter().enumerate()
        .filter(|(_, b)| b.selected() && b.visible()).map(|(i, _)| i).collect();
    let mut index_map: Vec<(usize, usize)> = Vec::new();
    let mut name_map: Vec<(String, String)> = Vec::new();
    for &src in &selected {
        let dst = duplicate_edit_bone(bones, src, None);
        name_map.push((bones[src].name.clone(), bones[dst].name.clone()));
        index_map.push((src, dst));
    }
    let mut actions = Vec::new();
    for &(src, dst) in &index_map {
        bones[dst].parent = bones[src].parent
            .and_then(|p| index_map.iter().find(|(s, _)| *s == p).map(|(_, d)| *d));
        if bones[dst].parent.is_none() { bones[dst].flag &= !CONNECTED; }
        let mut copy = bones[dst].clone();
        update_duplicate_constraint_settings(&mut copy, &name_map, false);
        bones[dst].constraints = copy.constraints;
        actions.push(Action::CopyPoseChannel {
            from: bones[src].name.clone(), to: bones[dst].name.clone() });
        actions.push(Action::RemapCustomShape { bone: bones[dst].name.clone() });
    }
    for b in bones.iter_mut() { b.flag &= !SELECT_MASK; }
    for &(_, dst) in &index_map { bones[dst].flag |= SELECT_MASK; }
    actions.push(Action::TagDepsgraph);
    (index_map.iter().map(|(_, d)| *d).collect(), actions)
}

/// Mirrored name for symmetrize (side flip); None when no side marker.
pub fn mirrored_name(name: &str) -> Option<String> {
    for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L"),
                   (".l", ".r"), (".r", ".l"), ("Left", "Right"), ("Right", "Left")] {
        if let Some(stem) = name.strip_suffix(a) { return Some(format!("{stem}{b}")); }
    }
    for (a, b) in [("L.", "R."), ("R.", "L."), ("L_", "R_"), ("R_", "L_")] {
        if let Some(stem) = name.strip_prefix(a) { return Some(format!("{b}{stem}")); }
    }
    None
}

fn mirror_bone_geometry(dst: &mut EditBone, src: &EditBone, copy_colors: bool) {
    dst.head = [-src.head[0], src.head[1], src.head[2]];
    dst.tail = [-src.tail[0], src.tail[1], src.tail[2]];
    dst.roll = -src.roll;
    dst.rad_head = src.rad_head;
    dst.rad_tail = src.rad_tail;
    dst.collections = src.collections.clone();
    if copy_colors { dst.color = src.color; }
    dst.constraints = src.constraints.clone();
}

/// `armature_symmetrize_exec`: for each selected bone on the source side
/// of X (direction -1: -X to +X, +1: +X to -X), create or overwrite its
/// mirrored counterpart with mirrored geometry; parents are remapped to
/// the counterpart's mirror when that exists. Center bones (no side
/// marker or head on the axis) are skipped.
pub fn armature_symmetrize_exec(bones: &mut Vec<EditBone>, direction: i32,
                                copy_bone_colors: bool) -> (usize, Vec<Action>) {
    let sources: Vec<usize> = bones.iter().enumerate()
        .filter(|(_, b)| b.selected() && b.visible())
        .filter(|(_, b)| if direction < 0 { b.head[0] < 0.0 } else { b.head[0] > 0.0 })
        .filter(|(_, b)| mirrored_name(&b.name).is_some())
        .map(|(i, _)| i).collect();
    let mut made = 0;
    let mut actions = Vec::new();
    for src in sources {
        let mirror = mirrored_name(&bones[src].name).unwrap();
        let src_clone = bones[src].clone();
        let dst = match bones.iter().position(|b| b.name == mirror) {
            Some(i) => i,
            None => {
                bones.push(EditBone::new(&mirror, [0.0; 3], [0.0; 3]));
                bones.len() - 1
            }
        };
        mirror_bone_geometry(&mut bones[dst], &src_clone, copy_bone_colors);
        // Parent: mirror of the source parent if it exists, else source parent.
        bones[dst].parent = src_clone.parent.and_then(|p| {
            mirrored_name(&bones[p].name)
                .and_then(|m| bones.iter().position(|b| b.name == m))
                .or(Some(p))
        });
        if src_clone.flag & CONNECTED != 0 && bones[dst].parent.is_some() {
            bones[dst].flag |= CONNECTED;
        }
        let name_map = vec![(src_clone.name.clone(), mirror.clone())];
        let mut copy = bones[dst].clone();
        update_duplicate_constraint_settings(&mut copy, &name_map, true);
        bones[dst].constraints = copy.constraints;
        actions.push(Action::CopyPoseChannel { from: src_clone.name, to: mirror });
        made += 1;
    }
    if made > 0 { actions.push(Action::TagDepsgraph); }
    (made, actions)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtrudePoint { Skip, Tip, Root }

/// `armature_extrude_exec`: tip-selected (or fully selected) bones
/// extrude a connected child from the tip; root-only-selected bones
/// extrude a new parent-side bone from the root (taking over the
/// original's parent, original reparented connected). Forked mode adds
/// a second, mirrored child. New bones end selected, originals not.
pub fn armature_extrude_exec(bones: &mut Vec<EditBone>, forked: bool) -> Vec<usize> {
    // Connected root selection under a tip-selected parent is redundant.
    for i in 0..bones.len() {
        if bones[i].visible() && bones[i].flag & ROOTSEL != 0 && bones[i].flag & CONNECTED != 0 {
            if let Some(p) = bones[i].parent {
                if bones[p].flag & TIPSEL != 0 { bones[i].flag &= !ROOTSEL; }
            }
        }
    }
    let plan: Vec<(usize, ExtrudePoint)> = bones.iter().enumerate()
        .filter(|(_, b)| b.visible())
        .filter_map(|(i, b)| {
            if b.flag & (TIPSEL | SELECTED) != 0 { Some((i, ExtrudePoint::Tip)) }
            else if b.flag & ROOTSEL != 0 {
                match b.parent {
                    Some(p) if bones[p].flag & TIPSEL != 0 => None,
                    _ => Some((i, ExtrudePoint::Root)),
                }
            } else { None }
        }).collect();
    let mut created = Vec::new();
    for (src, point) in plan {
        let variants = if forked && point == ExtrudePoint::Tip { 2 } else { 1 };
        for v in 0..variants {
            let src_bone = bones[src].clone();
            let mut new = EditBone::new(&unique_name(bones, &src_bone.name),
                                        src_bone.tail, src_bone.tail);
            new.collections = src_bone.collections.clone();
            new.rad_head = src_bone.rad_tail;
            new.rad_tail = src_bone.rad_tail;
            match point {
                ExtrudePoint::Tip => {
                    new.head = src_bone.tail;
                    new.tail = src_bone.tail;
                    new.parent = Some(src);
                    new.flag = (src_bone.flag & (TIPSEL | RELATIVE_PARENTING)) | CONNECTED;
                    if v == 1 { // forked twin starts mirrored in X
                        new.head[0] = -new.head[0];
                        new.tail[0] = -new.tail[0];
                    }
                }
                ExtrudePoint::Root => {
                    new.head = src_bone.head;
                    new.tail = src_bone.head;
                    new.parent = src_bone.parent;
                    new.flag = src_bone.flag & ROOTSEL;
                }
                ExtrudePoint::Skip => unreachable!(),
            }
            bones.push(new);
            let idx = bones.len() - 1;
            if point == ExtrudePoint::Root {
                bones[src].parent = Some(idx);
                bones[src].flag |= CONNECTED;
            }
            created.push(idx);
        }
    }
    for b in bones.iter_mut() { b.flag &= !SELECT_MASK; }
    for &i in &created { bones[i].flag |= SELECT_MASK; }
    created
}

/// `armature_subdivide_exec`: split each selected bone into `cuts + 1`
/// connected segments, interpolating head positions and envelope radii;
/// children of the original move to the last segment.
pub fn armature_subdivide_exec(bones: &mut Vec<EditBone>, number_cuts: usize) -> Vec<usize> {
    let selected: Vec<usize> = bones.iter().enumerate()
        .filter(|(_, b)| b.selected() && b.visible()).map(|(i, _)| i).collect();
    let mut created = Vec::new();
    for src in selected {
        let mut last = src;
        for i in (2..=number_cuts + 1).rev() {
            let cut_ratio = 1.0 / i as f32;
            let keep = 1.0 - cut_ratio;
            let orig = bones[src].clone();
            let mut new = orig.clone();
            new.name = unique_name(bones, &orig.name);
            new.head = [orig.head[0]*cut_ratio + orig.tail[0]*keep,
                        orig.head[1]*cut_ratio + orig.tail[1]*keep,
                        orig.head[2]*cut_ratio + orig.tail[2]*keep];
            new.tail = orig.tail;
            new.rad_head = orig.rad_head * cut_ratio + orig.rad_tail * keep;
            new.flag |= CONNECTED;
            new.constraints = vec![]; // custom props cleared upstream too
            // Children of the bone being cut move to the new segment.
            let new_index = bones.len();
            for b in bones.iter_mut() {
                if b.parent == Some(src) { b.parent = Some(new_index); }
            }
            new.parent = Some(src);
            bones[src].tail = new.head;
            bones[src].rad_tail = new.rad_head;
            bones.push(new);
            last = bones.len() - 1;
            created.push(last);
        }
        let _ = last;
    }
    created
}

#[cfg(test)]
mod tests {
    use super::*;
    fn two_bones() -> Vec<EditBone> {
        let mut a = EditBone::new("arm.L", [-1.0,0.0,0.0], [-2.0,0.0,0.0]);
        a.flag = SELECT_MASK;
        a.constraints = vec![Constraint { kind: ConstraintKind::TrackTo,
            subtarget: Some("arm.L".into()), track_axis: 0, headtail: 0.0 }];
        let mut b = EditBone::new("hand.L", [-2.0,0.0,0.0], [-3.0,0.0,0.0]);
        b.parent = Some(0); b.flag = SELECT_MASK | CONNECTED;
        vec![a, b]
    }
    #[test]
    fn primitive_and_click_extrude() {
        let mut bones = vec![];
        let i = ed_armature_ebone_add_primitive(&mut bones, [0.0;3], BoneAlign::Up, [1.0,0.0,0.0], 2.0);
        assert_eq!(bones[i].tail, [0.0, 0.0, 2.0]);
        let j = armature_click_extrude_exec(&mut bones, Some(i), [1.0, 0.0, 2.0]).unwrap();
        assert_eq!(bones[j].parent, Some(i));
        assert!(bones[j].flag & CONNECTED != 0);
        assert_eq!(bones[j].head, [0.0, 0.0, 2.0]);
    }
    #[test]
    fn duplicate_preserves_internal_parents_and_remaps() {
        let mut bones = two_bones();
        let (copies, _) = armature_duplicate_selected(&mut bones);
        assert_eq!(copies.len(), 2);
        assert_eq!(bones[copies[1]].parent, Some(copies[0]));
        assert_eq!(bones[copies[0]].constraints[0].subtarget.as_deref(),
                   Some(bones[copies[0]].name.as_str()));
        assert!(bones[copies[0]].selected() && !bones[0].selected());
    }
    #[test]
    fn symmetrize_creates_mirror() {
        let mut bones = two_bones();
        let (made, _) = armature_symmetrize_exec(&mut bones, -1, true);
        assert_eq!(made, 2);
        let arm_r = bones.iter().find(|b| b.name == "arm.R").unwrap();
        assert_eq!(arm_r.head, [1.0, 0.0, 0.0]);
        assert_eq!(arm_r.constraints[0].track_axis, 1); // X axis swapped
        let hand_r = bones.iter().find(|b| b.name == "hand.R").unwrap();
        let arm_r_idx = bones.iter().position(|b| b.name == "arm.R").unwrap();
        assert_eq!(hand_r.parent, Some(arm_r_idx));
        // Wrong direction: nothing on +X selected originally... copies unselected.
        let (made2, _) = armature_symmetrize_exec(&mut bones, 1, true);
        assert_eq!(made2, 0);
    }
    #[test]
    fn extrude_tip_and_root() {
        let mut bones = two_bones();
        bones[1].flag = ROOTSEL; // root-only, parent tip-selected -> skipped
        let created = armature_extrude_exec(&mut bones, false);
        assert_eq!(created.len(), 1);
        assert_eq!(bones[created[0]].parent, Some(0));
        assert_eq!(bones[created[0]].head, [-2.0, 0.0, 0.0]);
        // Root extrude on a lone bone inserts a new parent.
        let mut lone = vec![EditBone::new("spine", [0.0;3], [0.0,1.0,0.0])];
        lone[0].flag = ROOTSEL;
        let created = armature_extrude_exec(&mut lone, false);
        assert_eq!(lone[0].parent, Some(created[0]));
        assert!(lone[0].flag & CONNECTED != 0);
    }
    #[test]
    fn subdivide_chain() {
        let mut bones = vec![EditBone::new("bone", [0.0;3], [0.0,3.0,0.0])];
        bones[0].flag = SELECT_MASK;
        bones[0].rad_head = 0.0; bones[0].rad_tail = 0.3;
        let mut child = EditBone::new("child", [0.0,3.0,0.0], [0.0,4.0,0.0]);
        child.parent = Some(0);
        bones.push(child);
        let created = armature_subdivide_exec(&mut bones, 2);
        assert_eq!(created.len(), 2);
        assert_eq!(bones[0].tail, [0.0, 1.0, 0.0]);
        // Segments tile [0,3] in thirds; the child ends on the tip segment.
        let mut tails: Vec<f32> = created.iter().map(|i| bones[*i].tail[1]).collect();
        tails.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(tails, vec![2.0, 3.0]);
        assert_eq!(bones[1].parent, Some(created[0]));
        assert_eq!(bones[created[0]].parent, Some(created[1]));
        assert_eq!(bones[created[1]].parent, Some(0));
        assert!((bones[0].rad_tail - 0.1).abs() < 1e-6);
    }
}
