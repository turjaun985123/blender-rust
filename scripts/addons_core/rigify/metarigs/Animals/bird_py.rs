//! Rigify "Bird" metarig definition, converted from the upstream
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
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/metarigs/Animals/bird.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1397;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy armature/edit-bone/pose-bone creation omitted (full metarig tables, validation and create plan only)";

/// Every pose bone in the upstream script gets all locks cleared and
/// quaternion rotation mode.
pub const LOCK_LOCATION: [bool; 3] = [false, false, false];
pub const LOCK_ROTATION: [bool; 3] = [false, false, false];
pub const LOCK_ROTATION_W: bool = false;
pub const LOCK_SCALE: [bool; 3] = [false, false, false];
pub const ROTATION_MODE: &str = "QUATERNION";
/// `bbone_x`/`bbone_z` fraction of bone length in the final pass.
pub const BBONE_SIZE_FRACTION: f32 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorSet {
    pub name: &'static str,
    pub active: [f32; 3],
    pub normal: [f32; 3],
    pub select: [f32; 3],
    pub standard_colors_lock: bool,
}

/// All rigify color sets in creation order.
pub const COLOR_SETS: &[ColorSet] = &[
    ColorSet { name: "Root", active: [0.549, 1.0, 1.0], normal: [0.4353, 0.1843, 0.4157], select: [0.3137, 0.7843, 1.0], standard_colors_lock: true },
    ColorSet { name: "IK", active: [0.549, 1.0, 1.0], normal: [0.6039, 0.0, 0.0], select: [0.3137, 0.7843, 1.0], standard_colors_lock: true },
    ColorSet { name: "Special", active: [0.549, 1.0, 1.0], normal: [0.9569, 0.7882, 0.0471], select: [0.3137, 0.7843, 1.0], standard_colors_lock: true },
    ColorSet { name: "Tweak", active: [0.549, 1.0, 1.0], normal: [0.0392, 0.2118, 0.5804], select: [0.3137, 0.7843, 1.0], standard_colors_lock: true },
    ColorSet { name: "FK", active: [0.549, 1.0, 1.0], normal: [0.1176, 0.5686, 0.0353], select: [0.3137, 0.7843, 1.0], standard_colors_lock: true },
    ColorSet { name: "Extra", active: [0.549, 1.0, 1.0], normal: [0.9686, 0.251, 0.0941], select: [0.3137, 0.7843, 1.0], standard_colors_lock: true },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoneCollection {
    pub name: &'static str,
    pub ui_row: i32,
    pub ui_title: &'static str,
    pub sel_set: bool,
    pub color_set_id: i32,
}

/// All bone collections in creation order (existing collections are
/// removed first upstream).
pub const BONE_COLLECTIONS: &[BoneCollection] = &[
    BoneCollection { name: "Face", ui_row: 1, ui_title: "", sel_set: false, color_set_id: 6 },
    BoneCollection { name: "Face (Tweak)", ui_row: 2, ui_title: "(Tweak)", sel_set: false, color_set_id: 4 },
    BoneCollection { name: "Spine", ui_row: 4, ui_title: "", sel_set: false, color_set_id: 3 },
    BoneCollection { name: "Spine (Tweak)", ui_row: 5, ui_title: "(Tweak)", sel_set: false, color_set_id: 4 },
    BoneCollection { name: "Wing.L", ui_row: 7, ui_title: "", sel_set: false, color_set_id: 5 },
    BoneCollection { name: "Wing.L (Tweak)", ui_row: 8, ui_title: "(Tweak)", sel_set: false, color_set_id: 4 },
    BoneCollection { name: "Wing.R", ui_row: 7, ui_title: "", sel_set: false, color_set_id: 5 },
    BoneCollection { name: "Wing.R (Tweak)", ui_row: 8, ui_title: "(Tweak)", sel_set: false, color_set_id: 4 },
    BoneCollection { name: "Leg.L (IK)", ui_row: 11, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Leg.L (FK)", ui_row: 12, ui_title: "(FK)", sel_set: false, color_set_id: 5 },
    BoneCollection { name: "Leg.L (Tweak)", ui_row: 13, ui_title: "(Tweak)", sel_set: false, color_set_id: 4 },
    BoneCollection { name: "Leg.R (IK)", ui_row: 11, ui_title: "", sel_set: false, color_set_id: 2 },
    BoneCollection { name: "Leg.R (FK)", ui_row: 12, ui_title: "(FK)", sel_set: false, color_set_id: 5 },
    BoneCollection { name: "Leg.R (Tweak)", ui_row: 13, ui_title: "(Tweak)", sel_set: false, color_set_id: 4 },
    BoneCollection { name: "Claws", ui_row: 14, ui_title: "", sel_set: false, color_set_id: 6 },
    BoneCollection { name: "Claws (Tweak)", ui_row: 15, ui_title: "(Tweak)", sel_set: false, color_set_id: 4 },
    BoneCollection { name: "Feathers", ui_row: 9, ui_title: "", sel_set: false, color_set_id: 6 },
    BoneCollection { name: "Root", ui_row: 18, ui_title: "", sel_set: false, color_set_id: 1 },
];

/// A rigify parameter value assigned inside a try/except upstream
/// (missing parameters are silently skipped there).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParamValue {
    Bool(bool),
    Number(f32),
    Str(&'static str),
    Bool3([bool; 3]),
    Number3([f32; 3]),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bone {
    pub name: &'static str,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub use_connect: bool,
    pub parent: Option<&'static str>,
    pub rigify_type: &'static str,
    pub collections: &'static [&'static str],
    pub params: &'static [(&'static str, ParamValue)],
    /// (parameter attribute, collection names) reference assignments;
    /// upstream only applies them when the `<attr>_coll_refs` list
    /// exists on the parameters.
    pub collection_refs: &'static [(&'static str, &'static [&'static str])],
}

