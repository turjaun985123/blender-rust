//! Edit-mode bone selection: select-buffer picking, linked/all/deform,
//! more/less, similar, hierarchy, mirror and shortest-path selection.
//! GPU selection itself is an input (hit results); the choice logic and
//! all selection algebra are implemented here.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/armature_select.cc";
pub const ORIGINAL_LINES: u32 = 2512;
pub const STATUS: &str =
    "written-partial: GPU select-buffer production, view3d mouse picking \
     invoke paths and pose-mode pick variants recorded as inputs/actions";

pub mod flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const ROOTSEL: u32 = 1 << 1;
    pub const TIPSEL: u32 = 1 << 2;
    pub const CONNECTED: u32 = 1 << 4;
    pub const HIDDEN_P: u32 = 1 << 6;
    pub const HIDDEN_A: u32 = 1 << 10;
    pub const NO_DEFORM: u32 = 1 << 11;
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
    pub parent: Option<usize>,
    pub flag: u32,
    pub collections: Vec<String>,
    pub color: Option<[f32; 3]>,
    /// Custom shape name, for select-similar by shape.
    pub shape: Option<String>,
}
impl EditBone {
    pub fn new(name: &str, head: [f32; 3], tail: [f32; 3]) -> Self {
        Self { name: name.into(), head, tail, parent: None, flag: 0,
               collections: vec![], color: None, shape: None }
    }
    pub fn selected(&self) -> bool { self.flag & SELECTED != 0 }
    pub fn visible(&self) -> bool { self.flag & HIDDEN_A == 0 }
    pub fn length(&self) -> f32 {
        let d = [self.tail[0]-self.head[0], self.tail[1]-self.head[1], self.tail[2]-self.head[2]];
        (d[0]*d[0] + d[1]*d[1] + d[2]*d[2]).sqrt()
    }
    pub fn select(&mut self) { self.flag |= SELECT_MASK; }
    pub fn deselect(&mut self) { self.flag &= !SELECT_MASK; }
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
    op("Select Linked All", "ARMATURE_OT_select_linked",
       "Select all bones linked by parent/child connections to the current selection"),
    op("Select Linked", "ARMATURE_OT_select_linked_pick",
       "(De)select bones linked by parent/child connections under the mouse cursor"),
    op("(De)select All", "ARMATURE_OT_select_all", "Toggle selection status of all bones"),
    op("Select Deform Bones", "ARMATURE_OT_select_deform",
       "Select bones the have the deform option enabled (or disabled)"),
    op("Select More", "ARMATURE_OT_select_more",
       "Select those bones connected to the initial selection"),
    op("Select Less", "ARMATURE_OT_select_less",
       "Deselect those bones at the boundary of each selection region"),
    op("Select Similar", "ARMATURE_OT_select_similar",
       "Select similar bones by property types"),
    op("Select Hierarchy", "ARMATURE_OT_select_hierarchy",
       "Select immediate parent/children of selected bones"),
    op("Select Mirror", "ARMATURE_OT_select_mirror", "Mirror the bone selection"),
    op("Pick Shortest Path", "ARMATURE_OT_shortest_path_pick",
       "Select shortest path between two bones"),
];

/// One GPU select-buffer hit: bone index, depth, and which part was hit
/// (0 = body, 1 = root joint, 2 = tip joint).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectHit { pub bone: usize, pub depth: f32, pub part: u8 }

/// `ed_armature_pick_bone_from_selectbuffer_impl`: nearest hit wins when
/// `do_nearest`; `findunsel` prefers an unselected bone over a selected
/// one at similar depth. Returns (bone, part).
pub fn pick_bone_from_selectbuffer(bones: &[EditBone], hits: &[SelectHit],
                                   findunsel: bool, do_nearest: bool)
    -> Option<(usize, u8)> {
    let mut best: Option<&SelectHit> = None;
    for hit in hits {
        if hit.bone >= bones.len() || !bones[hit.bone].visible() { continue; }
        match best {
            None => best = Some(hit),
            Some(cur) => {
                let cur_unsel = !bones[cur.bone].selected();
                let hit_unsel = !bones[hit.bone].selected();
                let better = if findunsel && hit_unsel != cur_unsel {
                    hit_unsel
                } else if do_nearest {
                    hit.depth < cur.depth
                } else {
                    false // first hit stands
                };
                if better { best = Some(hit); }
            }
        }
    }
    best.map(|h| (h.bone, h.part))
}

