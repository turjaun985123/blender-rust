//! Rust port of upstream Blender `source/blender/blenkernel/intern/grease_pencil_attributes.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//!
//! The attribute accessor function table for a Grease Pencil data-block.
//! Only the layer domain is supported; the builtin-attribute table, the
//! changed-tag table and the array-storage-required set are all empty
//! upstream, and they are empty here too (the tables are fields so the
//! generic logic stays testable, but [`get_attribute_accessor_functions`]
//! returns them empty exactly like the original). Attribute values are an
//! owned typed enum instead of the generic `GList`/`GVArray` machinery.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/grease_pencil_attributes.cc";
pub const ORIGINAL_LINES: u32 = 210;
pub const STATUS: &str = "written";

/// `bke::AttrDomain` (subset relevant across geometry types).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
    Curve,
    Instance,
    Layer,
}

/// `bke::AttrType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrType {
    Bool,
    Int8,
    Int32,
    Int32_2d,
    Float,
    Float2,
    Float3,
    Float4x4,
    ColorByte,
    ColorFloat,
    String,
    Quaternion,
}

/// One attribute element value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i32),
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Color([f32; 4]),
    Str(String),
}

impl Value {
    pub fn default_for(data_type: AttrType) -> Self {
        match data_type {
            AttrType::Bool => Value::Bool(false),
            AttrType::Int8 | AttrType::Int32 | AttrType::Int32_2d => Value::Int(0),
            AttrType::Float => Value::Float(0.0),
            AttrType::Float2 => Value::Float2([0.0; 2]),
            AttrType::Float3 | AttrType::Quaternion => Value::Float3([0.0; 3]),
            AttrType::Float4x4 | AttrType::ColorByte | AttrType::ColorFloat => {
                Value::Color([0.0; 4])
            }
            AttrType::String => Value::Str(String::new()),
        }
    }
    pub fn matches(&self, data_type: AttrType) -> bool {
        matches!(
            (self, data_type),
            (Value::Bool(_), AttrType::Bool)
                | (Value::Int(_), AttrType::Int8)
                | (Value::Int(_), AttrType::Int32)
                | (Value::Int(_), AttrType::Int32_2d)
                | (Value::Float(_), AttrType::Float)
                | (Value::Float2(_), AttrType::Float2)
                | (Value::Float3(_), AttrType::Float3)
                | (Value::Float3(_), AttrType::Quaternion)
                | (Value::Color(_), AttrType::ColorByte)
                | (Value::Color(_), AttrType::ColorFloat)
                | (Value::Color(_), AttrType::Float4x4)
                | (Value::Str(_), AttrType::String)
        )
    }
}

/// How an attribute's data is stored (`AttributeStorageType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageType {
    Single,
    Array,
}

/// One stored attribute.
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub values: Vec<Value>,
    pub storage_type: StorageType,
}

impl Attribute {
    /// Value at an index, broadcasting single storage.
    pub fn get(&self, index: usize) -> Option<&Value> {
        match self.storage_type {
            StorageType::Single => self.values.first(),
            StorageType::Array => self.values.get(index),
        }
    }
    pub fn ensure_array_storage(&mut self, domain_size: usize) {
        if self.storage_type == StorageType::Array {
            self.values.resize(domain_size, Value::default_for(self.data_type));
            return;
        }
        let value = self
            .values
            .first()
            .cloned()
            .unwrap_or_else(|| Value::default_for(self.data_type));
        self.values = vec![value; domain_size];
        self.storage_type = StorageType::Array;
    }
}

/// `AttributeStorage`: ordered attributes keyed by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeStorage {
    pub attributes: Vec<Attribute>,
}

