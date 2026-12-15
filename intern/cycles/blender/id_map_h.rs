//! Map between Blender datablocks and Cycles scene data, tracking depsgraph
//! recalc tags and which entries were used during a sync pass so stale
//! entries can be deleted in `post_sync`.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/id_map.h";
pub const ORIGINAL_LINES: u32 = 313;
pub const STATUS: &str = "written-partial: Blender ID pointers are u64 stand-ins; scene node deletion is reported, not performed";

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;

/// Datablock identity stand-in (upstream: `blender::ID*`).
pub type IdPtr = u64;
pub const OBJECT_PERSISTENT_ID_SIZE: usize = 8;

#[derive(Clone, Debug)]
pub struct IdMap<K, T> {
    map: BTreeMap<K, usize>,       // key -> index into nodes
    nodes: HashMap<usize, T>,
    used_set: HashSet<usize>,
    flags: HashMap<usize, u32>,
    recalc: HashSet<IdPtr>,
    next_index: usize,
}

impl<K: Ord + Clone, T> Default for IdMap<K, T> {
    fn default() -> Self {
        Self { map: BTreeMap::new(), nodes: HashMap::new(), used_set: HashSet::new(),
            flags: HashMap::new(), recalc: HashSet::new(), next_index: 0 }
    }
}

impl<K: Ord + Clone, T> IdMap<K, T> {
    pub fn new() -> Self { Self::default() }

    pub fn find(&self, key: &K) -> Option<&T> {
        self.map.get(key).and_then(|i| self.nodes.get(i))
    }
    pub fn find_mut(&mut self, key: &K) -> Option<&mut T> {
        let i = *self.map.get(key)?;
        self.nodes.get_mut(&i)
    }
    pub fn contains(&self, key: &K) -> bool { self.map.contains_key(key) }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }

    pub fn set_recalc(&mut self, id: IdPtr) { self.recalc.insert(id); }
    pub fn check_recalc(&self, id: Option<IdPtr>) -> bool {
        id.map(|i| self.recalc.contains(&i)).unwrap_or(false)
    }
    pub fn has_recalc(&self) -> bool { !self.recalc.is_empty() }

    pub fn pre_sync(&mut self) { self.used_set.clear(); }

    /// Add new data; upstream asserts the key is absent.
    pub fn add(&mut self, key: K, data: T) -> usize {
        debug_assert!(!self.map.contains_key(&key));
        let index = self.next_index;
        self.next_index += 1;
        self.nodes.insert(index, data);
        self.map.insert(key, index);
        self.used_set.insert(index);
        index
    }

    fn index_of(&self, key: &K) -> Option<usize> { self.map.get(key).copied() }

    /// Mark existing data used; returns whether it needs recalc from the
    /// datablock or its parent.
    pub fn update(&mut self, key: &K, id: IdPtr, parent: Option<IdPtr>) -> bool {
        let mut recalc = self.recalc.contains(&id);
        if let Some(p) = parent {
            if p != id {
                recalc = recalc || self.recalc.contains(&p);
            }
        }
        if let Some(i) = self.index_of(key) {
            self.used_set.insert(i);
        }
        recalc
    }

    /// Combined add-or-update. `create` builds the node when missing.
    /// Returns (node index, needs_recalc); freshly created always recalcs.
    pub fn add_or_update<F: FnOnce() -> T>(
        &mut self,
        key: K,
        id: IdPtr,
        parent: Option<IdPtr>,
        create: F,
    ) -> (usize, bool) {
        if self.map.contains_key(&key) {
            let recalc = self.update(&key, id, parent);
            (self.index_of(&key).unwrap(), recalc)
        } else {
            let index = self.add(key, create());
            (index, true)
        }
    }

    pub fn is_used(&self, key: &K) -> bool {
        self.index_of(key).map(|i| self.used_set.contains(&i)).unwrap_or(false)
    }
    pub fn used(&mut self, key: &K) {
        if let Some(i) = self.index_of(key) {
            self.used_set.insert(i);
        }
    }
    pub fn node(&self, index: usize) -> Option<&T> { self.nodes.get(&index) }
    pub fn node_mut(&mut self, index: usize) -> Option<&mut T> {
        self.nodes.get_mut(&index)
    }

    /// Drop entries not used this sync (unless `do_delete` is false),
    /// returning removed nodes for the scene to delete. Clears used/recalc.
    pub fn post_sync(&mut self, do_delete: bool) -> Vec<T> {
        let mut removed = Vec::new();
        if do_delete {
            let stale_keys: Vec<K> = self.map.iter()
                .filter(|(_, i)| !self.used_set.contains(i))
                .map(|(k, _)| k.clone())
                .collect();
            // A node shared by several keys is deleted only once, and only
            // when no surviving key references it.
            let mut stale_indices = BTreeSet::new();
            for k in &stale_keys {
                if let Some(i) = self.map.remove(k) {
                    stale_indices.insert(i);
                }
            }
            let surviving: HashSet<usize> = self.map.values().copied().collect();
            for i in stale_indices {
                if !surviving.contains(&i) {
                    self.flags.remove(&i);
                    if let Some(node) = self.nodes.remove(&i) {
                        removed.push(node);
                    }
                }
            }
        }
        self.used_set.clear();
        self.recalc.clear();
        removed
    }

    pub fn test_flag(&self, index: usize, flag: u32) -> bool {
        self.flags.get(&index).map(|f| f & (1u32 << flag) != 0).unwrap_or(false)
    }
    pub fn set_flag(&mut self, index: usize, flag: u32) {
        *self.flags.entry(index).or_insert(0) |= 1u32 << flag;
    }
    pub fn clear_flag(&mut self, index: usize, flag: u32) {
        if let Some(f) = self.flags.get_mut(&index) {
            *f &= !(1u32 << flag);
            if *f == 0 {
                self.flags.remove(&index);
            }
        }
    }
}

