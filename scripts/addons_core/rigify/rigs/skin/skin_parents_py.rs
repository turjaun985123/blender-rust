//! Control-bone parent mechanisms: org/armature/mix/layer/weak/offset parents with driver compilation.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/skin/skin_parents.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/skin/skin_parents.py";
pub const ORIGINAL_LINES: u32 = 505;
pub const STATUS: &str = "written-partial: bpy mechanism bone generation, constraints and drivers";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("ControlBoneParentBase", &[]),
    ("ControlBoneParentImplBase", &["LazyRigComponent", "ControlBoneParentBase"]),
    ("ControlBoneParentOrg", &["ControlBoneParentBase"]),
    ("ControlBoneParentArmature", &["ControlBoneParentImplBase"]),
    ("ControlBoneParentMix", &["ControlBoneParentImplBase"]),
    ("ControlBoneParentLayer", &["ControlBoneParentImplBase"]),
    ("ControlBoneWeakParentLayer", &["ControlBoneParentLayer"]),
    ("ControlBoneParentOffset", &["ControlBoneParentLayer"]),
    ("DriverEntry", &["NamedTuple"]),
    ("CopyLocalEntry", &[]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "__eq__", "replace_nested", "enable_component", "__init__",
    "control_node", "output_bone", "generate_bones", "parent_bones",
    "rig_bones", "add_parents", "strip", "wrap",
    "prepend_contents", "add_copy_local_location", "add_location_driver", "add_limit_distance",
    "compile_driver",
];


#[derive(Clone, Debug, PartialEq)]
pub enum ParentKind { Org(String), Armature, Mix(Vec<ParentKind>), Layer(Box<ParentKind>),
    WeakLayer(Box<ParentKind>), Offset(Box<ParentKind>) }
impl ParentKind{
    /// replace_nested: rebuild with the transform applied to nested parents.
    pub fn replace_nested<F:Fn(&ParentKind)->ParentKind>(&self,f:&F)->ParentKind{match self{
        ParentKind::Mix(v)=>ParentKind::Mix(v.iter().map(|p|f(p)).collect()),
        ParentKind::Layer(p)=>ParentKind::Layer(Box::new(f(p))),
        ParentKind::WeakLayer(p)=>ParentKind::WeakLayer(Box::new(f(p))),
        ParentKind::Offset(p)=>ParentKind::Offset(Box::new(f(p))),
        other=>other.clone()} }
    pub fn depth(&self)->usize{match self{ParentKind::Org(_)|ParentKind::Armature=>1,
        ParentKind::Mix(v)=>1+v.iter().map(|p|p.depth()).max().unwrap_or(0),
        ParentKind::Layer(p)|ParentKind::WeakLayer(p)|ParentKind::Offset(p)=>1+p.depth()} }
    /// Weak layers strip to their contents when not actually needed.
    pub fn strip_weak(&self)->ParentKind{match self{
        ParentKind::WeakLayer(p)=>p.strip_weak(),
        ParentKind::Layer(p)=>ParentKind::Layer(Box::new(p.strip_weak())),
        ParentKind::Offset(p)=>ParentKind::Offset(Box::new(p.strip_weak())),
        ParentKind::Mix(v)=>ParentKind::Mix(v.iter().map(|p|p.strip_weak()).collect()),
        other=>other.clone()} }
    pub fn output_bone(&self,control:&str)->String{match self{
        ParentKind::Org(name)=>name.clone(),
        ParentKind::Offset(_)=>format!("MCH-{control}_offset"),
        _=>format!("MCH-{control}_parent")} }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DriverEntry { pub variable: String, pub expression: String }
/// compile_driver: substitute variable names into the expression template.
pub fn compile_driver(template:&str,vars:&[DriverEntry])->String{
    let mut out=template.to_string();
    for v in vars {out=out.replace(&format!("{{{}}}",v.variable),&v.expression);} out }
/// Copy-local-location driver expression for one axis.
pub fn copy_local_expression(axis:usize,influence:f64)->String{
    format!("{}*{}",["loc_x","loc_y","loc_z"].get(axis).copied().unwrap_or("loc_x"),influence) }
pub fn limit_distance_expression(distance:f64)->String{format!("min(dist,{distance})")}
/// Mix parents: add_parents flattens nested mixes.
pub fn flatten_mix(parents:Vec<ParentKind>)->Vec<ParentKind>{
    let mut out=vec![]; for p in parents{match p{ParentKind::Mix(v)=>out.extend(flatten_mix(v)),o=>out.push(o)}} out }
#[cfg(test)] mod tests{use super::*;
    #[test] fn parents(){let p=ParentKind::WeakLayer(Box::new(ParentKind::Org("ORG-x".into())));
        assert_eq!(p.strip_weak(),ParentKind::Org("ORG-x".into())); assert_eq!(p.depth(),2);
        assert_eq!(compile_driver("{a}+1",&[DriverEntry{variable:"a".into(),expression:"x".into()}]),"x+1");}}

