//! Rigify "Cat" metarig definition, converted from the upstream
//! generated Python metarig script into plain Rust data.
//!
//! The upstream `create(obj)` builds the metarig imperatively through
//! bpy: it switches to EDIT mode, installs the rigify color sets,
//! replaces all bone collections, creates every edit bone (head, tail,
//! roll, connect flag, parent), switches to OBJECT mode to stamp each
//! pose bone with its rigify type, locks, rotation mode, collection
//! assignment, rigify parameters and collection references, then back
//! in EDIT mode selects every bone, sets `bbone_x = bbone_z =
//! length * 0.05`, makes each bone active in turn (so the last bone
//! ends active) and resets the active collection index to 0.
//!
//! Here the complete tables are extracted as data (no truncation) and
//! [`create_plan`] reproduces that step sequence against the data, so a
//! future bpy-equivalent backend can replay it. Actually creating
//! armature / edit-bone / pose-bone datablocks through bpy is the
//! named omission; nothing here talks to Blender.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/metarigs/Animals/cat.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2854;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy armature/edit-bone/pose-bone creation omitted (full metarig tables, validation and create plan only)";

/// Every pose bone in the upstream script gets all locks cleared:
/// `lock_location`, `lock_rotation` and `lock_scale` are
/// `(False, False, False)` and `lock_rotation_w` is `False`.
pub const LOCK_LOCATION: [bool; 3] = [false, false, false];
/// See [`LOCK_LOCATION`].
pub const LOCK_ROTATION: [bool; 3] = [false, false, false];
/// See [`LOCK_LOCATION`].
pub const LOCK_ROTATION_W: bool = false;
/// See [`LOCK_LOCATION`].
pub const LOCK_SCALE: [bool; 3] = [false, false, false];

/// `bbone_x`/`bbone_z` are set to this fraction of the bone length in
/// the upstream final selection pass.
pub const BBONE_SIZE_FRACTION: f32 = 0.05;

/// One rigify color set (`arm.rigify_colors[i]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorSet {
    pub name: &'static str,
    pub active: [f32; 3],
    pub normal: [f32; 3],
    pub select: [f32; 3],
    pub standard_colors_lock: bool,
}

/// One bone collection created by the upstream `add_bone_collection`
/// helper (`sel_set` defaults to `False` when not passed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoneCollection {
    pub name: &'static str,
    pub ui_row: i32,
    pub ui_title: &'static str,
    pub sel_set: bool,
    pub color_set_id: i32,
}

/// A rigify parameter value; upstream assigns each inside
/// `try/except AttributeError`, so unknown parameters are skipped by
/// the rig type that does not define them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParamValue {
    Bool(bool),
    Int(i64),
    Float(f32),
    Text(&'static str),
    Bool3([bool; 3]),
}

/// One `pbone.rigify_parameters.<name> = <value>` assignment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigifyParam {
    pub name: &'static str,
    pub value: ParamValue,
}

/// One `assign_bone_collection_refs(params, attr, coll...)` call: the
/// `<attr>_coll_refs` list of the bone's rigify parameters receives
/// references to the named collections (skipped upstream when the rig
/// type has no such list).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollectionRef {
    pub attr: &'static str,
    pub collections: &'static [&'static str],
}

/// One metarig bone: edit-bone geometry plus pose-bone rigify setup,
/// in upstream creation order (parents always precede children).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bone {
    pub name: &'static str,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub use_connect: bool,
    pub parent: Option<&'static str>,
    /// `pbone.rigify_type`; empty means the bone is a plain chain bone
    /// owned by an ancestor's rig type.
    pub rigify_type: &'static str,
    pub rotation_mode: &'static str,
    /// Collections the pose bone is assigned to (upstream asserts it
    /// starts in none).
    pub collections: &'static [&'static str],
    pub params: &'static [RigifyParam],
    pub collection_refs: &'static [CollectionRef],
}

impl Bone {
    /// Euclidean head-to-tail length, as `edit_bone.length` upstream.
    pub fn length(&self) -> f32 {
        let d = [
            self.tail[0] - self.head[0],
            self.tail[1] - self.head[1],
            self.tail[2] - self.head[2],
        ];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    }

    /// The `bbone_x`/`bbone_z` size the final pass assigns.
    pub fn bbone_size(&self) -> f32 {
        self.length() * BBONE_SIZE_FRACTION
    }

    pub fn is_root(&self) -> bool {
        self.parent.is_none()
    }

    /// Side suffix of the bone name: `Some('L')`, `Some('R')` or
    /// `None` for centre bones (`.L`/`.R` may be followed by a
    /// `.NNN` duplicate suffix).
    pub fn side(&self) -> Option<char> {
        for part in self.name.split('.') {
            if part == "L" {
                return Some('L');
            }
            if part == "R" {
                return Some('R');
            }
        }
        None
    }
}

/// The whole metarig definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metarig {
    pub color_sets: &'static [ColorSet],
    pub collections: &'static [BoneCollection],
    pub bones: &'static [Bone],
}

