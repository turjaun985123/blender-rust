// Attribute accessor for point clouds.
//
// A point cloud has a single domain (its points) and two built-in
// attributes: `position` (float3, not deletable, always array storage) and
// `radius` (float). Writing either tags the corresponding cached data
// dirty. This file implements that accessor over a small owned attribute
// storage; the generic virtual-array machinery of the full attribute
// system is reduced to typed vectors / single values.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pointcloud_attributes.cc";
pub const ORIGINAL_LINES: u32 = 229;
pub const STATUS: &str = "written-partial: generic GVArray/GList attribute storage, validators and implicit sharing are reduced to typed owned arrays and single values; rename uses the same builtin/array-storage rules without the shared rename helper";

/// Attribute domains (`AttrDomain`, BKE_attribute_enums.hh).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrDomain {
    Point = 0,
    Edge = 1,
    Face = 2,
    Corner = 3,
    Curve = 4,
    Instance = 5,
    Layer = 6,
}

/// Attribute element types (`AttrType`, BKE_attribute_enums.hh).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum AttrType {
    Bool = 0,
    Int8 = 1,
    Int16_2d = 2,
    Int32 = 3,
    Int32_2d = 4,
    Float = 5,
    Float2 = 6,
    Float3 = 7,
    Float4x4 = 8,
    ColorByte = 9,
    ColorFloat = 10,
    Quaternion = 11,
    String = 12,
    Float4 = 13,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrStorageType {
    Array = 0,
    Single = 1,
}

/// One attribute value, used for defaults and single-value storage.
#[derive(Debug, Clone, PartialEq)]
pub enum AttrValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Float4([f32; 4]),
    String(String),
}

impl AttrValue {
    pub fn default_for(attr_type: AttrType) -> Self {
        match attr_type {
            AttrType::Bool => AttrValue::Bool(false),
            AttrType::Float => AttrValue::Float(0.0),
            AttrType::Float2 => AttrValue::Float2([0.0; 2]),
            AttrType::Float3 => AttrValue::Float3([0.0; 3]),
            AttrType::Float4 | AttrType::Quaternion | AttrType::ColorFloat => {
                AttrValue::Float4([0.0; 4])
            }
            AttrType::String => AttrValue::String(String::new()),
            _ => AttrValue::Int(0),
        }
    }

    pub fn attr_type(&self) -> AttrType {
        match self {
            AttrValue::Bool(_) => AttrType::Bool,
            AttrValue::Int(_) => AttrType::Int32,
            AttrValue::Float(_) => AttrType::Float,
            AttrValue::Float2(_) => AttrType::Float2,
            AttrValue::Float3(_) => AttrType::Float3,
            AttrValue::Float4(_) => AttrType::Float4,
            AttrValue::String(_) => AttrType::String,
        }
    }
}

/// Stored attribute data: a full array, or one value for every point.
#[derive(Debug, Clone, PartialEq)]
pub enum AttrData {
    Array(Vec<AttrValue>),
    Single(AttrValue),
}

impl AttrData {
    pub fn storage_type(&self) -> AttrStorageType {
        match self {
            AttrData::Array(_) => AttrStorageType::Array,
            AttrData::Single(_) => AttrStorageType::Single,
        }
    }

    pub fn get(&self, index: usize) -> Option<&AttrValue> {
        match self {
            AttrData::Array(values) => values.get(index),
            AttrData::Single(value) => Some(value),
        }
    }

    /// Materialise as an array of `size` elements (single values repeat).
    pub fn to_array(&self, size: usize, attr_type: AttrType) -> Vec<AttrValue> {
        match self {
            AttrData::Array(values) => {
                let mut out = values.clone();
                out.resize(size, AttrValue::default_for(attr_type));
                out
            }
            AttrData::Single(value) => vec![value.clone(); size],
        }
    }

