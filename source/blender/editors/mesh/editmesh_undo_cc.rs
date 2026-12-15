//! Edit-mesh undo: snapshot encode/decode of mesh elements and custom
//! data layers, with run-length encoding for uniform layers and
//! chunked storage sizing, over stand-in element arrays.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_undo.cc";
pub const ORIGINAL_LINES: u32 = 1344;
pub const STATUS: &str = "written-partial: BMesh/DNA element layout, arraystore integration, depsgraph/object lookup and undo-system registration omitted; snapshot, RLE, chunking and restore logic implemented over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerDomain { Vert, Edge, Face, Loop }
#[derive(Clone, Debug, PartialEq)]
pub struct CustomDataLayer {
    pub name: String,
    pub domain: LayerDomain,
    /// Byte size of one element.
    pub elem_size: usize,
    pub data: Vec<u8>,
}
impl CustomDataLayer {
    pub fn elem_count(&self) -> usize { if self.elem_size == 0 { 0 } else { self.data.len() / self.elem_size } }
    /// Uniform layers (all elements equal) compress well with RLE.
    pub fn is_uniform(&self) -> bool {
        if self.elem_size == 0 || self.data.len() <= self.elem_size { return true; }
        self.data.chunks_exact(self.elem_size).all(|c| c == &self.data[..self.elem_size])
    }
}

/// Whether a layer should use run-length encoding: worthwhile only for
/// larger layers whose first elements repeat (mirrors the original's
/// heuristic of sampling uniformity).
pub fn um_customdata_layer_use_rle(layer: &CustomDataLayer) -> bool {
    layer.elem_count() >= 64 && layer.is_uniform()
}

/// RLE format: runs of (count: u32 LE, element bytes). Only exact
/// repeats of whole elements are merged.
pub fn rle_encode(data: &[u8], elem_size: usize) -> Vec<u8> {
    let mut out = Vec::new();
    if elem_size == 0 { return data.to_vec(); }
    let elems: Vec<&[u8]> = data.chunks_exact(elem_size).collect();
    let mut i = 0;
    while i < elems.len() {
        let mut run = 1usize;
        while i + run < elems.len() && elems[i + run] == elems[i] && run < u32::MAX as usize { run += 1; }
        out.extend_from_slice(&(run as u32).to_le_bytes());
        out.extend_from_slice(elems[i]);
        i += run;
    }
    out
}
pub fn rle_decode(data: &[u8], elem_size: usize, expected_elems: usize) -> Option<Vec<u8>> {
    if elem_size == 0 { return Some(data.to_vec()); }
    let mut out = Vec::with_capacity(expected_elems * elem_size);
    let mut pos = 0;
    while pos < data.len() {
        if pos + 4 + elem_size > data.len() { return None; }
        let run = u32::from_le_bytes(data[pos..pos + 4].try_into().ok()?) as usize;
        pos += 4;
        let elem = &data[pos..pos + elem_size];
        pos += elem_size;
        for _ in 0..run { out.extend_from_slice(elem); }
        if out.len() > expected_elems * elem_size { return None; }
    }
    if out.len() == expected_elems * elem_size { Some(out) } else { None }
}