/// `selectbuffer_ret_hits_12` / `_5`: cap the hit count the picker
/// considers (12 for edit bones, 5 for pose), keeping the nearest.
pub fn selectbuffer_ret_hits(hits: &mut Vec<SelectHit>, max_hits: usize) -> usize {
    hits.sort_by(|a, b| a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal));
    hits.truncate(max_hits);
    hits.len()
}
pub fn selectbuffer_ret_hits_12(hits: &mut Vec<SelectHit>) -> usize {
    selectbuffer_ret_hits(hits, 12)
}
pub fn selectbuffer_ret_hits_5(hits: &mut Vec<SelectHit>) -> usize {
    selectbuffer_ret_hits(hits, 5)
}

/// Apply a pick to selection: body selects the whole bone, joint parts
/// select that joint (and the bone); shift-style extend keeps others.
pub fn apply_pick(bones: &mut [EditBone], pick: (usize, u8), extend: bool, toggle: bool) {
    let (index, part) = pick;
    if !extend {
        for b in bones.iter_mut() { b.deselect(); }
    }
    let bone = &mut bones[index];
    let was = bone.selected();
    if toggle && was && extend {
        bone.deselect();
        return;
    }
    match part {
        1 => bone.flag |= ROOTSEL | SELECTED,
        2 => bone.flag |= TIPSEL | SELECTED,
        _ => bone.select(),
    }
}

/// Children indices per bone.
pub fn children_of(bones: &[EditBone], index: usize) -> Vec<usize> {
    bones.iter().enumerate().filter(|(_, b)| b.parent == Some(index)).map(|(i, _)| i).collect()
}

/// `armature_select_linked_impl`: flood-fill parent/child connectivity
/// from the current selection. With `all_forks`, connectivity passes
/// through any parent/child link; otherwise only connected joints link
/// (parent tail == child head via CONNECTED). Returns changed count.
pub fn armature_select_linked_impl(bones: &mut [EditBone], select: bool,
                                   all_forks: bool) -> usize {
    let linked = |bones: &[EditBone], a: usize, b: usize| -> bool {
        // Is b directly linked to a?
        if bones[b].parent == Some(a) {
            all_forks || bones[b].flag & CONNECTED != 0
        } else if bones[a].parent == Some(b) {
            all_forks || bones[a].flag & CONNECTED != 0
        } else { false }
    };
    let mut in_set: Vec<bool> = bones.iter().map(|b| b.selected()).collect();
    let mut frontier: Vec<usize> = (0..bones.len()).filter(|i| in_set[*i]).collect();
    while let Some(cur) = frontier.pop() {
        for i in 0..bones.len() {
            if !in_set[i] && bones[i].visible() && linked(bones, cur, i) {
                in_set[i] = true;
                frontier.push(i);
            }
        }
    }
    let mut changed = 0;
    for (i, b) in bones.iter_mut().enumerate() {
        if in_set[i] && b.visible() {
            let before = b.selected();
            if select { b.select(); } else { b.deselect(); }
            if b.selected() != before { changed += 1; }
        }
    }
    changed
}

/// `armature_select_linked_pick`: flood from one picked bone.
pub fn armature_select_linked_pick(bones: &mut [EditBone], picked: usize,
                                   select: bool, extend: bool) -> usize {
    if !extend {
        for b in bones.iter_mut() { b.deselect(); }
    }
    bones[picked].select();
    armature_select_linked_impl(bones, select, true)
}

/// `armature_edit_select_op_apply` actions for select-all style ops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectAction { Select, Deselect, Invert }

/// `armature_de_select_all_exec`: SELECT selects all visible, DESELECT
/// clears, INVERT flips; TOGGLE (None action) deselects if anything is
/// selected, else selects all.
pub fn armature_de_select_all_exec(bones: &mut [EditBone],
                                   action: Option<SelectAction>) -> usize {
    let any_selected = bones.iter().any(|b| b.selected() && b.visible());
    let action = action.unwrap_or(
        if any_selected { SelectAction::Deselect } else { SelectAction::Select });
    let mut changed = 0;
    for b in bones.iter_mut() {
        if !b.visible() { continue; }
        let before = b.selected();
        match action {
            SelectAction::Select => b.select(),
            SelectAction::Deselect => b.deselect(),
            SelectAction::Invert => if before { b.deselect() } else { b.select() },
        }
        if b.selected() != before { changed += 1; }
    }
    changed
}

