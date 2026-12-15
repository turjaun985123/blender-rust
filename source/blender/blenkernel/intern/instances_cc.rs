//! `Instances` component: references (object / collection / geometry set),
//! per-instance transforms and reference handles, removal, unique ids.

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/instances.cc";
pub const ORIGINAL_LINES: u32 = 558;
pub const STATUS: &str = "written-partial: GeometrySet/Object/Collection and generic attribute storage are local stand-ins (evaluated-geometry lookup for object references omitted); reference/handle/transform/id logic implemented";

pub type Float4x4 = [[f32; 4]; 4];

pub fn identity4() -> Float4x4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

fn translation4(offset: [f32; 3]) -> Float4x4 {
    let mut m = identity4();
    m[3][0] = offset[0];
    m[3][1] = offset[1];
    m[3][2] = offset[2];
    m
}

/// Column-major 4x4 multiply, as in Blender's float4x4.
pub fn mul4(a: &Float4x4, b: &Float4x4) -> Float4x4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn transform_location(m: &Float4x4) -> [f32; 3] {
    [m[3][0], m[3][1], m[3][2]]
}

/// Local stand-in for a geometry set held by value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySet {
    pub name: String,
    pub owns_direct_data: bool,
    pub memory_bytes: usize,
}

impl GeometrySet {
    pub fn ensure_owns_direct_data(&mut self) {
        self.owns_direct_data = true;
    }
    fn hash_value(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.name.hash(&mut h);
        self.memory_bytes.hash(&mut h);
        h.finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum InstanceReference {
    None,
    /// Object id (name without the two-character ID prefix) + world matrix.
    Object { name: String, object_to_world: Float4x4 },
    Collection { name: String, instance_offset: [f32; 3], children: Vec<CollectionEntry> },
    GeometrySet(Box<GeometrySet>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum CollectionEntry {
    ChildCollection { name: String, instance_offset: [f32; 3] },
    Object { name: String, object_to_world: Float4x4 },
}

impl Default for InstanceReference {
    fn default() -> Self {
        InstanceReference::None
    }
}

impl InstanceReference {
    pub fn ensure_owns_direct_data(&mut self) {
        if let InstanceReference::GeometrySet(gs) = self {
            gs.ensure_owns_direct_data();
        }
    }
    pub fn owns_direct_data(&self) -> bool {
        match self {
            // Object/collection references are not direct data.
            InstanceReference::GeometrySet(gs) => gs.owns_direct_data,
            _ => true,
        }
    }
    pub fn count_memory(&self) -> usize {
        match self {
            InstanceReference::GeometrySet(gs) => gs.memory_bytes,
            _ => 0,
        }
    }
    pub fn name(&self) -> &str {
        match self {
            InstanceReference::Object { name, .. } => name,
            InstanceReference::Collection { name, .. } => name,
            InstanceReference::GeometrySet(gs) => &gs.name,
            InstanceReference::None => "",
        }
    }
    pub fn hash_value(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        match self {
            InstanceReference::GeometrySet(gs) => {
                2u8.hash(&mut h);
                gs.hash_value().hash(&mut h);
            }
            InstanceReference::Object { name, .. } => {
                0u8.hash(&mut h);
                name.hash(&mut h);
            }
            InstanceReference::Collection { name, .. } => {
                1u8.hash(&mut h);
                name.hash(&mut h);
            }
            InstanceReference::None => 3u8.hash(&mut h),
        }
        h.finish()
    }

    /// Convert to a geometry set. Collections become nested instances;
    /// object evaluation needs the depsgraph and yields an empty set here.
    pub fn to_geometry_set(&self) -> GeometrySet {
        match self {
            InstanceReference::GeometrySet(gs) => (**gs).clone(),
            InstanceReference::Collection { name, instance_offset, children } => {
                let instances = convert_collection_to_instances(*instance_offset, children);
                GeometrySet {
                    name: name.clone(),
                    owns_direct_data: instances.owns_direct_data(),
                    memory_bytes: instances.count_memory(),
                }
            }
            _ => GeometrySet::default(),
        }
    }
}

pub fn convert_collection_to_instances(
    collection_offset: [f32; 3],
    children: &[CollectionEntry],
) -> Instances {
    let mut instances = Instances::with_size(children.len());
    for (i, entry) in children.iter().enumerate() {
        match entry {
            CollectionEntry::ChildCollection { name, instance_offset } => {
                let mut transform = identity4();
                for axis in 0..3 {
                    transform[3][axis] += instance_offset[axis] - collection_offset[axis];
                }
                instances.transforms[i] = transform;
                instances.handles[i] = instances.add_reference(InstanceReference::Collection {
                    name: name.clone(),
                    instance_offset: *instance_offset,
                    children: Vec::new(),
                }) as i32;
            }
            CollectionEntry::Object { name, object_to_world } => {
                let base = translation4([
                    -collection_offset[0],
                    -collection_offset[1],
                    -collection_offset[2],
                ]);
                instances.transforms[i] = mul4(&base, object_to_world);
                instances.handles[i] = instances.add_reference(InstanceReference::Object {
                    name: name.clone(),
                    object_to_world: *object_to_world,
                }) as i32;
            }
        }
    }
    instances
}

/// Deterministic RNG (splitmix64) standing in for the seeded generator used
/// to repair id collisions.
struct Rng(u64);
impl Rng {
    fn seeded(seed: i32) -> Self {
        Rng((seed as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next_i32(&mut self) -> i32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as i32
    }
}

pub fn generate_unique_instance_ids(original_ids: &[i32]) -> Vec<i32> {
    let mut unique = vec![0; original_ids.len()];
    let mut used: HashSet<i32> = HashSet::with_capacity(original_ids.len());
    let mut collisions = Vec::new();
    for (i, &id) in original_ids.iter().enumerate() {
        if used.insert(id) {
            unique[i] = id;
        } else {
            collisions.push(i);
        }
    }
    // Second pass only, so generated ids cannot steal a later original id.
    let mut generators: HashMap<i32, Rng> = HashMap::new();
    for i in collisions {
        let original = original_ids[i];
        let rng = generators.entry(original).or_insert_with(|| Rng::seeded(original));
        let mut assigned = None;
        for iteration in 0..=100 {
            let candidate = rng.next_i32();
            if used.insert(candidate) {
                assigned = Some(candidate);
                break;
            }
            if iteration == 100 {
                for candidate in 0..i32::MAX {
                    if used.insert(candidate) {
                        assigned = Some(candidate);
                        break;
                    }
                }
            }
        }
        unique[i] = assigned.expect("an unused id always exists");
    }
    unique
}

#[derive(Clone, Debug, Default)]
pub struct Instances {
    references: Vec<InstanceReference>,
    handles: Vec<i32>,
    transforms: Vec<Float4x4>,
    ids: Option<Vec<i32>>,
    reference_user_counts_cache: Option<Vec<i32>>,
    unique_ids_cache: Option<Vec<i32>>,
}

impl Instances {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_size(size: usize) -> Self {
        Self {
            handles: vec![0; size],
            transforms: vec![identity4(); size],
            ..Self::default()
        }
    }

    pub fn instances_num(&self) -> usize {
        self.handles.len()
    }
    pub fn references_num(&self) -> usize {
        self.references.len()
    }
    pub fn references(&self) -> &[InstanceReference] {
        &self.references
    }
    pub fn references_for_write(&mut self) -> &mut [InstanceReference] {
        &mut self.references
    }
    pub fn reference_handles(&self) -> &[i32] {
        &self.handles
    }
    pub fn reference_handles_for_write(&mut self) -> &mut [i32] {
        self.tag_reference_handles_changed();
        &mut self.handles
    }
    pub fn transforms(&self) -> &[Float4x4] {
        &self.transforms
    }
    pub fn transforms_for_write(&mut self) -> &mut [Float4x4] {
        &mut self.transforms
    }
    pub fn set_ids(&mut self, ids: Option<Vec<i32>>) {
        self.ids = ids;
        self.unique_ids_cache = None;
    }

    fn tag_reference_handles_changed(&mut self) {
        self.reference_user_counts_cache = None;
    }

    pub fn resize(&mut self, size: usize) {
        self.handles.resize(size, 0);
        self.transforms.resize(size, identity4());
        if let Some(ids) = &mut self.ids {
            ids.resize(size, 0);
        }
        self.tag_reference_handles_changed();
        self.unique_ids_cache = None;
    }

    pub fn geometry_set_from_reference(&mut self, reference_index: usize) -> &mut GeometrySet {
        match &mut self.references[reference_index] {
            InstanceReference::GeometrySet(gs) => gs,
            _ => panic!("reference is not a geometry set; ensure geometry instances first"),
        }
    }

    pub fn find_reference_handle(&self, query: &InstanceReference) -> Option<usize> {
        self.references.iter().position(|r| r == query)
    }

    pub fn add_reference(&mut self, reference: InstanceReference) -> usize {
        if let Some(handle) = self.find_reference_handle(&reference) {
            return handle;
        }
        self.add_new_reference(reference)
    }

    pub fn add_new_reference(&mut self, reference: InstanceReference) -> usize {
        self.tag_reference_handles_changed();
        self.references.push(reference);
        self.references.len() - 1
    }

    /// Keep only instances whose index is in `mask` (sorted, unique).
    pub fn remove(&mut self, mask: &[usize]) {
        // Fast path: keeping a prefix only truncates.
        if mask.iter().enumerate().all(|(i, &m)| m == i) {
            self.resize(mask.len());
            self.remove_unused_references();
            return;
        }
        let handles: Vec<i32> = mask.iter().map(|&i| self.handles[i]).collect();
        let transforms: Vec<Float4x4> = mask.iter().map(|&i| self.transforms[i]).collect();
        self.handles = handles;
        self.transforms = transforms;
        if let Some(ids) = &self.ids {
            self.ids = Some(mask.iter().map(|&i| ids[i]).collect());
        }
        self.tag_reference_handles_changed();
        self.unique_ids_cache = None;
        self.remove_unused_references();
    }

    pub fn remove_unused_references(&mut self) {
        if self.handles.is_empty() {
            self.references.clear();
            return;
        }
        if self.references.len() == 1 {
            return;
        }
        let mut used = vec![false; self.references.len()];
        for &handle in &self.handles {
            if handle >= 0 && (handle as usize) < used.len() {
                used[handle as usize] = true;
            }
        }
        if used.iter().all(|&u| u) {
            return;
        }
        let mut mapping = vec![-1i32; self.references.len()];
        let mut new_references = Vec::new();
        let mut handles_change = false;
        for (old, reference) in self.references.drain(..).enumerate() {
            if used[old] {
                let new = new_references.len() as i32;
                mapping[old] = new;
                if old as i32 != new {
                    handles_change = true;
                }
                new_references.push(reference);
            }
        }
        self.references = new_references;
        if handles_change {
            for handle in &mut self.handles {
                *handle = mapping[*handle as usize];
            }
        }
        self.tag_reference_handles_changed();
    }

    pub fn owns_direct_data(&self) -> bool {
        self.references.iter().all(|r| r.owns_direct_data())
    }
    pub fn ensure_owns_direct_data(&mut self) {
        for reference in &mut self.references {
            reference.ensure_owns_direct_data();
        }
    }
    pub fn count_memory(&self) -> usize {
        self.handles.len() * std::mem::size_of::<i32>()
            + self.transforms.len() * std::mem::size_of::<Float4x4>()
            + self.references.iter().map(|r| r.count_memory()).sum::<usize>()
    }

    pub fn reference_user_counts(&mut self) -> &[i32] {
        if self.reference_user_counts_cache.is_none() {
            let mut counts = vec![0; self.references.len()];
            for &handle in &self.handles {
                if handle >= 0 && (handle as usize) < counts.len() {
                    counts[handle as usize] += 1;
                }
            }
            self.reference_user_counts_cache = Some(counts);
        }
        self.reference_user_counts_cache.as_deref().unwrap()
    }

    pub fn unique_ids(&mut self) -> &[i32] {
        if self.unique_ids_cache.is_none() {
            let ids = match &self.ids {
                None => (0..self.handles.len() as i32).collect(),
                Some(ids) if ids.is_empty() => (0..self.handles.len() as i32).collect(),
                Some(ids) => generate_unique_instance_ids(ids),
            };
            self.unique_ids_cache = Some(ids);
        }
        self.unique_ids_cache.as_deref().unwrap()
    }

    pub fn positions(&self) -> Vec<[f32; 3]> {
        self.transforms.iter().map(transform_location).collect()
    }
    pub fn set_position(&mut self, index: usize, position: [f32; 3]) {
        self.transforms[index][3][0] = position[0];
        self.transforms[index][3][1] = position[1];
        self.transforms[index][3][2] = position[2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object_ref(name: &str) -> InstanceReference {
        InstanceReference::Object { name: name.into(), object_to_world: identity4() }
    }

    #[test]
    fn add_reference_dedupes() {
        let mut inst = Instances::with_size(2);
        let a = inst.add_reference(object_ref("Cube"));
        let b = inst.add_reference(object_ref("Cube"));
        let c = inst.add_new_reference(object_ref("Cube"));
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(inst.references_num(), 2);
        assert_eq!(object_ref("Cube").name(), "Cube");
    }

    #[test]
    fn remove_and_prune_references() {
        let mut inst = Instances::with_size(4);
        let cube = inst.add_reference(object_ref("Cube")) as i32;
        let sphere = inst.add_reference(object_ref("Sphere")) as i32;
        let cone = inst.add_reference(object_ref("Cone")) as i32;
        inst.reference_handles_for_write().copy_from_slice(&[cube, sphere, cone, sphere]);
        assert_eq!(inst.reference_user_counts(), &[1, 2, 1]);
        inst.remove(&[1, 3]);
        assert_eq!(inst.instances_num(), 2);
        assert_eq!(inst.references_num(), 1);
        assert_eq!(inst.reference_handles(), &[0, 0]);
        assert_eq!(inst.references()[0].name(), "Sphere");
    }

    #[test]
    fn unique_ids_repair_collisions_deterministically() {
        let ids = generate_unique_instance_ids(&[7, 7, 7, 1]);
        assert_eq!(ids[0], 7);
        assert_eq!(ids[3], 1);
        let set: HashSet<_> = ids.iter().collect();
        assert_eq!(set.len(), 4);
        assert_eq!(ids, generate_unique_instance_ids(&[7, 7, 7, 1]));
        let mut inst = Instances::with_size(3);
        assert_eq!(inst.unique_ids(), &[0, 1, 2]);
    }

    #[test]
    fn collection_conversion_offsets() {
        let children = vec![
            CollectionEntry::ChildCollection { name: "Sub".into(), instance_offset: [1.0, 0.0, 0.0] },
            CollectionEntry::Object { name: "Cube".into(), object_to_world: translation4([0.0, 2.0, 0.0]) },
        ];
        let inst = convert_collection_to_instances([1.0, 1.0, 0.0], &children);
        assert_eq!(inst.positions()[0], [0.0, -1.0, 0.0]);
        assert_eq!(inst.positions()[1], [-1.0, 1.0, 0.0]);
        assert_eq!(inst.references_num(), 2);
    }

    #[test]
    fn geometry_set_ownership() {
        let mut inst = Instances::new();
        inst.add_reference(InstanceReference::GeometrySet(Box::new(GeometrySet {
            name: "Geo".into(),
            owns_direct_data: false,
            memory_bytes: 64,
        })));
        assert!(!inst.owns_direct_data());
        inst.ensure_owns_direct_data();
        assert!(inst.owns_direct_data());
        assert_eq!(inst.geometry_set_from_reference(0).name, "Geo");
    }
}
