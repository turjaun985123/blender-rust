//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_marking.hh`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run.
//!
//! Selection/hiding API declarations. Element types come from
//! `bmesh_class.hh`; minimal index-addressed local copies keep this file
//! self-contained. Short functions are implemented here in miniature; the
//! full flushing/history logic is in `bmesh_marking_cc.rs`.

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_marking.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 232;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;

pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BM_ELEM_SEAM: u8 = 1 << 2;
pub const BM_ELEM_SMOOTH: u8 = 1 << 3;
pub const BM_ELEM_TAG: u8 = 1 << 4;
pub const BM_ELEM_SELECT_UV: u8 = 1 << 5;
pub const BM_ELEM_TAG_ALT: u8 = 1 << 6;
pub const BM_ELEM_INTERNAL_TAG: u8 = 1 << 7;

/// Scene select modes (`SCE_SELECT_*`).
pub const SCE_SELECT_VERTEX: i16 = 1 << 0;
pub const SCE_SELECT_EDGE: i16 = 1 << 1;
pub const SCE_SELECT_FACE: i16 = 1 << 2;

pub type Float3 = [f32; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMHeader {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
    pub api_flag: u8,
}

impl BMHeader {
    pub fn flag_test(&self, flag: u8) -> bool {
        self.hflag & flag != 0
    }
    pub fn flag_enable(&mut self, flag: u8) {
        self.hflag |= flag;
    }
    pub fn flag_disable(&mut self, flag: u8) {
        self.hflag &= !flag;
    }
    pub fn flag_set(&mut self, flag: u8, value: bool) {
        if value {
            self.flag_enable(flag);
        } else {
            self.flag_disable(flag);
        }
    }
}

/// A typed element reference (`BMElem *` plus its `htype`): index into the
/// matching `BMesh` vector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BMElem {
    pub htype: u8,
    pub index: usize,
}

impl BMElem {
    pub fn vert(index: usize) -> Self {
        Self {
            htype: BM_VERT,
            index,
        }
    }
    pub fn edge(index: usize) -> Self {
        Self {
            htype: BM_EDGE,
            index,
        }
    }
    pub fn face(index: usize) -> Self {
        Self {
            htype: BM_FACE,
            index,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BMVert {
    pub head: BMHeader,
    pub co: Float3,
    pub no: Float3,
}

#[derive(Clone, Debug, Default)]
pub struct BMEdge {
    pub head: BMHeader,
    pub v1: usize,
    pub v2: usize,
}

#[derive(Clone, Debug, Default)]
pub struct BMLoop {
    pub head: BMHeader,
    pub v: usize,
    pub e: usize,
    pub f: usize,
}

#[derive(Clone, Debug, Default)]
pub struct BMFace {
    pub head: BMHeader,
    pub loops: Vec<usize>,
    pub no: Float3,
    pub mat_nr: i16,
}

/// `BMEditSelection`: one entry of the selection history list. Upstream is
/// a doubly-linked list node; here history is a `Vec` in the same order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BMEditSelection {
    pub ele: BMElem,
    pub htype: u8,
}

impl BMEditSelection {
    pub fn new(ele: BMElem) -> Self {
        Self {
            ele,
            htype: ele.htype,
        }
    }
}

/// `BMSelectFlushFlag`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMSelectFlushFlag(pub u8);

impl BMSelectFlushFlag {
    pub const NONE: Self = Self(0);
    pub const RECALC_LEN_VERT: Self = Self(1 << 0);
    pub const RECALC_LEN_EDGE: Self = Self(1 << 1);
    pub const RECALC_LEN_FACE: Self = Self(1 << 2);
    /// Flush selection down, depending on the selection mode. Disabled by
    /// default as edge & face selection functions flush down themselves;
    /// selection logic must de-select before selecting, otherwise flushing
    /// down is needed.
    pub const DOWN: Self = Self(1 << 3);

    /// `BMSelectFlushFlag_All`.
    pub const ALL: Self = Self(
        Self::RECALC_LEN_VERT.0 | Self::RECALC_LEN_EDGE.0 | Self::RECALC_LEN_FACE.0,
    );
    /// `BMSelectFlushFlag_Default`.
    pub const DEFAULT: Self = Self::ALL;

    pub fn contains(self, other: BMSelectFlushFlag) -> bool {
        self.0 & other.0 != 0
    }
}

impl std::ops::BitOr for BMSelectFlushFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitAnd for BMSelectFlushFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

/// Minimal local `BMesh` with selection state.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub edges: Vec<BMEdge>,
    pub loops: Vec<BMLoop>,
    pub faces: Vec<BMFace>,
    pub totvertsel: i32,
    pub totedgesel: i32,
    pub totfacesel: i32,
    pub selectmode: i16,
    /// Selection history (`selected` listbase), oldest first.
    pub selected: Vec<BMEditSelection>,
    pub act_face: Option<usize>,
}

impl BMesh {
    pub fn header(&self, ele: BMElem) -> &BMHeader {
        match ele.htype {
            BM_VERT => &self.verts[ele.index].head,
            BM_EDGE => &self.edges[ele.index].head,
            BM_FACE => &self.faces[ele.index].head,
            _ => &self.loops[ele.index].head,
        }
    }

