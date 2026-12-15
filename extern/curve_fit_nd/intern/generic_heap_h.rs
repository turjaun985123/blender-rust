//! Rust mirror of `extern/curve_fit_nd/intern/generic_heap.h`.
//! Upstream: Curve-Fit-nD, BSD-3-Clause, Copyright (c) 2016 Blender
//! Foundation. Min-heap keyed by `f64`, payload `void*` in C becomes a
//! generic `T`; `HeapNode*` handles become stable [`HeapNodeId`]s so
//! update/remove need no raw pointers. The implementation lives in the
//! mirror of generic_heap.c; this header fixes the public surface.
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/intern/generic_heap.h";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

/// Opaque node handle (C: `HeapNode *`). Valid until removed/popped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HeapNodeId(pub u64);
/// Callback invoked on payloads when clearing/freeing (C: `HeapFreeFP`).
pub type HeapFreeFn<T> = fn(T);

/// Public heap API exactly as declared in the C header.
pub trait HeapApi<T> {
    fn heap_new(tot_reserve: u32) -> Self where Self: Sized;
    fn heap_is_empty(&self) -> bool;
    fn heap_size(&self) -> u32;
    fn heap_insert(&mut self, value: f64, ptr: T) -> HeapNodeId;
    /// Insert if `node` is `None`, else update value+payload in place.
    fn heap_insert_or_update(&mut self, node: &mut Option<HeapNodeId>, value: f64, ptr: T);
    fn heap_top(&self) -> Option<HeapNodeId>;
    fn heap_top_value(&self) -> Option<f64>;
    fn heap_popmin(&mut self) -> Option<T>;
    fn heap_remove(&mut self, node: HeapNodeId) -> Option<T>;
    fn heap_node_value(&self, node: HeapNodeId) -> Option<f64>;
    fn heap_node_value_update(&mut self, node: HeapNodeId, value: f64);
    fn heap_node_value_update_ptr(&mut self, node: HeapNodeId, value: f64, ptr: T);
    fn heap_clear(&mut self, ptr_free: Option<HeapFreeFn<T>>);
}
/// Names of the C entry points, for FFI/documentation cross-reference.
pub const C_ENTRY_POINTS: &[&str] = &[
    "HEAP_new", "HEAP_is_empty", "HEAP_free", "HEAP_node_ptr", "HEAP_remove",
    "HEAP_insert", "HEAP_insert_or_update", "HEAP_popmin", "HEAP_clear",
    "HEAP_size", "HEAP_top", "HEAP_top_value", "HEAP_node_value_update",
    "HEAP_node_value_update_ptr", "HEAP_node_value"];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn surface() { assert_eq!(C_ENTRY_POINTS.len(), 15);
        assert_ne!(HeapNodeId(1), HeapNodeId(2)); } }
