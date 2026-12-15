// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_marking.cc`
// (commit 7d892b4e). Write-only conversion: tests are written but not run.
//
// Selection routines for BMesh structures: recounting, select-mode
// cleaning/flushing, per-element select/hide with flushing, flag
// enable/disable sweeps, active-element queries, edit-selection
// geometry, and selection history.
//
// Element types come from `bmesh_class.hh`; minimal index-addressed
// local copies keep this file self-contained (disk/radial cycles become
// scans over the element vectors). Upstream recount/flush use parallel
// mempool iteration with per-thread chunk counters; here the same chunk
// data structures are reduced sequentially, which yields identical
// counts. `BM_ELEM_TAG` etc. match `bmesh_class.hh`.

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_marking.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1638;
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

/* ------------------------------------------------------------------ */
/* Recounting total selection.                                        */

/// `SelectionCountChunkData`: per-thread selection counter.
#[derive(Clone, Copy, Debug, Default)]
pub struct SelectionCountChunkData {
    pub selection_len: i32,
}

/// Iterator kinds for recount (`BMIterType` subset used here).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BMIterType {
    VertsOfMesh,
    EdgesOfMesh,
    FacesOfMesh,
}

fn recount_totsels_range_vert_func(count: &mut SelectionCountChunkData, v: &BMVert) {
    if v.head.flag_test(BM_ELEM_SELECT) {
        count.selection_len += 1;
    }
}

fn recount_totsels_range_edge_func(count: &mut SelectionCountChunkData, e: &BMEdge) {
    if e.head.flag_test(BM_ELEM_SELECT) {
        count.selection_len += 1;
    }
}

fn recount_totsels_range_face_func(count: &mut SelectionCountChunkData, f: &BMFace) {
    if f.head.flag_test(BM_ELEM_SELECT) {
        count.selection_len += 1;
    }
}

fn recount_totsels_reduce(dst: &mut SelectionCountChunkData, src: &SelectionCountChunkData) {
    dst.selection_len += src.selection_len;
}

/// Minimum elements per thread upstream (`MIN_ITER_SIZE`); chunking here
/// only affects how counts are grouped before reduction.
pub const RECOUNT_MIN_ITER_SIZE: usize = 1024;

fn recount_totsel(bm: &BMesh, iter_type: BMIterType) -> i32 {
    let mut total = SelectionCountChunkData::default();
    match iter_type {
        BMIterType::VertsOfMesh => {
            for chunk in bm.verts.chunks(RECOUNT_MIN_ITER_SIZE.max(1)) {
                let mut count = SelectionCountChunkData::default();
                for v in chunk {
                    recount_totsels_range_vert_func(&mut count, v);
                }
                recount_totsels_reduce(&mut total, &count);
            }
        }
        BMIterType::EdgesOfMesh => {
            for chunk in bm.edges.chunks(RECOUNT_MIN_ITER_SIZE.max(1)) {
                let mut count = SelectionCountChunkData::default();
                for e in chunk {
                    recount_totsels_range_edge_func(&mut count, e);
                }
                recount_totsels_reduce(&mut total, &count);
            }
        }
        BMIterType::FacesOfMesh => {
            for chunk in bm.faces.chunks(RECOUNT_MIN_ITER_SIZE.max(1)) {
                let mut count = SelectionCountChunkData::default();
                for f in chunk {
                    recount_totsels_range_face_func(&mut count, f);
                }
                recount_totsels_reduce(&mut total, &count);
            }
        }
    }
    total.selection_len
}

fn recount_totvertsel(bm: &mut BMesh) {
    bm.totvertsel = recount_totsel(bm, BMIterType::VertsOfMesh);
}

fn recount_totedgesel(bm: &mut BMesh) {
    bm.totedgesel = recount_totsel(bm, BMIterType::EdgesOfMesh);
}

fn recount_totfacesel(bm: &mut BMesh) {
    bm.totfacesel = recount_totsel(bm, BMIterType::FacesOfMesh);
}

fn recount_totsels(bm: &mut BMesh) {
    recount_totvertsel(bm);
    recount_totedgesel(bm);
    recount_totfacesel(bm);
}

#[cfg(debug_assertions)]
fn recount_totsels_are_ok(bm: &BMesh) -> bool {
    bm.totvertsel == recount_totsel(bm, BMIterType::VertsOfMesh)
        && bm.totedgesel == recount_totsel(bm, BMIterType::EdgesOfMesh)
        && bm.totfacesel == recount_totsel(bm, BMIterType::FacesOfMesh)
}

/* ------------------------------------------------------------------ */
/* Helpers for selection & hide flushing.                             */

/// Any incident edge other than `e_first` selected?
fn bm_vert_is_edge_select_any_other(bm: &BMesh, v: usize, e_first: usize) -> bool {
    bm.vert_edges(v)
        .iter()
        .any(|&e| e != e_first && bm.is_selected(BMElem::edge(e)))
}

fn bm_vert_is_edge_visible_any(bm: &BMesh, v: usize) -> bool {
    bm.vert_edges(v)
        .iter()
        .any(|&e| !bm.is_hidden(BMElem::edge(e)))
}

/// Any face around loop `l_first`'s edge, other than its own, selected?
fn bm_edge_is_face_select_any_other(bm: &BMesh, l_first: usize) -> bool {
    let e = bm.loops[l_first].e;
    let f_first = bm.loops[l_first].f;
    bm.edge_faces(e)
        .iter()
        .any(|&f| f != f_first && bm.is_selected(BMElem::face(f)))
}

fn bm_edge_is_face_visible_any(bm: &BMesh, e: usize) -> bool {
    bm.edge_faces(e)
        .iter()
        .any(|&f| !bm.is_hidden(BMElem::face(f)))
}

/// `BM_mesh_select_is_mixed`: mix of selected/unselected in current mode.
pub fn bm_mesh_select_is_mixed(bm: &BMesh) -> bool {
    if bm.selectmode & SCE_SELECT_VERTEX != 0 {
        return bm.totvertsel != 0 && bm.totvertsel != bm.verts.len() as i32;
    }
    if bm.selectmode & SCE_SELECT_EDGE != 0 {
        return bm.totedgesel != 0 && bm.totedgesel != bm.edges.len() as i32;
    }
    bm.totfacesel != 0 && bm.totfacesel != bm.faces.len() as i32
}

