//! Deprecated combined spine proxy: splits org chain into tail, spine and head sub-rigs.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/spines/super_spine.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/spines/super_spine.py";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written-partial: bpy edit-bone splitting/flipping and substitution instantiation";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["SubstitutionRig", "BoneUtilityMixin"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "add_parameters", "parameters_ui", "create_sample", "substitute",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "neck_pos", kind: "IntProperty", detail: "name='Neck Position', default=6, min=0, description='Neck start position'" },
    ParamSpec { name: "tail_pos", kind: "IntProperty", detail: "name='Tail Position', default=2, min=2, description='Where the tail starts'" },
    ParamSpec { name: "use_tail", kind: "BoolProperty", detail: "name='Use Tail', default=False, description='Create tail bones'" },
    ParamSpec { name: "use_head", kind: "BoolProperty", detail: "name='Use Head', default=True, description='Create head and neck bones'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


#[derive(Clone, Copy, Debug)]
pub struct SuperSpineParams { pub neck_pos: usize, pub tail_pos: usize,
    pub use_tail: bool, pub use_head: bool, pub pivot_pos: usize }
impl Default for SuperSpineParams{fn default()->Self{Self{neck_pos:6,tail_pos:2,
    use_tail:false,use_head:true,pivot_pos:2}}}
#[derive(Clone, Debug, PartialEq)]
pub struct Split { pub spine: Vec<String>, pub head: Option<Vec<String>>,
    pub tail: Option<Vec<String>>, pub pivot_pos: usize }
/// substitute() chain splitting, including its exact validation errors.
pub fn split_chain(orgs:&[String],p:&SuperSpineParams)->Result<Split,String>{
    let mut spine=orgs.to_vec(); let mut head=None; let mut tail=None;
    let mut pivot=p.pivot_pos;
    if p.use_head{
        if p.neck_pos<=pivot{return Err("Neck cannot be below or the same as pivot.".into());}
        if p.neck_pos>=orgs.len(){return Err("Neck is too short.".into());}
        head=Some(spine[p.neck_pos-1..].to_vec());
        spine=spine[..p.neck_pos-1].to_vec(); }
    if p.use_tail{
        if p.tail_pos<2{return Err("Tail is too short.".into());}
        if p.tail_pos>=pivot{return Err("Tail cannot be above or the same as pivot.".into());}
        let mut t=spine[..p.tail_pos].to_vec(); t.reverse(); tail=Some(t);
        spine=spine[p.tail_pos..].to_vec(); pivot-=p.tail_pos; }
    Ok(Split{spine,head,tail,pivot_pos:pivot}) }
/// Sub-rig instantiation plan in upstream order: spine, tail, head.
pub fn instantiation_plan(split:&Split)->Vec<(&'static str,String)>{
    let mut v=vec![("spines.basic_spine",split.spine.first().cloned().unwrap_or_default())];
    if let Some(t)=&split.tail{v.push(("spines.basic_tail",t.first().cloned().unwrap_or_default()));}
    if let Some(h)=&split.head{v.push(("spines.super_head",h.first().cloned().unwrap_or_default()));}
    v }
pub const DEPRECATED_NOTE: &str = "Note: this combined rig is deprecated.";
#[cfg(test)] mod tests{use super::*;
    #[test] fn split(){let orgs:Vec<String>=(0..8).map(|i|format!("spine.{i:03}")).collect();
        let p=SuperSpineParams{pivot_pos:3,..Default::default()};
        let s=split_chain(&orgs,&p).unwrap();
        assert_eq!(s.spine.len(),5); assert_eq!(s.head.unwrap().len(),3);
        assert!(split_chain(&orgs,&SuperSpineParams{neck_pos:2,pivot_pos:3,..Default::default()}).is_err());}}

