// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_log.cc`
// (commit 7d892b4e). Write-only conversion: tests are written but not run.
//
// The BMLog stores undo/redo steps as a BMesh is modified, recording only
// changes: adding/removing vertices and faces, moving vertices, setting
// vertex paint-mask values and hflags. Only triangles are supported.
//
// Local model: elements live in `Option` slots (killed elements leave
// holes, restored elements take new slots, exactly as upstream element
// pointers change across undo/redo). Each live vert/face has a unique
// `u32` ID from the unused-ID pool; log entries key their records by ID.
// This `.cc` port additionally models edges: restoring a face recreates
// its edges, and unmaking a face kills edges left wire, as upstream.
// The paint-mask custom-data offset is carried as `cd_vert_mask_offset`
// (`-1` = no layer); the single mask layer is stored on the vertex.
// Entry allocation pools upstream (`Pool<BMLogVert>` plus allocated
// lists) become owned map values plus allocation counters used by the
// entry-free consistency check.

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_log.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 888;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type Float3 = [f32; 3];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMVert {
    pub co: Float3,
    pub no: Float3,
    pub hflag: u8,
    /// Paint-mask value (`.sculpt_mask`); zero when no layer exists.
    pub mask: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BMFace {
    /// Triangle vertex slots in winding order.
    pub verts: [usize; 3],
    /// Edge slots between consecutive verts (loop edges).
    pub edges: [usize; 3],
    pub hflag: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMEdge {
    pub v1: usize,
    pub v2: usize,
    pub hflag: u8,
}

/// Minimal local `BMesh`: slot storage for verts and triangle faces.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<Option<BMVert>>,
    pub edges: Vec<Option<BMEdge>>,
    pub faces: Vec<Option<BMFace>>,
    /// Whether a `.sculpt_mask` layer exists (mask offsets upstream).
    pub has_mask_layer: bool,
    /// Whether a `.sculpt_face_set` layer exists.
    pub has_face_set_layer: bool,
    /// Face-set value per face slot, when the layer exists.
    pub face_sets: Vec<i32>,
}

impl BMesh {
    pub fn totvert(&self) -> i32 {
        self.verts.iter().filter(|v| v.is_some()).count() as i32
    }
    pub fn totface(&self) -> i32 {
        self.faces.iter().filter(|f| f.is_some()).count() as i32
    }
    pub fn totedge(&self) -> i32 {
        self.edges.iter().filter(|e| e.is_some()).count() as i32
    }
    /// Loops are implicit in triangle faces: three per face.
    pub fn totloop(&self) -> i32 {
        self.totface() * 3
    }
    pub fn vert_create(&mut self, co: Float3) -> usize {
        let vert = BMVert {
            co,
            ..Default::default()
        };
        match self.verts.iter().position(|v| v.is_none()) {
            Some(i) => {
                self.verts[i] = Some(vert);
                i
            }
            None => {
                self.verts.push(Some(vert));
                self.verts.len() - 1
            }
        }
    }
    /// Find or create the edge between two verts (`BM_edge_create`
    /// returns the existing edge when present).
    pub fn edge_create(&mut self, v1: usize, v2: usize) -> usize {
        if let Some(i) = self.edges.iter().position(|e| {
            e.as_ref()
                .is_some_and(|e| (e.v1 == v1 && e.v2 == v2) || (e.v1 == v2 && e.v2 == v1))
        }) {
            return i;
        }
        let edge = BMEdge { v1, v2, hflag: 0 };
        match self.edges.iter().position(|e| e.is_none()) {
            Some(i) => {
                self.edges[i] = Some(edge);
                i
            }
            None => {
                self.edges.push(Some(edge));
                self.edges.len() - 1
            }
        }
    }
    /// `BM_face_create_verts` for a triangle: creates missing edges.
    pub fn face_create(&mut self, verts: [usize; 3]) -> usize {
        let edges = [
            self.edge_create(verts[0], verts[1]),
            self.edge_create(verts[1], verts[2]),
            self.edge_create(verts[2], verts[0]),
        ];
        let face = BMFace {
            verts,
            edges,
            hflag: 0,
        };
        match self.faces.iter().position(|f| f.is_none()) {
            Some(i) => {
                self.faces[i] = Some(face);
                if self.face_sets.len() <= i {
                    self.face_sets.resize(i + 1, 0);
                }
                i
            }
            None => {
                self.faces.push(Some(face));
                self.face_sets.push(0);
                self.faces.len() - 1
            }
        }
    }
    /// Whether an edge is used by no face (`BM_edge_is_wire`).
    pub fn edge_is_wire(&self, e: usize) -> bool {
        !self
            .faces
            .iter()
            .flatten()
            .any(|f| f.edges.contains(&e))
    }
    pub fn edge_kill(&mut self, e: usize) {
        self.edges[e] = None;
    }
    /// `BM_vert_kill`: also removes incident edges (faces using the
    /// vert must already be gone, as in log unmake order).
    pub fn vert_kill(&mut self, v: usize) {
        for e in 0..self.edges.len() {
            if self.edges[e].is_some_and(|e| e.v1 == v || e.v2 == v) {
                self.edges[e] = None;
            }
        }
        self.verts[v] = None;
    }
    pub fn face_kill(&mut self, f: usize) {
        self.faces[f] = None;
    }
}

/// Element identity in the log's ID maps (`BMElem *` upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BMElem {
    Vert(usize),
    Face(usize),
}

