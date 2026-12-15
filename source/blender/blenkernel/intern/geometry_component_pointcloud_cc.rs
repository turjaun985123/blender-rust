//! Rust port of upstream Blender file `source/blender/blenkernel/intern/geometry_component_pointcloud.cc` (commit 7d892b4e).
//! Self-contained: the payload data type and ownership bookkeeping that
//! upstream borrows from neighbouring modules are modelled locally.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_component_pointcloud.cc";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written";

/// Whether the component owns its payload or merely references it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryOwnershipType { #[default] Owned, ReadOnly }


/// Minimal point-cloud payload.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloud { pub positions: Vec<[f32; 3]> }
impl PointCloud {
    pub fn copy_for_eval(&self) -> Self { self.clone() }
    pub fn memory_bytes(&self) -> usize { self.positions.len() * 12 }
    pub fn points_num(&self) -> usize { self.positions.len() }
}
/// Geometry component holding an optional `PointCloud` payload.
#[derive(Clone, Debug, Default)]
pub struct PointCloudComponent {
    data: Option<PointCloud>,
    ownership: GeometryOwnershipType,
    mutable: bool,
    expired: bool,
}
impl PointCloudComponent {
    pub fn new() -> Self { Self { mutable: true, ..Self::default() } }
    pub fn with_data(data: PointCloud, ownership: GeometryOwnershipType) -> Self {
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
    pub fn has_pointcloud(&self) -> bool { self.data.is_some() }
    pub fn replace(&mut self, data: Option<PointCloud>, ownership: GeometryOwnershipType) {
        debug_assert!(self.mutable);
        self.clear();
        self.data = data;
        self.ownership = ownership;
    }
    pub fn release(&mut self) -> Option<PointCloud> {
        debug_assert!(self.mutable);
        self.data.take()
    }
    pub fn get(&self) -> Option<&PointCloud> { self.data.as_ref() }
    /// Mutable access; a read-only payload is first copied (copy-on-write).
    pub fn get_for_write(&mut self) -> Option<&mut PointCloud> {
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
    /// Attribute access is available exactly when a payload is present;
    /// the accessor function tables live with the payload type upstream.
    pub fn attributes(&self) -> Option<&PointCloud> { self.data.as_ref() }
    pub fn attributes_for_write(&mut self) -> Option<&mut PointCloud> { self.get_for_write() }

}

#[cfg(test)] mod tests { use super::*;
    #[test] fn lifecycle() {
        let mut c = PointCloudComponent::new();
        assert!(c.is_empty() && !c.has_pointcloud());
        c.replace(Some(PointCloud { positions: vec![[1.0, 2.0, 3.0]] }),
                  GeometryOwnershipType::Owned);
        assert_eq!(c.get().unwrap().points_num(), 1);
        let mut mem = 0; c.count_memory(&mut mem); assert_eq!(mem, 12);
        c.clear(); assert!(c.is_empty());
    } }