    pub fn resize(&mut self, size: usize, attr_type: AttrType) {
        if let AttrData::Array(values) = self {
            values.resize(size, AttrValue::default_for(attr_type));
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub data: AttrData,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttributeMetaData {
    pub domain: AttrDomain,
    pub data_type: AttrType,
}

#[derive(Debug, Clone, Copy)]
pub struct AttrBuiltinInfo {
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub deletable: bool,
}

pub fn builtin_attribute(name: &str) -> Option<AttrBuiltinInfo> {
    match name {
        "position" => Some(AttrBuiltinInfo {
            domain: AttrDomain::Point,
            data_type: AttrType::Float3,
            deletable: false,
        }),
        "radius" => Some(AttrBuiltinInfo {
            domain: AttrDomain::Point,
            data_type: AttrType::Float,
            deletable: true,
        }),
        _ => None,
    }
}

/// Attributes that must use array storage even for a single value.
pub fn array_storage_required(name: &str) -> bool {
    name == "position"
}

/// How a new attribute's data is initialised (`AttributeInit` variants).
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeInit {
    /// Default-constructed; caller fills every element. Does not tag dirty.
    Construct,
    /// Every element gets this value.
    Value(AttrValue),
    /// Every element gets the type's default value.
    DefaultValue,
    /// Copy from an existing array of values.
    VArray(Vec<AttrValue>),
    /// Share an existing array (owned here; sharing is a later concern).
    Shared(Vec<AttrValue>),
}

impl AttributeInit {
    fn is_construct(&self) -> bool {
        matches!(self, AttributeInit::Construct)
    }

    fn into_data(self, name: &str, data_type: AttrType, size: usize) -> AttrData {
        match self {
            AttributeInit::Construct | AttributeInit::DefaultValue => {
                AttrData::Array(vec![AttrValue::default_for(data_type); size])
            }
            AttributeInit::Value(value) => {
                if array_storage_required(name) {
                    AttrData::Array(vec![value; size])
                } else {
                    AttrData::Single(value)
                }
            }
            AttributeInit::VArray(values) | AttributeInit::Shared(values) => {
                let mut values = values;
                values.resize(size, AttrValue::default_for(data_type));
                AttrData::Array(values)
            }
        }
    }
}

/// Minimal point cloud owner: point count, attribute storage and the dirty
/// tags the changed-callbacks set.
#[derive(Debug, Clone, Default)]
pub struct PointCloud {
    pub totpoint: usize,
    pub attributes: Vec<Attribute>,
    pub positions_dirty: bool,
    pub radii_dirty: bool,
}

impl PointCloud {
    pub fn new(totpoint: usize) -> Self {
        Self {
            totpoint,
            ..Self::default()
        }
    }

    pub fn tag_positions_changed(&mut self) {
        self.positions_dirty = true;
    }
    pub fn tag_radii_changed(&mut self) {
        self.radii_dirty = true;
    }

    fn tag_changed(&mut self, name: &str) {
        match name {
            "position" => self.tag_positions_changed(),
            "radius" => self.tag_radii_changed(),
            _ => {}
        }
    }

    fn lookup(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }
    fn lookup_mut(&mut self, name: &str) -> Option<&mut Attribute> {
        self.attributes.iter_mut().find(|a| a.name == name)
    }
}

/// The accessor function table, as methods. Upstream builds a struct of
/// function pointers; the behaviour is identical.
pub struct PointCloudAccessor;

impl PointCloudAccessor {
    pub fn domain_supported(domain: AttrDomain) -> bool {
        domain == AttrDomain::Point
    }

    pub fn domain_size(owner: &PointCloud, domain: AttrDomain) -> usize {
        if domain == AttrDomain::Point {
            owner.totpoint
        } else {
            0
        }
    }

    pub fn builtin_domain_and_type(name: &str) -> Option<AttributeMetaData> {
        builtin_attribute(name).map(|info| AttributeMetaData {
            domain: info.domain,
            data_type: info.data_type,
        })
    }

    pub fn builtin_default(name: &str) -> Option<AttrValue> {
        builtin_attribute(name).map(|info| AttrValue::default_for(info.data_type))
    }

    pub fn lookup_meta_data(owner: &PointCloud, name: &str) -> Option<AttributeMetaData> {
        owner.lookup(name).map(|attr| AttributeMetaData {
            domain: attr.domain,
            data_type: attr.data_type,
        })
    }

    /// Read access: the attribute plus the domain size it spans.
    pub fn lookup<'a>(owner: &'a PointCloud, name: &str) -> Option<(&'a Attribute, usize)> {
        owner.lookup(name).map(|attr| (attr, owner.totpoint))
    }

    /// Domain adaptation only succeeds point -> point.
    pub fn adapt_domain<'a>(
        data: &'a AttrData,
        from: AttrDomain,
        to: AttrDomain,
    ) -> Option<&'a AttrData> {
        if from == to && from == AttrDomain::Point {
            Some(data)
        } else {
            None
        }
    }

