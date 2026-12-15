//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Generator bookkeeping modelled; bpy access is the named
//! omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/base_generate.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 539;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy context/PoseBone/Bone access and rig class instantiation omitted (plugin/substitution/legacy handling, stage running, ownership and rig-tree building modelled)";

use std::collections::{BTreeMap, BTreeSet};

/// Stage invocation table: (invoke method, stage, mode). Generate
/// bones additionally auto-registers unregistered bones after each rig
/// and plugin.
pub const STAGE_INVOKERS: &[(&str, &str, &str)] = &[
    ("invoke_initialize", "initialize", "OBJECT"),
    ("invoke_prepare_bones", "prepare_bones", "EDIT"),
    ("invoke_generate_bones", "generate_bones", "EDIT"),
    ("invoke_parent_bones", "parent_bones", "EDIT"),
    ("invoke_configure_bones", "configure_bones", "OBJECT"),
    ("invoke_preapply_bones", "preapply_bones", "OBJECT"),
    ("invoke_apply_bones", "apply_bones", "EDIT"),
    ("invoke_rig_bones", "rig_bones", "OBJECT"),
    ("invoke_generate_widgets", "generate_widgets", "OBJECT"),
    ("invoke_finalize", "finalize", "OBJECT"),
];

/// `GeneratorPlugin`: per-generator singleton (keyed by class plus
/// init args upstream), priority 0, receives stage callbacks.
/// Registering a bone records no owner.
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratorPlugin {
    pub class_name: String,
    pub priority: i32,
}
impl GeneratorPlugin {
    pub fn new(class_name: &str) -> Self {
        Self { class_name: class_name.into(), priority: 0 }
    }
}

/// `SubstitutionRig`: proxy that replaces itself with other rigs.
/// `register_new_bone` is a no-op; params are cloned at construction.
#[derive(Debug, Clone, PartialEq)]
pub struct SubstitutionRig {
    pub base_bone: String,
    pub params_cloned: bool,
}
impl SubstitutionRig {
    pub fn new(base_bone: &str) -> Self {
        Self { base_bone: base_bone.into(), params_cloned: true }
    }
    /// Base implementation raises NotImplementedError upstream.
    pub fn substitute(&self) -> Result<Vec<String>, &'static str> {
        Err("NotImplementedError")
    }
}

/// Legacy rig script result handling: dict keys and their sinks, in
/// upstream processing order; a non-dict result's first element is
/// panel code.
pub const LEGACY_SCRIPT_KEYS: &[(&str, &str)] = &[
    ("script", "script.add_panel_code"),
    ("imports", "script.add_imports"),
    ("utilities", "script.add_utilities"),
    ("register", "script.register_classes"),
    ("register_drivers", "script.register_driver_functions"),
    ("register_props", "script.register_property per (prop, value)"),
    ("noparent_bones", "generator.disable_auto_parent per bone"),
];

/// Legacy org-bone extraction: the wrapped rig's `org_bones` list when
/// present, else just the base bone. Mode is restored to OBJECT after
/// construction and to EDIT after generate; `glue` runs at finalize.
pub fn legacy_org_bones(base_bone: &str, wrapped_org_bones: Option<&[String]>)
    -> Vec<String> {
    match wrapped_org_bones {
        Some(bones) => bones.to_vec(),
        None => vec![base_bone.to_string()],
    }
}

/// Rig instance record for tree building.
#[derive(Debug, Clone, PartialEq)]
pub struct RigRecord {
    pub base_bone: String,
    pub class_name: String,
    pub is_legacy: bool,
    pub org_bones: Vec<String>,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub child_bones: BTreeSet<String>,
    pub new_bones: BTreeMap<String, Option<String>>,
    pub derived_bones: BTreeMap<String, BTreeSet<String>>,
}

/// `BaseGenerator` state and bookkeeping.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseGenerator {
    pub rig_list: Vec<RigRecord>,
    pub root_rigs: Vec<usize>,
    /// Bone name to owning rig index (`None` for plugin/root bones).
    pub bone_owners: BTreeMap<String, Option<usize>>,
    pub derived_bones: BTreeMap<String, BTreeSet<String>>,
    pub plugin_list: Vec<GeneratorPlugin>,
    pub stage: Option<String>,
    pub noparent_bones: BTreeSet<String>,
    pub layer_group_priorities: BTreeMap<String, BTreeMap<String, f32>>,
    pub rig_id: String,
    pub org_rename_table: BTreeMap<String, String>,
}

