//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_writer_attribute.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_writer_attribute.h";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: Alembic TypedGeomParams behind AttributeParamProvider trait; param-map bookkeeping and exported type set preserved";

use std::collections::BTreeMap;

/// Alembic geometry scope for an attribute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryScope {
    Constant,
    Uniform,
    Varying,
    Vertex,
    FaceVarying,
}

/// Attribute value types exported as Alembic geom params, in upstream
/// enumeration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExportedAttributeType {
    Bool,
    Int8,
    Short2,
    Int32,
    Int2,
    Float,
    Float2,
    Float3,
    Color,
    ByteColor,
    Quat,
    Float4x4,
    String,
}
pub const EXPORTED_TYPES: [ExportedAttributeType; 13] = [
    ExportedAttributeType::Bool,
    ExportedAttributeType::Int8,
    ExportedAttributeType::Short2,
    ExportedAttributeType::Int32,
    ExportedAttributeType::Int2,
    ExportedAttributeType::Float,
    ExportedAttributeType::Float2,
    ExportedAttributeType::Float3,
    ExportedAttributeType::Color,
    ExportedAttributeType::ByteColor,
    ExportedAttributeType::Quat,
    ExportedAttributeType::Float4x4,
    ExportedAttributeType::String,
];

/// Handle to a created geom param (stand-in `TypedGeomParam`).
#[derive(Clone, Debug, Default)]
pub struct GeomParamHandle {
    pub path: String,
    pub scope: Option<GeometryScope>,
    pub samples_written: usize,
    pub valid: bool,
}

/// External Alembic surface: geom-param creation and empty-sample writes.
pub trait AttributeParamProvider {
    fn create_geom_param(
        &mut self,
        compound: &str,
        name: &str,
        ty: ExportedAttributeType,
        scope: GeometryScope,
    ) -> GeomParamHandle;
    fn write_empty_sample(&mut self, param_path: &str);
}

/// Per-type maps from attribute name to geom param, kept across frames so
/// animated attributes reuse the same param (the Alembic API cannot
/// retrieve a typed param from a compound after creation).
#[derive(Clone, Debug, Default)]
pub struct AttributeParamMaps {
    pub bool_params: BTreeMap<String, GeomParamHandle>,
    pub int8_params: BTreeMap<String, GeomParamHandle>,
    pub short2_params: BTreeMap<String, GeomParamHandle>,
    pub int32_params: BTreeMap<String, GeomParamHandle>,
    pub int2_params: BTreeMap<String, GeomParamHandle>,
    pub float_params: BTreeMap<String, GeomParamHandle>,
    pub float2_params: BTreeMap<String, GeomParamHandle>,
    pub float3_params: BTreeMap<String, GeomParamHandle>,
    pub color_params: BTreeMap<String, GeomParamHandle>,
    pub byte_color_params: BTreeMap<String, GeomParamHandle>,
    pub quat_params: BTreeMap<String, GeomParamHandle>,
    pub float4x4_params: BTreeMap<String, GeomParamHandle>,
    pub string_params: BTreeMap<String, GeomParamHandle>,
}

impl AttributeParamMaps {
    fn map_for(&mut self, ty: ExportedAttributeType) -> &mut BTreeMap<String, GeomParamHandle> {
        match ty {
            ExportedAttributeType::Bool => &mut self.bool_params,
            ExportedAttributeType::Int8 => &mut self.int8_params,
            ExportedAttributeType::Short2 => &mut self.short2_params,
            ExportedAttributeType::Int32 => &mut self.int32_params,
            ExportedAttributeType::Int2 => &mut self.int2_params,
            ExportedAttributeType::Float => &mut self.float_params,
            ExportedAttributeType::Float2 => &mut self.float2_params,
            ExportedAttributeType::Float3 => &mut self.float3_params,
            ExportedAttributeType::Color => &mut self.color_params,
            ExportedAttributeType::ByteColor => &mut self.byte_color_params,
            ExportedAttributeType::Quat => &mut self.quat_params,
            ExportedAttributeType::Float4x4 => &mut self.float4x4_params,
            ExportedAttributeType::String => &mut self.string_params,
        }
    }

    /// Return the existing param for `name`, creating it on first use.
    pub fn ensure_param<P: AttributeParamProvider>(
        &mut self,
        provider: &mut P,
        compound: &str,
        name: &str,
        ty: ExportedAttributeType,
        scope: GeometryScope,
    ) -> GeomParamHandle {
        if let Some(existing) = self.map_for(ty).get(name) {
            if existing.valid {
                return existing.clone();
            }
        }
        let handle = provider.create_geom_param(compound, name, ty, scope);
        self.map_for(ty).insert(name.to_string(), handle.clone());
        handle
    }

    pub fn record_sample(&mut self, ty: ExportedAttributeType, name: &str) {
        if let Some(handle) = self.map_for(ty).get_mut(name) {
            handle.samples_written += 1;
        }
    }

    /// Write empty samples so every param's sample count matches the
    /// geometry sample count.
    pub fn write_empty_samples<P: AttributeParamProvider>(&mut self, provider: &mut P, num_geom_samples: usize) {
        for ty in EXPORTED_TYPES {
            let paths: Vec<String> = self
                .map_for(ty)
                .values_mut()
                .filter_map(|handle| {
                    if handle.valid && handle.samples_written < num_geom_samples {
                        let missing = num_geom_samples - handle.samples_written;
                        handle.samples_written = num_geom_samples;
                        Some((handle.path.clone(), missing))
                    } else {
                        None
                    }
                })
                .flat_map(|(path, missing)| std::iter::repeat(path).take(missing))
                .collect();
            for path in paths {
                provider.write_empty_sample(&path);
            }
        }
    }
}

/// Stand-in attribute iterator entry.
#[derive(Clone, Debug)]
pub struct AttributeIter {
    pub name: String,
    pub ty: ExportedAttributeType,
    pub domain: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeProvider {
        created: u32,
        empty: u32,
    }
    impl AttributeParamProvider for FakeProvider {
        fn create_geom_param(
            &mut self,
            compound: &str,
            name: &str,
            _ty: ExportedAttributeType,
            scope: GeometryScope,
        ) -> GeomParamHandle {
            self.created += 1;
            GeomParamHandle {
                path: format!("{compound}/{name}"),
                scope: Some(scope),
                samples_written: 0,
                valid: true,
            }
        }
        fn write_empty_sample(&mut self, _path: &str) {
            self.empty += 1;
        }
    }
    #[test]
    fn ensure_param_reuses_and_fills_empty() {
        let mut maps = AttributeParamMaps::default();
        let mut provider = FakeProvider::default();
        let a = maps.ensure_param(&mut provider, "/Cube", "uv", ExportedAttributeType::Float2, GeometryScope::FaceVarying);
        let b = maps.ensure_param(&mut provider, "/Cube", "uv", ExportedAttributeType::Float2, GeometryScope::FaceVarying);
        assert_eq!(a.path, b.path);
        assert_eq!(provider.created, 1);
        maps.record_sample(ExportedAttributeType::Float2, "uv");
        maps.write_empty_samples(&mut provider, 3);
        assert_eq!(provider.empty, 2);
    }
    #[test]
    fn exported_type_count() {
        assert_eq!(EXPORTED_TYPES.len(), 13);
    }
}