    pub fn header_mut(&mut self, ele: BMElem) -> &mut BMHeader {
        match ele.htype {
            BM_VERT => &mut self.verts[ele.index].head,
            BM_EDGE => &mut self.edges[ele.index].head,
            BM_FACE => &mut self.faces[ele.index].head,
            _ => &mut self.loops[ele.index].head,
        }
    }

    pub fn is_selected(&self, ele: BMElem) -> bool {
        self.header(ele).flag_test(BM_ELEM_SELECT)
    }

    pub fn is_hidden(&self, ele: BMElem) -> bool {
        self.header(ele).flag_test(BM_ELEM_HIDDEN)
    }

    /// Vertices of a face in loop order.
    pub fn face_verts(&self, f: usize) -> Vec<usize> {
        self.faces[f].loops.iter().map(|&l| self.loops[l].v).collect()
    }

    /// Edges of a face in loop order.
    pub fn face_edges(&self, f: usize) -> Vec<usize> {
        self.faces[f].loops.iter().map(|&l| self.loops[l].e).collect()
    }

    /// Faces using an edge (radial loops).
    pub fn edge_faces(&self, e: usize) -> Vec<usize> {
        self.loops
            .iter()
            .filter(|l| l.e == e)
            .map(|l| l.f)
            .collect()
    }

    /// Edges incident to a vertex (disk cycle).
    pub fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.v1 == v || e.v2 == v)
            .map(|(i, _)| i)
            .collect()
    }
}

/* Geometry hiding (miniature; full flushing in the .cc port). */

/// `BM_vert_hide_set`: hide/unhide a vertex and its incident edges/faces.
pub fn bm_vert_hide_set(bm: &mut BMesh, v: usize, hide: bool) {
    debug_assert!(!hide || !bm.is_selected(BMElem::vert(v)));
    bm.verts[v].head.flag_set(BM_ELEM_HIDDEN, hide);
    for e in bm.vert_edges(v) {
        bm.edges[e].head.flag_set(BM_ELEM_HIDDEN, hide);
        for f in bm.edge_faces(e) {
            bm.faces[f].head.flag_set(BM_ELEM_HIDDEN, hide);
        }
    }
}

/// `BM_edge_hide_set`.
pub fn bm_edge_hide_set(bm: &mut BMesh, e: usize, hide: bool) {
    debug_assert!(!hide || !bm.is_selected(BMElem::edge(e)));
    for f in bm.edge_faces(e) {
        bm.faces[f].head.flag_set(BM_ELEM_HIDDEN, hide);
    }
    bm.edges[e].head.flag_set(BM_ELEM_HIDDEN, hide);
    let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
    if hide {
        for v in [v1, v2] {
            let any_visible = bm
                .vert_edges(v)
                .iter()
                .any(|&ei| !bm.is_hidden(BMElem::edge(ei)));
            bm.verts[v].head.flag_set(BM_ELEM_HIDDEN, !any_visible);
        }
    } else {
        bm.verts[v1].head.flag_disable(BM_ELEM_HIDDEN);
        bm.verts[v2].head.flag_disable(BM_ELEM_HIDDEN);
    }
}

/// `BM_face_hide_set`.
pub fn bm_face_hide_set(bm: &mut BMesh, f: usize, hide: bool) {
    debug_assert!(!hide || !bm.is_selected(BMElem::face(f)));
    bm.faces[f].head.flag_set(BM_ELEM_HIDDEN, hide);
    let edges = bm.face_edges(f);
    let verts = bm.face_verts(f);
    if hide {
        for e in edges {
            let any_visible = bm
                .edge_faces(e)
                .iter()
                .any(|&fi| !bm.is_hidden(BMElem::face(fi)));
            bm.edges[e].head.flag_set(BM_ELEM_HIDDEN, !any_visible);
        }
        for v in verts {
            let any_visible = bm
                .vert_edges(v)
                .iter()
                .any(|&ei| !bm.is_hidden(BMElem::edge(ei)));
            bm.verts[v].head.flag_set(BM_ELEM_HIDDEN, !any_visible);
        }
    } else {
        for e in edges {
            bm.edges[e].head.flag_disable(BM_ELEM_HIDDEN);
        }
        for v in verts {
            bm.verts[v].head.flag_disable(BM_ELEM_HIDDEN);
        }
    }
}