impl AttributeStorage {
    pub fn lookup(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }
    pub fn lookup_mut(&mut self, name: &str) -> Option<&mut Attribute> {
        self.attributes.iter_mut().find(|a| a.name == name)
    }
    pub fn add(&mut self, attribute: Attribute) {
        self.attributes.push(attribute);
    }
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.attributes.len();
        self.attributes.retain(|a| a.name != name);
        self.attributes.len() != before
    }
    pub fn count(&self) -> usize {
        self.attributes.len()
    }
}

/// The owner: a Grease Pencil with a layer count and attribute storage.
/// `changed_notifications` records invocations of changed-tag callbacks
/// (none are registered upstream, so it stays empty in practice).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencil {
    pub layer_count: usize,
    pub attribute_storage: AttributeStorage,
    pub changed_notifications: Vec<String>,
}

impl GreasePencil {
    pub fn new(layer_count: usize) -> Self {
        Self {
            layer_count,
            ..Self::default()
        }
    }
}

/// `AttributeInit`.
#[derive(Clone, Debug, PartialEq)]
pub enum AttributeInit {
    Construct,
    Value(Value),
    Array(Vec<Value>),
}

impl AttributeInit {
    pub fn is_construct(&self) -> bool {
        matches!(self, AttributeInit::Construct)
    }
    /// `attribute_init_to_list`.
    fn to_attribute(
        &self,
        name: &str,
        domain: AttrDomain,
        data_type: AttrType,
        domain_size: usize,
        array_required: bool,
    ) -> Attribute {
        match self {
            AttributeInit::Construct => Attribute {
                name: name.to_string(),
                domain,
                data_type,
                values: if array_required {
                    vec![Value::default_for(data_type); domain_size]
                } else {
                    vec![Value::default_for(data_type)]
                },
                storage_type: if array_required {
                    StorageType::Array
                } else {
                    StorageType::Single
                },
            },
            AttributeInit::Value(value) => Attribute {
                name: name.to_string(),
                domain,
                data_type,
                values: if array_required {
                    vec![value.clone(); domain_size]
                } else {
                    vec![value.clone()]
                },
                storage_type: if array_required {
                    StorageType::Array
                } else {
                    StorageType::Single
                },
            },
            AttributeInit::Array(values) => {
                let mut values = values.clone();
                values.resize(domain_size, Value::default_for(data_type));
                Attribute {
                    name: name.to_string(),
                    domain,
                    data_type,
                    values,
                    storage_type: StorageType::Array,
                }
            }
        }
    }
}

/// `AttrBuiltinInfo`.
#[derive(Clone, Debug, PartialEq)]
pub struct AttrBuiltinInfo {
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub deletable: bool,
    pub default_value: Option<Value>,
    pub has_validator: bool,
}

/// `AttributeMetaData`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttributeMetaData {
    pub domain: AttrDomain,
    pub data_type: AttrType,
}

/// Read view returned by `lookup` (`GAttributeReader`).
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeReader {
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub domain_size: usize,
    pub values: Vec<Value>,
    pub storage_type: StorageType,
}

impl AttributeReader {
    pub fn get(&self, index: usize) -> Option<&Value> {
        match self.storage_type {
            StorageType::Single => self.values.first(),
            StorageType::Array => self.values.get(index),
        }
    }
    pub fn materialize(&self) -> Vec<Value> {
        (0..self.domain_size)
            .map(|i| {
                self.get(i)
                    .cloned()
                    .unwrap_or_else(|| Value::default_for(self.data_type))
            })
            .collect()
    }
}

/// Write view returned by `lookup_for_write` (`GAttributeWriter`); commit
/// through [`AttributeAccessorFunctions::finish_write`].
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeWriter {
    pub name: String,
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub domain_size: usize,
    pub values: Vec<Value>,
}

/// Iterator item passed to `foreach_attribute` callbacks.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeIter {
    pub name: String,
    pub domain: AttrDomain,
    pub data_type: AttrType,
    pub is_builtin: bool,
    pub storage_type: StorageType,
    stopped: bool,
    reader: AttributeReader,
}

