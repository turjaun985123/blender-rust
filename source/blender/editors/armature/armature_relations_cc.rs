//! Armature relations: separate bones into a new armature, join fix-ups
//! for constraints/animation/collections, and make/clear parent.
//! Main-wide reference rewriting is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/armature_relations.cc";
pub const ORIGINAL_LINES: u32 = 1224;
pub const STATUS: &str =
    "written-partial: Main-wide constraint/animdata/driver reference \
     rewriting, ID creation and collection remap internals recorded as \
     actions";

pub mod flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const ROOTSEL: u32 = 1 << 1;
    pub const TIPSEL: u32 = 1 << 2;
    pub const CONNECTED: u32 = 1 << 4;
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
    pub collections: Vec<String>,
}
impl EditBone {
    pub fn new(name: &str, head: [f32; 3], tail: [f32; 3]) -> Self {
        Self { name: name.into(), head, tail, roll: 0.0, parent: None, flag: 0,
               collections: vec![] }
    }
    pub fn selected(&self) -> bool { self.flag & SELECTED != 0 }
    pub fn visible(&self) -> bool { self.flag & HIDDEN_A == 0 }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    CreateArmatureObject { name: String },
    TagDepsgraph,
    NotifyPose,
    /// Constraint/animation reference moved from one object to another.
    RemapReference { kind: &'static str, bone: String, from: String, to: String },
    CopyCollection { name: String, to: String },
    Report { message: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32,
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Separate Bones", idname: "ARMATURE_OT_separate",
        description: "Isolate selected bones into a separate armature",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO },
    OperatorDef { name: "Make Parent", idname: "ARMATURE_OT_parent_set",
        description: "Set the active bone as the parent of the selected bones",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO },
    OperatorDef { name: "Clear Parent", idname: "ARMATURE_OT_parent_clear",
        description: "Remove the parent relationship from selected bones",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO },
];

/// `prop_editarm_make_parent_types`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentSetType { Connected, Offset }
pub const PARENT_SET_ITEMS: &[(ParentSetType, &str, &str)] = &[
    (ParentSetType::Connected, "CONNECTED", "Connected"),
    (ParentSetType::Offset, "OFFSET", "Keep Offset"),
];
/// `prop_editarm_clear_parent_types`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentClearType { Clear, Disconnect }
pub const PARENT_CLEAR_ITEMS: &[(ParentClearType, &str, &str)] = &[
    (ParentClearType::Clear, "CLEAR", "Clear Parent"),
    (ParentClearType::Disconnect, "DISCONNECT", "Disconnect Bone"),
];

pub fn is_child_recursive(bones: &[EditBone], parent: usize, child: usize) -> bool {
    let mut cur = bones[child].parent;
    while let Some(p) = cur {
        if p == parent { return true; }
        cur = bones[p].parent;
    }
    false
}

/// `bone_connect_to_existing_parent`: snap head to parent tail, connect.
pub fn bone_connect_to_existing_parent(bones: &mut [EditBone], index: usize) {
    if let Some(p) = bones[index].parent {
        bones[index].head = bones[p].tail;
        bones[index].flag |= CONNECTED;
    }
}

/// `bone_connect_to_new_parent`: parent `index` to `new_parent`; when
/// connecting, the head moves to the new parent's tail (unless the bone
/// already starts there, in which case only the flag is set).
pub fn bone_connect_to_new_parent(bones: &mut [EditBone], index: usize,
                                  new_parent: usize, connect: bool) {
    bones[index].parent = Some(new_parent);
    if connect {
        bones[index].head = bones[new_parent].tail;
        bones[index].flag |= CONNECTED;
    } else {
        bones[index].flag &= !CONNECTED;
    }
}

/// `armature_parent_set_exec`: active bone becomes parent of the other
/// selected bones. Refuses cycles (parenting to own descendant) and
/// self-parenting; connected type snaps heads to the active tail.
pub fn armature_parent_set_exec(bones: &mut [EditBone], active: Option<usize>,
                                kind: ParentSetType) -> (usize, Vec<Action>) {
    let Some(active) = active.filter(|i| *i < bones.len()) else {
        return (0, vec![Action::Report { message: "No active bone".into() }]);
    };
    let mut changed = 0;
    let mut actions = Vec::new();
    for i in 0..bones.len() {
        if i == active || !bones[i].selected() || !bones[i].visible() { continue; }
        if is_child_recursive(bones, i, active) {
            actions.push(Action::Report {
                message: format!("Cannot parent {} to its descendant", bones[i].name) });
            continue;
        }
        bone_connect_to_new_parent(bones, i, active, kind == ParentSetType::Connected);
        changed += 1;
    }
    if changed > 0 { actions.push(Action::TagDepsgraph); }
    (changed, actions)
}

/// Invoke decision: with a single selected bone the menu offers both
/// types; the exec type comes from the operator property.
pub fn armature_parent_set_invoke(bones: &[EditBone], active: Option<usize>) -> bool {
    active.is_some() && bones.iter().any(|b| b.selected())
}

/// `editbone_clear_parent` + `armature_parent_clear_exec`: CLEAR removes
/// the parent entirely; DISCONNECT keeps the parent but unconnects.
pub fn editbone_clear_parent(bones: &mut [EditBone], index: usize, kind: ParentClearType) {
    match kind {
        ParentClearType::Clear => {
            bones[index].parent = None;
            bones[index].flag &= !CONNECTED;
        }
        ParentClearType::Disconnect => {
            bones[index].flag &= !CONNECTED;
        }
    }
}
pub fn armature_parent_clear_exec(bones: &mut [EditBone], kind: ParentClearType)
    -> (usize, Vec<Action>) {
    let mut changed = 0;
    for i in 0..bones.len() {
        if bones[i].selected() && bones[i].visible() && bones[i].parent.is_some() {
            editbone_clear_parent(bones, i, kind);
            changed += 1;
        }
    }
    let actions = if changed > 0 { vec![Action::TagDepsgraph] } else { vec![] };
    (changed, actions)
}

/// Result of separating: bones kept in the original armature and bones
/// moved to the new one, with parent indices remapped in each.
#[derive(Clone, Debug, PartialEq)]
pub struct SeparateResult {
    pub kept: Vec<EditBone>,
    pub separated: Vec<EditBone>,
    pub actions: Vec<Action>,
}

/// `separate_armature_bones` / `separate_armature_exec`: selected bones
/// (or unselected, by mode) move to a new armature. Parent links that
/// cross the split are dropped (and disconnected); links inside each
/// part are preserved. Collections used by separated bones are copied.
pub fn separate_armature_bones(bones: &[EditBone], is_select: bool,
                               new_object_name: &str) -> SeparateResult {
    let moves: Vec<bool> = bones.iter()
        .map(|b| b.visible() && b.selected() == is_select).collect();
    let split = |want_move: bool| -> Vec<EditBone> {
        let mut remap: Vec<Option<usize>> = vec![None; bones.len()];
        let mut out: Vec<EditBone> = Vec::new();
        for (i, b) in bones.iter().enumerate() {
            if moves[i] == want_move {
                remap[i] = Some(out.len());
                out.push(b.clone());
            }
        }
        for (new_i, b) in out.iter_mut().enumerate() {
            let old_i = remap.iter().position(|r| *r == Some(new_i)).unwrap();
            b.parent = bones[old_i].parent.and_then(|p| remap[p]);
            if b.parent.is_none() { b.flag &= !CONNECTED; }
        }
        out
    };
    let kept = split(false);
    let separated = split(true);
    let mut actions = vec![
        Action::CreateArmatureObject { name: new_object_name.to_string() },
    ];
    let mut copied_collections: Vec<String> = Vec::new();
    for b in &separated {
        actions.push(Action::RemapReference {
            kind: "pose_channel", bone: b.name.clone(),
            from: "original".into(), to: new_object_name.to_string() });
        for c in &b.collections {
            if !copied_collections.contains(c) {
                copied_collections.push(c.clone());
                actions.push(Action::CopyCollection {
                    name: c.clone(), to: new_object_name.to_string() });
            }
        }
    }
    actions.push(Action::TagDepsgraph);
    SeparateResult { kept, separated, actions }
}

/// `separated_armature_fix_links`: references (constraints, drivers,
/// animation) naming separated bones are retargeted to the new object.
pub fn separated_armature_fix_links(separated: &[EditBone], references: &mut [Reference],
                                    new_object: &str) -> Vec<Action> {
    let mut actions = Vec::new();
    for r in references.iter_mut() {
        if separated.iter().any(|b| b.name == r.bone) {
            actions.push(Action::RemapReference {
                kind: r.kind, bone: r.bone.clone(),
                from: r.object.clone(), to: new_object.to_string() });
            r.object = new_object.to_string();
        }
    }
    actions
}

/// A named reference to a bone from elsewhere in Main.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub kind: &'static str, // "constraint", "driver", "animdata", ...
    pub object: String,
    pub bone: String,
}