/// `RangeTreeUInt`: pool of unused IDs. Released IDs are reused before
/// fresh ones are minted.
#[derive(Clone, Debug, Default)]
pub struct RangeTreeUInt {
    unused: BTreeSet<u32>,
    next: u32,
}

impl RangeTreeUInt {
    pub fn new() -> Self {
        Self::default()
    }
    /// `range_tree_uint_take_any`.
    pub fn take_any(&mut self) -> u32 {
        if let Some(&id) = self.unused.iter().next() {
            self.unused.remove(&id);
            id
        } else {
            let id = self.next;
            self.next += 1;
            id
        }
    }
    /// `range_tree_uint_release`: return an ID to the pool.
    pub fn release(&mut self, id: u32) {
        self.unused.insert(id);
    }
    /// `range_tree_uint_retake`: mark an ID as used again.
    pub fn retake(&mut self, id: u32) {
        self.unused.remove(&id);
        if id >= self.next {
            for free in self.next..id {
                self.unused.insert(free);
            }
            self.next = id + 1;
        }
    }
    pub fn is_unused(&self, id: u32) -> bool {
        self.unused.contains(&id) || id >= self.next
    }
}

/// Stored vertex state (`BMLogVert`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BMLogVert {
    pub position: Float3,
    pub normal: Float3,
    pub hflag: u8,
    pub mask: f32,
}

/// Stored face state (`BMLogFace`): vertex IDs plus hflag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMLogFace {
    pub v_ids: [u32; 3],
    pub hflag: u8,
}

/// One undo step (`BMLogEntry`): ID-keyed records of what changed.
#[derive(Clone, Debug, Default)]
pub struct BMLogEntry {
    pub deleted_verts: BTreeMap<u32, BMLogVert>,
    pub deleted_faces: BTreeMap<u32, BMLogFace>,
    pub added_verts: BTreeMap<u32, BMLogVert>,
    pub added_faces: BTreeMap<u32, BMLogFace>,
    pub modified_verts: BTreeMap<u32, BMLogVert>,
    pub modified_faces: BTreeMap<u32, BMLogFace>,
    /// Allocation counters mirroring the upstream pools/allocated lists.
    pub allocated_verts: usize,
    pub allocated_faces: usize,
    /// Whether this entry is attached to a log (`entry->log != nullptr`).
    /// Not guaranteed valid upstream; here it is maintained exactly.
    pub has_log: bool,
}

impl BMLogEntry {
    fn all_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.deleted_verts
            .keys()
            .chain(self.deleted_faces.keys())
            .chain(self.added_verts.keys())
            .chain(self.added_faces.keys())
            .chain(self.modified_verts.keys())
            .chain(self.modified_faces.keys())
            .copied()
    }
    fn clear(&mut self) {
        self.deleted_verts.clear();
        self.deleted_faces.clear();
        self.added_verts.clear();
        self.added_faces.clear();
        self.modified_verts.clear();
        self.modified_faces.clear();
    }
}