/// `_bm_elem_hide_set` (`BM_elem_hide_set` macro): deselect before hiding.
pub fn bm_elem_hide_set(bm: &mut BMesh, ele: BMElem, hide: bool) {
    if hide {
        bm_elem_select_set(bm, ele, false);
    }
    match ele.htype {
        BM_VERT => bm_vert_hide_set(bm, ele.index, hide),
        BM_EDGE => bm_edge_hide_set(bm, ele.index, hide),
        BM_FACE => bm_face_hide_set(bm, ele.index, hide),
        _ => debug_assert!(false, "hide set on loop"),
    }
}

/* Selection (miniature). */

/// `BM_vert_select_set`. Hidden vertices are never (de)selected.
pub fn bm_vert_select_set(bm: &mut BMesh, v: usize, select: bool) {
    if bm.is_hidden(BMElem::vert(v)) {
        return;
    }
    let was = bm.is_selected(BMElem::vert(v));
    if select && !was {
        bm.verts[v].head.flag_enable(BM_ELEM_SELECT);
        bm.totvertsel += 1;
    } else if !select && was {
        bm.totvertsel -= 1;
        bm.verts[v].head.flag_disable(BM_ELEM_SELECT);
    }
}

/// `BM_edge_select_set_noflush`.
pub fn bm_edge_select_set_noflush(bm: &mut BMesh, e: usize, select: bool) {
    if bm.is_hidden(BMElem::edge(e)) {
        return;
    }
    let was = bm.is_selected(BMElem::edge(e));
    if select && !was {
        bm.edges[e].head.flag_enable(BM_ELEM_SELECT);
        bm.totedgesel += 1;
    } else if !select && was {
        bm.edges[e].head.flag_disable(BM_ELEM_SELECT);
        bm.totedgesel -= 1;
    }
}

/// `BM_face_select_set_noflush`.
pub fn bm_face_select_set_noflush(bm: &mut BMesh, f: usize, select: bool) {
    if bm.is_hidden(BMElem::face(f)) {
        return;
    }
    let was = bm.is_selected(BMElem::face(f));
    if select && !was {
        bm.faces[f].head.flag_enable(BM_ELEM_SELECT);
        bm.totfacesel += 1;
    } else if !select && was {
        bm.faces[f].head.flag_disable(BM_ELEM_SELECT);
        bm.totfacesel -= 1;
    }
}

/// `BM_edge_select_set`: selecting flushes to both verts; deselecting
/// flushes down unless another selected edge uses the vert (or always,
/// in vertex mode).
pub fn bm_edge_select_set(bm: &mut BMesh, e: usize, select: bool) {
    if bm.is_hidden(BMElem::edge(e)) {
        return;
    }
    let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
    if select {
        bm_edge_select_set_noflush(bm, e, true);
        bm_vert_select_set(bm, v1, true);
        bm_vert_select_set(bm, v2, true);
    } else {
        bm_edge_select_set_noflush(bm, e, false);
        if bm.selectmode & SCE_SELECT_VERTEX == 0 {
            for v in [v1, v2] {
                let other_selected = bm
                    .vert_edges(v)
                    .iter()
                    .any(|&ei| ei != e && bm.is_selected(BMElem::edge(ei)));
                if !other_selected {
                    bm_vert_select_set(bm, v, false);
                }
            }
        } else {
            bm_vert_select_set(bm, v1, false);
            bm_vert_select_set(bm, v2, false);
        }
    }
}

