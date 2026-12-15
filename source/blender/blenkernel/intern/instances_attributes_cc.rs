//! Attribute accessor for `Instances`: built-in attributes, change tags and
//! the add/remove/rename/assign rules for the instance domain.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/instances_attributes.cc";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written-partial: generic attribute storage (GVArray/GList, validators, rename_attributes) represented by a typed local store; domain/type rules and change-tag behaviour implemented";

/// Values verified against BKE_attribute_enums.hh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

#[derive(Clone, Debug, PartialEq)]
pub enum AttrData {
    Bool(Vec<bool>),
    Int32(Vec<i32>),
    Float(Vec<f32>),
    Float3(Vec<[f32; 3]>),
    Float4x4(Vec<[[f32; 4]; 4]>),
    /// Opaque storage for the remaining types, kept at domain size.
    Opaque { ty: AttrType, len: usize },
}

impl AttrData {
    pub fn ty(&self) -> AttrType {
        match self {
            AttrData::Bool(_) => AttrType::Bool,
            AttrData::Int32(_) => AttrType::Int32,
            AttrData::Float(_) => AttrType::Float,
            AttrData::Float3(_) => AttrType::Float3,
            AttrData::Float4x4(_) => AttrType::Float4x4,
            AttrData::Opaque { ty, .. } => *ty,
        }
    }
    pub fn len(&self) -> usize {
        match self {
            AttrData::Bool(v) => v.len(),
            AttrData::Int32(v) => v.len(),
            AttrData::Float(v) => v.len(),
            AttrData::Float3(v) => v.len(),
            AttrData::Float4x4(v) => v.len(),
            AttrData::Opaque { len, .. } => *len,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn resized(&self, size: usize) -> AttrData {
        fn fit<T: Clone + Default>(v: &[T], size: usize) -> Vec<T> {
            let mut out = v.to_vec();
            out.resize(size, T::default());
            out
        }
        match self {
            AttrData::Bool(v) => AttrData::Bool(fit(v, size)),
            AttrData::Int32(v) => AttrData::Int32(fit(v, size)),
            AttrData::Float(v) => AttrData::Float(fit(v, size)),
            AttrData::Float3(v) => AttrData::Float3(fit(v, size)),
            AttrData::Float4x4(v) => {
                let mut out = v.clone();
                out.resize(size, identity4());
                AttrData::Float4x4(out)
            }
            AttrData::Opaque { ty, .. } => AttrData::Opaque { ty: *ty, len: size },
        }
    }
}

pub fn identity4() -> [[f32; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub domain: AttrDomain,
    pub data: AttrData,
    /// True when storage must be a plain array (built-in transform/index).
    pub array_storage: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttrBuiltinInfo {
    pub domain: AttrDomain,
    pub ty: AttrType,
    pub deletable: bool,
}

pub fn builtin_attributes() -> HashMap<&'static str, AttrBuiltinInfo> {
    let mut map = HashMap::new();
    map.insert(
        "instance_transform",
        AttrBuiltinInfo { domain: AttrDomain::Instance, ty: AttrType::Float4x4, deletable: false },
    );
    map.insert(
        ".reference_index",
        AttrBuiltinInfo { domain: AttrDomain::Instance, ty: AttrType::Int32, deletable: false },
    );
    map
}

pub fn array_storage_required() -> HashSet<&'static str> {
    ["instance_transform", ".reference_index"].into_iter().collect()
}

/// Which cache tag a changed attribute invalidates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangedTag {
    ReferenceIndex,
    Ids,
}

pub fn changed_tags() -> HashMap<&'static str, ChangedTag> {
    let mut map = HashMap::new();
    map.insert(".reference_index", ChangedTag::ReferenceIndex);
    map.insert("id", ChangedTag::Ids);
    map
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeInitKind {
    Construct,
    DefaultValue,
    MoveArray,
}

/// Instances attribute owner: storage plus invalidation counters standing
/// in for the upstream cache tags.
#[derive(Clone, Debug, Default)]
pub struct InstancesAttributes {
    pub instances_num: usize,
    pub storage: Vec<Attribute>,
    pub reference_handles_tag: u64,
    pub ids_tag: u64,
}

impl InstancesAttributes {
    pub fn new(instances_num: usize) -> Self {
        Self { instances_num, ..Self::default() }
    }

