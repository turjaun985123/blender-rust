//! Cache of animated-property lookups shared between builders.
//! Identity is (data pointer, RNA property); here both are opaque
//! ids, with property lookup by name through a local registry.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_cache.h";
pub const ORIGINAL_LINES: usize = 109;
pub const STATUS: &str = "written-partial: RNA StructRNA/PropertyRNA resolution replaced by a name registry; F-Curve walk lives in the .cc port";

use std::collections::{HashMap, HashSet};

/// Stand-in for an RNA pointer: owner ID plus data identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PointerRna {
    pub owner_id: u64,
    pub data: usize,
    pub type_id: u64,
}

/// Registry mapping (struct type, property name) to a property id,
/// standing in for RNA struct property lookup.
#[derive(Clone, Debug, Default)]
pub struct PropertyRegistry {
    properties: HashMap<(u64, String), u64>,
    next_id: u64,
}

impl PropertyRegistry {
    pub fn register(&mut self, type_id: u64, name: &str) -> u64 {
        let key = (type_id, name.to_string());
        if let Some(&id) = self.properties.get(&key) {
            return id;
        }
        self.next_id += 1;
        self.properties.insert(key, self.next_id);
        self.next_id
    }
    pub fn find(&self, type_id: u64, name: &str) -> Option<u64> {
        self.properties.get(&(type_id, name.to_string())).copied()
    }
}

/// Identity of one animated property on one data block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AnimatedPropertyId {
    pub data: usize,
    pub property_rna: u64,
}

impl AnimatedPropertyId {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn from_pointer(pointer: &PointerRna, property_rna: u64) -> Self {
        Self { data: pointer.data, property_rna }
    }
    /// Resolve by property name on the ID's struct type.
    pub fn from_id_property(
        registry: &PropertyRegistry,
        id_data: usize,
        type_id: u64,
        property_name: &str,
    ) -> Self {
        Self {
            data: id_data,
            property_rna: registry.find(type_id, property_name).unwrap_or(0),
        }
    }
    /// Same, but the animated data is a sub-block of the ID.
    pub fn from_subdata_property(
        registry: &PropertyRegistry,
        data: usize,
        type_id: u64,
        property_name: &str,
    ) -> Self {
        Self::from_id_property(registry, data, type_id, property_name)
    }
    /// Upstream hash mixing, kept for parity of bucket behaviour.
    pub fn hash(&self) -> u64 {
        let ptr1 = self.data as u64;
        let ptr2 = self.property_rna;
        ((ptr1 >> 4).wrapping_mul(33)) ^ (ptr2 >> 4)
    }
}

#[derive(Clone, Debug, Default)]
pub struct AnimatedPropertyStorage {
    pub is_fully_initialized: bool,
    pub animated_objects_set: HashSet<usize>,
    pub animated_properties_set: HashSet<AnimatedPropertyId>,
}

impl AnimatedPropertyStorage {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn tag_property_as_animated(&mut self, property_id: AnimatedPropertyId) {
        self.animated_objects_set.insert(property_id.data);
        self.animated_properties_set.insert(property_id);
    }
    pub fn tag_pointer_property_as_animated(&mut self, pointer: &PointerRna, property_rna: u64) {
        self.tag_property_as_animated(AnimatedPropertyId::from_pointer(pointer, property_rna));
    }
    pub fn is_property_animated(&self, property_id: AnimatedPropertyId) -> bool {
        self.animated_properties_set.contains(&property_id)
    }
    pub fn is_pointer_property_animated(&self, pointer: &PointerRna, property_rna: u64) -> bool {
        self.is_property_animated(AnimatedPropertyId::from_pointer(pointer, property_rna))
    }
    pub fn is_any_property_animated(&self, pointer: &PointerRna) -> bool {
        self.animated_objects_set.contains(&pointer.data)
    }
}

/// One F-Curve's contribution: RNA path plus where it resolves.
/// Resolution itself is supplied by the caller (RNA subsystem).
#[derive(Clone, Debug)]
pub struct ResolvedFCurve {
    pub rna_path: String,
    pub owner_id: u64,
    pub data: usize,
    pub property_rna: u64,
}

