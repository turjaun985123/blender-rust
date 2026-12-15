//! Rust port of upstream Blender file `source/blender/blenkernel/intern/geometry_component_grease_pencil.cc` (commit 7d892b4e).
//! Self-contained: the payload data type and ownership bookkeeping that
//! upstream borrows from neighbouring modules are modelled locally.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/geometry_component_grease_pencil.cc";
pub const ORIGINAL_LINES: u32 = 126;
pub const STATUS: &str = "written";

/// Whether the component owns its payload or merely references it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryOwnershipType { #[default] Owned, ReadOnly }


/// Minimal grease-pencil payload: layer names in stack order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GreasePencil { pub layer_names: Vec<String> }
impl GreasePencil {
    pub fn copy_for_eval(&self) -> Self { self.clone() }
    pub fn memory_bytes(&self) -> usize { self.layer_names.iter().map(|n| n.len()).sum() }
}
/// Geometry component holding an optional `GreasePencil` payload.
#[derive(Clone, Debug, Default)]
pub struct GreasePencilComponent {
    data: Option<GreasePencil>,
    ownership: GeometryOwnershipType,
    mutable: bool,
    expired: bool,
}
impl GreasePencilComponent {
    pub fn new() -> Self { Self { mutable: true, ..Self::default() } }
    pub fn with_data(data: GreasePencil, ownership: GeometryOwnershipType) -> Self {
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
    pub fn has_grease_pencil(&self) -> bool { self.data.is_some() }
    pub fn replace(&mut self, data: Option<GreasePencil>, ownership: GeometryOwnershipType) {
        debug_assert!(self.mutable);
        self.clear();
        self.data = data;
        self.ownership = ownership;
    }
    pub fn release(&mut self) -> Option<GreasePencil> {
        debug_assert!(self.mutable);
        self.data.take()
    }
    pub fn get(&self) -> Option<&GreasePencil> { self.data.as_ref() }
    /// Mutable access; a read-only payload is first copied (copy-on-write).
    pub fn get_for_write(&mut self) -> Option<&mut GreasePencil> {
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
    /// Attribute access is available exactly when a payload is present;
    /// the accessor function tables live with the payload type upstream.
    pub fn attributes(&self) -> Option<&GreasePencil> { self.data.as_ref() }
    pub fn attributes_for_write(&mut self) -> Option<&mut GreasePencil> { self.get_for_write() }

}

#[cfg(test)] mod tests { use super::*;
    #[test] fn ensure_owns_copies_readonly() {
        let mut c = GreasePencilComponent::with_data(
            GreasePencil { layer_names: vec!["Lines".into()] },
            GeometryOwnershipType::ReadOnly);
        c.ensure_owns_direct_data();
        assert!(c.owns_direct_data() && c.has_grease_pencil());
        assert!(c.attributes().is_some());
        c.clear(); assert!(c.is_empty() && c.attributes().is_none());
    } }
