//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Stage contract and bone-ownership structure modelled;
//! bpy types and utils mixins are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/base_rig.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 351;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy PoseBone/UILayout types and utils mixins/metaclass omitted (stage order, bone ownership, rig/component structure modelled)";

use std::collections::{BTreeMap, BTreeSet};

/// Generation stages in call order, with the mode each runs in and
/// what it may do. Every stage runs for all rigs before the next;
/// mode switching inside rigs is not allowed upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage {
    pub name: &'static str,
    pub mode: &'static str,
    pub contract: &'static str,
}
pub const STAGES: &[Stage] = &[
    Stage { name: "initialize", mode: "OBJECT",
        contract: "after all rig classes constructed; may not change armature" },
    Stage { name: "prepare_bones", mode: "EDIT",
        contract: "prepare ORG bones; may not add bones" },
    Stage { name: "generate_bones", mode: "EDIT",
        contract: "create all bones" },
    Stage { name: "parent_bones", mode: "EDIT",
        contract: "parent bones and edit-mode properties; may not add bones" },
    Stage { name: "configure_bones", mode: "OBJECT",
        contract: "bone properties, locks, layers; no edit-mode operations" },
    Stage { name: "preapply_bones", mode: "OBJECT",
        contract: "read bone matrices for applying to edit mode" },
    Stage { name: "apply_bones", mode: "EDIT",
        contract: "apply constraints to rest pose, final parenting; may not add bones" },
    Stage { name: "rig_bones", mode: "OBJECT",
        contract: "constraints and drivers; no edit-mode operations" },
    Stage { name: "generate_widgets", mode: "OBJECT",
        contract: "widget objects; no edit-mode operations" },
    Stage { name: "finalize", mode: "OBJECT",
        contract: "finishing touches; no edit-mode operations" },
];

pub fn stage_index(name: &str) -> Option<usize> {
    STAGES.iter().position(|s| s.name == name)
}

/// Ordering of stage-decorated methods: after the stage method itself,
/// in first-definition order, scanning class bodies in reverse MRO
/// order for inheritance. Modelled as a stable sort by
/// (reverse-MRO class rank, definition index), keeping the first
/// definition of an overridden name.
pub fn order_stage_methods(methods: &[(&str, usize, usize)]) -> Vec<String> {
    // (name, reverse-MRO rank, definition index)
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut kept: Vec<(&str, usize, usize)> = Vec::new();
    for entry in methods {
        if seen.insert(entry.0) { kept.push(*entry); }
    }
    kept.sort_by_key(|(_, rank, index)| (*rank, *index));
    kept.into_iter().map(|(name, _, _)| name.to_string()).collect()
}

/// Bone name container: single name, list, or nested dictionary
/// (`BoneDict`), flattened for ownership queries.
#[derive(Debug, Clone, PartialEq)]
pub enum BoneNames {
    Single(String),
    List(Vec<String>),
    Dict(BTreeMap<String, BoneNames>),
}
impl BoneNames {
    pub fn flatten(&self) -> Vec<String> {
        match self {
            BoneNames::Single(name) => vec![name.clone()],
            BoneNames::List(names) => names.clone(),
            BoneNames::Dict(map) => map.values().flat_map(|v| v.flatten()).collect(),
        }
    }
}

/// Toplevel bone containers of a rig.
#[derive(Debug, Clone, PartialEq)]
pub struct ToplevelBones {
    pub org: BoneNames,
    pub ctrl: BoneNames,
    pub mch: BoneNames,
    pub deform: BoneNames,
}

/// `BaseRig` state: identity, bone containers and ownership tables.
/// Generator/object/script/params references are names here; the
/// generator-side ownership maps are updated through `register_new_bone`
/// returning the (bone, derived-from) pair to record.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseRig {
    pub base_bone: String,
    pub bones: ToplevelBones,
    pub rigify_parent: Option<String>,
    pub rigify_children: Vec<String>,
    pub rigify_org_bones: BTreeSet<String>,
    pub rigify_child_bones: BTreeSet<String>,
    /// Created bones mapped to the original they derived from.
    pub rigify_new_bones: BTreeMap<String, Option<String>>,
    pub rigify_derived_bones: BTreeMap<String, BTreeSet<String>>,
}

