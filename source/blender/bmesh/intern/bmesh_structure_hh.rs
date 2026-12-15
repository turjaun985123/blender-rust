//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_structure.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Declarations for the lowest-level cycle manipulation. These should not
//! be used directly outside bmesh internals. The inline disk navigation
//! re-exported upstream lives in `bmesh_structure_inline_hh.rs`; the
//! implementation is `bmesh_structure_cc.rs`. Elements are arena indices.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_structure.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 169;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type VertId = usize;
pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

/// The structure operations, grouped as upstream groups them. A mesh type
/// implementing this trait owns the three cycles (disk, radial, loop).
pub trait BMeshStructure {
    /* Loop cycle */
    /// `bmesh_loop_validate`: face loop cycle closes in both directions.
    fn bmesh_loop_validate(&self, f: FaceId) -> bool;

    /* Disk cycle */
    /// `bmesh_disk_edge_append`: link `e` into `v`'s disk cycle.
    fn bmesh_disk_edge_append(&mut self, e: EdgeId, v: VertId);
    /// `bmesh_disk_edge_remove`: unlink `e` from `v`'s disk cycle.
    fn bmesh_disk_edge_remove(&mut self, e: EdgeId, v: VertId);
    /// `bmesh_disk_edge_next_safe`: `None` if `v` is not an endpoint.
    fn bmesh_disk_edge_next_safe(&self, e: EdgeId, v: VertId) -> Option<EdgeId>;
    /// `bmesh_disk_edge_prev_safe`.
    fn bmesh_disk_edge_prev_safe(&self, e: EdgeId, v: VertId) -> Option<EdgeId>;
    /// `bmesh_disk_edge_next`: caller guarantees endpoint membership.
    fn bmesh_disk_edge_next(&self, e: EdgeId, v: VertId) -> EdgeId;
    /// `bmesh_disk_edge_prev`.
    fn bmesh_disk_edge_prev(&self, e: EdgeId, v: VertId) -> EdgeId;
    /// `bmesh_disk_facevert_count_at_most`: incident faces, capped.
    fn bmesh_disk_facevert_count_at_most(&self, v: VertId, count_max: i32) -> i32;
    /// `bmesh_disk_facevert_count`: loops using `v` (incident faces).
    fn bmesh_disk_facevert_count(&self, v: VertId) -> i32;
    /// `bmesh_disk_faceedge_find_first`: first disk edge from `e` with a
    /// loop of `v`, as the edge that loop uses.
    fn bmesh_disk_faceedge_find_first(&self, e: EdgeId, v: VertId) -> Option<EdgeId>;
    /// `bmesh_disk_faceloop_find_first`: like the above, returning the loop
    /// (avoids a second call for loop/face iteration).
    fn bmesh_disk_faceloop_find_first(&self, e: EdgeId, v: VertId) -> Option<LoopId>;
    /// `bmesh_disk_faceloop_find_first_visible`: ignores hidden faces.
    fn bmesh_disk_faceloop_find_first_visible(&self, e: EdgeId, v: VertId) -> Option<LoopId>;
    /// `bmesh_disk_faceedge_find_next`.
    fn bmesh_disk_faceedge_find_next(&self, e: EdgeId, v: VertId) -> EdgeId;

