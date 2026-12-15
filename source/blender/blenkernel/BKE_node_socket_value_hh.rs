//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_node_socket_value.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! `SocketValueVariant`: type-erased socket value holding a single
//! value, a field, a list, or a volume grid, with conversions.
//! Omissions: CPPType-driven generic conversions, GField/GVolumeGrid
//! internals (opaque payloads), small-buffer Any storage (boxed here).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_node_socket_value.hh";
pub const ORIGINAL_LINES: u32 = 434;
pub const STATUS: &str = "written-partial";


use std::any::Any;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SocketValueStorageKind { Single = 0, Field = 1, List = 2, Grid = 3 }

/// Opaque field payload (upstream `fn::GField`).
#[derive(Clone, Debug, Default)]
pub struct GField { pub type_name: String, pub is_context_dependent: bool }
/// Opaque volume-grid payload.
#[derive(Clone, Debug, Default)]
pub struct GVolumeGrid { pub type_name: String }

enum Storage {
    Empty,
    Single(Box<dyn Any>),
    Field(GField),
    List(Vec<SocketValueVariant>),
    Grid(GVolumeGrid),
}

pub struct SocketValueVariant {
    storage: Storage,
    type_name: String,
    owns_direct_data: bool,
}
impl Default for SocketValueVariant { fn default() -> Self { Self::new() } }
impl SocketValueVariant {
    pub fn new() -> Self { Self { storage: Storage::Empty, type_name: String::new(), owns_direct_data: true } }
    pub fn from_single<T: 'static>(type_name: &str, value: T) -> Self {
        Self { storage: Storage::Single(Box::new(value)), type_name: type_name.into(), owns_direct_data: true }
    }
    pub fn from_field(field: GField) -> Self {
        let t = field.type_name.clone();
        Self { storage: Storage::Field(field), type_name: t, owns_direct_data: true }
    }
    pub fn from_list(type_name: &str, items: Vec<SocketValueVariant>) -> Self {
        Self { storage: Storage::List(items), type_name: type_name.into(), owns_direct_data: true }
    }
    pub fn from_grid(grid: GVolumeGrid) -> Self {
        let t = grid.type_name.clone();
        Self { storage: Storage::Grid(grid), type_name: t, owns_direct_data: true }
    }
    pub fn storage_kind(&self) -> Option<SocketValueStorageKind> {
        match self.storage {
            Storage::Empty => None,
            Storage::Single(_) => Some(SocketValueStorageKind::Single),
            Storage::Field(_) => Some(SocketValueStorageKind::Field),
            Storage::List(_) => Some(SocketValueStorageKind::List),
            Storage::Grid(_) => Some(SocketValueStorageKind::Grid),
        }
    }
    pub fn is_single(&self) -> bool { matches!(self.storage, Storage::Single(_)) }
    pub fn is_field(&self) -> bool { matches!(self.storage, Storage::Field(_)) }
    pub fn is_list(&self) -> bool { matches!(self.storage, Storage::List(_)) }
    pub fn is_volume_grid(&self) -> bool { matches!(self.storage, Storage::Grid(_)) }
    pub fn is_context_dependent_field(&self) -> bool {
        matches!(&self.storage, Storage::Field(f) if f.is_context_dependent)
    }
    pub fn type_name(&self) -> &str { &self.type_name }
    pub fn get<T: 'static>(&self) -> Option<&T> {
        match &self.storage { Storage::Single(v) => v.downcast_ref::<T>(), _ => None }
    }
    pub fn get_mut<T: 'static>(&mut self) -> Option<&mut T> {
        match &mut self.storage { Storage::Single(v) => v.downcast_mut::<T>(), _ => None }
    }
    pub fn extract<T: 'static>(mut self) -> Option<T> {
        match std::mem::replace(&mut self.storage, Storage::Empty) {
            Storage::Single(v) => v.downcast::<T>().ok().map(|b| *b),
            _ => None,
        }
    }
    pub fn emplace<T: 'static>(&mut self, type_name: &str, value: T) {
        *self = Self::from_single(type_name, value);
    }
    /// Convert via a caller-supplied converter when types differ.
    pub fn try_convert(&mut self, target_type: &str,
                       convert: &dyn Fn(&SocketValueVariant) -> Option<SocketValueVariant>) -> bool {
        if self.type_name == target_type { return true; }
        match convert(self) { Some(v) => { *self = v; true } None => false }
    }
    pub fn ensure_type(&mut self, target_type: &str,
                       convert: &dyn Fn(&SocketValueVariant) -> Option<SocketValueVariant>) {
        let _ = self.try_convert(target_type, convert);
    }
    pub fn list_len(&self) -> usize {
        match &self.storage { Storage::List(items) => items.len(), _ => 0 }
    }
    pub fn owns_direct_data(&self) -> bool { self.owns_direct_data }
    pub fn ensure_owns_direct_data(&mut self) { self.owns_direct_data = true; }
    /// Rough memory accounting (upstream `count_memory`).
    pub fn count_memory(&self) -> usize {
        match &self.storage {
            Storage::Empty => 0,
            Storage::Single(_) => 32,
            Storage::Field(_) | Storage::Grid(_) => 64,
            Storage::List(items) => items.iter().map(|i| i.count_memory()).sum::<usize>() + 24,
        }
    }
}
/// Storage kind a Rust type maps to for socket values.
pub fn to_storage_type(type_name: &str) -> SocketValueStorageKind {
    if type_name.ends_with("Field") { SocketValueStorageKind::Field }
    else if type_name.ends_with("Grid") { SocketValueStorageKind::Grid }
    else if type_name.starts_with("List") { SocketValueStorageKind::List }
    else { SocketValueStorageKind::Single }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn single_roundtrip() {
    let mut v = SocketValueVariant::from_single("Float", 1.5f32);
    assert!(v.is_single()); assert_eq!(v.get::<f32>(), Some(&1.5));
    *v.get_mut::<f32>().unwrap() = 2.0;
    assert_eq!(v.extract::<f32>(), Some(2.0));
} }
