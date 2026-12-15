//! Rust port of `source/blender/editors/pointcloud/intern/attribute_set.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/pointcloud/intern/attribute_set.cc";
pub const ORIGINAL_LINES: u32 = 211;
pub const STATUS: &str = "written-partial: RNA property popup/UI layout; typed conversion over stand-in values";

use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flags: &'static [&'static str] }
pub const POINTCLOUD_OT_ATTRIBUTE_SET: OperatorDef = OperatorDef {
    idname: "POINTCLOUD_OT_attribute_set", name: "Set Attribute",
    description: "Set values of the active attribute for selected elements",
    poll: "active_attribute_poll", flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"] };
#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue { Bool(bool), Int(i32), Float(f32), Float3([f32; 3]), Color([f32; 4]) }
impl AttrValue {
    pub fn type_name(&self) -> &'static str { match self { Self::Bool(_) => "bool",
        Self::Int(_) => "int", Self::Float(_) => "float", Self::Float3(_) => "float3",
        Self::Color(_) => "color" } }
    /// Implicit conversions used across objects with differing attribute types.
    pub fn convert_to(&self, target: &str) -> Option<AttrValue> {
        if self.type_name() == target { return Some(self.clone()); }
        match (self, target) {
            (Self::Int(v), "float") => Some(Self::Float(*v as f32)),
            (Self::Float(v), "int") => Some(Self::Int(*v as i32)),
            (Self::Bool(v), "float") => Some(Self::Float(if *v { 1.0 } else { 0.0 })),
            (Self::Float(v), "bool") => Some(Self::Bool(*v != 0.0)),
            (Self::Float(v), "float3") => Some(Self::Float3([*v; 3])),
            _ => None } }
    pub fn mix(values: &[AttrValue]) -> Option<AttrValue> {
        // Invoke-time default: average of selected values (bool: majority-ish mean>0).
        match values.first()? {
            AttrValue::Float(_) => Some(AttrValue::Float(
                values.iter().map(|v| if let AttrValue::Float(x) = v { *x } else { 0.0 }).sum::<f32>()
                / values.len() as f32)),
            AttrValue::Int(_) => Some(AttrValue::Int(
                values.iter().map(|v| if let AttrValue::Int(x) = v { *x } else { 0 }).sum::<i32>()
                / values.len() as i32)),
            other => Some(other.clone()) } }
}
#[derive(Clone, Debug, Default)]
pub struct AttributeCloud { pub totpoint: usize, pub selection: Option<Vec<bool>>,
    pub attributes: BTreeMap<String, Vec<AttrValue>>, pub active: Option<String> }
impl AttributeCloud {
    pub fn selected(&self) -> Vec<usize> { match &self.selection {
        None => (0..self.totpoint).collect(),
        Some(s) => s.iter().enumerate().filter(|(_, &v)| v).map(|(i, _)| i).collect() } }
}
pub fn active_attribute_poll(edit_mode_editable: bool, has_active: bool) -> bool {
    edit_mode_editable && has_active }
/// Validator hook (e.g. clamp radius >= 0); identity when none registered.
pub fn validate_value(name: &str, value: AttrValue) -> AttrValue {
    match (name, value) { ("radius", AttrValue::Float(v)) => AttrValue::Float(v.max(0.0)),
        (_, v) => v } }
/// Set `name` on selected points of every cloud that has it (converting types).
pub fn set_attribute_exec(clouds: &mut [AttributeCloud], name: &str, value: &AttrValue) -> usize {
    let mut changed = 0;
    for pc in clouds {
        let sel = pc.selected(); if sel.is_empty() { continue; }
        let Some(attr) = pc.attributes.get_mut(name) else { continue };
        let Some(first) = attr.first() else { continue };
        let Some(converted) = value.convert_to(first.type_name()) else { continue };
        let converted = validate_value(name, converted);
        if sel.len() == attr.len() { for v in attr.iter_mut() { *v = converted.clone(); } }
        else { for &i in &sel { if let Some(slot) = attr.get_mut(i) { *slot = converted.clone(); } } }
        changed += 1;
    }
    changed }
/// Invoke default value: mix of currently selected values on the active cloud.
pub fn invoke_default(pc: &AttributeCloud, name: &str) -> Option<AttrValue> {
    let attr = pc.attributes.get(name)?;
    let vals: Vec<AttrValue> = pc.selected().iter().filter_map(|&i| attr.get(i).cloned()).collect();
    AttrValue::mix(&vals) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn set_selected() { let mut pc = AttributeCloud { totpoint: 3,
        selection: Some(vec![true,false,true]),
        attributes: BTreeMap::from([("radius".to_string(),
            vec![AttrValue::Float(1.0); 3])]), active: Some("radius".into()) };
        assert_eq!(set_attribute_exec(std::slice::from_mut(&mut pc), "radius",
            &AttrValue::Float(-2.0)), 1);
        assert_eq!(pc.attributes["radius"][0], AttrValue::Float(0.0));
        assert_eq!(pc.attributes["radius"][1], AttrValue::Float(1.0)); } }