impl AttributeIter {
    pub fn get(&self) -> &AttributeReader {
        &self.reader
    }
    pub fn stop(&mut self) {
        self.stopped = true;
    }
    pub fn is_stopped(&self) -> bool {
        self.stopped
    }
}

/// The three static tables of the original file. All empty upstream.
#[derive(Clone, Debug, Default)]
pub struct AccessorTables {
    /// `changed_tags()`.
    pub changed_tags: HashSet<String>,
    /// `builtin_attributes()`.
    pub builtin_attributes: HashMap<String, AttrBuiltinInfo>,
    /// `array_storage_required()`.
    pub array_storage_required: HashSet<String>,
}

/// `AttributeAccessorFunctions` for Grease Pencil.
#[derive(Clone, Debug, Default)]
pub struct AttributeAccessorFunctions {
    pub tables: AccessorTables,
}

/// `get_domain_size`.
fn get_domain_size(grease_pencil: &GreasePencil, domain: AttrDomain) -> usize {
    if domain == AttrDomain::Layer {
        grease_pencil.layer_count
    } else {
        0
    }
}

fn attribute_to_reader(attribute: &Attribute, domain_size: usize) -> AttributeReader {
    AttributeReader {
        domain: AttrDomain::Layer,
        data_type: attribute.data_type,
        domain_size,
        values: attribute.values.clone(),
        storage_type: attribute.storage_type,
    }
}

impl AttributeAccessorFunctions {
    pub fn domain_supported(&self, domain: AttrDomain) -> bool {
        domain == AttrDomain::Layer
    }

    pub fn domain_size(&self, grease_pencil: &GreasePencil, domain: AttrDomain) -> usize {
        get_domain_size(grease_pencil, domain)
    }

    /// Upstream always returns no builtin domain/type for Grease Pencil.
    pub fn builtin_domain_and_type(&self, _name: &str) -> Option<AttributeMetaData> {
        None
    }

    pub fn lookup(&self, grease_pencil: &GreasePencil, name: &str) -> Option<AttributeReader> {
        let attribute = grease_pencil.attribute_storage.lookup(name)?;
        let domain_size = get_domain_size(grease_pencil, AttrDomain::Layer);
        Some(attribute_to_reader(attribute, domain_size))
    }

    pub fn get_builtin_default(&self, name: &str) -> Option<Value> {
        self.tables
            .builtin_attributes
            .get(name)
            .and_then(|info| info.default_value.clone())
    }

    pub fn lookup_meta_data(
        &self,
        grease_pencil: &GreasePencil,
        name: &str,
    ) -> Option<AttributeMetaData> {
        let attribute = grease_pencil.attribute_storage.lookup(name)?;
        Some(AttributeMetaData {
            domain: attribute.domain,
            data_type: attribute.data_type,
        })
    }

    /// Only layer-to-layer adaptation is supported; anything else yields an
    /// empty array upstream (`GVArray{}`), modelled as `None`.
    pub fn adapt_domain(
        &self,
        values: Vec<Value>,
        from_domain: AttrDomain,
        to_domain: AttrDomain,
    ) -> Option<Vec<Value>> {
        if from_domain == to_domain && from_domain == AttrDomain::Layer {
            Some(values)
        } else {
            None
        }
    }

    pub fn foreach_attribute<F: FnMut(&mut AttributeIter)>(
        &self,
        grease_pencil: &GreasePencil,
        mut callback: F,
    ) {
        let domain_size = get_domain_size(grease_pencil, AttrDomain::Layer);
        for attribute in &grease_pencil.attribute_storage.attributes {
            let mut iter = AttributeIter {
                name: attribute.name.clone(),
                domain: attribute.domain,
                data_type: attribute.data_type,
                is_builtin: self.tables.builtin_attributes.contains_key(&attribute.name),
                storage_type: attribute.storage_type,
                stopped: false,
                reader: attribute_to_reader(attribute, domain_size),
            };
            callback(&mut iter);
            if iter.is_stopped() {
                break;
            }
        }
    }

