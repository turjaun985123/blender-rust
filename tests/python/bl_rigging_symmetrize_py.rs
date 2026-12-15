//! Rust port of upstream Blender test `tests/python/bl_rigging_symmetrize.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_rigging_symmetrize.py";
pub const ORIGINAL_LINES: u32 = 434;
pub const STATUS: &str = "written-partial: live bpy armature/pose/constraint data and reference blend files omitted; symmetrize modelled";
/// Flip a bone/collection name's side suffix (.l/.r, _L/_R, left/right).
/// Returns None when the name has no recognisable side.
pub fn flip_name(name: &str) -> Option<String> {
    for (from, to) in [(".l", ".r"), (".r", ".l"), (".L", ".R"), (".R", ".L"),
                       ("_l", "_r"), ("_r", "_l"), ("_L", "_R"), ("_R", "_L"),
                       ("left", "right"), ("right", "left"),
                       ("Left", "Right"), ("Right", "Left")] {
        if let Some(stripped) = name.strip_suffix(from) {
            return Some(format!("{stripped}{to}"));
        }
    }
    None
}
#[derive(Clone, Debug, PartialEq)]
pub struct Constraint {
    pub name: String,
    pub kind: &'static str,
    pub target: Option<String>,
    pub subtarget: String,
    pub influence: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Bone {
    pub name: String,
    pub head: (f64, f64, f64),
    pub tail: (f64, f64, f64),
    pub parent: Option<String>,
    pub selected: bool,
    pub location: (f64, f64, f64),
    pub rotation: (f64, f64, f64),
    pub rotation_mode: &'static str,
    pub scale: (f64, f64, f64),
    pub bendy_segments: u32,
    pub bendy_in: f64,
    pub bendy_out: f64,
    pub ik_stretch: f64,
    pub constraints: Vec<Constraint>,
    pub collections: Vec<String>,
}
impl Bone {
    pub fn new(name: &str, head: (f64, f64, f64), tail: (f64, f64, f64)) -> Self {
        Self { name: name.to_string(), head, tail, parent: None, selected: false,
               location: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0),
               rotation_mode: "QUATERNION", scale: (1.0, 1.0, 1.0),
               bendy_segments: 1, bendy_in: 0.0, bendy_out: 0.0, ik_stretch: 0.0,
               constraints: Vec::new(), collections: Vec::new() }
    }
    /// Mirrored copy: X flipped, roll/rotation mirrored, constraint
    /// subtargets flipped when they name a flippable bone.
    pub fn mirrored(&self, new_name: &str) -> Bone {
        let mut bone = self.clone();
        bone.name = new_name.to_string();
        bone.head.0 = -bone.head.0;
        bone.tail.0 = -bone.tail.0;
        bone.location.0 = -bone.location.0;
        bone.rotation.1 = -bone.rotation.1;
        bone.rotation.2 = -bone.rotation.2;
        if let Some(parent) = &self.parent {
            bone.parent = Some(flip_name(parent).unwrap_or_else(|| parent.clone()));
        }
        for constraint in &mut bone.constraints {
            if let Some(flipped) = flip_name(&constraint.subtarget) {
                constraint.subtarget = flipped;
            }
        }
        bone.collections = self.collections.iter()
            .map(|c| flip_name(c).unwrap_or_else(|| c.clone())).collect();
        bone
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BoneCollection {
    pub name: String,
    pub parent: Option<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Armature {
    pub edit_bones: Vec<Bone>,
    pub collections: Vec<BoneCollection>,
}
impl Armature {
    pub fn bone(&self, name: &str) -> Option<&Bone> {
        self.edit_bones.iter().find(|b| b.name == name)
    }
    pub fn has_bone(&self, name: &str) -> bool { self.bone(name).is_some() }
    pub fn has_collection(&self, name: &str) -> bool {
        self.collections.iter().any(|c| c.name == name)
    }
    pub fn collection(&self, name: &str) -> Option<&BoneCollection> {
        self.collections.iter().find(|c| c.name == name)
    }
    pub fn assign_collection(&mut self, bone_name: &str, collection: &str) -> bool {
        if !self.has_collection(collection) { return false; }
        match self.edit_bones.iter_mut().find(|b| b.name == bone_name) {
            Some(bone) => {
                if !bone.collections.iter().any(|c| c == collection) {
                    bone.collections.push(collection.to_string());
                }
                true
            }
            None => false,
        }
    }
    /// Symmetrize selected bones: create/update the flipped counterpart,
    /// creating flipped collections when missing (with the same parent).
    /// Nothing selected means nothing symmetrized.
    pub fn symmetrize(&mut self) {
        let selected: Vec<Bone> = self.edit_bones.iter().filter(|b| b.selected).cloned().collect();
        for bone in selected {
            let Some(flipped_name) = flip_name(&bone.name) else { continue };
            // Ensure flipped collections exist.
            for collection in &bone.collections {
                if let Some(flipped) = flip_name(collection) {
                    if !self.has_collection(&flipped) {
                        let parent = self.collection(collection).and_then(|c| c.parent.clone());
                        self.collections.push(BoneCollection { name: flipped, parent });
                    }
                }
            }
            let mirrored = bone.mirrored(&flipped_name);
            match self.edit_bones.iter_mut().find(|b| b.name == flipped_name) {
                Some(existing) => *existing = mirrored,
                None => self.edit_bones.push(mirrored),
            }
        }
    }
}
pub fn create_armature() -> Armature {
    let mut arm = Armature::default();
    let mut root = Bone::new("root", (0.0, 0.0, 0.0), (0.0, 0.0, 1.0));
    root.selected = false;
    let mut left = Bone::new("arm.l", (0.5, 0.0, 1.0), (1.5, 0.0, 1.0));
    left.parent = Some("root".to_string());
    left.selected = true;
    left.bendy_segments = 4;
    left.ik_stretch = 0.5;
    left.constraints.push(Constraint {
        name: "Copy Location".into(), kind: "COPY_LOCATION",
        target: Some("Armature".into()), subtarget: "target.l".into(), influence: 1.0,
    });
    let mut target = Bone::new("target.l", (2.0, 0.0, 1.0), (2.0, 0.0, 1.5));
    target.selected = true;
    arm.edit_bones = vec![root, left, target];
    arm
}
pub fn create_copy_loc_constraint(bone: &mut Bone, target: &str, subtarget: &str) {
    bone.constraints.push(Constraint {
        name: "Copy Location".into(), kind: "COPY_LOCATION",
        target: Some(target.to_string()), subtarget: subtarget.to_string(), influence: 1.0,
    });
}
/// assertEqualSymmetrize helpers.
pub fn check_loc_rot_scale(bone: &Bone, expected: &Bone) {
    assert_eq!(bone.location, expected.location, "location mismatch on {}", bone.name);
    assert_eq!(bone.rotation, expected.rotation, "rotation mismatch on {}", bone.name);
    assert_eq!(bone.scale, expected.scale, "scale mismatch on {}", bone.name);
    assert_eq!(bone.rotation_mode, expected.rotation_mode,
               "rotation mode does not match on bone {}", bone.name);
}
pub fn check_parent(bone: &Bone, expected: &Bone) {
    assert_eq!(bone.parent, expected.parent, "parent mismatch on {}", bone.name);
}
pub fn check_bendy_bones(bone: &Bone, expected: &Bone) {
    assert_eq!(bone.bendy_segments, expected.bendy_segments);
    assert!((bone.bendy_in - expected.bendy_in).abs() < 1e-6);
    assert!((bone.bendy_out - expected.bendy_out).abs() < 1e-6);
}
pub fn check_ik(bone: &Bone, expected: &Bone) {
    assert!((bone.ik_stretch - expected.ik_stretch).abs() < 1e-6);
}
pub fn check_constraints(bone: &Bone, expected: &Bone) {
    assert_eq!(bone.constraints.len(), expected.constraints.len());
    for constraint in &expected.constraints {
        let found = bone.constraints.iter().find(|c| c.name == constraint.name)
            .unwrap_or_else(|| panic!("constraint {} missing on {}", constraint.name, bone.name));
        assert_eq!(found.subtarget, constraint.subtarget);
        assert!((found.influence - constraint.influence).abs() < 1e-6);
    }
}
pub fn assert_equal_symmetrize(input: &Armature, expected: &Armature) {
    assert_eq!(input.edit_bones.len(), expected.edit_bones.len(),
               "bone count mismatch");
    for expected_bone in &expected.edit_bones {
        let bone = input.bone(&expected_bone.name)
            .unwrap_or_else(|| panic!("bone {} missing", expected_bone.name));
        check_loc_rot_scale(bone, expected_bone);
        check_parent(bone, expected_bone);
        check_bendy_bones(bone, expected_bone);
        check_ik(bone, expected_bone);
        check_constraints(bone, expected_bone);
    }
}
pub fn main() {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_symmetrize_operator() {
        let mut arm = create_armature();
        arm.symmetrize();
        // Expected: root + both sides of arm/target.
        let mut expected = create_armature();
        expected.edit_bones.push(expected.bone("arm.l").unwrap().mirrored("arm.r"));
        expected.edit_bones.push(expected.bone("target.l").unwrap().mirrored("target.r"));
        assert_equal_symmetrize(&arm, &expected);
        assert_eq!(arm.bone("arm.r").unwrap().head.0, -0.5);
        assert_eq!(arm.bone("arm.r").unwrap().constraints[0].subtarget, "target.r");
        // Symmetrizing again is idempotent.
        arm.symmetrize();
        assert_equal_symmetrize(&arm, &expected);
    }
    #[test] fn test_symmetrize_selection() {
        let mut arm = Armature::default();
        arm.edit_bones.push(Bone::new("test.l", (1.0, 0.0, 0.0), (2.0, 0.0, 0.0)));
        arm.symmetrize();
        assert_eq!(arm.edit_bones.len(), 1, "nothing selected, nothing symmetrized");
        arm.edit_bones[0].selected = true;
        arm.symmetrize();
        assert_eq!(arm.edit_bones.len(), 2);
        assert!(arm.has_bone("test.r"));
        assert!(arm.has_bone("test.l"));
    }
    #[test] fn test_symmetrize_constraint_sub_target() {
        let mut arm = Armature::default();
        let mut bone = Bone::new("test.l", (1.0, 0.0, 0.0), (2.0, 0.0, 0.0));
        bone.selected = true;
        create_copy_loc_constraint(&mut bone, "Armature", "target.l");
        arm.edit_bones.push(bone);
        arm.symmetrize();
        assert_eq!(arm.edit_bones.len(), 2);
        let right = arm.bone("test.r").unwrap();
        assert_eq!(right.constraints.len(), 1);
        assert_eq!(right.constraints[0].subtarget, "target.r");
    }
    #[test] fn test_symmetrize_invalid_subtarget() {
        let mut arm = Armature::default();
        let mut bone = Bone::new("test.l", (1.0, 0.0, 0.0), (2.0, 0.0, 0.0));
        bone.selected = true;
        create_copy_loc_constraint(&mut bone, "Armature", "invalid_subtarget");
        arm.edit_bones.push(bone);
        arm.symmetrize();
        assert_eq!(arm.edit_bones.len(), 2);
        let right = arm.bone("test.r").unwrap();
        assert_eq!(right.constraints.len(), 1);
        assert_eq!(right.constraints[0].subtarget, "invalid_subtarget");
    }
    fn collection_armature() -> Armature {
        let mut arm = Armature::default();
        arm.collections = vec![
            BoneCollection { name: "collection.l".into(), parent: Some("parent".into()) },
            BoneCollection { name: "parent".into(), parent: None },
        ];
        let mut bone = Bone::new("test.l", (1.0, 0.0, 0.0), (2.0, 0.0, 0.0));
        bone.selected = true;
        arm.edit_bones.push(bone);
        assert!(arm.assign_collection("test.l", "collection.l"));
        assert_eq!(arm.bone("test.l").unwrap().collections.len(), 1);
        arm
    }
    #[test] fn test_symmetrize_to_existing_collection() {
        let mut arm = collection_armature();
        arm.collections.push(BoneCollection { name: "collection.r".into(),
                                              parent: Some("other".into()) });
        arm.symmetrize();
        let right = arm.bone("test.r").unwrap();
        assert_eq!(right.collections.len(), 1);
        assert_eq!(right.collections[0], "collection.r");
        assert_ne!(arm.collection("collection.r").unwrap().parent,
                   arm.collection("collection.l").unwrap().parent);
    }
    #[test] fn test_no_symmetrize() {
        // A collection without a flippable name is shared, not duplicated.
        let mut arm = Armature::default();
        arm.collections.push(BoneCollection { name: "non_flip".into(), parent: None });
        let mut bone = Bone::new("test.l", (1.0, 0.0, 0.0), (2.0, 0.0, 0.0));
        bone.selected = true;
        arm.edit_bones.push(bone);
        assert!(arm.assign_collection("test.l", "non_flip"));
        arm.symmetrize();
        let right = arm.bone("test.r").unwrap();
        assert_eq!(right.collections.len(), 1);
        assert_eq!(right.collections[0], "non_flip");
    }
    #[test] fn test_create_missing_collection() {
        let mut arm = collection_armature();
        assert!(!arm.has_collection("collection.r"));
        arm.symmetrize();
        assert!(arm.has_collection("collection.r"));
        assert_eq!(arm.collection("collection.r").unwrap().parent,
                   arm.collection("collection.l").unwrap().parent);
    }
    #[test] fn test_symmetrize_to_existing_bone() {
        let mut arm = Armature::default();
        let mut left = Bone::new("test.l", (1.0, 0.0, 0.0), (2.0, 0.0, 0.0));
        left.selected = true;
        arm.edit_bones.push(left);
        arm.edit_bones.push(Bone::new("test.r", (9.0, 9.0, 9.0), (9.0, 9.0, 10.0)));
        arm.symmetrize();
        assert_eq!(arm.edit_bones.len(), 2, "existing bone updated, not duplicated");
        assert_eq!(arm.bone("test.r").unwrap().head, (-1.0, 0.0, 0.0));
    }
}