impl Metarig {
    pub fn bone(&self, name: &str) -> Option<&'static Bone> {
        self.bones.iter().find(|b| b.name == name)
    }

    pub fn collection(&self, name: &str) -> Option<&'static BoneCollection> {
        self.collections.iter().find(|c| c.name == name)
    }

    pub fn roots(&self) -> impl Iterator<Item = &'static Bone> {
        self.bones.iter().filter(|b| b.is_root())
    }

    pub fn children_of(&self, name: &str) -> impl Iterator<Item = &'static Bone> + '_ {
        self.bones.iter().filter(move |b| b.parent == Some(name))
    }

    /// Bones carrying a rig type (the rig-component roots), in
    /// creation order.
    pub fn rig_component_roots(&self) -> impl Iterator<Item = &'static Bone> {
        self.bones.iter().filter(|b| !b.rigify_type.is_empty())
    }

    pub fn bones_in_collection(
        &self,
        collection: &str,
    ) -> impl Iterator<Item = &'static Bone> + '_ {
        self.bones
            .iter()
            .filter(move |b| b.collections.contains(&collection))
    }

    /// The bone left active by the upstream final pass: every bone is
    /// made active in creation order, so the last one wins.
    pub fn final_active_bone(&self) -> Option<&'static Bone> {
        self.bones.last()
    }

    /// Structural checks the upstream script relies on implicitly:
    /// unique bone/collection names, parents created before children,
    /// and every assigned/referenced collection declared.
    pub fn validate(&self) -> Result<(), ValidationError> {
        for (i, bone) in self.bones.iter().enumerate() {
            if self.bones[..i].iter().any(|b| b.name == bone.name) {
                return Err(ValidationError::DuplicateBone(bone.name));
            }
            if let Some(parent) = bone.parent {
                if !self.bones[..i].iter().any(|b| b.name == parent) {
                    return Err(ValidationError::ParentNotCreatedFirst {
                        bone: bone.name,
                        parent,
                    });
                }
            }
            for coll in bone.collections {
                if self.collection(coll).is_none() {
                    return Err(ValidationError::UnknownCollection {
                        bone: bone.name,
                        collection: coll,
                    });
                }
            }
            for refs in bone.collection_refs {
                for coll in refs.collections {
                    if self.collection(coll).is_none() {
                        return Err(ValidationError::UnknownCollection {
                            bone: bone.name,
                            collection: coll,
                        });
                    }
                }
            }
        }
        for (i, coll) in self.collections.iter().enumerate() {
            if self.collections[..i].iter().any(|c| c.name == coll.name) {
                return Err(ValidationError::DuplicateCollection(coll.name));
            }
        }
        Ok(())
    }
}

