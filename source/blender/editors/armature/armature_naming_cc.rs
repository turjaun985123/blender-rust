//! Bone naming: unique-name generation, rename with reference fix-up
//! (pose channels, animation paths, constraint subtargets, drivers —
//! recorded as actions), flip-names and auto-side-names operators.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/armature_naming.cc";
pub const ORIGINAL_LINES: u32 = 647;
pub const STATUS: &str =
    "written-partial: Main-wide animdata/driver/constraint path fix-up and \
     notifiers recorded as actions; pose-mode operator variants share the \
     edit-mode exec logic";

pub const MAX_BONE_NAME: usize = 64;
pub const BONE_DEFAULT_NAME: &str = "Bone";
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

#[derive(Clone, Debug, PartialEq)]
pub struct NamedBone {
    pub name: String,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub selected: bool,
    pub editable: bool,
}
impl NamedBone {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), head: [0.0; 3], tail: [0.0, 1.0, 0.0],
               selected: false, editable: true }
    }
}

/// `BLI_uniquename_cb` with '.' separator: empty name falls back to the
/// default; a taken name gets `.001`, `.002`, ... (existing numeric
/// suffix is incremented rather than stacked).
pub fn unique_name<F: Fn(&str) -> bool>(taken: F, name: &str) -> String {
    let mut base = if name.is_empty() { BONE_DEFAULT_NAME.to_string() } else { name.to_string() };
    base.truncate(MAX_BONE_NAME - 1);
    if !taken(&base) { return base; }
    // Split an existing .NNN suffix so Bone.001 -> Bone.002, not .001.001.
    let (stem, mut num) = match base.rsplit_once('.') {
        Some((s, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => {
            (s.to_string(), n.parse::<u32>().unwrap_or(0))
        }
        _ => (base.clone(), 0),
    };
    loop {
        num += 1;
        let candidate = format!("{stem}.{num:03}");
        if !taken(&candidate) { return candidate; }
    }
}

/// `editbone_unique_check` + `ED_armature_ebone_unique_name`: the bone
/// being renamed does not collide with itself.
pub fn ed_armature_ebone_unique_name(bones: &[NamedBone], name: &str,
                                     exclude: Option<usize>) -> String {
    unique_name(|check| bones.iter().enumerate()
        .any(|(i, b)| Some(i) != exclude && b.name == check), name)
}
/// `ed_armature_bone_unique_name` (rest-pose variant, no exclusion).
pub fn ed_armature_bone_unique_name(bone_names: &[String], name: &str) -> String {
    unique_name(|check| bone_names.iter().any(|n| n == check), name)
}

/// Reference fix-ups a rename performs across Main, recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenameAction {
    RenameEditBone { old: String, new: String },
    RenamePoseChannel { object: String, old: String, new: String },
    FixAnimPaths { object: String, old_infix: String, new_infix: String },
    FixConstraintSubtarget { object: String, constraint: String, old: String, new: String },
    FixActionConstraintPaths { object: String, old: String, new: String },
    TagDepsgraphSync,
    NotifyRename,
    NotifyAnimChannels,
    NotifyPose,
}

/// RNA path infix escaping (`RNA_path_name_to_infix`): quotes/backslashes.
pub fn rna_path_name_to_infix(name: &str) -> String {
    let mut out = String::from("[\"");
    for c in name.chars() {
        if c == '"' || c == '\\' { out.push('\\'); }
        out.push(c);
    }
    out.push_str("\"]");
    out
}

/// A constraint referencing a bone by subtarget name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstraintRef {
    pub object: String,
    pub constraint: String,
    pub target_object: String,
    pub subtarget: String,
    pub is_action_constraint: bool,
}

/// `constraint_bone_name_fix`: rewrite subtargets pointing at the renamed
/// bone on the renamed object; action constraints on that same object
/// also get their action paths fixed.
pub fn constraint_bone_name_fix(constraints: &mut [ConstraintRef], rename_object: &str,
                                oldname: &str, newname: &str) -> Vec<RenameAction> {
    let mut out = Vec::new();
    for c in constraints.iter_mut() {
        if c.target_object == rename_object && c.subtarget == oldname {
            c.subtarget = newname.to_string();
            out.push(RenameAction::FixConstraintSubtarget {
                object: c.object.clone(), constraint: c.constraint.clone(),
                old: oldname.into(), new: newname.into(),
            });
        }
        if c.is_action_constraint && c.object == rename_object {
            out.push(RenameAction::FixActionConstraintPaths {
                object: c.object.clone(), old: oldname.into(), new: newname.into(),
            });
        }
    }
    out
}

