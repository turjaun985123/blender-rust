//! Skin glue: attach a bone to a control node (child/mirror/reparent), optional added constraint, bridge variant.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/skin/glue.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/skin/glue.py";
pub const ORIGINAL_LINES: u32 = 325;
pub const STATUS: &str = "written-partial: bpy EditBone/PoseBone creation, constraints, drivers, widgets and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["SubstitutionRig"]),
    ("BaseGlueRig", &["BaseSkinRig", "RelinkConstraintsMixin"]),
    ("SimpleGlueRig", &["BaseGlueRig"]),
    ("BridgeGlueRig", &["BaseGlueRig", "BasicChainRig"]),
    ("PositionQueryNode", &["ControlQueryNode"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "add_parameters", "parameters_ui", "create_sample", "substitute",
    "initialize", "init_glue_nodes", "rig_glue_constraints", "find_relink_target",
    "find_org_bones", "parent_org_bone", "rig_org_bone", "prepare_glue_nodes",
    "rig_org_chain", "__init__", "output_bone", "parent_bones",
    "apply_bones", "rig_bones",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "skin_glue_head_mode", kind: "EnumProperty", detail: "name='Glue Mode', items=[('CHILD', 'Child Of Control', 'The glue bone becomes a child of the control bone'), ('MIRROR', 'Mirror Of Control', 'The glue bone becomes a sibling of the control bone with Copy Transforms'), ('REPARENT', 'Mirror With Parents', 'The glue bone keeps its parent, but uses Copy Transforms to group both local and parent induced motion of the control into local space'), ('BRIDGE', 'Deformation Bridge', 'Other than adding glue constraints to the control, the rig acts as a one segment basic deform chain')], default='CHILD', description='Specifies how the glue bone is rigged to the control at the bone head location'" },
    ParamSpec { name: "skin_glue_use_tail", kind: "BoolProperty", detail: "name='Use Tail Target', default=False, description='Find the control at the bone tail location and use it to relink TARGET or any constraints without an assigned subtarget or relink spec'" },
    ParamSpec { name: "skin_glue_tail_reparent", kind: "BoolProperty", detail: "name='Target Local With Parents', default=False, description='Include transformations induced by target parents into target local space'" },
    ParamSpec { name: "skin_glue_add_constraint", kind: "EnumProperty", detail: "name='Add Constraint', items=[('NONE', 'No New Constraint', \"Don't add new constraints\"), ('COPY_LOCATION', 'Copy Location (Local)', 'Add a constraint to copy Local Location with Offset. If the owner and target control rest orientations are different, the global movement direction will change accordingly'), ('COPY_LOCATION_OWNER', 'Copy Location (Local, Owner Orientation)', 'Add a constraint to copy Local Location (Owner Orientation) with Offset. Even if the owner and target controls have different rest orientations, the global movement direction would be the same')], default='NONE', description='Add one of the common constraints linking the control to the tail target'" },
    ParamSpec { name: "skin_glue_add_constraint_influence", kind: "FloatProperty", detail: "name='Influence', default=1.0, min=0, max=1, description='Influence of the added constraint'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


pub const RIG_TYPE: &str = "skin.glue";
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum GlueMode { Child, Mirror, Reparent }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum AddedConstraint { None, CopyLocation, CopyRotation, CopyTransforms }
#[derive(Clone, Copy, Debug)]
pub struct GlueParams { pub mode: GlueMode, pub use_tail: bool, pub tail_reparent: bool,
    pub add_constraint: AddedConstraint, pub influence: f64 }
impl Default for GlueParams{fn default()->Self{Self{mode:GlueMode::Child,use_tail:false,
    tail_reparent:false,add_constraint:AddedConstraint::None,influence:1.0}}}
impl GlueParams{
    pub fn parse_mode(s:&str)->Result<GlueMode,String>{match s{"CHILD"=>Ok(GlueMode::Child),
        "MIRROR"=>Ok(GlueMode::Mirror),"REPARENT"=>Ok(GlueMode::Reparent),
        o=>Err(format!("unknown glue mode {o}"))}}
    /// Constraint the glue mechanism installs for the mode itself.
    pub fn mode_constraint(&self)->Option<&'static str>{match self.mode{
        GlueMode::Child=>None,GlueMode::Mirror|GlueMode::Reparent=>Some("COPY_TRANSFORMS")}}
    pub fn added_constraint_name(&self)->Option<&'static str>{match self.add_constraint{
        AddedConstraint::None=>None,AddedConstraint::CopyLocation=>Some("COPY_LOCATION"),
        AddedConstraint::CopyRotation=>Some("COPY_ROTATION"),
        AddedConstraint::CopyTransforms=>Some("COPY_TRANSFORMS")}}
    pub fn clamped_influence(&self)->f64{self.influence.clamp(0.,1.)}
}
/// Which end of the org bone the glue query node attaches to.
pub fn query_end(use_tail:bool)->&'static str{if use_tail{"tail"}else{"head"}}
/// Substitution dispatch: bridge glue when the chain has multiple orgs.
pub fn glue_variant(org_count:usize)->&'static str{if org_count>1{"bridge"}else{"simple"}}
/// Relink target resolution: explicit subtarget wins, else tail/head query.
pub fn relink_target<'a>(explicit:Option<&'a str>,queried:Option<&'a str>)->Option<&'a str>{
    explicit.or(queried) }
#[cfg(test)] mod tests{use super::*;
    #[test] fn glue(){assert_eq!(GlueParams::parse_mode("MIRROR").unwrap(),GlueMode::Mirror);
        assert_eq!(glue_variant(3),"bridge"); assert_eq!(relink_target(None,Some("x")),Some("x"));}}

