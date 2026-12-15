//! Stretchy skin chain: falloff curves (parabolic/spherical), pivot projection, twist/scale propagation.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/skin/stretchy_chain.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/skin/stretchy_chain.py";
pub const ORIGINAL_LINES: u32 = 422;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Control", &["enum.IntEnum"]),
    ("Rig", &["BasicChainRig"]),
    ("ControlBoneChainPropagate", &["ControlBoneWeakParentLayer"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "initialize", "get_pivot_projection", "use_falloff_curve",
    "apply_falloff_curve", "make_control_node", "extend_control_node_parent", "get_control_node_layers",
    "rig_mch_handle_user", "rig_propagate", "get_propagate_spec", "rig_propagate_twist",
    "rig_propagate_scale", "add_parameters", "parameters_ui", "__init__",
    "__eq__", "generate_bones", "parent_bones", "rig_bones",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "skin_chain_pivot_pos", kind: "IntProperty", detail: "name='Middle Control Position', default=0, min=0, description='Position of the middle control, disabled if zero'" },
    ParamSpec { name: "skin_chain_falloff_spherical", kind: "BoolVectorProperty", detail: "size=3, name='Spherical Falloff', default=(False, False, False), description='Falloff curve tries to form a circle at +1 instead of a parabola'" },
    ParamSpec { name: "skin_chain_falloff", kind: "FloatVectorProperty", detail: "size=3, name='Control Falloff', default=(0.0, 1.0, 0.0), soft_min=-2, min=-10, soft_max=2, description='Falloff curve coefficient: 0 is linear, and higher value is wider influence. Set to -10 to disable influence completely'" },
    ParamSpec { name: "skin_chain_falloff_length", kind: "BoolProperty", detail: "name='Falloff Along Chain Curve', default=False, description='Falloff is computed along the curve of the chain, instead of projecting on the axis connecting the start and end points'" },
    ParamSpec { name: "skin_chain_falloff_twist", kind: "BoolProperty", detail: "name='Propagate Twist', default=True, description='Propagate twist from main controls throughout the chain'" },
    ParamSpec { name: "skin_chain_falloff_scale", kind: "BoolProperty", detail: "name='Propagate Scale', default=False, description='Propagate scale from main controls throughout the chain'" },
    ParamSpec { name: "skin_chain_falloff_to_controls", kind: "BoolProperty", detail: "name='Propagate To Controls', default=False, description='Expose scale and/or twist propagated to tweak controls to be seen as parent motion by glue or other chains using Merge Parent Rotation And Scale. Otherwise it is only propagated internally within this chain'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


pub const RIG_TYPE: &str = "skin.stretchy_chain";
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Control { Start=0, Middle=1, End=2 }
#[derive(Clone, Copy, Debug)]
pub struct StretchyParams { pub pivot_pos: usize, pub spherical: [bool;3], pub falloff: [f64;3],
    pub falloff_length: bool, pub propagate_twist: bool, pub propagate_scale: bool,
    pub propagate_to_controls: bool }
impl Default for StretchyParams{fn default()->Self{Self{pivot_pos:0,spherical:[false;3],
    falloff:[0.,1.,0.],falloff_length:false,propagate_twist:true,propagate_scale:false,
    propagate_to_controls:false}}}
impl StretchyParams{
    pub fn use_falloff_curve(&self,c:Control)->bool{self.falloff[c as usize]>-10.0}
    /// apply_falloff_curve, exactly the upstream formulas.
    pub fn apply_falloff_curve(&self,factor:f64,c:Control)->f64{
        let weight=self.falloff[c as usize];
        if self.spherical[c as usize]{
            if weight>=0.0{let p=2f64.powf(weight);(1.0-(1.0-factor).powf(p)).powf(1.0/p)}
            else{let p=2f64.powf(-weight);1.0-(1.0-factor.powf(p)).powf(1.0/p)}
        } else {1.0-(1.0-factor).powf(2f64.powf(weight))} }
    pub fn validate(&self,orgs:usize)->Result<(),String>{
        if orgs<2{return Err("Input to rig type must be a chain of 2 or more bones.".into());}
        if self.pivot_pos>=orgs{return Err(format!("Invalid middle control position: {}",self.pivot_pos));}
        Ok(()) }
}
pub fn cumulative_lengths(lengths:&[f64])->Vec<f64>{
    let mut out=vec![0.0];let mut a=0.0;for l in lengths{a+=l;out.push(a);}out}
/// get_pivot_projection: along-chain factor or clamped axis projection.
pub fn pivot_projection(falloff_length:bool,chain_lengths:&[f64],index:usize,
    pos:[f64;3],base:[f64;3],axis:[f64;3],axis_length:f64)->f64{
    if falloff_length{
        let total=*chain_lengths.last().unwrap_or(&1.0);
        if total==0.0{0.0}else{chain_lengths.get(index).copied().unwrap_or(0.0)/total}
    } else {
        let d=(pos[0]-base[0])*axis[0]+(pos[1]-base[1])*axis[1]+(pos[2]-base[2])*axis[2];
        if axis_length==0.0{0.0}else{(d/axis_length).clamp(0.0,1.0)} } }
/// Node layer/icon assignment by position in the chain.
pub fn node_role(index:usize,orgs:usize,pivot_pos:usize)->(&'static str,&'static str){
    if index==0||index==orgs{("FREE","FREE")}
    else if pivot_pos!=0&&index==pivot_pos{("MIDDLE_PIVOT","MIDDLE_PIVOT")}
    else{("TWEAK","TWEAK")} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn falloff(){let p=StretchyParams::default();
        assert_eq!(p.apply_falloff_curve(0.0,Control::Start),0.0);
        assert_eq!(p.apply_falloff_curve(1.0,Control::Start),1.0);
        assert!(p.use_falloff_curve(Control::Middle));
        assert_eq!(cumulative_lengths(&[1.,2.]),vec![0.,1.,3.]);}}