/// The undo log (`BMLog`).
#[derive(Clone, Debug, Default)]
pub struct BMLog {
    pub unused_ids: RangeTreeUInt,
    pub id_to_elem: HashMap<u32, BMElem>,
    pub elem_to_id: HashMap<BMElem, u32>,
    /// Entries oldest to most recent.
    pub entries: Vec<BMLogEntry>,
    /// Index of the current entry; `None` means the original mesh
    /// (nothing to undo), last index means nothing to redo.
    pub current_entry: Option<usize>,
}

impl BMLog {
    fn vert_id_get(&self, v: usize) -> u32 {
        self.elem_to_id[&BMElem::Vert(v)]
    }
    fn face_id_get(&self, f: usize) -> u32 {
        self.elem_to_id[&BMElem::Face(f)]
    }
    fn vert_id_set(&mut self, v: usize, id: u32) {
        self.id_to_elem.insert(id, BMElem::Vert(v));
        self.elem_to_id.insert(BMElem::Vert(v), id);
    }
    fn face_id_set(&mut self, f: usize, id: u32) {
        self.id_to_elem.insert(id, BMElem::Face(f));
        self.elem_to_id.insert(BMElem::Face(f), id);
    }
    fn vert_from_id(&self, id: u32) -> usize {
        match self.id_to_elem[&id] {
            BMElem::Vert(v) => v,
            BMElem::Face(_) => panic!("log ID {id} is a face, expected vert"),
        }
    }
    fn face_from_id(&self, id: u32) -> usize {
        match self.id_to_elem[&id] {
            BMElem::Face(f) => f,
            BMElem::Vert(_) => panic!("log ID {id} is a vert, expected face"),
        }
    }
    fn current(&mut self) -> &mut BMLogEntry {
        let i = self.current_entry.expect("log has a current entry");
        &mut self.entries[i]
    }
}

/// `vert_mask_get`: zero when no paint-mask layer is present.
pub fn vert_mask_get(bm: &BMesh, v: usize, cd_vert_mask_offset: i32) -> f32 {
    if cd_vert_mask_offset != -1 {
        bm.verts[v].as_ref().expect("live vert").mask
    } else {
        0.0
    }
}

/// `vert_mask_set`: no effect when no paint-mask layer is present.
pub fn vert_mask_set(bm: &mut BMesh, v: usize, new_mask: f32, cd_vert_mask_offset: i32) {
    if cd_vert_mask_offset != -1 {
        bm.verts[v].as_mut().expect("live vert").mask = new_mask;
    }
}

/// The mask offset for this mesh's `.sculpt_mask` layer, or -1.
pub fn cd_vert_mask_offset(bm: &BMesh) -> i32 {
    if bm.has_mask_layer {
        0
    } else {
        -1
    }
}

/// `bm_log_vert_bmvert_copy`.
fn bm_log_vert_bmvert_copy(lv: &mut BMLogVert, bm: &BMesh, v: usize, cd_vert_mask_offset: i32) {
    let vert = bm.verts[v].as_ref().expect("live vert");
    lv.position = vert.co;
    lv.normal = vert.no;
    lv.mask = vert_mask_get(bm, v, cd_vert_mask_offset);
    lv.hflag = vert.hflag;
}

fn log_vert_from_bmvert(bm: &BMesh, v: usize) -> BMLogVert {
    let mut lv = BMLogVert::default();
    bm_log_vert_bmvert_copy(&mut lv, bm, v, cd_vert_mask_offset(bm));
    lv
}

/// `bm_log_vert_alloc`: allocate a record in the current entry.
fn bm_log_vert_alloc(bm: &BMesh, log: &mut BMLog, v: usize, cd_vert_mask_offset: i32) -> BMLogVert {
    log.current().allocated_verts += 1;
    let mut lv = BMLogVert::default();
    bm_log_vert_bmvert_copy(&mut lv, bm, v, cd_vert_mask_offset);
    lv
}

/// `bm_log_face_alloc`: allocate a record in the current entry.
/// Only triangles are supported.
fn bm_log_face_alloc(bm: &BMesh, log: &mut BMLog, f: usize) -> BMLogFace {
    log.current().allocated_faces += 1;
    log_face_from_bmface(bm, log, f)
}