/// `BM_mesh_select_mode_clean_ex`: remove isolated selected elements the
/// mode does not support (in edge mode a selected vert must belong to a
/// selected edge, and so on).
pub fn bm_mesh_select_mode_clean_ex(bm: &mut BMesh, selectmode: i16) {
    if selectmode & SCE_SELECT_VERTEX != 0 {
        // Pass.
    } else if selectmode & SCE_SELECT_EDGE != 0 {
        if bm.totvertsel != 0 {
            for v in &mut bm.verts {
                v.head.flag_disable(BM_ELEM_SELECT);
            }
            bm.totvertsel = 0;
        }
        if bm.totedgesel != 0 {
            let selected_edges: Vec<usize> = (0..bm.edges.len())
                .filter(|&e| bm.is_selected(BMElem::edge(e)))
                .collect();
            for e in selected_edges {
                let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
                bm_vert_select_set(bm, v1, true);
                bm_vert_select_set(bm, v2, true);
            }
        }
    } else if selectmode & SCE_SELECT_FACE != 0 {
        if bm.totvertsel != 0 {
            for v in &mut bm.verts {
                v.head.flag_disable(BM_ELEM_SELECT);
            }
            bm.totvertsel = 0;
        }
        if bm.totedgesel != 0 {
            for e in &mut bm.edges {
                e.head.flag_disable(BM_ELEM_SELECT);
            }
            bm.totedgesel = 0;
        }
        if bm.totfacesel != 0 {
            let selected_faces: Vec<usize> = (0..bm.faces.len())
                .filter(|&f| bm.is_selected(BMElem::face(f)))
                .collect();
            for f in selected_faces {
                for e in bm.face_edges(f) {
                    bm_edge_select_set(bm, e, true);
                }
            }
        }
    }
}

/// `BM_mesh_select_mode_clean`.
pub fn bm_mesh_select_mode_clean(bm: &mut BMesh) {
    let selectmode = bm.selectmode;
    bm_mesh_select_mode_clean_ex(bm, selectmode);
}

/* ------------------------------------------------------------------ */
/* Select mode flush selection.                                       */

/// `SelectionFlushChunkData`: per-thread selection-count delta.
#[derive(Clone, Copy, Debug, Default)]
pub struct SelectionFlushChunkData {
    pub delta_selection_len: i32,
}

fn bm_mesh_select_mode_flush_vert_to_edge_iter_fn(
    bm: &mut BMesh,
    e: usize,
    chunk: &mut SelectionFlushChunkData,
) {
    let is_selected = bm.is_selected(BMElem::edge(e));
    let is_hidden = bm.is_hidden(BMElem::edge(e));
    let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
    if !is_hidden
        && bm.is_selected(BMElem::vert(v1))
        && bm.is_selected(BMElem::vert(v2))
    {
        bm.edges[e].head.flag_enable(BM_ELEM_SELECT);
        chunk.delta_selection_len += if is_selected { 0 } else { 1 };
    } else {
        bm.edges[e].head.flag_disable(BM_ELEM_SELECT);
        chunk.delta_selection_len += if is_selected { -1 } else { 0 };
    }
}

fn bm_mesh_select_mode_flush_edge_to_face_iter_fn(
    bm: &mut BMesh,
    f: usize,
    chunk: &mut SelectionFlushChunkData,
) {
    let is_selected = bm.is_selected(BMElem::face(f));
    let ok = !bm.is_hidden(BMElem::face(f))
        && bm
            .face_edges(f)
            .iter()
            .all(|&e| bm.is_selected(BMElem::edge(e)));
    bm.faces[f].head.flag_set(BM_ELEM_SELECT, ok);
    if is_selected && !ok {
        chunk.delta_selection_len -= 1;
    } else if ok && !is_selected {
        chunk.delta_selection_len += 1;
    }
}

fn bm_mesh_select_mode_flush_reduce_fn(
    dst: &mut SelectionFlushChunkData,
    src: &SelectionFlushChunkData,
) {
    dst.delta_selection_len += src.delta_selection_len;
}

/// Threading threshold upstream (`BM_THREAD_LIMIT`).
pub const BM_THREAD_LIMIT: usize = 10000;

fn bm_mesh_select_mode_flush_vert_to_edge(bm: &mut BMesh) {
    let mut total = SelectionFlushChunkData::default();
    let chunk_size = if bm.edges.len() >= BM_THREAD_LIMIT {
        RECOUNT_MIN_ITER_SIZE
    } else {
        bm.edges.len().max(1)
    };
    let mut start = 0;
    while start < bm.edges.len() {
        let end = (start + chunk_size).min(bm.edges.len());
        let mut chunk = SelectionFlushChunkData::default();
        for e in start..end {
            bm_mesh_select_mode_flush_vert_to_edge_iter_fn(bm, e, &mut chunk);
        }
        bm_mesh_select_mode_flush_reduce_fn(&mut total, &chunk);
        start = end;
    }
    bm.totedgesel += total.delta_selection_len;
}

fn bm_mesh_select_mode_flush_edge_to_face(bm: &mut BMesh) {
    let mut total = SelectionFlushChunkData::default();
    let chunk_size = if bm.faces.len() >= BM_THREAD_LIMIT {
        RECOUNT_MIN_ITER_SIZE
    } else {
        bm.faces.len().max(1)
    };
    let mut start = 0;
    while start < bm.faces.len() {
        let end = (start + chunk_size).min(bm.faces.len());
        let mut chunk = SelectionFlushChunkData::default();
        for f in start..end {
            bm_mesh_select_mode_flush_edge_to_face_iter_fn(bm, f, &mut chunk);
        }
        bm_mesh_select_mode_flush_reduce_fn(&mut total, &chunk);
        start = end;
    }
    bm.totfacesel += total.delta_selection_len;
}

/// Flush down from edges to verts. Not typically needed as settling the
/// selection flushes down.
fn bm_mesh_select_mode_flush_edge_to_vert(bm: &mut BMesh) {
    let mut any_select = false;
    for e in 0..bm.edges.len() {
        if bm.is_hidden(BMElem::edge(e)) {
            continue;
        }
        if bm.is_selected(BMElem::edge(e)) {
            any_select = true;
        } else {
            let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
            bm_vert_select_set(bm, v1, false);
            bm_vert_select_set(bm, v2, false);
        }
    }
    if any_select {
        for e in 0..bm.edges.len() {
            if bm.is_hidden(BMElem::edge(e)) {
                continue;
            }
            if bm.is_selected(BMElem::edge(e)) {
                let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
                bm_vert_select_set(bm, v1, true);
                bm_vert_select_set(bm, v2, true);
            }
        }
    }
}