/// Instance identity: parent, persistent instance id, object, and whether
/// this entry is the particle-hair twin of the object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectKey {
    pub parent: IdPtr,
    pub id: [i32; OBJECT_PERSISTENT_ID_SIZE],
    pub ob: IdPtr,
    pub use_particle_hair: bool,
}

impl ObjectKey {
    pub fn new(parent: IdPtr, id: Option<[i32; OBJECT_PERSISTENT_ID_SIZE]>,
               ob: IdPtr, use_particle_hair: bool) -> Self {
        Self { parent, id: id.unwrap_or([0; OBJECT_PERSISTENT_ID_SIZE]), ob, use_particle_hair }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum GeometryType {
    Mesh = 0, Hair, Volume, PointCloud,
    PointLight, SpotLight, SunLight, AreaLight, BackgroundLight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GeometryKey {
    pub id: IdPtr,
    pub geometry_type: GeometryType,
}

/// Particle-system identity; the first persistent-id element is the
/// particle index and is not part of the comparison upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParticleSystemKey {
    pub ob: IdPtr,
    pub id: [i32; OBJECT_PERSISTENT_ID_SIZE],
}

impl ParticleSystemKey {
    pub fn new(ob: IdPtr, id: Option<[i32; OBJECT_PERSISTENT_ID_SIZE]>) -> Self {
        Self { ob, id: id.unwrap_or([0; OBJECT_PERSISTENT_ID_SIZE]) }
    }
}

impl Ord for ParticleSystemKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.ob.cmp(&other.ob).then_with(|| self.id[1..].cmp(&other.id[1..]))
    }
}
impl PartialOrd for ParticleSystemKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_lifecycle() {
        let mut m: IdMap<GeometryKey, String> = IdMap::new();
        let key = GeometryKey { id: 7, geometry_type: GeometryType::Mesh };
        let (idx, recalc) = m.add_or_update(key, 7, None, || "mesh".to_string());
        assert!(recalc);
        m.pre_sync();
        let (_, recalc) = m.add_or_update(key, 7, None, || "other".to_string());
        assert!(!recalc);
        m.set_recalc(7);
        assert!(m.check_recalc(Some(7)));
        assert!(m.update(&key, 7, None));
        assert!(m.is_used(&key));
        m.set_flag(idx, 2);
        assert!(m.test_flag(idx, 2));
        m.clear_flag(idx, 2);
        assert!(!m.test_flag(idx, 2));
        // Unused next pass: removed and handed back for deletion.
        m.pre_sync();
        let removed = m.post_sync(true);
        assert_eq!(removed, vec!["mesh".to_string()]);
        assert!(m.is_empty());
        assert!(!m.has_recalc());
    }
    #[test]
    fn particle_key_ignores_index() {
        let a = ParticleSystemKey::new(1, Some([5, 1, 0, 0, 0, 0, 0, 0]));
        let b = ParticleSystemKey::new(1, Some([9, 1, 0, 0, 0, 0, 0, 0]));
        assert_eq!(a.cmp(&b), std::cmp::Ordering::Equal);
    }
}