/// `bm_log_entry_create`.
fn bm_log_entry_create() -> BMLogEntry {
    BMLogEntry::default()
}

/// `bm_log_entry_free`: consistency-check then clear an entry's records
/// (the entry itself is dropped by the caller).
fn bm_log_entry_free(entry: &mut BMLogEntry) {
    debug_assert!(entry.allocated_verts >= entry.added_verts.len());
    debug_assert!(entry.allocated_faces >= entry.added_faces.len());
    entry.clear();
    entry.allocated_verts = 0;
    entry.allocated_faces = 0;
}

fn log_face_from_bmface(bm: &BMesh, log: &BMLog, f: usize) -> BMLogFace {
    let face = bm.faces[f].as_ref().expect("live face");
    BMLogFace {
        v_ids: [
            log.vert_id_get(face.verts[0]),
            log.vert_id_get(face.verts[1]),
            log.vert_id_get(face.verts[2]),
        ],
        hflag: face.hflag,
    }
}

/// Assign unique IDs to all vertices and faces already in the mesh.
fn bm_log_assign_ids(bm: &BMesh, log: &mut BMLog) {
    for v in 0..bm.verts.len() {
        if bm.verts[v].is_some() {
            let id = log.unused_ids.take_any();
            log.vert_id_set(v, id);
        }
    }
    for f in 0..bm.faces.len() {
        if bm.faces[f].is_some() {
            let id = log.unused_ids.take_any();
            log.face_id_set(f, id);
        }
    }
}

/// `BM_log_create`: allocate, initialize, and assign a new log.
pub fn bm_log_create(bm: &BMesh) -> BMLog {
    let mut log = BMLog::default();
    bm_log_assign_ids(bm, &mut log);
    log
}

/// `BM_log_from_existing_entries_create`: rebuild a log around existing
/// entries; `entry_index` is the last entry of the prior log. The
/// unused-ID pool is initialized by retaking every ID the entries use.
/// (Upstream follows `prev`/`next` links; here the entry list is given.)
pub fn bm_log_from_existing_entries_create(
    bm: &BMesh,
    entries: Vec<BMLogEntry>,
    entry_index: usize,
) -> BMLog {
    let mut log = bm_log_create(bm);
    log.current_entry = if entry_index > 0 {
        Some(entry_index)
    } else {
        None
    };
    log.entries = entries;
    for entry in &mut log.entries {
        entry.has_log = true;
    }
    let ids: Vec<u32> = log.entries.iter().flat_map(|e| e.all_ids()).collect();
    for id in ids {
        log.unused_ids.retake(id);
    }
    log
}

/// `BM_log_free`: consume the log. Entries are dropped with it (upstream
/// leaves entry freeing to the undo system; here ownership is explicit).
pub fn bm_log_free(mut log: BMLog) {
    // Clear the log references within each entry; entries themselves are
    // owned here and dropped with the log (upstream leaves them to the
    // undo system).
    for entry in &mut log.entries {
        entry.has_log = false;
    }
}

/// `BM_log_entry_add`: start a new entry, appended and made current.
pub fn bm_log_entry_add(log: &mut BMLog) -> usize {
    let mut entry = bm_log_entry_create();
    entry.has_log = true;
    log.entries.push(entry);
    let index = log.entries.len() - 1;
    log.current_entry = Some(index);
    index
}

/// `BM_log_cleanup_entry`: mark all IDs used by the entry as used in the
/// pool, then clear its records.
pub fn bm_log_cleanup_entry(log: &mut BMLog, entry_index: usize) {
    if !log.entries[entry_index].has_log {
        return;
    }
    let ids: Vec<u32> = log.entries[entry_index].all_ids().collect();
    for id in ids {
        log.unused_ids.retake(id);
    }
    log.entries[entry_index].clear();
}

