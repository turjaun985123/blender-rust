//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_instances.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Instances: references (object/collection/geometry set), transforms, ids and attribute storage.
//! Omissions: real Object/Collection/GeometrySet payloads and attribute accessor machinery; references carry names/geometry summaries, attributes are named columns.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_instances.hh";
pub const ORIGINAL_LINES: u32 = 325;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub type Float4x4 = [[f32; 4]; 4];
pub const IDENTITY_4X4: Float4x4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstanceReferenceType { None, Object, Collection, GeometrySet }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySetSummary {
    pub name: String,
    pub component_types: Vec<String>,
    pub owns_direct_data: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InstanceReference {
    None,
    Object(String),
    Collection(String),
    GeometrySet(Box<GeometrySetSummary>),
}
impl Default for InstanceReference {
    fn default() -> Self { Self::None }
}
impl InstanceReference {
    pub fn from_object(name: impl Into<String>) -> Self { Self::Object(name.into()) }
    pub fn from_collection(name: impl Into<String>) -> Self { Self::Collection(name.into()) }
    pub fn from_geometry_set(set: GeometrySetSummary) -> Self {
        Self::GeometrySet(Box::new(set))
    }
    pub fn reference_type(&self) -> InstanceReferenceType {
        match self {
            Self::None => InstanceReferenceType::None,
            Self::Object(_) => InstanceReferenceType::Object,
            Self::Collection(_) => InstanceReferenceType::Collection,
            Self::GeometrySet(_) => InstanceReferenceType::GeometrySet,
        }
    }
    pub fn object_name(&self) -> &str {
        match self { Self::Object(name) => name, _ => panic!("not an object reference") }
    }
    pub fn collection_name(&self) -> &str {
        match self { Self::Collection(name) => name, _ => panic!("not a collection reference") }
    }
    pub fn geometry_set(&self) -> &GeometrySetSummary {
        match self { Self::GeometrySet(set) => set, _ => panic!("not a geometry set reference") }
    }
    pub fn name(&self) -> &str {
        match self {
            Self::None => "",
            Self::Object(name) | Self::Collection(name) => name,
            Self::GeometrySet(set) => &set.name,
        }
    }
    pub fn owns_direct_data(&self) -> bool {
        match self {
            Self::GeometrySet(set) => set.owns_direct_data,
            _ => true,
        }
    }
    pub fn ensure_owns_direct_data(&mut self) {
        if let Self::GeometrySet(set) = self { set.owns_direct_data = true; }
    }
    pub fn hash(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for b in self.name().bytes().chain([self.reference_type() as u8]) {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }
    pub fn count_memory(&self) -> usize { self.name().len() + 32 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeStorage {
    pub float_columns: HashMap<String, Vec<f32>>,
    pub int_columns: HashMap<String, Vec<i32>>,
    pub vec3_columns: HashMap<String, Vec<[f32; 3]>>,
}
impl AttributeStorage {
    pub fn resize(&mut self, size: usize) {
        for column in self.float_columns.values_mut() { column.resize(size, 0.0); }
        for column in self.int_columns.values_mut() { column.resize(size, 0); }
        for column in self.vec3_columns.values_mut() { column.resize(size, [0.0; 3]); }
    }
    pub fn remove(&mut self, mask: &[usize], keep: &[String]) {
        fn filter<T: Clone>(column: &mut Vec<T>, mask: &[usize]) {
            let mut index = 0;
            column.retain(|_| { let keep_it = !mask.contains(&index); index += 1; keep_it });
        }
        for (name, column) in self.float_columns.iter_mut() {
            if !keep.contains(name) { filter(column, mask); }
        }
        for (name, column) in self.int_columns.iter_mut() {
            if !keep.contains(name) { filter(column, mask); }
        }
        for (name, column) in self.vec3_columns.iter_mut() {
            if !keep.contains(name) { filter(column, mask); }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Instances {
    references: Vec<InstanceReference>,
    reference_handles: Vec<i32>,
    transforms: Vec<Float4x4>,
    attributes: AttributeStorage,
    reference_user_counts_cache: Option<Vec<i32>>,
    unique_ids_cache: Option<Vec<i32>>,
}
impl Instances {
    pub fn new() -> Self { Self::default() }
    pub fn with_size(size: usize) -> Self {
        let mut instances = Self::new();
        instances.resize(size);
        instances
    }
    pub fn resize(&mut self, size: usize) {
        self.reference_handles.resize(size, 0);
        self.transforms.resize(size, IDENTITY_4X4);
        self.attributes.resize(size);
        self.tag_reference_handles_changed();
    }
    pub fn instances_num(&self) -> usize { self.reference_handles.len() }
    pub fn references_num(&self) -> usize { self.references.len() }
    pub fn add_reference(&mut self, reference: InstanceReference) -> i32 {
        self.references.push(reference);
        self.references.len() as i32 - 1
    }
    /// Add only when not already present; returns the handle.
    pub fn add_new_reference(&mut self, reference: InstanceReference) -> i32 {
        if let Some(handle) = self.find_reference_handle(&reference) { return handle; }
        self.add_reference(reference)
    }
    pub fn find_reference_handle(&self, query: &InstanceReference) -> Option<i32> {
        self.references.iter().position(|r| r == query).map(|i| i as i32)
    }
    pub fn references(&self) -> &[InstanceReference] { &self.references }
    pub fn references_for_write(&mut self) -> &mut [InstanceReference] {
        self.tag_reference_handles_changed();
        &mut self.references
    }
    pub fn remove_unused_references(&mut self) {
        let mut remap = vec![-1i32; self.references.len()];
        let mut kept: Vec<InstanceReference> = Vec::new();
        for handle in &self.reference_handles {
            let old = *handle as usize;
            if old < remap.len() && remap[old] < 0 {
                remap[old] = kept.len() as i32;
                kept.push(self.references[old].clone());
            }
        }
        for handle in &mut self.reference_handles {
            if (*handle as usize) < remap.len() { *handle = remap[*handle as usize]; }
        }
        self.references = kept;
        self.tag_reference_handles_changed();
    }
    /// Convert object/collection references into geometry-set references.
    pub fn ensure_geometry_instances(&mut self) {
        for reference in &mut self.references {
            let converted = match reference {
                InstanceReference::Object(name) => Some(GeometrySetSummary {
                    name: name.clone(), component_types: vec!["Mesh".into()],
                    owns_direct_data: true }),
                InstanceReference::Collection(name) => Some(GeometrySetSummary {
                    name: name.clone(), component_types: vec!["Instance".into()],
                    owns_direct_data: true }),
                _ => None,
            };
            if let Some(set) = converted {
                *reference = InstanceReference::from_geometry_set(set);
            }
        }
    }
    pub fn geometry_set_from_reference(&mut self, index: usize) -> &GeometrySetSummary {
        self.ensure_geometry_instances();
        self.references[index].geometry_set()
    }
    pub fn reference_handles(&self) -> &[i32] { &self.reference_handles }
    pub fn reference_handles_for_write(&mut self) -> &mut [i32] {
        self.tag_reference_handles_changed();
        &mut self.reference_handles
    }
    pub fn transforms(&self) -> &[Float4x4] { &self.transforms }
    pub fn transforms_for_write(&mut self) -> &mut [Float4x4] { &mut self.transforms }
    pub fn remove(&mut self, mask: &[usize]) {
        let keep: Vec<String> = Vec::new();
        self.attributes.remove(mask, &keep);
        let mut index = 0;
        self.reference_handles.retain(|_| { let k = !mask.contains(&index); index += 1; k });
        let mut index = 0;
        self.transforms.retain(|_| { let k = !mask.contains(&index); index += 1; k });
        self.tag_reference_handles_changed();
    }
    pub fn unique_ids(&mut self) -> &[i32] {
        if self.unique_ids_cache.is_none() {
            let ids = self.attributes.int_columns.get("id").cloned()
                .unwrap_or_else(|| (0..self.instances_num() as i32).collect());
            self.unique_ids_cache = Some(ids);
        }
        self.unique_ids_cache.as_deref().unwrap()
    }
    pub fn reference_user_counts(&mut self) -> &[i32] {
        if self.reference_user_counts_cache.is_none() {
            let mut counts = vec![0i32; self.references.len()];
            for handle in &self.reference_handles {
                if let Some(count) = counts.get_mut(*handle as usize) { *count += 1; }
            }
            self.reference_user_counts_cache = Some(counts);
        }
        self.reference_user_counts_cache.as_deref().unwrap()
    }
    pub fn attribute_storage(&self) -> &AttributeStorage { &self.attributes }
    pub fn attribute_storage_for_write(&mut self) -> &mut AttributeStorage {
        self.tag_ids_changed();
        &mut self.attributes
    }
    pub fn foreach_referenced_geometry(&self, mut callback: impl FnMut(&GeometrySetSummary)) {
        for reference in &self.references {
            if let InstanceReference::GeometrySet(set) = reference { callback(set); }
        }
    }
    pub fn owns_direct_data(&self) -> bool {
        self.references.iter().all(|r| r.owns_direct_data())
    }
    pub fn ensure_owns_direct_data(&mut self) {
        for reference in &mut self.references { reference.ensure_owns_direct_data(); }
    }
    pub fn count_memory(&self) -> usize {
        self.references.iter().map(|r| r.count_memory()).sum::<usize>()
            + self.transforms.len() * 64
    }
    pub fn tag_reference_handles_changed(&mut self) {
        self.reference_user_counts_cache = None;
        self.unique_ids_cache = None;
    }
    pub fn tag_ids_changed(&mut self) { self.unique_ids_cache = None; }
}

/// Instance positions are the translation column of each transform.
pub fn instance_position_varray(instances: &Instances) -> Vec<[f32; 3]> {
    instances.transforms().iter().map(|m| [m[3][0], m[3][1], m[3][2]]).collect()
}
pub fn instance_position_varray_for_write(instances: &mut Instances, positions: &[[f32; 3]]) {
    for (transform, position) in instances.transforms_for_write().iter_mut().zip(positions) {
        transform[3][0] = position[0];
        transform[3][1] = position[1];
        transform[3][2] = position[2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn references_and_counts() {
        let mut instances = Instances::with_size(3);
        let handle = instances.add_new_reference(InstanceReference::from_object("Cube"));
        assert_eq!(handle, instances.add_new_reference(InstanceReference::from_object("Cube")));
        instances.add_reference(InstanceReference::from_object("Unused"));
        instances.reference_handles_for_write().fill(handle);
        assert_eq!(instances.reference_user_counts(), &[3, 0]);
        instances.remove_unused_references();
        assert_eq!(instances.references_num(), 1);
        instance_position_varray_for_write(&mut instances, &[[1.0, 2.0, 3.0]]);
        assert_eq!(instance_position_varray(&instances)[0], [1.0, 2.0, 3.0]);
        instances.remove(&[0]);
        assert_eq!(instances.instances_num(), 2);
    }
}
