//! Rust port of upstream Blender file `source/blender/blenkernel/intern/geometry_component_instances.cc` (commit 7d892b4e).
//! Self-contained: the payload data type and ownership bookkeeping that
//! upstream borrows from neighbouring modules are modelled locally.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_component_instances.cc";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written";

/// Whether the component owns its payload or merely references it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryOwnershipType { #[default] Owned, ReadOnly }


/// Minimal instances payload: one 4x4 transform (column-major) and one
/// reference handle per instance.
#[derive(Clone, Debug, PartialEq)]
pub struct Instances {
    pub transforms: Vec<[[f32; 4]; 4]>,
    pub reference_handles: Vec<i32>,
    pub owns_direct: bool,
}
impl Default for Instances {
    fn default() -> Self { Self { transforms: Vec::new(), reference_handles: Vec::new(), owns_direct: true } }
}
impl Instances {
    pub fn copy_for_eval(&self) -> Self { self.clone() }
    pub fn instances_num(&self) -> usize { self.transforms.len() }
    pub fn owns_direct_data(&self) -> bool { self.owns_direct }
    pub fn ensure_owns_direct_data(&mut self) { self.owns_direct = true; }
    pub fn memory_bytes(&self) -> usize { self.transforms.len() * 64 + self.reference_handles.len() * 4 }
}
/// Geometry component holding an optional `Instances` payload.
#[derive(Clone, Debug, Default)]
pub struct InstancesComponent {
    data: Option<Instances>,
    ownership: GeometryOwnershipType,
    mutable: bool,
    expired: bool,
}
impl InstancesComponent {
    pub fn new() -> Self { Self { mutable: true, ..Self::default() } }
    pub fn with_data(data: Instances, ownership: GeometryOwnershipType) -> Self {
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
    pub fn has_instances(&self) -> bool { self.data.is_some() }
    pub fn replace(&mut self, data: Option<Instances>, ownership: GeometryOwnershipType) {
        debug_assert!(self.mutable);
        self.clear();
        self.data = data;
        self.ownership = ownership;
    }
    pub fn release(&mut self) -> Option<Instances> {
        debug_assert!(self.mutable);
        self.data.take()
    }
    pub fn get(&self) -> Option<&Instances> { self.data.as_ref() }
    /// Mutable access; a read-only payload is first copied (copy-on-write).
    pub fn get_for_write(&mut self) -> Option<&mut Instances> {
        debug_assert!(self.mutable);
        if self.ownership == GeometryOwnershipType::ReadOnly {
            if let Some(d) = &self.data { self.data = Some(d.copy_for_eval()); }
            self.ownership = GeometryOwnershipType::Owned;
        }
        self.data.as_mut()
    }
    pub fn is_empty(&self) -> bool { self.data.as_ref().map_or(true, |d| d.instances_num() == 0) }
    pub fn owns_direct_data(&self) -> bool { self.data.as_ref().map_or(true, |d| d.owns_direct_data()) }
    pub fn ensure_owns_direct_data(&mut self) { if let Some(d) = &mut self.data { d.ensure_owns_direct_data(); } }
    pub fn count_memory(&self, memory: &mut usize) {
        if let Some(d) = &self.data { *memory += d.memory_bytes(); }
    }
    /// Attribute access is available exactly when a payload is present;
    /// the accessor function tables live with the payload type upstream.
    pub fn attributes(&self) -> Option<&Instances> { self.data.as_ref() }
    pub fn attributes_for_write(&mut self) -> Option<&mut Instances> { self.get_for_write() }

}

#[cfg(test)] mod tests { use super::*;
    #[test] fn empty_and_ownership_delegate_to_payload() {
        let mut c = InstancesComponent::new();
        assert!(c.is_empty() && c.owns_direct_data()); // no payload: upstream returns true
        let mut inst = Instances::default(); inst.owns_direct = false;
        c.replace(Some(inst), GeometryOwnershipType::Owned);
        assert!(c.is_empty() && !c.owns_direct_data());
        c.ensure_owns_direct_data(); assert!(c.owns_direct_data());
        c.get_for_write().unwrap().transforms.push([[0.0; 4]; 4]);
        assert!(!c.is_empty());
    } }
