//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_attribute.hh` (commit 7d892b4e).
//! Attribute accessor: lookup, readers/writers, domain adaptation.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_attribute.hh";
pub const ORIGINAL_LINES: u32 = 1111;
pub const STATUS: &str = "written-partial: accessor owns an attribute list instead of vtable over Mesh/PointCloud/Curves/GreasePencil; domain adaptation averages by index mapping, fields/validators reduced to type checks";

use std::collections::{HashMap, HashSet};
/// Attribute domain (duplicated).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrDomain { Point = 0, Edge = 1, Face = 2, Corner = 3, Curve = 4, Instance = 5, Layer = 6 }
/// Attribute type (duplicated).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum AttrType {
    Bool = 0, Int8 = 1, Int16_2d = 2, Int32 = 3, Int32_2d = 4,
    Float = 5, Float2 = 6, Float3 = 7, Float4x4 = 8,
    ColorByte = 9, ColorFloat = 10, Quaternion = 11, String = 12, Float4 = 13,
}
/// Runtime type descriptor (duplicated minimal form).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CppType { pub name: &'static str, pub size: usize, pub attr_type: Option<AttrType> }
pub fn attribute_type_to_cpp_type(attr_type: AttrType) -> CppType {
    let (name, size) = match attr_type {
        AttrType::Bool => ("bool", 1), AttrType::Int8 => ("int8_t", 1),
        AttrType::Int16_2d => ("short2", 4), AttrType::Int32 => ("int", 4),
        AttrType::Int32_2d => ("int2", 8), AttrType::Float => ("float", 4),
        AttrType::Float2 => ("float2", 8), AttrType::Float3 => ("float3", 12),
        AttrType::Float4 => ("float4", 16), AttrType::Float4x4 => ("float4x4", 64),
        AttrType::ColorByte => ("ColorGeometry4b", 4),
        AttrType::ColorFloat => ("ColorGeometry4f", 16),
        AttrType::Quaternion => ("Quaternion", 16), AttrType::String => ("std::string", 32),
    };
    CppType { name, size, attr_type: Some(attr_type) }
}
pub fn cpp_type_to_attribute_type(cpp_type: &CppType) -> Option<AttrType> {
    cpp_type.attr_type
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttributeMetaData {
    pub domain: AttrDomain,
    pub data_type: AttrType,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttributeDomainAndType {
    pub domain: AttrDomain,
    pub data_type: AttrType,
}
/// One attribute value (typed payload).
#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue {
    Bool(bool), Int8(i8), Int16_2d([i16; 2]), Int32(i32), Int32_2d([i32; 2]),
    Float(f32), Float2([f32; 2]), Float3([f32; 3]), Float4([f32; 4]),
    Float4x4([[f32; 4]; 4]), ColorByte([u8; 4]), ColorFloat([f32; 4]),
    Quaternion([f32; 4]), String(String),
}
impl AttrValue {
    pub fn attr_type(&self) -> AttrType {
        match self {
            Self::Bool(_) => AttrType::Bool, Self::Int8(_) => AttrType::Int8,
            Self::Int16_2d(_) => AttrType::Int16_2d, Self::Int32(_) => AttrType::Int32,
            Self::Int32_2d(_) => AttrType::Int32_2d, Self::Float(_) => AttrType::Float,
            Self::Float2(_) => AttrType::Float2, Self::Float3(_) => AttrType::Float3,
            Self::Float4(_) => AttrType::Float4, Self::Float4x4(_) => AttrType::Float4x4,
            Self::ColorByte(_) => AttrType::ColorByte, Self::ColorFloat(_) => AttrType::ColorFloat,
            Self::Quaternion(_) => AttrType::Quaternion, Self::String(_) => AttrType::String,
        }
    }
    pub fn default_for(attr_type: AttrType) -> Self {
        match attr_type {
            AttrType::Bool => Self::Bool(false), AttrType::Int8 => Self::Int8(0),
            AttrType::Int16_2d => Self::Int16_2d([0; 2]), AttrType::Int32 => Self::Int32(0),
            AttrType::Int32_2d => Self::Int32_2d([0; 2]), AttrType::Float => Self::Float(0.0),
            AttrType::Float2 => Self::Float2([0.0; 2]), AttrType::Float3 => Self::Float3([0.0; 3]),
            AttrType::Float4 => Self::Float4([0.0; 4]),
            AttrType::Float4x4 => Self::Float4x4([[0.0; 4]; 4]),
            AttrType::ColorByte => Self::ColorByte([0, 0, 0, 255]),
            AttrType::ColorFloat => Self::ColorFloat([0.0, 0.0, 0.0, 1.0]),
            AttrType::Quaternion => Self::Quaternion([1.0, 0.0, 0.0, 0.0]),
            AttrType::String => Self::String(String::new()),
        }
    }
    pub fn as_f32(&self) -> f32 {
        match self {
            Self::Float(v) => *v, Self::Int32(v) => *v as f32,
            Self::Int8(v) => *v as f32, Self::Bool(v) => if *v { 1.0 } else { 0.0 },
            _ => 0.0,
        }
    }
}
/// How a new attribute is initialized.
#[derive(Clone, Debug, PartialEq)]
pub enum AttributeInit {
    /// Default-construct each element.
    Construct,
    /// Fill with a value.
    Value(AttrValue),
    /// Fill with the type default.
    DefaultValue,
    /// Copy from a virtual array.
    VArray(Vec<AttrValue>),
    /// Share existing data (copied in this reduction).
    Shared(Vec<AttrValue>),
}
impl AttributeInit {
    pub fn materialize(&self, attr_type: AttrType, size: usize) -> Vec<AttrValue> {
        match self {
            Self::Construct | Self::DefaultValue => {
                vec![AttrValue::default_for(attr_type); size]
            }
            Self::Value(value) => vec![value.clone(); size],
            Self::VArray(values) | Self::Shared(values) => {
                let mut out = values.clone();
                out.resize(size, AttrValue::default_for(attr_type));
                out
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct StoredAttribute {
    pub name: String,
    pub domain: AttrDomain,
    pub values: Vec<AttrValue>,
    pub is_builtin: bool,
}
impl StoredAttribute {
    pub fn data_type(&self) -> Option<AttrType> {
        self.values.first().map(|v| v.attr_type())
    }
}
/// Read access to one attribute.
#[derive(Clone, Debug, PartialEq)]
pub struct GAttributeReader {
    pub values: Vec<AttrValue>,
    pub domain: AttrDomain,
    pub data_type: AttrType,
}
impl GAttributeReader {
    pub fn len(&self) -> usize { self.values.len() }
    pub fn is_empty(&self) -> bool { self.values.is_empty() }
    pub fn get(&self, index: usize) -> Option<&AttrValue> { self.values.get(index) }
}
/// Typed reader.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeReader<T> {
    pub values: Vec<T>,
    pub domain: AttrDomain,
}
/// Write access; `finish` tags the owner modified.
#[derive(Debug)]
pub struct GAttributeWriter {
    pub values: Vec<AttrValue>,
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub tag_modified: bool,
}
impl GAttributeWriter {
    pub fn finish(&mut self) { self.tag_modified = true; }
}
#[derive(Debug)]
pub struct GSpanAttributeWriter {
    pub writer: GAttributeWriter,
}
impl GSpanAttributeWriter {
    pub fn span_mut(&mut self) -> &mut [AttrValue] { &mut self.writer.values }
    pub fn finish(&mut self) { self.writer.finish(); }
}
/// Validates fields against an attribute's domain/type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttributeValidator {
    pub domain: AttrDomain,
    pub data_type: AttrType,
}
impl AttributeValidator {
    pub fn validate(&self, domain: AttrDomain, data_type: AttrType) -> bool {
        self.domain == domain && self.data_type == data_type
    }
}
/// Iteration item passed to foreach_attribute.
#[derive(Clone, Debug)]
pub struct AttributeIter {
    pub name: String,
    pub meta_data: AttributeMetaData,
    reader: Option<GAttributeReader>,
    stopped: std::cell::Cell<bool>,
}
impl AttributeIter {
    pub fn stop(&self) { self.stopped.set(true); }
    pub fn is_stopped(&self) -> bool { self.stopped.get() }
    pub fn get(&self) -> Option<&GAttributeReader> { self.reader.as_ref() }
    pub fn get_domain_type(
        &self, domain: Option<AttrDomain>, data_type: Option<AttrType>,
    ) -> Option<&GAttributeReader> {
        if domain.map(|d| d != self.meta_data.domain).unwrap_or(false) { return None; }
        if data_type.map(|t| t != self.meta_data.data_type).unwrap_or(false) { return None; }
        self.reader.as_ref()
    }
}
/// Geometry owning attributes (accessor target, reduced).
#[derive(Clone, Debug, Default)]
pub struct AttributeOwnerData {
    pub attributes: Vec<StoredAttribute>,
    pub domain_sizes: [i32; 7],
    pub supported_domains: [bool; 7],
    pub modified: bool,
}
impl AttributeOwnerData {
    pub fn new(domain_sizes: [i32; 7]) -> Self {
        Self { attributes: Vec::new(), domain_sizes,
            supported_domains: [true; 7], modified: false }
    }
    fn find(&self, name: &str) -> Option<&StoredAttribute> {
        self.attributes.iter().find(|a| a.name == name)
    }
    fn find_mut(&mut self, name: &str) -> Option<&mut StoredAttribute> {
        self.attributes.iter_mut().find(|a| a.name == name)
    }
}
/// Read-only attribute accessor.
#[derive(Clone, Copy, Debug)]
pub struct AttributeAccessor<'a> {
    owner: &'a AttributeOwnerData,
}
impl<'a> AttributeAccessor<'a> {
    pub fn new(owner: &'a AttributeOwnerData) -> Self { Self { owner } }
    pub fn contains(&self, name: &str) -> bool { self.owner.find(name).is_some() }
    pub fn lookup_meta_data(&self, name: &str) -> Option<AttributeMetaData> {
        self.owner.find(name).and_then(|attr| attr.data_type().map(|data_type| {
            AttributeMetaData { domain: attr.domain, data_type }
        }))
    }
    pub fn domain_supported(&self, domain: AttrDomain) -> bool {
        self.owner.supported_domains[domain as usize]
    }
    pub fn domain_size(&self, domain: AttrDomain) -> i32 {
        self.owner.domain_sizes[domain as usize]
    }
    pub fn is_builtin(&self, name: &str) -> bool {
        self.owner.find(name).map(|attr| attr.is_builtin).unwrap_or(false)
            || matches!(name, "position" | "id" | "radius")
    }
    pub fn get_builtin_domain_and_type(&self, name: &str) -> Option<AttributeDomainAndType> {
        match name {
            "position" => Some(AttributeDomainAndType {
                domain: AttrDomain::Point, data_type: AttrType::Float3 }),
            "id" => Some(AttributeDomainAndType {
                domain: AttrDomain::Point, data_type: AttrType::Int32 }),
            "radius" => Some(AttributeDomainAndType {
                domain: AttrDomain::Point, data_type: AttrType::Float }),
            _ => self.lookup_meta_data(name).map(|meta| AttributeDomainAndType {
                domain: meta.domain, data_type: meta.data_type }),
        }
    }
    pub fn get_builtin_default(&self, name: &str) -> Option<AttrValue> {
        self.get_builtin_domain_and_type(name)
            .map(|info| AttrValue::default_for(info.data_type))
    }
    pub fn lookup(&self, name: &str) -> Option<GAttributeReader> {
        self.owner.find(name).and_then(|attr| attr.data_type().map(|data_type| {
            GAttributeReader { values: attr.values.clone(), domain: attr.domain, data_type }
        }))
    }
    pub fn lookup_domain(&self, name: &str, domain: AttrDomain) -> Option<GAttributeReader> {
        self.lookup(name).filter(|reader| reader.domain == domain)
    }
    pub fn lookup_type(&self, name: &str, data_type: AttrType) -> Option<GAttributeReader> {
        self.lookup(name).filter(|reader| reader.data_type == data_type)
    }
    pub fn lookup_or_default(
        &self, name: &str, domain: AttrDomain, data_type: AttrType,
    ) -> GAttributeReader {
        self.lookup(name).unwrap_or_else(|| GAttributeReader {
            values: vec![AttrValue::default_for(data_type);
                self.domain_size(domain).max(0) as usize],
            domain, data_type,
        })
    }
    pub fn lookup_validator(&self, name: &str) -> Option<AttributeValidator> {
        self.lookup_meta_data(name).map(|meta| AttributeValidator {
            domain: meta.domain, data_type: meta.data_type,
        })
    }
    /// Adapt values from one domain to another. Index mapping gives,
    /// per target element, source indices to average (float values).
    pub fn adapt_domain(
        &self, values: &[AttrValue], _src_domain: AttrDomain, dst_domain: AttrDomain,
        index_map: &[Vec<usize>],
    ) -> Vec<AttrValue> {
        let dst_size = self.domain_size(dst_domain).max(0) as usize;
        (0..dst_size).map(|i| {
            match index_map.get(i) {
                Some(indices) if !indices.is_empty() => {
                    let sum: f32 = indices.iter()
                        .filter_map(|&src| values.get(src)).map(|v| v.as_f32()).sum();
                    AttrValue::Float(sum / indices.len() as f32)
                }
                _ => values.first().map(|v| AttrValue::default_for(v.attr_type()))
                    .unwrap_or(AttrValue::Float(0.0)),
            }
        }).collect()
    }
    pub fn foreach_attribute(&self, mut func: impl FnMut(&AttributeIter)) {
        for attr in &self.owner.attributes {
            let Some(data_type) = attr.data_type() else { continue };
            let iter = AttributeIter {
                name: attr.name.clone(),
                meta_data: AttributeMetaData { domain: attr.domain, data_type },
                reader: Some(GAttributeReader {
                    values: attr.values.clone(), domain: attr.domain, data_type,
                }),
                stopped: std::cell::Cell::new(false),
            };
            func(&iter);
            if iter.is_stopped() { return; }
        }
    }
    pub fn all_names(&self) -> HashSet<String> {
        self.owner.attributes.iter().map(|a| a.name.clone()).collect()
    }
    pub fn has_anonymous(&self) -> bool {
        self.owner.attributes.iter().any(|a| a.name.starts_with(".a_"))
    }
}
/// Mutable attribute accessor.
#[derive(Debug)]
pub struct MutableAttributeAccessor<'a> {
    owner: &'a mut AttributeOwnerData,
}
impl<'a> MutableAttributeAccessor<'a> {
    pub fn new(owner: &'a mut AttributeOwnerData) -> Self { Self { owner } }
    pub fn as_accessor(&self) -> AttributeAccessor<'_> {
        AttributeAccessor::new(self.owner)
    }
    pub fn lookup_for_write(&mut self, name: &str) -> Option<GAttributeWriter> {
        self.owner.find(name).and_then(|attr| attr.data_type().map(|data_type| {
            GAttributeWriter {
                values: attr.values.clone(), domain: attr.domain, data_type,
                tag_modified: false,
            }
        }))
    }
    pub fn lookup_for_write_span(&mut self, name: &str) -> Option<GSpanAttributeWriter> {
        self.lookup_for_write(name).map(|writer| GSpanAttributeWriter { writer })
    }
    /// Write back a writer's values into the owner.
    pub fn commit_writer(&mut self, name: &str, writer: GAttributeWriter) -> bool {
        match self.owner.find_mut(name) {
            Some(attr) => {
                attr.values = writer.values;
                self.owner.modified = true;
                true
            }
            None => false,
        }
    }
    pub fn rename(&mut self, old_name: &str, new_name: &str, overwrite: bool) -> bool {
        if self.owner.find(new_name).is_some() {
            if !overwrite { return false; }
            self.remove(new_name);
        }
        match self.owner.find_mut(old_name) {
            Some(attr) => { attr.name = new_name.to_owned(); true }
            None => false,
        }
    }
    /// Rename many; returns the names that were renamed.
    pub fn rename_map(
        &mut self, map: &HashMap<String, String>, overwrite: bool,
    ) -> HashSet<String> {
        let mut renamed = HashSet::new();
        for (old, new) in map {
            if self.rename(old, new, overwrite) {
                renamed.insert(old.clone());
            }
        }
        renamed
    }
    pub fn add(
        &mut self, name: &str, domain: AttrDomain, data_type: AttrType,
        initializer: &AttributeInit,
    ) -> bool {
        if self.owner.find(name).is_some() { return false; }
        let size = self.owner.domain_sizes[domain as usize].max(0) as usize;
        self.owner.attributes.push(StoredAttribute {
            name: name.to_owned(), domain,
            values: initializer.materialize(data_type, size),
            is_builtin: false,
        });
        self.owner.modified = true;
        true
    }
    pub fn add_override(
        &mut self, name: &str, domain: AttrDomain, data_type: AttrType,
        initializer: &AttributeInit,
    ) -> bool {
        self.remove(name);
        self.add(name, domain, data_type, initializer)
    }
    pub fn assign_data(&mut self, name: &str, initializer: &AttributeInit) -> bool {
        let Some(attr) = self.owner.find_mut(name) else { return false };
        let Some(data_type) = attr.data_type() else { return false };
        let size = attr.values.len();
        attr.values = initializer.materialize(data_type, size);
        self.owner.modified = true;
        true
    }
    pub fn lookup_or_add_for_write(
        &mut self, name: &str, domain: AttrDomain, data_type: AttrType,
        initializer: &AttributeInit,
    ) -> Option<GAttributeWriter> {
        if self.owner.find(name).is_none() {
            self.add(name, domain, data_type, initializer);
        }
        self.lookup_for_write(name)
    }
    pub fn lookup_or_add_for_write_span(
        &mut self, name: &str, domain: AttrDomain, data_type: AttrType,
        initializer: &AttributeInit,
    ) -> Option<GSpanAttributeWriter> {
        self.lookup_or_add_for_write(name, domain, data_type, initializer)
            .map(|writer| GSpanAttributeWriter { writer })
    }
    /// Ensure an attribute exists with the given domain/type for
    /// writing, recreating it when they differ.
    pub fn ensure_for_write(
        &mut self, name: &str, domain: AttrDomain, data_type: AttrType,
        initializer: &AttributeInit,
    ) -> Option<GAttributeWriter> {
        let matches = self.owner.find(name).map(|attr| {
            attr.domain == domain && attr.data_type() == Some(data_type)
        }).unwrap_or(false);
        if !matches {
            self.remove(name);
            self.add(name, domain, data_type, initializer);
        }
        self.lookup_for_write(name)
    }
    pub fn ensure_for_write_only(
        &mut self, name: &str, domain: AttrDomain, data_type: AttrType,
    ) -> Option<GAttributeWriter> {
        self.ensure_for_write(name, domain, data_type, &AttributeInit::DefaultValue)
    }
    pub fn ensure_for_write_span(
        &mut self, name: &str, domain: AttrDomain, data_type: AttrType,
        initializer: &AttributeInit,
    ) -> Option<GSpanAttributeWriter> {
        self.ensure_for_write(name, domain, data_type, initializer)
            .map(|writer| GSpanAttributeWriter { writer })
    }
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.owner.attributes.len();
        self.owner.attributes.retain(|a| a.name != name);
        let removed = self.owner.attributes.len() != before;
        if removed { self.owner.modified = true; }
        removed
    }
    pub fn remove_anonymous(&mut self) {
        self.owner.attributes.retain(|a| !a.name.starts_with(".a_"));
        self.owner.modified = true;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accessor_flow() {
        let mut owner = AttributeOwnerData::new([4, 0, 0, 0, 0, 0, 0]);
        {
            let mut accessor = MutableAttributeAccessor::new(&mut owner);
            assert!(accessor.add("density", AttrDomain::Point, AttrType::Float,
                &AttributeInit::Value(AttrValue::Float(0.5))));
            assert!(!accessor.add("density", AttrDomain::Point, AttrType::Float,
                &AttributeInit::DefaultValue));
            let mut writer = accessor.lookup_or_add_for_write_span(
                ".a_hash", AttrDomain::Point, AttrType::Float,
                &AttributeInit::DefaultValue).unwrap();
            writer.span_mut()[0] = AttrValue::Float(9.0);
            writer.finish();
            let values = writer.writer.values.clone();
            assert!(accessor.commit_writer(".a_hash", GAttributeWriter {
                values, domain: AttrDomain::Point, data_type: AttrType::Float,
                tag_modified: true,
            }));
            assert!(accessor.as_accessor().has_anonymous());
            accessor.remove_anonymous();
        }
        let accessor = AttributeAccessor::new(&owner);
        assert!(accessor.contains("density"));
        assert_eq!(accessor.domain_size(AttrDomain::Point), 4);
        let reader = accessor.lookup("density").unwrap();
        assert_eq!(reader.values[0], AttrValue::Float(0.5));
        assert!(accessor.is_builtin("position"));
        assert_eq!(accessor.all_names().len(), 1);
        let mut names = Vec::new();
        accessor.foreach_attribute(|iter| names.push(iter.name.clone()));
        assert_eq!(names, vec!["density"]);
    }
}
