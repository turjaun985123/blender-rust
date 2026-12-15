//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_dynamic_override.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Dynamic overrides: rules that retarget library-override properties
//! at evaluation time — rule/property management, RNA-path parsing and
//! rename fixups, and gathering targets per ID.
/// Omission: RNA struct access; property values are a small enum and
/// paths are parsed textually.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_dynamic_override.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 271;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum OverrideValue { Float(f64), Int(i64), Bool(bool), String(String), Pointer(Option<u64>) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RulePropertyTag { None, Override, Reset }
#[derive(Clone, Debug, PartialEq)]
pub struct DynamicOverrideRuleProperty {
    pub rna_path: String,
    pub tag: RulePropertyTag,
    pub value: Option<OverrideValue>,
}
impl DynamicOverrideRuleProperty {
    /// Root identifier of the RNA path (before `.` or `[`).
    pub fn root_identifier(&self) -> &str {
        let end = self.rna_path.find(['.', '[']).unwrap_or(self.rna_path.len());
        &self.rna_path[..end]
    }
    pub fn parsed_path(&self) -> Vec<PathSegment> { parse_rna_path(&self.rna_path) }
}
#[derive(Clone, Debug, PartialEq)]
pub enum PathSegment { Property(String), Index(i64), Key(String) }
pub fn parse_rna_path(path: &str) -> Vec<PathSegment> {
    let mut out = Vec::new();
    let mut chars = path.chars().peekable();
    let mut current = String::new();
    while let Some(c) = chars.next() {
        match c {
            '.' => {
                if !current.is_empty() {
                    out.push(PathSegment::Property(std::mem::take(&mut current)));
                }
            }
            '[' => {
                if !current.is_empty() {
                    out.push(PathSegment::Property(std::mem::take(&mut current)));
                }
                let mut inner = String::new();
                let mut quoted = false;
                for c in chars.by_ref() {
                    if c == '"' { quoted = !quoted; continue; }
                    if c == ']' && !quoted { break; }
                    inner.push(c);
                }
                if let Ok(index) = inner.trim().parse::<i64>() {
                    out.push(PathSegment::Index(index));
                } else {
                    out.push(PathSegment::Key(inner.trim().to_string()));
                }
            }
            _ => current.push(c),
        }
    }
    if !current.is_empty() { out.push(PathSegment::Property(current)); }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct DynamicOverrideRule {
    pub name: String,
    pub properties: Vec<DynamicOverrideRuleProperty>,
}
impl DynamicOverrideRule {
    pub fn property_add(&mut self, rna_path: &str) -> &mut DynamicOverrideRuleProperty {
        if let Some(i) = self.properties.iter().position(|p| p.rna_path == rna_path) {
            return &mut self.properties[i];
        }
        self.properties.push(DynamicOverrideRuleProperty {
            rna_path: rna_path.into(), tag: RulePropertyTag::Override, value: None });
        self.properties.last_mut().unwrap()
    }
    pub fn property_lookup(&self, rna_path: &str) -> Option<&DynamicOverrideRuleProperty> {
        self.properties.iter().find(|p| p.rna_path == rna_path)
    }
    pub fn property_remove(&mut self, rna_path: &str) -> bool {
        let n = self.properties.len();
        self.properties.retain(|p| p.rna_path != rna_path);
        self.properties.len() != n
    }
    pub fn property_tag_set(&mut self, rna_path: &str, tag: RulePropertyTag) -> bool {
        match self.properties.iter_mut().find(|p| p.rna_path == rna_path) {
            Some(p) => { p.tag = tag; true }
            None => false,
        }
    }
    pub fn property_reset(&mut self, rna_path: &str) -> bool {
        self.property_tag_set(rna_path, RulePropertyTag::Reset)
    }
    /// Fix paths after an ID/property rename (`fix_rna_paths_rename`).
    pub fn fix_rna_paths_rename(&mut self, old_root: &str, new_root: &str) -> usize {
        let mut fixed = 0;
        for p in &mut self.properties {
            if p.root_identifier() == old_root {
                p.rna_path = format!("{new_root}{}", &p.rna_path[old_root.len()..]);
                fixed += 1;
            }
        }
        fixed
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DynamicOverrideRuleIdData {
    pub id: u64,
    pub rules: Vec<DynamicOverrideRule>,
}
impl DynamicOverrideRuleIdData {
    pub fn rule_lookup_by_name(&self, name: &str) -> Option<&DynamicOverrideRule> {
        self.rules.iter().find(|r| r.name == name)
    }
    pub fn rule_name_set(&mut self, index: usize, name: &str) -> bool {
        if index >= self.rules.len() { return false; }
        let mut unique = name.to_string();
        let mut i = 1;
        while self.rules.iter().enumerate()
            .any(|(j, r)| j != index && r.name == unique) {
            unique = format!("{name}.{i:03}");
            i += 1;
        }
        self.rules[index].name = unique;
        true
    }
    pub fn rule_remove(&mut self, name: &str) -> bool {
        let n = self.rules.len();
        self.rules.retain(|r| r.name != name);
        self.rules.len() != n
    }
    pub fn rule_move(&mut self, from: usize, to: usize) -> bool {
        if from >= self.rules.len() || to >= self.rules.len() { return false; }
        let rule = self.rules.remove(from);
        self.rules.insert(to, rule);
        true
    }
}

#[derive(Clone, Debug, Default)]
pub struct DynamicOverride {
    pub id_data: HashMap<u64, DynamicOverrideRuleIdData>,
}
impl DynamicOverride {
    pub fn rule_iddata_ensure_for_id(&mut self, id: u64)
        -> &mut DynamicOverrideRuleIdData {
        self.id_data.entry(id).or_insert_with(|| DynamicOverrideRuleIdData {
            id, rules: Vec::new() })
    }
    pub fn rule_iddata_lookup_for_id(&self, id: u64)
        -> Option<&DynamicOverrideRuleIdData> {
        self.id_data.get(&id)
    }
    pub fn rule_remove_for_id(&mut self, id: u64, name: &str) -> bool {
        self.id_data.get_mut(&id).map_or(false, |d| d.rule_remove(name))
    }
    /// All (id, rule) pairs targeting one ID.
    pub fn get_override_rules_for_id(&self, id: u64) -> Vec<&DynamicOverrideRule> {
        self.id_data.get(&id)
            .map(|d| d.rules.iter().collect()).unwrap_or_default()
    }
    pub fn gather_id_targets(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self.id_data.keys().copied().collect();
        ids.sort_unstable();
        ids
    }
    /// Apply a rule's values onto a target property map; Reset removes.
    pub fn apply_rule(rule: &DynamicOverrideRule,
                      target: &mut HashMap<String, OverrideValue>) {
        for prop in &rule.properties {
            match prop.tag {
                RulePropertyTag::Override => {
                    if let Some(value) = &prop.value {
                        target.insert(prop.rna_path.clone(), value.clone());
                    }
                }
                RulePropertyTag::Reset => { target.remove(&prop.rna_path); }
                RulePropertyTag::None => {}
            }
        }
    }
    /// Capture current target values back into the rule.
    pub fn update_rule_from_target(rule: &mut DynamicOverrideRule,
                                   target: &HashMap<String, OverrideValue>) {
        for prop in &mut rule.properties {
            if prop.tag == RulePropertyTag::Override {
                prop.value = target.get(&prop.rna_path).cloned();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rules() {
        assert_eq!(parse_rna_path("location[0]"),
                   vec![PathSegment::Property("location".into()), PathSegment::Index(0)]);
        assert_eq!(parse_rna_path("modifiers[\"Subsurf\"].levels"),
                   vec![PathSegment::Property("modifiers".into()),
                        PathSegment::Key("Subsurf".into()),
                        PathSegment::Property("levels".into())]);
        let mut overrides = DynamicOverride::default();
        let data = overrides.rule_iddata_ensure_for_id(7);
        data.rules.push(DynamicOverrideRule { name: "Rule".into(), properties: Vec::new() });
        let rule = &mut data.rules[0];
        rule.property_add("location[0]").value = Some(OverrideValue::Float(3.0));
        assert_eq!(rule.fix_rna_paths_rename("location", "delta_location"), 1);
        let mut target = HashMap::new();
        DynamicOverride::apply_rule(&data.rules[0], &mut target);
        assert_eq!(target.get("delta_location[0]"), Some(&OverrideValue::Float(3.0)));
        assert_eq!(overrides.gather_id_targets(), vec![7]);
    }
}