/// `BM_face_select_set` (miniature: select flushes to verts+edges;
/// deselect follows the same mode rules as upstream).
pub fn bm_face_select_set(bm: &mut BMesh, f: usize, select: bool) {
    if bm.is_hidden(BMElem::face(f)) {
        return;
    }
    let verts = bm.face_verts(f);
    let edges = bm.face_edges(f);
    if select {
        bm_face_select_set_noflush(bm, f, true);
        for (v, e) in verts.iter().zip(&edges) {
            bm_vert_select_set(bm, *v, true);
            bm_edge_select_set(bm, *e, true);
        }
        return;
    }
    bm_face_select_set_noflush(bm, f, false);
    if bm.selectmode & SCE_SELECT_VERTEX != 0 {
        for (v, e) in verts.iter().zip(&edges) {
            bm_vert_select_set(bm, *v, false);
            bm_edge_select_set_noflush(bm, *e, false);
        }
    } else {
        if bm.selectmode & SCE_SELECT_EDGE != 0 {
            for e in &edges {
                bm_edge_select_set_noflush(bm, *e, false);
            }
        } else {
            for e in &edges {
                let other = bm
                    .edge_faces(*e)
                    .iter()
                    .any(|&fi| fi != f && bm.is_selected(BMElem::face(fi)));
                if !other {
                    bm_edge_select_set_noflush(bm, *e, false);
                }
            }
        }
        for (v, e) in verts.iter().zip(&edges) {
            let other = bm
                .vert_edges(*v)
                .iter()
                .any(|&ei| ei != *e && bm.is_selected(BMElem::edge(ei)));
            if !other {
                bm_vert_select_set(bm, *v, false);
            }
        }
    }
}

/// `BM_elem_select_set`: dispatch on element type. Does not touch the
/// edit-selection history, by design.
pub fn bm_elem_select_set(bm: &mut BMesh, ele: BMElem, select: bool) {
    match ele.htype {
        BM_VERT => bm_vert_select_set(bm, ele.index, select),
        BM_EDGE => bm_edge_select_set(bm, ele.index, select),
        BM_FACE => bm_face_select_set(bm, ele.index, select),
        _ => debug_assert!(false, "select set on loop"),
    }
}

/// `BM_mesh_select_is_mixed`.
pub fn bm_mesh_select_is_mixed(bm: &BMesh) -> bool {
    if bm.selectmode & SCE_SELECT_VERTEX != 0 {
        return bm.totvertsel != 0 && bm.totvertsel != bm.verts.len() as i32;
    }
    if bm.selectmode & SCE_SELECT_EDGE != 0 {
        return bm.totedgesel != 0 && bm.totedgesel != bm.edges.len() as i32;
    }
    bm.totfacesel != 0 && bm.totfacesel != bm.faces.len() as i32
}

/// `BM_mesh_active_face_set`.
pub fn bm_mesh_active_face_set(bm: &mut BMesh, f: Option<usize>) {
    bm.act_face = f;
}

/* Selection history (miniature). */

/// `_bm_select_history_check`.
pub fn bm_select_history_check(bm: &BMesh, ele: BMElem) -> bool {
    bm.selected.iter().any(|ese| ese.ele == ele)
}

/// `_bm_select_history_remove`.
pub fn bm_select_history_remove(bm: &mut BMesh, ele: BMElem) -> bool {
    if let Some(pos) = bm.selected.iter().position(|ese| ese.ele == ele) {
        bm.selected.remove(pos);
        true
    } else {
        false
    }
}

/// `_bm_select_history_store_notest`.
pub fn bm_select_history_store_notest(bm: &mut BMesh, ele: BMElem) {
    bm.selected.push(BMEditSelection::new(ele));
}

/// `_bm_select_history_store_head_notest`.
pub fn bm_select_history_store_head_notest(bm: &mut BMesh, ele: BMElem) {
    bm.selected.insert(0, BMEditSelection::new(ele));
}

/// `_bm_select_history_store`.
pub fn bm_select_history_store(bm: &mut BMesh, ele: BMElem) {
    if !bm_select_history_check(bm, ele) {
        bm_select_history_store_notest(bm, ele);
    }
}

/// `_bm_select_history_store_head`.
pub fn bm_select_history_store_head(bm: &mut BMesh, ele: BMElem) {
    if !bm_select_history_check(bm, ele) {
        bm_select_history_store_head_notest(bm, ele);
    }
}

/// `_bm_select_history_store_after_notest`: insert after history position
/// `ese_ref` (upstream passes the node pointer).
pub fn bm_select_history_store_after_notest(bm: &mut BMesh, ese_ref: usize, ele: BMElem) {
    bm.selected
        .insert(ese_ref + 1, BMEditSelection::new(ele));
}

/// `_bm_select_history_store_after`.
pub fn bm_select_history_store_after(bm: &mut BMesh, ese_ref: usize, ele: BMElem) {
    if !bm_select_history_check(bm, ele) {
        bm_select_history_store_after_notest(bm, ese_ref, ele);
    }
}

/// `BM_select_history_clear`.
pub fn bm_select_history_clear(bm: &mut BMesh) {
    bm.selected.clear();
}

/// `BM_select_history_validate`: drop deselected elements from history.
pub fn bm_select_history_validate(bm: &mut BMesh) {
    let selected: Vec<BMElem> = bm.selected.iter().map(|ese| ese.ele).collect();
    let keep: Vec<bool> = selected.iter().map(|&ele| bm.is_selected(ele)).collect();
    let mut i = 0;
    bm.selected.retain(|_| {
        let k = keep[i];
        i += 1;
        k
    });
}