/// `joined_armature_fix_links` (+ constraint/animdata callbacks): when
/// armatures join, references to bones of the absorbed armature are
/// retargeted to the surviving object; bone names that collided were
/// uniquified first, and references follow the rename map.
pub fn joined_armature_fix_links(references: &mut [Reference],
                                 absorbed_object: &str, surviving_object: &str,
                                 rename_map: &[(String, String)]) -> Vec<Action> {
    let mut actions = Vec::new();
    for r in references.iter_mut() {
        if r.object != absorbed_object { continue; }
        if let Some((_, new)) = rename_map.iter().find(|(old, _)| *old == r.bone) {
            r.bone = new.clone();
        }
        actions.push(Action::RemapReference {
            kind: r.kind, bone: r.bone.clone(),
            from: absorbed_object.to_string(), to: surviving_object.to_string() });
        r.object = surviving_object.to_string();
    }
    actions
}

/// `join_armature_remap_collection`: a collection from the absorbed
/// armature maps to the same-named collection on the survivor, creating
/// it when missing. Returns (index, created).
pub fn join_armature_remap_collection(survivor_collections: &mut Vec<String>,
                                      name: &str) -> (usize, bool) {
    match survivor_collections.iter().position(|c| c == name) {
        Some(i) => (i, false),
        None => {
            survivor_collections.push(name.to_string());
            (survivor_collections.len() - 1, true)
        }
    }
}

