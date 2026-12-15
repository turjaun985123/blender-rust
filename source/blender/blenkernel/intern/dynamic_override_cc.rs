//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/dynamic_override.cc` (commit
//! 7d892b4e): dynamic-override ID data — rules targeting one ID, each
//! holding RNA-path properties with override/original values.
//! Self-contained: IDs are name+type handles, IDProperty values are the
//! local `Value`, and RNA resolution is a path->value target map.
use std::collections::{HashMap, HashSet};
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/dynamic_override.cc";
pub const ORIGINAL_LINES: u32 = 1716;
pub const STATUS: &str = "written-partial: RNA runtime struct generation (GeneratedRuleSrnaData, dynamic_override_update_rules_srna/system_idprops, rule_get_runtime_*_rna_struct), real RNA path resolution/apply against DNA, blend-file binary I/O and depsgraph tagging omitted (need RNA/Main/DEG/BLO); rule/property management, unique naming, value apply/reset/update, rename fixing, copy/foreach and an own-format write/read round-trip implemented";

/// Reduced `ID` handle: unique name plus ID type code (e.g. `ID_OB`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IdRef { pub name: String, pub id_type: i16, pub linked: bool }
impl IdRef {
    pub fn new(name: impl Into<String>, id_type: i16) -> Self {
        Self { name: name.into(), id_type, linked: false }
    }
}

/// Reduced `IDProperty` scalar/array value stored per rule property.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool), Int(i64), Float(f64), String(String),
    FloatArray(Vec<f64>), IntArray(Vec<i64>), Id(Option<IdRef>),
}
impl Default for Value { fn default() -> Self { Value::Float(0.0) } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RuleType { #[default] Unknown = 0, IdData = 1 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TargetFilterType { #[default] Unknown = 0, IdSingle = 1 }

pub const RULE_FLAG_MUTED: i16 = 1 << 0;
pub const PROPERTY_FLAG_MUTED: i16 = 1 << 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TargetFilter {
    pub typ: TargetFilterType,
    pub id_type: i16,
    pub target_id: Option<IdRef>,
}

/// Parsed RNA path (`ParsedRNAPath` reduced): dotted segments, each with
/// an optional `["key"]` or `[index]` subscript.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedRnaPath { pub segments: Vec<PathSegment> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathSegment { pub name: String, pub subscript: Option<String> }

impl ParsedRnaPath {
    pub fn from_string(path: &str) -> Option<Self> {
        if path.is_empty() { return None; }
        let mut segments = Vec::new();
        for part in path.split('.') {
            if part.is_empty() { return None; }
            if let Some(open) = part.find('[') {
                if !part.ends_with(']') { return None; }
                let name = &part[..open];
                let sub = part[open + 1..part.len() - 1].trim_matches('"').to_string();
                if name.is_empty() && segments.is_empty() { return None; }
                segments.push(PathSegment { name: name.to_string(), subscript: Some(sub) });
            } else {
                segments.push(PathSegment { name: part.to_string(), subscript: None });
            }
        }
        Some(Self { segments })
    }
    pub fn root(&self) -> Option<&str> { self.segments.first().map(|s| s.name.as_str()) }
    pub fn to_string_path(&self) -> String {
        self.segments.iter().map(|s| match &s.subscript {
            Some(sub) if sub.chars().all(|c| c.is_ascii_digit() || c == '-') =>
                format!("{}[{}]", s.name, sub),
            Some(sub) => format!("{}[\"{}\"]", s.name, sub),
            None => s.name.clone(),
        }).collect::<Vec<_>>().join(".")
    }
}

/// `RulePropertyRuntime`: cached identifier + parsed path + tag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RulePropertyRuntime {
    pub rna_property_identifier: Option<String>,
    pub parsed_rna_path: Option<ParsedRnaPath>,
    pub tag: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuleProperty {
    pub rna_path: String,
    pub flag: i16,
    pub runtime: RulePropertyRuntime,
}
impl RuleProperty {
    pub fn new(rna_path: impl Into<String>) -> Self {
        let mut p = Self { rna_path: rna_path.into(), ..Default::default() };
        p.runtime.parsed_rna_path = ParsedRnaPath::from_string(&p.rna_path);
        p.rna_property_identifier_generate();
        p
    }
    pub fn is_muted(&self) -> bool { self.flag & PROPERTY_FLAG_MUTED != 0 }
    /// `rna_property_identifier_generate`: safe unique identifier from the
    /// full path (non-alphanumerics folded to `_`, hash suffix on length).
    pub fn rna_property_identifier_generate(&mut self) {
        let mut ident: String = self.rna_path.chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        while ident.contains("__") { ident = ident.replace("__", "_"); }
        let ident = ident.trim_matches('_').to_string();
        let mut hash: u64 = 0xcbf29ce484222325;
        for b in self.rna_path.bytes() { hash ^= b as u64; hash = hash.wrapping_mul(0x100000001b3); }
        self.runtime.tag = hash;
        self.runtime.rna_property_identifier = Some(
            if ident.len() > 48 { format!("{}_{:08x}", &ident[..40], hash as u32) }
            else if ident.is_empty() { format!("prop_{:08x}", hash as u32) }
            else { ident });
    }
}

/// One override rule (`DynamicOverrideRuleIDData` flattened).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rule {
    pub name: String,
    pub typ: RuleType,
    pub flag: i16,
    pub target_filter: TargetFilter,
    pub properties: Vec<RuleProperty>,
    pub override_values: HashMap<String, Value>,
    pub original_values: HashMap<String, Value>,
}
impl Rule {
    pub fn is_muted(&self) -> bool { self.flag & RULE_FLAG_MUTED != 0 }
    pub fn target(&self) -> Option<&IdRef> { self.target_filter.target_id.as_ref() }
}

/// The `DynamicOverride` ID itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DynamicOverride {
    pub name: String,
    pub rules: Vec<Rule>,
}

