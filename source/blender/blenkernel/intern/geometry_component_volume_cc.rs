//! Rust port of upstream Blender file `source/blender/blenkernel/intern/geometry_component_volume.cc` (commit 7d892b4e).
//! Self-contained: the payload data type and ownership bookkeeping that
//! upstream borrows from neighbouring modules are modelled locally.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_component_volume.cc";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written";

/// Whether the component owns its payload or merely references it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryOwnershipType { #[default] Owned, ReadOnly }


/// Minimal volume payload: named grids plus a byte-size estimate.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Volume { pub grid_names: Vec<String>, pub voxel_count: usize }
impl Volume {
    pub fn copy_for_eval(&self) -> Self { self.clone() }
    pub fn memory_bytes(&self) -> usize {
        self.voxel_count * 4 + self.grid_names.iter().map(|g| g.len()).sum::<usize>()
    }
}
/// Geometry component holding an optional `Volume` payload.
#[derive(Clone, Debug, Default)]
pub struct VolumeComponent {
    data: Option<Volume>,
    ownership: GeometryOwnershipType,
    mutable: bool,
    expired: bool,
}
impl VolumeComponent {
    pub fn new() -> Self { Self { mutable: true, ..Self::default() } }
    pub fn with_data(data: Volume, ownership: GeometryOwnershipType) -> Self {
        Self { data: Some(data), ownership, mutable: true, expired: false }
    }
    pub fn is_mutable(&self) -> bool { self.mutable }
    pub fn is_expired(&self) -> bool { self.expired }
    pub fn set_mutable(&mut self, v: bool) { self.mutable = v; }
    pub fn set_expired(&mut self, v: bool) { self.expired = v; }
    /// Deep-copy the payload (upstream `*_copy_for_eval`); the copy is owned.
    pub fn copy(&self) -> Self {
        match &self.data {
            Some(d) => Self::with_data(d.copy_for_eval(), GeometryOwnershipType::Owned),
            None => Self::new(),
        }
    }
    pub fn clear(&mut self) {
        debug_assert!(self.mutable || self.expired);
        // Dropping an owned payload frees it; a read-only one is just unlinked.
        self.data = None;
    }
    pub fn has_volume(&self) -> bool { self.data.is_some() }
    pub fn replace(&mut self, data: Option<Volume>, ownership: GeometryOwnershipType) {
        debug_assert!(self.mutable);
        self.clear();
        self.data = data;
        self.ownership = ownership;
    }
    pub fn release(&mut self) -> Option<Volume> {
        debug_assert!(self.mutable);
        self.data.take()
    }
    pub fn get(&self) -> Option<&Volume> { self.data.as_ref() }
    /// Mutable access; a read-only payload is first copied (copy-on-write).
    pub fn get_for_write(&mut self) -> Option<&mut Volume> {
        debug_assert!(self.mutable);
        if self.ownership == GeometryOwnershipType::ReadOnly {
            if let Some(d) = &self.data { self.data = Some(d.copy_for_eval()); }
            self.ownership = GeometryOwnershipType::Owned;
        }
        self.data.as_mut()
    }
    pub fn is_empty(&self) -> bool { self.data.is_none() }
    pub fn owns_direct_data(&self) -> bool { self.ownership == GeometryOwnershipType::Owned }
    pub fn ensure_owns_direct_data(&mut self) { debug_assert!(self.mutable);
        if self.ownership != GeometryOwnershipType::Owned {
            if let Some(d) = &self.data { self.data = Some(d.copy_for_eval()); }
            self.ownership = GeometryOwnershipType::Owned;
        } }
    pub fn count_memory(&self, memory: &mut usize) {
        if let Some(d) = &self.data { *memory += d.memory_bytes(); }
    }

}

#[cfg(test)] mod tests { use super::*;
    #[test] fn cow_and_release() {
        let mut c = VolumeComponent::with_data(
            Volume { grid_names: vec!["density".into()], voxel_count: 8 },
            GeometryOwnershipType::ReadOnly);
        assert!(c.has_volume() && !c.owns_direct_data());
        c.get_for_write().unwrap().voxel_count = 16;
        assert!(c.owns_direct_data());
        assert_eq!(c.copy().get().unwrap().voxel_count, 16);
        let mut m = VolumeComponent::new(); m.count_memory(&mut 0);
        assert!(c.release().is_some() && !c.has_volume());
    } }