impl BaseGenerator {
    /// Construction fails for library-override collections upstream.
    pub fn new(collection_is_library_override: bool, rig_id: String)
        -> Result<Self, &'static str> {
        if collection_is_library_override {
            return Err("Cannot generate rig into a library override collection. \
                        Select a different collection in the outliner");
        }
        Ok(Self { rig_list: Vec::new(), root_rigs: Vec::new(),
            bone_owners: BTreeMap::new(), derived_bones: BTreeMap::new(),
            plugin_list: Vec::new(), stage: None,
            noparent_bones: BTreeSet::new(),
            layer_group_priorities: BTreeMap::new(),
            rig_id, org_rename_table: BTreeMap::new() })
    }

    pub fn disable_auto_parent(&mut self, bone_name: &str) {
        self.noparent_bones.insert(bone_name.to_string());
    }

    /// `find_derived_bones`, optionally restricted to the owner's
    /// table, recursively by default.
    pub fn find_derived_bones(&self, bone_name: &str, by_owner: bool,
                              recursive: bool) -> BTreeSet<String> {
        let empty = BTreeMap::new();
        let table = if by_owner {
            match self.bone_owners.get(bone_name).cloned().flatten() {
                Some(owner) => &self.rig_list[owner].derived_bones,
                None => return BTreeSet::new(),
            }
        } else { &self.derived_bones };
        let _ = &empty;
        if !recursive {
            return table.get(bone_name).cloned().unwrap_or_default();
        }
        let mut result = BTreeSet::new();
        let mut stack = vec![bone_name.to_string()];
        while let Some(name) = stack.pop() {
            if let Some(children) = table.get(&name) {
                for child in children {
                    if result.insert(child.clone()) {
                        stack.push(child.clone());
                    }
                }
            }
        }
        result
    }

    pub fn set_layer_group_priority(&mut self, bone_name: &str,
                                    collections: &[String], priority: f32) {
        for coll in collections {
            self.layer_group_priorities.entry(bone_name.to_string())
                .or_default().insert(coll.clone(), priority);
        }
    }

    /// `rename_org_bone` guards: instantiate stage, not already
    /// renamed, not yet owned. Returns the actual new name (Blender
    /// may uniquify it; identity here).
    pub fn rename_org_bone(&mut self, old_name: &str, new_name: &str)
        -> Result<String, &'static str> {
        if self.stage.as_deref() != Some("instantiate") {
            return Err("rename_org_bone outside instantiate stage");
        }
        if self.org_rename_table.get(old_name).map(|s| s.as_str()) != Some(old_name) {
            return Err("bone already renamed");
        }
        if self.bone_owners.contains_key(old_name) {
            return Err("bone already owned");
        }
        self.org_rename_table.insert(old_name.to_string(), new_name.to_string());
        Ok(new_name.to_string())
    }

    /// Stage run order: all rigs, then plugins, allowing plugins to be
    /// appended during the run. Object/edit stage assertions (active
    /// object, mode, bone count unchanged) are the caller's checks.
    pub fn stage_run_order(&self, stage: &str) -> Vec<String> {
        let mut order: Vec<String> = self.rig_list.iter()
            .map(|r| format!("rig {}:{}", r.base_bone, stage)).collect();
        order.extend(self.plugin_list.iter()
            .map(|p| format!("plugin {}:{}", p.class_name, stage)));
        order
    }

    /// `__auto_register_bones`: claim unregistered bones for the rig
    /// (or no owner for plugins), warning for non-legacy rigs/plugins.
    pub fn auto_register_bones(&mut self, bone_names: &[String],
                               rig: Option<usize>, plugin_name: Option<&str>)
        -> Vec<String> {
        let mut warnings = Vec::new();
        for name in bone_names {
            if self.bone_owners.contains_key(name) { continue; }
            self.bone_owners.insert(name.clone(), rig);
            match rig {
                Some(index) => {
                    self.rig_list[index].new_bones.insert(name.clone(), None);
                    if !self.rig_list[index].is_legacy {
                        warnings.push(format!(
                            "WARNING: rig {} didn't register bone {}",
                            self.describe_rig(index), name));
                    }
                }
                None => warnings.push(format!(
                    "WARNING: plugin {} didn't register bone {}",
                    plugin_name.unwrap_or("?"), name)),
            }
        }
        warnings
    }

    pub fn describe_rig(&self, index: usize) -> String {
        let rig = &self.rig_list[index];
        format!("{} ({})", rig.class_name, rig.base_bone)
    }

    /// Register a created rig and claim its org bones, reporting
    /// conflicts with previous owners.
    pub fn add_rig(&mut self, rig: RigRecord) -> Vec<String> {
        let index = self.rig_list.len();
        let mut conflicts = Vec::new();
        for org in &rig.org_bones {
            if let Some(Some(old)) = self.bone_owners.get(org) {
                conflicts.push(format!(
                    "CONFLICT: bone {} is claimed by rigs {} and {}",
                    org, self.describe_rig(*old),
                    format!("{} ({})", rig.class_name, rig.base_bone)));
            }
            self.bone_owners.insert(org.clone(), Some(index));
        }
        self.rig_list.push(rig);
        conflicts
    }

    /// `__build_rig_tree_rec` over a bone hierarchy given as
    /// (name, parent) pairs in depth-first order. Connects rigs into
    /// parent/children, records child bones, and errors when a rig's
    /// bones sit under different parent rigs.
    pub fn build_rig_tree(&mut self, bones: &[(String, Option<String>)])
        -> Result<(), String> {
        let children_of: BTreeMap<Option<String>, Vec<String>> = {
            let mut map: BTreeMap<Option<String>, Vec<String>> = BTreeMap::new();
            for (name, parent) in bones {
                map.entry(parent.clone()).or_default().push(name.clone());
            }
            map
        };
        let mut handled: BTreeMap<usize, String> = BTreeMap::new();
        for root in children_of.get(&None).cloned().unwrap_or_default() {
            self.build_rec(&root, None, &children_of, &mut handled)?;
        }
        Ok(())
    }

    fn build_rec(&mut self, bone: &str, current: Option<usize>,
                 children_of: &BTreeMap<Option<String>, Vec<String>>,
                 handled: &mut BTreeMap<usize, String>) -> Result<(), String> {
        let rig = self.bone_owners.get(bone).cloned().flatten();
        let mut current = current;
        match rig {
            Some(index) if Some(index) == current => {}
            Some(index) if !handled.contains_key(&index) => {
                self.rig_list[index].parent = current;
                match current {
                    Some(parent) => self.rig_list[parent].children.push(index),
                    None => self.root_rigs.push(index),
                }
                handled.insert(index, bone.to_string());
                current = Some(index);
            }
            Some(index) => {
                if self.rig_list[index].parent != current {
                    return Err(format!(
                        "CONFLICT: bone {} owned by rig {} has different parent rig from {}",
                        bone, self.rig_list[index].base_bone, handled[&index]));
                }
                current = Some(index);
            }
            None => {
                if let Some(owner) = current {
                    self.rig_list[owner].child_bones.insert(bone.to_string());
                }
                self.bone_owners.insert(bone.to_string(), current);
            }
        }
        for child in children_of.get(&Some(bone.to_string())).cloned()
            .unwrap_or_default() {
            self.build_rec(&child, current, children_of, handled)?;
        }
        Ok(())
    }
}

