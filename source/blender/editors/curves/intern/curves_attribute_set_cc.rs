//! `CURVES_OT_attribute_set`: set the active attribute on selected elements.
pub const ORIGINAL_PATH: &str = "source/blender/editors/curves/intern/curves_attribute_set.cc";
pub const ORIGINAL_LINES: u32 = 230;
pub const STATUS: &str = "written-partial: RNA property registration/popup UI recorded as actions; generic attribute types modeled as an enum";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Curve, Face, Corner, Edge, Instance }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType { Bool, Int, Float, Float2, Float3, FloatColor, ByteColor, Int8, Int32_2d, Quat, Float4x4, String }
impl AttrType {
    /// RNA property identifier used for this type in the operator
    /// (`geometry::rna_property_name_for_type`).
    pub fn rna_property_name(self) -> &'static str {
        match self {
            AttrType::Bool => "value_bool", AttrType::Int | AttrType::Int8 => "value_int",
            AttrType::Float => "value_float", AttrType::Float2 => "value_float_vector_2d",
            AttrType::Float3 => "value_float_vector_3d",
            AttrType::FloatColor | AttrType::ByteColor => "value_color",
            AttrType::Int32_2d => "value_int_vector_2d", AttrType::Quat => "value_quat",
            AttrType::Float4x4 => "value_float_matrix", AttrType::String => "value_string",
        }
    }
    /// Implicit conversion availability (subset: numeric widening and
    /// vector splats; identity always converts).
    pub fn is_convertible_to(self, dst: AttrType) -> bool {
        use AttrType::*;
        self == dst || matches!((self, dst),
            (Bool, Int) | (Bool, Float) | (Int8, Int) | (Int8, Float)
            | (Int, Float) | (Float, Float2) | (Float, Float3)
            | (Float2, Float3) | (ByteColor, FloatColor) | (FloatColor, ByteColor))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue {
    Bool(bool), Int(i64), Float(f32), Vec(Vec<f32>), Text(String),
}
impl AttrValue {
    pub fn attr_type(&self) -> AttrType {
        match self {
            AttrValue::Bool(_) => AttrType::Bool, AttrValue::Int(_) => AttrType::Int,
            AttrValue::Float(_) => AttrType::Float,
            AttrValue::Vec(v) => match v.len() { 2 => AttrType::Float2, 4 => AttrType::FloatColor,
                                                 _ => AttrType::Float3 },
            AttrValue::Text(_) => AttrType::String,
        }
    }
    /// Implicit conversion; `None` when not convertible.
    pub fn convert_to(&self, dst: AttrType) -> Option<AttrValue> {
        if !self.attr_type().is_convertible_to(dst) { return None; }
        let f = match self {
            AttrValue::Bool(b) => if *b { 1.0 } else { 0.0 },
            AttrValue::Int(i) => *i as f32,
            AttrValue::Float(f) => *f,
            AttrValue::Vec(v) => *v.first()?,
            AttrValue::Text(_) => return None,
        };
        Some(match dst {
            AttrType::Bool => AttrValue::Bool(f != 0.0),
            AttrType::Int | AttrType::Int8 => AttrValue::Int(f as i64),
            AttrType::Float => AttrValue::Float(f),
            AttrType::Float2 => AttrValue::Vec(vec![f, f]),
            AttrType::Float3 => AttrValue::Vec(vec![f, f, f]),
            AttrType::FloatColor | AttrType::ByteColor => AttrValue::Vec(vec![f, f, f, 1.0]),
            _ => return None,
        })
    }
    /// Average used to seed the popup (`attribute_math::mix_span`):
    /// numeric mean; bool is majority; text takes the first.
    pub fn mix(values: &[AttrValue]) -> Option<AttrValue> {
        let first = values.first()?;
        let n = values.len() as f32;
        Some(match first {
            AttrValue::Bool(_) => AttrValue::Bool(
                values.iter().filter(|v| **v == AttrValue::Bool(true)).count() * 2 > values.len()),
            AttrValue::Int(_) => AttrValue::Int(
                (values.iter().map(|v| if let AttrValue::Int(i) = v { *i as f64 } else { 0.0 })
                    .sum::<f64>() / n as f64).round() as i64),
            AttrValue::Float(_) => AttrValue::Float(
                values.iter().map(|v| if let AttrValue::Float(f) = v { *f } else { 0.0 })
                    .sum::<f32>() / n),
            AttrValue::Vec(v0) => AttrValue::Vec((0..v0.len()).map(|a|
                values.iter().map(|v| if let AttrValue::Vec(v) = v { v[a] } else { 0.0 })
                    .sum::<f32>() / n).collect()),
            AttrValue::Text(_) => first.clone(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String, pub domain: AttrDomain, pub data_type: AttrType,
    pub values: Vec<AttrValue>,
    /// Validator clamp range for numeric attributes, if registered.
    pub validate_range: Option<(f32, f32)>,
}
impl Attribute {
    pub fn validate(&self, value: &mut AttrValue) {
        if let (Some((lo, hi)), AttrValue::Float(f)) = (self.validate_range, &mut *value) {
            *f = f.clamp(lo, hi);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CurvesObject {
    pub name: String,
    pub attributes: Vec<Attribute>,
    pub point_selection: Vec<bool>,
    pub curve_selection: Vec<bool>,
    pub points_num: usize, pub curves_num: usize,
}
impl CurvesObject {
    pub fn attribute(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }
    pub fn domain_size(&self, domain: AttrDomain) -> usize {
        match domain { AttrDomain::Point => self.points_num,
                       AttrDomain::Curve => self.curves_num, _ => 0 }
    }
    /// `retrieve_selected_elements`: point/curve domains only.
    pub fn selected_elements(&self, domain: AttrDomain) -> Vec<usize> {
        let sel = match domain {
            AttrDomain::Point => &self.point_selection,
            AttrDomain::Curve => &self.curve_selection,
            _ => return Vec::new(),
        };
        sel.iter().enumerate().filter_map(|(i, &b)| b.then_some(i)).collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SetAction {
    AssignSingleValue { object: String, attribute: String },
    FillSelected { object: String, attribute: String, count: usize },
    TagGeometryRecalc { object: String },
    NotifyGeometryData { object: String },
    ShowPropsPopup,
    SetPopupValue { property: &'static str, value: AttrValue },
}

/// Poll: editable curves in edit mode with a settable active attribute.
pub fn active_attribute_poll(editable_curves_in_edit_mode: bool,
                             attribute_set_poll: bool) -> bool {
    editable_curves_in_edit_mode && attribute_set_poll
}

/// `set_attribute_exec` over all unique editable curves objects. Objects
/// lacking the attribute, with empty selection, or with a non-convertible
/// type are skipped. Full-domain selection uses single-value assignment.
pub fn set_attribute_exec(objects: &mut [CurvesObject], active_name: &str,
                          value: &AttrValue) -> Vec<SetAction> {
    let mut actions = Vec::new();
    for object in objects.iter_mut() {
        let Some(attr_i) = object.attributes.iter().position(|a| a.name == active_name)
        else { continue };
        let (domain, dst_type) = {
            let a = &object.attributes[attr_i];
            (a.domain, a.data_type)
        };
        let selection = object.selected_elements(domain);
        if selection.is_empty() { continue; }
        let Some(mut dst_value) = value.convert_to(dst_type) else { continue };
        object.attributes[attr_i].validate(&mut dst_value);
        let full = selection.len() == object.domain_size(domain);
        let attr = &mut object.attributes[attr_i];
        if full {
            for v in &mut attr.values { *v = dst_value.clone(); }
            actions.push(SetAction::AssignSingleValue {
                object: object.name.clone(), attribute: active_name.into() });
        } else {
            for &i in &selection {
                if let Some(slot) = attr.values.get_mut(i) { *slot = dst_value.clone(); }
            }
            actions.push(SetAction::FillSelected {
                object: object.name.clone(), attribute: active_name.into(),
                count: selection.len() });
        }
        actions.push(SetAction::TagGeometryRecalc { object: object.name.clone() });
        actions.push(SetAction::NotifyGeometryData { object: object.name.clone() });
    }
    actions
}

/// `set_attribute_invoke`: if the value property is already set, just show
/// the popup; otherwise seed it with the mixed selected values first.
pub fn set_attribute_invoke(active: &CurvesObject, active_name: &str,
                            property_is_set: bool) -> Vec<SetAction> {
    if property_is_set { return vec![SetAction::ShowPropsPopup]; }
    let Some(attr) = active.attribute(active_name) else {
        return vec![SetAction::ShowPropsPopup];
    };
    let selected: Vec<AttrValue> = active.selected_elements(attr.domain).iter()
        .filter_map(|&i| attr.values.get(i).cloned()).collect();
    let mut actions = Vec::new();
    if let Some(mixed) = AttrValue::mix(&selected) {
        actions.push(SetAction::SetPopupValue {
            property: attr.data_type.rna_property_name(), value: mixed });
    }
    actions.push(SetAction::ShowPropsPopup);
    actions
}

/// UI layout row: property split on, decorate off, label = attribute name.
pub fn set_attribute_ui(active_name: &str, data_type: AttrType)
    -> (bool, bool, &'static str, String) {
    (true, false, data_type.rna_property_name(), active_name.to_string())
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: &'static str, pub flags: &'static [&'static str],
    pub has_exec: bool, pub has_invoke: bool, pub has_ui: bool,
    pub registers_attribute_type_properties: bool,
}
pub const CURVES_OT_ATTRIBUTE_SET: OperatorDef = OperatorDef {
    name: "Set Attribute", idname: "CURVES_OT_attribute_set",
    description: "Set values of the active attribute for selected elements",
    poll: "active_attribute_poll", flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
    has_exec: true, has_invoke: true, has_ui: true,
    registers_attribute_type_properties: true,
};

#[cfg(test)]
mod tests {
    use super::*;
    fn object(name: &str, ty: AttrType, sel: Vec<bool>) -> CurvesObject {
        CurvesObject { name: name.into(), points_num: 3, curves_num: 1,
            point_selection: sel, curve_selection: vec![true],
            attributes: vec![Attribute { name: "radius".into(), domain: AttrDomain::Point,
                data_type: ty, values: vec![AttrValue::Float(0.0); 3],
                validate_range: Some((0.0, 1.0)) }] }
    }
    #[test]
    fn exec_converts_validates_and_skips() {
        let mut objects = vec![
            object("A", AttrType::Float, vec![true, false, true]),
            object("B", AttrType::String, vec![true, true, true]),
            object("C", AttrType::Float, vec![false, false, false]),
        ];
        let actions = set_attribute_exec(&mut objects, "radius", &AttrValue::Float(2.0));
        assert_eq!(objects[0].attributes[0].values,
                   vec![AttrValue::Float(1.0), AttrValue::Float(0.0), AttrValue::Float(1.0)]);
        assert_eq!(actions.iter().filter(|a| matches!(a, SetAction::FillSelected { .. })).count(), 1);
        // Invoke seeds popup with the mean of selected values.
        let acts = set_attribute_invoke(&objects[0], "radius", false);
        assert!(matches!(&acts[0], SetAction::SetPopupValue { value: AttrValue::Float(f), .. } if *f == 1.0));
    }
}
