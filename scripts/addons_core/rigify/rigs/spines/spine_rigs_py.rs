//! Spine rig bases: BaseSpineRig master/pivot/parent-switch and BaseHeadTailRig follow/rotation bones.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/spines/spine_rigs.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/spines/spine_rigs.py";
pub const ORIGINAL_LINES: u32 = 322;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("BaseSpineRig", &["TweakChainRig"]),
    ("BaseHeadTailRig", &["ConnectingChainRig"]),
    ("CtrlBones", &["TweakChainRig.CtrlBones"]),
    ("MchBones", &["TweakChainRig.MchBones"]),
    ("RotationBone", &["NamedTuple"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "initialize", "make_master_control", "get_master_control_pos", "make_master_control_bone",
    "build_master_pivot", "get_master_control_output", "build_parent_switch", "register_parent_bones",
    "parent_master_control", "configure_master_control", "make_master_control_widget", "parent_org_chain",
    "rig_org_bone", "configure_tweak_chain", "rig_deform_chain", "rig_deform_bone",
    "configure_bbone_chain", "add_parameters", "parameters_ui", "get_parent_master",
    "get_parent_master_panel", "make_mch_follow_bone", "align_mch_follow_bones", "configure_mch_follow_bones",
    "rig_mch_follow_bones", "rig_mch_rotation_bone",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "make_custom_pivot", kind: "BoolProperty", detail: "name='Custom Pivot Control', default=False, description='Create a rotation pivot control that can be repositioned arbitrarily'" },
    ParamSpec { name: "spine_bbones", kind: "IntProperty", detail: "name='B-Bone Segments', default=8, min=1, max=32, description='Number of B-Bone segments'" },
    ParamSpec { name: "spine_bbones", kind: "IntProperty", detail: "name='B-Bone Segments', default=8, min=1, max=32, description='Number of B-Bone segments'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


pub const DEFAULT_BBONES: usize = 8;
#[derive(Clone, Copy, Debug)] pub struct SpineBaseParams { pub custom_pivot: bool, pub bbones: usize }
impl Default for SpineBaseParams{fn default()->Self{Self{custom_pivot:false,bbones:DEFAULT_BBONES}}}
impl SpineBaseParams{pub fn validate(&self)->Result<(),String>{
    if !(1..=32).contains(&self.bbones){return Err("B-Bone Segments must be 1..=32".into());} Ok(())}}
/// B-Bone easing defaults for spine deform bones.
pub fn bbone_easing()->(f64,f64){(0.0,0.0)}
#[derive(Clone, Debug, PartialEq)]
pub struct RotationBone { pub name: String, pub axis: char, pub influence: f64 }
/// Rotation bones split a master rotation across chain joints.
pub fn rotation_bones(orgs:&[String],axis:char)->Vec<RotationBone>{
    let n=orgs.len().max(1);
    orgs.iter().map(|o|RotationBone{name:format!("MCH-{}_rotation",
        o.strip_prefix("ORG-").unwrap_or(o)),axis,influence:1.0/n as f64}).collect() }
/// Parent-switch candidates: rig parent first, then named alternatives.
pub fn parent_switch_candidates(rig_parent:Option<&str>,alternatives:&[String])->Vec<String>{
    let mut v:Vec<String>=rig_parent.map(|s|s.to_string()).into_iter().collect();
    for a in alternatives{if !v.contains(a){v.push(a.clone());}} v }
pub fn master_output(custom_pivot:bool)->&'static str{if custom_pivot{"pivot"}else{"master"}}
/// Follow bone alignment target: parent master when present.
pub fn follow_target(parent_master:Option<&str>,rig_parent:Option<&str>)->Option<String>{
    parent_master.or(rig_parent).map(|s|s.to_string()) }
#[cfg(test)] mod tests{use super::*;
    #[test] fn base(){assert_eq!(rotation_bones(&["neck".into(),"head".into()],'x')[0].influence,0.5);
        assert_eq!(parent_switch_candidates(Some("root"),&["root".into(),"hips".into()]).len(),2);}}

