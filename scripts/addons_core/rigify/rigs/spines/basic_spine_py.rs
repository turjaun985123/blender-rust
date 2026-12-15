//! Basic spine: hips/chest end controls, FK chain, pivot position, tweak chain split.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/spines/basic_spine.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/spines/basic_spine.py";
pub const ORIGINAL_LINES: u32 = 387;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["BaseSpineRig"]),
    ("SplitChainBones", &["TypedBoneDict"]),
    ("CtrlBones", &["BaseSpineRig.CtrlBones"]),
    ("MchBones", &["BaseSpineRig.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "initialize", "get_master_control_pos", "make_end_control_bones",
    "make_hips_control_bone", "make_chest_control_bone", "parent_end_control_bones", "make_end_control_widgets",
    "make_end_control_widget", "make_control_chain", "make_control_bone", "parent_control_chain",
    "configure_control_chain", "make_control_widgets", "make_control_widget", "make_mch_control_bones",
    "make_mch_pivot_bone", "make_mch_widget_bone", "parent_mch_control_bones", "rig_mch_control_bones",
    "make_mch_chain", "make_mch_bone", "parent_mch_chain", "rig_mch_chain",
    "rig_mch_bone", "parent_tweak_chain", "add_parameters", "parameters_ui",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "pivot_pos", kind: "IntProperty", detail: "name='pivot_position', default=2, min=0, description='Position of the torso control and pivot point'" },
    ParamSpec { name: "make_fk_controls", kind: "BoolProperty", detail: "name='FK Controls', default=True, description='Generate an FK control chain'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }

/// One bone of the upstream `create_sample` metarig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleBone { pub name: &'static str, pub head: [f64; 3], pub tail: [f64; 3], pub roll: f64, pub connect: bool, pub parent: Option<&'static str> }
pub const SAMPLE_BONES: &[SampleBone] = &[
    SampleBone { name: "spine", head: [0.0000, 0.0552, 1.0099], tail: [0.0000, 0.0172, 1.1573], roll: 0.0000, connect: false, parent: None },
    SampleBone { name: "spine.001", head: [0.0000, 0.0172, 1.1573], tail: [0.0000, 0.0004, 1.2929], roll: 0.0000, connect: true, parent: Some("spine") },
    SampleBone { name: "spine.002", head: [0.0000, 0.0004, 1.2929], tail: [0.0000, 0.0059, 1.4657], roll: 0.0000, connect: true, parent: Some("spine.001") },
    SampleBone { name: "spine.003", head: [0.0000, 0.0059, 1.4657], tail: [0.0000, 0.0114, 1.6582], roll: 0.0000, connect: true, parent: Some("spine.002") },
];
pub const SAMPLE_RIG_TYPE: &str = "spines.basic_spine";
pub fn sample_bone(name: &str) -> Option<&'static SampleBone> { SAMPLE_BONES.iter().find(|b| b.name == name) }
pub fn sample_length(b: &SampleBone) -> f64 { let d=[b.tail[0]-b.head[0],b.tail[1]-b.head[1],b.tail[2]-b.head[2]]; (d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt() }


pub const RIG_TYPE: &str = "spines.basic_spine";
#[derive(Clone, Copy, Debug)] pub struct SpineParams { pub pivot_pos: usize, pub make_fk_controls: bool }
impl Default for SpineParams{fn default()->Self{Self{pivot_pos:2,make_fk_controls:true}}}
impl SpineParams{
    pub fn validate(&self,orgs:usize)->Result<(),String>{
        if orgs<2{return Err("spine needs at least 2 org bones".into());}
        if self.pivot_pos>=orgs{return Err(format!("pivot_pos {} outside chain of {orgs}",self.pivot_pos));}
        Ok(()) }
    /// Chain split at the pivot: (below, above) org index ranges.
    pub fn split(&self,orgs:usize)->((usize,usize),(usize,usize)){
        ((0,self.pivot_pos.min(orgs)),(self.pivot_pos.min(orgs),orgs)) }
}
/// Master control sits at the pivot bone head.
pub fn master_control_pos(heads:&[[f64;3]],pivot_pos:usize)->Option<[f64;3]>{
    heads.get(pivot_pos).copied().or_else(||heads.last().copied()) }
pub fn hips_control(org:&str)->String{format!("{}_hips",strip(org))}
pub fn chest_control(org:&str)->String{format!("{}_chest",strip(org))}
pub fn fk_control(org:&str)->String{format!("{}_fk",strip(org))}
pub fn strip(org:&str)->&str{org.strip_prefix("ORG-").unwrap_or(org)}
/// End-control widget size scales with the end bone length.
pub fn end_widget_size(bone_length:f64,is_chest:bool)->f64{
    bone_length*if is_chest{1.5}else{1.0} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn spine(){let p=SpineParams::default(); assert_eq!(p.split(4),((0,2),(2,4)));
        assert_eq!(hips_control("ORG-spine"),"spine_hips"); assert!(p.validate(1).is_err());}}