/// Flush down from faces to verts & edges.
fn bm_mesh_select_mode_flush_face_to_vert_and_edge(bm: &mut BMesh) {
    let mut any_select = false;
    for f in 0..bm.faces.len() {
        if bm.is_hidden(BMElem::face(f)) {
            continue;
        }
        if bm.is_selected(BMElem::face(f)) {
            any_select = true;
        } else {
            let verts = bm.face_verts(f);
            let edges = bm.face_edges(f);
            for (v, e) in verts.iter().zip(&edges) {
                bm_vert_select_set(bm, *v, false);
                bm_edge_select_set_noflush(bm, *e, false);
            }
        }
    }
    if any_select {
        for f in 0..bm.faces.len() {
            if bm.is_hidden(BMElem::face(f)) {
                continue;
            }
            if bm.is_selected(BMElem::face(f)) {
                let verts = bm.face_verts(f);
                let edges = bm.face_edges(f);
                for (v, e) in verts.iter().zip(&edges) {
                    bm_vert_select_set(bm, *v, true);
                    bm_edge_select_set_noflush(bm, *e, true);
                }
            }
        }
    }
}

/// `BM_mesh_select_mode_flush_ex`: flush selection up (and optionally
/// down), validate history, recount as flagged.
pub fn bm_mesh_select_mode_flush_ex(bm: &mut BMesh, selectmode: i16, flag: BMSelectFlushFlag) {
    if flag.contains(BMSelectFlushFlag::DOWN) {
        if selectmode & SCE_SELECT_VERTEX != 0 {
            // Pass.
        } else if selectmode & SCE_SELECT_EDGE != 0 {
            bm_mesh_select_mode_flush_edge_to_vert(bm);
        } else if selectmode & SCE_SELECT_FACE != 0 {
            bm_mesh_select_mode_flush_face_to_vert_and_edge(bm);
        }
    }

    // Always flush up.
    if selectmode & SCE_SELECT_VERTEX != 0 {
        bm_mesh_select_mode_flush_vert_to_edge(bm);
    }
    if selectmode & (SCE_SELECT_VERTEX | SCE_SELECT_EDGE) != 0 {
        bm_mesh_select_mode_flush_edge_to_face(bm);
    }

    // Remove deselected elements from the history.
    bm_select_history_validate(bm);

    if flag.contains(BMSelectFlushFlag::RECALC_LEN_VERT) {
        recount_totvertsel(bm);
    }
    if flag.contains(BMSelectFlushFlag::RECALC_LEN_EDGE) {
        recount_totedgesel(bm);
    }
    if flag.contains(BMSelectFlushFlag::RECALC_LEN_FACE) {
        recount_totfacesel(bm);
    }
    #[cfg(debug_assertions)]
    debug_assert!(recount_totsels_are_ok(bm));
}

/// `BM_mesh_select_mode_flush`.
pub fn bm_mesh_select_mode_flush(bm: &mut BMesh) {
    let selectmode = bm.selectmode;
    bm_mesh_select_mode_flush_ex(bm, selectmode, BMSelectFlushFlag::DEFAULT);
}

/// `BM_mesh_select_flush_from_verts`: mode-independent flush from verts.
/// With `select`, select edges/faces whose verts are all selected;
/// otherwise deselect edges (and their faces) with an unselected vert.
pub fn bm_mesh_select_flush_from_verts(bm: &mut BMesh, select: bool) {
    if select {
        for e in 0..bm.edges.len() {
            let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
            if bm.is_selected(BMElem::vert(v1))
                && bm.is_selected(BMElem::vert(v2))
                && !bm.is_hidden(BMElem::edge(e))
            {
                bm.edges[e].head.flag_enable(BM_ELEM_SELECT);
            }
        }
        for f in 0..bm.faces.len() {
            let ok = !bm.is_hidden(BMElem::face(f))
                && bm
                    .face_verts(f)
                    .iter()
                    .all(|&v| bm.is_selected(BMElem::vert(v)));
            if ok {
                bm.faces[f].head.flag_enable(BM_ELEM_SELECT);
            }
        }
    } else {
        for e in 0..bm.edges.len() {
            if bm.is_hidden(BMElem::edge(e)) {
                continue;
            }
            if bm.is_selected(BMElem::edge(e)) {
                let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
                if !bm.is_selected(BMElem::vert(v1)) || !bm.is_selected(BMElem::vert(v2)) {
                    bm.edges[e].head.flag_disable(BM_ELEM_SELECT);
                }
            }
            if !bm.edge_faces(e).is_empty() && !bm.is_selected(BMElem::edge(e)) {
                for f in bm.edge_faces(e) {
                    bm.faces[f].head.flag_disable(BM_ELEM_SELECT);
                }
            }
        }
        bm_select_history_validate(bm);
    }
    recount_totsels(bm);
}

/* ------------------------------------------------------------------ */
/* Individual element selection.                                      */

/// `BM_vert_select_set`. Hidden verts are never (de)selected.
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

/// `BM_edge_select_set`: selecting flushes to both verts; deselecting
/// flushes down to verts not used by another selected edge (always in
/// vertex mode).
pub fn bm_edge_select_set(bm: &mut BMesh, e: usize, select: bool) {
    if bm.is_hidden(BMElem::edge(e)) {
        return;
    }
    let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
    if select {
        if !bm.is_selected(BMElem::edge(e)) {
            bm.edges[e].head.flag_enable(BM_ELEM_SELECT);
            bm.totedgesel += 1;
        }
        bm_vert_select_set(bm, v1, true);
        bm_vert_select_set(bm, v2, true);
    } else {
        if bm.is_selected(BMElem::edge(e)) {
            bm.edges[e].head.flag_disable(BM_ELEM_SELECT);
            bm.totedgesel -= 1;
        }
        if bm.selectmode & SCE_SELECT_VERTEX == 0 {
            for v in [v1, v2] {
                if !bm_vert_is_edge_select_any_other(bm, v, e) {
                    bm_vert_select_set(bm, v, false);
                }
            }
        } else {
            bm_vert_select_set(bm, v1, false);
            bm_vert_select_set(bm, v2, false);
        }
    }
}

