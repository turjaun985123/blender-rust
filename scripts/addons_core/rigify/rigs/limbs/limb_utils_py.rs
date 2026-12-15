//! Limb helpers: bone orientation vector, constraint property filtering, derived bone naming.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/limbs/limb_utils.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/limbs/limb_utils.py";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written-partial: bpy EditBone mutation and constraint creation";

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "orient_bone", "make_constraint", "get_bone_name",
];


pub const BILATERAL_SUFFIXES: &[&str] = &[".L",".R"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Axis { X, Y, Z }
pub fn axis_vector(axis:Axis,scale:f64)->[f64;3]{match axis{Axis::X=>[scale,0.,0.],Axis::Y=>[0.,scale,0.],Axis::Z=>[0.,0.,scale]}}
/// orient_bone geometry: returns (head, tail, roll) after orienting along
/// `axis` transformed by a row-major 3x3 world matrix (rotation part).
pub fn orient_bone(head:[f64;3],tail:[f64;3],axis:Axis,scale:f64,reverse:bool,world:[[f64;3];3])->([f64;3],[f64;3],f64){
    let v=axis_vector(axis,scale);
    let tv=[v[0]*world[0][0]+v[1]*world[1][0]+v[2]*world[2][0],
            v[0]*world[0][1]+v[1]*world[1][1]+v[2]*world[2][1],
            v[0]*world[0][2]+v[1]*world[1][2]+v[2]*world[2][2]];
    if reverse {(tail,[tail[0]+tv[0],tail[1]+tv[1],tail[2]+tv[2]],0.0)}
    else {(head,[head[0]+tv[0],head[1]+tv[1],head[2]+tv[2]],0.0)} }
pub fn strip_org(name:&str)->&str{name.strip_prefix("ORG-").unwrap_or(name)}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum BoneType { Mch, Org, Def, Ctrl }
/// get_bone_name: prefix by type, suffix inserted before a trailing .ext.
pub fn get_bone_name(name:&str,btype:BoneType,suffix:&str)->String{
    let base=strip_org(name);
    let typed=match btype{BoneType::Mch=>format!("MCH-{base}"),BoneType::Org=>format!("ORG-{base}"),
        BoneType::Def=>format!("DEF-{base}"),BoneType::Ctrl=>base.to_string()};
    if suffix.is_empty(){return typed;}
    // ^(\S+)(\.\S+)$ : split at the last dot with non-space on both sides.
    if let Some(i)=typed.rfind('.') {
        let (a,b)=typed.split_at(i);
        if !a.is_empty()&&b.len()>1&&!typed.contains(char::is_whitespace){
            return format!("{a}_{suffix}{b}"); } }
    format!("{typed}_{suffix}") }
/// make_constraint filtering: keep only properties that exist on the
/// constraint type; `target` is always overwritten with the rig object.
pub fn filter_constraint_props<'a>(props:&[&'a str],existing:&[&str])->Vec<&'a str>{
    props.iter().copied().filter(|p|existing.contains(p)).collect() }
#[cfg(test)] mod tests{use super::*;
    #[test] fn names(){assert_eq!(get_bone_name("ORG-arm.L",BoneType::Mch,"ik"),"MCH-arm_ik.L");
        assert_eq!(get_bone_name("arm",BoneType::Ctrl,"fk"),"arm_fk");}
    #[test] fn orient(){let id=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]];
        assert_eq!(orient_bone([0.,0.,0.],[0.,1.,0.],Axis::Z,2.,false,id).1,[0.,0.,2.]);}}