    /// Returns whether a validator exists for the name.
    pub fn lookup_validator(&self, name: &str) -> bool {
        self.tables
            .builtin_attributes
            .get(name)
            .map(|info| info.has_validator)
            .unwrap_or(false)
    }

    pub fn lookup_for_write(
        &self,
        grease_pencil: &GreasePencil,
        name: &str,
    ) -> Option<AttributeWriter> {
        let attribute = grease_pencil.attribute_storage.lookup(name)?;
        let domain_size = get_domain_size(grease_pencil, AttrDomain::Layer);
        let reader = attribute_to_reader(attribute, domain_size);
        Some(AttributeWriter {
            name: name.to_string(),
            domain: AttrDomain::Layer,
            data_type: attribute.data_type,
            domain_size,
            values: reader.materialize(),
        })
    }

    /// Commit a writer obtained from `lookup_for_write`.
    pub fn finish_write(&self, grease_pencil: &mut GreasePencil, writer: AttributeWriter) -> bool {
        match grease_pencil.attribute_storage.lookup_mut(&writer.name) {
            Some(attribute) => {
                attribute.values = writer.values;
                attribute.storage_type = StorageType::Array;
                true
            }
            None => false,
        }
    }

    fn notify_changed(&self, grease_pencil: &mut GreasePencil, name: &str) {
        if self.tables.changed_tags.contains(name) {
            grease_pencil.changed_notifications.push(name.to_string());
        }
    }

    pub fn remove(&self, grease_pencil: &mut GreasePencil, name: &str) -> bool {
        if let Some(info) = self.tables.builtin_attributes.get(name) {
            if !info.deletable {
                return false;
            }
        }
        if !grease_pencil.attribute_storage.remove(name) {
            return false;
        }
        self.notify_changed(grease_pencil, name);
        true
    }

    pub fn add(
        &self,
        grease_pencil: &mut GreasePencil,
        name: &str,
        domain: AttrDomain,
        data_type: AttrType,
        initializer: &AttributeInit,
    ) -> bool {
        if let Some(info) = self.tables.builtin_attributes.get(name) {
            if info.domain != domain || info.data_type != data_type {
                return false;
            }
        }
        if grease_pencil.attribute_storage.lookup(name).is_some() {
            return false;
        }
        let domain_size = get_domain_size(grease_pencil, domain);
        let array = self.tables.array_storage_required.contains(name);
        let attribute = initializer.to_attribute(name, domain, data_type, domain_size, array);
        grease_pencil.attribute_storage.add(attribute);
        if !initializer.is_construct() {
            self.notify_changed(grease_pencil, name);
        }
        true
    }