/// `BM_log_entry_drop`: remove the first or last entry (dropping from
/// the middle asserts upstream). IDs of faces/verts added by a dropped
/// last entry return to the pool.
pub fn bm_log_entry_drop(log: &mut BMLog, entry_index: usize) {
    assert!(
        entry_index == 0 || entry_index + 1 == log.entries.len(),
        "cannot drop BMLogEntry from middle"
    );
    if entry_index + 1 == log.entries.len() && entry_index != 0 {
        let released: Vec<u32> = log.entries[entry_index]
            .added_faces
            .keys()
            .chain(log.entries[entry_index].added_verts.keys())
            .copied()
            .collect();
        for id in released {
            log.unused_ids.release(id);
        }
    }
    let mut dropped = log.entries.remove(entry_index);
    bm_log_entry_free(&mut dropped);
    if log.current_entry == Some(entry_index) {
        log.current_entry = entry_index.checked_sub(1);
    } else if let Some(current) = log.current_entry {
        if current > entry_index {
            log.current_entry = Some(current - 1);
        }
    }
}

fn bm_log_verts_unmake(bm: &mut BMesh, log: &BMLog, verts: &mut BTreeMap<u32, BMLogVert>) {
    for (id, lv) in verts.iter_mut() {
        let v = log.vert_from_id(*id);
        *lv = log_vert_from_bmvert(bm, v);
        bm.vert_kill(v);
    }
}

fn bm_log_faces_unmake(bm: &mut BMesh, log: &BMLog, faces: &BTreeMap<u32, BMLogFace>) {
    for id in faces.keys() {
        let f = log.face_from_id(*id);
        let e_tri = bm.faces[f].as_ref().expect("live face").edges;
        bm.face_kill(f);
        // Remove any edges left wire.
        for e in e_tri {
            if bm.edge_is_wire(e) {
                bm.edge_kill(e);
            }
        }
    }
}

fn bm_log_verts_restore(bm: &mut BMesh, log: &mut BMLog, verts: &BTreeMap<u32, BMLogVert>) {
    for (id, lv) in verts {
        let v = bm.vert_create(lv.position);
        let vert = bm.verts[v].as_mut().unwrap();
        vert.no = lv.normal;
        vert.hflag = lv.hflag;
        if bm.has_mask_layer {
            vert.mask = lv.mask;
        }
        log.vert_id_set(v, *id);
    }
}

fn bm_log_faces_restore(bm: &mut BMesh, log: &mut BMLog, faces: &BTreeMap<u32, BMLogFace>) {
    for (id, lf) in faces {
        let verts = [
            log.vert_from_id(lf.v_ids[0]),
            log.vert_from_id(lf.v_ids[1]),
            log.vert_from_id(lf.v_ids[2]),
        ];
        let f = bm.face_create(verts);
        bm.faces[f].as_mut().unwrap().hflag = lf.hflag;
        log.face_id_set(f, *id);
        if bm.has_face_set_layer {
            // Ensure face sets have valid values (upstream fix for #80174).
            bm.face_sets[f] = 1;
        }
    }
}

fn bm_log_vert_values_swap(bm: &mut BMesh, log: &BMLog, verts: &mut BTreeMap<u32, BMLogVert>) {
    for (id, lv) in verts.iter_mut() {
        let v = log.vert_from_id(*id);
        let vert = bm.verts[v].as_mut().expect("live vert");
        std::mem::swap(&mut vert.co, &mut lv.position);
        std::mem::swap(&mut vert.no, &mut lv.normal);
        std::mem::swap(&mut vert.hflag, &mut lv.hflag);
        if bm.has_mask_layer {
            std::mem::swap(&mut vert.mask, &mut lv.mask);
        }
    }
}

fn bm_log_face_values_swap(bm: &mut BMesh, log: &BMLog, faces: &mut BTreeMap<u32, BMLogFace>) {
    for (id, lf) in faces.iter_mut() {
        let f = log.face_from_id(*id);
        let face = bm.faces[f].as_mut().expect("live face");
        std::mem::swap(&mut face.hflag, &mut lf.hflag);
    }
}

/// `BM_log_undo`: undo one entry; no effect when nothing is left.
pub fn bm_log_undo(bm: &mut BMesh, log: &mut BMLog) {
    let Some(index) = log.current_entry else {
        return;
    };
    log.current_entry = index.checked_sub(1);
    let mut entry = std::mem::take(&mut log.entries[index]);
    bm_log_faces_unmake(bm, log, &entry.added_faces);
    bm_log_verts_unmake(bm, log, &mut entry.added_verts);
    bm_log_verts_restore(bm, log, &entry.deleted_verts);
    bm_log_faces_restore(bm, log, &entry.deleted_faces);
    bm_log_vert_values_swap(bm, log, &mut entry.modified_verts);
    bm_log_face_values_swap(bm, log, &mut entry.modified_faces);
    log.entries[index] = entry;
}