/// `ED_armature_bone_rename`: no-op when names match (within MAXBONENAME)
/// or the bone does not exist; the new name is made unique first, then
/// pose channels / anim paths / constraints are fixed via actions.
/// Returns the final name actually applied.
pub fn ed_armature_bone_rename(bones: &mut [NamedBone], oldname: &str, newname: &str,
                               objects_using: &[String],
                               constraints: &mut [ConstraintRef])
    -> Option<(String, Vec<RenameAction>)> {
    if oldname.chars().take(MAX_BONE_NAME).eq(newname.chars().take(MAX_BONE_NAME)) {
        return None;
    }
    let index = bones.iter().position(|b| b.name == oldname)?;
    let final_name = ed_armature_ebone_unique_name(bones, newname, None);
    bones[index].name = final_name.clone();
    let mut actions = vec![
        RenameAction::RenameEditBone { old: oldname.into(), new: final_name.clone() },
        RenameAction::TagDepsgraphSync,
    ];
    for object in objects_using {
        actions.push(RenameAction::RenamePoseChannel {
            object: object.clone(), old: oldname.into(), new: final_name.clone() });
        actions.push(RenameAction::FixAnimPaths {
            object: object.clone(),
            old_infix: rna_path_name_to_infix(oldname),
            new_infix: rna_path_name_to_infix(&final_name) });
        actions.extend(constraint_bone_name_fix(constraints, object, oldname, &final_name));
    }
    Some((final_name, actions))
}

/// `BLI_string_flip_side_name`: flip L/R side markers (suffix or prefix,
/// several spellings); optionally strip a trailing `.NNN` first.
pub fn flip_side_name(name: &str, do_strip_numbers: bool) -> String {
    let mut work = name.to_string();
    if do_strip_numbers {
        if let Some((stem, num)) = work.rsplit_once('.') {
            if !num.is_empty() && num.chars().all(|c| c.is_ascii_digit()) {
                work = stem.to_string();
            }
        }
    }
    for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L"),
                   (".l", ".r"), (".r", ".l"), ("_l", "_r"), ("_r", "_l"),
                   ("Left", "Right"), ("Right", "Left"),
                   ("left", "right"), ("right", "left"),
                   (".Left", ".Right"), (".Right", ".Left")] {
        if let Some(stem) = work.strip_suffix(a) {
            return format!("{stem}{b}");
        }
    }
    for (a, b) in [("L.", "R."), ("R.", "L."), ("L_", "R_"), ("R_", "L_"),
                   ("l.", "r."), ("r.", "l.")] {
        if let Some(stem) = work.strip_prefix(a) {
            return format!("{b}{stem}");
        }
    }
    work
}

/// `ED_armature_bones_flip_names`: two passes — blindly rename each bone
/// to its flipped name; bones whose rename did not land on the expected
/// name (conflict with a not-yet-flipped bone) are retried in pass two,
/// by which time the conflicting bone has moved away.
pub fn ed_armature_bones_flip_names(bones: &mut [NamedBone], names: &[String],
                                    do_strip_numbers: bool) -> Vec<RenameAction> {
    let mut actions = Vec::new();
    let mut conflicts: Vec<(String, String)> = Vec::new(); // (current, wanted)
    for name in names {
        let flipped = flip_side_name(name, do_strip_numbers);
        let mut cons = Vec::new();
        if let Some((applied, acts)) =
            ed_armature_bone_rename(bones, name, &flipped, &[], &mut cons) {
            actions.extend(acts);
            if applied != flipped {
                conflicts.push((applied, flipped));
            }
        }
    }
    for (current, wanted) in conflicts {
        let mut cons = Vec::new();
        if let Some((_, acts)) =
            ed_armature_bone_rename(bones, &current, &wanted, &[], &mut cons) {
            actions.extend(acts);
        }
    }
    actions
}

