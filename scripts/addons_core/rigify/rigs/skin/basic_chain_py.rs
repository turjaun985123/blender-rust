//! Skin basic chain: control nodes at chain joints, B-Bone handles, mirror/end connection and corner sharpening.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/skin/basic_chain.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/skin/basic_chain.py";
pub const ORIGINAL_LINES: u32 = 566;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["BaseSkinChainRigWithRotationOption"]),
    ("MchBones", &["BaseSkinChainRigWithRotationOption.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "find_org_bones", "initialize", "get_control_node_rotation",
    "get_all_controls", "init_control_nodes", "make_control_node", "make_control_node_widget",
    "get_connected_node", "get_node_chain_with_mirror", "get_all_mch_handles", "get_all_mch_handles_pre",
    "make_mch_handle_bones", "make_mch_handle_bone", "make_mch_pre_handle_bone", "parent_mch_handle_bones",
    "rig_mch_handle_bones", "rig_mch_handle_auto", "rig_mch_handle_user", "parent_org_chain",
    "rig_org_chain", "rig_org_bone", "make_deform_chain", "make_deform_bone",
    "parent_deform_chain", "rig_deform_chain", "rig_deform_bone", "make_corner_driver",
    "add_parameters", "parameters_ui",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "bbones", kind: "IntProperty", detail: "name='B-Bone Segments', default=10, min=1, max=32, description='Number of B-Bone segments'" },
    ParamSpec { name: "skin_chain_use_reparent", kind: "BoolProperty", detail: "name='Merge Parent Rotation And Scale', default=False, description='When controls are merged into ones owned by other chains, include parent-induced rotation/scale difference into handle motion. Otherwise only local motion of the control bone is used'" },
    ParamSpec { name: "skin_chain_use_scale", kind: "BoolVectorProperty", detail: "size=4, name='Use Handle Scale', default=(False, False, False, False), description='Use control scaling to scale the B-Bone'" },
    ParamSpec { name: "skin_chain_connect_mirror", kind: "BoolVectorProperty", detail: "size=2, name='Connect With Mirror', default=(True, True), description='Create a smooth B-Bone transition if an end of the chain meets its mirror'" },
    ParamSpec { name: "skin_chain_connect_sharp_angle", kind: "FloatVectorProperty", detail: "size=2, name='Sharpen Corner', default=(0, 0), min=0, max=math.pi, description='Create a mechanism to sharpen a connected corner when the angle is below this value', unit='ROTATION'" },
    ParamSpec { name: "skin_chain_connect_ends", kind: "BoolVectorProperty", detail: "size=2, name='Connect Matching Ends', default=(False, False), description='Create a smooth B-Bone transition if an end of the chain meets another chain going in the same direction'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


pub const RIG_TYPE: &str = "skin.basic_chain";
#[derive(Clone, Copy, Debug)]
pub struct ChainParams { pub bbones: usize, pub use_reparent: bool, pub use_scale: [bool;4],
    pub connect_mirror: [bool;2], pub sharp_angle: [f64;2], pub connect_ends: [bool;2] }
impl Default for ChainParams{fn default()->Self{Self{bbones:10,use_reparent:false,
    use_scale:[false;4],connect_mirror:[true,true],sharp_angle:[0.,0.],connect_ends:[false,false]}}}
impl ChainParams{pub fn validate(&self)->Result<(),String>{
    if !(1..=32).contains(&self.bbones){return Err("B-Bone Segments must be 1..=32".into());}
    if self.sharp_angle.iter().any(|a|*a<0.0||*a>std::f64::consts::PI){
        return Err("Sharpen Corner angle must be 0..=pi".into());} Ok(())}}
/// Control nodes sit at every joint: orgs+1 nodes for a chain.
pub fn node_count(orgs:usize)->usize{orgs+1}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum NodeEnd { Start, Middle, End }
pub fn node_end(index:usize,orgs:usize)->NodeEnd{
    if index==0{NodeEnd::Start}else if index>=orgs{NodeEnd::End}else{NodeEnd::Middle}}
/// Handle (B-Bone tangent) length as a fraction of the adjacent bone.
pub fn handle_fraction(bbones:usize)->f64{1.0/(bbones.max(1) as f64)}
/// Corner driver activates when the joint angle is below the sharp angle.
pub fn corner_sharpen(angle:f64,sharp_angle:f64)->f64{
    if sharp_angle<=0.0||angle>=sharp_angle{0.0}else{1.0-angle/sharp_angle}}
/// Mirror connection only at chain ends whose mirror flag is set.
pub fn connects_mirror(end:NodeEnd,params:&ChainParams)->bool{match end{
    NodeEnd::Start=>params.connect_mirror[0],NodeEnd::End=>params.connect_mirror[1],NodeEnd::Middle=>false}}
pub fn connects_end(end:NodeEnd,params:&ChainParams)->bool{match end{
    NodeEnd::Start=>params.connect_ends[0],NodeEnd::End=>params.connect_ends[1],NodeEnd::Middle=>false}}
/// Deform bone name for chain segment i.
pub fn deform_name(org:&str)->String{format!("DEF-{}",org.strip_prefix("ORG-").unwrap_or(org))}
pub fn handle_name(org:&str,pre:bool)->String{
    format!("MCH-{}{}",org.strip_prefix("ORG-").unwrap_or(org),if pre{"_handle_pre"}else{"_handle"})}
#[cfg(test)] mod tests{use super::*;
    #[test] fn chain(){assert_eq!(node_count(3),4); assert_eq!(corner_sharpen(0.5,1.0),0.5);
        assert!(connects_mirror(NodeEnd::Start,&ChainParams::default()));}}

