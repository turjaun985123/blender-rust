//! Rigify "Horse" metarig definition, converted from the upstream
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
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/metarigs/Animals/horse.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1401;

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
    ColorSet { name: "Root", active: [0.5490, 1.0000, 1.0000], normal: [0.4353, 0.1843, 0.4157], select: [0.3140, 0.7840, 1.0000], standard_colors_lock: true },
    ColorSet { name: "IK", active: [0.5490, 1.0000, 1.0000], normal: [0.6039, 0.0000, 0.0000], select: [0.3140, 0.7840, 1.0000], standard_colors_lock: true },
    ColorSet { name: "Special", active: [0.5490, 1.0000, 1.0000], normal: [0.9569, 0.7882, 0.0471], select: [0.3140, 0.7840, 1.0000], standard_colors_lock: true },
    ColorSet { name: "Tweak", active: [0.5490, 1.0000, 1.0000], normal: [0.0392, 0.2118, 0.5804], select: [0.3140, 0.7840, 1.0000], standard_colors_lock: true },
    ColorSet { name: "FK", active: [0.5490, 1.0000, 1.0000], normal: [0.1176, 0.5686, 0.0353], select: [0.3140, 0.7840, 1.0000], standard_colors_lock: true },
    ColorSet { name: "Extra", active: [0.5490, 1.0000, 1.0000], normal: [0.9686, 0.2510, 0.0941], select: [0.3140, 0.7840, 1.0000], standard_colors_lock: true },
];

