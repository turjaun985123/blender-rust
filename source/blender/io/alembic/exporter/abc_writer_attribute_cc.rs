//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_attribute.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_attribute.cc";
pub const ORIGINAL_LINES: u32 = 360;
pub const STATUS: &str = "written-partial: Alembic TypedGeomParam creation behind AttributeParamProvider trait; type conversion, scope mapping, corner reversal and empty-sample logic preserved";

use std::collections::BTreeMap;
pub const BYTE_COLOR_FLOAT_SCALE: f32 = 1.0 / 255.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryScope {
    Unknown,
    Constant,
    Uniform,
    Varying,
    Vertex,
    FaceVarying,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
    Curve,
    Instance,
    Layer,
}
pub fn scope_for_attribute_domain(domain: AttrDomain) -> GeometryScope {
    match domain {
        AttrDomain::Point => GeometryScope::Vertex,
        AttrDomain::Curve | AttrDomain::Face => GeometryScope::Uniform,
        AttrDomain::Corner => GeometryScope::FaceVarying,
        AttrDomain::Instance | AttrDomain::Edge | AttrDomain::Layer => GeometryScope::Unknown,
    }
}
/// Attribute values after conversion to Alembic types.
#[derive(Clone, Debug, PartialEq)]
pub enum AbcAttributeValues {
    Bool(Vec<bool>),
    Int8(Vec<i8>),
    Short2(Vec<[i16; 2]>),
    Int32(Vec<i32>),
    Int2(Vec<[i32; 2]>),
    Float(Vec<f32>),
    Float2(Vec<[f32; 2]>),
    Float3(Vec<[f32; 3]>),
    Color(Vec<[f32; 4]>),
    Quat(Vec<[f32; 4]>),
    Matrix(Vec<[[f64; 4]; 4]>),
    String(Vec<String>),
}
impl AbcAttributeValues {
    pub fn len(&self) -> usize {
        match self {
            Self::Bool(v) => v.len(),
            Self::Int8(v) => v.len(),
            Self::Short2(v) => v.len(),
            Self::Int32(v) => v.len(),
            Self::Int2(v) => v.len(),
            Self::Float(v) => v.len(),
            Self::Float2(v) => v.len(),
            Self::Float3(v) => v.len(),
            Self::Color(v) => v.len(),
            Self::Quat(v) => v.len(),
            Self::Matrix(v) => v.len(),
            Self::String(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Bool(_) => "bool",
            Self::Int8(_) => "int8",
            Self::Short2(_) => "short2",
            Self::Int32(_) => "int32",
            Self::Int2(_) => "int2",
            Self::Float(_) => "float",
            Self::Float2(_) => "float2",
            Self::Float3(_) => "float3",
            Self::Color(_) => "color",
            Self::Quat(_) => "quat",
            Self::Matrix(_) => "float4x4",
            Self::String(_) => "string",
        }
    }
    fn first_only(&self) -> Self {
        macro_rules! take1 {
            ($v:expr, $variant:ident) => {
                Self::$variant($v.iter().take(1).cloned().collect())
            };
        }
        match self {
            Self::Bool(v) => take1!(v, Bool),
            Self::Int8(v) => take1!(v, Int8),
            Self::Short2(v) => take1!(v, Short2),
            Self::Int32(v) => take1!(v, Int32),
            Self::Int2(v) => take1!(v, Int2),
            Self::Float(v) => take1!(v, Float),
            Self::Float2(v) => take1!(v, Float2),
            Self::Float3(v) => take1!(v, Float3),
            Self::Color(v) => take1!(v, Color),
            Self::Quat(v) => take1!(v, Quat),
            Self::Matrix(v) => take1!(v, Matrix),
            Self::String(v) => take1!(v, String),
        }
    }
    fn reordered(&self, indices: &[usize]) -> Self {
        macro_rules! pick {
            ($v:expr, $variant:ident) => {
                Self::$variant(indices.iter().map(|&i| $v[i].clone()).collect())
            };
        }
        match self {
            Self::Bool(v) => pick!(v, Bool),
            Self::Int8(v) => pick!(v, Int8),
            Self::Short2(v) => pick!(v, Short2),
            Self::Int32(v) => pick!(v, Int32),
            Self::Int2(v) => pick!(v, Int2),
            Self::Float(v) => pick!(v, Float),
            Self::Float2(v) => pick!(v, Float2),
            Self::Float3(v) => pick!(v, Float3),
            Self::Color(v) => pick!(v, Color),
            Self::Quat(v) => pick!(v, Quat),
            Self::Matrix(v) => pick!(v, Matrix),
            Self::String(v) => pick!(v, String),
        }
    }
}
pub fn copy_yup_from_zup(zup: [f32; 3]) -> [f32; 3] {
    [zup[0], zup[2], -zup[1]]
}
/// float3 attributes are axis-swapped to Y-up.
pub fn convert_float3(values: &[[f32; 3]]) -> AbcAttributeValues {
    AbcAttributeValues::Float3(values.iter().map(|v| copy_yup_from_zup(*v)).collect())
}
/// Byte colors become float colors (importer only cares about float).
pub fn convert_byte_color(values: &[[u8; 4]]) -> AbcAttributeValues {
    AbcAttributeValues::Color(
        values
            .iter()
            .map(|c| [
                c[0] as f32 * BYTE_COLOR_FLOAT_SCALE,
                c[1] as f32 * BYTE_COLOR_FLOAT_SCALE,
                c[2] as f32 * BYTE_COLOR_FLOAT_SCALE,
                c[3] as f32 * BYTE_COLOR_FLOAT_SCALE,
            ])
            .collect(),
    )
}
/// Quaternion imaginary part is axis-swapped; stored as (w, x, y, z).
pub fn convert_quaternion(values: &[[f32; 4]]) -> AbcAttributeValues {
    AbcAttributeValues::Quat(
        values
            .iter()
            .map(|q| {
                let v = copy_yup_from_zup([q[1], q[2], q[3]]);
                [q[0], v[0], v[1], v[2]]
            })
            .collect(),
    )
}
#[derive(Clone, Debug, Default)]
pub struct GeomParamHandle {
    pub path: String,
    pub type_name: String,
    pub samples_written: usize,
    pub valid: bool,
}
#[derive(Clone, Debug, Default)]
pub struct AttributeParamMaps {
    pub params: BTreeMap<String, GeomParamHandle>,
}
pub trait AttributeParamProvider {
    fn property_header_type(&self, compound: &str, name: &str) -> Option<String>;
    fn create_geom_param(&mut self, compound: &str, name: &str, scope: GeometryScope) -> GeomParamHandle;
    fn set_time_sampling(&mut self, param_path: &str, timesample_index: i32);
    fn write_sample(&mut self, param_path: &str, values: &AbcAttributeValues, scope: GeometryScope);
    /// Zero-size (but non-null) array sample marking the attribute missing.
    fn write_empty_sample(&mut self, param_path: &str);
    fn warn(&mut self, message: &str);
    fn valid_abc_name(&self, name: &str) -> String;
    fn is_reserved_attribute_name(&self, name: &str) -> bool;
}
impl AttributeParamMaps {
    pub fn ensure_param<P: AttributeParamProvider>(
        &mut self,
        provider: &mut P,
        compound: &str,
        name: &str,
        type_name: &str,
        scope: GeometryScope,
    ) -> GeomParamHandle {
        if let Some(existing) = self.params.get(name) {
            if existing.valid {
                return existing.clone();
            }
        }
        let mut handle = provider.create_geom_param(compound, name, scope);
        handle.type_name = type_name.to_string();
        self.params.insert(name.to_string(), handle.clone());
        handle
    }
    pub fn write_empty_samples<P: AttributeParamProvider>(&mut self, provider: &mut P, num_geom_samples: usize) {
        let paths: Vec<String> = self
            .params
            .values_mut()
            .flat_map(|handle| {
                let missing = num_geom_samples.saturating_sub(handle.samples_written);
                handle.samples_written += missing;
                std::iter::repeat(handle.path.clone()).take(missing).collect::<Vec<_>>()
            })
            .collect();
        for path in paths {
            provider.write_empty_sample(&path);
        }
    }
}
#[derive(Clone, Debug)]
pub struct AttributeIter {
    pub name: String,
    pub domain: AttrDomain,
    pub data_type: String,
    pub values: AbcAttributeValues,
    pub is_single: bool,
}
/// Corner indices in reverse winding order per face.
pub fn reversed_corner_indices(faces: &[(usize, usize)]) -> Vec<usize> {
    let mut indices = Vec::new();
    for &(start, size) in faces {
        for j in (0..size).rev() {
            indices.push(start + j);
        }
    }
    indices
}
pub fn create_geom_param_for_attribute<P: AttributeParamProvider>(
    provider: &mut P,
    compound: &str,
    param_maps: &mut AttributeParamMaps,
    attr: &AttributeIter,
    timesample_index: i32,
    faces: &[(usize, usize)],
    object_name: &str,
    num_geom_samples: usize,
) {
    let scope = scope_for_attribute_domain(attr.domain);
    if scope == GeometryScope::Unknown {
        provider.warn(&format!(
            "On object '{object_name}', attribute '{}' cannot be converted to Alembic",
            attr.name
        ));
        return;
    }
    let valid_name = provider.valid_abc_name(&attr.name);
    if provider.is_reserved_attribute_name(&valid_name)
        && provider.property_header_type(compound, &valid_name).is_some()
    {
        provider.warn(&format!(
            "On object '{object_name}', attribute '{}' is using a reserved name",
            attr.name
        ));
        return;
    }
    if attr.data_type == "float4" {
        provider.warn(&format!(
            "On object '{object_name}', attribute '{}' is not supported by Alembic",
            attr.name
        ));
        return;
    }
    let (values, corrected_scope) = if attr.is_single {
        (attr.values.first_only(), GeometryScope::Constant)
    } else if scope == GeometryScope::FaceVarying {
        (attr.values.reordered(&reversed_corner_indices(faces)), scope)
    } else {
        (attr.values.clone(), scope)
    };
    if let Some(existing_type) = provider.property_header_type(compound, &valid_name) {
        if existing_type != values.type_name() {
            provider.warn(&format!(
                "On object '{object_name}', cannot write attribute '{}' as the type has changed",
                attr.name
            ));
            return;
        }
    }
    let handle = param_maps.ensure_param(provider, compound, &valid_name, values.type_name(), corrected_scope);
    provider.set_time_sampling(&handle.path, timesample_index);
    // Fill empty samples up to the geometry sample count first.
    if let Some(stored) = param_maps.params.get_mut(&valid_name) {
        let missing = num_geom_samples.saturating_sub(stored.samples_written);
        stored.samples_written += missing;
        for _ in 0..missing {
            provider.write_empty_sample(&handle.path);
        }
        stored.samples_written += 1;
    }
    provider.write_sample(&handle.path, &values, corrected_scope);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake {
        headers: BTreeMap<String, String>,
        samples: Vec<(String, AbcAttributeValues, GeometryScope)>,
        empty: u32,
        warnings: Vec<String>,
    }
    impl AttributeParamProvider for Fake {
        fn property_header_type(&self, _c: &str, name: &str) -> Option<String> {
            self.headers.get(name).cloned()
        }
        fn create_geom_param(&mut self, compound: &str, name: &str, _s: GeometryScope) -> GeomParamHandle {
            GeomParamHandle { path: format!("{compound}/{name}"), type_name: String::new(), samples_written: 0, valid: true }
        }
        fn set_time_sampling(&mut self, _p: &str, _t: i32) {}
        fn write_sample(&mut self, p: &str, v: &AbcAttributeValues, s: GeometryScope) {
            self.samples.push((p.to_string(), v.clone(), s));
        }
        fn write_empty_sample(&mut self, _p: &str) { self.empty += 1; }
        fn warn(&mut self, message: &str) { self.warnings.push(message.to_string()); }
        fn valid_abc_name(&self, name: &str) -> String { name.replace('/', "_") }
        fn is_reserved_attribute_name(&self, name: &str) -> bool { name == "P" }
    }
    #[test]
    fn scope_mapping() {
        assert_eq!(scope_for_attribute_domain(AttrDomain::Point), GeometryScope::Vertex);
        assert_eq!(scope_for_attribute_domain(AttrDomain::Face), GeometryScope::Uniform);
        assert_eq!(scope_for_attribute_domain(AttrDomain::Corner), GeometryScope::FaceVarying);
        assert_eq!(scope_for_attribute_domain(AttrDomain::Edge), GeometryScope::Unknown);
    }
    #[test]
    fn corner_reversal_and_single() {
        let mut provider = Fake::default();
        let mut maps = AttributeParamMaps::default();
        let attr = AttributeIter {
            name: "uv".into(),
            domain: AttrDomain::Corner,
            data_type: "float2".into(),
            values: AbcAttributeValues::Float2(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]),
            is_single: false,
        };
        create_geom_param_for_attribute(&mut provider, "/Cube", &mut maps, &attr, 0, &[(0, 3)], "Cube", 2);
        assert_eq!(provider.empty, 2);
        assert_eq!(
            provider.samples[0].1,
            AbcAttributeValues::Float2(vec![[1.0, 1.0], [1.0, 0.0], [0.0, 0.0]])
        );
        let single = AttributeIter {
            name: "rough".into(),
            domain: AttrDomain::Point,
            data_type: "float".into(),
            values: AbcAttributeValues::Float(vec![0.5]),
            is_single: true,
        };
        create_geom_param_for_attribute(&mut provider, "/Cube", &mut maps, &single, 0, &[], "Cube", 0);
        assert_eq!(provider.samples[1].2, GeometryScope::Constant);
    }
    #[test]
    fn rejected_attributes_warn() {
        let mut provider = Fake::default();
        provider.headers.insert("P".into(), "float3".into());
        let mut maps = AttributeParamMaps::default();
        let reserved = AttributeIter {
            name: "P".into(),
            domain: AttrDomain::Point,
            data_type: "float3".into(),
            values: AbcAttributeValues::Float3(vec![[0.0; 3]]),
            is_single: false,
        };
        create_geom_param_for_attribute(&mut provider, "/Cube", &mut maps, &reserved, 0, &[], "Cube", 0);
        assert_eq!(provider.warnings.len(), 1);
        assert!(provider.samples.is_empty());
        let edge = AttributeIter { domain: AttrDomain::Edge, ..reserved.clone() };
        create_geom_param_for_attribute(&mut provider, "/Cube", &mut maps, &edge, 0, &[], "Cube", 0);
        assert_eq!(provider.warnings.len(), 2);
    }
    #[test]
    fn conversions() {
        assert_eq!(convert_float3(&[[1.0, 2.0, 3.0]]), AbcAttributeValues::Float3(vec![[1.0, 3.0, -2.0]]));
        assert_eq!(
            convert_byte_color(&[[255, 0, 128, 255]]),
            AbcAttributeValues::Color(vec![[1.0, 0.0, 128.0 / 255.0, 1.0]])
        );
        assert_eq!(
            convert_quaternion(&[[1.0, 0.0, 1.0, 0.0]]),
            AbcAttributeValues::Quat(vec![[1.0, 0.0, 0.0, -1.0]])
        );
    }
}