#[derive(Clone, Debug, Default)]
pub struct DepsgraphBuilderCache {
    pub animated_property_storage_map: HashMap<u64, AnimatedPropertyStorage>,
}

impl DepsgraphBuilderCache {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn ensure_animated_property_storage(&mut self, id: u64) -> &mut AnimatedPropertyStorage {
        self.animated_property_storage_map.entry(id).or_default()
    }
    /// Ensure storage exists and, on first use, populate it from
    /// the ID's F-Curves. Curves resolving to a different owner ID
    /// are recorded in that owner's storage.
    pub fn ensure_initialized_animated_property_storage(
        &mut self,
        id: u64,
        fcurves: &[ResolvedFCurve],
    ) -> &mut AnimatedPropertyStorage {
        let already = self
            .animated_property_storage_map
            .get(&id)
            .is_some_and(|s| s.is_fully_initialized);
        if !already {
            for curve in fcurves {
                if curve.rna_path.is_empty() {
                    continue;
                }
                let storage = self.ensure_animated_property_storage(curve.owner_id);
                storage.tag_property_as_animated(AnimatedPropertyId {
                    data: curve.data,
                    property_rna: curve.property_rna,
                });
            }
            self.ensure_animated_property_storage(id).is_fully_initialized = true;
        }
        self.ensure_animated_property_storage(id)
    }
    pub fn is_property_animated(
        &mut self,
        id: u64,
        fcurves: &[ResolvedFCurve],
        property_id: AnimatedPropertyId,
    ) -> bool {
        self.ensure_initialized_animated_property_storage(id, fcurves)
            .is_property_animated(property_id)
    }
    pub fn is_any_property_animated(
        &mut self,
        pointer: &PointerRna,
        fcurves: &[ResolvedFCurve],
    ) -> bool {
        self.ensure_initialized_animated_property_storage(pointer.owner_id, fcurves)
            .is_any_property_animated(pointer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_tag_and_query() {
        let mut storage = AnimatedPropertyStorage::new();
        let ptr = PointerRna { owner_id: 1, data: 0x1000, type_id: 2 };
        assert!(!storage.is_any_property_animated(&ptr));
        storage.tag_pointer_property_as_animated(&ptr, 42);
        assert!(storage.is_pointer_property_animated(&ptr, 42));
        assert!(!storage.is_pointer_property_animated(&ptr, 43));
        assert!(storage.is_any_property_animated(&ptr));
    }

    #[test]
    fn registry_resolution_and_hash() {
        let mut registry = PropertyRegistry::default();
        let prop = registry.register(2, "hide_viewport");
        let id = AnimatedPropertyId::from_id_property(&registry, 0x2000, 2, "hide_viewport");
        assert_eq!(id.property_rna, prop);
        assert_eq!(id.hash(), ((0x2000u64 >> 4) * 33) ^ (prop >> 4));
        let missing = AnimatedPropertyId::from_id_property(&registry, 0x2000, 2, "nope");
        assert_eq!(missing.property_rna, 0);
    }

    #[test]
    fn cache_initializes_once_and_routes_owners() {
        let mut cache = DepsgraphBuilderCache::new();
        let curves = vec![
            ResolvedFCurve { rna_path: "location".into(), owner_id: 1, data: 16, property_rna: 5 },
            ResolvedFCurve { rna_path: String::new(), owner_id: 1, data: 16, property_rna: 6 },
            ResolvedFCurve { rna_path: "nested.x".into(), owner_id: 2, data: 32, property_rna: 7 },
        ];
        let prop = AnimatedPropertyId { data: 16, property_rna: 5 };
        assert!(cache.is_property_animated(1, &curves, prop));
        // Second call with no curves must not lose the data.
        assert!(cache.is_property_animated(1, &[], prop));
        let nested = AnimatedPropertyId { data: 32, property_rna: 7 };
        assert!(cache
            .ensure_animated_property_storage(2)
            .is_property_animated(nested));
    }
}
