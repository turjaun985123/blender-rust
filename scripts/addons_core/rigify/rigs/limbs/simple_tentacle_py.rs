//! Simple tentacle: tweak chain with copy-rotation automation axes and roll alignment.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/limbs/simple_tentacle.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/limbs/simple_tentacle.py";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["TweakChainRig"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "initialize", "prepare_bones", "parent_control_chain",
    "configure_tweak_chain", "configure_tweak_bone", "rig_control_chain", "rig_control_bone",
    "make_control_widget", "add_parameters", "parameters_ui",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "copy_rotation_axes", kind: "BoolVectorProperty", detail: "size=3, description='Automation axes', default=tuple([i == 0 for i in range(0, 3)])" },
    ParamSpec { name: "roll_alignment", kind: "EnumProperty", detail: "items=[('automatic', 'Automatic', ''), ('manual', 'Manual', '')], name='Bone roll alignment', default='automatic'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }

/// One bone of the upstream `create_sample` metarig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleBone { pub name: &'static str, pub head: [f64; 3], pub tail: [f64; 3], pub roll: f64, pub connect: bool, pub parent: Option<&'static str> }
pub const SAMPLE_BONES: &[SampleBone] = &[
    SampleBone { name: "Bone", head: [0.0000, 0.0000, 0.0000], tail: [0.0000, 0.0000, 0.3333], roll: 0.0000, connect: false, parent: None },
    SampleBone { name: "Bone.002", head: [0.0000, 0.0000, 0.3333], tail: [0.0000, 0.0000, 0.6667], roll: 0.0000, connect: true, parent: Some("Bone") },
    SampleBone { name: "Bone.001", head: [0.0000, 0.0000, 0.6667], tail: [0.0000, 0.0000, 1.0000], roll: 0.0000, connect: true, parent: Some("Bone.002") },
];
pub const SAMPLE_RIG_TYPE: &str = "limbs.simple_tentacle";
pub fn sample_bone(name: &str) -> Option<&'static SampleBone> { SAMPLE_BONES.iter().find(|b| b.name == name) }
pub fn sample_length(b: &SampleBone) -> f64 { let d=[b.tail[0]-b.head[0],b.tail[1]-b.head[1],b.tail[2]-b.head[2]]; (d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt() }


pub const RIG_TYPE: &str = "limbs.simple_tentacle";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TentacleParams { pub copy_rotation_axes: [bool;3], pub roll_alignment: RollAlignment }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum RollAlignment { Automatic, X, Z }
impl Default for TentacleParams{fn default()->Self{Self{copy_rotation_axes:[true,false,false],roll_alignment:RollAlignment::Automatic}}}
impl TentacleParams{
    pub fn parse_roll(s:&str)->Result<RollAlignment,String>{match s{
        "automatic"=>Ok(RollAlignment::Automatic),"x"=>Ok(RollAlignment::X),"z"=>Ok(RollAlignment::Z),
        o=>Err(format!("unknown roll alignment {o}"))}}
    /// Axes whose rotation is copied from the parent control.
    pub fn copied_axes(&self)->Vec<char>{['x','y','z'].iter().zip(self.copy_rotation_axes)
        .filter(|(_,on)|*on).map(|(c,_)|*c).collect()} }
/// Control chain parenting: first control to rig parent, rest chained.
pub fn parent_chain(controls:&[String],rig_parent:Option<&str>)->Vec<(String,Option<String>)>{
    controls.iter().enumerate().map(|(i,c)|(c.clone(),
        if i==0 {rig_parent.map(|s|s.into())} else {Some(controls[i-1].clone())})).collect() }
/// Influence of copy-rotation automation falls off along the chain.
pub fn automation_influence(index:usize,count:usize)->f64{
    if count<=1 {1.0} else {1.0-index as f64/(count-1) as f64} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn axes(){assert_eq!(TentacleParams::default().copied_axes(),vec!['x']);
        assert_eq!(automation_influence(1,3),0.5);}}