/* ---------------- IDTypeInfo callbacks (reduced) ---------------- */

pub fn init_data(name: impl Into<String>) -> DynamicOverride {
    DynamicOverride { name: name.into(), rules: Vec::new() }
}
/// `copy_data`: deep copy (values/properties cloned, runtime caches kept).
pub fn copy_data(src: &DynamicOverride) -> DynamicOverride { src.clone() }
/// `free_data`: consuming drop.
pub fn free_data(_id: DynamicOverride) {}
/// `foreach_id`: weak target links plus ID values in both value stores.
pub fn foreach_id(id: &DynamicOverride, cb: &mut dyn FnMut(&IdRef, bool)) {
    for rule in &id.rules {
        if let Some(t) = rule.target() { cb(t, true); }
        for store in [&rule.override_values, &rule.original_values] {
            for v in store.values() {
                if let Value::Id(Some(target)) = v { cb(target, false); }
            }
        }
    }
}
/// `blend_read_after_liblink`: drop rules whose weak target vanished.
pub fn blend_read_after_liblink(id: &mut DynamicOverride) {
    id.rules.retain(|r| r.target_filter.target_id.is_some());
}

/* ---------------- rule management ---------------- */

pub fn rule_iddata_lookup_for_id<'a>(dov: &'a DynamicOverride, owner: &IdRef) -> Option<usize> {
    dov.rules.iter().position(|r| r.typ == RuleType::IdData && r.target() == Some(owner))
}

/// `BLI_uniquename_cb` with `.001` suffixes, excluding `skip` index.
fn unique_name(existing: &HashSet<String>, base: &str) -> String {
    if !existing.contains(base) { return base.to_string(); }
    for i in 1..1000 {
        let cand = format!("{base}.{i:03}");
        if !existing.contains(&cand) { return cand; }
    }
    format!("{base}.999")
}

pub fn rule_unique_name_get(dov: &DynamicOverride, skip: Option<usize>, name: &str) -> String {
    let names: HashSet<String> = dov.rules.iter().enumerate()
        .filter(|(i, _)| Some(*i) != skip).map(|(_, r)| r.name.clone()).collect();
    unique_name(&names, name)
}

pub fn rule_name_set(dov: &mut DynamicOverride, rule_idx: usize, name: &str) {
    let unique = rule_unique_name_get(dov, Some(rule_idx), name);
    if let Some(rule) = dov.rules.get_mut(rule_idx) { rule.name = unique; }
}

pub fn rule_lookup_by_name(dov: &DynamicOverride, name: &str) -> Option<usize> {
    dov.rules.iter().position(|r| r.name == name)
}

