//! Spline tentacle: spline-IK control layout, PosSpec placement, radius scaling, snap/toggle operators.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/limbs/spline_tentacle.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/limbs/spline_tentacle.py";
pub const ORIGINAL_LINES: u32 = 1486;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["SimpleChainRig"]),
    ("PosSpec", &["NamedTuple"]),
    ("CtrlBones", &["SimpleChainRig.CtrlBones"]),
    ("MchBones", &["SimpleChainRig.MchBones"]),
    ("ControlEntry", &["NamedTuple"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "add_spline_snap_ik_to_fk", "add_toggle_control_button", "create_twist_widget", "create_sample",
    "initialize", "find_bone_by_length", "make_name", "get_main_control_name",
    "make_bone_by_spec", "rig_enable_control_driver", "make_master_control", "register_parents",
    "configure_master_control", "add_start_controls_buttons", "add_end_controls_buttons", "add_direct_tip_buttons",
    "add_fk_snap_buttons", "make_master_control_widget", "make_twist_control_bones", "make_twist_control_bone",
    "parent_twist_control_bones", "configure_twist_control_bones", "configure_twist_control_bone", "rig_twist_control_bones",
    "make_twist_control_widgets", "make_twist_control_widget", "make_mch_twist_control_bones", "make_mch_end_stretch_bone",
    "parent_mch_twist_control_bones", "rig_mch_twist_control_bones", "rig_mch_end_stretch_bone", "make_main_control_chain",
    "make_all_controls_list", "make_controls_switch_parent", "make_main_control_bone", "make_extra_control_bone",
    "parent_main_control_chain", "configure_main_control_chain", "configure_main_control_bone", "rig_main_control_chain",
    "rig_main_control_bone", "make_main_control_widgets", "make_main_control_widget", "make_control_chain",
    "parent_control_chain", "configure_control_chain", "make_control_widgets", "make_control_widget",
    "make_mch_extra_parent_bones", "make_mch_extra_parent_bone", "parent_mch_extra_parent_bones", "rig_mch_extra_parent_bones",
    "rig_mch_extra_parent_bone", "make_mch_extra_hook_bones", "make_mch_extra_hook_bone", "parent_mch_extra_hook_bones",
    "rig_mch_extra_hook_bones", "rig_mch_extra_hook_bone", "make_spline_object", "make_spline_points",
    "make_spline_keys", "rig_spline_object", "rig_spline_hook", "rig_spline_radius_shapekey",
    "make_mch_ik_chain", "make_mch_ik_bone", "parent_mch_ik_chain", "rig_mch_ik_chain",
    "rig_mch_ik_bone", "rig_mch_ik_constraint", "make_mch_tip_fix", "parent_mch_tip_fix",
    "rig_mch_tip_fix", "make_mch_ik_final_chain", "make_mch_ik_final_bone", "get_ik_final",
    "parent_mch_ik_final_chain", "rig_mch_ik_final_chain", "rig_mch_ik_final_bone", "parent_org_chain",
    "rig_org_chain", "rig_org_bone", "add_parameters", "parameters_ui",
    "extra",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "sik_start_controls", kind: "IntProperty", detail: "name='Extra Start Controls', min=0, default=1, description='Number of extra spline control points attached to the start control'" },
    ParamSpec { name: "sik_mid_controls", kind: "IntProperty", detail: "name='Middle Controls', min=1, default=1, description='Number of spline control points in the middle'" },
    ParamSpec { name: "sik_end_controls", kind: "IntProperty", detail: "name='Extra End Controls', min=0, default=1, description='Number of extra spline control points attached to the end control'" },
    ParamSpec { name: "sik_stretch_control", kind: "EnumProperty", detail: "name='Tip Control', description='How the stretching of the tentacle is controlled', items=[('FIT_CURVE', 'Stretch To Fit', 'The tentacle stretches to fit the curve'), ('DIRECT_TIP', 'Direct Tip Control', 'The last bone of the chain is directly controlled, like the hand in an IK arm, and the middle stretches to reach it'), ('MANUAL_STRETCH', 'Manual Squash & Stretch', 'The tentacle scaling is manually controlled via twist controls.')]" },
    ParamSpec { name: "sik_radius_scaling", kind: "BoolProperty", detail: "name='Radius Scaling', default=True, description='Allow scaling the spline control bones to affect the thickness via curve radius'" },
    ParamSpec { name: "sik_max_radius", kind: "FloatProperty", detail: "name='Maximum Radius', min=1, default=10, description='Maximum supported scale factor for the spline control bones'" },
    ParamSpec { name: "sik_fk_controls", kind: "BoolProperty", detail: "name='FK Controls', default=True, description='Generate an FK control chain for the tentacle'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }

/// One bone of the upstream `create_sample` metarig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleBone { pub name: &'static str, pub head: [f64; 3], pub tail: [f64; 3], pub roll: f64, pub connect: bool, pub parent: Option<&'static str> }
pub const SAMPLE_BONES: &[SampleBone] = &[
    SampleBone { name: "tentacle01", head: [0.0000, 0.0000, 0.0000], tail: [0.0000, 0.0000, 0.2000], roll: 0.0000, connect: false, parent: None },
    SampleBone { name: "tentacle02", head: [0.0000, 0.0000, 0.2000], tail: [0.0000, 0.0000, 0.4000], roll: 0.0000, connect: true, parent: None },
    SampleBone { name: "tentacle03", head: [0.0000, 0.0000, 0.4000], tail: [0.0000, 0.0000, 0.6000], roll: 0.0000, connect: true, parent: None },
    SampleBone { name: "tentacle04", head: [0.0000, 0.0000, 0.6000], tail: [0.0000, 0.0000, 0.8000], roll: 0.0000, connect: true, parent: None },
    SampleBone { name: "tentacle05", head: [0.0000, 0.0000, 0.8000], tail: [0.0000, 0.0000, 1.0000], roll: 0.0000, connect: true, parent: None },
];
pub const SAMPLE_RIG_TYPE: &str = "limbs.spline_tentacle";
pub fn sample_bone(name: &str) -> Option<&'static SampleBone> { SAMPLE_BONES.iter().find(|b| b.name == name) }
pub fn sample_length(b: &SampleBone) -> f64 { let d=[b.tail[0]-b.head[0],b.tail[1]-b.head[1],b.tail[2]-b.head[2]]; (d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt() }


#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum TipControl { FitCurve, DirectTip }
#[derive(Clone, Copy, Debug)]
pub struct SplineParams { pub start_controls: usize, pub mid_controls: usize, pub end_controls: usize,
    pub tip: TipControl, pub radius_scaling: bool, pub max_radius: f64, pub fk_controls: bool }
impl Default for SplineParams{fn default()->Self{Self{start_controls:1,mid_controls:1,end_controls:1,
    tip:TipControl::FitCurve,radius_scaling:true,max_radius:10.0,fk_controls:true}}}
impl SplineParams{
    pub fn validate(&self)->Result<(),String>{
        if self.mid_controls<1 {return Err("Middle Controls must be at least 1".into());}
        if self.max_radius<1.0 {return Err("Maximum Radius must be at least 1".into());} Ok(()) }
    pub fn total_controls(&self)->usize{2+self.start_controls+self.mid_controls+self.end_controls}
    /// Control groups in spline order: start extras, middle, end extras.
    pub fn control_groups(&self)->Vec<(&'static str,usize)>{
        vec![("start",1+self.start_controls),("mid",self.mid_controls),("end",1+self.end_controls)] }
}
pub const ENABLE_CONTROL_PROPERTY: &[Option<&str>] = &[None,Some("start_controls"),Some("end_controls")];
pub const SNAP_OPERATORS: &[&str] = &["POSE_OT_rigify_spline_tentacle_ik2fk"];
pub const TOGGLE_OPERATORS: &[&str] = &["POSE_OT_rigify_spline_tentacle_toggle_control"];
/// PosSpec: where a generated bone sits along the org chain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PosSpec { pub index: usize, pub factor: f64 }
impl PosSpec{
    pub fn position(&self,heads:&[[f64;3]],tails:&[[f64;3]])->Option<[f64;3]>{
        let h=heads.get(self.index)?; let t=tails.get(self.index)?;
        Some([h[0]+(t[0]-h[0])*self.factor,h[1]+(t[1]-h[1])*self.factor,h[2]+(t[2]-h[2])*self.factor]) }
}
/// Evenly spaced PosSpecs for `count` controls over `orgs` bones.
pub fn control_specs(count:usize,orgs:usize)->Vec<PosSpec>{
    if count==0||orgs==0 {return vec![];}
    (0..count).map(|i|{let f=if count==1{0.0}else{i as f64/(count-1) as f64};
        let scaled=f*orgs as f64; let index=(scaled.floor() as usize).min(orgs-1);
        PosSpec{index,factor:(scaled-index as f64).clamp(0.0,1.0)}}).collect() }
/// find_bone_by_length: first bone whose cumulative length reaches target.
pub fn find_bone_by_length(lengths:&[f64],target:f64)->Option<usize>{
    let mut acc=0.0; for (i,l) in lengths.iter().enumerate(){acc+=l; if acc>=target{return Some(i);}} None }
pub fn cumulative_lengths(lengths:&[f64])->Vec<f64>{let mut a=0.0;lengths.iter().map(|l|{a+=l;a}).collect()}
/// Radius shape-key value from control scale, clamped by max radius.
pub fn radius_factor(scale:f64,max_radius:f64,enabled:bool)->f64{
    if !enabled {1.0} else {scale.clamp(0.0,max_radius.max(1.0))} }
/// Spline point weights: endpoints pinned, interior uniform.
pub fn spline_weights(points:usize)->Vec<f64>{
    (0..points).map(|i|if i==0||i+1==points{1.0}else{0.5}).collect() }
pub fn main_control_name(base:&str,index:usize,total:usize)->String{
    if index==0 {format!("{base}_start")} else if index+1==total {format!("{base}_end")}
    else {format!("{base}.{index:03}")} }
pub fn stage_of(method:&str)->&'static str{
    if method.starts_with("make_")||method.starts_with("build_"){"generate_bones"}
    else if method.starts_with("parent_"){"parent_bones"}
    else if method.starts_with("configure_"){"configure_bones"}
    else if method.starts_with("rig_"){"rig_bones"} else {"initialize"} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn specs(){let s=control_specs(3,2); assert_eq!(s.len(),3); assert_eq!(s[2].index,1);
        assert_eq!(find_bone_by_length(&[1.,2.,1.],2.5),Some(1));
        assert_eq!(SplineParams::default().total_controls(),5);}
    #[test] fn radius(){assert_eq!(radius_factor(99.,10.,true),10.); assert_eq!(radius_factor(99.,10.,false),1.);}}

