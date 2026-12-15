//! Edit-mode bone editing operators: recalculate/clear roll, fill between
//! joints, switch direction, align, split, delete, dissolve, hide/reveal.
//! Depsgraph/notifier side effects are recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/armature_edit.cc";
pub const ORIGINAL_LINES: u32 = 1624;
pub const STATUS: &str =
    "written-partial: view/cursor roll reference frames and delete \
     confirmation invoke recorded as inputs/actions";

pub mod flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const ROOTSEL: u32 = 1 << 1;
    pub const TIPSEL: u32 = 1 << 2;
    pub const CONNECTED: u32 = 1 << 4;
    pub const HIDDEN_P: u32 = 1 << 6;
    pub const HIDDEN_A: u32 = 1 << 10;
    pub const SELECT_MASK: u32 = SELECTED | ROOTSEL | TIPSEL;
}
use flag::*;
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

#[derive(Clone, Debug, PartialEq)]
pub struct EditBone {
    pub name: String,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub parent: Option<usize>,
    pub flag: u32,
}
impl EditBone {
    pub fn new(name: &str, head: [f32; 3], tail: [f32; 3]) -> Self {
        Self { name: name.into(), head, tail, roll: 0.0, parent: None, flag: 0 }
    }
    pub fn selected(&self) -> bool { self.flag & SELECTED != 0 }
    pub fn visible(&self) -> bool { self.flag & HIDDEN_A == 0 }
    pub fn editable(&self) -> bool { self.visible() }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    TagDepsgraph,
    NotifyPose,
    Report { message: String },
    ConfirmDelete { count: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32,
}
const fn op(name: &'static str, idname: &'static str, description: &'static str) -> OperatorDef {
    OperatorDef { name, idname, description, flag: OPTYPE_REGISTER | OPTYPE_UNDO }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("Recalculate Roll", "ARMATURE_OT_calculate_roll",
       "Automatically fix alignment of select bones' axes"),
    op("Clear Roll", "ARMATURE_OT_roll_clear", "Clear roll for selected bones"),
    op("Fill Between Joints", "ARMATURE_OT_fill",
       "Add bone between selected joint(s) and/or 3D cursor"),
    op("Switch Direction", "ARMATURE_OT_switch_direction",
       "Change the direction that a chain of bones points in (head and tail swap)"),
    op("Align Bones", "ARMATURE_OT_align",
       "Align selected bones to the active bone (or to their parent)"),
    op("Split", "ARMATURE_OT_split",
       "Split off selected bones from connected unselected bones"),
    op("Delete Selected Bone(s)", "ARMATURE_OT_delete",
       "Remove selected bones from the armature"),
    op("Dissolve Selected Bone(s)", "ARMATURE_OT_dissolve",
       "Dissolve selected bones from the armature"),
    op("Hide Selected", "ARMATURE_OT_hide",
       "Tag selected bones to not be visible in Edit Mode"),
    op("Reveal Hidden", "ARMATURE_OT_reveal", "Reveal all bones hidden in Edit Mode"),
];

fn sub(a: [f32;3], b: [f32;3]) -> [f32;3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn cross(a: [f32;3], b: [f32;3]) -> [f32;3] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn dot(a: [f32;3], b: [f32;3]) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn normalize(v: [f32;3]) -> [f32;3] {
    let l = dot(v, v).sqrt();
    if l == 0.0 { v } else { [v[0]/l, v[1]/l, v[2]/l] }
}

/// Bone basis [x, y, z]; Y along the bone, roll rotates X/Z around it.
pub fn bone_basis(bone: &EditBone) -> [[f32; 3]; 3] {
    let y = normalize(sub(bone.tail, bone.head));
    let reference = if y[2].abs() < 0.999 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let x0 = normalize(cross(y, reference));
    let z0 = cross(x0, y);
    let (s, c) = bone.roll.sin_cos();
    [[x0[0]*c + z0[0]*s, x0[1]*c + z0[1]*s, x0[2]*c + z0[2]*s], y,
     [z0[0]*c - x0[0]*s, z0[1]*c - x0[1]*s, z0[2]*c - x0[2]*s]]
}
/// Roll that makes the bone's X axis as close as possible to `target_x`
/// (projected perpendicular to the bone direction).
pub fn roll_for_target_x(bone: &EditBone, target_x: [f32; 3]) -> f32 {
    let y = normalize(sub(bone.tail, bone.head));
    let reference = if y[2].abs() < 0.999 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let x0 = normalize(cross(y, reference));
    let z0 = cross(x0, y);
    let mut t = sub(target_x, [y[0]*dot(target_x, y), y[1]*dot(target_x, y), y[2]*dot(target_x, y)]);
    if dot(t, t) < 1e-12 { return bone.roll; }
    t = normalize(t);
    dot(t, z0).atan2(dot(t, x0))
}

/// `eCalcRollTypes` / `prop_calc_roll_types`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalcRollType {
    TanPosX, TanPosZ, GlobalPosX, GlobalPosY, GlobalPosZ,
    TanNegX, TanNegZ, GlobalNegX, GlobalNegY, GlobalNegZ,
    Active, View, Cursor,
}
pub const CALC_ROLL_ITEMS: &[(CalcRollType, &str, &str)] = &[
    (CalcRollType::TanPosX, "POS_X", "Local +X Tangent"),
    (CalcRollType::TanPosZ, "POS_Z", "Local +Z Tangent"),
    (CalcRollType::GlobalPosX, "GLOBAL_POS_X", "Global +X Axis"),
    (CalcRollType::GlobalPosY, "GLOBAL_POS_Y", "Global +Y Axis"),
    (CalcRollType::GlobalPosZ, "GLOBAL_POS_Z", "Global +Z Axis"),
    (CalcRollType::TanNegX, "NEG_X", "Local -X Tangent"),
    (CalcRollType::TanNegZ, "NEG_Z", "Local -Z Tangent"),
    (CalcRollType::GlobalNegX, "GLOBAL_NEG_X", "Global -X Axis"),
    (CalcRollType::GlobalNegY, "GLOBAL_NEG_Y", "Global -Y Axis"),
    (CalcRollType::GlobalNegZ, "GLOBAL_NEG_Z", "Global -Z Axis"),
    (CalcRollType::Active, "ACTIVE", "Active Bone"),
    (CalcRollType::View, "VIEW", "View Axis"),
    (CalcRollType::Cursor, "CURSOR", "Cursor"),
];

/// Reference X direction for a roll type. Tangent types use the chain
/// direction (parent head -> child tail span) crossed with the bone;
/// view/cursor directions are supplied by the caller.
pub fn calc_roll_reference(bones: &[EditBone], index: usize, kind: CalcRollType,
                           active: Option<usize>, view_x: [f32; 3],
                           cursor_x: [f32; 3]) -> Option<[f32; 3]> {
    let bone = &bones[index];
    let tangent = {
        let start = bone.parent.map(|p| bones[p].head).unwrap_or(bone.head);
        let child_tail = bones.iter().find(|b| b.parent == Some(index))
            .map(|b| b.tail).unwrap_or(bone.tail);
        normalize(sub(child_tail, start))
    };
    let y = normalize(sub(bone.tail, bone.head));
    Some(match kind {
        CalcRollType::GlobalPosX => [1.0, 0.0, 0.0],
        CalcRollType::GlobalNegX => [-1.0, 0.0, 0.0],
        CalcRollType::GlobalPosY => [0.0, 1.0, 0.0],
        CalcRollType::GlobalNegY => [0.0, -1.0, 0.0],
        CalcRollType::GlobalPosZ => [0.0, 0.0, 1.0],
        CalcRollType::GlobalNegZ => [0.0, 0.0, -1.0],
        // Local +X tangent: X perpendicular to bone and chain tangent plane.
        CalcRollType::TanPosX => normalize(cross(y, tangent)),
        CalcRollType::TanNegX => { let v = normalize(cross(y, tangent)); [-v[0], -v[1], -v[2]] }
        CalcRollType::TanPosZ => normalize(cross(tangent, y)),
        CalcRollType::TanNegZ => { let v = normalize(cross(tangent, y)); [-v[0], -v[1], -v[2]] }
        CalcRollType::Active => bone_basis(&bones[active?])[0],
        CalcRollType::View => view_x,
        CalcRollType::Cursor => cursor_x,
    })
}

/// `armature_calc_roll_exec`.
pub fn armature_calc_roll_exec(bones: &mut [EditBone], kind: CalcRollType,
                               active: Option<usize>, view_x: [f32; 3],
                               cursor_x: [f32; 3]) -> usize {
    let mut changed = 0;
    for i in 0..bones.len() {
        if !bones[i].selected() || !bones[i].editable() { continue; }
        if let Some(reference) = calc_roll_reference(bones, i, kind, active, view_x, cursor_x) {
            if dot(reference, reference) > 0.0 {
                bones[i].roll = roll_for_target_x(&bones[i].clone(), reference);
                changed += 1;
            }
        }
    }
    changed
}

/// `armature_roll_clear_exec`.
pub fn armature_roll_clear_exec(bones: &mut [EditBone]) -> usize {
    let mut changed = 0;
    for b in bones.iter_mut() {
        if b.selected() && b.editable() { b.roll = 0.0; changed += 1; }
    }
    changed
}

/// `chains_find_tips`: bones whose tail has no connected child — chain
/// ends, used by fill.
pub fn chains_find_tips(bones: &[EditBone]) -> Vec<usize> {
    bones.iter().enumerate()
        .filter(|(i, _)| !bones.iter().any(|b| b.parent == Some(*i) && b.flag & CONNECTED != 0))
        .map(|(i, _)| i).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint { pub co: [f32; 3], pub bone: Option<usize>, pub is_tail: bool }

/// `armature_fill_bones_exec`: connect selected joints pairwise with new
/// bones. With exactly one joint, connect it to the 3D cursor. New bones
/// parent to the joint's bone when starting at its tail (connected).
pub fn armature_fill_bones_exec(bones: &mut Vec<EditBone>, cursor: [f32; 3]) -> Vec<usize> {
    let mut joints: Vec<Joint> = Vec::new();
    for (i, b) in bones.iter().enumerate() {
        if !b.visible() { continue; }
        if b.flag & ROOTSEL != 0
            && !matches!(b.parent, Some(p) if bones[p].flag & TIPSEL != 0
                         && b.flag & CONNECTED != 0) {
            joints.push(Joint { co: b.head, bone: Some(i), is_tail: false });
        }
        if b.flag & TIPSEL != 0 {
            joints.push(Joint { co: b.tail, bone: Some(i), is_tail: true });
        }
    }
    if joints.len() == 1 {
        joints.push(Joint { co: cursor, bone: None, is_tail: false });
    }
    let mut created = Vec::new();
    for pair in joints.chunks(2) {
        if pair.len() < 2 || pair[0].co == pair[1].co { continue; }
        let mut new = EditBone::new("Bone", pair[0].co, pair[1].co);
        new.name = unique_name(bones, "Bone");
        if pair[0].is_tail {
            new.parent = pair[0].bone;
            new.flag = CONNECTED | SELECT_MASK;
        } else {
            new.flag = SELECT_MASK;
        }
        bones.push(new);
        created.push(bones.len() - 1);
    }
    created
}

pub fn unique_name(bones: &[EditBone], name: &str) -> String {
    if !bones.iter().any(|b| b.name == name) { return name.to_string(); }
    let mut n = 0;
    loop {
        n += 1;
        let cand = format!("{name}.{n:03}");
        if !bones.iter().any(|b| b.name == cand) { return cand; }
    }
}

/// `armature_switch_direction_exec`: reverse each selected chain: head
/// and tail swap, parent links invert along the chain, roll flips so
/// the bone frame stays consistent (roll += pi, normalized).
pub fn armature_switch_direction_exec(bones: &mut [EditBone]) -> usize {
    // Chain heads: selected bones whose parent is not selected.
    let heads: Vec<usize> = bones.iter().enumerate()
        .filter(|(_, b)| b.selected() && b.editable())
        .filter(|(_, b)| !matches!(b.parent, Some(p) if bones[p].selected()))
        .map(|(i, _)| i).collect();
    let mut changed = 0;
    for head in heads {
        // Collect the selected chain downward (first selected child path;
        // branching selected children each form their own reversal).
        let mut chain = vec![head];
        let mut cur = head;
        loop {
            let children: Vec<usize> = bones.iter().enumerate()
                .filter(|(_, b)| b.parent == Some(cur) && b.selected())
                .map(|(i, _)| i).collect();
            if children.len() != 1 { break; }
            cur = children[0];
            chain.push(cur);
        }
        let old_parent = bones[head].parent;
        let old_connected = bones[head].flag & CONNECTED != 0;
        for &i in &chain {
            let b = &mut bones[i];
            std::mem::swap(&mut b.head, &mut b.tail);
            b.roll = normalize_angle(b.roll + std::f32::consts::PI);
            changed += 1;
        }
        for w in chain.windows(2) {
            bones[w[0]].parent = Some(w[1]);
            bones[w[0]].flag |= CONNECTED;
        }
        let tip = *chain.last().unwrap();
        bones[tip].parent = old_parent;
        if old_connected && old_parent.is_some() {
            bones[tip].flag |= CONNECTED;
            // Keep the joint glued: tip bone head (old tail) stays.
        } else {
            bones[tip].flag &= !CONNECTED;
        }
        // Unselected children of the old tip now hang off the new tip end:
        // they keep pointing at the same bone, disconnected if needed.
    }
    changed
}

pub fn normalize_angle(mut a: f32) -> f32 {
    while a > std::f32::consts::PI { a -= 2.0 * std::f32::consts::PI; }
    while a <= -std::f32::consts::PI { a += 2.0 * std::f32::consts::PI; }
    a
}

/// `fix_connected_bone`: a connected bone's head snaps to its parent tail.
pub fn fix_connected_bone(bones: &mut [EditBone], index: usize) {
    if bones[index].flag & CONNECTED != 0 {
        if let Some(p) = bones[index].parent {
            bones[index].head = bones[p].tail;
        }
    }
}
pub fn fix_editbone_connected_children(bones: &mut [EditBone], parent: usize) {
    for i in 0..bones.len() {
        if bones[i].parent == Some(parent) { fix_connected_bone(bones, i); }
    }
}

/// `bone_align_to_bone` + `armature_align_bones_exec`: selected bones
/// take the active bone's roll (or their parent's when no active /
/// `align_to_parent`), keeping their own direction.
pub fn armature_align_bones_exec(bones: &mut [EditBone], active: Option<usize>) -> usize {
    let mut changed = 0;
    for i in 0..bones.len() {
        if !bones[i].selected() || !bones[i].editable() || Some(i) == active { continue; }
        let reference_bone = match active {
            Some(a) => Some(a),
            None => bones[i].parent,
        };
        if let Some(r) = reference_bone {
            let target_x = bone_basis(&bones[r].clone())[0];
            bones[i].roll = roll_for_target_x(&bones[i].clone(), target_x);
            changed += 1;
        }
    }
    changed
}

/// `armature_split_exec`: disconnect selected bones from unselected
/// parents and unselected children from selected parents, so the
/// selection can move independently.
pub fn armature_split_exec(bones: &mut [EditBone]) -> usize {
    let mut changed = 0;
    for i in 0..bones.len() {
        if bones[i].flag & CONNECTED == 0 { continue; }
        if let Some(p) = bones[i].parent {
            if bones[i].selected() != bones[p].selected() {
                bones[i].flag &= !CONNECTED;
                changed += 1;
            }
        }
    }
    changed
}

fn remove_bones(bones: &mut Vec<EditBone>, remove: &[bool],
                reparent_to_grandparent: bool) -> usize {
    let mut remap: Vec<Option<usize>> = vec![None; bones.len()];
    let mut kept: Vec<EditBone> = Vec::new();
    for (i, b) in bones.iter().enumerate() {
        if !remove[i] {
            remap[i] = Some(kept.len());
            kept.push(b.clone());
        }
    }
    let removed = bones.len() - kept.len();
    // Resolve each kept bone's parent through removed ancestors.
    let old: Vec<EditBone> = bones.clone();
    for (new_i, b) in kept.iter_mut().enumerate() {
        let old_i = remap.iter().position(|r| *r == Some(new_i)).unwrap();
        let mut parent = old[old_i].parent;
        let mut connected = b.flag & CONNECTED != 0;
        while let Some(p) = parent {
            if !remove[p] { break; }
            if reparent_to_grandparent {
                parent = old[p].parent;
                // Dissolved joint: head stays where it was, so the bone
                // can only stay connected if it now meets the new parent.
                connected = false;
            } else {
                parent = None;
                connected = false;
            }
        }
        b.parent = parent.and_then(|p| remap[p]);
        if b.parent.is_none() || !connected { b.flag &= !CONNECTED; }
    }
    *bones = kept;
    removed
}

/// `armature_delete_selected_exec`: remove selected editable bones;
/// children lose their parent. Invoke asks for confirmation first.
pub fn armature_delete_selected_exec(bones: &mut Vec<EditBone>) -> (usize, Vec<Action>) {
    let remove: Vec<bool> = bones.iter().map(|b| b.selected() && b.editable()).collect();
    let removed = remove_bones(bones, &remove, false);
    let actions = if removed > 0 { vec![Action::TagDepsgraph, Action::NotifyPose] } else { vec![] };
    (removed, actions)
}
pub fn armature_delete_selected_invoke(bones: &[EditBone]) -> Action {
    Action::ConfirmDelete {
        count: bones.iter().filter(|b| b.selected() && b.editable()).count() }
}

/// `armature_dissolve_selected_exec`: remove selected bones but keep the
/// chain: children reparent to the dissolved bone's parent, and a
/// dissolved bone between parent and single connected child stretches
/// the parent tail to the child's head when joints coincide.
pub fn armature_dissolve_selected_exec(bones: &mut Vec<EditBone>) -> (usize, Vec<Action>) {
    // Stretch parents over dissolved bones whose child is connected.
    for i in 0..bones.len() {
        if !(bones[i].selected() && bones[i].editable()) { continue; }
        if let Some(p) = bones[i].parent {
            if !bones[p].selected() {
                let child = bones.iter().position(|b| b.parent == Some(i)
                    && b.flag & CONNECTED != 0 && !b.selected());
                if let Some(c) = child {
                    bones[p].tail = bones[c].head;
                    bones[c].flag |= CONNECTED;
                }
            }
        }
    }
    let remove: Vec<bool> = bones.iter().map(|b| b.selected() && b.editable()).collect();
    // Reconnect children whose head now meets the grandparent tail.
    let mut reconnect: Vec<String> = Vec::new();
    for (i, b) in bones.iter().enumerate() {
        if remove[i] { continue; }
        let mut parent = b.parent;
        while let Some(p) = parent {
            if !remove[p] {
                if b.head == bones[p].tail { reconnect.push(b.name.clone()); }
                break;
            }
            parent = bones[p].parent;
        }
    }
    let removed = remove_bones(bones, &remove, true);
    for b in bones.iter_mut() {
        if reconnect.contains(&b.name) && b.parent.is_some() {
            b.flag |= CONNECTED;
        }
    }
    let actions = if removed > 0 { vec![Action::TagDepsgraph, Action::NotifyPose] } else { vec![] };
    (removed, actions)
}

/// `armature_hide_exec`: hide selected (or unselected with `unselected`)
/// bones; hidden bones lose their selection.
pub fn armature_hide_exec(bones: &mut [EditBone], unselected: bool) -> usize {
    let mut changed = 0;
    for b in bones.iter_mut() {
        if b.editable() && b.selected() != unselected {
            b.flag |= HIDDEN_A;
            b.flag &= !SELECT_MASK;
            changed += 1;
        }
    }
    changed
}

/// `armature_reveal_exec`: unhide all; optionally select the revealed.
pub fn armature_reveal_exec(bones: &mut [EditBone], select: bool) -> usize {
    let mut changed = 0;
    for b in bones.iter_mut() {
        if b.flag & HIDDEN_A != 0 {
            b.flag &= !HIDDEN_A;
            if select { b.flag |= SELECT_MASK; }
            changed += 1;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chain() -> Vec<EditBone> {
        let mut a = EditBone::new("a", [0.0,0.0,0.0], [0.0,1.0,0.0]);
        a.flag = SELECT_MASK;
        let mut b = EditBone::new("b", [0.0,1.0,0.0], [0.0,2.0,0.0]);
        b.parent = Some(0); b.flag = SELECT_MASK | CONNECTED;
        let mut c = EditBone::new("c", [0.0,2.0,0.0], [0.0,3.0,0.0]);
        c.parent = Some(1); c.flag = CONNECTED;
        vec![a, b, c]
    }
    #[test]
    fn roll_global_axis_and_clear() {
        let mut bones = chain();
        bones[0].roll = 1.0;
        armature_calc_roll_exec(&mut bones, CalcRollType::GlobalPosX, None, [0.0;3], [0.0;3]);
        let x = bone_basis(&bones[0])[0];
        assert!(x[0] > 0.999, "x axis {x:?}");
        assert_eq!(armature_roll_clear_exec(&mut bones), 2);
        assert_eq!(bones[0].roll, 0.0);
    }
    #[test]
    fn switch_direction_reverses_chain() {
        let mut bones = chain();
        assert_eq!(armature_switch_direction_exec(&mut bones), 2);
        // a now points down from y=1, b from y=2; b is parent of a.
        assert_eq!(bones[0].head, [0.0,1.0,0.0]);
        assert_eq!(bones[0].tail, [0.0,0.0,0.0]);
        assert_eq!(bones[0].parent, Some(1));
        assert_eq!(bones[1].parent, None);
        assert_eq!(bones[2].parent, Some(1)); // unselected child untouched
    }
    #[test]
    fn fill_between_joints_and_cursor() {
        let mut bones = chain();
        for b in bones.iter_mut() { b.flag &= !SELECT_MASK; }
        bones[0].flag = TIPSEL;
        bones[2].flag = TIPSEL;
        let created = armature_fill_bones_exec(&mut bones, [9.0;3]);
        assert_eq!(created.len(), 1);
        assert_eq!(bones[created[0]].head, [0.0,1.0,0.0]);
        assert_eq!(bones[created[0]].tail, [0.0,3.0,0.0]);
        assert_eq!(bones[created[0]].parent, Some(0));
        // Single joint fills to cursor.
        let mut bones = chain();
        for b in bones.iter_mut() { b.flag &= !SELECT_MASK; }
        bones[2].flag = TIPSEL;
        let created = armature_fill_bones_exec(&mut bones, [1.0,3.0,0.0]);
        assert_eq!(bones[created[0]].tail, [1.0,3.0,0.0]);
    }
    #[test]
    fn delete_vs_dissolve() {
        let mut bones = chain();
        bones[0].flag &= !SELECT_MASK; // only b selected
        let (removed, _) = armature_dissolve_selected_exec(&mut bones);
        assert_eq!(removed, 1);
        assert_eq!(bones.len(), 2);
        let c = bones.iter().find(|b| b.name == "c").unwrap();
        assert_eq!(c.parent, Some(0));
        assert!(c.flag & CONNECTED != 0);
        assert_eq!(bones[0].tail, [0.0,2.0,0.0]); // parent stretched
        let mut bones = chain();
        bones[0].flag &= !SELECT_MASK;
        armature_delete_selected_exec(&mut bones);
        let c = bones.iter().find(|b| b.name == "c").unwrap();
        assert_eq!(c.parent, None);
    }
    #[test]
    fn split_hide_reveal() {
        let mut bones = chain();
        assert_eq!(armature_split_exec(&mut bones), 1); // c disconnected from b
        assert_eq!(bones[2].flag & CONNECTED, 0);
        assert_eq!(armature_hide_exec(&mut bones, false), 2);
        assert!(bones[0].flag & HIDDEN_A != 0 && !bones[0].selected());
        assert_eq!(armature_reveal_exec(&mut bones, true), 2);
        assert!(bones[0].selected());
    }
    #[test]
    fn align_to_active_roll() {
        let mut bones = chain();
        bones[0].roll = 0.9;
        bones[1].roll = 0.0;
        armature_align_bones_exec(&mut bones, Some(0));
        let xa = bone_basis(&bones[0])[0];
        let xb = bone_basis(&bones[1])[0];
        assert!((xa[0]-xb[0]).abs() < 1e-5 && (xa[2]-xb[2]).abs() < 1e-5);
    }
}
