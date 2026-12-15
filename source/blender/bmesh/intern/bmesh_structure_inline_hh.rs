//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_structure_inline.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Disk-cycle navigation. Upstream pointers become indices into the
//! caller's element arenas (`VertId`/`EdgeId`); a null link is `None`.
//! The `_safe` variants return `None` for a vertex the edge does not use,
//! the plain variants assert membership exactly like the upstream macros.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_structure_inline.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type VertId = usize;
pub type EdgeId = usize;

/// One entry of a disk cycle: the neighbouring edges around one endpoint
/// of the owning edge (`BMDiskLink`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskLink {
    pub next: Option<EdgeId>,
    pub prev: Option<EdgeId>,
}

/// The edge fields this header touches (`BMEdge` subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub v1: VertId,
    pub v2: VertId,
    pub v1_disk_link: DiskLink,
    pub v2_disk_link: DiskLink,
}

impl Edge {
    pub fn new(v1: VertId, v2: VertId) -> Self {
        Self { v1, v2, v1_disk_link: DiskLink::default(), v2_disk_link: DiskLink::default() }
    }
    /// Whether `v` is one of this edge's endpoints (`BM_vert_in_edge`).
    pub fn uses_vert(&self, v: VertId) -> bool {
        v == self.v1 || v == self.v2
    }
}

/// `bmesh_disk_edge_link_from_vert`: the disk link belonging to endpoint `v`.
/// Panics in debug builds when `v` is not an endpoint, as upstream asserts.
pub fn bmesh_disk_edge_link_from_vert(edge: &Edge, v: VertId) -> &DiskLink {
    debug_assert!(edge.uses_vert(v));
    if v == edge.v2 { &edge.v2_disk_link } else { &edge.v1_disk_link }
}

/// Mutable form of [`bmesh_disk_edge_link_from_vert`], for cycle surgery.
pub fn bmesh_disk_edge_link_from_vert_mut(edge: &mut Edge, v: VertId) -> &mut DiskLink {
    debug_assert!(edge.uses_vert(v));
    if v == edge.v2 { &mut edge.v2_disk_link } else { &mut edge.v1_disk_link }
}

/// `bmesh_disk_edge_next_safe`: next edge in `v`'s disk cycle, or `None`
/// when `v` is not an endpoint of `edge`.
pub fn bmesh_disk_edge_next_safe(edge: &Edge, v: VertId) -> Option<EdgeId> {
    if v == edge.v1 {
        edge.v1_disk_link.next
    } else if v == edge.v2 {
        edge.v2_disk_link.next
    } else {
        None
    }
}

/// `bmesh_disk_edge_prev_safe`: previous edge in `v`'s disk cycle.
pub fn bmesh_disk_edge_prev_safe(edge: &Edge, v: VertId) -> Option<EdgeId> {
    if v == edge.v1 {
        edge.v1_disk_link.prev
    } else if v == edge.v2 {
        edge.v2_disk_link.prev
    } else {
        None
    }
}

/// `bmesh_disk_edge_next` (`BM_DISK_EDGE_NEXT`): caller guarantees `v`
/// is an endpoint and the cycle is linked.
pub fn bmesh_disk_edge_next(edge: &Edge, v: VertId) -> EdgeId {
    debug_assert!(edge.uses_vert(v));
    bmesh_disk_edge_link_from_vert(edge, v).next.expect("disk cycle not linked")
}

/// `bmesh_disk_edge_prev` (`BM_DISK_EDGE_PREV`).
pub fn bmesh_disk_edge_prev(edge: &Edge, v: VertId) -> EdgeId {
    debug_assert!(edge.uses_vert(v));
    bmesh_disk_edge_link_from_vert(edge, v).prev.expect("disk cycle not linked")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linked_edge() -> Edge {
        // Edge 7 between verts 1 and 2; around 1 its neighbours are 8/6,
        // around 2 they are 9/5.
        let mut e = Edge::new(1, 2);
        e.v1_disk_link = DiskLink { next: Some(8), prev: Some(6) };
        e.v2_disk_link = DiskLink { next: Some(9), prev: Some(5) };
        e
    }

    #[test]
    fn link_selected_by_endpoint() {
        let e = linked_edge();
        assert_eq!(bmesh_disk_edge_link_from_vert(&e, 1).next, Some(8));
        assert_eq!(bmesh_disk_edge_link_from_vert(&e, 2).next, Some(9));
    }

    #[test]
    fn safe_variants_reject_foreign_vert() {
        let e = linked_edge();
        assert_eq!(bmesh_disk_edge_next_safe(&e, 3), None);
        assert_eq!(bmesh_disk_edge_prev_safe(&e, 3), None);
        assert_eq!(bmesh_disk_edge_next_safe(&e, 2), Some(9));
        assert_eq!(bmesh_disk_edge_prev_safe(&e, 1), Some(6));
    }

    #[test]
    fn plain_variants_follow_cycle() {
        let e = linked_edge();
        assert_eq!(bmesh_disk_edge_next(&e, 1), 8);
        assert_eq!(bmesh_disk_edge_prev(&e, 2), 5);
    }

    #[test]
    fn mutable_link_writes_through() {
        let mut e = linked_edge();
        bmesh_disk_edge_link_from_vert_mut(&mut e, 2).next = Some(11);
        assert_eq!(e.v2_disk_link.next, Some(11));
        assert_eq!(e.v1_disk_link.next, Some(8));
    }
}
