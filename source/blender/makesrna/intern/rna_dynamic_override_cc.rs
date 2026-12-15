//! RNA surface for dynamic overrides: rules that replace property values
//! of a target data-block at evaluation time, their target filters, and
//! the per-property override/original value storage.
//!
//! The local model keeps values in ordered maps keyed by RNA path, so
//! add/remove/reset/apply/update-from-target have real effects. The
//! runtime-generated RNA structs and depsgraph tagging of the real
//! system are the named omissions; tags are recorded as events here.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_dynamic_override.cc";
pub const ORIGINAL_LINES: usize = 779;
pub const STATUS: &str = "written-partial: runtime-generated override/original value RNA structs, BKE dynamic-override evaluation, real depsgraph relations tagging (recorded as events)";

pub const ID_RECALC_TRANSFORM: u32 = 1 << 0;
pub const ID_RECALC_PARAMETERS: u32 = 1 << 21;
pub const ID_RECALC_SYNC_TO_EVAL: u32 = 1 << 13;
pub const ID_RECALC_DYNAMIC_OVERRIDE: u32 = 1 << 28;
pub const ID_OB: i32 = 0x4f42; // 'OB'

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str, pub kind: &'static str, pub subtype: &'static str,
    pub label: &'static str, pub description: &'static str, pub sdna: &'static str,
    pub sdna_flag: &'static str, pub struct_type: &'static str,
    pub hard_min: f64, pub hard_max: f64, pub soft_min: f64, pub soft_max: f64,
    pub step: f64, pub precision: i32, pub animatable: bool, pub editable: bool,
    pub update: &'static str, pub items: &'static str, pub default_value: &'static str,
}
#[allow(clippy::too_many_arguments)]
pub const fn p(identifier: &'static str, kind: &'static str, subtype: &'static str, label: &'static str, description: &'static str, sdna: &'static str, sdna_flag: &'static str, struct_type: &'static str, hard_min: f64, hard_max: f64, soft_min: f64, soft_max: f64, step: f64, precision: i32, animatable: bool, editable: bool, update: &'static str, items: &'static str, default_value: &'static str) -> PropDef {
    PropDef { identifier, kind, subtype, label, description, sdna, sdna_flag, struct_type, hard_min, hard_max, soft_min, soft_max, step, precision, animatable, editable, update, items, default_value }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef { pub identifier: &'static str, pub base: &'static str, pub label: &'static str, pub description: &'static str, pub sdna: &'static str }
pub const STRUCTS: &[StructDef] = &[
    StructDef { identifier: "DynamicOverrideRuleTargetFilter", base: "", label: "Dynamic Override Rule Target Filter", description: "Define which ID(s) are affected by this rule", sdna: "DynamicOverrideRuleTargetFilter" },
    StructDef { identifier: "DynamicOverrideRuleTargetFilterIDSingle", base: "DynamicOverrideRuleTargetFilter", label: "Dynamic Override Rule Target Filter Single ID", description: "Rules with this type of filter only affect a single ID", sdna: "DynamicOverrideRuleTargetFilter" },
    StructDef { identifier: "DynamicOverrideRuleProperty", base: "", label: "Dynamic Override Rule Property", description: "Data for the override of an RNA property of the data matching this rule", sdna: "DynamicOverrideRuleProperty" },
    StructDef { identifier: "DynamicOverrideRuleProperties", base: "", label: "Dynamic Override Rule Properties", description: "Collection of dynamic override rule properties", sdna: "DynamicOverrideRule" },
    StructDef { identifier: "DynamicOverrideRuleIDDataOverrideValues", base: "", label: "Dynamic Override IDData Rule Property Override Values", description: "Dynamically-defined struct representing the overridden properties and their value storage", sdna: "DynamicOverrideRuleIDData" },
    StructDef { identifier: "DynamicOverrideRuleIDDataOriginalValues", base: "", label: "Dynamic Override IDData Rule Property Original Values", description: "Dynamically-defined struct representing the overridden properties and their original value storage", sdna: "DynamicOverrideRuleIDData" },
    StructDef { identifier: "DynamicOverrideRuleIDData", base: "DynamicOverrideRule", label: "Dynamic Override IDData Rule", description: "Dynamic override rule for a given data-block properties", sdna: "DynamicOverrideRuleIDData" },
    StructDef { identifier: "DynamicOverrideRule", base: "", label: "Dynamic Override Rule", description: "Base type for all types of dynamic override rules", sdna: "DynamicOverrideRule" },
    StructDef { identifier: "DynamicOverrideRules", base: "", label: "Dynamic Override Rules", description: "Collection of dynamic override rules", sdna: "DynamicOverride" },
    StructDef { identifier: "DynamicOverride", base: "ID", label: "Dynamic Override", description: "Set of rules overriding values of data at evaluation time", sdna: "DynamicOverride" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum RuleTargetFilterType { Unknown = 0, IdSingle = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum RuleType { Unknown = 0, IdData = 1 }
pub const RULE_FLAG_IS_MUTED: i16 = 1 << 0;
pub const RULE_PROPERTY_FLAG_IS_MUTED: i16 = 1 << 0;

pub const DYNAMIC_OVERRIDE_PROPERTIES: &[PropDef] = &[
    p("id_type","enum","PROP_NONE","Data-Block Type","Type of data-block that can be used as target by this rule","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,false,"","rna_enum_id_type_items",""),
    p("target_id","pointer","PROP_NONE","Target Data-Block","Data-block affected by this rule","","","ID",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicOverrideRuleTargetFilter_relations__update","",""),
    p("rna_path","string","PROP_NONE","RNA Path","RNA path to the property of the ID affected by this rule","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicOverrideRuleProperty_relations__update","",""),
    p("is_muted","bool","PROP_NONE","Muted","Whether this override property is muted or not","flag","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicOverrideRuleProperty_relations__update","",""),
    p("property_identifier","string","PROP_NONE","Property Identifier","Name of the RNA property dynamically generated to represent this data in the current  Dynamic Override Rule, and store the matching new override values","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,false,"","",""),
    p("is_rnapath_invalid","bool","PROP_NONE","Invlid RNA PAth","Whether this override property's RNA path is invalid","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,false,"","",""),
    p("reset","function","PROP_NONE","","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("apply_to_target","function","PROP_NONE","","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("update_from_target","function","PROP_NONE","","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("add_for_rnapath","function","PROP_NONE","","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("remove","function","PROP_NONE","","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("override_values","pointer","PROP_NONE","Override Values","Dynamically generated container for all override values, matching the override  properties","","","DynamicOverrideRuleIDDataOverrideValues",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("original_values","pointer","PROP_NONE","Original Values","Dynamically generated container for all original values (values of the target  properties at the time the overrides were created), matching the override properties","","","DynamicOverrideRuleIDDataOriginalValues",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("properties","collection","PROP_NONE","Properties","List of RNA-based dynamic override rule properties","","","DynamicOverrideRuleProperty",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("name","string","PROP_NONE","Name","Name (and unique identifier within its DynamicOverride owner) of a rule","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("is_muted","bool","PROP_NONE","Muted","Whether this override rule is muted or not","flag","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"rna_DynamicOverrideRule_relations__update","",""),
    p("target_filter","pointer","PROP_NONE","Target Filter","Set of options to control which IDs are affected by this rule","","","DynamicOverrideRuleTargetFilter",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("ensure_for_iddata","function","PROP_NONE","","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("remove","function","PROP_NONE","","","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("rules","collection","PROP_NONE","Rules","List of dynamic override rules","","","DynamicOverrideRule",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
];
pub const DYNAMIC_OVERRIDE_FUNCTION_PARAMETERS: &[PropDef] = &[
    p("property","pointer","PROP_NONE","New Property","Newly created override property in the rule","","","DynamicOverrideRuleProperty",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("rna_path","string","PROP_NONE","RNA Path","The RNA path from the data matched by this rule to the overridden property","","","",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("property","pointer","PROP_NONE","Property","Override property to be deleted from the rule","","","DynamicOverrideRuleProperty",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("rule","pointer","PROP_NONE","New Rule","Newly created dynamic override rule for the given target ID, or the matching existing  one","","","DynamicOverrideRule",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("target_id","pointer","PROP_NONE","Target Data-Block","Data-block affected by the rule","","","ID",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
    p("rule","pointer","PROP_NONE","Rule","Dynamic override rule to be deleted","","","DynamicOverrideRule",f64::NAN,f64::NAN,f64::NAN,f64::NAN,0.0,0,true,true,"","",""),
];

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Value { Bool(bool), Int(i64), Float(f64), Text(String) }

#[derive(Clone, Debug, PartialEq)]
pub struct IdRef { pub name: String, pub id_type: i32 }

/// Recorded substitute for depsgraph tagging / notifiers.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    TagId { name: String, recalc: u32 },
    RelationsTag,
    DynOverrideChanged,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TargetFilter {
    pub filter_type: RuleTargetFilterType,
    pub id_type: i32,
    pub target_id: Option<IdRef>,
}

impl Default for TargetFilter {
    fn default() -> Self {
        Self { filter_type: RuleTargetFilterType::Unknown, id_type: ID_OB, target_id: None }
    }
}

impl TargetFilter {
    pub fn refine(&self) -> &'static str {
        match self.filter_type {
            RuleTargetFilterType::IdSingle => "DynamicOverrideRuleTargetFilterIDSingle",
            RuleTargetFilterType::Unknown => "DynamicOverrideRuleTargetFilter",
        }
    }
    /// RNA type the target pointer accepts, derived from `id_type`.
    pub fn target_id_type(&self) -> i32 { self.id_type }
    pub fn target_id_poll(&self, value: &IdRef) -> bool { value.id_type == self.id_type }

    /// Setting a new target tags the previous one for re-evaluation.
    pub fn set_target_id(&mut self, value: Option<IdRef>, events: &mut Vec<Event>) {
        if self.target_id.is_some() {
            self.tag_target(events);
        }
        self.target_id = value;
    }
    pub fn tag_target(&self, events: &mut Vec<Event>) {
        if let Some(target) = &self.target_id {
            for recalc in [ID_RECALC_DYNAMIC_OVERRIDE, ID_RECALC_SYNC_TO_EVAL,
                           ID_RECALC_PARAMETERS, ID_RECALC_TRANSFORM] {
                events.push(Event::TagId { name: target.name.clone(), recalc });
            }
        }
    }
    pub fn relations_update(&self, events: &mut Vec<Event>) {
        if self.target_id.is_some() {
            self.tag_target(events);
        }
        events.push(Event::RelationsTag);
    }
    pub fn path(&self, rule_name: &str) -> String {
        format!("rules[\"{}\"].target_filter", escape(rule_name))
    }
}

/// Escape a name for embedding in a quoted RNA path segment.
pub fn escape(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuleProperty {
    pub rna_path: String,
    pub flag: i16,
    pub rna_path_invalid: bool,
}

impl RuleProperty {
    pub fn is_muted(&self) -> bool { self.flag & RULE_PROPERTY_FLAG_IS_MUTED != 0 }
    pub fn set_muted(&mut self, muted: bool) {
        if muted { self.flag |= RULE_PROPERTY_FLAG_IS_MUTED; }
        else { self.flag &= !RULE_PROPERTY_FLAG_IS_MUTED; }
    }
    pub fn is_rnapath_invalid(&self) -> bool { self.rna_path_invalid }
    pub fn path(&self, rule_name: &str) -> String {
        format!("rules[\"{}\"].properties[\"{}\"]", escape(rule_name), escape(&self.rna_path))
    }
    /// Identifier of the generated storage property for this path: the
    /// final path component, sanitized to a plain identifier.
    pub fn property_identifier(&self) -> String {
        let tail = self.rna_path.rsplit(['.', '[']).next().unwrap_or("");
        let tail = tail.trim_matches(|c| c == ']' || c == '"' || c == '\'');
        let mut ident: String = tail.chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
        if ident.is_empty() || ident.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            ident.insert(0, '_');
        }
        ident
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub name: String,
    pub rule_type: RuleType,
    pub flag: i16,
    pub target_filter: TargetFilter,
    pub properties: Vec<RuleProperty>,
    pub override_values: BTreeMap<String, Value>,
    pub original_values: BTreeMap<String, Value>,
}

impl Rule {
    pub fn new_iddata(name: &str, target: IdRef) -> Self {
        Self {
            name: name.into(), rule_type: RuleType::IdData, flag: 0,
            target_filter: TargetFilter {
                filter_type: RuleTargetFilterType::IdSingle,
                id_type: target.id_type, target_id: Some(target),
            },
            properties: Vec::new(),
            override_values: BTreeMap::new(), original_values: BTreeMap::new(),
        }
    }
    pub fn refine(&self) -> &'static str {
        match self.rule_type {
            RuleType::IdData => "DynamicOverrideRuleIDData",
            RuleType::Unknown => "DynamicOverrideRule",
        }
    }
    pub fn path(&self) -> String { format!("rules[\"{}\"]", escape(&self.name)) }
    pub fn is_muted(&self) -> bool { self.flag & RULE_FLAG_IS_MUTED != 0 }
    pub fn set_muted(&mut self, muted: bool) {
        if muted { self.flag |= RULE_FLAG_IS_MUTED; } else { self.flag &= !RULE_FLAG_IS_MUTED; }
    }
    pub fn override_values_path(&self) -> String {
        format!("rules[\"{}\"].override_values", escape(&self.name))
    }
    pub fn original_values_path(&self) -> String {
        format!("rules[\"{}\"].original_values", escape(&self.name))
    }

    pub fn update(&self, events: &mut Vec<Event>) {
        if let Some(target) = &self.target_filter.target_id {
            events.push(Event::TagId { name: target.name.clone(), recalc: ID_RECALC_DYNAMIC_OVERRIDE });
        }
    }
    pub fn relations_update(&self, events: &mut Vec<Event>) {
        if self.target_filter.target_id.is_some() {
            self.target_filter.tag_target(events);
        }
        self.update(events);
        events.push(Event::RelationsTag);
    }
    pub fn property_update(&self, owner_name: &str, events: &mut Vec<Event>) {
        events.push(Event::TagId { name: owner_name.into(), recalc: ID_RECALC_PARAMETERS });
        self.target_filter.tag_target(events);
    }
    pub fn property_relations_update(&self, owner_name: &str, events: &mut Vec<Event>) {
        self.property_update(owner_name, events);
        events.push(Event::RelationsTag);
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DynamicOverride {
    pub name: String,
    pub rules: Vec<Rule>,
    pub events: Vec<Event>,
}

impl DynamicOverride {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), rules: Vec::new(), events: Vec::new() }
    }

    /// Rename a rule, keeping names unique within the owner by suffixing.
    pub fn set_rule_name(&mut self, index: usize, value: &str) -> Option<String> {
        if index >= self.rules.len() {
            return None;
        }
        let mut candidate = value.to_string();
        let mut suffix = 1;
        while self.rules.iter().enumerate().any(|(i, r)| i != index && r.name == candidate) {
            suffix += 1;
            candidate = format!("{value}.{suffix:03}");
        }
        self.rules[index].name = candidate.clone();
        Some(candidate)
    }

    /// Return the IDData rule for `target`, creating it if absent.
    pub fn ensure_for_iddata(&mut self, target: IdRef) -> usize {
        if let Some(i) = self.rules.iter().position(|r| {
            r.rule_type == RuleType::IdData
                && r.target_filter.target_id.as_ref().is_some_and(|t| t.name == target.name)
        }) {
            return i;
        }
        let name = target.name.clone();
        self.rules.push(Rule::new_iddata(&name, target));
        self.events.push(Event::DynOverrideChanged);
        self.rules.len() - 1
    }

    pub fn remove_rule(&mut self, index: usize) -> Result<Rule, String> {
        if index >= self.rules.len() {
            return Err("Dynamic override rule does not exist in this dynamic override data-block".into());
        }
        let rule = self.rules.remove(index);
        self.events.push(Event::DynOverrideChanged);
        Ok(rule)
    }

    /// Add a property override by RNA path; duplicate paths return the
    /// existing entry. `current` seeds both original and override values.
    pub fn add_property(&mut self, rule_index: usize, rna_path: &str, current: Option<Value>)
        -> Result<usize, String>
    {
        let rule = self.rules.get_mut(rule_index)
            .ok_or_else(|| "Cannot find the dynamic override rule owning this property".to_string())?;
        if rule.rule_type != RuleType::IdData {
            return Err("This dynamic override rule cannot contain RNA-based properties".into());
        }
        if let Some(i) = rule.properties.iter().position(|p| p.rna_path == rna_path) {
            return Ok(i);
        }
        rule.properties.push(RuleProperty { rna_path: rna_path.into(), flag: 0, rna_path_invalid: rna_path.is_empty() });
        if let Some(value) = current {
            rule.original_values.insert(rna_path.into(), value.clone());
            rule.override_values.insert(rna_path.into(), value);
        }
        self.events.push(Event::DynOverrideChanged);
        Ok(rule.properties.len() - 1)
    }

    pub fn remove_property(&mut self, rule_index: usize, rna_path: &str) -> Result<(), String> {
        let rule = self.rules.get_mut(rule_index)
            .ok_or_else(|| "Cannot find the dynamic override rule owning this property".to_string())?;
        if rule.rule_type != RuleType::IdData {
            return Err("This dynamic override rule cannot conatin RNA-based properties".into());
        }
        let pos = rule.properties.iter().position(|p| p.rna_path == rna_path)
            .ok_or_else(|| "Property does not exist in this dynamic override rule".to_string())?;
        rule.properties.remove(pos);
        rule.override_values.remove(rna_path);
        rule.original_values.remove(rna_path);
        self.events.push(Event::DynOverrideChanged);
        Ok(())
    }

    /// Change a property's RNA path, moving its stored values along.
    pub fn set_property_rna_path(&mut self, rule_index: usize, prop_index: usize, new_path: &str)
        -> Result<(), String>
    {
        let rule = self.rules.get_mut(rule_index)
            .ok_or_else(|| "Cannot find the dynamic override rule owning this property".to_string())?;
        if rule.rule_type != RuleType::IdData {
            return Ok(());
        }
        let old = rule.properties.get(prop_index)
            .ok_or_else(|| "Property does not exist in this dynamic override rule".to_string())?
            .rna_path.clone();
        if let Some(v) = rule.override_values.remove(&old) {
            rule.override_values.insert(new_path.into(), v);
        }
        if let Some(v) = rule.original_values.remove(&old) {
            rule.original_values.insert(new_path.into(), v);
        }
        let prop = &mut rule.properties[prop_index];
        prop.rna_path = new_path.into();
        prop.rna_path_invalid = new_path.is_empty();
        Ok(())
    }

    fn property_mut(&mut self, rule_index: usize, rna_path: &str) -> Result<&mut Rule, String> {
        let rule = self.rules.get_mut(rule_index)
            .ok_or_else(|| "Cannot find the dynamic override rule owning this property".to_string())?;
        if !rule.properties.iter().any(|p| p.rna_path == rna_path) {
            return Err("Cannot find the dynamic override rule owning this property".into());
        }
        Ok(rule)
    }

    /// Override value back to the captured original.
    pub fn reset_property(&mut self, rule_index: usize, rna_path: &str) -> Result<(), String> {
        let rule = self.property_mut(rule_index, rna_path)?;
        if let Some(original) = rule.original_values.get(rna_path).cloned() {
            rule.override_values.insert(rna_path.into(), original);
        }
        Ok(())
    }

    /// Write the override value into the target's value map.
    pub fn apply_to_target(&mut self, rule_index: usize, rna_path: &str,
                           target_values: &mut BTreeMap<String, Value>) -> Result<(), String> {
        let rule = self.property_mut(rule_index, rna_path)?;
        if rule.is_muted() {
            return Ok(());
        }
        if let Some(value) = rule.override_values.get(rna_path).cloned() {
            target_values.insert(rna_path.into(), value);
        }
        Ok(())
    }

    /// Refresh the override value from the target's current value.
    pub fn update_from_target(&mut self, rule_index: usize, rna_path: &str,
                              target_values: &BTreeMap<String, Value>) -> Result<(), String> {
        let current = target_values.get(rna_path).cloned();
        let rule = self.property_mut(rule_index, rna_path)?;
        if let Some(value) = current {
            rule.override_values.insert(rna_path.into(), value);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owner() -> DynamicOverride {
        let mut d = DynamicOverride::new("Override");
        d.ensure_for_iddata(IdRef { name: "Cube".into(), id_type: ID_OB });
        d
    }

    #[test]
    fn ensure_is_idempotent_and_paths_escape() {
        let mut d = owner();
        let again = d.ensure_for_iddata(IdRef { name: "Cube".into(), id_type: ID_OB });
        assert_eq!(again, 0);
        assert_eq!(d.rules.len(), 1);
        d.set_rule_name(0, "my \"rule\"");
        assert_eq!(d.rules[0].path(), "rules[\"my \\\"rule\\\"\"]");
        assert_eq!(d.rules[0].refine(), "DynamicOverrideRuleIDData");
        assert_eq!(d.rules[0].target_filter.refine(), "DynamicOverrideRuleTargetFilterIDSingle");
    }

    #[test]
    fn property_lifecycle() {
        let mut d = owner();
        let i = d.add_property(0, "location", Some(Value::Float(1.0))).unwrap();
        assert_eq!(d.add_property(0, "location", None).unwrap(), i);
        d.rules[0].override_values.insert("location".into(), Value::Float(5.0));
        let mut target = BTreeMap::new();
        d.apply_to_target(0, "location", &mut target).unwrap();
        assert_eq!(target["location"], Value::Float(5.0));
        d.reset_property(0, "location").unwrap();
        assert_eq!(d.rules[0].override_values["location"], Value::Float(1.0));
        target.insert("location".into(), Value::Float(9.0));
        d.update_from_target(0, "location", &target).unwrap();
        assert_eq!(d.rules[0].override_values["location"], Value::Float(9.0));
        d.remove_property(0, "location").unwrap();
        assert!(d.remove_property(0, "location").is_err());
    }

    #[test]
    fn target_filter_poll_and_tagging() {
        let mut d = owner();
        let filter = &d.rules[0].target_filter;
        assert!(filter.target_id_poll(&IdRef { name: "Sphere".into(), id_type: ID_OB }));
        assert!(!filter.target_id_poll(&IdRef { name: "Mat".into(), id_type: 0x4d41 }));
        let mut events = Vec::new();
        d.rules[0].target_filter.set_target_id(
            Some(IdRef { name: "Sphere".into(), id_type: ID_OB }), &mut events);
        assert_eq!(events.len(), 4);
        assert!(DYNAMIC_OVERRIDE_PROPERTIES.iter().any(|p| p.identifier == "target_id"));
        assert!(STRUCTS.iter().any(|s| s.identifier == "DynamicOverride" && s.base == "ID"));
    }
}