/// `BM_face_select_set`. Deselecting may leave a temporarily invalid
/// state (adjacent face still selected); `bm_mesh_select_mode_flush`
/// corrects it. Flushing follows the selection mode.
pub fn bm_face_select_set(bm: &mut BMesh, f: usize, select: bool) {
    if bm.is_hidden(BMElem::face(f)) {
        return;
    }
    let loops = bm.faces[f].loops.clone();
    if select {
        if !bm.is_selected(BMElem::face(f)) {
            bm.faces[f].head.flag_enable(BM_ELEM_SELECT);
            bm.totfacesel += 1;
        }
        for l in loops {
            let (v, e) = (bm.loops[l].v, bm.loops[l].e);
            bm_vert_select_set(bm, v, true);
            bm_edge_select_set(bm, e, true);
        }
        return;
    }
    if bm.is_selected(BMElem::face(f)) {
        bm.faces[f].head.flag_disable(BM_ELEM_SELECT);
        bm.totfacesel -= 1;
    }
    if bm.selectmode & SCE_SELECT_VERTEX != 0 {
        for l in loops {
            let (v, e) = (bm.loops[l].v, bm.loops[l].e);
            bm_vert_select_set(bm, v, false);
            bm_edge_select_set_noflush(bm, e, false);
        }
    } else {
        // Vertex flushing is handled last.
        if bm.selectmode & SCE_SELECT_EDGE != 0 {
            for &l in &loops {
                let e = bm.loops[l].e;
                bm_edge_select_set_noflush(bm, e, false);
            }
        } else {
            for &l in &loops {
                if !bm_edge_is_face_select_any_other(bm, l) {
                    let e = bm.loops[l].e;
                    bm_edge_select_set_noflush(bm, e, false);
                }
            }
        }
        // Flush down to verts.
        for &l in &loops {
            let (v, e) = (bm.loops[l].v, bm.loops[l].e);
            if !bm_vert_is_edge_select_any_other(bm, v, e) {
                bm_vert_select_set(bm, v, false);
            }
        }
    }
}

/// `BM_edge_select_set_noflush`: no flushing to verts.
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

/// `BM_face_select_set_noflush`: no flushing to edges/verts.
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

/// `BM_mesh_select_mode_set`: set the mode, re-settle selection of the
/// mode's element type, then flush.
pub fn bm_mesh_select_mode_set(bm: &mut BMesh, selectmode: i16) {
    bm.selectmode = selectmode;
    if bm.selectmode & SCE_SELECT_VERTEX != 0 {
        bm_mesh_select_mode_flush(bm);
    } else if bm.selectmode & SCE_SELECT_EDGE != 0 {
        let selected: Vec<usize> = (0..bm.edges.len())
            .filter(|&e| bm.is_selected(BMElem::edge(e)))
            .collect();
        for e in selected {
            bm_edge_select_set(bm, e, true);
        }
        bm_mesh_select_mode_flush(bm);
    } else if bm.selectmode & SCE_SELECT_FACE != 0 {
        let selected: Vec<usize> = (0..bm.faces.len())
            .filter(|&f| bm.is_selected(BMElem::face(f)))
            .collect();
        for f in selected {
            bm_face_select_set(bm, f, true);
        }
        bm_mesh_select_mode_flush(bm);
    }
}

fn bm_mesh_flag_count(
    bm: &BMesh,
    htype: u8,
    hflag: u8,
    respecthide: bool,
    test_for_enabled: bool,
) -> i32 {
    debug_assert_eq!(htype & !(BM_VERT | BM_EDGE | BM_FACE), 0);
    let mut tot = 0;
    let mut count = |head: &BMHeader| {
        if respecthide && head.flag_test(BM_ELEM_HIDDEN) {
            return;
        }
        if head.flag_test(hflag) == test_for_enabled {
            tot += 1;
        }
    };
    if htype & BM_VERT != 0 {
        for v in &bm.verts {
            count(&v.head);
        }
    }
    if htype & BM_EDGE != 0 {
        for e in &bm.edges {
            count(&e.head);
        }
    }
    if htype & BM_FACE != 0 {
        for f in &bm.faces {
            count(&f.head);
        }
    }
    tot
}

/// `BM_mesh_elem_hflag_count_enabled`.
pub fn bm_mesh_elem_hflag_count_enabled(
    bm: &BMesh,
    htype: u8,
    hflag: u8,
    respecthide: bool,
) -> i32 {
    bm_mesh_flag_count(bm, htype, hflag, respecthide, true)
}

/// `BM_mesh_elem_hflag_count_disabled`.
pub fn bm_mesh_elem_hflag_count_disabled(
    bm: &BMesh,
    htype: u8,
    hflag: u8,
    respecthide: bool,
) -> i32 {
    bm_mesh_flag_count(bm, htype, hflag, respecthide, false)
}

/// `BM_elem_select_set`: dispatch on type. By design this does not touch
/// the edit-selection history.
pub fn bm_elem_select_set(bm: &mut BMesh, ele: BMElem, select: bool) {
    match ele.htype {
        BM_VERT => bm_vert_select_set(bm, ele.index, select),
        BM_EDGE => bm_edge_select_set(bm, ele.index, select),
        BM_FACE => bm_face_select_set(bm, ele.index, select),
        _ => debug_assert!(false, "select set on loop"),
    }
}

/* ------------------------------------------------------------------ */
/* Active element queries.                                            */

/// `BM_mesh_active_face_set`.
pub fn bm_mesh_active_face_set(bm: &mut BMesh, f: Option<usize>) {
    bm.act_face = f;
}

/// `BM_mesh_active_face_get`: the active face if it qualifies; when
/// `is_sloppy`, fall back to the latest suitable history face, then to
/// any selected face.
pub fn bm_mesh_active_face_get(bm: &BMesh, is_sloppy: bool, is_selected: bool) -> Option<usize> {
    if let Some(f) = bm.act_face {
        if !is_selected || bm.is_selected(BMElem::face(f)) {
            return Some(f);
        }
    }
    if is_sloppy {
        for ese in bm.selected.iter().rev() {
            if ese.htype == BM_FACE {
                let f = ese.ele.index;
                if bm.is_hidden(BMElem::face(f)) {
                    continue;
                }
                if is_selected && !bm.is_selected(BMElem::face(f)) {
                    continue;
                }
                return Some(f);
            }
        }
        // Last attempt: any selected face.
        return (0..bm.faces.len()).find(|&f| bm.is_selected(BMElem::face(f)));
    }
    None
}

/// `BM_mesh_active_edge_get`: last history entry if it is an edge.
pub fn bm_mesh_active_edge_get(bm: &BMesh) -> Option<usize> {
    bm.selected
        .last()
        .filter(|ese| ese.htype == BM_EDGE)
        .map(|ese| ese.ele.index)
}