/// `BM_log_redo`: redo one entry; no effect when nothing is left.
pub fn bm_log_redo(bm: &mut BMesh, log: &mut BMLog) {
    let index = match log.current_entry {
        None if !log.entries.is_empty() => 0,
        Some(i) if i + 1 < log.entries.len() => i + 1,
        _ => return,
    };
    log.current_entry = Some(index);
    let mut entry = std::mem::take(&mut log.entries[index]);
    bm_log_faces_unmake(bm, log, &entry.deleted_faces);
    bm_log_verts_unmake(bm, log, &mut entry.deleted_verts);
    bm_log_verts_restore(bm, log, &entry.added_verts);
    bm_log_faces_restore(bm, log, &entry.added_faces);
    bm_log_vert_values_swap(bm, log, &mut entry.modified_verts);
    bm_log_face_values_swap(bm, log, &mut entry.modified_faces);
    log.entries[index] = entry;
}

/// `BM_log_vert_before_modified`: log a vertex before it is modified.
/// Added-in-this-entry verts update their added record; others store
/// their original state in the modified map (first call wins).
pub fn bm_log_vert_before_modified(bm: &BMesh, log: &mut BMLog, v: usize) {
    let v_id = log.vert_id_get(v);
    let record = bm_log_vert_alloc(bm, log, v, cd_vert_mask_offset(bm));
    let entry = log.current();
    if let Some(lv) = entry.added_verts.get_mut(&v_id) {
        *lv = record;
    } else {
        entry.modified_verts.entry(v_id).or_insert(record);
    }
}

/// `BM_log_vert_added`: assign a fresh ID and log the new vertex.
pub fn bm_log_vert_added(bm: &BMesh, log: &mut BMLog, v: usize) {
    let v_id = log.unused_ids.take_any();
    log.vert_id_set(v, v_id);
    let record = bm_log_vert_alloc(bm, log, v, cd_vert_mask_offset(bm));
    log.current().added_verts.insert(v_id, record);
}

/// `BM_log_face_modified`: log face header flags before modification.
pub fn bm_log_face_modified(bm: &BMesh, log: &mut BMLog, f: usize) {
    let f_id = log.face_id_get(f);
    let record = bm_log_face_alloc(bm, log, f);
    log.current().modified_faces.insert(f_id, record);
}

/// `BM_log_face_added`: assign a fresh ID and log the new face.
/// Only triangles are supported.
pub fn bm_log_face_added(bm: &BMesh, log: &mut BMLog, f: usize) {
    let f_id = log.unused_ids.take_any();
    log.face_id_set(f, f_id);
    let record = bm_log_face_alloc(bm, log, f);
    log.current().added_faces.insert(f_id, record);
}

/// `BM_log_vert_removed`: log a vertex as removed. Verts added in this
/// entry are forgotten and their ID released; others go to the deleted
/// map, keeping any pre-modification record as the original state.
pub fn bm_log_vert_removed(bm: &BMesh, log: &mut BMLog, v: usize) {
    let v_id = log.vert_id_get(v);
    let record = bm_log_vert_alloc(bm, log, v, cd_vert_mask_offset(bm));
    let entry = log.current();
    if entry.added_verts.remove(&v_id).is_some() {
        log.unused_ids.release(v_id);
    } else {
        let original = entry.modified_verts.remove(&v_id).unwrap_or(record);
        entry.deleted_verts.insert(v_id, original);
    }
}

/// `BM_log_face_removed`.
pub fn bm_log_face_removed(bm: &BMesh, log: &mut BMLog, f: usize) {
    let f_id = log.face_id_get(f);
    let record = bm_log_face_alloc(bm, log, f);
    let entry = log.current();
    if entry.added_faces.remove(&f_id).is_some() {
        log.unused_ids.release(f_id);
    } else {
        entry.deleted_faces.insert(f_id, record);
    }
}