/// Missing rig type handling in `__create_rigs`.
pub fn missing_rig_message(rig_type: &str, bone_name: &str) -> String {
    format!("Rig Type Missing: python module for type '{}' not found (bone: {})",
        rig_type, bone_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rig(base: &str, org: &[&str]) -> RigRecord {
        RigRecord { base_bone: base.into(), class_name: "Rig".into(),
            is_legacy: false, org_bones: org.iter().map(|s| s.to_string()).collect(),
            parent: None, children: Vec::new(), child_bones: BTreeSet::new(),
            new_bones: BTreeMap::new(), derived_bones: BTreeMap::new() }
    }
    #[test]
    fn tree_building_and_conflicts() {
        let mut gen = BaseGenerator::new(false, "id".into()).unwrap();
        gen.add_rig(rig("spine", &["spine"]));
        gen.add_rig(rig("arm", &["arm"]));
        let bones = vec![("spine".into(), None),
                         ("chest".into(), Some("spine".into())),
                         ("arm".into(), Some("chest".into()))];
        gen.build_rig_tree(&bones).unwrap();
        assert_eq!(gen.root_rigs, vec![0]);
        assert_eq!(gen.rig_list[1].parent, Some(0));
        assert!(gen.rig_list[0].child_bones.contains("chest"));
    }
    #[test]
    fn derived_bones_recursive() {
        let mut gen = BaseGenerator::new(false, "id".into()).unwrap();
        gen.derived_bones.insert("a".into(), ["b".to_string()].into_iter().collect());
        gen.derived_bones.insert("b".into(), ["c".to_string()].into_iter().collect());
        assert_eq!(gen.find_derived_bones("a", false, true).len(), 2);
        assert_eq!(gen.find_derived_bones("a", false, false).len(), 1);
    }
}