/// `BM_select_history_htype_all`.
pub fn bm_select_history_htype_all(bm: &BMesh) -> u8 {
    let mut htype = 0;
    for ese in &bm.selected {
        htype |= ese.htype;
        if htype == (BM_VERT | BM_EDGE | BM_FACE) {
            break;
        }
    }
    htype
}

/// `BM_select_history_map_create`: element -> history position.
pub fn bm_select_history_map_create(bm: &BMesh) -> HashMap<BMElem, usize> {
    bm.selected
        .iter()
        .enumerate()
        .map(|(i, ese)| (ese.ele, i))
        .collect()
}

/// `BM_SELECT_HISTORY_BACKUP` / `BM_SELECT_HISTORY_RESTORE`: take the
/// history out, run `f`, put it back.
pub fn bm_select_history_backup_restore<R>(bm: &mut BMesh, f: impl FnOnce(&mut BMesh) -> R) -> R {
    let backup = std::mem::take(&mut bm.selected);
    let result = f(bm);
    bm.selected = backup;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> BMesh {
        let mut bm = BMesh {
            selectmode: SCE_SELECT_FACE,
            ..Default::default()
        };
        for co in [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ] {
            bm.verts.push(BMVert {
                co,
                ..Default::default()
            });
        }
        for (v1, v2) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            bm.edges.push(BMEdge {
                v1,
                v2,
                ..Default::default()
            });
        }
        for (v, e) in [(0, 0), (1, 1), (2, 2), (3, 3)] {
            bm.loops.push(BMLoop {
                v,
                e,
                f: 0,
                ..Default::default()
            });
        }
        bm.faces.push(BMFace {
            loops: vec![0, 1, 2, 3],
            ..Default::default()
        });
        bm
    }

    #[test]
    fn face_select_flushes_down_and_counts() {
        let mut bm = quad();
        bm_face_select_set(&mut bm, 0, true);
        assert_eq!(bm.totfacesel, 1);
        assert_eq!(bm.totedgesel, 4);
        assert_eq!(bm.totvertsel, 4);
        assert!(!bm_mesh_select_is_mixed(&bm));
        bm_face_select_set(&mut bm, 0, false);
        assert_eq!(bm.totfacesel, 0);
        assert_eq!(bm.totedgesel, 0);
        assert_eq!(bm.totvertsel, 0);
    }

    #[test]
    fn hide_face_hides_boundary_then_unhide_restores() {
        let mut bm = quad();
        bm_elem_hide_set(&mut bm, BMElem::face(0), true);
        assert!(bm.is_hidden(BMElem::face(0)));
        assert!(bm.edges.iter().all(|e| e.head.flag_test(BM_ELEM_HIDDEN)));
        assert!(bm.verts.iter().all(|v| v.head.flag_test(BM_ELEM_HIDDEN)));
        // Hidden elements refuse selection.
        bm_vert_select_set(&mut bm, 0, true);
        assert_eq!(bm.totvertsel, 0);
        bm_elem_hide_set(&mut bm, BMElem::face(0), false);
        assert!(bm.verts.iter().all(|v| !v.head.flag_test(BM_ELEM_HIDDEN)));
    }

    #[test]
    fn history_store_check_validate() {
        let mut bm = quad();
        bm_vert_select_set(&mut bm, 0, true);
        bm_select_history_store(&mut bm, BMElem::vert(0));
        bm_select_history_store(&mut bm, BMElem::vert(0)); // duplicate ignored
        bm_select_history_store_head(&mut bm, BMElem::edge(0));
        assert_eq!(bm.selected.len(), 2);
        assert!(bm_select_history_check(&bm, BMElem::vert(0)));
        assert_eq!(bm_select_history_htype_all(&bm), BM_VERT | BM_EDGE);
        bm_select_history_validate(&mut bm); // edge 0 not selected -> dropped
        assert_eq!(bm.selected.len(), 1);
        assert!(bm_select_history_remove(&mut bm, BMElem::vert(0)));
        assert!(bm.selected.is_empty());
    }

    #[test]
    fn flush_flag_bits() {
        assert_eq!(BMSelectFlushFlag::DEFAULT, BMSelectFlushFlag::ALL);
        assert!(BMSelectFlushFlag::ALL.contains(BMSelectFlushFlag::RECALC_LEN_EDGE));
        assert!(!BMSelectFlushFlag::ALL.contains(BMSelectFlushFlag::DOWN));
    }
}
