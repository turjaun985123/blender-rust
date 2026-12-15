//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_geometry_fields.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Geometry field contexts and field inputs evaluated against attribute stores.
//! Omissions: fn::Field/MultiFunction machinery, CPPType and real Mesh/Curves/Instances data; values are a local enum and geometry is an attribute store.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_geometry_fields.hh";
pub const ORIGINAL_LINES: u32 = 572;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrDomain { Point, Edge, Face, Corner, Curve, Instance, Layer }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeometryComponentType { Mesh, PointCloud, Instance, Volume, Curve, Edit, GreasePencil }

#[derive(Clone, Debug, PartialEq)]
pub enum FieldValue { Bool(bool), Int(i32), Float(f32), Vec3([f32; 3]) }
impl FieldValue {
    pub fn default_for(kind: &str) -> Self {
        match kind { "bool" => Self::Bool(false), "int" => Self::Int(0),
            "float3" => Self::Vec3([0.0; 3]), _ => Self::Float(0.0) }
    }
}

/// Minimal stand-in for a component's attributes: name -> (domain, values).
#[derive(Clone, Debug, Default)]
pub struct AttributeStore {
    pub domain_sizes: HashMap<AttrDomain, usize>,
    pub attributes: HashMap<String, (AttrDomain, Vec<FieldValue>)>,
    pub ids: Vec<i32>,
    pub layer_names: Vec<String>,
}
impl AttributeStore {
    pub fn domain_size(&self, domain: AttrDomain) -> usize {
        self.domain_sizes.get(&domain).copied().unwrap_or(0)
    }
    pub fn lookup(&self, name: &str) -> Option<&(AttrDomain, Vec<FieldValue>)> {
        self.attributes.get(name)
    }
}

#[derive(Clone, Debug)]
pub struct GeometryFieldContext {
    pub component_type: GeometryComponentType,
    pub domain: AttrDomain,
    pub grease_pencil_layer_index: i32,
    pub store: AttributeStore,
}
impl GeometryFieldContext {
    pub fn new(component_type: GeometryComponentType, domain: AttrDomain, store: AttributeStore) -> Self {
        Self { component_type, domain, grease_pencil_layer_index: -1, store }
    }
    pub fn with_domain(&self, domain: AttrDomain) -> Self {
        let mut c = self.clone(); c.domain = domain; c
    }
    pub fn grease_pencil_layer_index(&self) -> i32 {
        assert_eq!(self.component_type, GeometryComponentType::GreasePencil);
        assert!(matches!(self.domain, AttrDomain::Layer | AttrDomain::Curve | AttrDomain::Point));
        self.grease_pencil_layer_index
    }
    pub fn domain_size(&self) -> usize { self.store.domain_size(self.domain) }
}

/// Typed contexts mirroring the upstream per-component context classes.
macro_rules! typed_context {
    ($name:ident, $ty:expr, $domain:expr) => {
        #[derive(Clone, Debug)]
        pub struct $name { pub store: AttributeStore, pub domain: AttrDomain }
        impl $name {
            pub fn new(store: AttributeStore, domain: AttrDomain) -> Self { Self { store, domain } }
            pub fn to_geometry_context(&self) -> GeometryFieldContext {
                GeometryFieldContext::new($ty, self.domain, self.store.clone())
            }
        }
    };
}
typed_context!(MeshFieldContext, GeometryComponentType::Mesh, AttrDomain::Point);
typed_context!(CurvesFieldContext, GeometryComponentType::Curve, AttrDomain::Curve);
typed_context!(GreasePencilLayerFieldContext, GeometryComponentType::GreasePencil, AttrDomain::Curve);

