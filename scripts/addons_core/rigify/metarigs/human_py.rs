//! Rigify "Human" metarig definition, converted from the upstream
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
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/metarigs/human.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2625;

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
    BoneCollection { name: "Torso", ui_row: 4, ui_title: "", sel_set: false, color_set_id: 3 },
    BoneCollection { name: "Torso (Tweak)", ui_row: 5, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Fingers", ui_row: 7, ui_title: "", sel_set: false, color_set_id: 6 },
    BoneCollection { name: "Fingers (Detail)", ui_row: 8, ui_title: "", sel_set: false, color_set_id: 0 },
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
    BoneCollection { name: "Root", ui_row: 19, ui_title: "", sel_set: false, color_set_id: 1 },
];

/// Bones, in upstream creation order.
pub static BONES: &[Bone] = &[
    Bone { name: "spine", head: [0.0000, 0.0552, 1.0099], tail: [0.0000, 0.0172, 1.1573], roll: 0.0000, use_connect: false, parent: None, rigify_type: "spines.basic_spine", rotation_mode: "QUATERNION", collections: &["Torso"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Torso (Tweak)"] }, CollectionRef { attr: "fk", collections: &["Torso (Tweak)"] }] },
    Bone { name: "spine.001", head: [0.0000, 0.0172, 1.1573], tail: [0.0000, 0.0004, 1.2929], roll: 0.0000, use_connect: true, parent: Some("spine"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Torso"],
        params: &[], collection_refs: &[] },
    Bone { name: "pelvis.L", head: [0.0000, 0.0552, 1.0099], tail: [0.1112, -0.0451, 1.1533], roll: -1.0756, use_connect: false, parent: Some("spine"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Torso"],
        params: &[RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "pelvis.R", head: [-0.0000, 0.0552, 1.0099], tail: [-0.1112, -0.0451, 1.1533], roll: 1.0756, use_connect: false, parent: Some("spine"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Torso"],
        params: &[RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "thigh.L", head: [0.0980, 0.0124, 1.0720], tail: [0.0980, -0.0286, 0.5372], roll: 0.0000, use_connect: false, parent: Some("spine"), rigify_type: "limbs.leg", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("leg") }, RigifyParam { name: "extra_ik_toe", value: ParamValue::Bool(true) }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Leg.L (FK)"] }, CollectionRef { attr: "tweak", collections: &["Leg.L (Tweak)"] }] },
    Bone { name: "thigh.R", head: [-0.0980, 0.0124, 1.0720], tail: [-0.0980, -0.0286, 0.5372], roll: 0.0000, use_connect: false, parent: Some("spine"), rigify_type: "limbs.leg", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("leg") }, RigifyParam { name: "extra_ik_toe", value: ParamValue::Bool(true) }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Leg.R (FK)"] }, CollectionRef { attr: "tweak", collections: &["Leg.R (Tweak)"] }] },
    Bone { name: "spine.002", head: [0.0000, 0.0004, 1.2929], tail: [0.0000, 0.0059, 1.4657], roll: 0.0000, use_connect: true, parent: Some("spine.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Torso"],
        params: &[], collection_refs: &[] },
    Bone { name: "shin.L", head: [0.0980, -0.0286, 0.5372], tail: [0.0980, 0.0162, 0.0852], roll: 0.0000, use_connect: true, parent: Some("thigh.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "shin.R", head: [-0.0980, -0.0286, 0.5372], tail: [-0.0980, 0.0162, 0.0852], roll: 0.0000, use_connect: true, parent: Some("thigh.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.003", head: [0.0000, 0.0059, 1.4657], tail: [0.0000, 0.0114, 1.6582], roll: 0.0000, use_connect: true, parent: Some("spine.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Torso"],
        params: &[], collection_refs: &[] },
    Bone { name: "foot.L", head: [0.0980, 0.0162, 0.0852], tail: [0.0980, -0.0934, 0.0167], roll: 0.0000, use_connect: true, parent: Some("shin.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "foot.R", head: [-0.0980, 0.0162, 0.0852], tail: [-0.0980, -0.0934, 0.0167], roll: -0.0000, use_connect: true, parent: Some("shin.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.004", head: [0.0000, 0.0114, 1.6582], tail: [0.0000, -0.0130, 1.7197], roll: 0.0000, use_connect: false, parent: Some("spine.003"), rigify_type: "spines.super_head", rotation_mode: "QUATERNION", collections: &["Torso"],
        params: &[RigifyParam { name: "connect_chain", value: ParamValue::Bool(true) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Torso (Tweak)"] }] },
    Bone { name: "shoulder.L", head: [0.0183, -0.0684, 1.6051], tail: [0.1694, 0.0205, 1.6050], roll: 0.0004, use_connect: false, parent: Some("spine.003"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Torso"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(true) }, RigifyParam { name: "super_copy_widget_type", value: ParamValue::Text("shoulder") }], collection_refs: &[] },
    Bone { name: "shoulder.R", head: [-0.0183, -0.0684, 1.6051], tail: [-0.1694, 0.0205, 1.6050], roll: -0.0004, use_connect: false, parent: Some("spine.003"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Torso"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(true) }, RigifyParam { name: "super_copy_widget_type", value: ParamValue::Text("shoulder") }], collection_refs: &[] },
    Bone { name: "breast.L", head: [0.1184, 0.0485, 1.4596], tail: [0.1184, -0.0907, 1.4596], roll: 0.0000, use_connect: false, parent: Some("spine.003"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Torso"],
        params: &[], collection_refs: &[] },
    Bone { name: "breast.R", head: [-0.1184, 0.0485, 1.4596], tail: [-0.1184, -0.0907, 1.4596], roll: -0.0000, use_connect: false, parent: Some("spine.003"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Torso"],
        params: &[], collection_refs: &[] },
    Bone { name: "toe.L", head: [0.0980, -0.0934, 0.0167], tail: [0.0980, -0.1606, 0.0167], roll: -0.0000, use_connect: true, parent: Some("foot.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "heel.02.L", head: [0.0600, 0.0459, 0.0000], tail: [0.1400, 0.0459, 0.0000], roll: 0.0000, use_connect: false, parent: Some("foot.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "toe.R", head: [-0.0980, -0.0934, 0.0167], tail: [-0.0980, -0.1606, 0.0167], roll: 0.0000, use_connect: true, parent: Some("foot.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "heel.02.R", head: [-0.0600, 0.0459, 0.0000], tail: [-0.1400, 0.0459, 0.0000], roll: -0.0000, use_connect: false, parent: Some("foot.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.005", head: [0.0000, -0.0130, 1.7197], tail: [0.0000, -0.0247, 1.7813], roll: 0.0000, use_connect: true, parent: Some("spine.004"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Torso"],
        params: &[], collection_refs: &[] },
    Bone { name: "upper_arm.L", head: [0.1953, 0.0267, 1.5846], tail: [0.4424, 0.0885, 1.4491], roll: 2.0724, use_connect: false, parent: Some("shoulder.L"), rigify_type: "limbs.arm", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Arm.L (Tweak)"] }, CollectionRef { attr: "fk", collections: &["Arm.L (FK)"] }] },
    Bone { name: "upper_arm.R", head: [-0.1953, 0.0267, 1.5846], tail: [-0.4424, 0.0885, 1.4491], roll: -2.0724, use_connect: false, parent: Some("shoulder.R"), rigify_type: "limbs.arm", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Arm.R (Tweak)"] }, CollectionRef { attr: "fk", collections: &["Arm.R (FK)"] }] },
    Bone { name: "spine.006", head: [0.0000, -0.0247, 1.7813], tail: [0.0000, -0.0247, 1.9796], roll: 0.0000, use_connect: true, parent: Some("spine.005"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Torso"],
        params: &[], collection_refs: &[] },
    Bone { name: "forearm.L", head: [0.4424, 0.0885, 1.4491], tail: [0.6594, 0.0492, 1.3061], roll: 2.1535, use_connect: true, parent: Some("upper_arm.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "forearm.R", head: [-0.4424, 0.0885, 1.4491], tail: [-0.6594, 0.0492, 1.3061], roll: -2.1535, use_connect: true, parent: Some("upper_arm.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "face", head: [0.0000, -0.0247, 1.7813], tail: [0.0000, -0.0247, 1.8725], roll: 0.0000, use_connect: false, parent: Some("spine.006"), rigify_type: "faces.super_face", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[CollectionRef { attr: "secondary", collections: &["Face (Secondary)"] }, CollectionRef { attr: "primary", collections: &["Face (Primary)"] }] },
    Bone { name: "hand.L", head: [0.6594, 0.0492, 1.3061], tail: [0.7234, 0.0412, 1.2585], roll: 2.2103, use_connect: true, parent: Some("forearm.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "hand.R", head: [-0.6594, 0.0492, 1.3061], tail: [-0.7234, 0.0412, 1.2585], roll: -2.2103, use_connect: true, parent: Some("forearm.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose", head: [0.0000, -0.1536, 1.8978], tail: [0.0000, -0.1834, 1.8589], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.L", head: [-0.0000, -0.1710, 1.8140], tail: [0.0195, -0.1656, 1.8146], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.L", head: [-0.0000, -0.1667, 1.7978], tail: [0.0185, -0.1585, 1.8028], roll: -0.0789, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw", head: [0.0000, -0.0945, 1.7439], tail: [0.0000, -0.1519, 1.7392], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L", head: [0.0919, -0.0309, 1.8622], tail: [0.0989, -0.0336, 1.9017], roll: -0.0324, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R", head: [-0.0919, -0.0309, 1.8622], tail: [-0.0989, -0.0336, 1.9017], roll: 0.0324, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.R", head: [0.0000, -0.1710, 1.8140], tail: [-0.0195, -0.1656, 1.8146], roll: -0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.R", head: [0.0000, -0.1667, 1.7978], tail: [-0.0185, -0.1585, 1.8028], roll: 0.0789, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L", head: [0.0791, -0.1237, 1.9020], tail: [0.0704, -0.1349, 1.9078], roll: 0.0412, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L", head: [0.0768, -0.1218, 1.8947], tail: [0.0678, -0.1356, 1.8995], roll: -0.2079, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R", head: [-0.0791, -0.1237, 1.9020], tail: [-0.0704, -0.1349, 1.9078], roll: -0.0412, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R", head: [-0.0768, -0.1218, 1.8947], tail: [-0.0678, -0.1356, 1.8995], roll: 0.2079, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.L", head: [0.0168, -0.1325, 1.9704], tail: [0.0215, -0.1546, 1.9144], roll: 1.4313, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.R", head: [-0.0168, -0.1325, 1.9704], tail: [-0.0215, -0.1546, 1.9144], roll: -1.4313, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "eye.L", head: [0.0516, -0.1209, 1.8941], tail: [0.0516, -0.1451, 1.8941], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "eye.R", head: [-0.0516, -0.1209, 1.8941], tail: [-0.0516, -0.1451, 1.8941], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.L", head: [0.0848, -0.0940, 1.8870], tail: [0.0565, -0.1430, 1.8517], roll: -0.0096, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.R", head: [-0.0848, -0.0940, 1.8870], tail: [-0.0565, -0.1430, 1.8517], roll: 0.0096, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "teeth.T", head: [0.0000, -0.1568, 1.8214], tail: [0.0000, -0.1112, 1.8214], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "teeth.B", head: [0.0000, -0.1500, 1.7892], tail: [0.0000, -0.1043, 1.7892], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "tongue", head: [0.0000, -0.1354, 1.7946], tail: [0.0000, -0.1101, 1.8002], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "palm.01.L", head: [0.6921, 0.0224, 1.2882], tail: [0.7464, 0.0051, 1.2482], roll: -2.4928, use_connect: false, parent: Some("hand.L"), rigify_type: "limbs.super_palm", rotation_mode: "YXZ", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "palm.02.L", head: [0.6970, 0.0389, 1.2877], tail: [0.7518, 0.0277, 1.2487], roll: -2.5274, use_connect: false, parent: Some("hand.L"), rigify_type: "", rotation_mode: "YXZ", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "palm.03.L", head: [0.6963, 0.0545, 1.2874], tail: [0.7540, 0.0521, 1.2482], roll: -2.5843, use_connect: false, parent: Some("hand.L"), rigify_type: "", rotation_mode: "YXZ", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "palm.04.L", head: [0.6929, 0.0696, 1.2871], tail: [0.7528, 0.0763, 1.2428], roll: -2.5155, use_connect: false, parent: Some("hand.L"), rigify_type: "", rotation_mode: "YXZ", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "palm.01.R", head: [-0.6921, 0.0224, 1.2882], tail: [-0.7464, 0.0051, 1.2482], roll: 2.4928, use_connect: false, parent: Some("hand.R"), rigify_type: "limbs.super_palm", rotation_mode: "YXZ", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "palm.02.R", head: [-0.6970, 0.0389, 1.2877], tail: [-0.7518, 0.0277, 1.2487], roll: 2.5274, use_connect: false, parent: Some("hand.R"), rigify_type: "", rotation_mode: "YXZ", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "palm.03.R", head: [-0.6963, 0.0545, 1.2874], tail: [-0.7540, 0.0521, 1.2482], roll: 2.5843, use_connect: false, parent: Some("hand.R"), rigify_type: "", rotation_mode: "YXZ", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "palm.04.R", head: [-0.6929, 0.0696, 1.2871], tail: [-0.7528, 0.0763, 1.2428], roll: 2.5155, use_connect: false, parent: Some("hand.R"), rigify_type: "", rotation_mode: "YXZ", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.001", head: [0.0000, -0.1834, 1.8589], tail: [0.0000, -0.1965, 1.8450], roll: 0.0000, use_connect: true, parent: Some("nose"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.L.001", head: [0.0195, -0.1656, 1.8146], tail: [0.0352, -0.1494, 1.8074], roll: 0.0236, use_connect: true, parent: Some("lip.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.L.001", head: [0.0185, -0.1585, 1.8028], tail: [0.0352, -0.1494, 1.8074], roll: 0.0731, use_connect: true, parent: Some("lip.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin", head: [0.0000, -0.1519, 1.7392], tail: [0.0000, -0.1634, 1.7692], roll: 0.0000, use_connect: true, parent: Some("jaw"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.001", head: [0.0989, -0.0336, 1.9017], tail: [0.1200, -0.0088, 1.9074], roll: 0.0656, use_connect: true, parent: Some("ear.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.001", head: [-0.0989, -0.0336, 1.9017], tail: [-0.1200, -0.0088, 1.9074], roll: -0.0656, use_connect: true, parent: Some("ear.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.R.001", head: [-0.0195, -0.1656, 1.8146], tail: [-0.0352, -0.1494, 1.8074], roll: -0.0236, use_connect: true, parent: Some("lip.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.R.001", head: [-0.0185, -0.1585, 1.8028], tail: [-0.0352, -0.1494, 1.8074], roll: -0.0731, use_connect: true, parent: Some("lip.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L.001", head: [0.0704, -0.1349, 1.9078], tail: [0.0577, -0.1427, 1.9093], roll: 0.0192, use_connect: true, parent: Some("brow.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L.001", head: [0.0678, -0.1356, 1.8995], tail: [0.0550, -0.1436, 1.9022], roll: 0.1837, use_connect: true, parent: Some("lid.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R.001", head: [-0.0704, -0.1349, 1.9078], tail: [-0.0577, -0.1427, 1.9093], roll: -0.0192, use_connect: true, parent: Some("brow.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R.001", head: [-0.0678, -0.1356, 1.8995], tail: [-0.0550, -0.1436, 1.9022], roll: -0.1837, use_connect: true, parent: Some("lid.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.L.001", head: [0.0479, -0.1174, 1.9756], tail: [0.0588, -0.1421, 1.9255], roll: 0.9928, use_connect: false, parent: Some("forehead.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.R.001", head: [-0.0479, -0.1174, 1.9756], tail: [-0.0588, -0.1421, 1.9255], roll: -0.9928, use_connect: false, parent: Some("forehead.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.L.001", head: [0.0565, -0.1430, 1.8517], tail: [0.0188, -0.1448, 1.8822], roll: 0.1387, use_connect: true, parent: Some("cheek.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.R.001", head: [-0.0565, -0.1430, 1.8517], tail: [-0.0188, -0.1448, 1.8822], roll: -0.1387, use_connect: true, parent: Some("cheek.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "tongue.001", head: [0.0000, -0.1101, 1.8002], tail: [0.0000, -0.0761, 1.7949], roll: 0.0000, use_connect: true, parent: Some("tongue"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.01.L", head: [0.7464, 0.0051, 1.2482], tail: [0.7718, 0.0013, 1.2112], roll: -2.0315, use_connect: false, parent: Some("palm.01.L"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "thumb.01.L", head: [0.6705, 0.0214, 1.2738], tail: [0.6857, 0.0015, 1.2404], roll: -0.1587, use_connect: false, parent: Some("palm.01.L"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "f_middle.01.L", head: [0.7518, 0.0277, 1.2487], tail: [0.7762, 0.0234, 1.2058], roll: -2.0067, use_connect: false, parent: Some("palm.02.L"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "f_ring.01.L", head: [0.7540, 0.0521, 1.2482], tail: [0.7715, 0.0499, 1.2070], roll: -2.0082, use_connect: false, parent: Some("palm.03.L"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "f_pinky.01.L", head: [0.7528, 0.0763, 1.2428], tail: [0.7589, 0.0765, 1.2156], roll: -1.9749, use_connect: false, parent: Some("palm.04.L"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "f_index.01.R", head: [-0.7464, 0.0051, 1.2482], tail: [-0.7718, 0.0013, 1.2112], roll: 2.0315, use_connect: false, parent: Some("palm.01.R"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "thumb.01.R", head: [-0.6705, 0.0214, 1.2738], tail: [-0.6857, 0.0015, 1.2404], roll: 0.1587, use_connect: false, parent: Some("palm.01.R"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "f_middle.01.R", head: [-0.7518, 0.0277, 1.2487], tail: [-0.7762, 0.0234, 1.2058], roll: 2.0067, use_connect: false, parent: Some("palm.02.R"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "f_ring.01.R", head: [-0.7540, 0.0521, 1.2482], tail: [-0.7715, 0.0499, 1.2070], roll: 2.0082, use_connect: false, parent: Some("palm.03.R"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "f_pinky.01.R", head: [-0.7528, 0.0763, 1.2428], tail: [-0.7589, 0.0765, 1.2156], roll: 1.9749, use_connect: false, parent: Some("palm.04.R"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fingers (Detail)"] }] },
    Bone { name: "nose.002", head: [0.0000, -0.1965, 1.8450], tail: [0.0000, -0.1854, 1.8402], roll: 0.0000, use_connect: true, parent: Some("nose.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin.001", head: [0.0000, -0.1634, 1.7692], tail: [0.0000, -0.1599, 1.7909], roll: 0.0000, use_connect: true, parent: Some("chin"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.002", head: [0.1200, -0.0088, 1.9074], tail: [0.1206, -0.0101, 1.8695], roll: -0.0265, use_connect: true, parent: Some("ear.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.002", head: [-0.1200, -0.0088, 1.9074], tail: [-0.1206, -0.0101, 1.8695], roll: 0.0265, use_connect: true, parent: Some("ear.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L.002", head: [0.0577, -0.1427, 1.9093], tail: [0.0388, -0.1418, 1.9069], roll: 0.0847, use_connect: true, parent: Some("brow.B.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L.002", head: [0.0550, -0.1436, 1.9022], tail: [0.0425, -0.1427, 1.8987], roll: -0.0940, use_connect: true, parent: Some("lid.T.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R.002", head: [-0.0577, -0.1427, 1.9093], tail: [-0.0388, -0.1418, 1.9069], roll: -0.0847, use_connect: true, parent: Some("brow.B.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R.002", head: [-0.0550, -0.1436, 1.9022], tail: [-0.0425, -0.1427, 1.8987], roll: 0.0940, use_connect: true, parent: Some("lid.T.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.L.002", head: [0.0719, -0.0940, 1.9717], tail: [0.0830, -0.1213, 1.9164], roll: 0.4509, use_connect: false, parent: Some("forehead.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.R.002", head: [-0.0719, -0.0940, 1.9717], tail: [-0.0830, -0.1213, 1.9164], roll: -0.4509, use_connect: false, parent: Some("forehead.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.L", head: [0.0188, -0.1448, 1.8822], tail: [0.0176, -0.1627, 1.8429], roll: 0.0997, use_connect: true, parent: Some("cheek.T.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.R", head: [-0.0188, -0.1448, 1.8822], tail: [-0.0176, -0.1627, 1.8429], roll: -0.0997, use_connect: true, parent: Some("cheek.T.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "tongue.002", head: [0.0000, -0.0761, 1.7949], tail: [0.0000, -0.0538, 1.7673], roll: 0.0000, use_connect: true, parent: Some("tongue.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.02.L", head: [0.7718, 0.0013, 1.2112], tail: [0.7840, -0.0003, 1.1858], roll: -1.8799, use_connect: true, parent: Some("f_index.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "thumb.02.L", head: [0.6857, 0.0015, 1.2404], tail: [0.7056, -0.0057, 1.2145], roll: -0.4798, use_connect: true, parent: Some("thumb.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.02.L", head: [0.7762, 0.0234, 1.2058], tail: [0.7851, 0.0218, 1.1749], roll: -1.8283, use_connect: true, parent: Some("f_middle.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.02.L", head: [0.7715, 0.0499, 1.2070], tail: [0.7794, 0.0494, 1.1762], roll: -1.8946, use_connect: true, parent: Some("f_ring.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.02.L", head: [0.7589, 0.0765, 1.2156], tail: [0.7618, 0.0770, 1.1932], roll: -1.9059, use_connect: true, parent: Some("f_pinky.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.02.R", head: [-0.7718, 0.0013, 1.2112], tail: [-0.7840, -0.0003, 1.1858], roll: 1.8799, use_connect: true, parent: Some("f_index.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "thumb.02.R", head: [-0.6857, 0.0015, 1.2404], tail: [-0.7056, -0.0057, 1.2145], roll: 0.4798, use_connect: true, parent: Some("thumb.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.02.R", head: [-0.7762, 0.0234, 1.2058], tail: [-0.7851, 0.0218, 1.1749], roll: 1.8283, use_connect: true, parent: Some("f_middle.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.02.R", head: [-0.7715, 0.0499, 1.2070], tail: [-0.7794, 0.0494, 1.1762], roll: 1.8946, use_connect: true, parent: Some("f_ring.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.02.R", head: [-0.7589, 0.0765, 1.2156], tail: [-0.7618, 0.0770, 1.1932], roll: 1.9059, use_connect: true, parent: Some("f_pinky.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.003", head: [0.0000, -0.1854, 1.8402], tail: [0.0000, -0.1706, 1.8393], roll: 0.0000, use_connect: true, parent: Some("nose.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.003", head: [0.1206, -0.0101, 1.8695], tail: [0.1010, -0.0347, 1.8422], roll: 0.3033, use_connect: true, parent: Some("ear.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.003", head: [-0.1206, -0.0101, 1.8695], tail: [-0.1010, -0.0347, 1.8422], roll: -0.3033, use_connect: true, parent: Some("ear.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L.003", head: [0.0388, -0.1418, 1.9069], tail: [0.0221, -0.1397, 1.8950], roll: 0.1405, use_connect: true, parent: Some("brow.B.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L.003", head: [0.0425, -0.1427, 1.8987], tail: [0.0262, -0.1418, 1.8891], roll: 0.2194, use_connect: true, parent: Some("lid.T.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R.003", head: [-0.0388, -0.1418, 1.9069], tail: [-0.0221, -0.1397, 1.8950], roll: -0.1405, use_connect: true, parent: Some("brow.B.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R.003", head: [-0.0425, -0.1427, 1.8987], tail: [-0.0262, -0.1418, 1.8891], roll: -0.2194, use_connect: true, parent: Some("lid.T.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "temple.L", head: [0.0873, -0.0597, 1.9523], tail: [0.0926, -0.0625, 1.8738], roll: -0.0913, use_connect: false, parent: Some("forehead.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "temple.R", head: [-0.0873, -0.0597, 1.9523], tail: [-0.0926, -0.0625, 1.8738], roll: 0.0913, use_connect: false, parent: Some("forehead.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.L.001", head: [0.0176, -0.1627, 1.8429], tail: [0.0000, -0.1965, 1.8450], roll: 0.1070, use_connect: true, parent: Some("nose.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.R.001", head: [-0.0176, -0.1627, 1.8429], tail: [-0.0000, -0.1965, 1.8450], roll: -0.1070, use_connect: true, parent: Some("nose.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.03.L", head: [0.7840, -0.0003, 1.1858], tail: [0.7892, 0.0006, 1.1636], roll: -1.6760, use_connect: true, parent: Some("f_index.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "thumb.03.L", head: [0.7056, -0.0057, 1.2145], tail: [0.7194, -0.0098, 1.1995], roll: -0.5826, use_connect: true, parent: Some("thumb.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.03.L", head: [0.7851, 0.0218, 1.1749], tail: [0.7888, 0.0216, 1.1525], roll: -1.7483, use_connect: true, parent: Some("f_middle.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.03.L", head: [0.7794, 0.0494, 1.1762], tail: [0.7781, 0.0498, 1.1577], roll: -1.6582, use_connect: true, parent: Some("f_ring.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.03.L", head: [0.7618, 0.0770, 1.1932], tail: [0.7611, 0.0772, 1.1782], roll: -1.7639, use_connect: true, parent: Some("f_pinky.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.03.R", head: [-0.7840, -0.0003, 1.1858], tail: [-0.7892, 0.0006, 1.1636], roll: 1.6760, use_connect: true, parent: Some("f_index.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "thumb.03.R", head: [-0.7056, -0.0057, 1.2145], tail: [-0.7194, -0.0098, 1.1995], roll: 0.5826, use_connect: true, parent: Some("thumb.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.03.R", head: [-0.7851, 0.0218, 1.1749], tail: [-0.7888, 0.0216, 1.1525], roll: 1.7483, use_connect: true, parent: Some("f_middle.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.03.R", head: [-0.7794, 0.0494, 1.1762], tail: [-0.7781, 0.0498, 1.1577], roll: 1.6582, use_connect: true, parent: Some("f_ring.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.03.R", head: [-0.7618, 0.0770, 1.1932], tail: [-0.7611, 0.0772, 1.1782], roll: 1.7639, use_connect: true, parent: Some("f_pinky.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fingers"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.004", head: [0.0000, -0.1706, 1.8393], tail: [0.0000, -0.1698, 1.8244], roll: 0.0000, use_connect: true, parent: Some("nose.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.004", head: [0.1010, -0.0347, 1.8422], tail: [0.0919, -0.0309, 1.8622], roll: 0.1518, use_connect: true, parent: Some("ear.L.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.004", head: [-0.1010, -0.0347, 1.8422], tail: [-0.0919, -0.0309, 1.8622], roll: -0.1518, use_connect: true, parent: Some("ear.R.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L", head: [0.0262, -0.1418, 1.8891], tail: [0.0393, -0.1425, 1.8854], roll: 0.0756, use_connect: true, parent: Some("lid.T.L.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R", head: [-0.0262, -0.1418, 1.8891], tail: [-0.0393, -0.1425, 1.8854], roll: -0.0756, use_connect: true, parent: Some("lid.T.R.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.L", head: [0.0926, -0.0625, 1.8738], tail: [0.0783, -0.0689, 1.7975], roll: -0.0899, use_connect: true, parent: Some("temple.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.R", head: [-0.0926, -0.0625, 1.8738], tail: [-0.0783, -0.0689, 1.7975], roll: 0.0899, use_connect: true, parent: Some("temple.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L.001", head: [0.0393, -0.1425, 1.8854], tail: [0.0553, -0.1418, 1.8833], roll: 0.1015, use_connect: true, parent: Some("lid.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R.001", head: [-0.0393, -0.1425, 1.8854], tail: [-0.0553, -0.1418, 1.8833], roll: -0.1015, use_connect: true, parent: Some("lid.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.L.001", head: [0.0783, -0.0689, 1.7975], tail: [0.0387, -0.1315, 1.7536], roll: 0.1223, use_connect: true, parent: Some("jaw.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.R.001", head: [-0.0783, -0.0689, 1.7975], tail: [-0.0387, -0.1315, 1.7536], roll: -0.1223, use_connect: true, parent: Some("jaw.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L.002", head: [0.0553, -0.1418, 1.8833], tail: [0.0694, -0.1351, 1.8889], roll: -0.0748, use_connect: true, parent: Some("lid.B.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R.002", head: [-0.0553, -0.1418, 1.8833], tail: [-0.0694, -0.1351, 1.8889], roll: 0.0748, use_connect: true, parent: Some("lid.B.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin.L", head: [0.0387, -0.1315, 1.7536], tail: [0.0352, -0.1494, 1.8074], roll: -0.2078, use_connect: true, parent: Some("jaw.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin.R", head: [-0.0387, -0.1315, 1.7536], tail: [-0.0352, -0.1494, 1.8074], roll: 0.2078, use_connect: true, parent: Some("jaw.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L.003", head: [0.0694, -0.1351, 1.8889], tail: [0.0768, -0.1218, 1.8947], roll: -0.0085, use_connect: true, parent: Some("lid.B.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R.003", head: [-0.0694, -0.1351, 1.8889], tail: [-0.0768, -0.1218, 1.8947], roll: 0.0085, use_connect: true, parent: Some("lid.B.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.L", head: [0.0352, -0.1494, 1.8074], tail: [0.0736, -0.1216, 1.8243], roll: 0.0015, use_connect: true, parent: Some("chin.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.R", head: [-0.0352, -0.1494, 1.8074], tail: [-0.0736, -0.1216, 1.8243], roll: -0.0015, use_connect: true, parent: Some("chin.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.L.001", head: [0.0736, -0.1216, 1.8243], tail: [0.0848, -0.0940, 1.8870], roll: -0.0000, use_connect: true, parent: Some("cheek.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.R.001", head: [-0.0736, -0.1216, 1.8243], tail: [-0.0848, -0.0940, 1.8870], roll: 0.0000, use_connect: true, parent: Some("cheek.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L", head: [0.0848, -0.0940, 1.8870], tail: [0.0830, -0.1213, 1.9164], roll: 0.1990, use_connect: true, parent: Some("cheek.B.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R", head: [-0.0848, -0.0940, 1.8870], tail: [-0.0830, -0.1213, 1.9164], roll: -0.1990, use_connect: true, parent: Some("cheek.B.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L.001", head: [0.0830, -0.1213, 1.9164], tail: [0.0588, -0.1421, 1.9255], roll: 0.2372, use_connect: true, parent: Some("brow.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R.001", head: [-0.0830, -0.1213, 1.9164], tail: [-0.0588, -0.1421, 1.9255], roll: -0.2372, use_connect: true, parent: Some("brow.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L.002", head: [0.0588, -0.1421, 1.9255], tail: [0.0215, -0.1546, 1.9144], roll: 0.0724, use_connect: true, parent: Some("brow.T.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R.002", head: [-0.0588, -0.1421, 1.9255], tail: [-0.0215, -0.1546, 1.9144], roll: -0.0724, use_connect: true, parent: Some("brow.T.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L.003", head: [0.0215, -0.1546, 1.9144], tail: [0.0000, -0.1536, 1.8978], roll: -0.0423, use_connect: true, parent: Some("brow.T.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R.003", head: [-0.0215, -0.1546, 1.9144], tail: [0.0000, -0.1536, 1.8978], roll: 0.0423, use_connect: true, parent: Some("brow.T.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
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
        assert_eq!(COLLECTIONS.len(), 20);
        assert_eq!(BONES.len(), 159);
        assert_eq!(METARIG.rig_component_roots().count(), 25);
        assert_eq!(BONES.iter().map(|b| b.params.len()).sum::<usize>(), 25);
        assert_eq!(
            BONES.iter().map(|b| b.collection_refs.len()).sum::<usize>(),
            23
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