/// All bones in creation order, with pose-bone data merged in.
pub const BONES: &[Bone] = &[
    Bone { name: "spine.003", head: [-0.0, 0.0451, 0.0845], tail: [-0.0, 0.0192, 0.0888], roll: 0.0, use_connect: false, parent: None, rigify_type: "spines.basic_spine", collections: &["Spine"], params: &[("pivot_pos", ParamValue::Number(1.0))], collection_refs: &[("tweak", &["Spine (Tweak)"]), ("fk", &["Spine (Tweak)"])] },
    Bone { name: "spine.002", head: [-0.0, 0.0451, 0.0845], tail: [-0.0, 0.0757, 0.088], roll: 0.0, use_connect: false, parent: Some("spine.003"), rigify_type: "spines.basic_tail", collections: &["Spine"], params: &[("copy_rotation_axes", ParamValue::Bool3([true, false, true])), ("connect_chain", ParamValue::Bool(true))], collection_refs: &[("tweak", &["Spine (Tweak)"])] },
    Bone { name: "spine.004", head: [-0.0, 0.0192, 0.0888], tail: [-0.0, -0.0106, 0.0979], roll: 0.0, use_connect: true, parent: Some("spine.003"), rigify_type: "", collections: &["Spine"], params: &[], collection_refs: &[] },
    Bone { name: "spine.001", head: [-0.0, 0.0757, 0.088], tail: [-0.0, 0.1039, 0.0907], roll: 0.0, use_connect: true, parent: Some("spine.002"), rigify_type: "", collections: &["Spine"], params: &[], collection_refs: &[] },
    Bone { name: "spine.005", head: [-0.0, -0.0106, 0.0979], tail: [-0.0, -0.0298, 0.1158], roll: 0.0, use_connect: true, parent: Some("spine.004"), rigify_type: "", collections: &["Spine"], params: &[], collection_refs: &[] },
    Bone { name: "pelvis.L", head: [-0.0, 0.0192, 0.0888], tail: [0.025, 0.007, 0.0782], roll: -0.0369, use_connect: false, parent: Some("spine.004"), rigify_type: "basic.super_copy", collections: &["Spine"], params: &[("make_widget", ParamValue::Bool(false)), ("make_control", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "pelvis.R", head: [0.0, 0.0192, 0.0888], tail: [-0.025, 0.007, 0.0782], roll: 0.0369, use_connect: false, parent: Some("spine.004"), rigify_type: "basic.super_copy", collections: &["Spine"], params: &[("make_control", ParamValue::Bool(false)), ("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "thigh.L", head: [0.0149, 0.0063, 0.0739], tail: [0.0149, 0.0143, 0.0391], roll: 0.0, use_connect: false, parent: Some("spine.004"), rigify_type: "limbs.paw", collections: &["Leg.L (IK)"], params: &[("limb_type", ParamValue::Str("paw")), ("ik_local_location", ParamValue::Bool(false))], collection_refs: &[("tweak", &["Leg.L (Tweak)"]), ("fk", &["Leg.L (FK)"])] },
    Bone { name: "thigh.R", head: [-0.0149, 0.0063, 0.0739], tail: [-0.0149, 0.0143, 0.0391], roll: -0.0, use_connect: false, parent: Some("spine.004"), rigify_type: "limbs.paw", collections: &["Leg.R (IK)"], params: &[("limb_type", ParamValue::Str("paw")), ("ik_local_location", ParamValue::Bool(false))], collection_refs: &[("tweak", &["Leg.R (Tweak)"]), ("fk", &["Leg.R (FK)"])] },
    Bone { name: "spine", head: [-0.0, 0.1039, 0.0907], tail: [-0.0, 0.1371, 0.0894], roll: 0.0, use_connect: true, parent: Some("spine.001"), rigify_type: "", collections: &["Spine"], params: &[], collection_refs: &[] },
    Bone { name: "shoulder.L", head: [0.0014, -0.0217, 0.0893], tail: [0.0076, -0.002, 0.1179], roll: 1.3977, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", collections: &["Spine"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "spine.006", head: [-0.0, -0.0298, 0.1158], tail: [-0.0, -0.0417, 0.1348], roll: 0.0, use_connect: true, parent: Some("spine.005"), rigify_type: "", collections: &["Spine"], params: &[], collection_refs: &[] },
    Bone { name: "shoulder.R", head: [-0.0014, -0.0217, 0.0893], tail: [-0.0076, -0.002, 0.1179], roll: -1.3977, use_connect: false, parent: Some("spine.005"), rigify_type: "basic.super_copy", collections: &["Spine"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "shin.L", head: [0.0149, 0.0143, 0.0391], tail: [0.0149, 0.0015, 0.0074], roll: 0.0, use_connect: true, parent: Some("thigh.L"), rigify_type: "", collections: &["Leg.L (IK)"], params: &[], collection_refs: &[] },
    Bone { name: "shin.R", head: [-0.0149, 0.0143, 0.0391], tail: [-0.0149, 0.0015, 0.0074], roll: -0.0, use_connect: true, parent: Some("thigh.R"), rigify_type: "", collections: &["Leg.R (IK)"], params: &[], collection_refs: &[] },
    Bone { name: "t_feather.L", head: [0.0112, 0.1017, 0.0907], tail: [0.0167, 0.1345, 0.0894], roll: 0.0032, use_connect: false, parent: Some("spine"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "t_feather.R", head: [-0.0112, 0.1017, 0.0907], tail: [-0.0167, 0.1345, 0.0894], roll: -0.0032, use_connect: false, parent: Some("spine"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "Wing.L", head: [0.0089, 0.0141, 0.1157], tail: [0.0485, 0.0107, 0.1163], roll: 2.8221, use_connect: false, parent: Some("shoulder.L"), rigify_type: "limbs.simple_tentacle", collections: &["Wing.L"], params: &[("copy_rotation_axes", ParamValue::Bool3([false, false, false]))], collection_refs: &[("tweak", &["Wing.L (Tweak)"])] },
    Bone { name: "neck.001", head: [-0.0, -0.0417, 0.1348], tail: [-0.0, -0.0458, 0.1429], roll: 0.0001, use_connect: false, parent: Some("spine.006"), rigify_type: "spines.super_head", collections: &["Spine"], params: &[("connect_chain", ParamValue::Bool(true))], collection_refs: &[("tweak", &["Spine (Tweak)"])] },
    Bone { name: "Wing.R", head: [-0.0089, 0.0141, 0.1157], tail: [-0.0485, 0.0107, 0.1163], roll: -2.8221, use_connect: false, parent: Some("shoulder.R"), rigify_type: "limbs.simple_tentacle", collections: &["Wing.R"], params: &[("copy_rotation_axes", ParamValue::Bool3([false, false, false]))], collection_refs: &[("tweak", &["Wing.R (Tweak)"])] },
    Bone { name: "foot.L", head: [0.0149, 0.0015, 0.0074], tail: [0.0149, -0.0033, 0.0045], roll: 0.0, use_connect: true, parent: Some("shin.L"), rigify_type: "", collections: &["Leg.L (IK)"], params: &[], collection_refs: &[] },
    Bone { name: "foot.R", head: [-0.0149, 0.0015, 0.0074], tail: [-0.0149, -0.0033, 0.0045], roll: -0.0, use_connect: true, parent: Some("shin.R"), rigify_type: "", collections: &["Leg.R (IK)"], params: &[], collection_refs: &[] },
    Bone { name: "Wing.001.L", head: [0.0485, 0.0107, 0.1163], tail: [0.0919, 0.0021, 0.1191], roll: 2.7596, use_connect: true, parent: Some("Wing.L"), rigify_type: "", collections: &["Wing.L"], params: &[], collection_refs: &[] },
    Bone { name: "w_feather.004.L", head: [0.0382, 0.0253, 0.1081], tail: [0.0553, 0.0878, 0.0901], roll: 3.0872, use_connect: false, parent: Some("Wing.L"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "neck.002", head: [-0.0, -0.0458, 0.1429], tail: [-0.0, -0.0483, 0.1498], roll: 0.0001, use_connect: true, parent: Some("neck.001"), rigify_type: "", collections: &["Spine"], params: &[], collection_refs: &[] },
    Bone { name: "Wing.001.R", head: [-0.0485, 0.0107, 0.1163], tail: [-0.0919, 0.0021, 0.1191], roll: -2.7596, use_connect: true, parent: Some("Wing.R"), rigify_type: "", collections: &["Wing.R"], params: &[], collection_refs: &[] },
    Bone { name: "w_feather.004.R", head: [-0.0382, 0.0253, 0.1081], tail: [-0.0553, 0.0878, 0.0901], roll: -3.0872, use_connect: false, parent: Some("Wing.R"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "toe.L", head: [0.0149, -0.0033, 0.0045], tail: [0.0149, -0.0404, 0.0006], roll: 3.1416, use_connect: true, parent: Some("foot.L"), rigify_type: "", collections: &["Leg.L (IK)"], params: &[], collection_refs: &[] },
    Bone { name: "toe.R", head: [-0.0149, -0.0033, 0.0045], tail: [-0.0149, -0.0404, 0.0006], roll: -3.1416, use_connect: true, parent: Some("foot.R"), rigify_type: "", collections: &["Leg.R (IK)"], params: &[], collection_refs: &[] },
    Bone { name: "Wing.002.L", head: [0.0919, 0.0021, 0.1191], tail: [0.2128, 0.0178, 0.1159], roll: 2.8565, use_connect: true, parent: Some("Wing.001.L"), rigify_type: "", collections: &["Wing.L"], params: &[], collection_refs: &[] },
    Bone { name: "w_feather.003.L", head: [0.0754, 0.0212, 0.1122], tail: [0.1342, 0.083, 0.0901], roll: 3.0993, use_connect: false, parent: Some("Wing.001.L"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "head", head: [-0.0, -0.0483, 0.1498], tail: [-0.0, -0.1026, 0.1815], roll: 0.0, use_connect: true, parent: Some("neck.002"), rigify_type: "", collections: &["Spine"], params: &[], collection_refs: &[] },
    Bone { name: "Wing.002.R", head: [-0.0919, 0.0021, 0.1191], tail: [-0.2128, 0.0178, 0.1159], roll: -2.8565, use_connect: true, parent: Some("Wing.001.R"), rigify_type: "", collections: &["Wing.R"], params: &[], collection_refs: &[] },
    Bone { name: "w_feather.003.R", head: [-0.0754, 0.0212, 0.1122], tail: [-0.1342, 0.083, 0.0901], roll: -3.0993, use_connect: false, parent: Some("Wing.001.R"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "toes_parent.L", head: [0.0149, -0.0033, 0.0045], tail: [0.0149, -0.0096, 0.0037], roll: 3.1416, use_connect: false, parent: Some("toe.L"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_thumb.001.L", head: [0.0136, 0.0051, 0.0022], tail: [0.0131, 0.0142, 0.0026], roll: 3.1406, use_connect: false, parent: Some("toe.L"), rigify_type: "limbs.simple_tentacle", collections: &["Claws"], params: &[], collection_refs: &[("tweak", &["Claws (Tweak)"])] },
    Bone { name: "toes_parent.R", head: [-0.0149, -0.0033, 0.0045], tail: [-0.0149, -0.0096, 0.0037], roll: -3.1416, use_connect: false, parent: Some("toe.R"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_thumb.001.R", head: [-0.0136, 0.0051, 0.0022], tail: [-0.0131, 0.0142, 0.0026], roll: -3.1406, use_connect: false, parent: Some("toe.R"), rigify_type: "limbs.simple_tentacle", collections: &["Claws"], params: &[], collection_refs: &[("tweak", &["Claws (Tweak)"])] },
    Bone { name: "w_feather.001.L", head: [0.1595, -0.0062, 0.1163], tail: [0.2489, -0.0055, 0.1224], roll: 2.929, use_connect: false, parent: Some("Wing.002.L"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "w_feather.002.L", head: [0.1218, 0.0331, 0.1099], tail: [0.1812, 0.0495, 0.1068], roll: 2.877, use_connect: false, parent: Some("Wing.002.L"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "beak.001.T", head: [-0.0, -0.0703, 0.158], tail: [-0.0, -0.0927, 0.1597], roll: 0.0001, use_connect: false, parent: Some("head"), rigify_type: "limbs.simple_tentacle", collections: &["Face"], params: &[], collection_refs: &[("tweak", &["Face (Tweak)"])] },
    Bone { name: "beak_001.B", head: [-0.0, -0.0703, 0.1556], tail: [-0.0, -0.0914, 0.1555], roll: 0.0001, use_connect: false, parent: Some("head"), rigify_type: "limbs.simple_tentacle", collections: &["Face"], params: &[], collection_refs: &[("tweak", &["Face (Tweak)"])] },
    Bone { name: "eye.L", head: [0.0055, -0.0647, 0.1615], tail: [0.0198, -0.0675, 0.1615], roll: 0.0, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", collections: &["Face"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "eye.R", head: [-0.0055, -0.0647, 0.1615], tail: [-0.0198, -0.0675, 0.1615], roll: -0.0, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", collections: &["Face"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "n_feather.001.L", head: [0.0098, -0.039, 0.1566], tail: [0.0131, -0.0247, 0.143], roll: -0.038, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "n_feather.001.R", head: [-0.0098, -0.039, 0.1566], tail: [-0.0131, -0.0247, 0.143], roll: 0.038, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "skull.006.L", head: [0.0033, -0.0587, 0.1538], tail: [0.0162, -0.0666, 0.1509], roll: 1.6532, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", collections: &["Face"], params: &[("make_widget", ParamValue::Bool(false)), ("make_control", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "skull.006.R", head: [-0.0033, -0.0587, 0.1538], tail: [-0.0162, -0.0666, 0.1509], roll: -1.6532, use_connect: false, parent: Some("head"), rigify_type: "basic.super_copy", collections: &["Face"], params: &[("make_widget", ParamValue::Bool(false)), ("make_control", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "w_feather.001.R", head: [-0.1595, -0.0062, 0.1163], tail: [-0.2489, -0.0055, 0.1224], roll: -2.929, use_connect: false, parent: Some("Wing.002.R"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "w_feather.002.R", head: [-0.1218, 0.0331, 0.1099], tail: [-0.1812, 0.0495, 0.1068], roll: -2.877, use_connect: false, parent: Some("Wing.002.R"), rigify_type: "basic.super_copy", collections: &["Feathers"], params: &[("make_widget", ParamValue::Bool(false))], collection_refs: &[] },
    Bone { name: "t_ring.001.L", head: [0.0183, -0.0026, 0.0034], tail: [0.0216, -0.0129, 0.0038], roll: 6.034, use_connect: false, parent: Some("toes_parent.L"), rigify_type: "limbs.simple_tentacle", collections: &["Claws"], params: &[], collection_refs: &[("tweak", &["Claws (Tweak)"])] },
    Bone { name: "t_index.001.L", head: [0.0122, -0.0026, 0.0034], tail: [0.0093, -0.013, 0.0038], roll: 6.5631, use_connect: false, parent: Some("toes_parent.L"), rigify_type: "limbs.simple_tentacle", collections: &["Claws"], params: &[], collection_refs: &[("tweak", &["Claws (Tweak)"])] },
    Bone { name: "t_middle.001.L", head: [0.0149, -0.005, 0.0034], tail: [0.0149, -0.0207, 0.004], roll: 3.1416, use_connect: false, parent: Some("toes_parent.L"), rigify_type: "limbs.simple_tentacle", collections: &["Claws"], params: &[], collection_refs: &[("tweak", &["Claws (Tweak)"])] },
    Bone { name: "t_thumb.002.L", head: [0.0131, 0.0142, 0.0026], tail: [0.0126, 0.0241, 0.0003], roll: 3.1472, use_connect: true, parent: Some("t_thumb.001.L"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_ring.001.R", head: [-0.0183, -0.0026, 0.0034], tail: [-0.0216, -0.0129, 0.0038], roll: -6.034, use_connect: false, parent: Some("toes_parent.R"), rigify_type: "limbs.simple_tentacle", collections: &["Claws"], params: &[], collection_refs: &[("tweak", &["Claws (Tweak)"])] },
    Bone { name: "t_index.001.R", head: [-0.0122, -0.0026, 0.0034], tail: [-0.0093, -0.013, 0.0038], roll: -6.5631, use_connect: false, parent: Some("toes_parent.R"), rigify_type: "limbs.simple_tentacle", collections: &["Claws"], params: &[], collection_refs: &[("tweak", &["Claws (Tweak)"])] },
    Bone { name: "t_middle.001.R", head: [-0.0149, -0.005, 0.0034], tail: [-0.0149, -0.0207, 0.004], roll: -3.1416, use_connect: false, parent: Some("toes_parent.R"), rigify_type: "limbs.simple_tentacle", collections: &["Claws"], params: &[], collection_refs: &[("tweak", &["Claws (Tweak)"])] },
    Bone { name: "t_thumb.002.R", head: [-0.0131, 0.0142, 0.0026], tail: [-0.0126, 0.0241, 0.0003], roll: -3.1472, use_connect: true, parent: Some("t_thumb.001.R"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "beak.002.T", head: [-0.0, -0.0927, 0.1597], tail: [-0.0, -0.1131, 0.1533], roll: 0.0001, use_connect: true, parent: Some("beak.001.T"), rigify_type: "", collections: &["Face"], params: &[], collection_refs: &[] },
    Bone { name: "beak.002.B", head: [-0.0, -0.0914, 0.1555], tail: [-0.0, -0.1084, 0.1519], roll: 0.0001, use_connect: true, parent: Some("beak_001.B"), rigify_type: "", collections: &["Face"], params: &[], collection_refs: &[] },
    Bone { name: "tongue.001.L", head: [-0.0, -0.0792, 0.1536], tail: [-0.0, -0.084, 0.1555], roll: 0.0001, use_connect: false, parent: Some("beak_001.B"), rigify_type: "limbs.simple_tentacle", collections: &["Face"], params: &[], collection_refs: &[("tweak", &["Face (Tweak)"])] },
    Bone { name: "t_ring.002.L", head: [0.0216, -0.0129, 0.0038], tail: [0.0237, -0.0195, 0.0032], roll: 0.5806, use_connect: true, parent: Some("t_ring.001.L"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_index.002.L", head: [0.0093, -0.013, 0.0038], tail: [0.0067, -0.0223, 0.0032], roll: -0.4957, use_connect: true, parent: Some("t_index.001.L"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_middle.002.L", head: [0.0149, -0.0207, 0.004], tail: [0.0149, -0.0308, 0.0031], roll: 3.1416, use_connect: true, parent: Some("t_middle.001.L"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_ring.002.R", head: [-0.0216, -0.0129, 0.0038], tail: [-0.0237, -0.0195, 0.0032], roll: -0.5806, use_connect: true, parent: Some("t_ring.001.R"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_index.002.R", head: [-0.0093, -0.013, 0.0038], tail: [-0.0067, -0.0223, 0.0032], roll: 0.4957, use_connect: true, parent: Some("t_index.001.R"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_middle.002.R", head: [-0.0149, -0.0207, 0.004], tail: [-0.0149, -0.0308, 0.0031], roll: -3.1416, use_connect: true, parent: Some("t_middle.001.R"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "tongue.002.L", head: [-0.0, -0.084, 0.1555], tail: [-0.0, -0.0874, 0.1553], roll: 0.0001, use_connect: true, parent: Some("tongue.001.L"), rigify_type: "", collections: &["Face"], params: &[], collection_refs: &[] },
    Bone { name: "t_ring.003.L", head: [0.0237, -0.0195, 0.0032], tail: [0.0261, -0.027, 0.0009], roll: 1.5954, use_connect: true, parent: Some("t_ring.002.L"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_index.003.L", head: [0.0067, -0.0223, 0.0032], tail: [0.0038, -0.0327, 0.0009], roll: 4.8853, use_connect: true, parent: Some("t_index.002.L"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_middle.003.L", head: [0.0149, -0.0308, 0.0031], tail: [0.0149, -0.0421, -0.0003], roll: 3.1416, use_connect: true, parent: Some("t_middle.002.L"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_ring.003.R", head: [-0.0237, -0.0195, 0.0032], tail: [-0.0261, -0.027, 0.0009], roll: -1.5954, use_connect: true, parent: Some("t_ring.002.R"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_index.003.R", head: [-0.0067, -0.0223, 0.0032], tail: [-0.0038, -0.0327, 0.0009], roll: -4.8853, use_connect: true, parent: Some("t_index.002.R"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "t_middle.003.R", head: [-0.0149, -0.0308, 0.0031], tail: [-0.0149, -0.0421, -0.0003], roll: -3.1416, use_connect: true, parent: Some("t_middle.002.R"), rigify_type: "", collections: &["Claws"], params: &[], collection_refs: &[] },
    Bone { name: "tongue.003.L", head: [-0.0, -0.0874, 0.1553], tail: [-0.0, -0.0898, 0.1553], roll: 3.1416, use_connect: true, parent: Some("tongue.002.L"), rigify_type: "", collections: &["Face"], params: &[], collection_refs: &[] },
];

impl Bone {
    pub fn length(&self) -> f32 {
        let d = [self.tail[0] - self.head[0], self.tail[1] - self.head[1],
                 self.tail[2] - self.head[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    }
    pub fn bbone_size(&self) -> f32 { self.length() * BBONE_SIZE_FRACTION }
}

pub fn bone(name: &str) -> Option<&'static Bone> {
    BONES.iter().find(|b| b.name == name)
}

/// Validate table integrity: parents precede children and exist,
/// collection and reference names resolve, names are unique.
pub fn validate() -> Vec<String> {
    let mut errors = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for bone in BONES {
        if seen.contains(&bone.name) {
            errors.push(format!("duplicate bone {}", bone.name));
        }
        if let Some(parent) = bone.parent {
            if !seen.contains(&parent) {
                errors.push(format!("bone {} parent {} not created before it",
                    bone.name, parent));
            }
        }
        for coll in bone.collections {
            if !BONE_COLLECTIONS.iter().any(|c| &c.name == coll) {
                errors.push(format!("bone {} unknown collection {}", bone.name, coll));
            }
        }
        for (_, refs) in bone.collection_refs {
            for coll in *refs {
                if !BONE_COLLECTIONS.iter().any(|c| &c.name == coll) {
                    errors.push(format!("bone {} unknown ref collection {}",
                        bone.name, coll));
                }
            }
        }
        seen.push(bone.name);
    }
    errors
}

/// The `create(obj)` step sequence as a replayable plan. Returns the
/// bone name map upstream returns (name to actual created name,
/// identity unless Blender uniquifies).
pub fn create_plan() -> Vec<String> {
    let mut steps = vec![
        "mode_set(EDIT)".to_string(),
        format!("add {} rigify color sets", COLOR_SETS.len()),
        "remove all existing bone collections".into(),
    ];
    steps.extend(BONE_COLLECTIONS.iter().map(|c|
        format!("add_bone_collection({:?}, ui_row={}, ui_title={:?}, sel_set={}, color_set_id={})",
            c.name, c.ui_row, c.ui_title, c.sel_set, c.color_set_id)));
    steps.extend(BONES.iter().map(|b| format!(
        "edit_bones.new({:?}) head={:?} tail={:?} roll={} use_connect={} parent={:?}",
        b.name, b.head, b.tail, b.roll, b.use_connect, b.parent)));
    steps.push("mode_set(OBJECT) (implicit via pose bone access)".into());
    steps.extend(BONES.iter().map(|b| format!(
        "pose bone {:?}: rigify_type={:?}, locks cleared, rotation {}, collections {:?}, params {:?}, refs {:?}",
        b.name, b.rigify_type, ROTATION_MODE, b.collections, b.params,
        b.collection_refs)));
    steps.push("mode_set(EDIT); deselect all bones".into());
    steps.push("select every bone (head+tail), bbone_x = bbone_z = length * 0.05, make each active in turn".into());
    steps.push("collections.active_index = 0".into());
    steps.push("return bones name map".into());
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_complete_and_valid() {
        assert_eq!(COLOR_SETS.len(), 6);
        assert_eq!(BONE_COLLECTIONS.len(), 18);
        assert_eq!(BONES.len(), 75);
        assert!(validate().is_empty(), "{:?}", validate());
    }
    #[test]
    fn rigify_types_present() {
        let typed = BONES.iter().filter(|b| !b.rigify_type.is_empty()).count();
        assert_eq!(typed, 38);
        assert_eq!(bone("thigh.L").unwrap().rigify_type, "limbs.paw");
        assert_eq!(bone("neck.001").unwrap().rigify_type, "spines.super_head");
    }
}