/// `rule_iddata_ensure_for_id`: existing rule or a newly named one.
pub fn rule_iddata_ensure_for_id(dov: &mut DynamicOverride, target: &IdRef,
                                 type_name: &str) -> usize {
    if let Some(i) = rule_iddata_lookup_for_id(dov, target) { return i; }
    let linked = if target.linked { "linked " } else { "" };
    let base = format!("{} {}{} - Properties", target.name, linked, type_name);
    let name = rule_unique_name_get(dov, None, &base);
    dov.rules.push(Rule {
        name, typ: RuleType::IdData, flag: 0,
        target_filter: TargetFilter { typ: TargetFilterType::IdSingle,
                                      id_type: target.id_type,
                                      target_id: Some(target.clone()) },
        ..Default::default()
    });
    dov.rules.len() - 1
}

pub fn rule_remove(dov: &mut DynamicOverride, idx: usize) -> Option<Rule> {
    if idx < dov.rules.len() { Some(dov.rules.remove(idx)) } else { None }
}
pub fn rule_remove_for_id(dov: &mut DynamicOverride, owner: &IdRef) -> bool {
    match rule_iddata_lookup_for_id(dov, owner) {
        Some(i) => { dov.rules.remove(i); true }
        None => false,
    }
}

/// `rule_move`: reinsert `moved` before/after `anchor`; returns the
/// indices whose relative order changed (upstream tags those targets).
pub fn rule_move(dov: &mut DynamicOverride, anchor: usize, moved: usize,
                 move_after: bool) -> Vec<usize> {
    if anchor >= dov.rules.len() || moved >= dov.rules.len() || anchor == moved {
        return Vec::new();
    }
    let (lo, hi) = (anchor.min(moved), anchor.max(moved));
    let rule = dov.rules.remove(moved);
    let anchor_now = if moved < anchor { anchor - 1 } else { anchor };
    let insert = if move_after { anchor_now + 1 } else { anchor_now };
    dov.rules.insert(insert, rule);
    (lo..=hi).collect()
}

/* ---------------- property management ---------------- */

/// `rule_rna_property_add`: validates the path against the target's
/// known paths when provided; duplicates return the existing index.
pub fn rule_rna_property_add(rule: &mut Rule, rna_path: &str,
                             known_paths: Option<&HashSet<String>>) -> Option<usize> {
    if rule.typ != RuleType::IdData { return None; }
    ParsedRnaPath::from_string(rna_path)?;
    if let Some(known) = known_paths {
        if !known.contains(rna_path) { return None; }
    }
    if let Some(i) = rule.properties.iter().position(|p| p.rna_path == rna_path) {
        return Some(i);
    }
    rule.properties.push(RuleProperty::new(rna_path));
    Some(rule.properties.len() - 1)
}

pub fn rule_rna_property_lookup(rule: &Rule, rna_path: &str) -> Option<usize> {
    rule.properties.iter().position(|p| p.rna_path == rna_path)
}

/// Properties whose path root matches `root` (upstream root-rnapath lookup).
pub fn rule_rna_property_lookup_root_rnapath(rule: &Rule, root: &str) -> Vec<usize> {
    rule.properties.iter().enumerate()
        .filter(|(_, p)| p.runtime.parsed_rna_path.as_ref()
            .and_then(|pp| pp.root()) == Some(root))
        .map(|(i, _)| i).collect()
}

pub fn rule_property_remove(rule: &mut Rule, idx: usize) -> bool {
    if idx >= rule.properties.len() { return false; }
    let prop = rule.properties.remove(idx);
    if let Some(ident) = &prop.runtime.rna_property_identifier {
        rule.override_values.remove(ident);
        rule.original_values.remove(ident);
    }
    true
}

pub fn rule_property_tag_get(rule: &Rule, idx: usize) -> Option<u64> {
    rule.properties.get(idx).map(|p| p.runtime.tag)
}

fn ident_of(prop: &RuleProperty) -> String {
    prop.runtime.rna_property_identifier.clone().unwrap_or_default()
}

