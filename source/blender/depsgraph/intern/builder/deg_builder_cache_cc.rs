//! Animated-property storage implementation: identity, hashing,
//! tagging, and initialization from an ID's F-Curves.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_cache.cc";
pub const ORIGINAL_LINES: usize = 149;
pub const STATUS: &str = "written-partial: RNA_path_resolve_property and BKE_fcurves_id_cb replaced by caller-supplied resolved curves; storage/cache logic implemented in full";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PointerRna {
    pub owner_id: u64,
    pub data: usize,
    pub type_id: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AnimatedPropertyId {
    pub data: usize,
    pub property_rna: u64,
}

impl AnimatedPropertyId {
    pub fn new() -> Self {
        Self { data: 0, property_rna: 0 }
    }
    pub fn from_pointer(pointer: &PointerRna, property_rna: u64) -> Self {
        Self { data: pointer.data, property_rna }
    }
    pub fn from_id(
        id_data: usize,
        find_property: &dyn Fn(&str) -> Option<u64>,
        property_name: &str,
    ) -> Self {
        Self { data: id_data, property_rna: find_property(property_name).unwrap_or(0) }
    }
    pub fn from_subdata(
        data: usize,
        find_property: &dyn Fn(&str) -> Option<u64>,
        property_name: &str,
    ) -> Self {
        Self::from_id(data, find_property, property_name)
    }
    pub fn hash(&self) -> u64 {
        (((self.data as u64) >> 4).wrapping_mul(33)) ^ (self.property_rna >> 4)
    }
}

/// An F-Curve after RNA path resolution. `resolved: None` models a
/// path that failed to resolve and is skipped, as upstream does.
#[derive(Clone, Debug)]
pub struct FCurveResolution {
    pub rna_path: String,
    pub resolved: Option<(PointerRna, u64)>,
}

#[derive(Clone, Debug, Default)]
pub struct AnimatedPropertyStorage {
    pub is_fully_initialized: bool,
    pub animated_objects_set: HashSet<usize>,
    pub animated_properties_set: HashSet<AnimatedPropertyId>,
}

impl AnimatedPropertyStorage {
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

#[derive(Clone, Debug, Default)]
pub struct DepsgraphBuilderCache {
    pub animated_property_storage_map: HashMap<u64, AnimatedPropertyStorage>,
}

impl DepsgraphBuilderCache {
    pub fn ensure_animated_property_storage(&mut self, id: u64) -> &mut AnimatedPropertyStorage {
        self.animated_property_storage_map.entry(id).or_default()
    }

    /// Populate storage for `id` from its F-Curves. A curve whose
    /// resolved owner differs (nested data-block animated by its
    /// parent) is recorded in the owner's storage instead.
    pub fn initialize_from_id(&mut self, id: u64, fcurves: &[FCurveResolution]) {
        for curve in fcurves {
            if curve.rna_path.is_empty() {
                continue;
            }
            let Some((pointer, property)) = curve.resolved else {
                continue;
            };
            let target = if pointer.owner_id != id { pointer.owner_id } else { id };
            self.ensure_animated_property_storage(target)
                .tag_pointer_property_as_animated(&pointer, property);
        }
    }

    pub fn ensure_initialized_animated_property_storage(
        &mut self,
        id: u64,
        fcurves: &[FCurveResolution],
    ) -> &mut AnimatedPropertyStorage {
        let initialized = self
            .animated_property_storage_map
            .get(&id)
            .is_some_and(|s| s.is_fully_initialized);
        if !initialized {
            self.initialize_from_id(id, fcurves);
            self.ensure_animated_property_storage(id).is_fully_initialized = true;
        }
        self.ensure_animated_property_storage(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve(path: &str, owner: u64, data: usize, prop: u64) -> FCurveResolution {
        FCurveResolution {
            rna_path: path.into(),
            resolved: Some((PointerRna { owner_id: owner, data, type_id: 0 }, prop)),
        }
    }

    #[test]
    fn equality_and_hash() {
        let a = AnimatedPropertyId { data: 0x40, property_rna: 0x80 };
        let b = AnimatedPropertyId { data: 0x40, property_rna: 0x80 };
        assert_eq!(a, b);
        assert_eq!(a.hash(), ((0x40u64 >> 4) * 33) ^ (0x80 >> 4));
        assert_ne!(a, AnimatedPropertyId::new());
    }

    #[test]
    fn initialize_skips_empty_and_unresolved() {
        let mut cache = DepsgraphBuilderCache::default();
        let curves = vec![
            curve("", 1, 16, 5),
            FCurveResolution { rna_path: "bad".into(), resolved: None },
            curve("location", 1, 16, 5),
            curve("nested", 2, 32, 7),
        ];
        let storage = cache.ensure_initialized_animated_property_storage(1, &curves);
        assert!(storage.is_fully_initialized);
        assert!(storage.is_property_animated(AnimatedPropertyId { data: 16, property_rna: 5 }));
        assert!(!storage.is_property_animated(AnimatedPropertyId { data: 32, property_rna: 7 }));
        assert!(cache
            .ensure_animated_property_storage(2)
            .is_property_animated(AnimatedPropertyId { data: 32, property_rna: 7 }));
    }

    #[test]
    fn any_property_uses_data_identity() {
        let mut storage = AnimatedPropertyStorage::default();
        storage.tag_property_as_animated(AnimatedPropertyId { data: 99, property_rna: 1 });
        let ptr = PointerRna { owner_id: 1, data: 99, type_id: 0 };
        assert!(storage.is_any_property_animated(&ptr));
        let other = PointerRna { data: 100, ..ptr };
        assert!(!storage.is_any_property_animated(&other));
    }
}
