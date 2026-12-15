//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_query_inline.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Inline topological predicates. Elements are indices into caller arenas;
//! each predicate takes the few fields it reads, so no mesh type is needed.
//! Radial neighbours are passed as the loop ids reached through
//! `radial_next`, mirroring the upstream pointer chasing.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_query_inline.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 151;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type VertId = usize;
pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

/// Edge fields read by these predicates (`BMEdge` subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub v1: VertId,
    pub v2: VertId,
    /// Any loop using this edge; `None` for a wire edge.
    pub loop_: Option<LoopId>,
    /// Disk neighbours, for the wire-endpoint test.
    pub disk_next_v1: Option<EdgeId>,
    pub disk_next_v2: Option<EdgeId>,
}

/// Loop fields read by these predicates (`BMLoop` subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loop {
    pub v: VertId,
    pub e: EdgeId,
    pub f: FaceId,
    pub next: LoopId,
    pub prev: LoopId,
    pub radial_next: LoopId,
}

/// `BM_vert_in_edge`: is `v` an endpoint of `e`?
pub fn bm_vert_in_edge(e: &Edge, v: VertId) -> bool {
    v == e.v1 || v == e.v2
}

/// `BM_edge_in_loop`: does loop `l` (whose predecessor uses `prev_e`) use `e`?
pub fn bm_edge_in_loop(e: EdgeId, l: &Loop, prev_e: EdgeId) -> bool {
    l.e == e || prev_e == e
}

/// `BM_verts_in_edge`: are `v1`/`v2` exactly the endpoints of `e`, any order?
pub fn bm_verts_in_edge(v1: VertId, v2: VertId, e: &Edge) -> bool {
    (e.v1 == v1 && e.v2 == v2) || (e.v1 == v2 && e.v2 == v1)
}

/// `BM_edge_other_vert`: the endpoint of `e` that is not `v`.
pub fn bm_edge_other_vert(e: &Edge, v: VertId) -> Option<VertId> {
    if e.v1 == v {
        Some(e.v2)
    } else if e.v2 == v {
        Some(e.v1)
    } else {
        None
    }
}

/// `BM_edge_is_wire`: no faces attached.
pub fn bm_edge_is_wire(e: &Edge) -> bool {
    e.loop_.is_none()
}

/// `BM_edge_is_manifold` (fast path): exactly two face users.
/// `radial_next`/`radial_next_next` are the loop ids reached from `e.loop_`
/// by one and two radial steps.
pub fn bm_edge_is_manifold(e: &Edge, radial_next: LoopId, radial_next_next: LoopId) -> bool {
    match e.loop_ {
        Some(l) => radial_next != l && radial_next_next == l,
        None => false,
    }
}

/// `BM_edge_is_contiguous`: manifold, and both faces wind the same way
/// (`other_v` is the vertex of the radially-next loop, `loop_v` of `e.loop_`).
pub fn bm_edge_is_contiguous(
    e: &Edge,
    radial_next: LoopId,
    radial_next_next: LoopId,
    loop_v: VertId,
    other_v: VertId,
) -> bool {
    match e.loop_ {
        Some(l) => radial_next != l && radial_next_next == l && other_v != loop_v,
        None => false,
    }
}

/// `BM_edge_is_boundary` (fast path): exactly one face user.
pub fn bm_edge_is_boundary(e: &Edge, radial_next: LoopId) -> bool {
    match e.loop_ {
        Some(l) => radial_next == l,
        None => false,
    }
}

/// `BM_loop_is_adjacent`: neighbours within the same face. Caller guarantees
/// both loops share a face and differ, as upstream asserts.
pub fn bm_loop_is_adjacent(l_a: &Loop, l_b: LoopId) -> bool {
    debug_assert_ne!(l_b, usize::MAX);
    l_b == l_a.next || l_b == l_a.prev
}

/// `BM_loop_is_manifold`: the radial cycle through `l` has length two.
pub fn bm_loop_is_manifold(l: LoopId, radial_next: LoopId, radial_next_next: LoopId) -> bool {
    l != radial_next && l == radial_next_next
}

/// `BM_vert_is_wire_endpoint`: `v` has a single incident edge and it is wire.
/// `v_edge` is `(edge id, edge)` for the vertex's disk-cycle head, if any;
/// the edge's disk link for `v` must point back at itself.
pub fn bm_vert_is_wire_endpoint(v: VertId, v_edge: Option<(EdgeId, &Edge)>) -> bool {
    match v_edge {
        Some((id, e)) if e.loop_.is_none() => {
            let next = if v == e.v2 { e.disk_next_v2 } else { e.disk_next_v1 };
            next == Some(id)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(v1: VertId, v2: VertId, loop_: Option<LoopId>) -> Edge {
        Edge { v1, v2, loop_, disk_next_v1: None, disk_next_v2: None }
    }

    #[test]
    fn membership_and_other_vert() {
        let e = edge(3, 5, None);
        assert!(bm_vert_in_edge(&e, 5));
        assert!(!bm_vert_in_edge(&e, 4));
        assert!(bm_verts_in_edge(5, 3, &e));
        assert!(!bm_verts_in_edge(3, 3, &e));
        assert_eq!(bm_edge_other_vert(&e, 3), Some(5));
        assert_eq!(bm_edge_other_vert(&e, 9), None);
    }

    #[test]
    fn wire_boundary_manifold() {
        let wire = edge(0, 1, None);
        assert!(bm_edge_is_wire(&wire));
        assert!(!bm_edge_is_boundary(&wire, 0));
        assert!(!bm_edge_is_manifold(&wire, 0, 0));

        let boundary = edge(0, 1, Some(7));
        assert!(bm_edge_is_boundary(&boundary, 7));
        assert!(!bm_edge_is_manifold(&boundary, 7, 7));

        let manifold = edge(0, 1, Some(7));
        assert!(bm_edge_is_manifold(&manifold, 8, 7));
        assert!(!bm_edge_is_boundary(&manifold, 8));
        // Three face users: radial cycle does not close after two steps.
        assert!(!bm_edge_is_manifold(&manifold, 8, 9));
    }

    #[test]
    fn contiguous_needs_opposite_loop_verts() {
        let e = edge(0, 1, Some(7));
        assert!(bm_edge_is_contiguous(&e, 8, 7, 0, 1));
        assert!(!bm_edge_is_contiguous(&e, 8, 7, 0, 0));
    }

    #[test]
    fn loop_predicates() {
        let l = Loop { v: 0, e: 2, f: 0, next: 1, prev: 3, radial_next: 4 };
        assert!(bm_edge_in_loop(2, &l, 9));
        assert!(bm_edge_in_loop(9, &l, 9));
        assert!(!bm_edge_in_loop(5, &l, 9));
        assert!(bm_loop_is_adjacent(&l, 3));
        assert!(!bm_loop_is_adjacent(&l, 2));
        assert!(bm_loop_is_manifold(0, 4, 0));
        assert!(!bm_loop_is_manifold(0, 0, 0));
    }

    #[test]
    fn wire_endpoint() {
        let mut e = edge(0, 1, None);
        e.disk_next_v1 = Some(4);
        e.disk_next_v2 = Some(6);
        assert!(bm_vert_is_wire_endpoint(0, Some((4, &e))));
        assert!(!bm_vert_is_wire_endpoint(1, Some((4, &e))));
        assert!(!bm_vert_is_wire_endpoint(0, None));
        let faced = edge(0, 1, Some(0));
        assert!(!bm_vert_is_wire_endpoint(0, Some((4, &faced))));
    }
}
