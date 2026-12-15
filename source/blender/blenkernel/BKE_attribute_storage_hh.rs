// Rust port of upstream Blender file `source/blender/blenkernel/BKE_attribute_storage.hh` (commit 7d892b4e).
// Attribute storage: named typed attributes on domains.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_attribute_storage.hh";
pub const ORIGINAL_LINES: u32 = 320;
pub const STATUS: &str = "written-partial: GList/CPPType reduced to a typed value enum with Array/Single storage; blend IO is a name/type/domain placeholder, color-space iteration covers color attributes by name";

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
impl AttrType {
    pub fn element_size(self) -> usize {
        match self {
            Self::Bool | Self::Int8 => 1, Self::Int16_2d | Self::ColorByte => 4,
            Self::Int32 | Self::Float => 4, Self::Int32_2d | Self::Float2 => 8,
            Self::Float3 => 12, Self::Float4 | Self::ColorFloat | Self::Quaternion => 16,
            Self::Float4x4 => 64, Self::String => 32,
        }
    }
    pub fn is_color(self) -> bool { matches!(self, Self::ColorByte | Self::ColorFloat) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrStorageType { Array, Single }
/// One attribute value (typed payload of the generic list).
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
}
/// Generic list data: per-element array or a single value.
#[derive(Clone, Debug, PartialEq)]
pub enum GList {
    Array(Vec<AttrValue>),
    Single(AttrValue),
}
impl GList {
    pub fn storage_type(&self) -> AttrStorageType {
        match self { Self::Array(_) => AttrStorageType::Array, Self::Single(_) => AttrStorageType::Single }
    }
    pub fn attr_type(&self) -> Option<AttrType> {
        match self {
            Self::Array(values) => values.first().map(|v| v.attr_type()),
            Self::Single(value) => Some(value.attr_type()),
        }
    }
    pub fn len(&self) -> usize {
        match self { Self::Array(values) => values.len(), Self::Single(_) => 1 }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn get(&self, index: usize) -> Option<&AttrValue> {
        match self {
            Self::Array(values) => values.get(index),
            Self::Single(value) => Some(value),
        }
    }
    pub fn resize(&mut self, new_size: usize) {
        if let Self::Array(values) = self {
            let default = values.first().map(|v| AttrValue::default_for(v.attr_type()));
            values.resize(new_size, default.unwrap_or(AttrValue::Float(0.0)));
        }
    }
}
/// One named attribute on a domain.
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    name: String,
    domain: AttrDomain,
    data: GList,
}
impl Attribute {
    pub fn new(name: impl Into<String>, domain: AttrDomain, data: GList) -> Self {
        Self { name: name.into(), domain, data }
    }
    /// Default-filled array data for a domain size.
    pub fn default_array_data(attr_type: AttrType, domain_size: i64) -> GList {
        GList::Array(vec![AttrValue::default_for(attr_type); domain_size.max(0) as usize])
    }
    pub fn name(&self) -> &str { &self.name }
    pub fn domain(&self) -> AttrDomain { self.domain }
    pub fn data_type(&self) -> Option<AttrType> { self.data.attr_type() }
    pub fn storage_type(&self) -> AttrStorageType { self.data.storage_type() }
    pub fn data(&self) -> &GList { &self.data }
    pub fn data_mut(&mut self) -> &mut GList { &mut self.data }
    /// Replace data; type must match (asserted upstream).
    pub fn assign_data(&mut self, data: GList) {
        assert_eq!(data.attr_type(), self.data.attr_type());
        self.data = data;
    }
}
/// Runtime side data of the storage.
#[derive(Clone, Debug, Default)]
pub struct AttributeStorageRuntime {
    pub attributes: Vec<Attribute>,
    pub name_to_index: HashMap<String, usize>,
}
/// All attributes of one geometry.
#[derive(Clone, Debug, Default)]
pub struct AttributeStorage {
    pub runtime: Box<AttributeStorageRuntime>,
}
/// Data computed while preparing a blend write
/// (upstream nested `AttributeStorage::BlendWriteData`).
#[derive(Clone, Debug, Default)]
pub struct BlendWriteData {
    pub prepared_names: Vec<String>,
    pub use_5_0_compatibility: bool,
}
impl AttributeStorage {
    pub fn new() -> Self { Self::default() }
    fn rebuild_index(&mut self) {
        self.runtime.name_to_index = self.runtime.attributes.iter().enumerate()
            .map(|(i, a)| (a.name.clone(), i)).collect();
    }
    pub fn count(&self) -> i32 { self.runtime.attributes.len() as i32 }
    pub fn at_index(&self, index: i32) -> &Attribute { &self.runtime.attributes[index as usize] }
    pub fn at_index_mut(&mut self, index: i32) -> &mut Attribute {
        &mut self.runtime.attributes[index as usize]
    }
    pub fn index_of(&self, name: &str) -> i32 {
        self.runtime.name_to_index.get(name).map(|&i| i as i32).unwrap_or(-1)
    }
    pub fn lookup(&self, name: &str) -> Option<&Attribute> {
        self.runtime.name_to_index.get(name).map(|&i| &self.runtime.attributes[i])
    }
    pub fn lookup_mut(&mut self, name: &str) -> Option<&mut Attribute> {
        let i = *self.runtime.name_to_index.get(name)?;
        Some(&mut self.runtime.attributes[i])
    }
    pub fn remove(&mut self, name: &str) -> bool {
        let Some(&i) = self.runtime.name_to_index.get(name) else { return false };
        self.runtime.attributes.remove(i);
        self.rebuild_index();
        true
    }
    pub fn remove_many(&mut self, names: &HashSet<&str>) -> bool {
        let before = self.runtime.attributes.len();
        self.runtime.attributes.retain(|a| !names.contains(a.name.as_str()));
        self.rebuild_index();
        self.runtime.attributes.len() != before
    }
    /// Add an attribute; name must be unique. Returns its index.
    pub fn add(&mut self, name: impl Into<String>, domain: AttrDomain, data: GList) -> usize {
        let name = name.into();
        assert!(!self.runtime.name_to_index.contains_key(&name), "duplicate attribute {name}");
        self.runtime.attributes.push(Attribute::new(name.clone(), domain, data));
        let i = self.runtime.attributes.len() - 1;
        self.runtime.name_to_index.insert(name, i);
        i
    }
    pub fn unique_name_calc(&self, name: &str) -> String {
        if self.lookup(name).is_none() { return name.to_owned(); }
        for i in 1..1000 {
            let candidate = format!("{name}.{i:03}");
            if self.lookup(&candidate).is_none() { return candidate; }
        }
        format!("{name}.999")
    }
    pub fn rename(&mut self, old_name: &str, new_name: impl Into<String>) {
        let new_name = new_name.into();
        if let Some(&i) = self.runtime.name_to_index.get(old_name) {
            self.runtime.attributes[i].name = new_name;
            self.rebuild_index();
        }
    }
    pub fn rename_many(&mut self, renames: &HashMap<String, String>) {
        for attr in &mut self.runtime.attributes {
            if let Some(new_name) = renames.get(&attr.name) {
                attr.name = new_name.clone();
            }
        }
        self.rebuild_index();
    }
    /// Resize all array attributes on `domain` to `new_size`.
    pub fn resize(&mut self, domain: AttrDomain, new_size: i64) {
        for attr in &mut self.runtime.attributes {
            if attr.domain == domain {
                attr.data.resize(new_size.max(0) as usize);
            }
        }
    }
    /// Placeholder blend write: names/domains/types, one per line.
    pub fn blend_write(&self, write_data: &BlendWriteData) -> Vec<u8> {
        self.runtime.attributes.iter()
            .filter(|a| write_data.prepared_names.is_empty()
                || write_data.prepared_names.iter().any(|n| n == &a.name))
            .map(|a| format!("{}\t{}\t{}", a.name, a.domain as i8,
                a.data_type().map(|t| t as i16).unwrap_or(-1)))
            .collect::<Vec<_>>().join("\n").into_bytes()
    }
    pub fn blend_read(&mut self, data: &[u8], get_domain_size: impl Fn(AttrDomain) -> i64) {
        self.runtime.attributes.clear();
        for line in String::from_utf8_lossy(data).lines() {
            let mut parts = line.split('\t');
            let (Some(name), Some(domain), Some(ty)) = (parts.next(), parts.next(), parts.next())
            else { continue };
            let domain = match domain.parse::<i8>() {
                Ok(0) => AttrDomain::Point, Ok(1) => AttrDomain::Edge,
                Ok(2) => AttrDomain::Face, Ok(3) => AttrDomain::Corner,
                Ok(4) => AttrDomain::Curve, Ok(5) => AttrDomain::Instance,
                _ => AttrDomain::Layer,
            };
            let attr_type = ty.parse::<i16>().ok().and_then(attr_type_from_i16)
                .unwrap_or(AttrType::Float);
            let data = Attribute::default_array_data(attr_type, get_domain_size(domain));
            self.add(name.to_owned(), domain, data);
        }
    }
    /// Visit color attributes (working-space conversion upstream).
    pub fn foreach_working_space_color(&mut self, mut func: impl FnMut(&mut Attribute)) {
        for attr in &mut self.runtime.attributes {
            if attr.data_type().map(|t| t.is_color()).unwrap_or(false) {
                func(attr);
            }
        }
    }
    pub fn count_memory(&self) -> usize {
        self.runtime.attributes.iter().map(|a| {
            a.name.len() + a.data.len() * a.data_type().map(|t| t.element_size()).unwrap_or(0)
        }).sum()
    }
    pub fn iter(&self) -> impl Iterator<Item = &Attribute> {
        self.runtime.attributes.iter()
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Attribute> {
        self.runtime.attributes.iter_mut()
    }
}
pub fn attr_type_from_i16(v: i16) -> Option<AttrType> {
    use AttrType::*;
    Some(match v { 0 => Bool, 1 => Int8, 2 => Int16_2d, 3 => Int32, 4 => Int32_2d,
        5 => Float, 6 => Float2, 7 => Float3, 8 => Float4x4, 9 => ColorByte,
        10 => ColorFloat, 11 => Quaternion, 12 => String, 13 => Float4, _ => return None })
}
/// CPPType to AttrType (duplicated mapping).
pub fn cpp_type_to_attribute_type(name: &str) -> Option<AttrType> {
    Some(match name {
        "bool" => AttrType::Bool, "int8_t" => AttrType::Int8, "int" => AttrType::Int32,
        "float" => AttrType::Float, "float2" => AttrType::Float2, "float3" => AttrType::Float3,
        "float4" => AttrType::Float4, "ColorGeometry4b" => AttrType::ColorByte,
        "ColorGeometry4f" => AttrType::ColorFloat, "Quaternion" => AttrType::Quaternion,
        "std::string" => AttrType::String, _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storage_operations() {
        let mut storage = AttributeStorage::new();
        storage.add("position", AttrDomain::Point,
            Attribute::default_array_data(AttrType::Float3, 4));
        storage.add("id", AttrDomain::Point, GList::Single(AttrValue::Int32(7)));
        assert_eq!(storage.count(), 2);
        assert_eq!(storage.index_of("id"), 1);
        assert_eq!(storage.lookup("id").unwrap().storage_type(), AttrStorageType::Single);
        assert_eq!(storage.unique_name_calc("position"), "position.001");
        storage.resize(AttrDomain::Point, 6);
        assert_eq!(storage.lookup("position").unwrap().data().len(), 6);
        storage.rename("id", "index");
        assert!(storage.lookup("index").is_some());
        assert!(storage.remove("index"));
        assert_eq!(storage.count(), 1);
        let bytes = storage.blend_write(&BlendWriteData::default());
        let mut back = AttributeStorage::new();
        back.blend_read(&bytes, |_| 4);
        assert_eq!(back.lookup("position").unwrap().data().len(), 4);
    }
}
