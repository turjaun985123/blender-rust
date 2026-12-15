//! Skin control nodes: layers/icons/ends, merge eligibility and priority, mirror siblings, parent interning.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/skin/skin_nodes.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/skin/skin_nodes.py";
pub const ORIGINAL_LINES: u32 = 604;
pub const STATUS: &str = "written-partial: bpy bone generation, merge-node framework and widget creation";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("ControlNodeLayer", &["enum.IntEnum"]),
    ("ControlNodeIcon", &["enum.IntEnum"]),
    ("ControlNodeEnd", &["enum.IntEnum"]),
    ("BaseSkinNode", &["BaseMergeNode", "MechanismUtilityMixin", "BoneUtilityMixin"]),
    ("ControlBoneNode", &["MainMergeNode", "BaseSkinNode"]),
    ("ControlQueryNode", &["QueryMergeNode", "BaseSkinNode"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "do_build_parent", "build_parent", "control_bone", "reparent_bone",
    "__init__", "control_node", "get_merged_siblings", "can_merge_into",
    "get_merge_priority", "is_better_cluster", "merge_done", "find_mirror_siblings",
    "get_best_mirror", "intern_parent", "register_use_parent", "request_reparent",
    "get_reparent_bone", "get_rotation", "initialize", "prepare_bones",
    "make_bone", "find_master_name_node", "generate_bones", "make_master_bone",
    "parent_bones", "configure_bones", "rig_bones", "generate_widgets",
    "merged_master",
];


#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)] pub struct ControlNodeLayer(pub i32);
impl ControlNodeLayer{pub const FREE:Self=Self(0);pub const MIDDLE_PIVOT:Self=Self(10);pub const TWEAK:Self=Self(20);}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct ControlNodeIcon(pub i32);
impl ControlNodeIcon{pub const TWEAK:Self=Self(0);pub const MIDDLE_PIVOT:Self=Self(1);
    pub const FREE:Self=Self(2);pub const CUSTOM:Self=Self(3);}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct ControlNodeEnd(pub i32);
impl ControlNodeEnd{pub const START:Self=Self(-1);pub const MIDDLE:Self=Self(0);pub const END:Self=Self(1);}
#[derive(Clone, Debug)]
pub struct NodeInfo { pub name: String, pub layer: ControlNodeLayer, pub chain_priority: i32,
    pub base: String, pub side: i32, pub side_z: i32 }
impl NodeInfo{
    /// can_merge_into: only merge up layers unless priority is strictly lower.
    pub fn can_merge_into(&self,other:&NodeInfo,framework_ok:bool)->bool{
        let delta=self.chain_priority-other.chain_priority;
        delta<=0&&(self.layer<=other.layer||delta<0)&&framework_ok }
    /// Prefer higher and closest layer; merging down is heavily penalized.
    pub fn merge_priority(&self,other:&NodeInfo)->i32{
        let d=(self.layer.0-other.layer.0).abs();
        if self.layer<=other.layer {-d} else {-d-100} }
    pub fn is_mirror_of(&self,other:&NodeInfo)->bool{
        self.base==other.base&&(self.side==-other.side||self.side_z==-other.side_z) }
}
/// Best mirror sibling: flip both sides, then X only, then Z only.
pub fn best_mirror<'a>(node:&NodeInfo,siblings:&'a [NodeInfo])->Option<&'a NodeInfo>{
    for (sx,sz) in [(-node.side,-node.side_z),(-node.side,node.side_z),(node.side,-node.side_z)]{
        if let Some(m)=siblings.iter().find(|s|s.base==node.base&&s.side==sx&&s.side_z==sz
            &&s.name!=node.name){return Some(m);} }
    None }
/// Merged name side collapses to middle when both mirror sides merged.
pub fn merged_side(sides:&[i32],own:i32)->i32{
    if sides.iter().any(|s|*s!=own)&&sides.len()>1 {0} else {own} }
/// Interning: index of an equal parent already in the cache, if any.
pub fn intern_index<T:PartialEq>(cache:&[T],parent:&T)->Option<usize>{
    cache.iter().position(|p|p==parent) }
/// Query nodes never merge and have lowest priority.
pub fn query_can_merge()->bool{false}
pub fn query_merge_priority()->i32{i32::MIN/2}
#[cfg(test)] mod tests{use super::*;
    fn node(name:&str,layer:i32,prio:i32,side:i32)->NodeInfo{NodeInfo{name:name.into(),
        layer:ControlNodeLayer(layer),chain_priority:prio,base:"brow".into(),side,side_z:0}}
    #[test] fn merge(){let a=node("a",20,0,1);let b=node("b",0,0,-1);
        assert!(!a.can_merge_into(&b,true)); assert_eq!(a.merge_priority(&b),-120);
        assert_eq!(best_mirror(&a,&[a.clone(),b]).unwrap().name,"b");}}

