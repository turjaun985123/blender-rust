//! Rigify "Shark" metarig definition, converted from the upstream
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
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/metarigs/Animals/shark.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 692;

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
    ColorSet { name: "Specials", active: [0.5490, 1.0000, 1.0000], normal: [0.9569, 0.7882, 0.0471], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
    ColorSet { name: "Tweak", active: [0.5490, 1.0000, 1.0000], normal: [0.0392, 0.2118, 0.5804], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
    ColorSet { name: "FK", active: [0.5490, 1.0000, 1.0000], normal: [0.1176, 0.5686, 0.0353], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
    ColorSet { name: "Extra", active: [0.5490, 1.0000, 1.0000], normal: [0.9686, 0.2510, 0.0941], select: [0.3137, 0.7843, 1.0000], standard_colors_lock: true },
];

/// Bone collections, in upstream creation order.
pub static COLLECTIONS: &[BoneCollection] = &[
    BoneCollection { name: "Face", ui_row: 1, ui_title: "", sel_set: false, color_set_id: 5 },
    BoneCollection { name: "Face (Tweak)", ui_row: 2, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Spine", ui_row: 4, ui_title: "", sel_set: false, color_set_id: 3 },
    BoneCollection { name: "Spine (Tweak)", ui_row: 5, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Tail", ui_row: 6, ui_title: "", sel_set: false, color_set_id: 6 },
    BoneCollection { name: "Fins.L", ui_row: 8, ui_title: "", sel_set: false, color_set_id: 5 },
    BoneCollection { name: "Fins.L (Tweak)", ui_row: 9, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Fins.R", ui_row: 8, ui_title: "", sel_set: false, color_set_id: 5 },
    BoneCollection { name: "Fins.R (Tweak)", ui_row: 9, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Fins", ui_row: 11, ui_title: "", sel_set: false, color_set_id: 3 },
    BoneCollection { name: "Fins (Tweak)", ui_row: 12, ui_title: "", sel_set: false, color_set_id: 0 },
    BoneCollection { name: "Root", ui_row: 15, ui_title: "", sel_set: false, color_set_id: 1 },
];

/// Bones, in upstream creation order.
pub static BONES: &[Bone] = &[
    Bone { name: "spine.003", head: [-0.0000, 0.3182, 0.4031], tail: [-0.0000, 0.0152, 0.3904], roll: 0.0001, use_connect: false, parent: None, rigify_type: "spines.basic_spine", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }, CollectionRef { attr: "fk", collections: &["Spine (Tweak)"] }] },
    Bone { name: "spine.002", head: [-0.0000, 0.3182, 0.4031], tail: [-0.0000, 0.7152, 0.4305], roll: -0.0000, use_connect: false, parent: Some("spine.003"), rigify_type: "spines.basic_tail", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[RigifyParam { name: "connect_chain", value: ParamValue::Bool(true) }, RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, true]) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }] },
    Bone { name: "spine.008", head: [-0.0000, 0.0152, 0.3904], tail: [0.0000, -0.3259, 0.3967], roll: 0.0001, use_connect: true, parent: Some("spine.003"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.001", head: [-0.0000, 0.7152, 0.4305], tail: [-0.0000, 1.0816, 0.4540], roll: -0.0000, use_connect: true, parent: Some("spine.002"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.004", head: [0.0000, -0.3259, 0.3967], tail: [0.0000, -0.5947, 0.4044], roll: -0.0001, use_connect: true, parent: Some("spine.008"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "chest_fin.Bot.L", head: [0.0889, 0.2605, 0.2866], tail: [0.1731, 0.3299, 0.1901], roll: -2.3171, use_connect: false, parent: Some("spine.008"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }] },
    Bone { name: "chest_fin.Bot.R", head: [-0.0889, 0.2605, 0.2866], tail: [-0.1731, 0.3299, 0.1901], roll: 2.3171, use_connect: false, parent: Some("spine.008"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Tail"] }] },
    Bone { name: "spine", head: [-0.0000, 1.0816, 0.4540], tail: [-0.0000, 1.3362, 0.4776], roll: 0.0000, use_connect: true, parent: Some("spine.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Tail"],
        params: &[], collection_refs: &[] },
    Bone { name: "mid_fin.Top", head: [0.0000, 0.7296, 0.5396], tail: [0.0000, 0.7709, 0.6351], roll: 0.0000, use_connect: false, parent: Some("spine.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[], collection_refs: &[] },
    Bone { name: "mid_fin.Bot", head: [0.0000, 0.7296, 0.3505], tail: [0.0000, 0.8233, 0.2684], roll: 1.5708, use_connect: false, parent: Some("spine.001"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.005", head: [0.0000, -0.5947, 0.4044], tail: [0.0000, -1.2084, 0.4328], roll: 0.0000, use_connect: true, parent: Some("spine.004"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "top_fin", head: [0.0000, -0.2777, 0.5550], tail: [0.0000, -0.1962, 0.7053], roll: 0.0000, use_connect: false, parent: Some("spine.004"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fins (Tweak)"] }] },
    Bone { name: "back_fin.T.Bk", head: [0.0000, 1.2501, 0.5345], tail: [0.0000, 1.5211, 0.7594], roll: 0.0000, use_connect: false, parent: Some("spine"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[RigifyParam { name: "primary_rotation_axis", value: ParamValue::Text("Z") }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fins (Tweak)"] }] },
    Bone { name: "back_fin.B.Bk", head: [0.0000, 1.2305, 0.4158], tail: [0.0000, 1.3289, 0.2452], roll: 0.0000, use_connect: false, parent: Some("spine"), rigify_type: "limbs.super_finger", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[RigifyParam { name: "primary_rotation_axis", value: ParamValue::Text("Z") }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fins (Tweak)"] }] },
    Bone { name: "spine.006", head: [0.0000, -1.2084, 0.4328], tail: [0.0000, -1.5634, 0.4275], roll: -0.0000, use_connect: false, parent: Some("spine.005"), rigify_type: "spines.super_head", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "connect_chain", value: ParamValue::Bool(true) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Spine (Tweak)"] }] },
    Bone { name: "shoulder.L", head: [0.0729, -0.9648, 0.3756], tail: [0.2649, -0.9648, 0.3157], roll: 3.4558, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "shoulder.R", head: [-0.0729, -0.9648, 0.3756], tail: [-0.2649, -0.9648, 0.3157], roll: -3.4558, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "top_fin.001", head: [0.0000, -0.1962, 0.7053], tail: [0.0000, -0.1362, 0.8158], roll: 0.0000, use_connect: true, parent: Some("top_fin"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[], collection_refs: &[] },
    Bone { name: "back_fin.T.001.Bk", head: [0.0000, 1.5211, 0.7594], tail: [0.0000, 1.7667, 0.9633], roll: 0.0000, use_connect: true, parent: Some("back_fin.T.Bk"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[], collection_refs: &[] },
    Bone { name: "back_fin.B.001.Bk", head: [0.0000, 1.3289, 0.2452], tail: [0.0000, 1.3818, 0.1513], roll: 0.0000, use_connect: true, parent: Some("back_fin.B.Bk"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[], collection_refs: &[] },
    Bone { name: "spine.007", head: [0.0000, -1.5634, 0.4275], tail: [0.0000, -2.0661, 0.4364], roll: 0.0000, use_connect: true, parent: Some("spine.006"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Spine"],
        params: &[], collection_refs: &[] },
    Bone { name: "side_fin.L", head: [0.2140, -0.9624, 0.2213], tail: [0.5220, -0.9078, -0.1343], roll: -2.3170, use_connect: false, parent: Some("shoulder.L"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Fins.L"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, false]) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fins.L (Tweak)"] }] },
    Bone { name: "side_fin.R", head: [-0.2140, -0.9624, 0.2213], tail: [-0.5220, -0.9078, -0.1343], roll: 2.3170, use_connect: false, parent: Some("shoulder.R"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Fins.R"],
        params: &[RigifyParam { name: "copy_rotation_axes", value: ParamValue::Bool3([true, false, false]) }], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Fins.R (Tweak)"] }] },
    Bone { name: "back_fin.T.002.Bk", head: [0.0000, 1.7667, 0.9633], tail: [0.0000, 1.9489, 1.1145], roll: 0.0000, use_connect: true, parent: Some("back_fin.T.001.Bk"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fins"],
        params: &[], collection_refs: &[] },
    Bone { name: "eye.L", head: [0.1405, -1.6860, 0.4161], tail: [0.3684, -1.6810, 0.4156], roll: 3.1352, use_connect: false, parent: Some("spine.007"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "eye.R", head: [-0.1405, -1.6860, 0.4161], tail: [-0.3684, -1.6810, 0.4156], roll: -3.1352, use_connect: false, parent: Some("spine.007"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.master", head: [-0.0000, -1.5791, 0.2788], tail: [0.0000, -1.9421, 0.3386], roll: 0.0000, use_connect: false, parent: Some("spine.007"), rigify_type: "basic.super_copy", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[RigifyParam { name: "make_widget", value: ParamValue::Bool(false) }, RigifyParam { name: "make_deform", value: ParamValue::Bool(false) }], collection_refs: &[] },
    Bone { name: "side_fin.L.001", head: [0.5220, -0.9078, -0.1343], tail: [0.7928, -0.7598, -0.4802], roll: -2.2826, use_connect: true, parent: Some("side_fin.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fins.L"],
        params: &[], collection_refs: &[] },
    Bone { name: "side_fin.R.001", head: [-0.5220, -0.9078, -0.1343], tail: [-0.7928, -0.7598, -0.4802], roll: 2.2826, use_connect: true, parent: Some("side_fin.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Fins.R"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw", head: [-0.0000, -1.5791, 0.2788], tail: [0.0000, -1.7326, 0.3041], roll: 0.0000, use_connect: false, parent: Some("jaw.master"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Face (Tweak)"] }] },
    Bone { name: "jaw.002.L", head: [0.0891, -1.5791, 0.2894], tail: [0.1110, -1.7198, 0.3129], roll: 1.4894, use_connect: false, parent: Some("jaw.master"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Face (Tweak)"] }] },
    Bone { name: "jaw.002.R", head: [-0.0891, -1.5791, 0.2894], tail: [-0.1110, -1.7198, 0.3129], roll: -1.4894, use_connect: false, parent: Some("jaw.master"), rigify_type: "limbs.simple_tentacle", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[CollectionRef { attr: "tweak", collections: &["Face (Tweak)"] }] },
    Bone { name: "jaw.001", head: [0.0000, -1.7326, 0.3041], tail: [0.0000, -1.8860, 0.3294], roll: 0.0000, use_connect: true, parent: Some("jaw"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.003.L", head: [0.1110, -1.7198, 0.3129], tail: [0.1260, -1.8159, 0.3326], roll: 1.2807, use_connect: true, parent: Some("jaw.002.L"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
        params: &[], collection_refs: &[] },
    Bone { name: "jaw.003.R", head: [-0.1110, -1.7198, 0.3129], tail: [-0.1260, -1.8159, 0.3326], roll: -1.2807, use_connect: true, parent: Some("jaw.002.R"), rigify_type: "", rotation_mode: "QUATERNION", collections: &["Face"],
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
        assert_eq!(COLLECTIONS.len(), 12);
        assert_eq!(BONES.len(), 35);
        assert_eq!(METARIG.rig_component_roots().count(), 18);
        assert_eq!(BONES.iter().map(|b| b.params.len()).sum::<usize>(), 11);
        assert_eq!(
            BONES.iter().map(|b| b.collection_refs.len()).sum::<usize>(),
            14
        );
    }

    #[test]
    fn structure_validates() {
        assert_eq!(METARIG.validate(), Ok(()));
        let roots: Vec<&str> = METARIG.roots().map(|b| b.name).collect();
        assert_eq!(roots, vec!["spine.003"]);
    }

    #[test]
    fn creation_order_endpoints() {
        assert_eq!(BONES.first().map(|b| b.name), Some("spine.003"));
        assert_eq!(METARIG.final_active_bone().map(|b| b.name), Some("jaw.003.R"));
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
