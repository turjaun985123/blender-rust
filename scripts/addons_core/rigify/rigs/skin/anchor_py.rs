//! Skin anchor: single control node anchoring a deform bone, optional extra deform and hidden control.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/skin/anchor.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/skin/anchor.py";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["BaseSkinChainRigWithRotationOption", "RelinkConstraintsMixin"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "create_sample", "find_org_bones", "initialize", "init_control_nodes",
    "make_control_node_widget", "extend_control_node_rig", "parent_org_chain", "make_deform_bone",
    "parent_deform_chain", "add_parameters", "parameters_ui",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "make_extra_deform", kind: "BoolProperty", detail: "name='Extra Deform', default=False, description='Create an optional deform bone'" },
    ParamSpec { name: "skin_anchor_hide", kind: "BoolProperty", detail: "name='Suppress Control', default=False, description='Make the control bone a mechanism bone invisible to the user and only affected by constraints'" },
    ParamSpec { name: "pivot_master_widget_type", kind: "StringProperty", detail: "name='Widget Type', default='cube', description='Choose the type of the widget to create'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


pub const RIG_TYPE: &str = "skin.anchor";
#[derive(Clone, Debug)]
pub struct AnchorParams { pub extra_deform: bool, pub hide_control: bool, pub widget_type: String }
impl Default for AnchorParams{fn default()->Self{Self{extra_deform:false,hide_control:false,widget_type:"cube".into()}}}
impl AnchorParams{
    /// Hidden anchors become mechanism bones: MCH- prefix, no widget.
    pub fn control_name(&self,org:&str)->String{
        let base=org.strip_prefix("ORG-").unwrap_or(org);
        if self.hide_control {format!("MCH-{base}")} else {base.to_string()} }
    pub fn widget(&self)->Option<&str>{if self.hide_control{None}else{Some(&self.widget_type)}}
    pub fn deform_bones(&self,org:&str)->Vec<String>{
        let base=org.strip_prefix("ORG-").unwrap_or(org);
        let mut v=vec![format!("DEF-{base}")];
        if self.extra_deform {v.push(format!("DEF-{base}.001"));} v }
}
/// Anchor takes the org bone as its only org; children are not consumed.
pub fn find_org_bones(base:&str)->Vec<String>{vec![base.into()]}
#[cfg(test)] mod tests{use super::*;
    #[test] fn anchor(){let p=AnchorParams{hide_control:true,..Default::default()};
        assert_eq!(p.control_name("ORG-brow.L"),"MCH-brow.L"); assert!(p.widget().is_none());}}