/// `armature_select_deform_exec` (`BoneDeform` enum: NO_DEFORM/DEFORM).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoneDeform { NoDeform = 0, Deform = 1 }
pub const DEFORM_ITEMS: &[(BoneDeform, &str, &str)] = &[
    (BoneDeform::Deform, "DEFORM", "Deform"),
    (BoneDeform::NoDeform, "NO_DEFORM", "No Deform"),
];
pub fn armature_select_deform_exec(bones: &mut [EditBone], kind: BoneDeform,
                                   extend: bool) -> usize {
    if !extend {
        for b in bones.iter_mut() { b.deselect(); }
    }
    let mut changed = 0;
    for b in bones.iter_mut() {
        if !b.visible() { continue; }
        let is_deform = b.flag & NO_DEFORM == 0;
        if is_deform == (kind == BoneDeform::Deform) && !b.selected() {
            b.select();
            changed += 1;
        }
    }
    changed
}

/// `armature_select_more`: grow selection to parents/children of
/// selected bones (connected joints count through the parent link).
pub fn armature_select_more(bones: &mut [EditBone]) -> usize {
    let selected: Vec<bool> = bones.iter().map(|b| b.selected()).collect();
    let mut changed = 0;
    for i in 0..bones.len() {
        if selected[i] || !bones[i].visible() { continue; }
        let parent_selected = bones[i].parent.map(|p| selected[p]).unwrap_or(false);
        let child_selected = children_of(bones, i).iter().any(|c| selected[*c]);
        if parent_selected || child_selected {
            bones[i].select();
            changed += 1;
        }
    }
    changed
}

/// `armature_select_less`: shrink selection by deselecting selected
/// bones that border an unselected bone (or the chain end).
pub fn armature_select_less(bones: &mut [EditBone]) -> usize {
    let selected: Vec<bool> = bones.iter().map(|b| b.selected()).collect();
    let mut changed = 0;
    for i in 0..bones.len() {
        if !selected[i] { continue; }
        let parent_unselected = match bones[i].parent {
            Some(p) => !selected[p],
            None => true,
        };
        let children = children_of(bones, i);
        let child_unselected = children.is_empty()
            || children.iter().any(|c| !selected[*c]);
        if parent_unselected || child_unselected {
            bones[i].deselect();
            changed += 1;
        }
    }
    changed
}
pub fn armature_select_more_less(bones: &mut [EditBone], more: bool) -> usize {
    if more { armature_select_more(bones) } else { armature_select_less(bones) }
}

/// `prop_similar_types`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimilarType {
    Children, ChildrenImmediate, Siblings, Length, Direction,
    Prefix, Suffix, BoneCollection, Color, Shape,
}
pub const SIMILAR_ITEMS: &[(SimilarType, &str, &str)] = &[
    (SimilarType::Children, "CHILDREN", "Children"),
    (SimilarType::ChildrenImmediate, "CHILDREN_IMMEDIATE", "Immediate Children"),
    (SimilarType::Siblings, "SIBLINGS", "Siblings"),
    (SimilarType::Length, "LENGTH", "Length"),
    (SimilarType::Direction, "DIRECTION", "Direction (Y Axis)"),
    (SimilarType::Prefix, "PREFIX", "Prefix"),
    (SimilarType::Suffix, "SUFFIX", "Suffix"),
    (SimilarType::BoneCollection, "BONE_COLLECTION", "Bone Collection"),
    (SimilarType::Color, "COLOR", "Color"),
    (SimilarType::Shape, "SHAPE", "Shape"),
];

fn descendant_count(bones: &[EditBone], index: usize) -> usize {
    children_of(bones, index).iter()
        .map(|c| 1 + descendant_count(bones, *c)).sum()
}
fn name_prefix(name: &str) -> &str {
    name.split(['.', '_', '-']).next().unwrap_or(name)
}
fn name_suffix(name: &str) -> &str {
    name.rsplit(['.', '_', '-']).next().unwrap_or(name)
}

