//! Skin transform basic: copy a bone transform into a control node, optional control bone.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/skin/transform/basic.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/skin/transform/basic.py";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["BaseSkinRig"]),
    ("CtrlBones", &["BaseSkinRig.CtrlBones"]),
    ("MchBones", &["BaseSkinRig.MchBones"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "find_org_bones", "initialize", "build_control_node_parent",
    "get_child_chain_parent", "make_master_control", "configure_master_control", "make_master_control_widget",
    "make_mch_template_bone", "parent_mch_template_bone", "rig_org_bone", "add_parameters",
    "parameters_ui",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "make_control", kind: "BoolProperty", detail: "name='Control', default=True, description='Create a control bone for the copy'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


pub const RIG_TYPE: &str = "skin.transform.basic";
#[derive(Clone, Copy, Debug)] pub struct TransformParams { pub make_control: bool }
impl Default for TransformParams{fn default()->Self{Self{make_control:true}}}
impl TransformParams{
    pub fn master_control_name(&self,org:&str)->Option<String>{
        if self.make_control{Some(org.strip_prefix("ORG-").unwrap_or(org).to_string())}else{None} }
    pub fn template_bone_name(&self,org:&str)->String{
        format!("MCH-{}_template",org.strip_prefix("ORG-").unwrap_or(org)) }
}
pub fn find_org_bones(base:&str)->Vec<String>{vec![base.into()]}
/// The org bone copies the control node transform (or template if hidden).
pub fn org_constraint_source(make_control:bool)->&'static str{
    if make_control{"control"}else{"template"} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn names(){let p=TransformParams::default();
        assert_eq!(p.master_control_name("ORG-jaw").as_deref(),Some("jaw"));
        assert_eq!(org_constraint_source(false),"template");}}