/// Bone collections, in upstream creation order.
pub static COLLECTIONS: &[BoneCollection] = &[
    BoneCollection { name: "Face", ui_row: 1, ui_title: "", sel_set: false, color_set_id: 5 },
    BoneCollection { name: "Face (Primary)", ui_row: 2, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Spine", ui_row: 4, ui_title: "", sel_set: false, color_set_id: 3 },
    BoneCollection { name: "Spine (Tweak)", ui_row: 5, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Arm.L (IK)", ui_row: 7, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Arm.L (FK)", ui_row: 8, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Arm.L (Tweak)", ui_row: 9, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Arm.R (IK)", ui_row: 7, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Arm.R (FK)", ui_row: 8, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Arm.R (Tweak)", ui_row: 9, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Leg.L (IK)", ui_row: 11, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Leg.L (FK)", ui_row: 12, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Leg.L (Tweak)", ui_row: 13, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Leg.R (IK)", ui_row: 11, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Leg.R (FK)", ui_row: 12, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Leg.R (Tweak)", ui_row: 13, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Tail", ui_row: 15, ui_title: "", sel_set: false, color_set_id: 6 },
    BoneCollection { name: "Hair", ui_row: 2, ui_title: "", sel_set: false, color_set_id: 6 },
    BoneCollection { name: "Root", ui_row: 18, ui_title: "", sel_set: false, color_set_id: 1 },
];

/// Bones, in upstream creation order.
pub static BONES: &[Bone] = &[
    Bone { name: "spine.001", head: [0.0000, 0.8059, 1.3950], tail: [0.0000, 0.3939, 1.3950], roll: 0.0000, use_connect: false, parent: None, rigify_type: "spines.basic_spine", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "pivot_pos", value: ParamValue::Int(2) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }, CollectionRef { attr: "fk", collections: &["Spine (Tweak)"] }] },
    Bone { name: "tail.001", head: [-0.0000, 0.8970, 1.4526], tail: [0.0000, 1.0033, 1.4420], roll: 0.0000, use_connect: false, parent: Some("spine.001"), rigify_type: "spines.basic_tail", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }, RigifyParam { name: "connect_chain", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }] },
    Bone { name: "spine.002", head: [0.0000, 0.3939, 1.3950], tail: [-0.0000, 0.2088, 1.3270], roll: 0.0000, use_connect: true, parent: Some("spine.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "tail.002", head: [0.0000, 1.0033, 1.4420], tail: [-0.0000, 1.1423, 1.3128], roll: -0.0000, use_connect: true, parent: Some("tail.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.003", head: [-0.0000, 0.2088, 1.3270], tail: [-0.0000, 0.0294, 1.2857], roll: 0.0000, use_connect: true, parent: Some("spine.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "pelvis.L", head: [-0.0000, 0.8059, 1.3950], tail: [0.1803, 0.4418, 1.5783], roll: 0.6304, use_connect: false, parent: Some("spine.002"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }, RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "pelvis.R", head: [0.0000, 0.8059, 1.3950], tail: [-0.1803, 0.4418, 1.5783], roll: -0.6304, use_connect: false, parent: Some("spine.002"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }, RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "hip", head: [-0.0000, 0.8059, 1.3950], tail: [-0.0000, 0.4636, 1.0212], roll: 0.0000, use_connect: false, parent: Some("spine.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "tail.003", head: [-0.0000, 1.1423, 1.3128], tail: [-0.0000, 1.3779, 1.1589], roll: -0.0000, use_connect: true, parent: Some("tail.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.004", head: [-0.0000, 0.0294, 1.2857], tail: [-0.0000, -0.1769, 1.2735], roll: 0.0000, use_connect: true, parent: Some("spine.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "abdomen", head: [-0.0000, 0.1503, 1.2207], tail: [-0.0000, 0.2042, 0.9012], roll: 0.0000, use_connect: false, parent: Some("spine.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine (Tweak)"],
        params: &[], collection_refs: &[] },
    Bone { name: "thigh.L", head: [0.1922, 0.6243, 1.4090], tail: [0.1933, 0.5569, 1.0335], roll: 3.1378, use_connect: false, parent: Some("pelvis.L"), rigify_type: "limbs.rear_paw", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[RigifyParam { name: "segments", value: ParamValue::Int(2) }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }, RigifyParam { name: "bbones", value: ParamValue::Int(10) }, RigifyParam { name: "fk_layers_extra", value: ParamValue::Bool(true) }, RigifyParam { name: "tweak_layers_extra", value: ParamValue::Bool(true) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Leg.L (FK)"] }, CollectionRef { attr: "tweak", collections: &["Leg.L (Tweak)"] }] },
    Bone { name: "thigh.R", head: [-0.1922, 0.6243, 1.4090], tail: [-0.1933, 0.5569, 1.0335], roll: -3.1378, use_connect: false, parent: Some("pelvis.R"), rigify_type: "limbs.rear_paw", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[RigifyParam { name: "segments", value: ParamValue::Int(2) }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }, RigifyParam { name: "bbones", value: ParamValue::Int(10) }, RigifyParam { name: "fk_layers_extra", value: ParamValue::Bool(true) }, RigifyParam { name: "tweak_layers_extra", value: ParamValue::Bool(true) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Leg.R (FK)"] }, CollectionRef { attr: "tweak", collections: &["Leg.R (Tweak)"] }] },
    Bone { name: "tail.004", head: [-0.0000, 1.3779, 1.1589], tail: [-0.0000, 1.5754, 1.1088], roll: -0.0000, use_connect: true, parent: Some("tail.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.005", head: [-0.0000, -0.1769, 1.2735], tail: [-0.0000, -0.3674, 1.2808], roll: 0.0000, use_connect: true, parent: Some("spine.004"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "lower_leg.L", head: [0.1933, 0.5569, 1.0335], tail: [0.1933, 0.7635, 0.6074], roll: -3.1416, use_connect: true, parent: Some("thigh.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "lower_leg.R", head: [-0.1933, 0.5569, 1.0335], tail: [-0.1933, 0.7635, 0.6074], roll: 3.1416, use_connect: true, parent: Some("thigh.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "tail.005", head: [-0.0000, 1.5754, 1.1088], tail: [-0.0000, 1.7610, 1.1153], roll: -0.0000, use_connect: true, parent: Some("tail.004"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.006", head: [-0.0000, -0.3674, 1.2808], tail: [0.0000, -0.7593, 1.3826], roll: 0.0000, use_connect: true, parent: Some("spine.005"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "shoulder.L", head: [0.0936, -0.5035, 1.5783], tail: [0.1868, -0.6945, 1.1976], roll: -0.3119, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "breast.L", head: [0.0905, -0.5541, 1.0931], tail: [0.0905, -0.8436, 0.9400], roll: 0.0000, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine (Tweak)"],
        params: &[], collection_refs: &[] },
    Bone { name: "shoulder.R", head: [-0.0936, -0.5035, 1.5783], tail: [-0.1868, -0.6945, 1.1976], roll: 0.3119, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "breast.R", head: [-0.0905, -0.5541, 1.0931], tail: [-0.0905, -0.8436, 0.9400], roll: -0.0000, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine (Tweak)"],
        params: &[], collection_refs: &[] },
    Bone { name: "chest", head: [-0.0000, -0.2180, 1.2173], tail: [-0.0000, -0.2239, 0.8063], roll: 0.0000, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine (Tweak)"],
        params: &[], collection_refs: &[] },
    Bone { name: "hind_foot.L", head: [0.1933, 0.7635, 0.6074], tail: [0.1933, 0.6900, 0.2011], roll: -3.1416, use_connect: true, parent: Some("lower_leg.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "hind_foot.R", head: [-0.1933, 0.7635, 0.6074], tail: [-0.1933, 0.6900, 0.2011], roll: 3.1416, use_connect: true, parent: Some("lower_leg.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "neck.001", head: [0.0000, -0.7593, 1.3826], tail: [0.0000, -0.9004, 1.5475], roll: 0.0000, use_connect: false, parent: Some("spine.006"), rigify_type: "spines.super_head", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "connect_chain", value: ParamValue::Bool(true) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }] },
    Bone { name: "mane_base.05", head: [-0.0000, -0.6120, 1.6888], tail: [-0.0000, -0.5782, 1.7371], roll: 0.0000, use_connect: false, parent: Some("spine.006"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }, RigifyParam { name: "primary_rotation_axis", value: ParamValue::Text("Z") }, RigifyParam { name: "tweak_layers_extra", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "upper_arm.L", head: [0.1639, -0.6896, 1.1597], tail: [0.1639, -0.5323, 0.8412], roll: -3.1416, use_connect: false, parent: Some("shoulder.L"), rigify_type: "limbs.front_paw", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }, RigifyParam { name: "front_paw_heel_influence", value: ParamValue::Float(0.6000000238418579) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Arm.L (FK)"] }, CollectionRef { attr: "tweak", collections: &["Arm.L (Tweak)"] }] },
    Bone { name: "upper_arm.R", head: [-0.1639, -0.6896, 1.1597], tail: [-0.1639, -0.5323, 0.8412], roll: 3.1416, use_connect: false, parent: Some("shoulder.R"), rigify_type: "limbs.front_paw", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }, RigifyParam { name: "front_paw_heel_influence", value: ParamValue::Float(0.6000000238418579) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Arm.R (FK)"] }, CollectionRef { attr: "tweak", collections: &["Arm.R (Tweak)"] }] },
    Bone { name: "r_toe.L", head: [0.1933, 0.6900, 0.2011], tail: [0.1933, 0.6341, 0.1052], roll: 3.1416, use_connect: true, parent: Some("hind_foot.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_toe.R", head: [-0.1933, 0.6900, 0.2011], tail: [-0.1933, 0.6341, 0.1052], roll: -3.1416, use_connect: true, parent: Some("hind_foot.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "neck.002", head: [0.0000, -0.9004, 1.5475], tail: [0.0000, -1.0348, 1.7032], roll: 0.0000, use_connect: true, parent: Some("neck.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "mane_base.04", head: [0.0000, -0.7885, 1.7610], tail: [-0.0000, -0.7366, 1.8394], roll: 0.0000, use_connect: false, parent: Some("neck.001"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }, RigifyParam { name: "primary_rotation_axis", value: ParamValue::Text("Z") }, RigifyParam { name: "tweak_layers_extra", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "mane_top.05", head: [-0.0000, -0.5782, 1.7371], tail: [-0.0000, -0.5444, 1.7855], roll: 0.0000, use_connect: true, parent: Some("mane_base.05"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[], collection_refs: &[] },
    Bone { name: "forearm.L", head: [0.1639, -0.5323, 0.8412], tail: [0.1639, -0.5386, 0.4807], roll: -3.1416, use_connect: true, parent: Some("upper_arm.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "forearm.R", head: [-0.1639, -0.5323, 0.8412], tail: [-0.1639, -0.5386, 0.4807], roll: 3.1416, use_connect: true, parent: Some("upper_arm.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_hoof.L", head: [0.1933, 0.6341, 0.1052], tail: [0.1933, 0.5916, 0.0007], roll: -3.1416, use_connect: true, parent: Some("r_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_hoof.R", head: [-0.1933, 0.6341, 0.1052], tail: [-0.1933, 0.5916, 0.0007], roll: 3.1416, use_connect: true, parent: Some("r_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "neck.003", head: [0.0000, -1.0348, 1.7032], tail: [0.0000, -1.1618, 1.7694], roll: -0.0000, use_connect: true, parent: Some("neck.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "mane_base.03", head: [0.0000, -0.9627, 1.8513], tail: [0.0000, -0.9211, 1.9357], roll: 0.0000, use_connect: false, parent: Some("neck.002"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }, RigifyParam { name: "primary_rotation_axis", value: ParamValue::Text("Z") }, RigifyParam { name: "tweak_layers_extra", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "mane_top.04", head: [-0.0000, -0.7366, 1.8394], tail: [-0.0000, -0.6847, 1.9178], roll: 0.0000, use_connect: true, parent: Some("mane_base.04"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[], collection_refs: &[] },
    Bone { name: "forefoot.L", head: [0.1639, -0.5386, 0.4807], tail: [0.1639, -0.5158, 0.2212], roll: -3.1416, use_connect: true, parent: Some("forearm.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "forefoot.R", head: [-0.1639, -0.5386, 0.4807], tail: [-0.1639, -0.5158, 0.2212], roll: 3.1416, use_connect: true, parent: Some("forearm.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "neck.004", head: [0.0000, -1.1618, 1.7694], tail: [-0.0000, -1.2836, 1.7841], roll: -0.0000, use_connect: true, parent: Some("neck.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "mane_base.02", head: [0.0000, -1.1437, 1.9124], tail: [0.0000, -1.1217, 2.0038], roll: 0.0000, use_connect: false, parent: Some("neck.003"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }, RigifyParam { name: "primary_rotation_axis", value: ParamValue::Text("Z") }, RigifyParam { name: "tweak_layers_extra", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "mane_top.03", head: [0.0000, -0.9211, 1.9357], tail: [-0.0000, -0.8795, 2.0200], roll: 0.0000, use_connect: true, parent: Some("mane_base.03"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_toe.L", head: [0.1639, -0.5158, 0.2212], tail: [0.1639, -0.5722, 0.0941], roll: 3.1416, use_connect: true, parent: Some("forefoot.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_toe.R", head: [-0.1639, -0.5158, 0.2212], tail: [-0.1639, -0.5722, 0.0941], roll: -3.1416, use_connect: true, parent: Some("forefoot.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "head", head: [-0.0000, -1.2836, 1.7841], tail: [-0.0000, -1.6414, 1.7070], roll: 0.0000, use_connect: true, parent: Some("neck.004"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "mane_base.01", head: [0.0000, -1.3074, 1.9345], tail: [0.0000, -1.3182, 2.0279], roll: 0.0000, use_connect: false, parent: Some("neck.004"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }, RigifyParam { name: "primary_rotation_axis", value: ParamValue::Text("Z") }, RigifyParam { name: "tweak_layers_extra", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "mane_base.06", head: [0.0000, -1.4117, 1.9184], tail: [0.0000, -1.4566, 1.9477], roll: 0.0000, use_connect: false, parent: Some("neck.004"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }, RigifyParam { name: "primary_rotation_axis", value: ParamValue::Text("Z") }, RigifyParam { name: "tweak_layers_extra", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "mane_top.02", head: [0.0000, -1.1217, 2.0038], tail: [0.0000, -1.0996, 2.0953], roll: 0.0000, use_connect: true, parent: Some("mane_base.02"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_hoof.L", head: [0.1639, -0.5722, 0.0941], tail: [0.1639, -0.6384, 0.0007], roll: -3.1416, use_connect: true, parent: Some("f_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_hoof.R", head: [-0.1639, -0.5722, 0.0941], tail: [-0.1639, -0.6384, 0.0007], roll: 3.1416, use_connect: true, parent: Some("f_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "skull", head: [-0.0000, -1.3014, 1.8284], tail: [0.0000, -1.6749, 1.3100], roll: 0.0000, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }, RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "ear.L", head: [0.0664, -1.3623, 1.8612], tail: [0.1056, -1.4118, 1.9537], roll: 0.6751, use_connect: false, parent: Some("head"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Face (Primary)"] }] },
    Bone { name: "ear.R", head: [-0.0664, -1.3623, 1.8612], tail: [-0.1056, -1.4118, 1.9537], roll: -0.6751, use_connect: false, parent: Some("head"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Face (Primary)"] }] },
    Bone { name: "jaw", head: [0.0000, -1.3507, 1.5819], tail: [0.0000, -1.4799, 1.4569], roll: 0.0000, use_connect: false, parent: Some("head"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }, RigifyParam { name: "make_control", value: ParamValue::Bool(false) }, RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([false, false, false]) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Face (Primary)"] }] },
    Bone { name: "eye.L", head: [0.0988, -1.4596, 1.7351], tail: [0.1990, -1.4668, 1.7420], roll: 0.0000, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.L", head: [0.0450, -1.6240, 1.4228], tail: [0.1039, -1.6613, 1.4269], roll: 0.0000, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "eye.R", head: [-0.0988, -1.4596, 1.7351], tail: [-0.1990, -1.4668, 1.7420], roll: -0.0000, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.R", head: [-0.0450, -1.6240, 1.4228], tail: [-0.1039, -1.6613, 1.4269], roll: -0.0000, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "mane_top.01", head: [0.0000, -1.3182, 2.0279], tail: [0.0000, -1.3290, 2.1213], roll: 0.0000, use_connect: true, parent: Some("mane_base.01"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[], collection_refs: &[] },
    Bone { name: "mane_top.06", head: [0.0000, -1.4566, 1.9477], tail: [-0.0000, -1.5014, 1.9770], roll: 0.0000, use_connect: true, parent: Some("mane_base.06"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Hair"],
        params: &[], collection_refs: &[] },
    Bone { name: "skull.L", head: [0.0000, -1.3014, 1.8284], tail: [0.1564, -1.4143, 1.5755], roll: -0.7698, use_connect: false, parent: Some("skull"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }, RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "skull.R", head: [-0.0000, -1.3014, 1.8284], tail: [-0.1564, -1.4143, 1.5755], roll: 0.7698, use_connect: false, parent: Some("skull"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }, RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "ear.L.001", head: [0.1056, -1.4118, 1.9537], tail: [0.1448, -1.4613, 2.0462], roll: 0.6751, use_connect: true, parent: Some("ear.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.001", head: [-0.1056, -1.4118, 1.9537], tail: [-0.1448, -1.4613, 2.0462], roll: -0.6751, use_connect: true, parent: Some("ear.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.001", head: [0.0000, -1.4799, 1.4569], tail: [0.0000, -1.5599, 1.3210], roll: 0.0000, use_connect: true, parent: Some("jaw"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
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
        assert_eq!(COLLECTIONS.len(), 19);
        assert_eq!(BONES.len(), 70);
        assert_eq!(METARIG.rig_component_roots().count(), 30);
        assert_eq!(BONES.iter().map(|b| b.params.len()).sum::<usize>(), 55);
        assert_eq!(
            BONES.iter().map(|b| b.collection_refs.len()).sum::<usize>(),
            15
        );
    }

    #[test]
    fn structure_validates() {
        assert_eq!(METARIG.validate(), Ok(()));
        let roots: Vec<&str> = METARIG.roots().map(|b| b.name).collect();
        assert_eq!(roots, vec!["spine.001"]);
    }

    #[test]
    fn creation_order_endpoints() {
        assert_eq!(BONES.first().map(|b| b.name), Some("spine.001"));
        assert_eq!(METARIG.final_active_bone().map(|b| b.name), Some("jaw.001"));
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