/// `armature_select_similar_exec`: bones similar to any selected bone by
/// the chosen property; `threshold` applies to length/direction.
pub fn armature_select_similar_exec(bones: &mut [EditBone], kind: SimilarType,
                                    threshold: f32) -> usize {
    let reference: Vec<usize> = bones.iter().enumerate()
        .filter(|(_, b)| b.selected()).map(|(i, _)| i).collect();
    if reference.is_empty() { return 0; }
    let similar = |bones: &[EditBone], i: usize| -> bool {
        reference.iter().any(|&r| {
            if i == r { return false; }
            match kind {
                SimilarType::Children =>
                    descendant_count(bones, i) == descendant_count(bones, r),
                SimilarType::ChildrenImmediate =>
                    children_of(bones, i).len() == children_of(bones, r).len(),
                SimilarType::Siblings => {
                    let sib = |x: usize| bones[x].parent
                        .map(|p| children_of(bones, p).len() - 1).unwrap_or(0);
                    sib(i) == sib(r)
                }
                SimilarType::Length =>
                    (bones[i].length() - bones[r].length()).abs() <= threshold,
                SimilarType::Direction => {
                    let dir = |b: &EditBone| {
                        let d = [b.tail[0]-b.head[0], b.tail[1]-b.head[1], b.tail[2]-b.head[2]];
                        let l = b.length();
                        if l == 0.0 { [0.0; 3] } else { [d[0]/l, d[1]/l, d[2]/l] }
                    };
                    let (a, b) = (dir(&bones[i]), dir(&bones[r]));
                    (a[0]-b[0]).abs() <= threshold && (a[1]-b[1]).abs() <= threshold
                        && (a[2]-b[2]).abs() <= threshold
                }
                SimilarType::Prefix => name_prefix(&bones[i].name) == name_prefix(&bones[r].name),
                SimilarType::Suffix => name_suffix(&bones[i].name) == name_suffix(&bones[r].name),
                SimilarType::BoneCollection => bones[i].collections.iter()
                    .any(|c| bones[r].collections.contains(c)),
                SimilarType::Color => bones[i].color == bones[r].color,
                SimilarType::Shape => bones[i].shape == bones[r].shape,
            }
        })
    };
    let mut changed = 0;
    for i in 0..bones.len() {
        if bones[i].visible() && !bones[i].selected() && similar(bones, i) {
            bones[i].select();
            changed += 1;
        }
    }
    changed
}

/// `direction_items` for select hierarchy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HierarchyDirection { Parent, Child }
pub const HIERARCHY_ITEMS: &[(HierarchyDirection, &str, &str)] = &[
    (HierarchyDirection::Parent, "PARENT", "Select Parent"),
    (HierarchyDirection::Child, "CHILD", "Select Child"),
];

/// `armature_select_hierarchy_exec`: select immediate parents or
/// children of selected bones, optionally extending (keeping current).
pub fn armature_select_hierarchy_exec(bones: &mut [EditBone],
                                      direction: HierarchyDirection,
                                      extend: bool) -> usize {
    let selected: Vec<usize> = bones.iter().enumerate()
        .filter(|(_, b)| b.selected()).map(|(i, _)| i).collect();
    let mut targets: Vec<usize> = Vec::new();
    for &i in &selected {
        match direction {
            HierarchyDirection::Parent => {
                if let Some(p) = bones[i].parent { targets.push(p); }
            }
            HierarchyDirection::Child => targets.extend(children_of(bones, i)),
        }
    }
    if !extend {
        for b in bones.iter_mut() { b.deselect(); }
    }
    let mut changed = 0;
    for t in targets {
        if bones[t].visible() && !bones[t].selected() {
            bones[t].select();
            changed += 1;
        }
    }
    changed
}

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

/// `armature_select_mirror_exec`: selection moves to mirrored bones;
/// with `extend`, mirrors are added instead of replacing.
pub fn armature_select_mirror_exec(bones: &mut [EditBone], extend: bool) -> usize {
    let mirrors: Vec<usize> = bones.iter().enumerate()
        .filter(|(_, b)| b.selected())
        .filter_map(|(_, b)| mirrored_name(&b.name))
        .filter_map(|m| bones.iter().position(|b| b.name == m))
        .collect();
    if !extend {
        for b in bones.iter_mut() { b.deselect(); }
    }
    let mut changed = 0;
    for m in mirrors {
        if bones[m].visible() && !bones[m].selected() {
            bones[m].select();
            changed += 1;
        }
    }
    changed
}

