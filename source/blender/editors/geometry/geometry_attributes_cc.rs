//! Geometry attribute operators: add/remove/convert attributes and
//! color attributes, RNA value properties per attribute type.
//! Attribute storage/conversion is real over a stand-in owner;
//! BMesh/edit-mode and notifier effects are recorded actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/geometry/geometry_attributes.cc";
pub const ORIGINAL_LINES: u32 = 1180;
pub const STATUS: &str =
    "written-partial: BMesh layer handling, RNA dialog layout and depsgraph notifiers recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain { Point, Edge, Face, Corner, Curve, Instance }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType {
    Float, Float2, Float3, Float4, Int8, Int32, Int16_2D, Int32_2D,
    Bool, ColorByte, ColorFloat, String,
}
impl AttrType {
    pub fn is_color(self) -> bool { matches!(self, Self::ColorByte | Self::ColorFloat) }
    pub fn component_count(self) -> usize {
        match self {
            Self::Float | Self::Int8 | Self::Int32 | Self::Bool => 1,
            Self::Float2 | Self::Int16_2D | Self::Int32_2D => 2,
            Self::Float3 => 3,
            Self::Float4 | Self::ColorByte | Self::ColorFloat => 4,
            Self::String => 0,
        }
    }
}
pub fn rna_property_name_for_type(ty: AttrType) -> Option<&'static str> {
    Some(match ty {
        AttrType::Float => "value_float",
        AttrType::Float2 => "value_float_vector_2d",
        AttrType::Float3 => "value_float_vector_3d",
        AttrType::Float4 => "value_float_vector_4d",
        AttrType::ColorByte | AttrType::ColorFloat => "value_color",
        AttrType::Bool => "value_bool",
        AttrType::Int8 | AttrType::Int32 => "value_int",
        AttrType::Int16_2D | AttrType::Int32_2D => "value_int_vector_2d",
        AttrType::String => return None,
    })
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RnaValueProperty {
    pub identifier: &'static str, pub label: &'static str,
    pub kind: &'static str, pub default_color: Option<[f32; 4]>,
}
pub fn register_rna_properties_for_attribute_types() -> Vec<RnaValueProperty> {
    let prop = |identifier, kind| RnaValueProperty {
        identifier, label: "Value", kind, default_color: None };
    vec![
        prop("value_float", "float"),
        prop("value_float_vector_2d", "float_array[2]"),
        prop("value_float_vector_3d", "float_array[3]"),
        prop("value_float_vector_4d", "float_array[4]"),
        prop("value_int", "int"),
        prop("value_int_vector_2d", "int_array[2]"),
        RnaValueProperty { identifier: "value_color", label: "Value",
            kind: "float_array[4]:color", default_color: Some([1.0; 4]) },
        prop("value_bool", "bool"),
    ]
}
/// Typed attribute value exchanged with RNA properties.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttrValue {
    Float(f32), Float2([f32; 2]), Float3([f32; 3]), Float4([f32; 4]),
    Int(i32), Int2([i32; 2]), Bool(bool),
    ColorFloat([f32; 4]), ColorByte([u8; 4]),
}
pub fn color_encode(c: [f32; 4]) -> [u8; 4] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}
pub fn color_decode(c: [u8; 4]) -> [f32; 4] {
    c.map(|v| v as f32 / 255.0)
}
/// rna_property_for_attribute_type_retrieve_value: read the RNA
/// property matching `ty` from a generic value bag, converting
/// color/int widths as the original does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RnaValueBag {
    pub value_float: f32,
    pub value_float_vector_2d: [f32; 2],
    pub value_float_vector_3d: [f32; 3],
    pub value_float_vector_4d: [f32; 4],
    pub value_color: [f32; 4],
    pub value_bool: bool,
    pub value_int: i32,
    pub value_int_vector_2d: [i32; 2],
}
pub fn retrieve_value(bag: &RnaValueBag, ty: AttrType) -> Option<AttrValue> {
    Some(match ty {
        AttrType::Float => AttrValue::Float(bag.value_float),
        AttrType::Float2 => AttrValue::Float2(bag.value_float_vector_2d),
        AttrType::Float3 => AttrValue::Float3(bag.value_float_vector_3d),
        AttrType::Float4 => AttrValue::Float4(bag.value_float_vector_4d),
        AttrType::ColorFloat => AttrValue::ColorFloat(bag.value_color),
        AttrType::ColorByte => AttrValue::ColorByte(color_encode(bag.value_color)),
        AttrType::Bool => AttrValue::Bool(bag.value_bool),
        AttrType::Int8 => AttrValue::Int(bag.value_int.clamp(i8::MIN as i32, i8::MAX as i32)),
        AttrType::Int32 => AttrValue::Int(bag.value_int),
        AttrType::Int16_2D => AttrValue::Int2(
            bag.value_int_vector_2d.map(|v| v.clamp(i16::MIN as i32, i16::MAX as i32))),
        AttrType::Int32_2D => AttrValue::Int2(bag.value_int_vector_2d),
        AttrType::String => return None,
    })
}
pub fn set_value(bag: &mut RnaValueBag, value: AttrValue) {
    match value {
        AttrValue::Float(v) => bag.value_float = v,
        AttrValue::Float2(v) => bag.value_float_vector_2d = v,
        AttrValue::Float3(v) => bag.value_float_vector_3d = v,
        AttrValue::Float4(v) => bag.value_float_vector_4d = v,
        AttrValue::ColorFloat(v) => bag.value_color = v,
        AttrValue::ColorByte(v) => bag.value_color = color_decode(v),
        AttrValue::Bool(v) => bag.value_bool = v,
        AttrValue::Int(v) => bag.value_int = v,
        AttrValue::Int2(v) => bag.value_int_vector_2d = v,
    }
}
impl AttrValue {
    pub fn to_float_components(self) -> Vec<f32> {
        match self {
            Self::Float(v) => vec![v],
            Self::Float2(v) => v.to_vec(),
            Self::Float3(v) => v.to_vec(),
            Self::Float4(v) | Self::ColorFloat(v) => v.to_vec(),
            Self::ColorByte(v) => color_decode(v).to_vec(),
            Self::Int(v) => vec![v as f32],
            Self::Int2(v) => v.iter().map(|&x| x as f32).collect(),
            Self::Bool(v) => vec![if v { 1.0 } else { 0.0 }],
        }
    }
    pub fn from_components(ty: AttrType, comps: &[f32]) -> AttrValue {
        let get = |i: usize| comps.get(i).copied().unwrap_or(0.0);
        match ty {
            AttrType::Float => Self::Float(get(0)),
            AttrType::Float2 => Self::Float2([get(0), get(1)]),
            AttrType::Float3 => Self::Float3([get(0), get(1), get(2)]),
            AttrType::Float4 => Self::Float4([get(0), get(1), get(2), get(3)]),
            AttrType::ColorFloat => Self::ColorFloat([get(0), get(1), get(2), get(3)]),
            AttrType::ColorByte => Self::ColorByte(
                color_encode([get(0), get(1), get(2), get(3)])),
            AttrType::Bool => Self::Bool(get(0) > 0.5),
            AttrType::Int8 | AttrType::Int32 => Self::Int(get(0).round() as i32),
            AttrType::Int16_2D | AttrType::Int32_2D =>
                Self::Int2([get(0).round() as i32, get(1).round() as i32]),
            AttrType::String => Self::Float(0.0),
        }
    }
    pub fn default_for(ty: AttrType) -> AttrValue {
        Self::from_components(ty, &[0.0; 4])
    }
}
// ---- attribute owner stand-in ----
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String, pub domain: AttrDomain, pub data_type: AttrType,
    pub values: Vec<AttrValue>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeOwner {
    pub kind: &'static str, // "Mesh", "PointCloud", "Curves", ...
    pub domain_sizes: Vec<(AttrDomain, usize)>,
    pub attributes: Vec<Attribute>,
    pub active_name: Option<String>,
    pub active_color: Option<String>,
    pub default_color: Option<String>,
    pub active_uv: Option<String>,
    pub default_uv: Option<String>,
    pub editable: bool,
}
impl AttributeOwner {
    pub fn domain_size(&self, domain: AttrDomain) -> Option<usize> {
        self.domain_sizes.iter().find(|(d, _)| *d == domain).map(|(_, n)| *n)
    }
    pub fn find(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }
    pub fn unique_name(&self, base: &str) -> String {
        if self.find(base).is_none() { return base.to_string(); }
        for i in 1.. {
            let candidate = format!("{base}.{i:03}");
            if self.find(&candidate).is_none() { return candidate; }
        }
        unreachable!()
    }
    fn is_color_attribute(domain: AttrDomain, ty: AttrType) -> bool {
        ty.is_color() && matches!(domain, AttrDomain::Point | AttrDomain::Corner)
    }
    fn is_uv_map(domain: AttrDomain, ty: AttrType) -> bool {
        domain == AttrDomain::Corner && ty == AttrType::Float2
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    NotifyGeomData, SetActive(String), SetActiveColor(String),
    SetDefaultColor(String), SetActiveUv(String), SetDefaultUv(String),
    ReportError(&'static str),
}
fn set_active_default_status_on_add(
    owner: &mut AttributeOwner, domain: AttrDomain, ty: AttrType, name: &str,
) -> Vec<Action> {
    let mut actions = Vec::new();
    if owner.kind != "Mesh" { return actions; }
    if AttributeOwner::is_color_attribute(domain, ty) {
        owner.active_color = Some(name.to_string());
        actions.push(Action::SetActiveColor(name.to_string()));
        if owner.default_color.as_deref()
            .is_none_or(|d| owner.find(d).is_none()) {
            owner.default_color = Some(name.to_string());
            actions.push(Action::SetDefaultColor(name.to_string()));
        }
    } else if AttributeOwner::is_uv_map(domain, ty) {
        if owner.active_uv.as_deref().is_none_or(|d| owner.find(d).is_none()) {
            owner.active_uv = Some(name.to_string());
            actions.push(Action::SetActiveUv(name.to_string()));
        }
        if owner.default_uv.as_deref().is_none_or(|d| owner.find(d).is_none()) {
            owner.default_uv = Some(name.to_string());
            actions.push(Action::SetDefaultUv(name.to_string()));
        }
    }
    actions
}
// ---- polls ----
pub fn attribute_set_poll(owner: &AttributeOwner) -> Result<(), &'static str> {
    let Some(name) = &owner.active_name else { return Err("No active attribute"); };
    if owner.kind == "Mesh" {
        if let Some(attr) = owner.find(name) {
            if matches!(attr.data_type, AttrType::String) {
                return Err("Attribute type not supported");
            }
        }
    }
    Ok(())
}
pub fn geometry_attributes_poll(owner: Option<&AttributeOwner>) -> bool {
    owner.is_some_and(|o| o.editable)
}
pub fn geometry_attributes_for_mesh_poll(owner: Option<&AttributeOwner>) -> bool {
    owner.is_some_and(|o| o.editable && o.kind == "Mesh")
}
pub fn geometry_attributes_remove_poll(owner: Option<&AttributeOwner>) -> bool {
    geometry_attributes_poll(owner)
        && owner.is_some_and(|o| o.active_name.is_some())
}
pub fn geometry_attribute_domain_items(owner: &AttributeOwner) -> Vec<AttrDomain> {
    owner.domain_sizes.iter().map(|(d, _)| *d).collect()
}
// ---- add / remove ----
pub fn attribute_add_exec(
    owner: &mut AttributeOwner, name: &str, domain: AttrDomain, ty: AttrType,
) -> Result<Vec<Action>, &'static str> {
    let Some(size) = owner.domain_size(domain) else {
        return Err("Attribute domain not supported by this geometry type");
    };
    let new_name = owner.unique_name(name);
    owner.attributes.push(Attribute {
        name: new_name.clone(), domain, data_type: ty,
        values: vec![AttrValue::default_for(ty); size],
    });
    owner.active_name = Some(new_name.clone());
    let mut actions = vec![Action::SetActive(new_name.clone())];
    actions.extend(set_active_default_status_on_add(owner, domain, ty, &new_name));
    actions.push(Action::NotifyGeomData);
    Ok(actions)
}
pub fn attribute_remove_exec(owner: &mut AttributeOwner, name: &str) -> bool {
    let Some(pos) = owner.attributes.iter().position(|a| a.name == name) else {
        return false;
    };
    owner.attributes.remove(pos);
    if owner.active_name.as_deref() == Some(name) {
        owner.active_name = owner.attributes.last().map(|a| a.name.clone());
    }
    if owner.active_color.as_deref() == Some(name) { owner.active_color = None; }
    if owner.default_color.as_deref() == Some(name) { owner.default_color = None; }
    true
}
// ---- convert ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertAttributeMode { Generic, VertexGroup, UvMap, Color }
/// Resample values between domains by index mapping supplied by the
/// caller (domain interpolation tables live in bke upstream).
pub fn convert_attribute(
    owner: &mut AttributeOwner, name: &str,
    dst_domain: AttrDomain, dst_type: AttrType,
    index_map: &[Vec<usize>],
) -> Result<Vec<Action>, &'static str> {
    let Some(src) = owner.find(name).cloned() else {
        return Err("Attribute not found");
    };
    let was_active = owner.active_name.as_deref() == Some(name);
    let was_active_color = owner.active_color.as_deref() == Some(name);
    let was_default_color = owner.default_color.as_deref() == Some(name);
    let values: Vec<AttrValue> = index_map.iter().map(|sources| {
        if sources.is_empty() { return AttrValue::default_for(dst_type); }
        let comps = dst_type.component_count().max(1);
        let mut sum = vec![0.0f32; comps];
        for &i in sources {
            let src_comps = src.values.get(i)
                .map(|v| v.to_float_components()).unwrap_or_default();
            for c in 0..comps {
                sum[c] += src_comps.get(c).copied()
                    .unwrap_or_else(|| src_comps.first().copied().unwrap_or(0.0));
            }
        }
        for v in &mut sum { *v /= sources.len() as f32; }
        AttrValue::from_components(dst_type, &sum)
    }).collect();
    attribute_remove_exec(owner, name);
    owner.attributes.push(Attribute {
        name: name.to_string(), domain: dst_domain, data_type: dst_type, values,
    });
    let mut actions = Vec::new();
    if was_active {
        owner.active_name = Some(name.to_string());
        actions.push(Action::SetActive(name.to_string()));
    }
    if AttributeOwner::is_color_attribute(dst_domain, dst_type) {
        if was_active_color {
            owner.active_color = Some(name.to_string());
            actions.push(Action::SetActiveColor(name.to_string()));
        }
        if was_default_color {
            owner.default_color = Some(name.to_string());
            actions.push(Action::SetDefaultColor(name.to_string()));
        }
    }
    actions.push(Action::NotifyGeomData);
    Ok(actions)
}
/// Convert-to-vertex-group: float point attribute becomes weights.
pub fn convert_to_vertex_group(
    owner: &mut AttributeOwner, name: &str,
) -> Option<Vec<(usize, f32)>> {
    let src = owner.find(name)?.clone();
    let weights: Vec<(usize, f32)> = src.values.iter().enumerate()
        .filter_map(|(i, v)| {
            let w = v.to_float_components().first().copied().unwrap_or(0.0);
            if w > 0.0 { Some((i, w)) } else { None }
        }).collect();
    attribute_remove_exec(owner, name);
    Some(weights)
}
// ---- color attribute operators ----
pub fn color_attribute_add_exec(
    owner: &mut AttributeOwner, name: &str, domain: AttrDomain, ty: AttrType,
) -> Result<Vec<Action>, &'static str> {
    if !ty.is_color() { return Err("Not a color attribute type"); }
    attribute_add_exec(owner, name, domain, ty)
}
pub fn color_attribute_render_set_exec(owner: &mut AttributeOwner, name: &str) -> bool {
    if owner.find(name).is_none() { return false; }
    owner.default_color = Some(name.to_string());
    true
}
pub fn color_attribute_duplicate_exec(owner: &mut AttributeOwner) -> Option<String> {
    let active = owner.active_color.clone()?;
    let src = owner.find(&active)?.clone();
    let new_name = owner.unique_name(&active);
    owner.attributes.push(Attribute { name: new_name.clone(), ..src });
    owner.active_color = Some(new_name.clone());
    Some(new_name)
}
pub fn color_attribute_convert_exec(
    owner: &mut AttributeOwner, domain: AttrDomain, ty: AttrType,
    index_map: &[Vec<usize>],
) -> Result<Vec<Action>, &'static str> {
    let name = owner.active_color.clone().ok_or("No active color attribute")?;
    convert_attribute(owner, &name, domain, ty, index_map)
}
// ---- operator table ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorType {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub poll: &'static str, pub flag: u32,
    pub properties: &'static [&'static str],
}
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_INTERNAL: u32 = 1 << 2;
pub const OPERATORS: [OperatorType; 8] = [
    OperatorType { name: "Add Attribute", idname: "GEOMETRY_OT_attribute_add",
        description: "Add attribute to geometry", poll: "geometry_attributes_poll",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &["name", "domain", "data_type"] },
    OperatorType { name: "Remove Attribute", idname: "GEOMETRY_OT_attribute_remove",
        description: "Remove attribute from geometry",
        poll: "geometry_attributes_remove_poll",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[] },
    OperatorType { name: "Add Color Attribute", idname: "GEOMETRY_OT_color_attribute_add",
        description: "Add color attribute to geometry",
        poll: "geometry_attributes_poll", flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &["name", "domain", "data_type", "color"] },
    OperatorType { name: "Set Render Color",
        idname: "GEOMETRY_OT_color_attribute_render_set",
        description: "Set default color attribute used for rendering",
        poll: "geometry_attributes_for_mesh_poll",
        flag: OPTYPE_REGISTER | OPTYPE_INTERNAL, properties: &["name"] },
    OperatorType { name: "Remove Color Attribute",
        idname: "GEOMETRY_OT_color_attribute_remove",
        description: "Remove color attribute from geometry",
        poll: "geometry_color_attributes_remove_poll",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[] },
    OperatorType { name: "Duplicate Color Attribute",
        idname: "GEOMETRY_OT_color_attribute_duplicate",
        description: "Duplicate color attribute",
        poll: "geometry_color_attributes_duplicate_poll",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[] },
    OperatorType { name: "Convert Color Attribute",
        idname: "GEOMETRY_OT_color_attribute_convert",
        description: "Change how the color attribute is stored",
        poll: "geometry_color_attribute_convert_poll",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: &["domain", "data_type"] },
    OperatorType { name: "Convert Attribute", idname: "GEOMETRY_OT_attribute_convert",
        description: "Change how the attribute is stored",
        poll: "geometry_attribute_convert_poll",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &["mode", "domain", "data_type"] },
];
#[cfg(test)]
mod tests {
    use super::*;
    fn owner() -> AttributeOwner {
        AttributeOwner {
            kind: "Mesh", editable: true,
            domain_sizes: vec![(AttrDomain::Point, 4), (AttrDomain::Face, 2)],
            ..Default::default()
        }
    }
    #[test]
    fn add_makes_unique_and_active() {
        let mut o = owner();
        attribute_add_exec(&mut o, "Col", AttrDomain::Point, AttrType::ColorFloat).unwrap();
        attribute_add_exec(&mut o, "Col", AttrDomain::Point, AttrType::ColorFloat).unwrap();
        assert_eq!(o.active_name.as_deref(), Some("Col.001"));
        assert_eq!(o.default_color.as_deref(), Some("Col"));
        assert_eq!(o.active_color.as_deref(), Some("Col.001"));
    }
    #[test]
    fn convert_averages_domain() {
        let mut o = owner();
        attribute_add_exec(&mut o, "w", AttrDomain::Point, AttrType::Float).unwrap();
        o.attributes[0].values = vec![AttrValue::Float(1.0), AttrValue::Float(3.0),
                                      AttrValue::Float(2.0), AttrValue::Float(4.0)];
        convert_attribute(&mut o, "w", AttrDomain::Face, AttrType::Float,
                          &[vec![0, 1], vec![2, 3]]).unwrap();
        assert_eq!(o.find("w").unwrap().values,
                   vec![AttrValue::Float(2.0), AttrValue::Float(3.0)]);
    }
    #[test]
    fn rna_value_round_trip() {
        let mut bag = RnaValueBag { value_color: [1.0, 0.5, 0.0, 1.0], ..Default::default() };
        let v = retrieve_value(&bag, AttrType::ColorByte).unwrap();
        assert_eq!(v, AttrValue::ColorByte([255, 128, 0, 255]));
        set_value(&mut bag, v);
        assert!((bag.value_color[1] - 128.0 / 255.0).abs() < 1e-6);
        assert_eq!(rna_property_name_for_type(AttrType::Float3),
                   Some("value_float_vector_3d"));
    }
    #[test]
    fn vertex_group_weights() {
        let mut o = owner();
        attribute_add_exec(&mut o, "w", AttrDomain::Point, AttrType::Float).unwrap();
        o.attributes[0].values[1] = AttrValue::Float(0.5);
        assert_eq!(convert_to_vertex_group(&mut o, "w"), Some(vec![(1, 0.5)]));
        assert!(o.find("w").is_none());
    }
}