/// `BM_log_all_added`: log all vertices/faces as added.
pub fn bm_log_all_added(bm: &BMesh, log: &mut BMLog) {
    for v in 0..bm.verts.len() {
        if bm.verts[v].is_some() {
            bm_log_vert_added(bm, log, v);
        }
    }
    for f in 0..bm.faces.len() {
        if bm.faces[f].is_some() {
            bm_log_face_added(bm, log, f);
        }
    }
}

/// `BM_log_before_all_removed`: log all vertices/faces as removed.
pub fn bm_log_before_all_removed(bm: &BMesh, log: &mut BMLog) {
    for f in 0..bm.faces.len() {
        if bm.faces[f].is_some() {
            bm_log_face_removed(bm, log, f);
        }
    }
    for v in 0..bm.verts.len() {
        if bm.verts[v].is_some() {
            bm_log_vert_removed(bm, log, v);
        }
    }
}

/// `BM_log_find_original_vert_co`.
pub fn bm_log_find_original_vert_co<'a>(log: &'a BMLog, v: usize) -> Option<&'a Float3> {
    let entry = &log.entries[log.current_entry?];
    let v_id = log.vert_id_get(v);
    entry.modified_verts.get(&v_id).map(|lv| &lv.position)
}

/// `BM_log_find_original_vert_mask`.
pub fn bm_log_find_original_vert_mask<'a>(log: &'a BMLog, v: usize) -> Option<&'a f32> {
    let entry = &log.entries[log.current_entry?];
    let v_id = log.vert_id_get(v);
    entry.modified_verts.get(&v_id).map(|lv| &lv.mask)
}

/// `BM_log_original_vert_data`: original coords and normal in one lookup.
pub fn bm_log_original_vert_data(log: &BMLog, v: usize) -> (Float3, Float3) {
    let entry = &log.entries[log.current_entry.expect("current entry")];
    let lv = &entry.modified_verts[&log.vert_id_get(v)];
    (lv.position, lv.normal)
}

/// `BM_log_current_entry` (debug/testing upstream).
pub fn bm_log_current_entry(log: &BMLog) -> Option<usize> {
    log.current_entry
}

/// `BM_log_unused_ids` (debug/testing upstream).
pub fn bm_log_unused_ids(log: &BMLog) -> &RangeTreeUInt {
    &log.unused_ids
}

/// `BM_log_print` (debug upstream): entry list with the current marked.
pub fn bm_log_print(log: &BMLog, description: &str) -> String {
    let mut out = format!("{description}:\n");
    let current = " <-- current";
    out.push_str(&format!(
        "    {:2}: [ initial ]{}\n",
        0,
        if log.current_entry.is_none() {
            current
        } else {
            ""
        }
    ));
    for i in 0..log.entries.len() {
        out.push_str(&format!(
            "    {:2}: [entry {}]{}\n",
            i + 1,
            i,
            if log.current_entry == Some(i) {
                current
            } else {
                ""
            }
        ));
    }
    out
}

