//! Base skin rigs: parent-rig traversal, control-node parent building, orientation option.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/skin/skin_rigs.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/skin/skin_rigs.py";
pub const ORIGINAL_LINES: u32 = 250;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("BaseSkinRig", &["BaseRig"]),
    ("BaseSkinChainRig", &["BaseSkinRig"]),
    ("BaseSkinChainRigWithRotationOption", &["BaseSkinChainRig"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "get_bone_quaternion", "initialize", "get_parent_skin_rig", "get_all_parent_skin_rigs",
    "get_child_chain_parent_next", "build_control_node_parent_next", "get_child_chain_parent", "build_control_node_parent",
    "build_own_control_node_parent", "extend_control_node_parent", "extend_control_node_parent_post", "extend_control_node_rig",
    "parent_bones", "get_final_control_node_rotation", "get_control_node_rotation", "get_control_node_layers",
    "make_control_node_widget", "add_parameters", "parameters_ui",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "skin_chain_priority", kind: "IntProperty", detail: "name='Chain Priority', min=-10, max=10, default=0, description='When merging controls, chains with higher priority always win'" },
    ParamSpec { name: "skin_control_orientation_bone", kind: "StringProperty", detail: "name='Orientation Bone', description='If set, control orientation is taken from the specified bone'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


#[derive(Clone, Debug)]
pub struct RigNode { pub name: String, pub parent: Option<usize>, pub is_skin: bool, pub chain_priority: i32 }
/// get_all_parent_skin_rigs: walk ancestors, keep skin rigs, nearest first.
pub fn parent_skin_rigs(rigs:&[RigNode],index:usize)->Vec<usize>{
    let mut out=vec![]; let mut cur=rigs.get(index).and_then(|r|r.parent);
    while let Some(i)=cur { if rigs[i].is_skin{out.push(i);} cur=rigs[i].parent; } out }
pub fn nearest_parent_skin_rig(rigs:&[RigNode],index:usize)->Option<usize>{
    parent_skin_rigs(rigs,index).first().copied() }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Orientation { Automatic, X, Z, Bone }
pub fn parse_orientation(s:&str)->Orientation{match s{"x"=>Orientation::X,"z"=>Orientation::Z,
    ""|"automatic"=>Orientation::Automatic,_=>Orientation::Bone}}
/// Final node rotation source: explicit orientation bone wins over axis.
pub fn rotation_source(orientation_bone:&str,axis:&str)->Orientation{
    if !orientation_bone.is_empty(){Orientation::Bone}else{parse_orientation(axis)} }
pub fn clamp_priority(p:i32)->i32{p.clamp(-10,10)}
/// Quaternion (w,x,y,z) normalized; identity for a zero quaternion.
pub fn normalize_quat(q:[f64;4])->[f64;4]{
    let l=(q.iter().map(|v|v*v).sum::<f64>()).sqrt();
    if l==0.0{[1.,0.,0.,0.]}else{[q[0]/l,q[1]/l,q[2]/l,q[3]/l]} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn parents(){let rigs=vec![RigNode{name:"root".into(),parent:None,is_skin:true,chain_priority:0},
        RigNode{name:"mid".into(),parent:Some(0),is_skin:false,chain_priority:0},
        RigNode{name:"leaf".into(),parent:Some(1),is_skin:true,chain_priority:99}];
        assert_eq!(parent_skin_rigs(&rigs,2),vec![0]); assert_eq!(clamp_priority(99),10);}}

