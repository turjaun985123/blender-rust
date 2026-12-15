//! Super palm: palm master control driving finger-base FK parents, back-rotation mechanism.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/limbs/super_palm.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/limbs/super_palm.py";
pub const ORIGINAL_LINES: u32 = 426;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["BaseRig"]),
    ("CtrlBones", &["BaseRig.CtrlBones"]),
    ("MchBones", &["BaseRig.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "bone_siblings", "make_palm_widget", "create_sample", "find_org_bones",
    "initialize", "parent_bones", "make_master_control", "parent_master_control",
    "configure_master_control", "configure_control_bone", "make_master_control_widgets", "make_control_widget",
    "make_fk_controls", "make_fk_control_bone", "parent_fk_controls", "configure_fk_controls",
    "make_fk_control_widgets", "make_mch_fk_parents", "make_fk_parent_bone", "parent_mch_fk_parents",
    "parent_mch_fk_parent_bone", "rig_mch_fk_parents", "rig_mch_fk_parent_bone", "rig_mch_back_rotation",
    "parent_org_chain", "rig_org_chain", "make_def_chain", "make_deform_bone",
    "parent_deform_chain", "add_parameters", "parameters_ui",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "palm_rotation_axis", kind: "EnumProperty", detail: "items=[('X', 'X', ''), ('Z', 'Z', '')], name='Palm Rotation Axis', default='X'" },
    ParamSpec { name: "palm_both_sides", kind: "BoolProperty", detail: "name='Both Sides', default=False, description='Create controls for both sides of the palm'" },
    ParamSpec { name: "make_extra_control", kind: "BoolProperty", detail: "name='Extra Control', default=False, description='Create an optional control'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }

/// One bone of the upstream `create_sample` metarig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleBone { pub name: &'static str, pub head: [f64; 3], pub tail: [f64; 3], pub roll: f64, pub connect: bool, pub parent: Option<&'static str> }
pub const SAMPLE_BONES: &[SampleBone] = &[
    SampleBone { name: "palm.parent", head: [0.0000, 0.0000, 0.0000], tail: [0.0577, 0.0000, -0.0000], roll: 3.1416, connect: false, parent: None },
    SampleBone { name: "palm.04", head: [0.0577, 0.0315, -0.0000], tail: [0.1627, 0.0315, -0.0000], roll: 3.1416, connect: false, parent: Some("palm.parent") },
    SampleBone { name: "palm.03", head: [0.0577, 0.0105, -0.0000], tail: [0.1627, 0.0105, -0.0000], roll: 3.1416, connect: false, parent: Some("palm.parent") },
    SampleBone { name: "palm.02", head: [0.0577, -0.0105, -0.0000], tail: [0.1627, -0.0105, -0.0000], roll: 3.1416, connect: false, parent: Some("palm.parent") },
    SampleBone { name: "palm.01", head: [0.0577, -0.0315, -0.0000], tail: [0.1627, -0.0315, -0.0000], roll: 3.1416, connect: false, parent: Some("palm.parent") },
];
pub const SAMPLE_RIG_TYPE: &str = "limbs.super_palm";
pub fn sample_bone(name: &str) -> Option<&'static SampleBone> { SAMPLE_BONES.iter().find(|b| b.name == name) }
pub fn sample_length(b: &SampleBone) -> f64 { let d=[b.tail[0]-b.head[0],b.tail[1]-b.head[1],b.tail[2]-b.head[2]]; (d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt() }


pub const RIG_TYPE: &str = "limbs.super_palm";
/// bone_siblings: org bones sharing the palm parent, excluding itself.
pub fn bone_siblings<'a>(bones:&[(&'a str,Option<&'a str>)],name:&str)->Vec<&'a str>{
    let parent=bones.iter().find(|(n,_)|*n==name).and_then(|(_,p)|*p);
    bones.iter().filter(|(n,p)|*n!=name&&*p==parent&&parent.is_some()).map(|(n,_)|*n).collect() }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum PalmAxis { X, Z }
pub fn parse_axis(s:&str)->Result<PalmAxis,String>{match s{"X"|"x"=>Ok(PalmAxis::X),
    "Z"|"z"=>Ok(PalmAxis::Z),o=>Err(format!("unknown palm rotation axis {o}"))}}
/// FK parent influence by distance from the master palm bone index.
pub fn parent_influence(index:usize,count:usize,both_sides:bool)->f64{
    if count<=1{return 1.0;}
    let f=index as f64/(count-1) as f64;
    if both_sides {1.0-(f-0.5).abs()*2.0*0.5} else {1.0-f*0.5} }
/// Back-rotation compensation is the negated, scaled master rotation.
pub fn back_rotation(master_angle:f64,influence:f64)->f64{-master_angle*influence.clamp(0.,1.)}
pub fn fk_control_name(org:&str)->String{
    let base=org.strip_prefix("ORG-").unwrap_or(org); format!("{base}_fk") }
pub fn master_control_name(org:&str)->String{
    let base=org.strip_prefix("ORG-").unwrap_or(org); format!("{base}_master") }
#[cfg(test)] mod tests{use super::*;
    #[test] fn siblings(){let b=[("palm.01",Some("palm.parent")),("palm.02",Some("palm.parent")),("hand",None)];
        assert_eq!(bone_siblings(&b,"palm.01"),vec!["palm.02"]);
        assert_eq!(back_rotation(2.0,0.5),-1.0);}}