/// Join two bone lists: absorbed bones are appended with uniquified
/// names and remapped parents; returns the rename map for fix_links.
pub fn join_bone_lists(survivor: &mut Vec<EditBone>, absorbed: &[EditBone])
    -> Vec<(String, String)> {
    let base = survivor.len();
    let mut rename_map = Vec::new();
    for b in absorbed {
        let mut copy = b.clone();
        if survivor.iter().any(|s| s.name == copy.name) {
            let mut n = 0;
            loop {
                n += 1;
                let cand = format!("{}.{n:03}", b.name);
                if !survivor.iter().any(|s| s.name == cand) {
                    rename_map.push((b.name.clone(), cand.clone()));
                    copy.name = cand;
                    break;
                }
            }
        }
        copy.parent = b.parent.map(|p| base + p);
        survivor.push(copy);
    }
    rename_map
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rig() -> Vec<EditBone> {
        let mut a = EditBone::new("root", [0.0,0.0,0.0], [0.0,1.0,0.0]);
        a.flag = SELECT_MASK;
        let mut b = EditBone::new("arm", [0.0,1.0,0.0], [0.0,2.0,0.0]);
        b.parent = Some(0); b.flag = CONNECTED;
        b.collections = vec!["limbs".into()];
        let mut c = EditBone::new("hand", [0.0,2.0,0.0], [0.0,3.0,0.0]);
        c.parent = Some(1); c.flag = SELECT_MASK | CONNECTED;
        c.collections = vec!["limbs".into()];
        vec![a, b, c]
    }
    #[test]
    fn parent_set_connected_and_cycle_refusal() {
        let mut bones = rig();
        // Active = root(0), selected = root + hand -> hand reparents to root.
        let (changed, _) = armature_parent_set_exec(&mut bones, Some(0), ParentSetType::Connected);
        assert_eq!(changed, 1);
        assert_eq!(bones[2].parent, Some(0));
        assert_eq!(bones[2].head, [0.0,1.0,0.0]); // snapped to root tail
        // Parenting root to its descendant hand is refused.
        bones[0].flag = SELECT_MASK;
        bones[2].flag = SELECT_MASK;
        let (changed, actions) =
            armature_parent_set_exec(&mut bones, Some(2), ParentSetType::Offset);
        assert_eq!(changed, 0);
        assert!(actions.iter().any(|a| matches!(a, Action::Report { .. })));
    }
    #[test]
    fn parent_clear_modes() {
        let mut bones = rig();
        bones[2].flag = SELECT_MASK | CONNECTED;
        armature_parent_clear_exec(&mut bones, ParentClearType::Disconnect);
        assert_eq!(bones[2].parent, Some(1));
        assert_eq!(bones[2].flag & CONNECTED, 0);
        armature_parent_clear_exec(&mut bones, ParentClearType::Clear);
        assert_eq!(bones[2].parent, None);
    }
    #[test]
    fn separate_selected_drops_cross_links() {
        let bones = rig(); // root + hand selected, arm not
        let result = separate_armature_bones(&bones, true, "Armature.001");
        let kept: Vec<_> = result.kept.iter().map(|b| b.name.as_str()).collect();
        let sep: Vec<_> = result.separated.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(kept, ["arm"]);
        assert_eq!(sep, ["root", "hand"]);
        // hand's parent (arm) stayed behind: link dropped.
        assert_eq!(result.separated[1].parent, None);
        assert_eq!(result.kept[0].parent, None);
        assert!(result.actions.iter().any(|a|
            matches!(a, Action::CopyCollection { name, .. } if name == "limbs")));
    }
    #[test]
    fn join_uniquifies_and_remaps_references() {
        let mut survivor = rig();
        let absorbed = rig();
        let rename_map = join_bone_lists(&mut survivor, &absorbed);
        assert_eq!(survivor.len(), 6);
        assert_eq!(survivor[3].name, "root.001");
        assert_eq!(survivor[4].parent, Some(3));
        let mut refs = vec![
            Reference { kind: "constraint", object: "Old".into(), bone: "arm".into() },
            Reference { kind: "driver", object: "Other".into(), bone: "arm".into() },
        ];
        joined_armature_fix_links(&mut refs, "Old", "New", &rename_map);
        assert_eq!(refs[0].object, "New");
        assert_eq!(refs[0].bone, "arm.001");
        assert_eq!(refs[1].object, "Other");
        let mut cols = vec!["limbs".to_string()];
        assert_eq!(join_armature_remap_collection(&mut cols, "limbs"), (0, false));
        assert_eq!(join_armature_remap_collection(&mut cols, "face"), (1, true));
    }
}
