//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_custom_props.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_custom_props.h";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written-partial: Alembic OCompoundProperty/OArrayProperty behind CustomPropsProvider trait; exporter declaration and value model preserved";

use std::collections::BTreeMap;

/// Stand-in ID property value. Arrays of arrays / strings mirror the
/// upstream `IDP_ARRAY` of `IDProperty` elements.
#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    Double(f64),
    String(String),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    /// Array of sub-properties (arrays-of-arrays or arrays-of-strings).
    IdpArray(Vec<IdProperty>),
    Group(Vec<IdProperty>),
    Unsupported,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub value: IdPropertyValue,
}
impl IdProperty {
    pub fn new(name: &str, value: IdPropertyValue) -> Self {
        Self { name: name.to_string(), value }
    }
}

/// Typed value handed to the Alembic provider. Scalars are written as
/// single-element arrays, matching Maya/Houdini convention upstream.
#[derive(Clone, Debug, PartialEq)]
pub enum AbcPropertyValue {
    BoolArray(Vec<bool>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    StringArray(Vec<String>),
}

/// External Alembic surface: array-property creation and sample writes on
/// the owner's compound property.
pub trait CustomPropsProvider {
    /// Compound path of the owning writer; requested lazily, only when a
    /// property is actually written (otherwise an invalid file results).
    fn owner_compound(&mut self) -> Option<String>;
    fn owner_timesample_index(&self) -> u32;
    fn create_array_property(&mut self, compound: &str, name: &str, value: &AbcPropertyValue) -> String;
    fn set_array_property(&mut self, property_path: &str, value: &AbcPropertyValue);
}

/// Writes custom properties (ID properties) to Alembic, keeping property
/// handles alive so the library does not finalize data early.
#[derive(Clone, Debug, Default)]
pub struct CustomPropertiesExporter {
    /// Owner writer path (stand-in `ABCAbstractWriter *`).
    pub owner_path: String,
    pub compound_prop: Option<String>,
    /// Blender property name -> Alembic property path.
    pub abc_properties: BTreeMap<String, String>,
}
impl CustomPropertiesExporter {
    pub fn new(owner_path: &str) -> Self {
        Self { owner_path: owner_path.to_string(), compound_prop: None, abc_properties: BTreeMap::new() }
    }
}

/// Convert positions to Alembic points (stand-in `Imath::V3f` list).
pub fn get_positions(positions: &[[f32; 3]], points: &mut Vec<[f32; 3]>) {
    points.clear();
    points.extend_from_slice(positions);
}

/// Attribute access stand-in for velocity lookup.
#[derive(Clone, Debug, Default)]
pub struct AttributeAccessor {
    pub point_velocity: Option<Vec<[f32; 3]>>,
}

/// Fill `velocities` from the point-domain velocity attribute; returns
/// true when such an attribute existed.
pub fn get_velocities(attributes: &AttributeAccessor, velocities: &mut Vec<[f32; 3]>) -> bool {
    match &attributes.point_velocity {
        Some(values) => {
            velocities.clear();
            velocities.extend_from_slice(values);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn positions_and_velocities() {
        let mut points = vec![[9.0; 3]];
        get_positions(&[[1.0, 2.0, 3.0]], &mut points);
        assert_eq!(points, vec![[1.0, 2.0, 3.0]]);
        let mut velocities = Vec::new();
        assert!(!get_velocities(&AttributeAccessor::default(), &mut velocities));
        let accessor = AttributeAccessor { point_velocity: Some(vec![[0.5; 3]]) };
        assert!(get_velocities(&accessor, &mut velocities));
        assert_eq!(velocities, vec![[0.5; 3]]);
    }
    #[test]
    fn exporter_starts_empty() {
        let exporter = CustomPropertiesExporter::new("/Cube");
        assert!(exporter.compound_prop.is_none());
        assert!(exporter.abc_properties.is_empty());
    }
}
