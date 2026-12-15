//! Basic tail: master control with copy-rotation automation down a tweak chain.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/spines/basic_tail.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/spines/basic_tail.py";
pub const ORIGINAL_LINES: u32 = 242;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["BaseHeadTailRig"]),
    ("CtrlBones", &["BaseHeadTailRig.CtrlBones"]),
    ("MchBones", &["BaseHeadTailRig.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "initialize", "parent_bones", "make_master_control",
    "parent_master_control", "configure_master_control", "make_master_control_widget", "parent_control_chain",
    "rig_control_chain", "rig_control_bone", "make_control_widget", "make_mch_control_bones",
    "parent_mch_control_bones", "make_tweak_chain", "make_tweak_bone", "configure_deform_chain",
    "add_parameters", "parameters_ui",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "copy_rotation_axes", kind: "BoolVectorProperty", detail: "size=3, description='Automation axes', default=tuple([i == 0 for i in range(0, 3)])" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }

/// One bone of the upstream `create_sample` metarig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleBone { pub name: &'static str, pub head: [f64; 3], pub tail: [f64; 3], pub roll: f64, pub connect: bool, pub parent: Option<&'static str> }
pub const SAMPLE_BONES: &[SampleBone] = &[
    SampleBone { name: "tail", head: [0.0000, 0.0552, 1.0099], tail: [-0.0000, 0.0582, 0.8669], roll: 0.0000, connect: false, parent: None },
    SampleBone { name: "tail.001", head: [-0.0000, 0.0582, 0.8669], tail: [-0.0000, 0.0365, 0.7674], roll: 0.0000, connect: true, parent: Some("tail") },
    SampleBone { name: "tail.002", head: [-0.0000, 0.0365, 0.7674], tail: [-0.0000, 0.0010, 0.6984], roll: 0.0000, connect: true, parent: Some("tail.001") },
];
pub const SAMPLE_RIG_TYPE: &str = "spines.basic_tail";
pub fn sample_bone(name: &str) -> Option<&'static SampleBone> { SAMPLE_BONES.iter().find(|b| b.name == name) }
pub fn sample_length(b: &SampleBone) -> f64 { let d=[b.tail[0]-b.head[0],b.tail[1]-b.head[1],b.tail[2]-b.head[2]]; (d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt() }


pub const RIG_TYPE: &str = "spines.basic_tail";
#[derive(Clone, Copy, Debug)] pub struct TailParams { pub copy_rotation_axes: [bool;3] }
impl Default for TailParams{fn default()->Self{Self{copy_rotation_axes:[true,false,false]}}}
impl TailParams{pub fn copied_axes(&self)->Vec<char>{
    ['x','y','z'].iter().zip(self.copy_rotation_axes).filter(|(_,on)|*on).map(|(c,_)|*c).collect()}}
/// Automation influence decays from base to tip.
pub fn automation_influence(index:usize,count:usize)->f64{
    if count<=1{1.0}else{(1.0-index as f64/count as f64).clamp(0.,1.)} }
pub fn master_control(org:&str)->String{format!("{}_master",org.strip_prefix("ORG-").unwrap_or(org))}
pub fn tweak_bone(org:&str)->String{format!("{}_tweak",org.strip_prefix("ORG-").unwrap_or(org))}
/// Parenting: master to rig parent, controls chained, tweaks to controls.
pub fn parent_plan(controls:&[String])->Vec<(String,Option<String>)>{
    controls.iter().enumerate().map(|(i,c)|(c.clone(),
        if i==0{None}else{Some(controls[i-1].clone())})).collect() }
#[cfg(test)] mod tests{use super::*;
    #[test] fn tail(){assert_eq!(TailParams::default().copied_axes(),vec!['x']);
        assert!(automation_influence(0,4)>automation_influence(3,4));}}