/// `BM_mesh_active_vert_get`.
pub fn bm_mesh_active_vert_get(bm: &BMesh) -> Option<usize> {
    bm.selected
        .last()
        .filter(|ese| ese.htype == BM_VERT)
        .map(|ese| ese.ele.index)
}

/// `BM_mesh_active_elem_get`.
pub fn bm_mesh_active_elem_get(bm: &BMesh) -> Option<BMElem> {
    bm.selected.last().map(|ese| ese.ele)
}

/// `BM_mesh_active_face_index_get` (element index field, -1 when none).
pub fn bm_mesh_active_face_index_get(bm: &BMesh, is_sloppy: bool, is_selected: bool) -> i32 {
    bm_mesh_active_face_get(bm, is_sloppy, is_selected)
        .map_or(-1, |f| bm.faces[f].head.index)
}

/// `BM_mesh_active_edge_index_get`.
pub fn bm_mesh_active_edge_index_get(bm: &BMesh) -> i32 {
    bm_mesh_active_edge_get(bm).map_or(-1, |e| bm.edges[e].head.index)
}

/// `BM_mesh_active_vert_index_get`.
pub fn bm_mesh_active_vert_index_get(bm: &BMesh) -> i32 {
    bm_mesh_active_vert_get(bm).map_or(-1, |v| bm.verts[v].head.index)
}

/* ------------------------------------------------------------------ */
/* Edit-selection geometry (gizmo helpers).                           */

fn sub3(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add3(a: Float3, b: Float3) -> Float3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn cross3(a: Float3, b: Float3) -> Float3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize3(v: Float3) -> Float3 {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0; 3]
    }
}

/// Median center of a face (`BM_face_calc_center_median`).
fn face_center_median(bm: &BMesh, f: usize) -> Float3 {
    let verts = bm.face_verts(f);
    let mut center = [0.0f32; 3];
    for v in &verts {
        center = add3(center, bm.verts[*v].co);
    }
    if !verts.is_empty() {
        let inv = 1.0 / verts.len() as f32;
        center = [center[0] * inv, center[1] * inv, center[2] * inv];
    }
    center
}

/// Face tangent (`BM_face_calc_tangent_auto`): direction of the longest
/// edge projected orthogonal to the face normal, normalized. (Upstream
/// picks among several candidate tangents; the longest-edge choice is
/// the dominant term.)
fn face_tangent_auto(bm: &BMesh, f: usize) -> Float3 {
    let verts = bm.face_verts(f);
    let no = bm.faces[f].no;
    let mut best = [0.0f32; 3];
    let mut best_len_sq = -1.0f32;
    for i in 0..verts.len() {
        let a = bm.verts[verts[i]].co;
        let b = bm.verts[verts[(i + 1) % verts.len()]].co;
        let edge = sub3(b, a);
        let d = edge[0] * no[0] + edge[1] * no[1] + edge[2] * no[2];
        let tangent = [
            edge[0] - d * no[0],
            edge[1] - d * no[1],
            edge[2] - d * no[2],
        ];
        let len_sq = tangent[0] * tangent[0] + tangent[1] * tangent[1] + tangent[2] * tangent[2];
        if len_sq > best_len_sq {
            best_len_sq = len_sq;
            best = tangent;
        }
    }
    normalize3(best)
}

/// `BM_editselection_center`.
pub fn bm_editselection_center(bm: &BMesh, ese: &BMEditSelection) -> Float3 {
    match ese.htype {
        BM_VERT => bm.verts[ese.ele.index].co,
        BM_EDGE => {
            let e = &bm.edges[ese.ele.index];
            let a = bm.verts[e.v1].co;
            let b = bm.verts[e.v2].co;
            [
                (a[0] + b[0]) * 0.5,
                (a[1] + b[1]) * 0.5,
                (a[2] + b[2]) * 0.5,
            ]
        }
        _ => face_center_median(bm, ese.ele.index),
    }
}

/// `BM_editselection_normal`.
pub fn bm_editselection_normal(bm: &BMesh, ese: &BMEditSelection) -> Float3 {
    match ese.htype {
        BM_VERT => bm.verts[ese.ele.index].no,
        BM_EDGE => {
            let e = &bm.edges[ese.ele.index];
            let normal = add3(bm.verts[e.v1].no, bm.verts[e.v2].no);
            let plane = sub3(bm.verts[e.v2].co, bm.verts[e.v1].co);
            // Correct the summed vert normals to be perpendicular to the
            // edge (rotate-about-edge wants right angles).
            let vec = cross3(normal, plane);
            normalize3(cross3(plane, vec))
        }
        _ => bm.faces[ese.ele.index].no,
    }
}

/// `BM_editselection_plane`: a direction at right angles to the
/// element's normal, related to the geometry (gizmo Y axis).
/// `prev` is the previous history entry, used for vertices.
pub fn bm_editselection_plane(
    bm: &BMesh,
    ese: &BMEditSelection,
    prev: Option<&BMEditSelection>,
) -> Float3 {
    match ese.htype {
        BM_VERT => {
            let v = &bm.verts[ese.ele.index];
            let plane = if let Some(prev) = prev {
                // Use previously selected data to make a useful plane.
                sub3(bm_editselection_center(bm, prev), v.co)
            } else {
                // Fake plane at right angles to the normal; pick an axis
                // not aligned with it.
                let mut vec = [0.0f32; 3];
                if v.no[0] < 0.5 {
                    vec[0] = 1.0;
                } else if v.no[1] < 0.5 {
                    vec[1] = 1.0;
                } else {
                    vec[2] = 1.0;
                }
                cross3(v.no, vec)
            };
            normalize3(plane)
        }
        BM_EDGE => {
            let e = &bm.edges[ese.ele.index];
            let radial = bm.edge_faces(ese.ele.index);
            let plane = if radial.len() == 1 {
                // Boundary edge: along the face loop direction.
                let f = radial[0];
                let loops = &bm.faces[f].loops;
                let pos = loops
                    .iter()
                    .position(|&l| bm.loops[l].e == ese.ele.index)
                    .unwrap_or(0);
                let l = loops[pos];
                let next = loops[(pos + 1) % loops.len()];
                sub3(bm.verts[bm.loops[l].v].co, bm.verts[bm.loops[next].v].co)
            } else if bm.verts[e.v2].co[1] > bm.verts[e.v1].co[1] {
                // Predictable direction so the gizmo axis flips less.
                sub3(bm.verts[e.v2].co, bm.verts[e.v1].co)
            } else {
                sub3(bm.verts[e.v1].co, bm.verts[e.v2].co)
            };
            normalize3(plane)
        }
        _ => face_tangent_auto(bm, ese.ele.index),
    }
}