/// Capture current target values as originals, then write overrides
/// (`rule_rna_property_apply_to_target`); muted rule/props are skipped.
pub fn rule_rna_property_apply_to_target(rule: &mut Rule,
                                         target: &mut HashMap<String, Value>) {
    if rule.is_muted() { return; }
    for prop in &rule.properties {
        if prop.is_muted() { continue; }
        let ident = ident_of(prop);
        if let Some(cur) = target.get(&prop.rna_path) {
            rule.original_values.entry(ident.clone()).or_insert_with(|| cur.clone());
        }
        if let Some(v) = rule.override_values.get(&ident) {
            target.insert(prop.rna_path.clone(), v.clone());
        }
    }
}

/// Restore originals (`rule_rna_property_reset`).
pub fn rule_rna_property_reset(rule: &Rule, target: &mut HashMap<String, Value>) {
    for prop in &rule.properties {
        if let Some(v) = rule.original_values.get(&ident_of(prop)) {
            target.insert(prop.rna_path.clone(), v.clone());
        }
    }
}

/// Pull current target values into the override store
/// (`rule_rna_property_update_from_target`).
pub fn rule_rna_property_update_from_target(rule: &mut Rule,
                                            target: &HashMap<String, Value>) {
    for prop in &rule.properties {
        if let Some(v) = target.get(&prop.rna_path) {
            rule.override_values.insert(ident_of(prop), v.clone());
        }
    }
}

/// `rule_property_rna_path_set`: rename a property path, moving its
/// stored values to the regenerated identifier.
pub fn rule_property_rna_path_set(rule: &mut Rule, idx: usize, new_path: &str) -> bool {
    if ParsedRnaPath::from_string(new_path).is_none() { return false; }
    if rule.properties.iter().enumerate()
        .any(|(i, p)| i != idx && p.rna_path == new_path) { return false; }
    let Some(prop) = rule.properties.get_mut(idx) else { return false };
    let old_ident = ident_of(prop);
    prop.rna_path = new_path.to_string();
    prop.runtime.parsed_rna_path = ParsedRnaPath::from_string(new_path);
    prop.rna_property_identifier_generate();
    let new_ident = ident_of(prop);
    if old_ident != new_ident {
        if let Some(v) = rule.override_values.remove(&old_ident) {
            rule.override_values.insert(new_ident.clone(), v);
        }
        if let Some(v) = rule.original_values.remove(&old_ident) {
            rule.original_values.insert(new_ident, v);
        }
    }
    true
}

pub fn rule_property_rna_path_parsed(prop: &RuleProperty) -> Option<ParsedRnaPath> {
    prop.runtime.parsed_rna_path.clone()
}
pub fn rule_property_rna_identifier(prop: &RuleProperty) -> String { ident_of(prop) }

/* ---------------- rename fixing + evaluation gather ---------------- */

fn rna_path_rename_fix(path: &str, old: &str, new: &str) -> Option<String> {
    let parsed = ParsedRnaPath::from_string(path)?;
    let mut changed = false;
    let mut segs = parsed.segments;
    for seg in &mut segs {
        if seg.name == old { seg.name = new.to_string(); changed = true; }
        if seg.subscript.as_deref() == Some(old) {
            seg.subscript = Some(new.to_string()); changed = true;
        }
    }
    if changed { Some(ParsedRnaPath { segments: segs }.to_string_path()) } else { None }
}

/// `fix_rna_paths_rename`: rewrite paths after a data-block rename.
pub fn fix_rna_paths_rename(dov: &mut DynamicOverride, old: &str, new: &str) -> usize {
    let mut fixed = 0;
    for rule in &mut dov.rules {
        for i in 0..rule.properties.len() {
            if let Some(p) = rna_path_rename_fix(&rule.properties[i].rna_path.clone(), old, new) {
                if rule_property_rna_path_set(rule, i, &p) { fixed += 1; }
            }
        }
    }
    fixed
}

/// `DepsgraphCtx::get_override_rules_for_id` reduced: unmuted rules for
/// a target, in list order.
pub fn get_override_rules_for_id<'a>(dov: &'a DynamicOverride, owner: &IdRef) -> Vec<&'a Rule> {
    dov.rules.iter()
        .filter(|r| !r.is_muted() && r.target() == Some(owner))
        .collect()
}

/// `update`: prune invalid rules and refresh cached identifiers/paths.
pub fn update(dov: &mut DynamicOverride) {
    dov.rules.retain(|r| r.typ == RuleType::IdData
        && r.target_filter.typ == TargetFilterType::IdSingle);
    for rule in &mut dov.rules {
        for prop in &mut rule.properties {
            prop.runtime.parsed_rna_path = ParsedRnaPath::from_string(&prop.rna_path);
            if prop.runtime.rna_property_identifier.is_none() {
                prop.rna_property_identifier_generate();
            }
        }
    }
}

