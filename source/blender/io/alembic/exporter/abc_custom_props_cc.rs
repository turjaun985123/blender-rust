//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_custom_props.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_custom_props.cc";
pub const ORIGINAL_LINES: u32 = 297;
pub const STATUS: &str = "written-partial: Alembic typed array properties behind CustomPropsProvider trait; ID property dispatch, flattening and axis conversion preserved";

use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    Double(f64),
    String(String),
    BoolArray(Vec<bool>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    /// Array of sub-properties (strings or numeric arrays).
    IdpArray(Vec<IdProperty>),
    Group(Vec<IdProperty>),
    Id,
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
#[derive(Clone, Debug, PartialEq)]
pub enum AbcPropertyValue {
    BoolArray(Vec<bool>),
    IntArray(Vec<i32>),
    FloatArray(Vec<f32>),
    DoubleArray(Vec<f64>),
    StringArray(Vec<String>),
}
pub trait CustomPropsProvider {
    fn owner_compound(&mut self) -> String;
    fn owner_timesample_index(&self) -> u32;
    fn create_array_property(&mut self, compound: &str, name: &str, timesample_index: u32) -> String;
    fn set_array_sample(&mut self, property_path: &str, value: &AbcPropertyValue);
}
#[derive(Clone, Debug, Default)]
pub struct CustomPropertiesExporter {
    pub owner_path: String,
    pub abc_properties: BTreeMap<String, String>,
}
impl CustomPropertiesExporter {
    pub fn new(owner_path: &str) -> Self {
        Self { owner_path: owner_path.to_string(), abc_properties: BTreeMap::new() }
    }
    pub fn write_all<P: CustomPropsProvider>(&mut self, provider: &mut P, group: Option<&[IdProperty]>) {
        let Some(group) = group else { return };
        for property in group {
            self.write(provider, property);
        }
    }
    pub fn write<P: CustomPropsProvider>(&mut self, provider: &mut P, property: &IdProperty) {
        assert!(!property.name.is_empty());
        match &property.value {
            IdPropertyValue::String(v) => {
                self.set_scalar(provider, &property.name, AbcPropertyValue::StringArray(vec![v.clone()]));
            }
            IdPropertyValue::Int(v) => {
                self.set_scalar(provider, &property.name, AbcPropertyValue::IntArray(vec![*v]));
            }
            IdPropertyValue::Float(v) => {
                self.set_scalar(provider, &property.name, AbcPropertyValue::FloatArray(vec![*v]));
            }
            IdPropertyValue::Double(v) => {
                self.set_scalar(provider, &property.name, AbcPropertyValue::DoubleArray(vec![*v]));
            }
            IdPropertyValue::Bool(v) => {
                self.set_scalar(provider, &property.name, AbcPropertyValue::BoolArray(vec![*v]));
            }
            IdPropertyValue::BoolArray(_) | IdPropertyValue::IntArray(_)
            | IdPropertyValue::FloatArray(_) | IdPropertyValue::DoubleArray(_) => {
                self.write_array(provider, property);
            }
            IdPropertyValue::IdpArray(_) => self.write_idparray(provider, property),
            IdPropertyValue::Group(_) | IdPropertyValue::Id | IdPropertyValue::Unsupported => {}
        }
    }
    fn write_array<P: CustomPropsProvider>(&mut self, provider: &mut P, property: &IdProperty) {
        let value = match &property.value {
            IdPropertyValue::IntArray(v) => AbcPropertyValue::IntArray(v.clone()),
            IdPropertyValue::FloatArray(v) => AbcPropertyValue::FloatArray(v.clone()),
            IdPropertyValue::DoubleArray(v) => AbcPropertyValue::DoubleArray(v.clone()),
            IdPropertyValue::BoolArray(v) => AbcPropertyValue::BoolArray(v.clone()),
            _ => return,
        };
        self.set_array_property(provider, &property.name, value);
    }
    fn write_idparray<P: CustomPropsProvider>(&mut self, provider: &mut P, property: &IdProperty) {
        let IdPropertyValue::IdpArray(elements) = &property.value else { return };
        if elements.is_empty() {
            return;
        }
        debug_assert!(elements.iter().all(|e| std::mem::discriminant(&e.value) == std::mem::discriminant(&elements[0].value)));
        match &elements[0].value {
            IdPropertyValue::String(_) => self.write_idparray_of_strings(provider, property),
            IdPropertyValue::BoolArray(_) | IdPropertyValue::IntArray(_)
            | IdPropertyValue::FloatArray(_) | IdPropertyValue::DoubleArray(_) => {
                self.write_idparray_of_numbers(provider, property);
            }
            _ => {}
        }
    }
    fn write_idparray_of_strings<P: CustomPropsProvider>(&mut self, provider: &mut P, property: &IdProperty) {
        let IdPropertyValue::IdpArray(elements) = &property.value else { return };
        let strings: Vec<String> = elements
            .iter()
            .filter_map(|e| match &e.value {
                IdPropertyValue::String(s) => Some(s.clone()),
                _ => None,
            })
            .collect();
        self.set_array_property(provider, &property.name, AbcPropertyValue::StringArray(strings));
    }
    fn write_idparray_of_numbers<P: CustomPropsProvider>(&mut self, provider: &mut P, property: &IdProperty) {
        let IdPropertyValue::IdpArray(rows) = &property.value else { return };
        // Flatten rows into one long array; no matrix assumption upstream.
        let value = match &rows[0].value {
            IdPropertyValue::IntArray(_) => AbcPropertyValue::IntArray(
                rows.iter().flat_map(|r| match &r.value {
                    IdPropertyValue::IntArray(v) => v.clone(),
                    _ => Vec::new(),
                }).collect(),
            ),
            IdPropertyValue::FloatArray(_) => AbcPropertyValue::FloatArray(
                rows.iter().flat_map(|r| match &r.value {
                    IdPropertyValue::FloatArray(v) => v.clone(),
                    _ => Vec::new(),
                }).collect(),
            ),
            IdPropertyValue::DoubleArray(_) => AbcPropertyValue::DoubleArray(
                rows.iter().flat_map(|r| match &r.value {
                    IdPropertyValue::DoubleArray(v) => v.clone(),
                    _ => Vec::new(),
                }).collect(),
            ),
            IdPropertyValue::BoolArray(_) => AbcPropertyValue::BoolArray(
                rows.iter().flat_map(|r| match &r.value {
                    IdPropertyValue::BoolArray(v) => v.clone(),
                    _ => Vec::new(),
                }).collect(),
            ),
            _ => return,
        };
        self.set_array_property(provider, &property.name, value);
    }
    fn set_scalar<P: CustomPropsProvider>(&mut self, provider: &mut P, name: &str, value: AbcPropertyValue) {
        self.set_array_property(provider, name, value);
    }
    fn set_array_property<P: CustomPropsProvider>(&mut self, provider: &mut P, name: &str, value: AbcPropertyValue) {
        let path = match self.abc_properties.get(name) {
            Some(existing) => existing.clone(),
            None => {
                let created = self.create_abc_property(provider, name);
                self.abc_properties.insert(name.to_string(), created.clone());
                created
            }
        };
        provider.set_array_sample(&path, &value);
    }
    fn create_abc_property<P: CustomPropsProvider>(&mut self, provider: &mut P, name: &str) -> String {
        let compound = provider.owner_compound();
        let timesample_index = provider.owner_timesample_index();
        provider.create_array_property(&compound, name, timesample_index)
    }
}
pub fn copy_yup_from_zup(zup: [f32; 3]) -> [f32; 3] {
    [zup[0], zup[2], -zup[1]]
}
/// Positions converted from Z-up to Y-up.
pub fn get_positions(positions: &[[f32; 3]], points: &mut Vec<[f32; 3]>) {
    points.clear();
    points.extend(positions.iter().map(|p| copy_yup_from_zup(*p)));
}
#[derive(Clone, Debug, Default)]
pub struct AttributeAccessor {
    pub point_velocity: Option<Vec<[f32; 3]>>,
}
/// Velocity attribute (fluid sim / sequence cache / geometry nodes),
/// converted to Y-up. False when absent or empty.
pub fn get_velocities(attributes: &AttributeAccessor, velocities: &mut Vec<[f32; 3]>) -> bool {
    match &attributes.point_velocity {
        Some(values) if !values.is_empty() => {
            velocities.clear();
            velocities.extend(values.iter().map(|v| copy_yup_from_zup(*v)));
            true
        }
        _ => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { created: u32, samples: Vec<(String, AbcPropertyValue)> }
    impl CustomPropsProvider for Fake {
        fn owner_compound(&mut self) -> String { "/Cube.userProperties".into() }
        fn owner_timesample_index(&self) -> u32 { 0 }
        fn create_array_property(&mut self, compound: &str, name: &str, _t: u32) -> String {
            self.created += 1;
            format!("{compound}/{name}")
        }
        fn set_array_sample(&mut self, path: &str, value: &AbcPropertyValue) {
            self.samples.push((path.to_string(), value.clone()));
        }
    }
    #[test]
    fn write_all_dispatch() {
        let group = vec![
            IdProperty::new("count", IdPropertyValue::Int(3)),
            IdProperty::new("label", IdPropertyValue::String("hi".into())),
            IdProperty::new("matrix", IdPropertyValue::IdpArray(vec![
                IdProperty::new("", IdPropertyValue::FloatArray(vec![1.0, 2.0])),
                IdProperty::new("", IdPropertyValue::FloatArray(vec![3.0])),
            ])),
            IdProperty::new("tags", IdPropertyValue::IdpArray(vec![
                IdProperty::new("", IdPropertyValue::String("a".into())),
                IdProperty::new("", IdPropertyValue::String("b".into())),
            ])),
            IdProperty::new("empty", IdPropertyValue::IdpArray(vec![])),
            IdProperty::new("nested", IdPropertyValue::Group(vec![])),
        ];
        let mut exporter = CustomPropertiesExporter::new("/Cube");
        let mut provider = Fake::default();
        exporter.write_all(&mut provider, None);
        exporter.write_all(&mut provider, Some(&group));
        assert_eq!(provider.samples.len(), 4);
        assert_eq!(provider.samples[0].1, AbcPropertyValue::IntArray(vec![3]));
        assert_eq!(provider.samples[2].1, AbcPropertyValue::FloatArray(vec![1.0, 2.0, 3.0]));
        assert_eq!(provider.samples[3].1, AbcPropertyValue::StringArray(vec!["a".into(), "b".into()]));
        // Second write reuses created properties.
        exporter.write_all(&mut provider, Some(&group));
        assert_eq!(provider.created, 4);
    }
    #[test]
    fn positions_velocities_yup() {
        let mut points = Vec::new();
        get_positions(&[[1.0, 2.0, 3.0]], &mut points);
        assert_eq!(points, vec![[1.0, 3.0, -2.0]]);
        let mut velocities = Vec::new();
        assert!(!get_velocities(&AttributeAccessor::default(), &mut velocities));
        let accessor = AttributeAccessor { point_velocity: Some(vec![[0.0, 1.0, 0.0]]) };
        assert!(get_velocities(&accessor, &mut velocities));
        assert_eq!(velocities, vec![[0.0, 0.0, -1.0]]);
    }
}
