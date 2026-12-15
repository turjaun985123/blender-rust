//! Rear paw: paw rig plus a second IK mechanism chain (ik2/ik3) for the hock joint.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/limbs/rear_paw.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/limbs/rear_paw.py";
pub const ORIGINAL_LINES: u32 = 172;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["pawRig"]),
    ("CtrlBones", &["pawRig.CtrlBones"]),
    ("MchBones", &["pawRig.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "get_middle_ik_controls", "get_ik_fk_position_chains", "get_extra_ik_controls",
    "get_ik_pole_parents", "parent_heel_control_bone", "get_ik2_input_bone", "make_ik2_mch_stretch",
    "make_ik2_mch_target_bone", "make_ik2_mch_chain", "make_ik2_mch_bone", "parent_ik2_mch_chain",
    "configure_ik2_mch_chain", "configure_ik2_mch_bone", "rig_ik2_mch_chain", "make_ik3_mch_chain",
    "make_ik3_mch_bone", "parent_ik3_mch_chain", "configure_ik3_mch_chain", "configure_ik3_mch_bone",
    "rig_ik3_mch_chain",
];


pub const RIG_TYPE: &str = "limbs.rear_paw";
pub const BASE_RIG_TYPE: &str = "limbs.paw";
/// Extra mechanism chains layered over the paw rig, in generation order.
pub const IK2_STAGES: &[&str] = &["make_ik2_mch_stretch","make_ik2_mch_target_bone","make_ik2_mch_chain",
    "parent_ik2_mch_chain","configure_ik2_mch_chain","rig_ik2_mch_chain"];
pub const IK3_STAGES: &[&str] = &["make_ik3_mch_chain","parent_ik3_mch_chain",
    "configure_ik3_mch_chain","rig_ik3_mch_chain"];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RearPawBones { pub ik2: Vec<String>, pub ik3: Vec<String>, pub heel: String }
pub fn derived(org:&str,suffix:&str)->String{
    let base=org.strip_prefix("ORG-").unwrap_or(org);
    match base.rfind('.'){Some(i) if matches!(&base[i..],".L"|".R")=>
        format!("MCH-{}{suffix}{}",&base[..i],&base[i..]),_=>format!("MCH-{base}{suffix}")} }
/// Build ik2/ik3 mechanism names for the segmented org bones.
pub fn mechanism_chains(orgs:&[String])->RearPawBones{
    RearPawBones{ ik2:orgs.iter().map(|o|derived(o,"_ik2")).collect(),
        ik3:orgs.iter().map(|o|derived(o,"_ik3")).collect(),
        heel:orgs.last().map(|o|derived(o,"_heel")).unwrap_or_default() } }
/// IK/FK position chains: (fk chain, ik chain) role lists.
pub fn ik_fk_position_chains(org_count:usize)->(Vec<&'static str>,Vec<&'static str>){
    let fk=vec!["fk";org_count.min(4)];
    (fk,vec!["ik_base","ik","heel"]) }
pub fn middle_ik_controls(heel:&str)->Vec<String>{vec![heel.into()]}
pub fn extra_ik_controls(base:&[String],heel:&str)->Vec<String>{let mut v=base.to_vec();v.push(heel.into());v}
/// Stretch factor of the ik2 chain, clamped to a sane mechanism range.
pub fn ik2_stretch(rest_length:f64,current_length:f64)->f64{
    if rest_length<=0.0 {1.0} else {(current_length/rest_length).clamp(0.0,10.0)} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn chains(){let b=mechanism_chains(&["thigh.L".into(),"shin.L".into()]);
        assert_eq!(b.ik2[0],"MCH-thigh_ik2.L"); assert_eq!(ik2_stretch(2.,3.),1.5);}}