impl BaseRig {
    /// Construction: org bones from `find_org_bones` (default: just
    /// the base bone), empty ctrl/mch/deform containers.
    pub fn new(base_bone: &str, org_bones: BoneNames) -> Self {
        let rigify_org_bones: BTreeSet<String> =
            org_bones.flatten().into_iter().collect();
        Self { base_bone: base_bone.to_string(),
            bones: ToplevelBones { org: org_bones,
                ctrl: BoneNames::Dict(BTreeMap::new()),
                mch: BoneNames::Dict(BTreeMap::new()),
                deform: BoneNames::Dict(BTreeMap::new()) },
            rigify_parent: None, rigify_children: Vec::new(),
            rigify_org_bones, rigify_child_bones: BTreeSet::new(),
            rigify_new_bones: BTreeMap::new(),
            rigify_derived_bones: BTreeMap::new() }
    }

    pub fn default_org_bones(base_bone: &str) -> BoneNames {
        BoneNames::List(vec![base_bone.to_string()])
    }

    /// `register_new_bone`: record ownership locally; the caller
    /// mirrors it into the generator's `bone_owners`/`derived_bones`.
    pub fn register_new_bone(&mut self, new_name: &str, old_name: Option<&str>) {
        self.rigify_new_bones.insert(new_name.to_string(),
            old_name.map(|s| s.to_string()));
        if let Some(old) = old_name {
            self.rigify_derived_bones.entry(old.to_string())
                .or_default().insert(new_name.to_string());
        }
    }
}

/// Parameter/UI hooks rigs may override; defaults do nothing.
pub const PARAMETER_HOOKS: &[&str] =
    &["add_parameters", "parameters_ui", "on_parameter_update"];

/// `RigUtility`: delegates bone registration to its owner rig.
#[derive(Debug, Clone, PartialEq)]
pub struct RigUtility {
    pub owner_base_bone: String,
}
impl RigUtility {
    pub fn register_new_bone(&self, rig: &mut BaseRig,
                             new_name: &str, old_name: Option<&str>) {
        rig.register_new_bone(new_name, old_name);
    }
}

/// `LazyRigComponent`: starts disabled; enabling appends it to the
/// owner's sub-objects exactly once. `RigComponent` enables itself
/// on construction.
#[derive(Debug, Clone, PartialEq)]
pub struct LazyRigComponent {
    pub owner_base_bone: String,
    pub is_component_enabled: bool,
}
impl LazyRigComponent {
    pub fn new(owner_base_bone: &str) -> Self {
        Self { owner_base_bone: owner_base_bone.into(), is_component_enabled: false }
    }
    pub fn enable_component(&mut self, owner_sub_objects: &mut Vec<String>,
                            component_name: &str) {
        if !self.is_component_enabled {
            self.is_component_enabled = true;
            owner_sub_objects.push(component_name.to_string());
        }
    }
}
pub fn rig_component(owner_base_bone: &str, owner_sub_objects: &mut Vec<String>,
                     component_name: &str) -> LazyRigComponent {
    let mut component = LazyRigComponent::new(owner_base_bone);
    component.enable_component(owner_sub_objects, component_name);
    component
}

/// The `stage` decorator container exposes one decorator per stage.
pub fn stage_decorators() -> Vec<&'static str> {
    STAGES.iter().map(|s| s.name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rig_ownership() {
        let mut rig = BaseRig::new("spine", BaseRig::default_org_bones("spine"));
        assert!(rig.rigify_org_bones.contains("spine"));
        rig.register_new_bone("DEF-spine", Some("spine"));
        assert!(rig.rigify_derived_bones["spine"].contains("DEF-spine"));
        assert_eq!(STAGES.len(), 10);
        assert_eq!(stage_index("rig_bones"), Some(7));
    }
    #[test]
    fn lazy_component_enables_once() {
        let mut subs = Vec::new();
        let mut comp = LazyRigComponent::new("spine");
        comp.enable_component(&mut subs, "ik");
        comp.enable_component(&mut subs, "ik");
        assert_eq!(subs.len(), 1);
    }
}