/// Chunk size for arraystore-style storage: power-of-two-ish sizing
/// balancing chunk count against per-chunk overhead.
pub fn array_chunk_size_calc(elem_size: usize, elem_count: usize) -> usize {
    if elem_size == 0 || elem_count == 0 { return 0; }
    // Aim for ~64KiB chunks, at least 16 elements, at most all elements.
    let by_bytes = (64 * 1024) / elem_size;
    by_bytes.clamp(16, elem_count.max(16)).min(elem_count.max(1))
}
pub fn chunk_count(elem_size: usize, elem_count: usize) -> usize {
    let chunk = array_chunk_size_calc(elem_size, elem_count);
    if chunk == 0 { 0 } else { elem_count.div_ceil(chunk) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndoMesh {
    pub vert_co: Vec<[f32; 3]>,
    pub vert_flag: Vec<u8>,
    pub edge_verts: Vec<[u32; 2]>,
    pub edge_flag: Vec<u8>,
    pub face_verts: Vec<Vec<u32>>,
    pub face_flag: Vec<u8>,
    pub layers: Vec<StoredLayer>,
    /// Selection mode / active element bookkeeping from the scene.
    pub select_mode: u8,
    pub active_vert: i32,
    pub active_edge: i32,
    pub active_face: i32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct StoredLayer {
    pub name: String,
    pub domain: LayerDomain,
    pub elem_size: usize,
    pub elem_count: usize,
    pub rle: bool,
    pub data: Vec<u8>,
}
impl StoredLayer {
    pub fn store(layer: &CustomDataLayer) -> Self {
        let rle = um_customdata_layer_use_rle(layer);
        Self {
            name: layer.name.clone(), domain: layer.domain,
            elem_size: layer.elem_size, elem_count: layer.elem_count(), rle,
            data: if rle { rle_encode(&layer.data, layer.elem_size) } else { layer.data.clone() },
        }
    }
    pub fn restore(&self) -> Option<CustomDataLayer> {
        let data = if self.rle { rle_decode(&self.data, self.elem_size, self.elem_count)? } else { self.data.clone() };
        Some(CustomDataLayer { name: self.name.clone(), domain: self.domain, elem_size: self.elem_size, data })
    }
    pub fn stored_bytes(&self) -> usize { self.data.len() }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshUndoStep {
    /// One entry per edited object (name -> snapshot).
    pub objects: Vec<(String, UndoMesh)>,
    pub name: String,
}
impl MeshUndoStep {
    pub fn encode(name: &str, objects: Vec<(String, UndoMesh)>) -> Self {
        Self { objects, name: name.to_string() }
    }
    /// Restore the snapshot for `object`, if present.
    pub fn decode<'a>(&'a self, object: &str) -> Option<&'a UndoMesh> {
        self.objects.iter().find(|(n, _)| n == object).map(|(_, m)| m)
    }
    pub fn total_bytes(&self) -> usize {
        self.objects.iter().map(|(_, m)| {
            m.vert_co.len() * 12 + m.edge_verts.len() * 8
                + m.face_verts.iter().map(|f| f.len() * 4).sum::<usize>()
                + m.layers.iter().map(|l| l.stored_bytes()).sum::<usize>()
        }).sum()
    }
    pub fn free(&mut self) { self.objects.clear(); self.name.clear(); }
}

/// Diff summary between two snapshots (what an undo step would need to
/// change back), used for reporting / step naming.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UndoDiff { pub verts: i64, pub edges: i64, pub faces: i64, pub moved_verts: usize }
pub fn diff(a: &UndoMesh, b: &UndoMesh) -> UndoDiff {
    let moved = a.vert_co.iter().zip(&b.vert_co)
        .filter(|(x, y)| x.iter().zip(y.iter()).any(|(p, q)| (p - q).abs() > f32::EPSILON))
        .count();
    UndoDiff {
        verts: b.vert_co.len() as i64 - a.vert_co.len() as i64,
        edges: b.edge_verts.len() as i64 - a.edge_verts.len() as i64,
        faces: b.face_verts.len() as i64 - a.face_verts.len() as i64,
        moved_verts: moved,
    }
}
/// Poll: undo applies when an edit-mesh object exists.
pub fn mesh_undosys_poll(has_edit_object: bool, object_is_mesh: bool) -> bool {
    has_edit_object && object_is_mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rle_roundtrip() {
        let data: Vec<u8> = [1u8, 2].repeat(100);
        let enc = rle_encode(&data, 2);
        assert!(enc.len() < data.len());
        assert_eq!(rle_decode(&enc, 2, 100), Some(data));
        assert_eq!(rle_decode(&enc, 2, 99), None);
    }
    #[test] fn layer_store_restore() {
        let layer = CustomDataLayer { name: "UVMap".into(), domain: LayerDomain::Loop, elem_size: 8, data: vec![0; 8 * 128] };
        let stored = StoredLayer::store(&layer);
        assert!(stored.rle);
        assert_eq!(stored.restore(), Some(layer));
    }
    #[test] fn chunking() {
        assert_eq!(array_chunk_size_calc(0, 10), 0);
        assert!(chunk_count(12, 100_000) > 1);
        assert_eq!(chunk_count(12, 0), 0);
    }
    #[test] fn step_encode_decode() {
        let mut step = MeshUndoStep::encode("Subdivide", vec![("Cube".into(), UndoMesh::default())]);
        assert!(step.decode("Cube").is_some());
        step.free(); assert!(step.decode("Cube").is_none());
    }
}
