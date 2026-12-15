//! Rigify "Wolf" metarig definition, converted from the upstream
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
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/metarigs/Animals/wolf.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3088;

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
    BoneCollection { name: "Tail", ui_row: 18, ui_title: "", sel_set: false, color_set_id: 6 },
    BoneCollection { name: "Root", ui_row: 21, ui_title: "", sel_set: false, color_set_id: 1 },
];

/// Bones, in upstream creation order.
pub static BONES: &[Bone] = &[
    Bone { name: "spine.004", head: [0.0000, 0.4085, 0.7928], tail: [0.0000, 0.2416, 0.7927], roll: 0.0000, use_connect: false, parent: None, rigify_type: "spines.basic_spine", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "pivot_pos", value: ParamValue::Int(2) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }, CollectionRef { attr: "fk", collections: &["Spine (Tweak)"] }] },
    Bone { name: "spine.003", head: [0.0000, 0.4085, 0.7928], tail: [0.0000, 0.5555, 0.7567], roll: 0.0000, use_connect: false, parent: Some("spine.004"), rigify_type: "spines.basic_tail", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }, RigifyParam { name: "connect_chain", value: ParamValue::Bool(true) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }] },
    Bone { name: "spine.005", head: [0.0000, 0.2416, 0.7927], tail: [0.0000, 0.1202, 0.7773], roll: 0.0000, use_connect: true, parent: Some("spine.004"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "neck_pos", value: ParamValue::Int(5) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }] },
    Bone { name: "spine.002", head: [0.0000, 0.5555, 0.7567], tail: [0.0000, 0.7816, 0.7411], roll: 0.0000, use_connect: true, parent: Some("spine.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Face (Primary)"] }] },
    Bone { name: "spine.006", head: [0.0000, 0.1202, 0.7773], tail: [0.0000, 0.0096, 0.7772], roll: 0.0000, use_connect: true, parent: Some("spine.005"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "pelvis.L", head: [0.0000, 0.3757, 0.6043], tail: [0.0751, 0.2755, 0.8544], roll: -1.5841, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Spine"],
        params: &[RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "pelvis.R", head: [-0.0000, 0.3757, 0.6043], tail: [-0.0751, 0.2755, 0.8544], roll: 1.5841, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Spine"],
        params: &[RigifyParam { name: "make_control", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "thigh.L", head: [0.1249, 0.3419, 0.7379], tail: [0.1249, 0.2712, 0.4731], roll: -0.0000, use_connect: false, parent: Some("spine.005"), rigify_type: "limbs.rear_paw", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Leg.L (FK)"] }, CollectionRef { attr: "tweak", collections: &["Leg.L (Tweak)"] }] },
    Bone { name: "thigh.R", head: [-0.1249, 0.3419, 0.7379], tail: [-0.1249, 0.2712, 0.4731], roll: 0.0000, use_connect: false, parent: Some("spine.005"), rigify_type: "limbs.rear_paw", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Leg.R (FK)"] }, CollectionRef { attr: "tweak", collections: &["Leg.R (Tweak)"] }] },
    Bone { name: "spine.001", head: [0.0000, 0.7816, 0.7411], tail: [0.0000, 0.9624, 0.7412], roll: 0.0000, use_connect: true, parent: Some("spine.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.007", head: [0.0000, 0.0096, 0.7772], tail: [0.0000, -0.0980, 0.7945], roll: 0.0000, use_connect: true, parent: Some("spine.006"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "shin.L", head: [0.1249, 0.2712, 0.4731], tail: [0.1114, 0.4766, 0.2473], roll: 0.0195, use_connect: true, parent: Some("thigh.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "shin.R", head: [-0.1249, 0.2712, 0.4731], tail: [-0.1114, 0.4766, 0.2473], roll: -0.0195, use_connect: true, parent: Some("thigh.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine", head: [0.0000, 0.9624, 0.7412], tail: [0.0000, 1.1044, 0.7633], roll: 0.0000, use_connect: true, parent: Some("spine.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.008", head: [0.0000, -0.0980, 0.7945], tail: [0.0000, -0.3618, 0.8375], roll: 0.0000, use_connect: true, parent: Some("spine.007"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "foot.L", head: [0.1114, 0.4766, 0.2473], tail: [0.1088, 0.4138, 0.0411], roll: 0.0165, use_connect: true, parent: Some("shin.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "foot.R", head: [-0.1114, 0.4766, 0.2473], tail: [-0.1088, 0.4138, 0.0411], roll: -0.0165, use_connect: true, parent: Some("shin.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.009", head: [0.0000, -0.3618, 0.8375], tail: [0.0000, -0.4253, 0.8585], roll: 0.0000, use_connect: false, parent: Some("spine.008"), rigify_type: "spines.super_head", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "connect_chain", value: ParamValue::Bool(true) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }] },
    Bone { name: "shoulder.L", head: [0.0596, -0.2578, 0.8876], tail: [0.1249, -0.3418, 0.7153], roll: -0.3526, use_connect: false, parent: Some("spine.008"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Arm.L (IK)"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "shoulder.R", head: [-0.0596, -0.2578, 0.8876], tail: [-0.1249, -0.3418, 0.7153], roll: 0.3526, use_connect: false, parent: Some("spine.008"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Arm.R (IK)"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "breast.L", head: [0.0340, -0.1694, 0.6676], tail: [0.0340, -0.3139, 0.5296], roll: 0.0000, use_connect: false, parent: Some("spine.008"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Spine (Tweak)"],
        params: &[], collection_refs: &[] },
    Bone { name: "breast.R", head: [-0.0340, -0.1694, 0.6676], tail: [-0.0340, -0.3139, 0.5296], roll: -0.0000, use_connect: false, parent: Some("spine.008"), rigify_type: "basic.super_copy", rotation_mode: "YXZ", collections: &["Spine (Tweak)"],
        params: &[], collection_refs: &[] },
    Bone { name: "toe.L", head: [0.1088, 0.4138, 0.0411], tail: [0.1088, 0.3213, 0.0000], roll: 3.1416, use_connect: true, parent: Some("foot.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.L (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }], collection_refs: &[] },
    Bone { name: "toe.R", head: [-0.1088, 0.4138, 0.0411], tail: [-0.1088, 0.3213, 0.0000], roll: -3.1416, use_connect: true, parent: Some("foot.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Leg.R (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }], collection_refs: &[] },
    Bone { name: "spine.010", head: [0.0000, -0.4253, 0.8585], tail: [0.0000, -0.4888, 0.8796], roll: 0.0000, use_connect: true, parent: Some("spine.009"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "front_thigh.L", head: [0.1249, -0.3161, 0.6902], tail: [0.1249, -0.2245, 0.4418], roll: -0.0000, use_connect: false, parent: Some("shoulder.L"), rigify_type: "limbs.front_paw", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Arm.L (FK)"] }, CollectionRef { attr: "tweak", collections: &["Arm.L (Tweak)"] }] },
    Bone { name: "front_thigh.R", head: [-0.1249, -0.3161, 0.6902], tail: [-0.1249, -0.2245, 0.4418], roll: 0.0000, use_connect: false, parent: Some("shoulder.R"), rigify_type: "limbs.front_paw", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }, RigifyParam { name: "ik_local_location", value: ParamValue::Bool(false) }], collection_refs: &[CollectionRef { attr: "fk", collections: &["Arm.R (FK)"] }, CollectionRef { attr: "tweak", collections: &["Arm.R (Tweak)"] }] },
    Bone { name: "r_palm.04.L", head: [0.1140, 0.4168, 0.0282], tail: [0.1337, 0.3749, 0.0253], roll: -2.8623, use_connect: false, parent: Some("toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.03.L", head: [0.1053, 0.4151, 0.0282], tail: [0.1150, 0.3664, 0.0377], roll: 1.5833, use_connect: false, parent: Some("toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.02.L", head: [0.0964, 0.4152, 0.0282], tail: [0.0894, 0.3664, 0.0377], roll: -1.2317, use_connect: false, parent: Some("toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.01.L", head: [0.0845, 0.4178, 0.0282], tail: [0.0702, 0.3781, 0.0253], roll: 2.8333, use_connect: false, parent: Some("toe.L"), rigify_type: "limbs.super_palm", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.04.R", head: [-0.1140, 0.4168, 0.0282], tail: [-0.1337, 0.3749, 0.0253], roll: 2.8623, use_connect: false, parent: Some("toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.03.R", head: [-0.1053, 0.4151, 0.0282], tail: [-0.1150, 0.3664, 0.0377], roll: -1.5833, use_connect: false, parent: Some("toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.02.R", head: [-0.0964, 0.4152, 0.0282], tail: [-0.0894, 0.3664, 0.0377], roll: 1.2317, use_connect: false, parent: Some("toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_palm.01.R", head: [-0.0845, 0.4178, 0.0282], tail: [-0.0702, 0.3781, 0.0253], roll: -2.8333, use_connect: false, parent: Some("toe.R"), rigify_type: "limbs.super_palm", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.011", head: [0.0000, -0.4888, 0.8796], tail: [0.0000, -0.6590, 0.9809], roll: 0.0000, use_connect: true, parent: Some("spine.010"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "front_shin.L", head: [0.1249, -0.2245, 0.4418], tail: [0.1114, -0.2147, 0.1698], roll: 0.0098, use_connect: true, parent: Some("front_thigh.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "front_shin.R", head: [-0.1249, -0.2245, 0.4418], tail: [-0.1114, -0.2147, 0.1698], roll: -0.0098, use_connect: true, parent: Some("front_thigh.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_pinky.01.L", head: [0.1337, 0.3749, 0.0253], tail: [0.1388, 0.3551, 0.0222], roll: -2.0928, use_connect: false, parent: Some("r_palm.04.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_ring.01.L", head: [0.1150, 0.3664, 0.0377], tail: [0.1166, 0.3467, 0.0317], roll: -0.5451, use_connect: false, parent: Some("r_palm.03.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_middle.01.L", head: [0.0894, 0.3664, 0.0377], tail: [0.0866, 0.3467, 0.0317], roll: 0.9401, use_connect: false, parent: Some("r_palm.02.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_index.01.L", head: [0.0702, 0.3781, 0.0253], tail: [0.0660, 0.3581, 0.0222], roll: 1.9945, use_connect: false, parent: Some("r_palm.01.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_pinky.01.R", head: [-0.1337, 0.3749, 0.0253], tail: [-0.1388, 0.3551, 0.0222], roll: 2.0928, use_connect: false, parent: Some("r_palm.04.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_ring.01.R", head: [-0.1150, 0.3664, 0.0377], tail: [-0.1166, 0.3467, 0.0317], roll: 0.5451, use_connect: false, parent: Some("r_palm.03.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_middle.01.R", head: [-0.0894, 0.3664, 0.0377], tail: [-0.0866, 0.3467, 0.0317], roll: -0.9401, use_connect: false, parent: Some("r_palm.02.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "r_index.01.R", head: [-0.0702, 0.3781, 0.0253], tail: [-0.0660, 0.3581, 0.0222], roll: -1.9945, use_connect: false, parent: Some("r_palm.01.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "face", head: [-0.0000, -0.6484, 0.8273], tail: [-0.0000, -0.6484, 0.8890], roll: 0.0000, use_connect: false, parent: Some("spine.011"), rigify_type: "faces.super_face", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[CollectionRef { attr: "secondary", collections: &["Face (Secondary)"] }, CollectionRef { attr: "primary", collections: &["Face (Primary)"] }] },
    Bone { name: "front_foot.L", head: [0.1114, -0.2147, 0.1698], tail: [0.1088, -0.2462, 0.0411], roll: 0.0272, use_connect: true, parent: Some("front_shin.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "front_foot.R", head: [-0.1114, -0.2147, 0.1698], tail: [-0.1088, -0.2462, 0.0411], roll: -0.0272, use_connect: true, parent: Some("front_shin.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_pinky.02.L", head: [0.1388, 0.3551, 0.0222], tail: [0.1431, 0.3382, 0.0170], roll: -1.4292, use_connect: true, parent: Some("r_pinky.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_ring.02.L", head: [0.1166, 0.3467, 0.0317], tail: [0.1188, 0.3297, 0.0224], roll: -0.5100, use_connect: true, parent: Some("r_ring.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_middle.02.L", head: [0.0866, 0.3467, 0.0317], tail: [0.0851, 0.3297, 0.0224], roll: 0.4076, use_connect: true, parent: Some("r_middle.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_index.02.L", head: [0.0660, 0.3581, 0.0222], tail: [0.0623, 0.3410, 0.0170], roll: 1.3847, use_connect: true, parent: Some("r_index.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_pinky.02.R", head: [-0.1388, 0.3551, 0.0222], tail: [-0.1431, 0.3382, 0.0170], roll: 1.4292, use_connect: true, parent: Some("r_pinky.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_ring.02.R", head: [-0.1166, 0.3467, 0.0317], tail: [-0.1188, 0.3297, 0.0224], roll: 0.5100, use_connect: true, parent: Some("r_ring.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_middle.02.R", head: [-0.0866, 0.3467, 0.0317], tail: [-0.0851, 0.3297, 0.0224], roll: -0.4076, use_connect: true, parent: Some("r_middle.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_index.02.R", head: [-0.0660, 0.3581, 0.0222], tail: [-0.0623, 0.3410, 0.0170], roll: -1.3847, use_connect: true, parent: Some("r_index.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose", head: [0.0000, -0.7082, 0.9031], tail: [0.0000, -0.7989, 0.8595], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.L", head: [0.0000, -0.8212, 0.7930], tail: [0.0353, -0.7614, 0.7866], roll: 0.0551, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.L", head: [0.0000, -0.7962, 0.7788], tail: [0.0258, -0.7624, 0.7742], roll: 0.0255, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw", head: [0.0000, -0.6191, 0.7820], tail: [0.0000, -0.6960, 0.7733], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L", head: [0.0949, -0.5457, 0.9545], tail: [0.0524, -0.5459, 0.9899], roll: -1.1774, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R", head: [-0.0949, -0.5457, 0.9545], tail: [-0.0524, -0.5459, 0.9899], roll: 1.1774, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.R", head: [0.0000, -0.8212, 0.7930], tail: [-0.0353, -0.7614, 0.7866], roll: -0.0551, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.R", head: [0.0000, -0.7962, 0.7788], tail: [-0.0258, -0.7624, 0.7742], roll: -0.0255, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L", head: [0.0745, -0.6532, 0.9192], tail: [0.0659, -0.6703, 0.9324], roll: 0.7673, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L", head: [0.0621, -0.6644, 0.9197], tail: [0.0588, -0.6755, 0.9223], roll: 0.0733, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R", head: [-0.0745, -0.6532, 0.9192], tail: [-0.0659, -0.6703, 0.9324], roll: -0.7673, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R", head: [-0.0621, -0.6644, 0.9197], tail: [-0.0588, -0.6755, 0.9223], roll: -0.0733, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.L", head: [0.0208, -0.6604, 0.9808], tail: [0.0160, -0.7017, 0.9527], roll: 1.9432, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.R", head: [-0.0208, -0.6604, 0.9808], tail: [-0.0160, -0.7017, 0.9527], roll: -1.9432, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "eye.L", head: [0.0388, -0.6496, 0.9149], tail: [0.0388, -0.7010, 0.9149], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "eye.R", head: [-0.0388, -0.6496, 0.9149], tail: [-0.0388, -0.7010, 0.9149], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.L", head: [0.0906, -0.6428, 0.9032], tail: [0.0660, -0.6881, 0.8704], roll: -0.0634, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.R", head: [-0.0906, -0.6428, 0.9032], tail: [-0.0660, -0.6881, 0.8704], roll: 0.0634, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "teeth.T", head: [0.0004, -0.7594, 0.8194], tail: [0.0004, -0.7302, 0.8292], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "teeth.B", head: [0.0004, -0.7504, 0.7968], tail: [0.0004, -0.7204, 0.8041], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "tongue", head: [0.0004, -0.7646, 0.7930], tail: [0.0004, -0.7476, 0.7967], roll: 0.0000, use_connect: false, parent: Some("face"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "front_toe.L", head: [0.1088, -0.2462, 0.0411], tail: [0.1088, -0.3259, 0.0000], roll: 3.1416, use_connect: true, parent: Some("front_foot.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.L (IK)"],
        params: &[RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }], collection_refs: &[] },
    Bone { name: "front_toe.R", head: [-0.1088, -0.2462, 0.0411], tail: [-0.1088, -0.3259, 0.0000], roll: -3.1416, use_connect: true, parent: Some("front_foot.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Arm.R (IK)"],
        params: &[RigifyParam { name: "rotation_axis", value: ParamValue::Text("x") }, RigifyParam { name: "limb_type", value: ParamValue::Text("paw") }], collection_refs: &[] },
    Bone { name: "r_pinky.03.L", head: [0.1431, 0.3382, 0.0170], tail: [0.1455, 0.3175, 0.0129], roll: -1.0952, use_connect: true, parent: Some("r_pinky.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_ring.03.L", head: [0.1188, 0.3297, 0.0224], tail: [0.1239, 0.2905, 0.0129], roll: -0.9905, use_connect: true, parent: Some("r_ring.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_middle.03.L", head: [0.0851, 0.3297, 0.0224], tail: [0.0813, 0.2904, 0.0129], roll: 0.8084, use_connect: true, parent: Some("r_middle.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_index.03.L", head: [0.0623, 0.3410, 0.0170], tail: [0.0552, 0.3214, 0.0129], roll: 2.2048, use_connect: true, parent: Some("r_index.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_pinky.03.R", head: [-0.1431, 0.3382, 0.0170], tail: [-0.1455, 0.3175, 0.0129], roll: 1.0952, use_connect: true, parent: Some("r_pinky.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_ring.03.R", head: [-0.1188, 0.3297, 0.0224], tail: [-0.1239, 0.2905, 0.0129], roll: 0.9905, use_connect: true, parent: Some("r_ring.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_middle.03.R", head: [-0.0851, 0.3297, 0.0224], tail: [-0.0813, 0.2904, 0.0129], roll: -0.8084, use_connect: true, parent: Some("r_middle.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "r_index.03.R", head: [-0.0623, 0.3410, 0.0170], tail: [-0.0552, 0.3214, 0.0129], roll: -2.2048, use_connect: true, parent: Some("r_index.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.001", head: [0.0000, -0.7989, 0.8595], tail: [0.0000, -0.8391, 0.8371], roll: 0.0000, use_connect: true, parent: Some("nose"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.L.001", head: [0.0353, -0.7614, 0.7866], tail: [0.0482, -0.6927, 0.7995], roll: 0.1558, use_connect: true, parent: Some("lip.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.L.001", head: [0.0258, -0.7624, 0.7742], tail: [0.0482, -0.6927, 0.7995], roll: 0.4650, use_connect: true, parent: Some("lip.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin", head: [0.0000, -0.6960, 0.7733], tail: [0.0000, -0.7687, 0.7625], roll: 0.0000, use_connect: true, parent: Some("jaw"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.001", head: [0.0524, -0.5459, 0.9899], tail: [0.0727, -0.5682, 1.0212], roll: 0.2280, use_connect: true, parent: Some("ear.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.001", head: [-0.0524, -0.5459, 0.9899], tail: [-0.0727, -0.5682, 1.0212], roll: -0.2280, use_connect: true, parent: Some("ear.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.T.R.001", head: [-0.0353, -0.7614, 0.7866], tail: [-0.0482, -0.6927, 0.7995], roll: -0.1558, use_connect: true, parent: Some("lip.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lip.B.R.001", head: [-0.0258, -0.7624, 0.7742], tail: [-0.0482, -0.6927, 0.7995], roll: -0.4650, use_connect: true, parent: Some("lip.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L.001", head: [0.0659, -0.6703, 0.9324], tail: [0.0507, -0.6764, 0.9344], roll: 0.0953, use_connect: true, parent: Some("brow.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L.001", head: [0.0588, -0.6755, 0.9223], tail: [0.0503, -0.6779, 0.9257], roll: 0.4801, use_connect: true, parent: Some("lid.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R.001", head: [-0.0659, -0.6703, 0.9324], tail: [-0.0507, -0.6764, 0.9344], roll: -0.0953, use_connect: true, parent: Some("brow.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R.001", head: [-0.0588, -0.6755, 0.9223], tail: [-0.0503, -0.6779, 0.9257], roll: -0.4801, use_connect: true, parent: Some("lid.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.L.001", head: [0.0418, -0.6520, 0.9749], tail: [0.0510, -0.6773, 0.9561], roll: 0.5278, use_connect: false, parent: Some("forehead.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.R.001", head: [-0.0418, -0.6520, 0.9749], tail: [-0.0510, -0.6773, 0.9561], roll: -0.5278, use_connect: false, parent: Some("forehead.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.L.001", head: [0.0660, -0.6881, 0.8704], tail: [0.0389, -0.7093, 0.8768], roll: -0.5772, use_connect: true, parent: Some("cheek.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.T.R.001", head: [-0.0660, -0.6881, 0.8704], tail: [-0.0389, -0.7093, 0.8768], roll: 0.5772, use_connect: true, parent: Some("cheek.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "tongue.001", head: [0.0004, -0.7476, 0.7967], tail: [0.0004, -0.7246, 0.8052], roll: 0.0000, use_connect: true, parent: Some("tongue"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.04.L", head: [0.1229, -0.2329, 0.0282], tail: [0.1426, -0.2749, 0.0253], roll: -2.8623, use_connect: false, parent: Some("front_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.03.L", head: [0.1142, -0.2346, 0.0282], tail: [0.1239, -0.2833, 0.0377], roll: 1.5833, use_connect: false, parent: Some("front_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.02.L", head: [0.1053, -0.2345, 0.0282], tail: [0.0983, -0.2834, 0.0377], roll: -1.2317, use_connect: false, parent: Some("front_toe.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.01.L", head: [0.0934, -0.2319, 0.0282], tail: [0.0791, -0.2716, 0.0253], roll: 2.8333, use_connect: false, parent: Some("front_toe.L"), rigify_type: "limbs.super_palm", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.04.R", head: [-0.1229, -0.2329, 0.0282], tail: [-0.1426, -0.2749, 0.0253], roll: 2.8623, use_connect: false, parent: Some("front_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.03.R", head: [-0.1142, -0.2346, 0.0282], tail: [-0.1239, -0.2833, 0.0377], roll: -1.5833, use_connect: false, parent: Some("front_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.02.R", head: [-0.1053, -0.2345, 0.0282], tail: [-0.0983, -0.2834, 0.0377], roll: 1.2317, use_connect: false, parent: Some("front_toe.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_palm.01.R", head: [-0.0934, -0.2319, 0.0282], tail: [-0.0791, -0.2716, 0.0253], roll: -2.8333, use_connect: false, parent: Some("front_toe.R"), rigify_type: "limbs.super_palm", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.002", head: [0.0000, -0.8391, 0.8371], tail: [0.0000, -0.8452, 0.8281], roll: -0.0162, use_connect: true, parent: Some("nose.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin.001", head: [0.0000, -0.7687, 0.7625], tail: [0.0000, -0.7926, 0.7756], roll: 0.0000, use_connect: true, parent: Some("chin"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.002", head: [0.0727, -0.5682, 1.0212], tail: [0.1158, -0.5606, 1.0358], roll: -1.9007, use_connect: true, parent: Some("ear.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.002", head: [-0.0727, -0.5682, 1.0212], tail: [-0.1158, -0.5606, 1.0358], roll: 1.9007, use_connect: true, parent: Some("ear.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L.002", head: [0.0507, -0.6764, 0.9344], tail: [0.0362, -0.6871, 0.9343], roll: 0.2604, use_connect: true, parent: Some("brow.B.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L.002", head: [0.0503, -0.6779, 0.9257], tail: [0.0361, -0.6798, 0.9241], roll: 0.0945, use_connect: true, parent: Some("lid.T.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R.002", head: [-0.0507, -0.6764, 0.9344], tail: [-0.0362, -0.6871, 0.9343], roll: -0.2604, use_connect: true, parent: Some("brow.B.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R.002", head: [-0.0503, -0.6779, 0.9257], tail: [-0.0361, -0.6798, 0.9241], roll: -0.0945, use_connect: true, parent: Some("lid.T.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.L.002", head: [0.0581, -0.6362, 0.9723], tail: [0.0774, -0.6567, 0.9438], roll: -0.3374, use_connect: false, parent: Some("forehead.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "forehead.R.002", head: [-0.0581, -0.6362, 0.9723], tail: [-0.0774, -0.6567, 0.9438], roll: 0.3374, use_connect: false, parent: Some("forehead.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.L", head: [0.0389, -0.7093, 0.8768], tail: [0.0360, -0.7993, 0.8371], roll: -2.8274, use_connect: true, parent: Some("cheek.T.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.R", head: [-0.0389, -0.7093, 0.8768], tail: [-0.0360, -0.7993, 0.8371], roll: 2.8274, use_connect: true, parent: Some("cheek.T.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "tongue.002", head: [0.0004, -0.7246, 0.8052], tail: [0.0004, -0.6900, 0.8003], roll: 0.0000, use_connect: true, parent: Some("tongue.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.01.L", head: [0.1426, -0.2749, 0.0253], tail: [0.1477, -0.2946, 0.0222], roll: -2.0928, use_connect: false, parent: Some("f_palm.04.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_ring.01.L", head: [0.1239, -0.2833, 0.0377], tail: [0.1255, -0.3031, 0.0317], roll: -0.5451, use_connect: false, parent: Some("f_palm.03.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_middle.01.L", head: [0.0983, -0.2834, 0.0377], tail: [0.0955, -0.3030, 0.0317], roll: 0.9401, use_connect: false, parent: Some("f_palm.02.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_index.01.L", head: [0.0791, -0.2716, 0.0253], tail: [0.0749, -0.2916, 0.0222], roll: 1.9945, use_connect: false, parent: Some("f_palm.01.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_pinky.01.R", head: [-0.1426, -0.2749, 0.0253], tail: [-0.1477, -0.2946, 0.0222], roll: 2.0928, use_connect: false, parent: Some("f_palm.04.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_ring.01.R", head: [-0.1239, -0.2833, 0.0377], tail: [-0.1255, -0.3031, 0.0317], roll: 0.5451, use_connect: false, parent: Some("f_palm.03.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_middle.01.R", head: [-0.0983, -0.2834, 0.0377], tail: [-0.0955, -0.3030, 0.0317], roll: -0.9401, use_connect: false, parent: Some("f_palm.02.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "f_index.01.R", head: [-0.0791, -0.2716, 0.0253], tail: [-0.0749, -0.2916, 0.0222], roll: -1.9945, use_connect: false, parent: Some("f_palm.01.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Paws (Tweak)"] }] },
    Bone { name: "nose.003", head: [0.0000, -0.8452, 0.8281], tail: [0.0000, -0.8349, 0.8089], roll: -0.0248, use_connect: true, parent: Some("nose.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.003", head: [0.1158, -0.5606, 1.0358], tail: [0.1130, -0.5379, 0.9935], roll: 2.4141, use_connect: true, parent: Some("ear.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.003", head: [-0.1158, -0.5606, 1.0358], tail: [-0.1130, -0.5379, 0.9935], roll: -2.4141, use_connect: true, parent: Some("ear.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.L.003", head: [0.0362, -0.6871, 0.9343], tail: [0.0269, -0.6936, 0.9293], roll: 0.2912, use_connect: true, parent: Some("brow.B.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.L.003", head: [0.0361, -0.6798, 0.9241], tail: [0.0281, -0.6756, 0.9088], roll: -0.3539, use_connect: true, parent: Some("lid.T.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.B.R.003", head: [-0.0362, -0.6871, 0.9343], tail: [-0.0269, -0.6936, 0.9293], roll: -0.2912, use_connect: true, parent: Some("brow.B.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.T.R.003", head: [-0.0361, -0.6798, 0.9241], tail: [-0.0281, -0.6756, 0.9088], roll: 0.3539, use_connect: true, parent: Some("lid.T.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "temple.L", head: [0.0590, -0.5870, 0.9758], tail: [0.0931, -0.5866, 0.8642], roll: -0.4594, use_connect: false, parent: Some("forehead.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "temple.R", head: [-0.0590, -0.5870, 0.9758], tail: [-0.0931, -0.5866, 0.8642], roll: 0.4594, use_connect: false, parent: Some("forehead.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.L.001", head: [0.0360, -0.7993, 0.8371], tail: [0.0000, -0.8391, 0.8371], roll: 2.9287, use_connect: true, parent: Some("nose.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.R.001", head: [-0.0360, -0.7993, 0.8371], tail: [0.0000, -0.8391, 0.8371], roll: -2.9287, use_connect: true, parent: Some("nose.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.02.L", head: [0.1477, -0.2946, 0.0222], tail: [0.1520, -0.3116, 0.0170], roll: -1.4292, use_connect: true, parent: Some("f_pinky.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.02.L", head: [0.1255, -0.3031, 0.0317], tail: [0.1278, -0.3200, 0.0224], roll: -0.5100, use_connect: true, parent: Some("f_ring.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.02.L", head: [0.0955, -0.3030, 0.0317], tail: [0.0940, -0.3200, 0.0224], roll: 0.4076, use_connect: true, parent: Some("f_middle.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.02.L", head: [0.0749, -0.2916, 0.0222], tail: [0.0712, -0.3087, 0.0170], roll: 1.3847, use_connect: true, parent: Some("f_index.01.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.02.R", head: [-0.1477, -0.2946, 0.0222], tail: [-0.1520, -0.3116, 0.0170], roll: 1.4292, use_connect: true, parent: Some("f_pinky.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.02.R", head: [-0.1255, -0.3031, 0.0317], tail: [-0.1278, -0.3200, 0.0224], roll: 0.5100, use_connect: true, parent: Some("f_ring.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.02.R", head: [-0.0955, -0.3030, 0.0317], tail: [-0.0940, -0.3200, 0.0224], roll: -0.4076, use_connect: true, parent: Some("f_middle.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.02.R", head: [-0.0749, -0.2916, 0.0222], tail: [-0.0712, -0.3087, 0.0170], roll: -1.3847, use_connect: true, parent: Some("f_index.01.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "nose.004", head: [0.0000, -0.8349, 0.8089], tail: [0.0000, -0.8159, 0.7913], roll: 0.0082, use_connect: true, parent: Some("nose.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.L.004", head: [0.1130, -0.5379, 0.9935], tail: [0.0949, -0.5457, 0.9545], roll: -2.3814, use_connect: true, parent: Some("ear.L.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "ear.R.004", head: [-0.1130, -0.5379, 0.9935], tail: [-0.0949, -0.5457, 0.9545], roll: 2.3814, use_connect: true, parent: Some("ear.R.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L", head: [0.0281, -0.6756, 0.9088], tail: [0.0382, -0.6786, 0.9040], roll: 0.2941, use_connect: true, parent: Some("lid.T.L.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R", head: [-0.0281, -0.6756, 0.9088], tail: [-0.0382, -0.6786, 0.9040], roll: -0.2941, use_connect: true, parent: Some("lid.T.R.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.L", head: [0.0931, -0.5866, 0.8642], tail: [0.0694, -0.6211, 0.8005], roll: 0.0983, use_connect: true, parent: Some("temple.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.R", head: [-0.0931, -0.5866, 0.8642], tail: [-0.0694, -0.6211, 0.8005], roll: -0.0983, use_connect: true, parent: Some("temple.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.03.L", head: [0.1520, -0.3116, 0.0170], tail: [0.1544, -0.3323, 0.0129], roll: -1.0952, use_connect: true, parent: Some("f_pinky.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.03.L", head: [0.1278, -0.3200, 0.0224], tail: [0.1328, -0.3592, 0.0129], roll: -0.9905, use_connect: true, parent: Some("f_ring.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.03.L", head: [0.0940, -0.3200, 0.0224], tail: [0.0902, -0.3593, 0.0129], roll: 0.8084, use_connect: true, parent: Some("f_middle.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.03.L", head: [0.0712, -0.3087, 0.0170], tail: [0.0641, -0.3283, 0.0129], roll: 2.2048, use_connect: true, parent: Some("f_index.02.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_pinky.03.R", head: [-0.1520, -0.3116, 0.0170], tail: [-0.1544, -0.3323, 0.0129], roll: 1.0952, use_connect: true, parent: Some("f_pinky.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_ring.03.R", head: [-0.1278, -0.3200, 0.0224], tail: [-0.1328, -0.3592, 0.0129], roll: 0.9905, use_connect: true, parent: Some("f_ring.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_middle.03.R", head: [-0.0940, -0.3200, 0.0224], tail: [-0.0902, -0.3593, 0.0129], roll: -0.8084, use_connect: true, parent: Some("f_middle.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "f_index.03.R", head: [-0.0712, -0.3087, 0.0170], tail: [-0.0641, -0.3283, 0.0129], roll: -2.2048, use_connect: true, parent: Some("f_index.02.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Paws"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L.001", head: [0.0382, -0.6786, 0.9040], tail: [0.0476, -0.6772, 0.9036], roll: 0.0266, use_connect: true, parent: Some("lid.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R.001", head: [-0.0382, -0.6786, 0.9040], tail: [-0.0476, -0.6772, 0.9036], roll: -0.0266, use_connect: true, parent: Some("lid.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.L.001", head: [0.0694, -0.6211, 0.8005], tail: [0.0481, -0.6715, 0.7849], roll: 0.2993, use_connect: true, parent: Some("jaw.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.R.001", head: [-0.0694, -0.6211, 0.8005], tail: [-0.0481, -0.6715, 0.7849], roll: -0.2993, use_connect: true, parent: Some("jaw.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L.002", head: [0.0476, -0.6772, 0.9036], tail: [0.0570, -0.6724, 0.9082], roll: -0.1195, use_connect: true, parent: Some("lid.B.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R.002", head: [-0.0476, -0.6772, 0.9036], tail: [-0.0570, -0.6724, 0.9082], roll: 0.1195, use_connect: true, parent: Some("lid.B.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin.L", head: [0.0481, -0.6715, 0.7849], tail: [0.0482, -0.6927, 0.7995], roll: 3.1083, use_connect: true, parent: Some("jaw.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "chin.R", head: [-0.0481, -0.6715, 0.7849], tail: [-0.0482, -0.6927, 0.7995], roll: -3.1083, use_connect: true, parent: Some("jaw.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.L.003", head: [0.0570, -0.6724, 0.9082], tail: [0.0621, -0.6644, 0.9197], roll: -0.1171, use_connect: true, parent: Some("lid.B.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "lid.B.R.003", head: [-0.0570, -0.6724, 0.9082], tail: [-0.0621, -0.6644, 0.9197], roll: 0.1171, use_connect: true, parent: Some("lid.B.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.L", head: [0.0482, -0.6927, 0.7995], tail: [0.0707, -0.6771, 0.8294], roll: -0.1207, use_connect: true, parent: Some("chin.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.R", head: [-0.0482, -0.6927, 0.7995], tail: [-0.0707, -0.6771, 0.8294], roll: 0.1207, use_connect: true, parent: Some("chin.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.L.001", head: [0.0707, -0.6771, 0.8294], tail: [0.0906, -0.6428, 0.9032], roll: 0.0640, use_connect: true, parent: Some("cheek.B.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "cheek.B.R.001", head: [-0.0707, -0.6771, 0.8294], tail: [-0.0906, -0.6428, 0.9032], roll: -0.0640, use_connect: true, parent: Some("cheek.B.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L", head: [0.0906, -0.6428, 0.9032], tail: [0.0774, -0.6567, 0.9438], roll: 0.1270, use_connect: true, parent: Some("cheek.B.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R", head: [-0.0906, -0.6428, 0.9032], tail: [-0.0774, -0.6567, 0.9438], roll: -0.1270, use_connect: true, parent: Some("cheek.B.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L.001", head: [0.0774, -0.6567, 0.9438], tail: [0.0510, -0.6773, 0.9561], roll: -2.7274, use_connect: true, parent: Some("brow.T.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R.001", head: [-0.0774, -0.6567, 0.9438], tail: [-0.0510, -0.6773, 0.9561], roll: 2.7274, use_connect: true, parent: Some("brow.T.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L.002", head: [0.0510, -0.6773, 0.9561], tail: [0.0160, -0.7017, 0.9527], roll: 0.4172, use_connect: true, parent: Some("brow.T.L.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R.002", head: [-0.0510, -0.6773, 0.9561], tail: [-0.0160, -0.7017, 0.9527], roll: -0.4172, use_connect: true, parent: Some("brow.T.R.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.L.003", head: [0.0160, -0.7017, 0.9527], tail: [0.0000, -0.7082, 0.9031], roll: -0.6706, use_connect: true, parent: Some("brow.T.L.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "brow.T.R.003", head: [-0.0160, -0.7017, 0.9527], tail: [0.0000, -0.7082, 0.9031], roll: 0.6706, use_connect: true, parent: Some("brow.T.R.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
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
        assert_eq!(COLLECTIONS.len(), 21);
        assert_eq!(BONES.len(), 190);
        assert_eq!(METARIG.rig_component_roots().count(), 34);
        assert_eq!(BONES.iter().map(|b| b.params.len()).sum::<usize>(), 22);
        assert_eq!(
            BONES.iter().map(|b| b.collection_refs.len()).sum::<usize>(),
            32
        );
    }

    #[test]
    fn structure_validates() {
        assert_eq!(METARIG.validate(), Ok(()));
        let roots: Vec<&str> = METARIG.roots().map(|b| b.name).collect();
        assert_eq!(roots, vec!["spine.004"]);
    }

    #[test]
    fn creation_order_endpoints() {
        assert_eq!(BONES.first().map(|b| b.name), Some("spine.004"));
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