#[derive(Clone, Debug)]
pub struct PointCloudFieldContext { pub store: AttributeStore }
#[derive(Clone, Debug)]
pub struct GreasePencilFieldContext { pub store: AttributeStore }
#[derive(Clone, Debug)]
pub struct InstancesFieldContext { pub store: AttributeStore }
impl PointCloudFieldContext {
    pub fn domain(&self) -> AttrDomain { AttrDomain::Point }
}
impl InstancesFieldContext {
    pub fn domain(&self) -> AttrDomain { AttrDomain::Instance }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeFieldDomain { None, Domain(AttrDomain), Constant }

pub trait GeometryFieldInput {
    fn get_values(&self, context: &GeometryFieldContext, mask: &[usize]) -> Vec<FieldValue>;
    fn preferred_domain(&self, _context: &GeometryFieldContext) -> Option<AttrDomain> { None }
    fn native_domain_info(&self, _context: &GeometryFieldContext) -> NativeFieldDomain {
        NativeFieldDomain::None
    }
    fn socket_inspection_name(&self) -> String { String::new() }
    /// Stable identity bytes for hashing, mirroring `hash_unique`.
    fn hash_unique(&self) -> Vec<u8> { self.socket_inspection_name().into_bytes() }
}

fn gather(values: &[FieldValue], mask: &[usize], fallback: FieldValue) -> Vec<FieldValue> {
    mask.iter().map(|&i| values.get(i).cloned().unwrap_or_else(|| fallback.clone())).collect()
}

#[derive(Clone, Debug)]
pub struct AttributeFieldInput {
    pub name: String, pub type_name: String, pub socket_inspection: Option<String>,
}
impl AttributeFieldInput {
    pub fn new(name: impl Into<String>, type_name: impl Into<String>) -> Self {
        Self { name: name.into(), type_name: type_name.into(), socket_inspection: None }
    }
    pub fn attribute_name(&self) -> &str { &self.name }
}
impl GeometryFieldInput for AttributeFieldInput {
    fn get_values(&self, context: &GeometryFieldContext, mask: &[usize]) -> Vec<FieldValue> {
        let fallback = FieldValue::default_for(&self.type_name);
        match context.store.lookup(&self.name) {
            Some((_, values)) => gather(values, mask, fallback),
            None => vec![fallback; mask.len()],
        }
    }
    fn preferred_domain(&self, context: &GeometryFieldContext) -> Option<AttrDomain> {
        context.store.lookup(&self.name).map(|(d, _)| *d)
    }
    fn native_domain_info(&self, context: &GeometryFieldContext) -> NativeFieldDomain {
        match self.preferred_domain(context) {
            Some(d) => NativeFieldDomain::Domain(d), None => NativeFieldDomain::Constant,
        }
    }
    fn socket_inspection_name(&self) -> String {
        self.socket_inspection.clone().unwrap_or_else(|| self.name.clone())
    }
}

#[derive(Clone, Debug)]
pub struct AttributeExistsFieldInput { pub name: String }
impl GeometryFieldInput for AttributeExistsFieldInput {
    fn get_values(&self, context: &GeometryFieldContext, mask: &[usize]) -> Vec<FieldValue> {
        vec![FieldValue::Bool(context.store.lookup(&self.name).is_some()); mask.len()]
    }
    fn native_domain_info(&self, _c: &GeometryFieldContext) -> NativeFieldDomain {
        NativeFieldDomain::Constant
    }
}

#[derive(Clone, Debug)]
pub struct NamedLayerSelectionFieldInput { pub layer_name: String }
impl GeometryFieldInput for NamedLayerSelectionFieldInput {
    fn get_values(&self, context: &GeometryFieldContext, mask: &[usize]) -> Vec<FieldValue> {
        mask.iter().map(|&i| FieldValue::Bool(
            context.store.layer_names.get(i).map(|n| n == &self.layer_name).unwrap_or(false)
        )).collect()
    }
    fn preferred_domain(&self, _c: &GeometryFieldContext) -> Option<AttrDomain> {
        Some(AttrDomain::Layer)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct IdAttributeFieldInput;
impl GeometryFieldInput for IdAttributeFieldInput {
    fn get_values(&self, context: &GeometryFieldContext, mask: &[usize]) -> Vec<FieldValue> {
        mask.iter().map(|&i| FieldValue::Int(
            context.store.ids.get(i).copied().unwrap_or(i as i32))).collect()
    }
    fn socket_inspection_name(&self) -> String { "ID".into() }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NormalFieldInput { pub legacy_corner_normals: bool, pub true_normals: bool }
impl GeometryFieldInput for NormalFieldInput {
    fn get_values(&self, context: &GeometryFieldContext, mask: &[usize]) -> Vec<FieldValue> {
        match context.store.lookup("normal") {
            Some((_, v)) => gather(v, mask, FieldValue::Vec3([0.0, 0.0, 1.0])),
            None => vec![FieldValue::Vec3([0.0, 0.0, 1.0]); mask.len()],
        }
    }
    fn socket_inspection_name(&self) -> String { "Normal".into() }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CurveLengthFieldInput;
impl GeometryFieldInput for CurveLengthFieldInput {
    fn get_values(&self, context: &GeometryFieldContext, mask: &[usize]) -> Vec<FieldValue> {
        match context.store.lookup("curve_length") {
            Some((_, v)) => gather(v, mask, FieldValue::Float(0.0)),
            None => vec![FieldValue::Float(0.0); mask.len()],
        }
    }
    fn preferred_domain(&self, _c: &GeometryFieldContext) -> Option<AttrDomain> {
        Some(AttrDomain::Curve)
    }
}

/// Evaluate a value field at indices produced by an index field.
pub struct EvaluateAtIndexInput {
    pub index_values: Vec<i32>,
    pub value_field: Box<dyn GeometryFieldInput>,
    pub value_field_domain: AttrDomain,
}
impl GeometryFieldInput for EvaluateAtIndexInput {
    fn get_values(&self, context: &GeometryFieldContext, mask: &[usize]) -> Vec<FieldValue> {
        let indices: Vec<usize> = mask.iter()
            .map(|&i| self.index_values.get(i).copied().unwrap_or(0).max(0) as usize).collect();
        let sub = context.with_domain(self.value_field_domain);
        self.value_field.get_values(&sub, &indices)
    }
    fn preferred_domain(&self, _c: &GeometryFieldContext) -> Option<AttrDomain> {
        Some(self.value_field_domain)
    }
}

/// SampleIndexFunction: value field of source geometry sampled by index.
pub struct SampleIndexFunction {
    pub source: GeometryFieldContext,
    pub value_field: Box<dyn GeometryFieldInput>,
    pub domain: AttrDomain,
}
impl SampleIndexFunction {
    pub fn sample(&self, indices: &[i32]) -> Vec<FieldValue> {
        let mask: Vec<usize> = indices.iter().map(|&i| i.max(0) as usize).collect();
        self.value_field.get_values(&self.source.with_domain(self.domain), &mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> GeometryFieldContext {
        let mut store = AttributeStore::default();
        store.domain_sizes.insert(AttrDomain::Point, 3);
        store.attributes.insert("w".into(), (AttrDomain::Point,
            vec![FieldValue::Float(1.0), FieldValue::Float(2.0), FieldValue::Float(3.0)]));
        store.ids = vec![10, 20, 30];
        GeometryFieldContext::new(GeometryComponentType::Mesh, AttrDomain::Point, store)
    }
    #[test]
    fn attribute_and_id_inputs() {
        let c = ctx();
        let input = AttributeFieldInput::new("w", "float");
        assert_eq!(input.get_values(&c, &[2, 0]),
            vec![FieldValue::Float(3.0), FieldValue::Float(1.0)]);
        assert_eq!(input.preferred_domain(&c), Some(AttrDomain::Point));
        assert_eq!(IdAttributeFieldInput.get_values(&c, &[1]), vec![FieldValue::Int(20)]);
        assert_eq!(AttributeExistsFieldInput { name: "nope".into() }.get_values(&c, &[0]),
            vec![FieldValue::Bool(false)]);
    }
}