/// `bone_autoside_name`: tag the name with the side of `axis` the bone
/// falls on (head+tail sign), replacing any existing side tag for that
/// axis. Returns false when the bone straddles/centers on the axis or
/// already carries the right tag.
pub fn autoside_tag(axis: usize, positive: bool) -> &'static str {
    match (axis, positive) {
        (0, true) => ".R", (0, false) => ".L",
        (1, true) => ".Back", (1, false) => ".Front",
        (_, true) => ".Top", (_, false) => ".Bottom",
    }
}
pub fn bone_autoside_name_at(name: &str, axis: usize, head: f32, tail: f32) -> Option<String> {
    let sum = head + tail;
    if sum == 0.0 { return None; }
    let tag = autoside_tag(axis, sum > 0.0);
    // Strip an existing side tag for this axis before appending.
    let mut stem = name.to_string();
    for t in [".L", ".R", ".Front", ".Back", ".Top", ".Bottom",
              "_L", "_R", ".l", ".r"] {
        if let Some(s) = stem.strip_suffix(t) { stem = s.to_string(); break; }
    }
    let new = format!("{stem}{tag}");
    if new == name { None } else { Some(new) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub poll: &'static str,
}
pub const FLIP_NAMES_OP: OperatorDef = OperatorDef {
    name: "Flip Names", idname: "ARMATURE_OT_flip_names",
    description: "Flips (and corrects) the axis suffixes of the names of selected bones",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO, poll: "ED_operator_editarmature",
};
pub const AUTOSIDE_NAMES_OP: OperatorDef = OperatorDef {
    name: "Auto-Name by Axis", idname: "ARMATURE_OT_autoside_names",
    description: "Automatically renames the selected bones according to which side of the target axis they fall on",
    flag: OPTYPE_REGISTER | OPTYPE_UNDO, poll: "ED_operator_editarmature",
};
/// `do_strip_numbers` boolean property of flip-names.
pub const FLIP_NAMES_PROP: (&str, &str) = ("do_strip_numbers", "Strip Numbers");
/// Axis enum of autoside-names: (value, identifier, label, description).
pub const AUTOSIDE_AXIS_ITEMS: &[(i32, &str, &str, &str)] = &[
    (0, "XAXIS", "X-Axis", "Left/Right"),
    (1, "YAXIS", "Y-Axis", "Front/Back"),
    (2, "ZAXIS", "Z-Axis", "Top/Bottom"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled }

/// `armature_flip_names_exec`: selected bones (plus unselected mirrors
/// under mirror-edit) are flipped; notifiers recorded.
pub fn armature_flip_names_exec(bones: &mut [NamedBone], do_strip_numbers: bool,
                                mirror_edit: bool) -> (OpStatus, Vec<RenameAction>) {
    let mut names: Vec<String> = Vec::new();
    for b in bones.iter() {
        if b.selected {
            names.push(b.name.clone());
            if mirror_edit {
                let mirror = flip_side_name(&b.name, false);
                if mirror != b.name
                    && bones.iter().any(|m| m.name == mirror && !m.selected)
                    && !names.contains(&mirror) {
                    names.push(mirror);
                }
            }
        }
    }
    if names.is_empty() { return (OpStatus::Finished, vec![]); }
    let mut actions = ed_armature_bones_flip_names(bones, &names, do_strip_numbers);
    actions.push(RenameAction::NotifyRename);
    actions.push(RenameAction::NotifyAnimChannels);
    (OpStatus::Finished, actions)
}

/// `armature_autoside_names_exec`: editable bones renamed by axis side;
/// the mirrored bone is done first so it stays findable. Cancelled when
/// nothing changed.
pub fn armature_autoside_names_exec(bones: &mut [NamedBone], axis: usize,
                                    mirror_edit: bool) -> (OpStatus, Vec<RenameAction>) {
    let mut actions = Vec::new();
    let mut changed = false;
    let order: Vec<usize> = (0..bones.len()).collect();
    for i in order {
        if !bones[i].editable { continue; }
        if mirror_edit {
            let mirror = flip_side_name(&bones[i].name, false);
            if let Some(mi) = bones.iter().position(|b| b.name == mirror && !b.selected) {
                let (head, tail, mname) = (bones[mi].head[axis], bones[mi].tail[axis],
                                           bones[mi].name.clone());
                if let Some(new) = bone_autoside_name_at(&mname, axis, head, tail) {
                    let mut cons = Vec::new();
                    if let Some((_, acts)) =
                        ed_armature_bone_rename(bones, &mname, &new, &[], &mut cons) {
                        actions.extend(acts); changed = true;
                    }
                }
            }
        }
        let (head, tail, name) = (bones[i].head[axis], bones[i].tail[axis], bones[i].name.clone());
        if let Some(new) = bone_autoside_name_at(&name, axis, head, tail) {
            let mut cons = Vec::new();
            if let Some((_, acts)) = ed_armature_bone_rename(bones, &name, &new, &[], &mut cons) {
                actions.extend(acts); changed = true;
            }
        }
    }
    if !changed { return (OpStatus::Cancelled, actions); }
    actions.push(RenameAction::NotifyRename);
    actions.push(RenameAction::NotifyAnimChannels);
    actions.push(RenameAction::NotifyPose);
    (OpStatus::Finished, actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_names_number_and_default() {
        let bones = vec![NamedBone::new("Bone"), NamedBone::new("Bone.001"),
                         NamedBone::new("arm.L")];
        assert_eq!(ed_armature_ebone_unique_name(&bones, "Bone", None), "Bone.002");
        assert_eq!(ed_armature_ebone_unique_name(&bones, "", None), "Bone.002");
        assert_eq!(ed_armature_ebone_unique_name(&bones, "arm.L", Some(2)), "arm.L");
        assert_eq!(ed_armature_ebone_unique_name(&bones, "spine", None), "spine");
    }
    #[test]
    fn flip_side_spellings() {
        assert_eq!(flip_side_name("arm.L", false), "arm.R");
        assert_eq!(flip_side_name("L_arm", false), "R_arm");
        assert_eq!(flip_side_name("armLeft", false), "armRight");
        assert_eq!(flip_side_name("arm.R.001", true), "arm.L");
        assert_eq!(flip_side_name("arm.R.001", false), "arm.R.001");
        assert_eq!(flip_side_name("spine", false), "spine");
    }
    #[test]
    fn flip_pair_swaps_despite_conflict() {
        let mut bones = vec![NamedBone::new("arm.L"), NamedBone::new("arm.R")];
        bones[0].head = [1.0, 0.0, 0.0]; bones[1].head = [-1.0, 0.0, 0.0];
        ed_armature_bones_flip_names(&mut bones,
            &["arm.L".into(), "arm.R".into()], false);
        // The bone that was on +X (arm.L) must end up named arm.R and vice versa.
        assert_eq!(bones[0].name, "arm.R");
        assert_eq!(bones[1].name, "arm.L");
    }
    #[test]
    fn rename_fixes_constraints_and_paths() {
        let mut bones = vec![NamedBone::new("arm.L")];
        let mut cons = vec![
            ConstraintRef { object: "Cube".into(), constraint: "Copy".into(),
                            target_object: "Rig".into(), subtarget: "arm.L".into(),
                            is_action_constraint: false },
            ConstraintRef { object: "Cube".into(), constraint: "Other".into(),
                            target_object: "OtherRig".into(), subtarget: "arm.L".into(),
                            is_action_constraint: false },
        ];
        let (name, actions) = ed_armature_bone_rename(
            &mut bones, "arm.L", "arm.R", &["Rig".into()], &mut cons).unwrap();
        assert_eq!(name, "arm.R");
        assert_eq!(cons[0].subtarget, "arm.R");
        assert_eq!(cons[1].subtarget, "arm.L"); // different target object untouched
        assert!(actions.iter().any(|a| matches!(a, RenameAction::FixAnimPaths { .. })));
        assert!(ed_armature_bone_rename(&mut bones, "arm.R", "arm.R", &[], &mut cons).is_none());
        assert!(ed_armature_bone_rename(&mut bones, "nope", "x", &[], &mut cons).is_none());
    }
    #[test]
    fn autoside_by_axis() {
        assert_eq!(bone_autoside_name_at("arm", 0, 1.0, 2.0).unwrap(), "arm.R");
        assert_eq!(bone_autoside_name_at("arm.R", 0, -1.0, -2.0).unwrap(), "arm.L");
        assert_eq!(bone_autoside_name_at("arm.L", 0, -1.0, -2.0), None);
        assert_eq!(bone_autoside_name_at("arm", 0, -1.0, 1.0), None); // straddles
        assert_eq!(bone_autoside_name_at("arm", 2, 1.0, 1.0).unwrap(), "arm.Top");
        let mut bones = vec![NamedBone::new("spine")];
        let (status, _) = armature_autoside_names_exec(&mut bones, 0, false);
        assert_eq!(status, OpStatus::Cancelled);
    }
}