    fn tag_changed(&mut self, name: &str) {
        match changed_tags().get(name) {
            Some(ChangedTag::ReferenceIndex) => self.reference_handles_tag += 1,
            Some(ChangedTag::Ids) => self.ids_tag += 1,
            None => {}
        }
    }

    pub fn domain_supported(&self, domain: AttrDomain) -> bool {
        domain == AttrDomain::Instance
    }
    pub fn domain_size(&self, domain: AttrDomain) -> usize {
        if domain == AttrDomain::Instance { self.instances_num } else { 0 }
    }
    pub fn builtin_domain_and_type(&self, name: &str) -> Option<(AttrDomain, AttrType)> {
        builtin_attributes().get(name).map(|info| (info.domain, info.ty))
    }
    pub fn lookup(&self, name: &str) -> Option<&Attribute> {
        self.storage.iter().find(|a| a.name == name)
    }
    pub fn lookup_meta_data(&self, name: &str) -> Option<(AttrDomain, AttrType)> {
        self.lookup(name).map(|a| (a.domain, a.data.ty()))
    }
    /// Domain adaptation only succeeds within the instance domain.
    pub fn adapt_domain(&self, from: AttrDomain, to: AttrDomain) -> bool {
        from == to && from == AttrDomain::Instance
    }

    pub fn add(
        &mut self,
        name: &str,
        domain: AttrDomain,
        ty: AttrType,
        init: AttributeInitKind,
        data: Option<AttrData>,
    ) -> bool {
        if let Some(info) = builtin_attributes().get(name) {
            if info.domain != domain || info.ty != ty {
                return false;
            }
        }
        if self.lookup(name).is_some() {
            return false;
        }
        let data = match data {
            Some(d) => d.resized(self.instances_num),
            None => AttrData::Opaque { ty, len: self.instances_num },
        };
        self.storage.push(Attribute {
            name: name.to_string(),
            domain,
            data,
            array_storage: array_storage_required().contains(name),
        });
        if init != AttributeInitKind::Construct {
            self.tag_changed(name);
        }
        true
    }

    pub fn remove(&mut self, name: &str) -> bool {
        if let Some(info) = builtin_attributes().get(name) {
            if !info.deletable {
                return false;
            }
        }
        let before = self.storage.len();
        self.storage.retain(|a| a.name != name);
        let removed = self.storage.len() != before;
        if removed {
            self.tag_changed(name);
        }
        removed
    }

    pub fn assign_data(&mut self, name: &str, init: AttributeInitKind, data: AttrData) -> bool {
        let size = self.instances_num;
        let Some(attr) = self.storage.iter_mut().find(|a| a.name == name) else {
            return false;
        };
        attr.data = data.resized(size);
        if init != AttributeInitKind::Construct {
            self.tag_changed(name);
        }
        true
    }

    /// Rename attributes per `name_map`; built-ins keep their identity
    /// unless `overwrite` allows replacing an existing target. Returns the
    /// set of names actually renamed from.
    pub fn rename(&mut self, name_map: &HashMap<String, String>, overwrite: bool) -> HashSet<String> {
        let builtins = builtin_attributes();
        let mut renamed = HashSet::new();
        for (old, new) in name_map {
            if old == new || builtins.contains_key(old.as_str()) {
                continue;
            }
            if self.lookup(old).is_none() {
                continue;
            }
            if self.lookup(new).is_some() {
                if !overwrite || builtins.contains_key(new.as_str()) {
                    continue;
                }
                self.storage.retain(|a| &a.name != new);
            }
            if let Some(attr) = self.storage.iter_mut().find(|a| &a.name == old) {
                attr.name = new.clone();
                attr.array_storage = array_storage_required().contains(new.as_str());
                renamed.insert(old.clone());
            }
        }
        renamed
    }

