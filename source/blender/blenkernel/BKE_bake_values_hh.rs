//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bake_values.hh` (commit 7d892b4e).
//! Values stored in a geometry-nodes bake, by node input id.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bake_values.hh";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written-partial: SocketValueVariant reduced to a small value enum; field capture on previous geometry and data-block remapping are identity here";

use std::collections::HashMap;
/// Attribute domain (duplicated).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrDomain { Point = 0, Edge = 1, Face = 2, Corner = 3, Curve = 4, Instance = 5, Layer = 6 }
/// Node socket data type (DNA `eNodeSocketDatatype`, common values).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NodeSocketDatatype {
    Float = 0, Vector = 1, Color = 2, Boolean = 3, Int = 6, String = 7,
    Geometry = 8, Object = 9, Material = 10, Rotation = 11,
}
/// Socket value variant (reduced: scalars, vectors, strings, geometry
/// and data-block references by name).
#[derive(Clone, Debug, PartialEq)]
pub enum SocketValueVariant {
    Float(f32), Int(i32), Bool(bool), Vector([f32; 3]), Color([f32; 4]),
    String(String), Geometry(String), DataBlock(String),
}
impl SocketValueVariant {
    pub fn socket_type(&self) -> NodeSocketDatatype {
        match self {
            Self::Float(_) => NodeSocketDatatype::Float,
            Self::Int(_) => NodeSocketDatatype::Int,
            Self::Bool(_) => NodeSocketDatatype::Boolean,
            Self::Vector(_) => NodeSocketDatatype::Vector,
            Self::Color(_) => NodeSocketDatatype::Color,
            Self::String(_) => NodeSocketDatatype::String,
            Self::Geometry(_) => NodeSocketDatatype::Geometry,
            Self::DataBlock(_) => NodeSocketDatatype::Object,
        }
    }
}
/// Compute context stand-in (hash of the node path upstream).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ComputeContext { pub hash: u64 }

/// Values of one bake, keyed by bake input id.
#[derive(Clone, Debug, Default)]
pub struct BakeValues {
    values_by_id: HashMap<i32, BakeValuesItem>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BakeValuesItem {
    pub value: SocketValueVariant,
    pub name: Option<String>,
}
impl BakeValues {
    pub fn new(values_by_id: HashMap<i32, BakeValuesItem>) -> Self { Self { values_by_id } }
    /// Creates bake values from run-time values, enforcing bake data
    /// restrictions. `is_for_cache`: when false, some run-time data
    /// can be kept that would otherwise dangle.
    pub fn from_runtime_values(
        runtime_values: Vec<InputValue>, _is_for_cache: bool,
    ) -> Self {
        let mut values_by_id = HashMap::new();
        for input in runtime_values {
            values_by_id.insert(input.id, BakeValuesItem {
                value: input.value, name: Some(input.name),
            });
        }
        Self { values_by_id }
    }
    /// Create valid run-time values again from the bake data, restoring
    /// data-block references. Missing ids yield a zero float.
    pub fn to_runtime_values(
        &self, keys: &[OutputKey], _compute_context: &ComputeContext,
    ) -> Vec<SocketValueVariant> {
        keys.iter().map(|key| {
            self.values_by_id.get(&key.id)
                .map(|item| item.value.clone())
                .unwrap_or(SocketValueVariant::Float(0.0))
        }).collect()
    }
    pub fn is_empty(&self) -> bool { self.values_by_id.is_empty() }
    pub fn clear(&mut self) { self.values_by_id.clear(); }
    pub fn values_by_id(&self) -> &HashMap<i32, BakeValuesItem> { &self.values_by_id }
}
/// One run-time input value to bake.
#[derive(Clone, Debug, PartialEq)]
pub struct InputValue {
    pub id: i32,
    pub name: String,
    pub value: SocketValueVariant,
    /// If given and the value is a field (not just an attribute), the
    /// field is captured on the previous geometry. Mainly preserves
    /// legacy behavior.
    pub field_domain: Option<AttrDomain>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutputKey { pub id: i32, pub socket_type: NodeSocketDatatype }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_round_trip() {
        let values = BakeValues::from_runtime_values(vec![
            InputValue { id: 1, name: "Scale".into(),
                value: SocketValueVariant::Float(2.0), field_domain: None },
        ], true);
        assert!(!values.is_empty());
        let out = values.to_runtime_values(
            &[OutputKey { id: 1, socket_type: NodeSocketDatatype::Float },
              OutputKey { id: 9, socket_type: NodeSocketDatatype::Float }],
            &ComputeContext::default());
        assert_eq!(out[0], SocketValueVariant::Float(2.0));
        assert_eq!(out[1], SocketValueVariant::Float(0.0));
    }
}
