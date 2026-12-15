//! Super head: neck, neck-bend and head controls with stretch and IK mechanism chains.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/spines/super_head.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/spines/super_head.py";
pub const ORIGINAL_LINES: u32 = 424;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["BaseHeadTailRig"]),
    ("CtrlBones", &["BaseHeadTailRig.CtrlBones"]),
    ("MchBones", &["BaseHeadTailRig.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "initialize", "make_control_chain", "make_neck_control_bone",
    "make_neck_bend_control_bone", "make_head_control_bone", "parent_control_chain", "configure_control_chain",
    "configure_neck_bend_bone", "make_control_widgets", "make_neck_widget", "make_neck_bend_widget",
    "make_head_widget", "make_mch_control_bones", "make_mch_stretch_bone", "parent_mch_control_bones",
    "rig_mch_control_bones", "rig_mch_stretch_bone", "make_mch_ik_chain", "make_mch_ik_bone",
    "parent_mch_ik_chain", "rig_mch_ik_chain", "rig_mch_ik_bone", "make_mch_chain",
    "make_mch_bone", "align_mch_chain", "parent_mch_chain", "rig_mch_chain",
    "rig_mch_bone_long", "rig_mch_bone", "make_tweak_chain", "parent_tweak_chain",
    "generate_neck_tweak_widget", "register_parent_bones", "configure_bbone_chain", "rig_org_chain",
];

/// One bone of the upstream `create_sample` metarig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleBone { pub name: &'static str, pub head: [f64; 3], pub tail: [f64; 3], pub roll: f64, pub connect: bool, pub parent: Option<&'static str> }
pub const SAMPLE_BONES: &[SampleBone] = &[
    SampleBone { name: "neck", head: [0.0000, 0.0114, 1.6582], tail: [0.0000, -0.0130, 1.7197], roll: 0.0000, connect: false, parent: None },
    SampleBone { name: "neck.001", head: [0.0000, -0.0130, 1.7197], tail: [0.0000, -0.0247, 1.7813], roll: 0.0000, connect: true, parent: Some("neck") },
    SampleBone { name: "head", head: [0.0000, -0.0247, 1.7813], tail: [0.0000, -0.0247, 1.9796], roll: 0.0000, connect: true, parent: Some("neck.001") },
];
pub const SAMPLE_RIG_TYPE: &str = "spines.super_head";
pub fn sample_bone(name: &str) -> Option<&'static SampleBone> { SAMPLE_BONES.iter().find(|b| b.name == name) }
pub fn sample_length(b: &SampleBone) -> f64 { let d=[b.tail[0]-b.head[0],b.tail[1]-b.head[1],b.tail[2]-b.head[2]]; (d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt() }


pub const RIG_TYPE: &str = "spines.super_head";
/// Control layout for a neck..head org chain.
#[derive(Clone, Debug, PartialEq)]
pub struct HeadControls { pub neck: String, pub neck_bend: Option<String>, pub head: String }
pub fn head_controls(orgs:&[String])->Result<HeadControls,String>{
    if orgs.len()<2{return Err("super_head needs at least neck and head bones".into());}
    let strip=|s:&str|s.strip_prefix("ORG-").unwrap_or(s).to_string();
    Ok(HeadControls{neck:strip(&orgs[0]),
        neck_bend:if orgs.len()>2{Some(format!("{}_bend",strip(&orgs[1])))}else{None},
        head:strip(orgs.last().unwrap())}) }
/// Head stretch factor from neck length change, clamped.
pub fn stretch_factor(rest:f64,current:f64)->f64{
    if rest<=0.0{1.0}else{(current/rest).clamp(0.5,2.0)} }
/// Long-bone mechanism split: head bone longer than neck uses two mch bones.
pub fn uses_long_mechanism(neck_length:f64,head_length:f64)->bool{head_length>neck_length*1.5}
pub fn ik_chain(orgs:&[String])->Vec<String>{
    orgs.iter().map(|o|format!("MCH-{}_ik",o.strip_prefix("ORG-").unwrap_or(o))).collect() }
/// Tweak parenting: neck tweaks to neck control, head tweak to head control.
pub fn tweak_parent(index:usize,orgs:usize)->&'static str{
    if index+1>=orgs{"head"}else{"neck"} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn head(){let c=head_controls(&["neck".into(),"neck.001".into(),"head".into()]).unwrap();
        assert_eq!(c.neck_bend.as_deref(),Some("neck.001_bend"));
        assert_eq!(stretch_factor(2.,3.),1.5); assert!(uses_long_mechanism(1.,2.));}}