/* ---------------- own-format write/read round-trip ---------------- */

/// Serialized rule (`blend_write` reduced to plain data).
#[derive(Clone, Debug, PartialEq)]
pub struct WrittenRule {
    pub name: String, pub typ: i8, pub flag: i16,
    pub filter_type: i8, pub target: Option<IdRef>,
    pub properties: Vec<(String, i16)>,
    pub override_values: HashMap<String, Value>,
    pub original_values: HashMap<String, Value>,
}
pub fn blend_write(id: &DynamicOverride) -> Vec<WrittenRule> {
    id.rules.iter().map(|r| WrittenRule {
        name: r.name.clone(), typ: r.typ as i8, flag: r.flag,
        filter_type: r.target_filter.typ as i8, target: r.target().cloned(),
        properties: r.properties.iter().map(|p| (p.rna_path.clone(), p.flag)).collect(),
        override_values: r.override_values.clone(),
        original_values: r.original_values.clone(),
    }).collect()
}
/// `blend_read_data`: invalid rule/filter types are dropped, as upstream.
pub fn blend_read_data(name: impl Into<String>, written: Vec<WrittenRule>) -> DynamicOverride {
    let mut id = init_data(name);
    for w in written {
        if w.typ != RuleType::IdData as i8
            || w.filter_type != TargetFilterType::IdSingle as i8 { continue; }
        id.rules.push(Rule {
            name: w.name, typ: RuleType::IdData, flag: w.flag,
            target_filter: TargetFilter {
                typ: TargetFilterType::IdSingle,
                id_type: w.target.as_ref().map(|t| t.id_type).unwrap_or(0),
                target_id: w.target,
            },
            properties: w.properties.into_iter().map(|(p, flag)| {
                let mut prop = RuleProperty::new(p); prop.flag = flag; prop
            }).collect(),
            override_values: w.override_values,
            original_values: w.original_values,
        });
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rule_lifecycle_and_apply() {
        let mut dov = init_data("OV");
        let ob = IdRef::new("Cube", 1);
        let i = rule_iddata_ensure_for_id(&mut dov, &ob, "Object");
        assert_eq!(rule_iddata_ensure_for_id(&mut dov, &ob, "Object"), i);
        assert!(dov.rules[i].name.contains("Cube"));
        let p = rule_rna_property_add(&mut dov.rules[i], "location[0]", None).unwrap();
        assert_eq!(rule_rna_property_add(&mut dov.rules[i], "location[0]", None), Some(p));
        let ident = rule_property_rna_identifier(&dov.rules[i].properties[p]);
        dov.rules[i].override_values.insert(ident, Value::Float(5.0));
        let mut target: HashMap<String, Value> =
            [("location[0]".to_string(), Value::Float(1.0))].into_iter().collect();
        rule_rna_property_apply_to_target(&mut dov.rules[i], &mut target);
        assert_eq!(target["location[0]"], Value::Float(5.0));
        rule_rna_property_reset(&dov.rules[i], &mut target);
        assert_eq!(target["location[0]"], Value::Float(1.0));
        // Rename fix + write/read round-trip.
        assert_eq!(fix_rna_paths_rename(&mut dov, "location", "loc"), 1);
        let back = blend_read_data("OV", blend_write(&dov));
        assert_eq!(back.rules.len(), 1);
        assert_eq!(back.rules[0].properties[0].rna_path, "loc[0]");
        assert!(rule_remove_for_id(&mut dov, &ob));
    }
    #[test]
    fn move_and_unique_names() {
        let mut dov = init_data("OV");
        for n in ["A", "B", "C"] {
            rule_iddata_ensure_for_id(&mut dov, &IdRef::new(n, 1), "Object");
        }
        rule_move(&mut dov, 0, 2, false);
        assert!(dov.rules[0].name.starts_with('C'));
        let name0 = dov.rules[0].name.clone();
        rule_name_set(&mut dov, 1, &name0);
        assert_ne!(dov.rules[1].name, name0);
        assert!(dov.rules[1].name.ends_with(".001"));
    }
}