    /* Radial cycle */
    /// `bmesh_radial_loop_append`: link `l` into `e`'s radial cycle.
    fn bmesh_radial_loop_append(&mut self, e: EdgeId, l: LoopId);
    /// `bmesh_radial_loop_remove`: unlink `l`, updating `e`'s cycle head.
    fn bmesh_radial_loop_remove(&mut self, e: EdgeId, l: LoopId);
    /// `bmesh_radial_loop_unlink`: radial unlink only, edge untouched.
    fn bmesh_radial_loop_unlink(&mut self, l: LoopId);
    /// `bmesh_radial_facevert_count_at_most`, capped at `count_max`.
    fn bmesh_radial_facevert_count_at_most(&self, l: LoopId, v: VertId, count_max: i32) -> i32;
    /// `bmesh_radial_facevert_count`: times `v` appears around the edge.
    fn bmesh_radial_facevert_count(&self, l: LoopId, v: VertId) -> i32;
    /// `bmesh_radial_facevert_check`: quicker `count != 0`.
    fn bmesh_radial_facevert_check(&self, l: LoopId, v: VertId) -> bool;
    /// `bmesh_radial_faceloop_find_first`: first loop of `v` in the cycle.
    fn bmesh_radial_faceloop_find_first(&self, l: LoopId, v: VertId) -> Option<LoopId>;
    /// `bmesh_radial_faceloop_find_next`.
    fn bmesh_radial_faceloop_find_next(&self, l: LoopId, v: VertId) -> LoopId;
    /// `bmesh_radial_faceloop_find_vert`. Declared upstream but defined
    /// nowhere in the tree at this commit; kept for interface parity.
    fn bmesh_radial_faceloop_find_vert(&self, f: FaceId, v: VertId) -> Option<LoopId>;
    /// `bmesh_radial_validate`.
    fn bmesh_radial_validate(&self, radlen: i32, l: LoopId) -> bool;

    /* Edge utilities */
    /// `bmesh_disk_vert_swap`: repoint `e` from `v_src` to `v_dst`.
    fn bmesh_disk_vert_swap(&mut self, e: EdgeId, v_dst: VertId, v_src: VertId);
    /// `bmesh_edge_vert_swap`: swap including connected loops; caller must
    /// have set up a consistent state first.
    fn bmesh_edge_vert_swap(&mut self, e: EdgeId, v_dst: VertId, v_src: VertId);
    /// `bmesh_disk_vert_replace`: move `e` between disk cycles.
    fn bmesh_disk_vert_replace(&mut self, e: EdgeId, v_dst: VertId, v_src: VertId);
    /// `bmesh_disk_edge_exists`: an edge joining `v1` and `v2`, if any.
    fn bmesh_disk_edge_exists(&self, v1: VertId, v2: VertId) -> Option<EdgeId>;
    /// `bmesh_disk_validate`.
    fn bmesh_disk_validate(&self, len: i32, e: EdgeId, v: VertId) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal disk-cycle-only mesh proving the trait is implementable and
    /// the safe/unsafe navigation contract holds.
    #[derive(Default)]
    struct DiskMesh {
        // (v1, v2, disk links per endpoint)
        edges: Vec<(VertId, VertId, [Option<EdgeId>; 2], [Option<EdgeId>; 2])>,
        heads: Vec<Option<EdgeId>>,
    }