/// `BM_log_print_entry` (debug upstream).
pub fn bm_log_print_entry(bm: Option<&BMesh>, entry: &BMLogEntry) -> String {
    let mut out = String::new();
    match bm {
        Some(bm) => {
            out.push_str(&format!(
                "BM {{ totvert={} totedge={} totloop={} faces_num={}\n",
                bm.totvert(),
                bm.totedge(),
                bm.totloop(),
                bm.totface()
            ));
            if bm.totvert() == 0 {
                out.push_str("BM_log_print_entry: Warning: empty bmesh\n");
            }
        }
        None => out.push_str(
            "BM { totvert=unknown totedge=unknown totloop=unknown faces_num=unknown\n",
        ),
    }
    out.push_str(&format!(
        "v | added: {}, removed: {}, modified: {}\n",
        entry.added_verts.len(),
        entry.deleted_verts.len(),
        entry.modified_verts.len()
    ));
    out.push_str(&format!(
        "f | added: {}, removed: {}, modified: {}\n",
        entry.added_faces.len(),
        entry.deleted_faces.len(),
        entry.modified_faces.len()
    ));
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle() -> BMesh {
        let mut bm = BMesh::default();
        let a = bm.vert_create([0.0, 0.0, 0.0]);
        let b = bm.vert_create([1.0, 0.0, 0.0]);
        let c = bm.vert_create([0.0, 1.0, 0.0]);
        bm.face_create([a, b, c]);
        bm
    }

    #[test]
    fn undo_redo_move_and_add() {
        let mut bm = triangle();
        let mut log = bm_log_create(&bm);
        bm_log_entry_add(&mut log);
        // Move vert 0, add a new vert.
        bm_log_vert_before_modified(&bm, &mut log, 0);
        bm.verts[0].as_mut().unwrap().co = [5.0, 0.0, 0.0];
        let d = bm.vert_create([2.0, 2.0, 0.0]);
        bm_log_vert_added(&bm, &mut log, d);
        assert_eq!(bm.totvert(), 4);
        assert_eq!(
            bm_log_find_original_vert_co(&log, 0),
            Some(&[0.0, 0.0, 0.0])
        );

        bm_log_undo(&mut bm, &mut log);
        assert_eq!(bm.totvert(), 3);
        assert_eq!(bm.verts[0].as_ref().unwrap().co, [0.0, 0.0, 0.0]);

        bm_log_redo(&mut bm, &mut log);
        assert_eq!(bm.totvert(), 4);
        assert_eq!(bm.verts[0].as_ref().unwrap().co, [5.0, 0.0, 0.0]);
        // Redo at the end is a no-op.
        bm_log_redo(&mut bm, &mut log);
        assert_eq!(bm.totvert(), 4);
    }

    #[test]
    fn undo_restores_deleted_face() {
        let mut bm = triangle();
        let mut log = bm_log_create(&bm);
        bm_log_entry_add(&mut log);
        bm_log_face_removed(&bm, &mut log, 0);
        bm.face_kill(0);
        assert_eq!(bm.totface(), 0);
        bm_log_undo(&mut bm, &mut log);
        assert_eq!(bm.totface(), 1);
        bm_log_redo(&mut bm, &mut log);
        assert_eq!(bm.totface(), 0);
    }

    #[test]
    fn undo_added_face_kills_wire_edges() {
        let mut bm = triangle();
        assert_eq!(bm.totedge(), 3);
        let mut log = bm_log_create(&bm);
        bm_log_entry_add(&mut log);
        // Add a second triangle sharing edge (1,2): two new edges.
        let d = bm.vert_create([2.0, 1.0, 0.0]);
        bm_log_vert_added(&bm, &mut log, d);
        let f = bm.face_create([1, 2, d]);
        bm_log_face_added(&bm, &mut log, f);
        assert_eq!(bm.totedge(), 5);
        bm_log_undo(&mut bm, &mut log);
        assert_eq!(bm.totface(), 1);
        assert_eq!(bm.totedge(), 3, "shared edge survives, wire edges die");
        bm_log_redo(&mut bm, &mut log);
        assert_eq!(bm.totface(), 2);
        assert_eq!(bm.totedge(), 5);
    }

    #[test]
    fn mask_round_trip_through_undo() {
        let mut bm = triangle();
        bm.has_mask_layer = true;
        bm.verts[0].as_mut().unwrap().mask = 0.25;
        let mut log = bm_log_create(&bm);
        bm_log_entry_add(&mut log);
        bm_log_vert_before_modified(&bm, &mut log, 0);
        let mask_offset = cd_vert_mask_offset(&bm);
        vert_mask_set(&mut bm, 0, 0.75, mask_offset);
        assert_eq!(bm_log_find_original_vert_mask(&log, 0), Some(&0.25));
        bm_log_undo(&mut bm, &mut log);
        assert_eq!(bm.verts[0].as_ref().unwrap().mask, 0.25);
        bm_log_redo(&mut bm, &mut log);
        assert_eq!(bm.verts[0].as_ref().unwrap().mask, 0.75);
    }

    #[test]
    fn id_pool_reuse_and_retake() {
        let mut pool = RangeTreeUInt::new();
        assert_eq!(pool.take_any(), 0);
        assert_eq!(pool.take_any(), 1);
        pool.release(0);
        assert_eq!(pool.take_any(), 0);
        pool.retake(5);
        assert!(pool.is_unused(3));
        assert!(!pool.is_unused(5));
        assert_eq!(pool.take_any(), 2);
    }
}