    /// `rename`: returns the set of old names that failed to rename
    /// (matching `rename_attributes` in attribute_storage_access).
    pub fn rename(
        &self,
        grease_pencil: &mut GreasePencil,
        name_map: &HashMap<String, String>,
        overwrite: bool,
    ) -> HashSet<String> {
        let mut failed = HashSet::new();
        let mut renames: Vec<(String, String)> = Vec::new();
        let mut names_to_remove: HashSet<String> = HashSet::new();
        // Deterministic order for the owned model.
        let mut pairs: Vec<(&String, &String)> = name_map.iter().collect();
        pairs.sort();
        for (old_name, new_name) in pairs {
            if new_name.is_empty() {
                failed.insert(old_name.clone());
                continue;
            }
            let Some(old_attr) = grease_pencil.attribute_storage.lookup(old_name) else {
                failed.insert(old_name.clone());
                continue;
            };
            let (old_domain, old_type) = (old_attr.domain, old_attr.data_type);
            if let Some(info) = self.tables.builtin_attributes.get(old_name) {
                if !info.deletable {
                    failed.insert(old_name.clone());
                    continue;
                }
            }
            if let Some(info) = self.tables.builtin_attributes.get(new_name) {
                if info.domain != old_domain || info.data_type != old_type {
                    failed.insert(old_name.clone());
                    continue;
                }
            }
            if overwrite {
                names_to_remove.insert(new_name.clone());
            } else if grease_pencil.attribute_storage.lookup(new_name).is_some() {
                failed.insert(old_name.clone());
                continue;
            }
            renames.push((old_name.clone(), new_name.clone()));
        }
        for name in &names_to_remove {
            // Do not remove an attribute that is itself being renamed away
            // unless another rename targets its name from a different source;
            // upstream removes by name before renaming, which this mirrors
            // for the common cases.
            if !renames.iter().any(|(old, _)| old == name) {
                grease_pencil.attribute_storage.remove(name);
            }
        }
        for (old_name, new_name) in &renames {
            if self.tables.array_storage_required.contains(new_name) {
                let domain_size = get_domain_size(grease_pencil, AttrDomain::Layer);
                if let Some(attr) = grease_pencil.attribute_storage.lookup_mut(old_name) {
                    attr.ensure_array_storage(domain_size);
                }
            }
            if let Some(attr) = grease_pencil.attribute_storage.lookup_mut(old_name) {
                attr.name = new_name.clone();
            }
        }
        failed
    }

    pub fn assign_data(
        &self,
        grease_pencil: &mut GreasePencil,
        name: &str,
        initializer: &AttributeInit,
    ) -> bool {
        let Some(attribute) = grease_pencil.attribute_storage.lookup(name) else {
            return false;
        };
        let (domain, data_type) = (attribute.domain, attribute.data_type);
        let domain_size = get_domain_size(grease_pencil, domain);
        let array = self.tables.array_storage_required.contains(name);
        let new_attribute = initializer.to_attribute(name, domain, data_type, domain_size, array);
        if let Some(attribute) = grease_pencil.attribute_storage.lookup_mut(name) {
            attribute.values = new_attribute.values;
            attribute.storage_type = new_attribute.storage_type;
        }
        if !initializer.is_construct() {
            self.notify_changed(grease_pencil, name);
        }
        true
    }
}

/// `get_grease_pencil_accessor_functions`.
fn get_grease_pencil_accessor_functions() -> AttributeAccessorFunctions {
    AttributeAccessorFunctions {
        tables: AccessorTables {
            changed_tags: HashSet::new(),
            builtin_attributes: HashMap::new(),
            array_storage_required: HashSet::new(),
        },
    }
}

