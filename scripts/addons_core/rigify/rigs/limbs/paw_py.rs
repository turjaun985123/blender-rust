//! Paw limb rig: heel/heel2 controls, toe socket, IK control alignment on top of BaseLimbRig.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/limbs/paw.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/limbs/paw.py";
pub const ORIGINAL_LINES: u32 = 360;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["BaseLimbRig"]),
    ("CtrlBones", &["BaseLimbRig.CtrlBones"]),
    ("MchBones", &["BaseLimbRig.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "initialize", "prepare_bones", "align_ik_control_bone",
    "get_middle_ik_controls", "get_extra_ik_controls", "make_ik_control_bone", "make_paw_ik_control_bone",
    "register_switch_parents", "make_ik_ctrl_widget", "make_heel_control_bone", "parent_heel_control_bone",
    "configure_heel_control_bone", "generate_heel_control_widget", "make_heel2_control_bone", "parent_heel2_control_bone",
    "configure_heel2_control_bone", "generate_heel2_control_widget", "make_fk_control_widget", "make_toe_socket_bone",
    "parent_toe_socket_bone", "parent_fk_parent_bone", "rig_fk_parent_bone", "get_ik_input_bone",
    "parent_ik_mch_chain", "get_ik_output_chain", "make_ik_heel2_bone", "parent_ik_heel2_bone",
    "rig_ik_heel2_bone", "rig_deform_bone", "parameters_ui",
];

/// One bone of the upstream `create_sample` metarig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleBone { pub name: &'static str, pub head: [f64; 3], pub tail: [f64; 3], pub roll: f64, pub connect: bool, pub parent: Option<&'static str> }
pub const SAMPLE_BONES: &[SampleBone] = &[
    SampleBone { name: "thigh.L", head: [0.0000, 0.0017, 0.7379], tail: [0.0000, -0.0690, 0.4731], roll: 0.0000, connect: false, parent: None },
    SampleBone { name: "shin.L", head: [0.0000, -0.0690, 0.4731], tail: [0.0000, 0.1364, 0.2473], roll: 0.0000, connect: true, parent: Some("thigh.L") },
    SampleBone { name: "foot.L", head: [0.0000, 0.1364, 0.2473], tail: [0.0000, 0.0736, 0.0411], roll: -0.0002, connect: true, parent: Some("shin.L") },
    SampleBone { name: "toe.L", head: [0.0000, 0.0736, 0.0411], tail: [0.0000, -0.0594, 0.0000], roll: -3.1416, connect: true, parent: Some("foot.L") },
];
pub const SAMPLE_RIG_TYPE: &str = "limbs.paw";
pub fn sample_bone(name: &str) -> Option<&'static SampleBone> { SAMPLE_BONES.iter().find(|b| b.name == name) }
pub fn sample_length(b: &SampleBone) -> f64 { let d=[b.tail[0]-b.head[0],b.tail[1]-b.head[1],b.tail[2]-b.head[2]]; (d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt() }


pub const SEGMENTED_ORGS: usize = 3;
pub const MIN_VALID_ORGS: usize = 4;
pub const MAX_VALID_ORGS: usize = 5;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PawConfig { pub use_heel2: bool, pub toe_bone_index: usize,
    pub fk_name_suffix_cutoff: usize, pub fk_ik_layer_cutoff: usize }
impl PawConfig {
    pub fn from_org_count(n:usize)->Result<Self,String>{
        if !(MIN_VALID_ORGS..=MAX_VALID_ORGS).contains(&n){
            return Err(format!("paw needs {MIN_VALID_ORGS}..={MAX_VALID_ORGS} org bones, got {n}"));}
        Ok(if n>4 {Self{use_heel2:true,toe_bone_index:4,fk_name_suffix_cutoff:3,fk_ik_layer_cutoff:4}}
           else {Self{use_heel2:false,toe_bone_index:3,fk_name_suffix_cutoff:2,fk_ik_layer_cutoff:3}}) }
    pub fn middle_ik_controls(&self,heel:&str)->Vec<String>{
        if self.use_heel2 {vec![heel.into()]} else {vec![]} }
    pub fn extra_ik_controls(&self,base:&[String],heel:&str,heel2:&str)->Vec<String>{
        let mut v=base.to_vec(); v.push(if self.use_heel2{heel2}else{heel}.into()); v }
}
pub fn without_z(v:[f64;3])->[f64;3]{[v[0],v[1],0.0]}
pub fn length(v:[f64;3])->f64{(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt()}
/// IK control length: horizontal distance from org[-2] head to org[-1] tail.
pub fn ik_control_length(org_two_head:[f64;3],org_one_tail:[f64;3])->f64{
    length(without_z([org_one_tail[0]-org_two_head[0],org_one_tail[1]-org_two_head[1],org_one_tail[2]-org_two_head[2]])) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum AlignMode { FlipToY, FlipFlat }
pub fn align_mode(rotation_axis:&str,auto_align_extremity:bool)->AlignMode{
    if rotation_axis=="automatic"||auto_align_extremity {AlignMode::FlipToY} else {AlignMode::FlipFlat} }
/// Foot X axis: horizontal Y axis crossed with world Z.
pub fn foot_x_axis(y_axis:[f64;3])->[f64;3]{let v=without_z(y_axis);[v[1],-v[0],0.0]}
pub const EXTRA_CTRL_BONES: &[&str] = &["heel","heel2"];
pub const EXTRA_MCH_BONES: &[&str] = &["toe_socket","ik_heel2"];
pub fn switch_parent_tag()->&'static str{"limb_end"}
#[cfg(test)] mod tests{use super::*;
    #[test] fn cfg(){assert!(PawConfig::from_org_count(4).unwrap().use_heel2==false);
        assert_eq!(PawConfig::from_org_count(5).unwrap().toe_bone_index,4);
        assert!(PawConfig::from_org_count(6).is_err());}
    #[test] fn len(){assert_eq!(ik_control_length([0.,0.,1.],[3.,4.,9.]),5.0);}}