/// `armature_shortest_path_select`: shortest parent/child path between
/// two bones (through their shared ancestor), selected.
pub fn armature_shortest_path_select(bones: &mut [EditBone], from: usize, to: usize,
                                     extend: bool) -> Option<Vec<usize>> {
    let ancestors = |mut i: usize| {
        let mut out = vec![i];
        while let Some(p) = bones[i].parent { out.push(p); i = p; }
        out
    };
    let from_chain = ancestors(from);
    let to_chain = ancestors(to);
    let shared = from_chain.iter().find(|a| to_chain.contains(a))?;
    let mut path: Vec<usize> = from_chain.iter()
        .take_while(|a| *a != shared).copied().collect();
    path.push(*shared);
    let down: Vec<usize> = to_chain.iter()
        .take_while(|a| *a != shared).copied().collect();
    path.extend(down.iter().rev());
    if !extend {
        for b in bones.iter_mut() { b.deselect(); }
    }
    for &i in &path {
        if bones[i].visible() { bones[i].select(); }
    }
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rig() -> Vec<EditBone> {
        let mut root = EditBone::new("root", [0.0,0.0,0.0], [0.0,1.0,0.0]);
        root.flag = SELECT_MASK;
        let mut arm_l = EditBone::new("arm.L", [0.0,1.0,0.0], [1.0,1.0,0.0]);
        arm_l.parent = Some(0); arm_l.flag = CONNECTED;
        arm_l.collections = vec!["limbs".into()];
        let mut hand_l = EditBone::new("hand.L", [1.0,1.0,0.0], [2.0,1.0,0.0]);
        hand_l.parent = Some(1); hand_l.flag = CONNECTED;
        let mut arm_r = EditBone::new("arm.R", [0.0,1.0,0.0], [-1.0,1.0,0.0]);
        arm_r.parent = Some(0); arm_r.flag = CONNECTED | NO_DEFORM;
        arm_r.collections = vec!["limbs".into()];
        vec![root, arm_l, hand_l, arm_r]
    }
    #[test]
    fn picking_prefers_nearest_and_unselected() {
        let bones = rig();
        let hits = [SelectHit { bone: 1, depth: 5.0, part: 0 },
                    SelectHit { bone: 3, depth: 2.0, part: 2 }];
        assert_eq!(pick_bone_from_selectbuffer(&bones, &hits, false, true), Some((3, 2)));
        // root is selected; findunsel skips it for a farther unselected bone.
        let hits = [SelectHit { bone: 0, depth: 1.0, part: 0 },
                    SelectHit { bone: 1, depth: 9.0, part: 0 }];
        assert_eq!(pick_bone_from_selectbuffer(&bones, &hits, true, true), Some((1, 0)));
        let mut many: Vec<_> = (0..20).map(|i| SelectHit {
            bone: 1, depth: i as f32, part: 0 }).collect();
        assert_eq!(selectbuffer_ret_hits_12(&mut many), 12);
        assert_eq!(many[0].depth, 0.0);
    }
    #[test]
    fn linked_flood_and_all_toggle() {
        let mut bones = rig();
        assert_eq!(armature_select_linked_impl(&mut bones, true, true), 3);
        assert!(bones.iter().all(|b| b.selected()));
        assert_eq!(armature_de_select_all_exec(&mut bones, None), 4);
        assert!(bones.iter().all(|b| !b.selected()));
        assert_eq!(armature_de_select_all_exec(&mut bones, None), 4);
    }
    #[test]
    fn more_less_grow_shrink() {
        let mut bones = rig();
        for b in bones.iter_mut() { b.deselect(); }
        bones[1].select();
        assert_eq!(armature_select_more(&mut bones), 2); // root + hand
        assert_eq!(armature_select_less(&mut bones), 2); // boundary: root, hand
        assert!(bones[1].selected());
    }
    #[test]
    fn similar_by_length_collection_prefix() {
        let mut bones = rig();
        for b in bones.iter_mut() { b.deselect(); }
        bones[1].select(); // arm.L, length 1, limbs
        assert_eq!(armature_select_similar_exec(&mut bones, SimilarType::Length, 0.01), 3);
        let mut bones = rig();
        for b in bones.iter_mut() { b.deselect(); }
        bones[1].select();
        assert_eq!(armature_select_similar_exec(&mut bones, SimilarType::BoneCollection, 0.0), 1);
        assert!(bones[3].selected());
        let mut bones = rig();
        for b in bones.iter_mut() { b.deselect(); }
        bones[1].select();
        armature_select_similar_exec(&mut bones, SimilarType::Prefix, 0.0);
        assert!(bones[3].selected() && !bones[2].selected());
    }
    #[test]
    fn hierarchy_mirror_shortest_path() {
        let mut bones = rig();
        for b in bones.iter_mut() { b.deselect(); }
        bones[2].select();
        armature_select_hierarchy_exec(&mut bones, HierarchyDirection::Parent, false);
        assert!(bones[1].selected() && !bones[2].selected());
        armature_select_mirror_exec(&mut bones, false);
        assert!(bones[3].selected() && !bones[1].selected());
        let path = armature_shortest_path_select(&mut bones, 2, 3, false).unwrap();
        assert_eq!(path, vec![2, 1, 0, 3]);
        assert!(bones.iter().all(|b| b.selected()));
    }
    #[test]
    fn deform_selection() {
        let mut bones = rig();
        armature_select_deform_exec(&mut bones, BoneDeform::NoDeform, false);
        assert!(bones[3].selected() && !bones[0].selected());
    }
}