/// `get_attribute_accessor_functions`: the shared table (empty tables).
pub fn get_attribute_accessor_functions() -> AttributeAccessorFunctions {
    get_grease_pencil_accessor_functions()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_layer_domain_supported_and_sized() {
        let fns = get_attribute_accessor_functions();
        let gp = GreasePencil::new(3);
        assert!(fns.domain_supported(AttrDomain::Layer));
        assert!(!fns.domain_supported(AttrDomain::Point));
        assert_eq!(fns.domain_size(&gp, AttrDomain::Layer), 3);
        assert_eq!(fns.domain_size(&gp, AttrDomain::Curve), 0);
        assert_eq!(fns.builtin_domain_and_type("anything"), None);
    }

    #[test]
    fn add_lookup_assign_remove_roundtrip() {
        let fns = get_attribute_accessor_functions();
        let mut gp = GreasePencil::new(2);
        assert!(fns.add(
            &mut gp,
            "weight",
            AttrDomain::Layer,
            AttrType::Float,
            &AttributeInit::Value(Value::Float(0.5)),
        ));
        // Duplicate add fails.
        assert!(!fns.add(
            &mut gp,
            "weight",
            AttrDomain::Layer,
            AttrType::Float,
            &AttributeInit::Construct,
        ));
        let reader = fns.lookup(&gp, "weight").expect("reader");
        assert_eq!(reader.domain, AttrDomain::Layer);
        assert_eq!(reader.materialize(), vec![Value::Float(0.5); 2]);
        assert_eq!(
            fns.lookup_meta_data(&gp, "weight"),
            Some(AttributeMetaData {
                domain: AttrDomain::Layer,
                data_type: AttrType::Float
            })
        );
        assert!(fns.assign_data(
            &mut gp,
            "weight",
            &AttributeInit::Array(vec![Value::Float(1.0), Value::Float(2.0)]),
        ));
        let reader = fns.lookup(&gp, "weight").expect("reader");
        assert_eq!(reader.get(1), Some(&Value::Float(2.0)));
        assert!(fns.remove(&mut gp, "weight"));
        assert!(!fns.remove(&mut gp, "weight"));
        assert!(fns.lookup(&gp, "weight").is_none());
    }

    #[test]
    fn adapt_domain_only_layer_to_layer() {
        let fns = get_attribute_accessor_functions();
        let values = vec![Value::Int(1)];
        assert_eq!(
            fns.adapt_domain(values.clone(), AttrDomain::Layer, AttrDomain::Layer),
            Some(values.clone())
        );
        assert_eq!(
            fns.adapt_domain(values.clone(), AttrDomain::Point, AttrDomain::Point),
            None
        );
        assert_eq!(
            fns.adapt_domain(values, AttrDomain::Layer, AttrDomain::Point),
            None
        );
    }

    #[test]
    fn foreach_can_stop_early() {
        let fns = get_attribute_accessor_functions();
        let mut gp = GreasePencil::new(1);
        for name in ["a", "b", "c"] {
            assert!(fns.add(
                &mut gp,
                name,
                AttrDomain::Layer,
                AttrType::Bool,
                &AttributeInit::Construct,
            ));
        }
        let mut seen = Vec::new();
        fns.foreach_attribute(&gp, |iter| {
            seen.push(iter.name.clone());
            assert!(!iter.is_builtin);
            iter.stop();
        });
        assert_eq!(seen, vec!["a".to_string()]);
    }

    #[test]
    fn rename_reports_failed_old_names() {
        let fns = get_attribute_accessor_functions();
        let mut gp = GreasePencil::new(1);
        for name in ["a", "b"] {
            assert!(fns.add(
                &mut gp,
                name,
                AttrDomain::Layer,
                AttrType::Float,
                &AttributeInit::Construct,
            ));
        }
        let mut map = HashMap::new();
        map.insert("a".to_string(), "b".to_string()); // target exists
        map.insert("missing".to_string(), "x".to_string());
        map.insert("b".to_string(), "c".to_string());
        let failed = fns.rename(&mut gp, &map, false);
        assert!(failed.contains("a"));
        assert!(failed.contains("missing"));
        assert!(!failed.contains("b"));
        assert!(fns.lookup(&gp, "c").is_some());
        // With overwrite, a -> c succeeds and replaces c.
        let mut map = HashMap::new();
        map.insert("a".to_string(), "c".to_string());
        let failed = fns.rename(&mut gp, &map, true);
        assert!(failed.is_empty());
        assert!(fns.lookup(&gp, "a").is_none());
        assert!(fns.lookup(&gp, "c").is_some());
    }

    #[test]
    fn writer_commits_values() {
        let fns = get_attribute_accessor_functions();
        let mut gp = GreasePencil::new(2);
        assert!(fns.add(
            &mut gp,
            "opacity",
            AttrDomain::Layer,
            AttrType::Float,
            &AttributeInit::Construct,
        ));
        let mut writer = fns.lookup_for_write(&gp, "opacity").expect("writer");
        writer.values = vec![Value::Float(0.25), Value::Float(0.75)];
        assert!(fns.finish_write(&mut gp, writer));
        let reader = fns.lookup(&gp, "opacity").expect("reader");
        assert_eq!(reader.get(0), Some(&Value::Float(0.25)));
        assert!(fns.lookup_for_write(&gp, "nope").is_none());
    }
}