    /// Iterate attributes; the callback returns false to stop early.
    pub fn foreach_attribute<F: FnMut(&AttributeIter) -> bool>(owner: &PointCloud, mut f: F) {
        for attr in &owner.attributes {
            let iter = AttributeIter {
                name: &attr.name,
                domain: attr.domain,
                data_type: attr.data_type,
                is_builtin: builtin_attribute(&attr.name).is_some(),
                storage_type: attr.data.storage_type(),
                data: &attr.data,
                domain_size: owner.totpoint,
            };
            if !f(&iter) {
                break;
            }
        }
    }

    /// Validators exist only for built-ins upstream; none of the point cloud
    /// built-ins define one, so this reports presence of a built-in entry.
    pub fn lookup_validator(name: &str) -> bool {
        builtin_attribute(name).is_some()
    }

    /// Mutable access through a closure; finishing the write tags built-ins
    /// dirty, mirroring the writer's finish callback.
    pub fn lookup_for_write<F: FnOnce(&mut AttrData)>(
        owner: &mut PointCloud,
        name: &str,
        f: F,
    ) -> bool {
        let Some(attr) = owner.lookup_mut(name) else {
            return false;
        };
        f(&mut attr.data);
        owner.tag_changed(name);
        true
    }

    pub fn remove(owner: &mut PointCloud, name: &str) -> bool {
        if let Some(info) = builtin_attribute(name) {
            if !info.deletable {
                return false;
            }
        }
        let Some(index) = owner.attributes.iter().position(|a| a.name == name) else {
            return false;
        };
        owner.attributes.remove(index);
        owner.tag_changed(name);
        true
    }

    pub fn add(
        owner: &mut PointCloud,
        name: &str,
        domain: AttrDomain,
        data_type: AttrType,
        init: AttributeInit,
    ) -> bool {
        if let Some(info) = builtin_attribute(name) {
            if info.domain != domain || info.data_type != data_type {
                return false;
            }
        }
        if owner.lookup(name).is_some() {
            return false;
        }
        let tag = !init.is_construct();
        let data = init.into_data(name, data_type, owner.totpoint);
        owner.attributes.push(Attribute {
            name: name.to_owned(),
            domain,
            data_type,
            data,
        });
        if tag {
            owner.tag_changed(name);
        }
        true
    }

    /// Replace an attribute's data in place.
    pub fn assign_data(owner: &mut PointCloud, name: &str, init: AttributeInit) -> bool {
        let totpoint = owner.totpoint;
        let Some(attr) = owner.lookup_mut(name) else {
            return false;
        };
        let tag = !init.is_construct();
        attr.data = init.into_data(name, attr.data_type, totpoint);
        if tag {
            owner.tag_changed(name);
        }
        true
    }

    /// Rename attributes per `name_map`. Built-ins cannot be renamed away,
    /// existing targets are kept unless `overwrite`, and attributes that
    /// require array storage are materialised. Returns the names that were
    /// actually renamed (old names), as upstream returns renamed sources.
    pub fn rename(
        owner: &mut PointCloud,
        name_map: &HashMap<String, String>,
        overwrite: bool,
    ) -> HashSet<String> {
        let mut renamed = HashSet::new();
        for (old, new) in name_map {
            if old == new || builtin_attribute(old).is_some() {
                continue;
            }
            if builtin_attribute(new).is_some() {
                continue;
            }
            let Some(index) = owner.attributes.iter().position(|a| &a.name == old) else {
                continue;
            };
            if let Some(existing) = owner.attributes.iter().position(|a| &a.name == new) {
                if !overwrite {
                    continue;
                }
                owner.attributes.remove(existing);
            }
            let index = owner
                .attributes
                .iter()
                .position(|a| &a.name == old)
                .unwrap_or(index.min(owner.attributes.len().saturating_sub(1)));
            if array_storage_required(new) {
                let attr = &mut owner.attributes[index];
                attr.data = AttrData::Array(attr.data.to_array(owner.totpoint, attr.data_type));
            }
            owner.attributes[index].name = new.clone();
            renamed.insert(old.clone());
        }
        renamed
    }
}