    impl BMeshStructure for DiskMesh {
        fn bmesh_loop_validate(&self, _f: FaceId) -> bool { false }
        fn bmesh_disk_edge_append(&mut self, e: EdgeId, v: VertId) {
            let slot = usize::from(self.edges[e].1 == v);
            match self.heads[v] {
                None => {
                    self.heads[v] = Some(e);
                    self.edges[e].2[slot] = Some(e);
                    self.edges[e].3[slot] = Some(e);
                }
                Some(head) => {
                    let hs = usize::from(self.edges[head].1 == v);
                    let prev = self.edges[head].3[hs].unwrap();
                    let ps = usize::from(self.edges[prev].1 == v);
                    self.edges[e].2[slot] = Some(head);
                    self.edges[e].3[slot] = Some(prev);
                    self.edges[head].3[hs] = Some(e);
                    self.edges[prev].2[ps] = Some(e);
                }
            }
        }
        fn bmesh_disk_edge_remove(&mut self, _e: EdgeId, _v: VertId) {}
        fn bmesh_disk_edge_next_safe(&self, e: EdgeId, v: VertId) -> Option<EdgeId> {
            if self.edges[e].0 == v {
                self.edges[e].2[0]
            } else if self.edges[e].1 == v {
                self.edges[e].2[1]
            } else {
                None
            }
        }
        fn bmesh_disk_edge_prev_safe(&self, e: EdgeId, v: VertId) -> Option<EdgeId> {
            if self.edges[e].0 == v {
                self.edges[e].3[0]
            } else if self.edges[e].1 == v {
                self.edges[e].3[1]
            } else {
                None
            }
        }
        fn bmesh_disk_edge_next(&self, e: EdgeId, v: VertId) -> EdgeId {
            self.bmesh_disk_edge_next_safe(e, v).expect("endpoint")
        }
        fn bmesh_disk_edge_prev(&self, e: EdgeId, v: VertId) -> EdgeId {
            self.bmesh_disk_edge_prev_safe(e, v).expect("endpoint")
        }
        fn bmesh_disk_facevert_count_at_most(&self, _v: VertId, _m: i32) -> i32 { 0 }
        fn bmesh_disk_facevert_count(&self, _v: VertId) -> i32 { 0 }
        fn bmesh_disk_faceedge_find_first(&self, _e: EdgeId, _v: VertId) -> Option<EdgeId> { None }
        fn bmesh_disk_faceloop_find_first(&self, _e: EdgeId, _v: VertId) -> Option<LoopId> { None }
        fn bmesh_disk_faceloop_find_first_visible(&self, _e: EdgeId, _v: VertId) -> Option<LoopId> { None }
        fn bmesh_disk_faceedge_find_next(&self, e: EdgeId, _v: VertId) -> EdgeId { e }
        fn bmesh_radial_loop_append(&mut self, _e: EdgeId, _l: LoopId) {}
        fn bmesh_radial_loop_remove(&mut self, _e: EdgeId, _l: LoopId) {}
        fn bmesh_radial_loop_unlink(&mut self, _l: LoopId) {}
        fn bmesh_radial_facevert_count_at_most(&self, _l: LoopId, _v: VertId, _m: i32) -> i32 { 0 }
        fn bmesh_radial_facevert_count(&self, _l: LoopId, _v: VertId) -> i32 { 0 }
        fn bmesh_radial_facevert_check(&self, _l: LoopId, _v: VertId) -> bool { false }
        fn bmesh_radial_faceloop_find_first(&self, _l: LoopId, _v: VertId) -> Option<LoopId> { None }
        fn bmesh_radial_faceloop_find_next(&self, l: LoopId, _v: VertId) -> LoopId { l }
        fn bmesh_radial_faceloop_find_vert(&self, _f: FaceId, _v: VertId) -> Option<LoopId> { None }
        fn bmesh_radial_validate(&self, _r: i32, _l: LoopId) -> bool { false }
        fn bmesh_disk_vert_swap(&mut self, _e: EdgeId, _d: VertId, _s: VertId) {}
        fn bmesh_edge_vert_swap(&mut self, _e: EdgeId, _d: VertId, _s: VertId) {}
        fn bmesh_disk_vert_replace(&mut self, _e: EdgeId, _d: VertId, _s: VertId) {}
        fn bmesh_disk_edge_exists(&self, v1: VertId, v2: VertId) -> Option<EdgeId> {
            self.edges.iter().position(|e| (e.0 == v1 && e.1 == v2) || (e.0 == v2 && e.1 == v1))
        }
        fn bmesh_disk_validate(&self, _len: i32, _e: EdgeId, _v: VertId) -> bool { false }
    }

    #[test]
    fn disk_cycle_walks_back_to_head() {
        let mut mesh = DiskMesh { edges: vec![], heads: vec![None; 4] };
        for (a, b) in [(0, 1), (0, 2), (0, 3)] {
            mesh.edges.push((a, b, [None; 2], [None; 2]));
            let e = mesh.edges.len() - 1;
            mesh.bmesh_disk_edge_append(e, a);
            mesh.bmesh_disk_edge_append(e, b);
        }
        let mut seen = Vec::new();
        let mut e = mesh.heads[0].unwrap();
        loop {
            seen.push(e);
            e = mesh.bmesh_disk_edge_next(e, 0);
            if e == mesh.heads[0].unwrap() {
                break;
            }
        }
        seen.sort_unstable();
        assert_eq!(seen, vec![0, 1, 2]);
        assert_eq!(mesh.bmesh_disk_edge_next_safe(0, 3), None);
        assert_eq!(mesh.bmesh_disk_edge_exists(3, 0), Some(2));
    }
}