    pub fn resize(&mut self, size: usize) {
        self.instances_num = size;
        for attr in &mut self.storage {
            attr.data = attr.data.resized(size);
        }
    }

    pub fn foreach_attribute<F: FnMut(&Attribute, bool)>(&self, mut f: F) {
        let builtins = builtin_attributes();
        for attr in &self.storage {
            f(attr, builtins.contains_key(attr.name.as_str()));
        }
    }
}

/// The accessor-function table, as a value mirroring the upstream struct of
/// function pointers.
pub struct InstanceAttributeAccessorFunctions {
    pub builtins: HashMap<&'static str, AttrBuiltinInfo>,
    pub changed: HashMap<&'static str, ChangedTag>,
    pub array_required: HashSet<&'static str>,
}

pub fn instance_attribute_accessor_functions() -> InstanceAttributeAccessorFunctions {
    InstanceAttributeAccessorFunctions {
        builtins: builtin_attributes(),
        changed: changed_tags(),
        array_required: array_storage_required(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_are_instance_domain_and_undeletable() {
        let mut attrs = InstancesAttributes::new(3);
        assert!(attrs.domain_supported(AttrDomain::Instance));
        assert!(!attrs.domain_supported(AttrDomain::Point));
        assert_eq!(attrs.domain_size(AttrDomain::Instance), 3);
        assert_eq!(
            attrs.builtin_domain_and_type("instance_transform"),
            Some((AttrDomain::Instance, AttrType::Float4x4))
        );
        assert!(attrs.add(
            ".reference_index",
            AttrDomain::Instance,
            AttrType::Int32,
            AttributeInitKind::Construct,
            Some(AttrData::Int32(vec![0, 1, 0])),
        ));
        assert!(!attrs.remove(".reference_index"));
        // Wrong type for a built-in is rejected; duplicates too.
        assert!(!attrs.add("instance_transform", AttrDomain::Instance, AttrType::Float, AttributeInitKind::Construct, None));
        assert!(!attrs.add(".reference_index", AttrDomain::Instance, AttrType::Int32, AttributeInitKind::Construct, None));
    }

    #[test]
    fn change_tags_fire_except_on_construct() {
        let mut attrs = InstancesAttributes::new(2);
        attrs.add("id", AttrDomain::Instance, AttrType::Int32, AttributeInitKind::Construct, None);
        assert_eq!(attrs.ids_tag, 0);
        assert!(attrs.assign_data("id", AttributeInitKind::MoveArray, AttrData::Int32(vec![5, 6])));
        assert_eq!(attrs.ids_tag, 1);
        assert!(attrs.remove("id"));
        assert_eq!(attrs.ids_tag, 2);
        assert!(!attrs.assign_data("id", AttributeInitKind::MoveArray, AttrData::Int32(vec![])));
    }

    #[test]
    fn rename_and_resize() {
        let mut attrs = InstancesAttributes::new(2);
        attrs.add("foo", AttrDomain::Instance, AttrType::Float, AttributeInitKind::Construct, Some(AttrData::Float(vec![1.0])));
        // Data is padded to domain size on add.
        assert_eq!(attrs.lookup("foo").unwrap().data.len(), 2);
        let map: HashMap<String, String> = [("foo".into(), "bar".into())].into_iter().collect();
        assert_eq!(attrs.rename(&map, false).len(), 1);
        assert!(attrs.lookup("bar").is_some());
        attrs.resize(5);
        assert_eq!(attrs.lookup("bar").unwrap().data.len(), 5);
        assert!(attrs.adapt_domain(AttrDomain::Instance, AttrDomain::Instance));
        assert!(!attrs.adapt_domain(AttrDomain::Point, AttrDomain::Instance));
    }
}