pub struct AttributeIter<'a> {
    pub name: &'a str,
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub is_builtin: bool,
    pub storage_type: AttrStorageType,
    pub data: &'a AttrData,
    pub domain_size: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloud() -> PointCloud {
        let mut pc = PointCloud::new(3);
        assert!(PointCloudAccessor::add(
            &mut pc,
            "position",
            AttrDomain::Point,
            AttrType::Float3,
            AttributeInit::Construct
        ));
        pc
    }

    #[test]
    fn builtin_rules() {
        let mut pc = cloud();
        assert!(!pc.positions_dirty); // Construct init does not tag.
        assert!(!PointCloudAccessor::remove(&mut pc, "position"));
        // Wrong type for a built-in is rejected.
        assert!(!PointCloudAccessor::add(
            &mut pc,
            "radius",
            AttrDomain::Point,
            AttrType::Int32,
            AttributeInit::DefaultValue
        ));
        assert!(PointCloudAccessor::add(
            &mut pc,
            "radius",
            AttrDomain::Point,
            AttrType::Float,
            AttributeInit::Value(AttrValue::Float(0.5))
        ));
        assert!(pc.radii_dirty);
        assert!(PointCloudAccessor::remove(&mut pc, "radius"));
    }

    #[test]
    fn duplicate_and_domain_checks() {
        let mut pc = cloud();
        assert!(!PointCloudAccessor::add(
            &mut pc,
            "position",
            AttrDomain::Point,
            AttrType::Float3,
            AttributeInit::Construct
        ));
        assert!(PointCloudAccessor::domain_supported(AttrDomain::Point));
        assert!(!PointCloudAccessor::domain_supported(AttrDomain::Face));
        assert_eq!(PointCloudAccessor::domain_size(&pc, AttrDomain::Face), 0);
        assert_eq!(PointCloudAccessor::domain_size(&pc, AttrDomain::Point), 3);
    }

    #[test]
    fn single_value_and_array_storage() {
        let mut pc = cloud();
        PointCloudAccessor::add(
            &mut pc,
            "id",
            AttrDomain::Point,
            AttrType::Int32,
            AttributeInit::Value(AttrValue::Int(7)),
        );
        let (attr, size) = PointCloudAccessor::lookup(&pc, "id").unwrap();
        assert_eq!(size, 3);
        assert_eq!(attr.data.storage_type(), AttrStorageType::Single);
        assert_eq!(attr.data.get(2), Some(&AttrValue::Int(7)));
        // Position always materialises to an array.
        let (pos, _) = PointCloudAccessor::lookup(&pc, "position").unwrap();
        assert_eq!(pos.data.storage_type(), AttrStorageType::Array);
    }

    #[test]
    fn write_tags_and_foreach_stops() {
        let mut pc = cloud();
        pc.positions_dirty = false;
        assert!(PointCloudAccessor::lookup_for_write(&mut pc, "position", |data| {
            if let AttrData::Array(values) = data {
                values[0] = AttrValue::Float3([1.0, 2.0, 3.0]);
            }
        }));
        assert!(pc.positions_dirty);
        let mut seen = 0;
        PointCloudAccessor::foreach_attribute(&pc, |iter| {
            seen += 1;
            assert!(iter.is_builtin);
            false
        });
        assert_eq!(seen, 1);
    }

    #[test]
    fn rename_rules() {
        let mut pc = cloud();
        PointCloudAccessor::add(
            &mut pc,
            "custom",
            AttrDomain::Point,
            AttrType::Float,
            AttributeInit::DefaultValue,
        );
        let map = HashMap::from([
            ("custom".to_string(), "renamed".to_string()),
            ("position".to_string(), "pos".to_string()),
        ]);
        let renamed = PointCloudAccessor::rename(&mut pc, &map, false);
        assert_eq!(renamed, HashSet::from(["custom".to_string()]));
        assert!(PointCloudAccessor::lookup(&pc, "renamed").is_some());
        assert!(PointCloudAccessor::lookup(&pc, "position").is_some());
    }
}