/* ------------------------------------------------------------------ */
/* Selection history.                                                 */

fn bm_select_history_create(ele: BMElem) -> BMEditSelection {
    BMEditSelection::new(ele)
}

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
    bm.selected.push(bm_select_history_create(ele));
}

/// `_bm_select_history_store_head_notest`.
pub fn bm_select_history_store_head_notest(bm: &mut BMesh, ele: BMElem) {
    bm.selected.insert(0, bm_select_history_create(ele));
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

/// `_bm_select_history_store_after_notest`: insert after history
/// position `ese_ref` (upstream passes the node pointer).
pub fn bm_select_history_store_after_notest(bm: &mut BMesh, ese_ref: usize, ele: BMElem) {
    bm.selected
        .insert(ese_ref + 1, bm_select_history_create(ele));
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

/// `BM_select_history_validate`: drop deselected elements.
pub fn bm_select_history_validate(bm: &mut BMesh) {
    let keep: Vec<bool> = bm
        .selected
        .iter()
        .map(|ese| bm.is_selected(ese.ele))
        .collect();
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

/// `BM_select_history_active_get`: active element with active-face
/// fallback. Returns the edit-selection, or `None`.
pub fn bm_select_history_active_get(bm: &BMesh) -> Option<BMEditSelection> {
    let ese_last = bm.selected.last();
    let active_face = bm_mesh_active_face_get(bm, false, true);
    if let Some(ese_last) = ese_last {
        if ese_last.htype == BM_FACE {
            // Prefer the active face over the last selected face.
            let f = active_face.unwrap_or(ese_last.ele.index);
            return Some(BMEditSelection::new(BMElem::face(f)));
        }
        return Some(*ese_last);
    }
    active_face.map(|f| BMEditSelection::new(BMElem::face(f)))
}

/// `BM_select_history_map_create`: element -> history position.
pub fn bm_select_history_map_create(bm: &BMesh) -> HashMap<BMElem, usize> {
    bm.selected
        .iter()
        .enumerate()
        .map(|(i, ese)| (ese.ele, i))
        .collect()
}

/// Overlap marker (`_FLAG_OVERLAP` in `bmesh_private.hh`).
pub const FLAG_OVERLAP: u8 = 1 << 0;

/// `BM_select_history_merge_from_targetmap`: remap history elements
/// through per-type target maps (all three may be the same map upstream;
/// here each is an element->element map), following chains when
/// `use_chain`, then remove overlapping duplicates keeping the first.
pub fn bm_select_history_merge_from_targetmap(
    bm: &mut BMesh,
    vert_map: Option<&HashMap<BMElem, BMElem>>,
    edge_map: Option<&HashMap<BMElem, BMElem>>,
    face_map: Option<&HashMap<BMElem, BMElem>>,
    use_chain: bool,
) {
    #[cfg(debug_assertions)]
    for ese in &bm.selected {
        debug_assert_eq!(bm.header(ese.ele).api_flag & FLAG_OVERLAP, 0);
    }
    let original: Vec<BMElem> = bm.selected.iter().map(|ese| ese.ele).collect();
    for (i, &ele) in original.iter().enumerate() {
        bm.header_mut(ele).api_flag |= FLAG_OVERLAP;
        let map = match ele.htype {
            BM_VERT => vert_map,
            BM_EDGE => edge_map,
            BM_FACE => face_map,
            _ => None,
        };
        if let Some(map) = map {
            let mut ele_dst = ele;
            loop {
                let Some(&next) = map.get(&ele_dst) else {
                    break;
                };
                debug_assert_ne!(ele_dst, next);
                ele_dst = next;
                if ele_dst == ele {
                    // Circular reference should never happen.
                    debug_assert!(false, "circular target map");
                    break;
                }
                if !use_chain {
                    break;
                }
            }
            bm.selected[i].ele = ele_dst;
        }
    }
    // Remove overlapping duplicates: the first occurrence of each final
    // element keeps its overlap flag cleared; later ones are dropped.
    let mut seen: Vec<BMElem> = Vec::new();
    let mut keep = vec![true; bm.selected.len()];
    for (i, ese) in bm.selected.iter().enumerate() {
        if seen.contains(&ese.ele) {
            keep[i] = false;
        } else {
            seen.push(ese.ele);
        }
    }
    for &ele in &original {
        bm.header_mut(ele).api_flag &= !FLAG_OVERLAP;
    }
    let mut i = 0;
    bm.selected.retain(|_| {
        let k = keep[i];
        i += 1;
        k
    });
}

/* ------------------------------------------------------------------ */
/* Flag enable/disable sweeps.                                        */

/// `BM_mesh_elem_hflag_disable_test`.
pub fn bm_mesh_elem_hflag_disable_test(
    bm: &mut BMesh,
    htype: u8,
    hflag: u8,
    respecthide: bool,
    overwrite: bool,
    hflag_test: u8,
) {
    debug_assert_eq!(htype & !(BM_VERT | BM_EDGE | BM_FACE), 0);
    let hflag_nosel = hflag & !BM_ELEM_SELECT;
    if hflag & BM_ELEM_SELECT != 0 {
        bm_select_history_clear(bm);
    }
    if htype == (BM_VERT | BM_EDGE | BM_FACE)
        && hflag == BM_ELEM_SELECT
        && !respecthide
        && hflag_test == 0
    {
        // Fast path for deselect-all: no topology loops needed.
        for v in &mut bm.verts {
            v.head.flag_disable(BM_ELEM_SELECT);
        }
        for e in &mut bm.edges {
            e.head.flag_disable(BM_ELEM_SELECT);
        }
        for f in &mut bm.faces {
            f.head.flag_disable(BM_ELEM_SELECT);
        }
        bm.totvertsel = 0;
        bm.totedgesel = 0;
        bm.totfacesel = 0;
        return;
    }
    for flag_type in [BM_VERT, BM_EDGE, BM_FACE] {
        if htype & flag_type == 0 {
            continue;
        }
        let count = match flag_type {
            BM_VERT => bm.verts.len(),
            BM_EDGE => bm.edges.len(),
            _ => bm.faces.len(),
        };
        for index in 0..count {
            let ele = BMElem {
                htype: flag_type,
                index,
            };
            if respecthide && bm.is_hidden(ele) {
                continue;
            }
            if hflag_test == 0 || bm.header(ele).flag_test(hflag_test) {
                if hflag & BM_ELEM_SELECT != 0 {
                    bm_elem_select_set(bm, ele, false);
                }
                bm.header_mut(ele).flag_disable(hflag);
            } else if overwrite {
                // No match: enable instead.
                if hflag & BM_ELEM_SELECT != 0 {
                    bm_elem_select_set(bm, ele, true);
                }
                bm.header_mut(ele).flag_enable(hflag_nosel);
            }
        }
    }
}

/// `BM_mesh_elem_hflag_enable_test`. The no-select variant of the flag
/// is used when setting, so a hidden element can never become selected;
/// applying other flags to hidden elements is fine.
pub fn bm_mesh_elem_hflag_enable_test(
    bm: &mut BMesh,
    htype: u8,
    hflag: u8,
    respecthide: bool,
    overwrite: bool,
    hflag_test: u8,
) {
    debug_assert_eq!(htype & !(BM_VERT | BM_EDGE | BM_FACE), 0);
    let hflag_nosel = hflag & !BM_ELEM_SELECT;
    for flag_type in [BM_VERT, BM_EDGE, BM_FACE] {
        if htype & flag_type == 0 {
            continue;
        }
        let count = match flag_type {
            BM_VERT => bm.verts.len(),
            BM_EDGE => bm.edges.len(),
            _ => bm.faces.len(),
        };
        for index in 0..count {
            let ele = BMElem {
                htype: flag_type,
                index,
            };
            if respecthide && bm.is_hidden(ele) {
                continue;
            }
            if hflag_test == 0 || bm.header(ele).flag_test(hflag_test) {
                if hflag & BM_ELEM_SELECT != 0 {
                    bm_elem_select_set(bm, ele, true);
                }
                bm.header_mut(ele).flag_enable(hflag_nosel);
            } else if overwrite {
                if hflag & BM_ELEM_SELECT != 0 {
                    bm_elem_select_set(bm, ele, false);
                }
                bm.header_mut(ele).flag_disable(hflag);
            }
        }
    }
}

/// `BM_mesh_elem_hflag_disable_all`.
pub fn bm_mesh_elem_hflag_disable_all(bm: &mut BMesh, htype: u8, hflag: u8, respecthide: bool) {
    bm_mesh_elem_hflag_disable_test(bm, htype, hflag, respecthide, false, 0);
}

/// `BM_mesh_elem_hflag_enable_all`.
pub fn bm_mesh_elem_hflag_enable_all(bm: &mut BMesh, htype: u8, hflag: u8, respecthide: bool) {
    bm_mesh_elem_hflag_enable_test(bm, htype, hflag, respecthide, false, 0);
}

/* ------------------------------------------------------------------ */
/* Mesh hiding.                                                       */

/// Hide a vert unless a connected edge is visible.
fn vert_flush_hide_set(bm: &mut BMesh, v: usize) {
    let hide = !bm_vert_is_edge_visible_any(bm, v);
    bm.verts[v].head.flag_set(BM_ELEM_HIDDEN, hide);
}

/// Hide an edge unless a connected face is visible.
fn edge_flush_hide_set(bm: &mut BMesh, e: usize) {
    let hide = !bm_edge_is_face_visible_any(bm, e);
    bm.edges[e].head.flag_set(BM_ELEM_HIDDEN, hide);
}

/// `BM_vert_hide_set`: vert plus surrounding edges and faces.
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

/// `BM_edge_hide_set`: faces around the edge, then vert flushing.
pub fn bm_edge_hide_set(bm: &mut BMesh, e: usize, hide: bool) {
    debug_assert!(!hide || !bm.is_selected(BMElem::edge(e)));
    for f in bm.edge_faces(e) {
        bm.faces[f].head.flag_set(BM_ELEM_HIDDEN, hide);
    }
    bm.edges[e].head.flag_set(BM_ELEM_HIDDEN, hide);
    let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
    if hide {
        vert_flush_hide_set(bm, v1);
        vert_flush_hide_set(bm, v2);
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
            edge_flush_hide_set(bm, e);
        }
        for v in verts {
            vert_flush_hide_set(bm, v);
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

/// `_bm_elem_hide_set` (`BM_elem_hide_set` macro): always deselect
/// before hiding.
pub fn bm_elem_hide_set(bm: &mut BMesh, ele: BMElem, hide: bool) {
    match ele.htype {
        BM_VERT => {
            if hide {
                bm_vert_select_set(bm, ele.index, false);
            }
            bm_vert_hide_set(bm, ele.index, hide);
        }
        BM_EDGE => {
            if hide {
                bm_edge_select_set(bm, ele.index, false);
            }
            bm_edge_hide_set(bm, ele.index, hide);
        }
        BM_FACE => {
            if hide {
                bm_face_select_set(bm, ele.index, false);
            }
            bm_face_hide_set(bm, ele.index, hide);
        }
        _ => debug_assert!(false, "hide set on loop"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two quads sharing an edge (verts 1-2): 6 verts, 7 edges, 2 faces.
    fn two_quads() -> BMesh {
        let mut bm = BMesh {
            selectmode: SCE_SELECT_VERTEX,
            ..Default::default()
        };
        for co in [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
        ] {
            bm.verts.push(BMVert {
                co,
                no: [0.0, 0.0, 1.0],
                ..Default::default()
            });
        }
        // 0:0-1 1:1-2(shared) 2:2-3 3:3-0 4:1-4 5:4-5 6:5-2
        for (v1, v2) in [(0, 1), (1, 2), (2, 3), (3, 0), (1, 4), (4, 5), (5, 2)] {
            bm.edges.push(BMEdge {
                v1,
                v2,
                ..Default::default()
            });
        }
        for (v, e, f) in [
            (0, 0, 0),
            (1, 1, 0),
            (2, 2, 0),
            (3, 3, 0),
            (1, 4, 1),
            (4, 5, 1),
            (5, 6, 1),
            (2, 1, 1),
        ] {
            bm.loops.push(BMLoop {
                v,
                e,
                f,
                ..Default::default()
            });
        }
        bm.faces.push(BMFace {
            loops: vec![0, 1, 2, 3],
            no: [0.0, 0.0, 1.0],
            ..Default::default()
        });
        bm.faces.push(BMFace {
            loops: vec![4, 5, 6, 7],
            no: [0.0, 0.0, 1.0],
            ..Default::default()
        });
        bm
    }

    #[test]
    fn flush_up_from_verts() {
        let mut bm = two_quads();
        for v in [0, 1, 2, 3] {
            bm_vert_select_set(&mut bm, v, true);
        }
        bm_mesh_select_mode_flush(&mut bm);
        assert_eq!(bm.totvertsel, 4);
        assert_eq!(bm.totedgesel, 4); // quad 0 edges only
        assert_eq!(bm.totfacesel, 1);
        assert!(bm.is_selected(BMElem::face(0)));
        assert!(!bm.is_selected(BMElem::face(1)));
    }

    #[test]
    fn select_mode_clean_face_mode() {
        let mut bm = two_quads();
        bm.selectmode = SCE_SELECT_FACE;
        bm_face_select_set(&mut bm, 0, true);
        // Isolated selected vert in face mode gets cleaned away.
        bm_vert_select_set(&mut bm, 4, true);
        bm_mesh_select_mode_clean(&mut bm);
        assert!(!bm.is_selected(BMElem::vert(4)));
        assert!(bm.is_selected(BMElem::face(0)));
        assert_eq!(bm.totvertsel, 4);
    }

    #[test]
    fn flush_from_verts_deselect() {
        let mut bm = two_quads();
        bm_face_select_set(&mut bm, 0, true);
        bm_face_select_set(&mut bm, 1, true);
        bm_vert_select_set(&mut bm, 0, false);
        bm_mesh_select_flush_from_verts(&mut bm, false);
        assert!(!bm.is_selected(BMElem::face(0)));
        assert!(bm.is_selected(BMElem::face(1)));
        assert_eq!(bm.totfacesel, 1);
    }

    #[test]
    fn hflag_sweeps_and_counts() {
        let mut bm = two_quads();
        bm_mesh_elem_hflag_enable_all(&mut bm, BM_VERT, BM_ELEM_TAG, false);
        assert_eq!(
            bm_mesh_elem_hflag_count_enabled(&bm, BM_VERT, BM_ELEM_TAG, false),
            6
        );
        bm_mesh_elem_hflag_disable_all(&mut bm, BM_VERT | BM_EDGE | BM_FACE, BM_ELEM_SELECT, false);
        assert_eq!(bm.totvertsel, 0);
        // Enable select only where TAG is set, overwriting others.
        bm.verts[0].head.flag_disable(BM_ELEM_TAG);
        bm_mesh_elem_hflag_enable_test(
            &mut bm,
            BM_VERT,
            BM_ELEM_SELECT,
            false,
            true,
            BM_ELEM_TAG,
        );
        assert_eq!(bm.totvertsel, 5);
        assert!(!bm.is_selected(BMElem::vert(0)));
    }

    #[test]
    fn hide_one_face_keeps_shared_edge_visible() {
        let mut bm = two_quads();
        bm_elem_hide_set(&mut bm, BMElem::face(0), true);
        assert!(bm.is_hidden(BMElem::face(0)));
        assert!(!bm.is_hidden(BMElem::edge(1)), "shared edge still visible");
        assert!(bm.is_hidden(BMElem::edge(0)));
        assert!(bm.is_hidden(BMElem::vert(0)));
        assert!(!bm.is_hidden(BMElem::vert(1)));
        bm_elem_hide_set(&mut bm, BMElem::face(0), false);
        assert!(!bm.is_hidden(BMElem::vert(0)));
    }

    #[test]
    fn history_merge_targetmap_chain_and_dedupe() {
        let mut bm = two_quads();
        bm_select_history_store_notest(&mut bm, BMElem::vert(0));
        bm_select_history_store_notest(&mut bm, BMElem::vert(1));
        bm_select_history_store_notest(&mut bm, BMElem::vert(2));
        let mut map = HashMap::new();
        map.insert(BMElem::vert(0), BMElem::vert(1));
        map.insert(BMElem::vert(1), BMElem::vert(2));
        bm_select_history_merge_from_targetmap(&mut bm, Some(&map), None, None, true);
        // 0->2 (chain), 1->2, 2->2: deduped to one entry.
        assert_eq!(bm.selected.len(), 1);
        assert_eq!(bm.selected[0].ele, BMElem::vert(2));
    }

    #[test]
    fn active_and_editselection_geometry() {
        let mut bm = two_quads();
        bm_face_select_set(&mut bm, 1, true);
        bm_select_history_store(&mut bm, BMElem::face(1));
        assert_eq!(bm_mesh_active_face_get(&bm, true, true), Some(1));
        assert_eq!(
            bm_select_history_active_get(&bm).map(|ese| ese.ele),
            Some(BMElem::face(1))
        );
        let ese = BMEditSelection::new(BMElem::face(1));
        assert_eq!(bm_editselection_center(&bm, &ese), [1.5, 0.5, 0.0]);
        assert_eq!(bm_editselection_normal(&bm, &ese), [0.0, 0.0, 1.0]);
        let plane = bm_editselection_plane(&bm, &ese, None);
        assert!(plane[2].abs() < 1e-6, "tangent lies in face plane");
    }

    #[test]
    fn mode_set_flushes() {
        let mut bm = two_quads();
        bm_vert_select_set(&mut bm, 0, true);
        bm_vert_select_set(&mut bm, 1, true);
        // Upstream `BM_mesh_select_mode_set` to EDGE only re-settles
        // already-selected edges and flushes edge->face; vert->edge
        // flushing happens only in VERTEX mode
        // (`BM_mesh_select_mode_flush_ex`), so edge 0 stays unselected.
        bm_mesh_select_mode_set(&mut bm, SCE_SELECT_EDGE);
        assert!(!bm.is_selected(BMElem::edge(0)));
        assert_eq!(bm.selectmode, SCE_SELECT_EDGE);
        // Switching to VERTEX flushes verts up to edge 0, and switching
        // back to EDGE then keeps it (and its verts) selected.
        bm_mesh_select_mode_set(&mut bm, SCE_SELECT_VERTEX);
        assert!(bm.is_selected(BMElem::edge(0)));
        bm_mesh_select_mode_set(&mut bm, SCE_SELECT_EDGE);
        assert!(bm.is_selected(BMElem::edge(0)));
        assert!(bm.is_selected(BMElem::vert(0)));
        assert!(bm.is_selected(BMElem::vert(1)));
        assert!(!bm.is_selected(BMElem::face(0)));
    }
}