/// A structural problem found by [`Metarig::validate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationError {
    DuplicateBone(&'static str),
    DuplicateCollection(&'static str),
    ParentNotCreatedFirst {
        bone: &'static str,
        parent: &'static str,
    },
    UnknownCollection {
        bone: &'static str,
        collection: &'static str,
    },
}

/// One step of the upstream `create(obj)`, in order, for a future
/// bpy-equivalent backend to replay against [`METARIG`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateStep {
    /// `bpy.ops.object.mode_set(mode='EDIT')`.
    EnterEditMode,
    /// Append one entry to `arm.rigify_colors` and fill it in.
    AddColorSet(&'static str),
    /// Remove every pre-existing bone collection.
    RemoveExistingCollections,
    /// `arm.collections.new(name)` plus the rigify UI fields.
    AddBoneCollection(&'static str),
    /// Create the edit bone with geometry, roll, connect and parent.
    CreateEditBone(&'static str),
    /// `bpy.ops.object.mode_set(mode='OBJECT')`.
    EnterObjectMode,
    /// Stamp rigify type, locks, rotation mode, collections, params
    /// and collection refs on the pose bone.
    ConfigurePoseBone(&'static str),
    /// Deselect all edit bones, then select every created bone, set
    /// its bbone size and make it active, in creation order.
    SelectAllAndSizeBbone,
    /// `arm.collections.active_index = 0`; `create` returns the
    /// name-to-name bone map.
    ResetActiveCollection,
}

/// The full upstream creation sequence for this metarig.
pub fn create_plan() -> Vec<CreateStep> {
    let mut steps = vec![CreateStep::EnterEditMode];
    steps.extend(METARIG.color_sets.iter().map(|c| CreateStep::AddColorSet(c.name)));
    steps.push(CreateStep::RemoveExistingCollections);
    steps.extend(
        METARIG
            .collections
            .iter()
            .map(|c| CreateStep::AddBoneCollection(c.name)),
    );
    steps.extend(METARIG.bones.iter().map(|b| CreateStep::CreateEditBone(b.name)));
    steps.push(CreateStep::EnterObjectMode);
    steps.extend(
        METARIG
            .bones
            .iter()
            .map(|b| CreateStep::ConfigurePoseBone(b.name)),
    );
    steps.push(CreateStep::EnterEditMode);
    steps.push(CreateStep::SelectAllAndSizeBbone);
    steps.push(CreateStep::ResetActiveCollection);
    steps
}

/// The upstream `create(obj)` entry point, minus bpy: returns the
/// metarig definition (upstream returns the bone name map; here the
/// bones themselves, in creation order).
pub fn create() -> &'static Metarig {
    &METARIG
}

/// Rigify color sets, in upstream order.
pub static COLOR_SETS: &[ColorSet] = &[
    ColorSet { name: "Root", active: [0.5490, 1.0000, 1.0000], normal: [0.4353, 0.1843, 0.4157], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
    ColorSet { name: "IK", active: [0.5490, 1.0000, 1.0000], normal: [0.6039, 0.0000, 0.0000], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
    ColorSet { name: "Special", active: [0.5490, 1.0000, 1.0000], normal: [0.9569, 0.7882, 0.0471], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
    ColorSet { name: "Tweak", active: [0.5490, 1.0000, 1.0000], normal: [0.0392, 0.2118, 0.5804], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
    ColorSet { name: "FK", active: [0.5490, 1.0000, 1.0000], normal: [0.1176, 0.5686, 0.0353], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
    ColorSet { name: "Extra", active: [0.5490, 1.0000, 1.0000], normal: [0.9686, 0.2510, 0.0941], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
];

/// Bone collections, in upstream creation order.
pub static COLLECTIONS: &[BoneCollection] = &[
    BoneCollection { name: "Face", ui_row: 1, ui_title: "", sel_set: false, color_set_id: 5 },
    BoneCollection { name: "Face (Primary)", ui_row: 2, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Face (Secondary)", ui_row: 2, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Spine", ui_row: 4, ui_title: "", sel_set: false, color_set_id: 3 },
    BoneCollection { name: "Spine (Tweak)", ui_row: 5, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Paws", ui_row: 7, ui_title: "", sel_set: false, color_set_id: 6 },
    BoneCollection { name: "Paws (Tweak)", ui_row: 8, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Arm.L (IK)", ui_row: 10, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Arm.L (FK)", ui_row: 11, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Arm.L (Tweak)", ui_row: 12, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Arm.R (IK)", ui_row: 10, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Arm.R (FK)", ui_row: 11, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Arm.R (Tweak)", ui_row: 12, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Leg.L (IK)", ui_row: 14, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Leg.L (FK)", ui_row: 15, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Leg.L (Tweak)", ui_row: 16, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Leg.R (IK)", ui_row: 14, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Leg.R (FK)", ui_row: 15, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Leg.R (Tweak)", ui_row: 16, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Tail", ui_row: 18, ui_title: "", sel_set: false, color_set_id: 3 },
    BoneCollection { name: "Tail (Tweaks)", ui_row: 19, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Root", ui_row: 22, ui_title: "", sel_set: false, color_set_id: 1 },
];

/// Bones, in upstream creation order.
pub static BONES: &[Bone] = &[
    Bone { name: "spine", head: [0.0000, 0.1499, 0.2500], tail: [0.0000, 0.0769, 0.2272], roll: 0.0000, use_connect: false, parent: None, rigify_type: "spines.basic_spine", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Face (Primary)"] }, CollectionRef { attr: "fk", collections: &["Face (Primary)"] }] },
    Bone { name: "tail.001", head: [0.0000, 0.1499, 0.2500], tail: [-0.0000, 0.2460, 0.2324], roll: 0.0000, use_connect: false, parent: Some("spine"), rigify_type: "spines.basic_tail", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, true, true]) }, RigifyParam { name: "connect_chain", value: ParamValue::Bool(true) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Tail (Tweaks)"] }] },
    Bone { name: "spine.001", head: [0.0000, 0.0769, 0.2272], tail: [0.0000, 0.0180, 0.2240], roll: 0.0000, use_connect: true, parent: Some("spine"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "pelvis.L", head: [0.0000, 0.1499, 0.2500], tail: [0.0391, 0.1124, 0.2699], roll: 2.3502, use_connect: false, parent: Some("spine"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "pelvis.R", head: [0.0000, 0.1499, 0.2500], tail: [-0.0391, 0.1124, 0.2699], roll: -2.3502, use_connect: false, parent: Some("spine"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "pelvis.C", head: [0.0000, 0.1499, 0.2500], tail: [0.0000, 0.1344, 0.1727], roll: -0.0000, use_connect: false, parent: Some("spine"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }, RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "tail.002", head: [-0.0000, 0.2460, 0.2324], tail: [-0.0000, 0.3513, 0.2284], roll: 0.0000, use_connect: true, parent: Some("tail.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.002", head: [0.0000, 0.0180, 0.2240], tail: [0.0000, -0.0513, 0.2271], roll: 0.0000, use_connect: true, parent: Some("spine.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "thigh.L", head: [0.0291, 0.1148, 0.2460], tail: [0.0293, 0.1074, 0.1682], roll: 3.1383, use_connect: false, parent: Some("pelvis.L"), rigify_type: "limbs.rear_paw", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }, RigifyParam { name: "segments", value: ParamValue::Int(2) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Leg.L (FK)"] }, CollectionRef { attr: "tweak", collections: &["Leg.L (Tweak)"] }] },
    Bone { name: "thigh.R", head: [-0.0291, 0.1148, 0.2460], tail: [-0.0293, 0.1074, 0.1682], roll: -3.1383, use_connect: false, parent: Some("pelvis.R"), rigify_type: "limbs.rear_paw", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Leg.R (FK)"] }, CollectionRef { attr: "tweak", collections: &["Leg.R (Tweak)"] }] },
    Bone { name: "tail.003", head: [-0.0000, 0.3513, 0.2284], tail: [-0.0000, 0.4543, 0.2321], roll: 0.0000, use_connect: true, parent: Some("tail.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.003", head: [0.0000, -0.0513, 0.2271], tail: [0.0000, -0.1571, 0.2355], roll: 0.0000, use_connect: true, parent: Some("spine.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "belly.C", head: [0.0000, -0.0081, 0.1829], tail: [0.0000, -0.0081, 0.1383], roll: 6.2832, use_connect: false, parent: Some("spine.002"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "shin.L", head: [0.0293, 0.1074, 0.1682], tail: [0.0293, 0.1684, 0.1073], roll: 3.1416, use_connect: true, parent: Some("thigh.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "shin.R", head: [-0.0293, 0.1074, 0.1682], tail: [-0.0293, 0.1684, 0.1073], roll: -3.1416, use_connect: true, parent: Some("thigh.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "tail.004", head: [-0.0000, 0.4543, 0.2321], tail: [-0.0000, 0.5531, 0.2488], roll: 0.0000, use_connect: true, parent: Some("tail.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.004", head: [0.0000, -0.1571, 0.2355], tail: [0.0000, -0.1736, 0.2395], roll: 0.0000, use_connect: false, parent: Some("spine.003"), rigify_type: "spines.super_head", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "connect_chain", value: ParamValue::Bool(true) }], collection_refs: &[] },
    Bone { name: "Breast.C", head: [0.0000, -0.1169, 0.1866], tail: [0.0000, -0.1279, 0.1479], roll: -6.2832, use_connect: false, parent: Some("spine.003"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "shoulder.L", head: [0.0111, -0.0973, 0.2645], tail: [0.0346, -0.1427, 0.2105], roll: 2.2707, use_connect: false, parent: Some("spine.003"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Spine"],
        params: &[RigifyParam { name: "make_control", value: ParamValue::Bool(true) }, RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "shoulder.R", head: [-0.0111, -0.0973, 0.2645], tail: [-0.0346, -0.1427, 0.2105], roll: -2.2707, use_connect: false, parent: Some("spine.003"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Spine"],
        params: &[RigifyParam { name: "make_control", value: ParamValue::Bool(true) }, RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "foot.L", head: [0.0293, 0.1684, 0.1073], tail: [0.0293, 0.1530, 0.0167], roll: 3.1416, use_connect: true, parent: Some("shin.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "foot.R", head: [-0.0293, 0.1684, 0.1073], tail: [-0.0293, 0.1530, 0.0167], roll: -3.1416, use_connect: true, parent: Some("shin.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.005", head: [0.0000, -0.1736, 0.2395], tail: [0.0000, -0.1860, 0.2445], roll: 0.0000, use_connect: true, parent: Some("spine.004"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "upper_arm.L", head: [0.0313, -0.1292, 0.2018], tail: [0.0313, -0.0998, 0.1235], roll: 3.1416, use_connect: false, parent: Some("shoulder.L"), rigify_type: "limbs.front_paw", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Arm.L (FK)"] }, CollectionRef { attr: "tweak", collections: &["Arm.L (Tweak)"] }] },
    Bone { name: "upper_arm.R", head: [-0.0313, -0.1292, 0.2018], tail: [-0.0313, -0.0998, 0.1235], roll: -3.1416, use_connect: false, parent: Some("shoulder.R"), rigify_type: "limbs.front_paw", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }, RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Arm.R (FK)"] }, CollectionRef { attr: "tweak", collections: &["Arm.R (Tweak)"] }] },
    Bone { name: "r_toe.L", head: [0.0293, 0.1530, 0.0167], tail: [0.0293, 0.1334, 0.0039], roll: 3.1416, use_connect: true, parent: Some("foot.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_toe.R", head: [-0.0293, 0.1530, 0.0167], tail: [-0.0293, 0.1334, 0.0039], roll: -3.1416, use_connect: true, parent: Some("foot.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.006", head: [0.0000, -0.1860, 0.2445], tail: [0.0000, -0.2599, 0.2789], roll: 0.0000, use_connect: true, parent: Some("spine.005"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "forearm.L", head: [0.0313, -0.0998, 0.1235], tail: [0.0313, -0.1178, 0.0248], roll: 3.1416, use_connect: true, parent: Some("upper_arm.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "forearm.R", head: [-0.0313, -0.0998, 0.1235], tail: [-0.0313, -0.1178, 0.0248], roll: -3.1416, use_connect: true, parent: Some("upper_arm.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.001.L", head: [0.0220, 0.1457, 0.0123], tail: [0.0215, 0.1401, 0.0123], roll: 0.0014, use_connect: false, parent: Some("r_toe.L"), rigify_type: "limbs.super_palm", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[RigifyParam { name: "palm_both_sides", value: ParamValue::Bool(true) }], collection_refs: &[] },
    Bone { name: "r_palm.002.L", head: [0.0297, 0.1458, 0.0123], tail: [0.0311, 0.1393, 0.0123], roll: -0.0005, use_connect: false, parent: Some("r_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.003.L", head: [0.0363, 0.1473, 0.0123], tail: [0.0376, 0.1407, 0.0123], roll: 0.0000, use_connect: false, parent: Some("r_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.004.L", head: [0.0449, 0.1501, 0.0123], tail: [0.0466, 0.1479, 0.0123], roll: -0.0004, use_connect: false, parent: Some("r_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.001.R", head: [-0.0220, 0.1457, 0.0123], tail: [-0.0215, 0.1401, 0.0123], roll: -0.0014, use_connect: false, parent: Some("r_toe.R"), rigify_type: "limbs.super_palm", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[RigifyParam { name: "palm_both_sides", value: ParamValue::Bool(true) }], collection_refs: &[] },
    Bone { name: "r_palm.002.R", head: [-0.0297, 0.1458, 0.0123], tail: [-0.0311, 0.1393, 0.0123], roll: 0.0005, use_connect: false, parent: Some("r_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.003.R", head: [-0.0363, 0.1473, 0.0123], tail: [-0.0376, 0.1407, 0.0123], roll: -0.0000, use_connect: false, parent: Some("r_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.004.R", head: [-0.0449, 0.1501, 0.0123], tail: [-0.0466, 0.1479, 0.0123], roll: 0.0004, use_connect: false, parent: Some("r_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "face", head: [0.0000, -0.1860, 0.2445], tail: [0.0000, -0.1860, 0.3056], roll: 0.0000, use_connect: false, parent: Some("spine.006"), rigify_type: "faces.super_face", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[CollectionRef { attr: "secondary", collections: &["Face (Secondary)"] }, CollectionRef { attr: "primary", collections: &["Face (Primary)"] }] },
    Bone { name: "hand.L", head: [0.0313, -0.1178, 0.0248], tail: [0.0313, -0.1261, 0.0108], roll: 3.1416, use_connect: true, parent: Some("forearm.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "hand.R", head: [-0.0313, -0.1178, 0.0248], tail: [-0.0313, -0.1261, 0.0108], roll: -3.1416, use_connect: true, parent: Some("forearm.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_index.001.L", head: [0.0215, 0.1367, 0.0087], tail: [0.0217, 0.1325, 0.0070], roll: -0.3427, use_connect: false, parent: Some("r_palm.001.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_middle.001.L", head: [0.0311, 0.1358, 0.0117], tail: [0.0324, 0.1297, 0.0092], roll: -1.0029, use_connect: false, parent: Some("r_palm.002.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_ring.001.L", head: [0.0376, 0.1372, 0.0117], tail: [0.0389, 0.1311, 0.0092], roll: -1.0029, use_connect: false, parent: Some("r_palm.003.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_pinky.001.L", head: [0.0466, 0.1444, 0.0083], tail: [0.0476, 0.1412, 0.0074], roll: -1.7551, use_connect: false, parent: Some("r_palm.004.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_index.001.R", head: [-0.0215, 0.1367, 0.0087], tail: [-0.0217, 0.1325, 0.0070], roll: 0.3427, use_connect: false, parent: Some("r_palm.001.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_middle.001.R", head: [-0.0311, 0.1358, 0.0117], tail: [-0.0324, 0.1297, 0.0092], roll: 1.0029, use_connect: false, parent: Some("r_palm.002.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_ring.001.R", head: [-0.0376, 0.1372, 0.0117], tail: [-0.0389, 0.1311, 0.0092], roll: 1.0029, use_connect: false, parent: Some("r_palm.003.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_pinky.001.R", head: [-0.0466, 0.1444, 0.0083], tail: [-0.0476, 0.1412, 0.0074], roll: 1.7551, use_connect: false, parent: Some("r_palm.004.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "nose", head: [0.0000, -0.2709, 0.2463], tail: [0.0000, -0.2705, 0.2315], roll: -0.0018, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.L", head: [0.0000, -0.2762, 0.2076], tail: [0.0142, -0.2683, 0.2053], roll: 0.0739, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.L", head: [0.0000, -0.2748, 0.2025], tail: [0.0102, -0.2676, 0.2025], roll: 0.0154, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw", head: [0.0000, -0.2126, 0.2015], tail: [0.0000, -0.2524, 0.1977], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L", head: [0.0361, -0.2279, 0.2662], tail: [0.0259, -0.2360, 0.2749], roll: -2.7956, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R", head: [-0.0361, -0.2279, 0.2662], tail: [-0.0259, -0.2360, 0.2749], roll: 2.7956, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.R", head: [0.0000, -0.2762, 0.2076], tail: [-0.0142, -0.2683, 0.2053], roll: -0.0739, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.R", head: [0.0000, -0.2748, 0.2025], tail: [-0.0102, -0.2676, 0.2025], roll: -0.0154, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L", head: [0.0450, -0.2472, 0.2375], tail: [0.0336, -0.2577, 0.2472], roll: -0.4810, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L", head: [0.0398, -0.2525, 0.2396], tail: [0.0327, -0.2600, 0.2432], roll: -0.4405, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R", head: [-0.0450, -0.2472, 0.2375], tail: [-0.0336, -0.2577, 0.2472], roll: 0.4810, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R", head: [-0.0398, -0.2525, 0.2396], tail: [-0.0327, -0.2600, 0.2432], roll: 0.4405, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.L", head: [0.0103, -0.2600, 0.2669], tail: [0.0097, -0.2694, 0.2527], roll: 1.6514, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.R", head: [-0.0103, -0.2600, 0.2669], tail: [-0.0097, -0.2694, 0.2527], roll: -1.6514, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "eye.L", head: [0.0170, -0.2441, 0.2385], tail: [0.0170, -0.2738, 0.2385], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "eye.R", head: [-0.0170, -0.2441, 0.2385], tail: [-0.0170, -0.2738, 0.2385], roll: -0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.L", head: [0.0450, -0.2472, 0.2375], tail: [0.0308, -0.2584, 0.2187], roll: 0.3924, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.R", head: [-0.0450, -0.2472, 0.2375], tail: [-0.0308, -0.2584, 0.2187], roll: -0.3924, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "teeth.T", head: [0.0000, -0.2724, 0.2129], tail: [0.0000, -0.2477, 0.2129], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "teeth.B", head: [0.0000, -0.2709, 0.2076], tail: [0.0000, -0.2463, 0.2076], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "tongue", head: [0.0000, -0.2693, 0.2091], tail: [0.0000, -0.2610, 0.2098], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_toe.L", head: [0.0313, -0.1261, 0.0108], tail: [0.0313, -0.1416, 0.0009], roll: -3.1416, use_connect: true, parent: Some("hand.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_toe.R", head: [-0.0313, -0.1261, 0.0108], tail: [-0.0313, -0.1416, 0.0009], roll: 3.1416, use_connect: true, parent: Some("hand.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_index.002.L", head: [0.0217, 0.1325, 0.0070], tail: [0.0221, 0.1271, 0.0038], roll: -0.2465, use_connect: true, parent: Some("r_index.001.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_middle.002.L", head: [0.0324, 0.1297, 0.0092], tail: [0.0343, 0.1210, 0.0039], roll: -0.7479, use_connect: true, parent: Some("r_middle.001.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_ring.002.L", head: [0.0389, 0.1311, 0.0092], tail: [0.0407, 0.1229, 0.0042], roll: -0.7479, use_connect: true, parent: Some("r_ring.001.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_pinky.002.L", head: [0.0476, 0.1412, 0.0074], tail: [0.0494, 0.1351, 0.0032], roll: -0.8965, use_connect: true, parent: Some("r_pinky.001.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_index.002.R", head: [-0.0217, 0.1325, 0.0070], tail: [-0.0221, 0.1271, 0.0038], roll: 0.2465, use_connect: true, parent: Some("r_index.001.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_middle.002.R", head: [-0.0324, 0.1297, 0.0092], tail: [-0.0343, 0.1210, 0.0039], roll: 0.7479, use_connect: true, parent: Some("r_middle.001.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_ring.002.R", head: [-0.0389, 0.1311, 0.0092], tail: [-0.0407, 0.1229, 0.0042], roll: 0.7479, use_connect: true, parent: Some("r_ring.001.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_pinky.002.R", head: [-0.0476, 0.1412, 0.0074], tail: [-0.0494, 0.1351, 0.0032], roll: 0.8965, use_connect: true, parent: Some("r_pinky.001.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.001", head: [0.0000, -0.2705, 0.2315], tail: [0.0000, -0.2804, 0.2205], roll: 0.0253, use_connect: true, parent: Some("nose"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.L.001", head: [0.0142, -0.2683, 0.2053], tail: [0.0314, -0.2428, 0.2103], roll: -0.0306, use_connect: true, parent: Some("lip.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.L.001", head: [0.0102, -0.2676, 0.2025], tail: [0.0314, -0.2428, 0.2103], roll: 0.1360, use_connect: true, parent: Some("lip.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin", head: [0.0000, -0.2524, 0.1977], tail: [0.0000, -0.2681, 0.1948], roll: 0.0000, use_connect: true, parent: Some("jaw"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.001", head: [0.0259, -0.2360, 0.2749], tail: [0.0367, -0.2346, 0.2792], roll: 1.1038, use_connect: true, parent: Some("ear.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.001", head: [-0.0259, -0.2360, 0.2749], tail: [-0.0367, -0.2346, 0.2792], roll: -1.1038, use_connect: true, parent: Some("ear.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.R.001", head: [-0.0142, -0.2683, 0.2053], tail: [-0.0314, -0.2428, 0.2103], roll: 0.0306, use_connect: true, parent: Some("lip.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.R.001", head: [-0.0102, -0.2676, 0.2025], tail: [-0.0314, -0.2428, 0.2103], roll: -0.1360, use_connect: true, parent: Some("lip.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L.001", head: [0.0336, -0.2577, 0.2472], tail: [0.0242, -0.2642, 0.2478], roll: -0.0715, use_connect: true, parent: Some("brow.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L.001", head: [0.0327, -0.2600, 0.2432], tail: [0.0236, -0.2656, 0.2440], roll: 0.1058, use_connect: true, parent: Some("lid.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R.001", head: [-0.0336, -0.2577, 0.2472], tail: [-0.0242, -0.2642, 0.2478], roll: 0.0715, use_connect: true, parent: Some("brow.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R.001", head: [-0.0327, -0.2600, 0.2432], tail: [-0.0236, -0.2656, 0.2440], roll: -0.1058, use_connect: true, parent: Some("lid.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.L.001", head: [0.0287, -0.2477, 0.2649], tail: [0.0241, -0.2601, 0.2567], roll: 2.1575, use_connect: false, parent: Some("forehead.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.R.001", head: [-0.0287, -0.2477, 0.2649], tail: [-0.0241, -0.2601, 0.2567], roll: -2.1575, use_connect: false, parent: Some("forehead.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.L.001", head: [0.0308, -0.2584, 0.2187], tail: [0.0121, -0.2695, 0.2220], roll: -0.5048, use_connect: true, parent: Some("cheek.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.R.001", head: [-0.0308, -0.2584, 0.2187], tail: [-0.0121, -0.2695, 0.2220], roll: 0.5048, use_connect: true, parent: Some("cheek.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "tongue.001", head: [0.0000, -0.2610, 0.2098], tail: [0.0000, -0.2461, 0.2100], roll: 0.0000, use_connect: true, parent: Some("tongue"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.004.L", head: [0.0393, -0.1278, 0.0100], tail: [0.0406, -0.1304, 0.0100], roll: -0.0006, use_connect: false, parent: Some("f_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.001.L", head: [0.0216, -0.1278, 0.0100], tail: [0.0199, -0.1331, 0.0100], roll: 0.0004, use_connect: false, parent: Some("f_toe.L"), rigify_type: "limbs.super_palm", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[RigifyParam { name: "palm_both_sides", value: ParamValue::Bool(true) }], collection_refs: &[] },
    Bone { name: "f_palm.002.L", head: [0.0273, -0.1278, 0.0100], tail: [0.0273, -0.1345, 0.0100], roll: 0.0004, use_connect: false, parent: Some("f_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.003.L", head: [0.0341, -0.1278, 0.0100], tail: [0.0340, -0.1345, 0.0100], roll: 0.0101, use_connect: false, parent: Some("f_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.004.R", head: [-0.0393, -0.1278, 0.0100], tail: [-0.0406, -0.1304, 0.0100], roll: 0.0006, use_connect: false, parent: Some("f_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.001.R", head: [-0.0216, -0.1278, 0.0100], tail: [-0.0199, -0.1331, 0.0100], roll: -0.0004, use_connect: false, parent: Some("f_toe.R"), rigify_type: "limbs.super_palm", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[RigifyParam { name: "palm_both_sides", value: ParamValue::Bool(true) }], collection_refs: &[] },
    Bone { name: "f_palm.002.R", head: [-0.0273, -0.1278, 0.0100], tail: [-0.0273, -0.1345, 0.0100], roll: -0.0004, use_connect: false, parent: Some("f_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.003.R", head: [-0.0341, -0.1278, 0.0100], tail: [-0.0340, -0.1345, 0.0100], roll: -0.0101, use_connect: false, parent: Some("f_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.002", head: [0.0000, -0.2804, 0.2205], tail: [0.0000, -0.2787, 0.2155], roll: 0.0000, use_connect: true, parent: Some("nose.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin.001", head: [0.0000, -0.2681, 0.1948], tail: [0.0000, -0.2749, 0.2015], roll: 0.0000, use_connect: true, parent: Some("chin"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.002", head: [0.0367, -0.2346, 0.2792], tail: [0.0513, -0.2371, 0.2879], roll: 1.6702, use_connect: true, parent: Some("ear.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.002", head: [-0.0367, -0.2346, 0.2792], tail: [-0.0513, -0.2371, 0.2879], roll: -1.6702, use_connect: true, parent: Some("ear.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L.002", head: [0.0242, -0.2642, 0.2478], tail: [0.0131, -0.2694, 0.2432], roll: -0.1515, use_connect: true, parent: Some("brow.B.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L.002", head: [0.0236, -0.2656, 0.2440], tail: [0.0137, -0.2665, 0.2401], roll: -0.1882, use_connect: true, parent: Some("lid.T.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R.002", head: [-0.0242, -0.2642, 0.2478], tail: [-0.0131, -0.2694, 0.2432], roll: 0.1515, use_connect: true, parent: Some("brow.B.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R.002", head: [-0.0236, -0.2656, 0.2440], tail: [-0.0137, -0.2665, 0.2401], roll: 0.1882, use_connect: true, parent: Some("lid.T.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.L.002", head: [0.0405, -0.2354, 0.2607], tail: [0.0402, -0.2481, 0.2487], roll: 0.5185, use_connect: false, parent: Some("forehead.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.R.002", head: [-0.0405, -0.2354, 0.2607], tail: [-0.0402, -0.2481, 0.2487], roll: -0.5185, use_connect: false, parent: Some("forehead.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.L", head: [0.0121, -0.2695, 0.2220], tail: [0.0062, -0.2742, 0.2210], roll: 2.5249, use_connect: true, parent: Some("cheek.T.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.R", head: [-0.0121, -0.2695, 0.2220], tail: [-0.0062, -0.2742, 0.2210], roll: -2.5249, use_connect: true, parent: Some("cheek.T.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "tongue.002", head: [0.0000, -0.2461, 0.2100], tail: [0.0000, -0.2309, 0.2083], roll: 0.0000, use_connect: true, parent: Some("tongue.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.001.L", head: [0.0406, -0.1304, 0.0074], tail: [0.0408, -0.1337, 0.0065], roll: -0.6234, use_connect: false, parent: Some("f_palm.004.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_index.001.L", head: [0.0199, -0.1331, 0.0077], tail: [0.0193, -0.1372, 0.0060], roll: 0.7154, use_connect: false, parent: Some("f_palm.001.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_middle.001.L", head: [0.0273, -0.1345, 0.0107], tail: [0.0273, -0.1407, 0.0082], roll: 0.0000, use_connect: false, parent: Some("f_palm.002.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_ring.001.L", head: [0.0340, -0.1345, 0.0107], tail: [0.0340, -0.1407, 0.0082], roll: 0.0000, use_connect: false, parent: Some("f_palm.003.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_pinky.001.R", head: [-0.0406, -0.1304, 0.0074], tail: [-0.0408, -0.1337, 0.0065], roll: 0.6234, use_connect: false, parent: Some("f_palm.004.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_index.001.R", head: [-0.0199, -0.1331, 0.0077], tail: [-0.0193, -0.1372, 0.0060], roll: -0.7154, use_connect: false, parent: Some("f_palm.001.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_middle.001.R", head: [-0.0273, -0.1345, 0.0107], tail: [-0.0273, -0.1407, 0.0082], roll: -0.0000, use_connect: false, parent: Some("f_palm.002.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_ring.001.R", head: [-0.0340, -0.1345, 0.0107], tail: [-0.0340, -0.1407, 0.0082], roll: -0.0000, use_connect: false, parent: Some("f_palm.003.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "nose.003", head: [0.0000, -0.2787, 0.2155], tail: [0.0000, -0.2788, 0.2123], roll: -0.0000, use_connect: true, parent: Some("nose.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.003", head: [0.0513, -0.2371, 0.2879], tail: [0.0498, -0.2277, 0.2690], roll: -2.2767, use_connect: true, parent: Some("ear.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.003", head: [-0.0513, -0.2371, 0.2879], tail: [-0.0498, -0.2277, 0.2690], roll: 2.2767, use_connect: true, parent: Some("ear.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L.003", head: [0.0131, -0.2694, 0.2432], tail: [0.0086, -0.2691, 0.2358], roll: -0.2157, use_connect: true, parent: Some("brow.B.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L.003", head: [0.0137, -0.2665, 0.2401], tail: [0.0097, -0.2657, 0.2291], roll: -0.4253, use_connect: true, parent: Some("lid.T.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R.003", head: [-0.0131, -0.2694, 0.2432], tail: [-0.0086, -0.2691, 0.2358], roll: 0.2157, use_connect: true, parent: Some("brow.B.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R.003", head: [-0.0137, -0.2665, 0.2401], tail: [-0.0097, -0.2657, 0.2291], roll: 0.4253, use_connect: true, parent: Some("lid.T.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "temple.L", head: [0.0367, -0.2123, 0.2525], tail: [0.0380, -0.2135, 0.2277], roll: -0.0789, use_connect: false, parent: Some("forehead.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "temple.R", head: [-0.0367, -0.2123, 0.2525], tail: [-0.0380, -0.2135, 0.2277], roll: 0.0789, use_connect: false, parent: Some("forehead.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.L.001", head: [0.0062, -0.2742, 0.2210], tail: [0.0000, -0.2804, 0.2205], roll: 0.1646, use_connect: true, parent: Some("nose.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.R.001", head: [-0.0062, -0.2742, 0.2210], tail: [0.0000, -0.2804, 0.2205], roll: -0.1646, use_connect: true, parent: Some("nose.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.002.L", head: [0.0408, -0.1337, 0.0065], tail: [0.0413, -0.1400, 0.0023], roll: -0.2560, use_connect: true, parent: Some("f_pinky.001.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.002.L", head: [0.0193, -0.1372, 0.0060], tail: [0.0186, -0.1427, 0.0028], roll: 0.5229, use_connect: true, parent: Some("f_index.001.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.002.L", head: [0.0273, -0.1407, 0.0082], tail: [0.0273, -0.1496, 0.0030], roll: 0.0000, use_connect: true, parent: Some("f_middle.001.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.002.L", head: [0.0340, -0.1407, 0.0082], tail: [0.0340, -0.1491, 0.0033], roll: 0.0000, use_connect: true, parent: Some("f_ring.001.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.002.R", head: [-0.0408, -0.1337, 0.0065], tail: [-0.0413, -0.1400, 0.0023], roll: 0.2560, use_connect: true, parent: Some("f_pinky.001.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.002.R", head: [-0.0193, -0.1372, 0.0060], tail: [-0.0186, -0.1427, 0.0028], roll: -0.5229, use_connect: true, parent: Some("f_index.001.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.002.R", head: [-0.0273, -0.1407, 0.0082], tail: [-0.0273, -0.1496, 0.0030], roll: -0.0000, use_connect: true, parent: Some("f_middle.001.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.002.R", head: [-0.0340, -0.1407, 0.0082], tail: [-0.0340, -0.1491, 0.0033], roll: -0.0000, use_connect: true, parent: Some("f_ring.001.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.004", head: [0.0000, -0.2788, 0.2123], tail: [0.0000, -0.2785, 0.2091], roll: 0.0000, use_connect: true, parent: Some("nose.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.004", head: [0.0498, -0.2277, 0.2690], tail: [0.0361, -0.2279, 0.2662], roll: -3.8181, use_connect: true, parent: Some("ear.L.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.004", head: [-0.0498, -0.2277, 0.2690], tail: [-0.0361, -0.2279, 0.2662], roll: 3.8181, use_connect: true, parent: Some("ear.R.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L", head: [0.0097, -0.2657, 0.2291], tail: [0.0150, -0.2661, 0.2277], roll: 0.0693, use_connect: true, parent: Some("lid.T.L.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R", head: [-0.0097, -0.2657, 0.2291], tail: [-0.0150, -0.2661, 0.2277], roll: -0.0693, use_connect: true, parent: Some("lid.T.R.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.L", head: [0.0380, -0.2135, 0.2277], tail: [0.0284, -0.2162, 0.2076], roll: 0.1964, use_connect: true, parent: Some("temple.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.R", head: [-0.0380, -0.2135, 0.2277], tail: [-0.0284, -0.2162, 0.2076], roll: -0.1964, use_connect: true, parent: Some("temple.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L.001", head: [0.0150, -0.2661, 0.2277], tail: [0.0221, -0.2652, 0.2262], roll: 0.1759, use_connect: true, parent: Some("lid.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R.001", head: [-0.0150, -0.2661, 0.2277], tail: [-0.0221, -0.2652, 0.2262], roll: -0.1759, use_connect: true, parent: Some("lid.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.L.001", head: [0.0284, -0.2162, 0.2076], tail: [0.0235, -0.2371, 0.2014], roll: -0.0005, use_connect: true, parent: Some("jaw.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.R.001", head: [-0.0284, -0.2162, 0.2076], tail: [-0.0235, -0.2371, 0.2014], roll: 0.0005, use_connect: true, parent: Some("jaw.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L.002", head: [0.0221, -0.2652, 0.2262], tail: [0.0333, -0.2602, 0.2291], roll: 0.0161, use_connect: true, parent: Some("lid.B.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R.002", head: [-0.0221, -0.2652, 0.2262], tail: [-0.0333, -0.2602, 0.2291], roll: -0.0161, use_connect: true, parent: Some("lid.B.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin.L", head: [0.0235, -0.2371, 0.2014], tail: [0.0287, -0.2395, 0.2103], roll: 0.4176, use_connect: true, parent: Some("jaw.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin.R", head: [-0.0235, -0.2371, 0.2014], tail: [-0.0287, -0.2395, 0.2103], roll: -0.4176, use_connect: true, parent: Some("jaw.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L.003", head: [0.0333, -0.2602, 0.2291], tail: [0.0398, -0.2525, 0.2396], roll: -0.0675, use_connect: true, parent: Some("lid.B.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R.003", head: [-0.0333, -0.2602, 0.2291], tail: [-0.0398, -0.2525, 0.2396], roll: 0.0675, use_connect: true, parent: Some("lid.B.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.L", head: [0.0287, -0.2395, 0.2103], tail: [0.0448, -0.2396, 0.2234], roll: -0.3125, use_connect: true, parent: Some("chin.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.R", head: [-0.0287, -0.2395, 0.2103], tail: [-0.0448, -0.2396, 0.2234], roll: 0.3125, use_connect: true, parent: Some("chin.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.L.001", head: [0.0448, -0.2396, 0.2234], tail: [0.0478, -0.2312, 0.2379], roll: -0.0215, use_connect: true, parent: Some("cheek.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.R.001", head: [-0.0448, -0.2396, 0.2234], tail: [-0.0478, -0.2312, 0.2379], roll: 0.0215, use_connect: true, parent: Some("cheek.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L", head: [0.0478, -0.2312, 0.2379], tail: [0.0402, -0.2481, 0.2487], roll: -0.6301, use_connect: true, parent: Some("cheek.B.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R", head: [-0.0478, -0.2312, 0.2379], tail: [-0.0402, -0.2481, 0.2487], roll: 0.6301, use_connect: true, parent: Some("cheek.B.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L.001", head: [0.0402, -0.2481, 0.2487], tail: [0.0241, -0.2601, 0.2567], roll: 0.3622, use_connect: true, parent: Some("brow.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R.001", head: [-0.0402, -0.2481, 0.2487], tail: [-0.0241, -0.2601, 0.2567], roll: -0.3622, use_connect: true, parent: Some("brow.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L.002", head: [0.0241, -0.2601, 0.2567], tail: [0.0097, -0.2694, 0.2527], roll: 0.0684, use_connect: true, parent: Some("brow.T.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R.002", head: [-0.0241, -0.2601, 0.2567], tail: [-0.0097, -0.2694, 0.2527], roll: -0.0684, use_connect: true, parent: Some("brow.T.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L.003", head: [0.0097, -0.2694, 0.2527], tail: [0.0000, -0.2709, 0.2463], roll: 0.0020, use_connect: true, parent: Some("brow.T.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R.003", head: [-0.0097, -0.2694, 0.2527], tail: [0.0000, -0.2709, 0.2463], roll: -0.0020, use_connect: true, parent: Some("brow.T.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
];

/// The complete metarig definition.
pub static METARIG: Metarig = Metarig {
    color_sets: COLOR_SETS,
    collections: COLLECTIONS,
    bones: BONES,
};


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_complete() {
        assert_eq!(COLOR_SETS.len(), 6);
        assert_eq!(COLLECTIONS.len(), 22);
        assert_eq!(BONES.len(), 174);
        assert_eq!(METARIG.rig_component_roots().count(), 35);
        assert_eq!(BONES.iter().map(|b| b.params.len()).sum::<usize>(), 24);
        assert_eq!(
            BONES.iter().map(|b| b.collection_refs.len()).sum::<usize>(),
            29
        );
    }

    #[test]
    fn structure_validates() {
        assert_eq!(METARIG.validate(), Ok(()));
        let roots: Vec<&str> = METARIG.roots().map(|b| b.name).collect();
        assert_eq!(roots, vec!["spine"]);
    }

    #[test]
    fn creation_order_endpoints() {
        assert_eq!(BONES.first().map(|b| b.name), Some("spine"));
        assert_eq!(METARIG.final_active_bone().map(|b| b.name), Some("brow.T.R.003"));
        assert!(BONES.iter().all(|b| b.length() > 0.0));
    }

    #[test]
    fn create_plan_replays_upstream_sequence() {
        let plan = create_plan();
        assert_eq!(plan.first(), Some(&CreateStep::EnterEditMode));
        assert_eq!(plan.last(), Some(&CreateStep::ResetActiveCollection));
        // 3 mode switches + remove-collections + select pass + reset,
        // plus one step per color set, collection, edit bone, pose bone.
        assert_eq!(
            plan.len(),
            6 + COLOR_SETS.len() + COLLECTIONS.len() + 2 * BONES.len()
        );
        assert_eq!(create().bones.len(), BONES.len());
    }
}
