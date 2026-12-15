//! Super finger: master curl control, bend/stretch mechanism chains, optional IK control.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/limbs/super_finger.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/limbs/super_finger.py";
pub const ORIGINAL_LINES: u32 = 700;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["SimpleChainRig"]),
    ("CtrlBones", &["SimpleChainRig.CtrlBones"]),
    ("MchBones", &["SimpleChainRig.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "add_finger_snap_fk_to_ik", "create_sample", "initialize", "prepare_bones",
    "parent_bones", "make_master_control", "configure_master_control", "make_master_control_widget",
    "make_control_chain", "make_control_bone", "make_tip_control_bone", "parent_control_chain",
    "configure_control_chain", "configure_control_bone", "make_control_widget", "make_ik_control",
    "make_ik_control_bone", "build_ik_parent_switch", "parent_ik_control", "configure_ik_control",
    "configure_ik_control_properties", "make_ik_control_widget", "make_mch_bend_chain", "make_mch_bend_bone",
    "parent_mch_bend_chain", "rig_mch_bend_chain", "rig_mch_bend_bone", "make_mch_stretch_chain",
    "make_mch_stretch_bone", "parent_mch_stretch_chain", "rig_mch_stretch_chain", "rig_mch_stretch_bone",
    "rig_org_chain", "rig_org_ik", "configure_master_properties", "rig_deform_bone",
    "add_parameters", "parameters_ui",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "primary_rotation_axis", kind: "EnumProperty", detail: "items=[('automatic', 'Automatic', ''), ('X', 'X manual', ''), ('Y', 'Y manual', ''), ('Z', 'Z manual', ''), ('-X', '-X manual', ''), ('-Y', '-Y manual', ''), ('-Z', '-Z manual', '')], name='Primary Rotation Axis', default='automatic'" },
    ParamSpec { name: "bbones", kind: "IntProperty", detail: "name='B-Bone Segments', default=10, min=1, max=32, description='Number of B-Bone segments'" },
    ParamSpec { name: "make_extra_ik_control", kind: "BoolProperty", detail: "name='Extra IK Control', default=False, description='Create an optional IK control'" },
    ParamSpec { name: "ik_local_location", kind: "BoolProperty", detail: "name='IK Local Location', default=True, description='Specifies the value of the Local Location option for IK controls, which decides if the location channels are aligned to the local control orientation or world'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }

/// One bone of the upstream `create_sample` metarig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleBone { pub name: &'static str, pub head: [f64; 3], pub tail: [f64; 3], pub roll: f64, pub connect: bool, pub parent: Option<&'static str> }
pub const SAMPLE_BONES: &[SampleBone] = &[
    SampleBone { name: "palm.04.L", head: [0.0043, -0.0030, -0.0026], tail: [0.0642, 0.0037, -0.0469], roll: -2.5155, connect: false, parent: None },
    SampleBone { name: "f_pinky.01.L", head: [0.0642, 0.0037, -0.0469], tail: [0.0703, 0.0039, -0.0741], roll: -1.9749, connect: false, parent: Some("palm.04.L") },
    SampleBone { name: "f_pinky.02.L", head: [0.0703, 0.0039, -0.0741], tail: [0.0732, 0.0044, -0.0965], roll: -1.9059, connect: true, parent: Some("f_pinky.01.L") },
    SampleBone { name: "f_pinky.03.L", head: [0.0732, 0.0044, -0.0965], tail: [0.0725, 0.0046, -0.1115], roll: -1.7639, connect: true, parent: Some("f_pinky.02.L") },
];
pub const SAMPLE_RIG_TYPE: &str = "limbs.super_finger";
pub fn sample_bone(name: &str) -> Option<&'static SampleBone> { SAMPLE_BONES.iter().find(|b| b.name == name) }
pub fn sample_length(b: &SampleBone) -> f64 { let d=[b.tail[0]-b.head[0],b.tail[1]-b.head[1],b.tail[2]-b.head[2]]; (d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt() }


pub const RIG_TYPE: &str = "limbs.super_finger";
pub const SNAP_OPERATORS: &[&str] = &["POSE_OT_rigify_finger_fk2ik","POSE_OT_rigify_finger_fk2ik_bake"];
#[derive(Clone, Copy, Debug)]
pub struct FingerParams { pub bbones: usize, pub extra_ik: bool, pub ik_local_location: bool }
impl Default for FingerParams{fn default()->Self{Self{bbones:10,extra_ik:false,ik_local_location:true}}}
impl FingerParams{pub fn validate(&self)->Result<(),String>{
    if !(1..=32).contains(&self.bbones){return Err("B-Bone Segments must be 1..=32".into());} Ok(())}}
/// Curl distribution: master rotation spread over joints, tip gets least.
pub fn curl_weights(joints:usize)->Vec<f64>{
    if joints==0{return vec![];}
    let raw:Vec<f64>=(0..joints).map(|i|1.0/(1.0+i as f64*0.5)).collect();
    let sum: f64=raw.iter().sum(); raw.iter().map(|w|w/sum).collect() }
pub fn curl_angles(master_angle:f64,joints:usize)->Vec<f64>{
    curl_weights(joints).iter().map(|w|master_angle*w*joints as f64).collect() }
/// Bend chain names derived from org finger bones.
pub fn bend_chain(orgs:&[String])->Vec<String>{orgs.iter().map(|o|derived(o,"_bend")).collect()}
pub fn stretch_chain(orgs:&[String])->Vec<String>{orgs.iter().map(|o|derived(o,"_stretch")).collect()}
pub fn derived(org:&str,suffix:&str)->String{
    let base=org.strip_prefix("ORG-").unwrap_or(org);
    match base.rfind('.'){Some(i) if matches!(&base[i..],".L"|".R")=>
        format!("MCH-{}{suffix}{}",&base[..i],&base[i..]),_=>format!("MCH-{base}{suffix}")} }
pub fn tip_control(org:&str)->String{derived(org,"_tip").replacen("MCH-","",1)}
/// IK influence fades in only when the extra IK control exists.
pub fn ik_influence(extra_ik:bool,property:f64)->f64{if extra_ik{property.clamp(0.,1.)}else{0.}}
#[cfg(test)] mod tests{use super::*;
    #[test] fn curl(){let w=curl_weights(3); assert!((w.iter().sum::<f64>()-1.0).abs()<1e-9); assert!(w[0]>w[2]);}
    #[test] fn names(){assert_eq!(bend_chain(&["f_index.01.L".into()])[0],"MCH-f_index.01_bend.L");}}

