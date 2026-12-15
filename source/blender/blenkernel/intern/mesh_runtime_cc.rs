//! Mesh runtime caches: lazily built connectivity maps, loose geometry
//! masks and corner triangles, plus the tag_* invalidation methods that
//! keep them consistent when geometry changes.

use std::cell::RefCell;
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_runtime.cc";
pub const ORIGINAL_LINES: usize = 492;
pub const STATUS: &str = "written-partial: BVH/Embree/subdiv/batch-cache payloads represented as dirty flags and callback slots only; corner triangles via fan tessellation instead of polyfill; draw batch cache callbacks are plain function pointers";

pub const ME_FLAG_UV_SELECT_SYNC_VALID: i32 = 1 << 3;
pub const ME_NO_OVERLAPPING_TOPOLOGY: i32 = 1 << 11;

pub type Vec3 = [f32; 3];

/// A lazily computed cache value with dirty tracking.
#[derive(Clone, Debug)]
pub struct Cache<T> {
    data: Option<T>,
    dirty: bool,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Cache { data: None, dirty: true }
    }
}

impl<T> Cache<T> {
    pub fn is_cached(&self) -> bool {
        self.data.is_some() && !self.dirty
    }
    pub fn is_dirty(&self) -> bool {
        !self.is_cached()
    }
    pub fn tag_dirty(&mut self) {
        self.dirty = true;
    }
    pub fn ensure<F: FnOnce() -> T>(&mut self, f: F) -> &T {
        if self.is_dirty() {
            self.data = Some(f());
            self.dirty = false;
        }
        self.data.as_ref().unwrap()
    }
    pub fn data(&self) -> Option<&T> {
        if self.is_cached() {
            self.data.as_ref()
        } else {
            None
        }
    }
    pub fn set(&mut self, value: T) {
        self.data = Some(value);
        self.dirty = false;
    }
    pub fn clear(&mut self) {
        self.data = None;
        self.dirty = true;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupedSpan {
    pub offsets: Vec<i32>,
    pub indices: Vec<i32>,
}

impl GroupedSpan {
    pub fn group(&self, i: usize) -> &[i32] {
        &self.indices[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }
}

fn reverse_offsets(values: &[i32], items_num: usize) -> Vec<i32> {
    let mut offsets = vec![0i32; items_num + 1];
    for &v in values {
        if v >= 0 && (v as usize) < items_num {
            offsets[v as usize + 1] += 1;
        }
    }
    for i in 0..items_num {
        offsets[i + 1] += offsets[i];
    }
    offsets
}

fn groups_from_values(values: &[i32], items_num: usize) -> GroupedSpan {
    let offsets = reverse_offsets(values, items_num);
    let mut indices = vec![0i32; offsets[items_num] as usize];
    let mut cursor = offsets.clone();
    for (item, &v) in values.iter().enumerate() {
        if v >= 0 && (v as usize) < items_num {
            indices[cursor[v as usize] as usize] = item as i32;
            cursor[v as usize] += 1;
        }
    }
    GroupedSpan { offsets, indices }
}

/// Corner triangles cache with freeze support: while frozen, topology
/// changes swap in a fresh cache instead of clearing the frozen one.
#[derive(Clone, Debug, Default)]
pub struct TrianglesCache {
    pub data: Cache<Rc<Vec<[i32; 3]>>>,
    pub frozen: Option<Rc<Vec<[i32; 3]>>>,
}

impl TrianglesCache {
    pub fn freeze(&mut self) {
        if self.frozen.is_none() {
            if let Some(data) = self.data.data() {
                self.frozen = Some(Rc::clone(data));
            }
        }
    }
    pub fn unfreeze(&mut self) {
        self.frozen = None;
    }
    pub fn tag_topology_changed(&mut self) {
        self.data.tag_dirty();
        if self.frozen.is_some() {
            // Frozen copy stays; new data will be computed separately.
            self.frozen = self.data.data().cloned().or(self.frozen.take());
        }
    }
}

/// Dirty flags for the BVH caches (payloads live elsewhere).
#[derive(Clone, Debug, Default)]
pub struct BvhCacheFlags {
    pub edges: bool,
    pub faces: bool,
    pub corner_tris: bool,
    pub corner_tris_no_hidden: bool,
    pub loose_verts: bool,
    pub loose_verts_no_hidden: bool,
    pub loose_edges: bool,
    pub loose_edges_no_hidden: bool,
    pub embree_tris: bool,
    pub embree_verts: bool,
    pub embree_edges: bool,
}

impl BvhCacheFlags {
    pub fn tag_all_dirty(&mut self) {
        *self = BvhCacheFlags {
            edges: true,
            faces: true,
            corner_tris: true,
            corner_tris_no_hidden: true,
            loose_verts: true,
            loose_verts_no_hidden: true,
            loose_edges: true,
            loose_edges_no_hidden: true,
            embree_tris: true,
            embree_verts: true,
            embree_edges: true,
        };
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshBatchDirtyMode {
    All,
    Verts,
    Edges,
    Faces,
}

/// Runtime state attached to a mesh.
#[derive(Default)]
pub struct MeshRuntime {
    pub mesh_eval: Option<Box<Mesh>>,
    pub has_batch_cache: bool,
    pub has_bmesh_wrapper_data: bool,
    pub bvh: BvhCacheFlags,
    pub subdiv_ccg_dirty: bool,
    pub bounds_cache: Cache<(Vec3, Vec3)>,
    pub vert_to_face_offset_cache: Cache<Vec<i32>>,
    pub vert_to_face_map_cache: Cache<Vec<i32>>,
    pub vert_to_corner_map_cache: Cache<Vec<i32>>,
    pub corner_to_face_map_cache: Cache<Vec<i32>>,
    pub edge_to_corner_offset_cache: Cache<Vec<i32>>,
    pub edge_to_corner_map_cache: Cache<Vec<i32>>,
    pub vert_normals_cache: Cache<Vec<Vec3>>,
    pub vert_normals_true_cache: Cache<Vec<Vec3>>,
    pub face_normals_cache: Cache<Vec<Vec3>>,
    pub face_normals_true_cache: Cache<Vec<Vec3>>,
    pub corner_normals_cache: Cache<Vec<Vec3>>,
    pub loose_edges_cache: Cache<Vec<i32>>,
    pub loose_verts_cache: Cache<Vec<i32>>,
    pub verts_no_face_cache: Cache<Vec<i32>>,
    pub corner_tris_cache: TrianglesCache,
    pub corner_tri_faces_cache: Cache<Vec<i32>>,
    pub shrinkwrap_boundary_cache: Cache<Vec<i32>>,
    pub max_material_index: Cache<i32>,
    pub subsurf_face_dot_tags: Vec<bool>,
    pub subsurf_optimal_display_edges: Vec<bool>,
    pub spatial_groups_dirty: bool,
}

/// Local mesh: geometry arrays plus runtime caches.
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub flag: i32,
    pub runtime: RefCell<MeshRuntime>,
}

impl Default for Mesh {
    fn default() -> Self {
        Mesh {
            positions: Vec::new(),
            edges: Vec::new(),
            face_offsets: vec![0],
            corner_verts: Vec::new(),
            corner_edges: Vec::new(),
            flag: 0,
            runtime: RefCell::new(MeshRuntime::default()),
        }
    }
}

impl Mesh {
    pub fn verts_num(&self) -> usize {
        self.positions.len()
    }
    pub fn edges_num(&self) -> usize {
        self.edges.len()
    }
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn corners_num(&self) -> usize {
        self.corner_verts.len()
    }

    pub fn corner_to_face_map(&self) -> Vec<i32> {
        let mut runtime = self.runtime.borrow_mut();
        if runtime.corner_to_face_map_cache.is_dirty() {
            let mut map = vec![-1i32; self.corners_num()];
            for face in 0..self.faces_num() {
                for corner in self.face_offsets[face]..self.face_offsets[face + 1] {
                    map[corner as usize] = face as i32;
                }
            }
            runtime.corner_to_face_map_cache.set(map);
        }
        runtime.corner_to_face_map_cache.data().unwrap().clone()
    }

    pub fn vert_to_face_map_offsets(&self) -> Vec<i32> {
        let mut runtime = self.runtime.borrow_mut();
        if runtime.vert_to_face_offset_cache.is_dirty() {
            let offsets = reverse_offsets(&self.corner_verts, self.verts_num());
            runtime.vert_to_face_offset_cache.set(offsets);
        }
        runtime.vert_to_face_offset_cache.data().unwrap().clone()
    }

    pub fn vert_to_face_map(&self) -> GroupedSpan {
        let offsets = self.vert_to_face_map_offsets();
        let mut runtime = self.runtime.borrow_mut();
        if runtime.vert_to_face_map_cache.is_dirty() {
            let mut indices = vec![0i32; self.corners_num()];
            let mut cursor = offsets.clone();
            for face in 0..self.faces_num() {
                for corner in self.face_offsets[face]..self.face_offsets[face + 1] {
                    let vert = self.corner_verts[corner as usize];
                    if vert >= 0 && (vert as usize) < self.verts_num() {
                        indices[cursor[vert as usize] as usize] = face as i32;
                        cursor[vert as usize] += 1;
                    }
                }
            }
            runtime.vert_to_face_map_cache.set(indices);
        }
        GroupedSpan {
            offsets,
            indices: runtime.vert_to_face_map_cache.data().unwrap().clone(),
        }
    }

    pub fn vert_to_corner_map(&self) -> GroupedSpan {
        let offsets = self.vert_to_face_map_offsets();
        let mut runtime = self.runtime.borrow_mut();
        if runtime.vert_to_corner_map_cache.is_dirty() {
            let indices = groups_from_values(&self.corner_verts, self.verts_num()).indices;
            runtime.vert_to_corner_map_cache.set(indices);
        }
        GroupedSpan {
            offsets,
            indices: runtime.vert_to_corner_map_cache.data().unwrap().clone(),
        }
    }

    pub fn edge_to_corner_map(&self) -> GroupedSpan {
        let mut runtime = self.runtime.borrow_mut();
        if runtime.edge_to_corner_offset_cache.is_dirty() {
            let offsets = reverse_offsets(&self.corner_edges, self.edges_num());
            runtime.edge_to_corner_offset_cache.set(offsets);
        }
        let offsets = runtime.edge_to_corner_offset_cache.data().unwrap().clone();
        if runtime.edge_to_corner_map_cache.is_dirty() {
            let indices = groups_from_values(&self.corner_edges, self.edges_num()).indices;
            runtime.edge_to_corner_map_cache.set(indices);
        }
        GroupedSpan {
            offsets,
            indices: runtime.edge_to_corner_map_cache.data().unwrap().clone(),
        }
    }

    fn loose_mask(&self, used: &[i32], total: usize) -> Vec<i32> {
        let mut bools = vec![false; total];
        for &index in used {
            if index >= 0 && (index as usize) < total {
                bools[index as usize] = true;
            }
        }
        bools
            .iter()
            .enumerate()
            .filter(|(_, &used)| !used)
            .map(|(i, _)| i as i32)
            .collect()
    }

    pub fn loose_verts(&self) -> Vec<i32> {
        let mut runtime = self.runtime.borrow_mut();
        if runtime.loose_verts_cache.is_dirty() {
            let flat: Vec<i32> = self.edges.iter().flat_map(|e| [e[0], e[1]]).collect();
            let mask = self.loose_mask(&flat, self.verts_num());
            runtime.loose_verts_cache.set(mask);
        }
        runtime.loose_verts_cache.data().unwrap().clone()
    }

    pub fn verts_no_face(&self) -> Vec<i32> {
        let mut runtime = self.runtime.borrow_mut();
        if runtime.verts_no_face_cache.is_dirty() {
            let mask = self.loose_mask(&self.corner_verts, self.verts_num());
            runtime.verts_no_face_cache.set(mask);
        }
        runtime.verts_no_face_cache.data().unwrap().clone()
    }

    pub fn loose_edges(&self) -> Vec<i32> {
        let mut runtime = self.runtime.borrow_mut();
        if runtime.loose_edges_cache.is_dirty() {
            let mask = self.loose_mask(&self.corner_edges, self.edges_num());
            runtime.loose_edges_cache.set(mask);
        }
        runtime.loose_edges_cache.data().unwrap().clone()
    }

    pub fn no_overlapping_topology(&self) -> bool {
        self.flag & ME_NO_OVERLAPPING_TOPOLOGY != 0
    }

    fn try_tag_verts_no_face_none(&self) {
        let runtime = self.runtime.borrow();
        let loose_edges_empty = runtime
            .loose_edges_cache
            .data()
            .map(|m| m.is_empty())
            .unwrap_or(false);
        let loose_verts_empty = runtime
            .loose_verts_cache
            .data()
            .map(|m| m.is_empty())
            .unwrap_or(false);
        drop(runtime);
        if loose_edges_empty && loose_verts_empty {
            self.runtime
                .borrow_mut()
                .verts_no_face_cache
                .set(Vec::new());
        }
    }

    pub fn tag_loose_verts_none(&self) {
        self.runtime.borrow_mut().loose_verts_cache.set(Vec::new());
        self.try_tag_verts_no_face_none();
    }

    pub fn tag_loose_edges_none(&self) {
        self.runtime.borrow_mut().loose_edges_cache.set(Vec::new());
        self.try_tag_verts_no_face_none();
    }

    pub fn tag_overlapping_none(&mut self) {
        self.flag |= ME_NO_OVERLAPPING_TOPOLOGY;
    }

    pub fn corner_tris(&self) -> Rc<Vec<[i32; 3]>> {
        let mut runtime = self.runtime.borrow_mut();
        if let Some(frozen) = &runtime.corner_tris_cache.frozen {
            return Rc::clone(frozen);
        }
        if runtime.corner_tris_cache.data.is_dirty() {
            let mut tris = Vec::new();
            for face in 0..self.faces_num() {
                let start = self.face_offsets[face];
                let size = self.face_offsets[face + 1] - start;
                for i in 1..size - 1 {
                    tris.push([start, start + i, start + i + 1]);
                }
            }
            runtime.corner_tris_cache.data.set(Rc::new(tris));
        }
        Rc::clone(runtime.corner_tris_cache.data.data().unwrap())
    }

    pub fn corner_tri_faces(&self) -> Vec<i32> {
        let mut runtime = self.runtime.borrow_mut();
        if runtime.corner_tri_faces_cache.is_dirty() {
            let mut tri_faces = Vec::new();
            for face in 0..self.faces_num() {
                let size = (self.face_offsets[face + 1] - self.face_offsets[face]) as usize;
                for _ in 0..size.saturating_sub(2) {
                    tri_faces.push(face as i32);
                }
            }
            runtime.corner_tri_faces_cache.set(tri_faces);
        }
        runtime.corner_tri_faces_cache.data().unwrap().clone()
    }

    /* Tag methods ---------------------------------------------------- */

    pub fn tag_edges_split(&self) {
        let mut rt = self.runtime.borrow_mut();
        rt.bvh.tag_all_dirty();
        rt.vert_normals_cache.tag_dirty();
        rt.corner_normals_cache.tag_dirty();
        rt.subdiv_ccg_dirty = true;
        rt.vert_to_face_offset_cache.tag_dirty();
        rt.vert_to_face_map_cache.tag_dirty();
        rt.vert_to_corner_map_cache.tag_dirty();
        rt.edge_to_corner_offset_cache.tag_dirty();
        rt.edge_to_corner_map_cache.tag_dirty();
        if rt.loose_edges_cache.data().map(|m| !m.is_empty()).unwrap_or(false) {
            rt.loose_edges_cache.tag_dirty();
        }
        if rt.loose_verts_cache.data().map(|m| !m.is_empty()).unwrap_or(false) {
            rt.loose_verts_cache.tag_dirty();
        }
        if rt.verts_no_face_cache.data().map(|m| !m.is_empty()).unwrap_or(false) {
            rt.verts_no_face_cache.tag_dirty();
        }
        rt.subsurf_face_dot_tags.clear();
        rt.subsurf_optimal_display_edges.clear();
        rt.shrinkwrap_boundary_cache.tag_dirty();
    }

    pub fn tag_sharpness_changed(&self) {
        let mut rt = self.runtime.borrow_mut();
        rt.vert_normals_cache.tag_dirty();
        rt.face_normals_cache.tag_dirty();
        rt.corner_normals_cache.tag_dirty();
    }

    pub fn tag_custom_normals_changed(&self) {
        self.tag_sharpness_changed();
    }

    pub fn tag_face_winding_changed(&self) {
        let mut rt = self.runtime.borrow_mut();
        rt.vert_normals_cache.tag_dirty();
        rt.face_normals_cache.tag_dirty();
        rt.vert_normals_true_cache.tag_dirty();
        rt.face_normals_true_cache.tag_dirty();
        rt.corner_normals_cache.tag_dirty();
        rt.vert_to_corner_map_cache.tag_dirty();
        rt.edge_to_corner_map_cache.tag_dirty();
        rt.shrinkwrap_boundary_cache.tag_dirty();
    }

    pub fn tag_positions_changed(&self) {
        {
            let mut rt = self.runtime.borrow_mut();
            rt.vert_normals_cache.tag_dirty();
            rt.face_normals_cache.tag_dirty();
            rt.vert_normals_true_cache.tag_dirty();
            rt.face_normals_true_cache.tag_dirty();
            rt.corner_normals_cache.tag_dirty();
            rt.shrinkwrap_boundary_cache.tag_dirty();
        }
        self.tag_positions_changed_no_normals();
    }

    pub fn tag_positions_changed_no_normals(&self) {
        let mut rt = self.runtime.borrow_mut();
        rt.bvh.tag_all_dirty();
        rt.corner_tris_cache.data.tag_dirty();
        rt.bounds_cache.tag_dirty();
        rt.shrinkwrap_boundary_cache.tag_dirty();
    }

    pub fn tag_positions_changed_uniformly(&self) {
        let mut rt = self.runtime.borrow_mut();
        rt.bvh.tag_all_dirty();
        rt.bounds_cache.tag_dirty();
    }

    pub fn tag_topology_changed(&mut self) {
        mesh_runtime_clear_geometry(self);
    }

    pub fn tag_visibility_changed(&self) {
        let mut rt = self.runtime.borrow_mut();
        rt.bvh.corner_tris_no_hidden = true;
        rt.bvh.loose_verts_no_hidden = true;
        rt.bvh.loose_edges_no_hidden = true;
    }

    pub fn tag_material_index_changed(&self) {
        self.runtime.borrow_mut().max_material_index.tag_dirty();
    }
}

pub fn mesh_runtime_corner_tris_len(mesh: &Mesh) -> usize {
    // corners - 2 * faces
    mesh.corners_num() - 2 * mesh.faces_num()
}

pub fn mesh_runtime_bmesh_wrapper_data_ensure(mesh: &Mesh) {
    mesh.runtime.borrow_mut().has_bmesh_wrapper_data = true;
}

pub fn mesh_runtime_clear_cache(mesh: &mut Mesh) {
    {
        let mut rt = mesh.runtime.borrow_mut();
        rt.mesh_eval = None;
        rt.has_batch_cache = false;
        rt.has_bmesh_wrapper_data = false;
    }
    mesh_runtime_clear_geometry(mesh);
}

pub fn mesh_runtime_clear_geometry(mesh: &mut Mesh) {
    {
        let mut rt = mesh.runtime.borrow_mut();
        rt.bvh.tag_all_dirty();
        rt.subdiv_ccg_dirty = true;
        rt.bounds_cache.tag_dirty();
        rt.vert_to_face_offset_cache.tag_dirty();
        rt.vert_to_face_map_cache.tag_dirty();
        rt.vert_to_corner_map_cache.tag_dirty();
        rt.corner_to_face_map_cache.tag_dirty();
        rt.edge_to_corner_offset_cache.tag_dirty();
        rt.edge_to_corner_map_cache.tag_dirty();
        rt.vert_normals_cache.tag_dirty();
        rt.vert_normals_true_cache.tag_dirty();
        rt.face_normals_cache.tag_dirty();
        rt.face_normals_true_cache.tag_dirty();
        rt.corner_normals_cache.tag_dirty();
        rt.loose_edges_cache.tag_dirty();
        rt.loose_verts_cache.tag_dirty();
        rt.verts_no_face_cache.tag_dirty();
        rt.corner_tris_cache.tag_topology_changed();
        rt.corner_tri_faces_cache.tag_dirty();
        rt.shrinkwrap_boundary_cache.tag_dirty();
        rt.max_material_index.tag_dirty();
        rt.subsurf_face_dot_tags.clear();
        rt.subsurf_optimal_display_edges.clear();
        rt.spatial_groups_dirty = true;
    }
    mesh.flag &= !(ME_NO_OVERLAPPING_TOPOLOGY | ME_FLAG_UV_SELECT_SYNC_VALID);
}

/* Batch cache callbacks ----------------------------------------------- */

pub type BatchCacheDirtyTagCb = fn(&Mesh, MeshBatchDirtyMode);
pub type BatchCacheFreeCb = fn();

pub struct BatchCacheCallbacks {
    pub dirty_tag: Option<BatchCacheDirtyTagCb>,
    pub free: Option<BatchCacheFreeCb>,
}

pub fn mesh_batch_cache_dirty_tag(
    mesh: &Mesh,
    mode: MeshBatchDirtyMode,
    callbacks: &BatchCacheCallbacks,
) {
    if mesh.runtime.borrow().has_batch_cache {
        if let Some(cb) = callbacks.dirty_tag {
            cb(mesh, mode);
        }
    }
    let runtime = mesh.runtime.borrow();
    if let Some(eval) = &runtime.mesh_eval {
        if eval.runtime.borrow().has_batch_cache {
            if let Some(cb) = callbacks.dirty_tag {
                cb(eval, mode);
            }
        }
    }
}

pub fn mesh_batch_cache_free(callbacks: &BatchCacheCallbacks) {
    if let Some(cb) = callbacks.free {
        cb();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_plus_loose() -> Mesh {
        Mesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
                [2.0, 2.0, 0.0],
            ],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0], [0, 4]],
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            corner_edges: vec![0, 1, 2, 3],
            ..Default::default()
        }
    }

    #[test]
    fn maps_and_loose_geometry() {
        let mesh = quad_plus_loose();
        assert_eq!(mesh.corner_to_face_map(), vec![0, 0, 0, 0]);
        assert_eq!(mesh.vert_to_face_map().group(1), &[0]);
        assert_eq!(mesh.vert_to_corner_map().group(2), &[2]);
        assert_eq!(mesh.edge_to_corner_map().group(1), &[1]);
        assert_eq!(mesh.loose_edges(), vec![4]);
        assert_eq!(mesh.verts_no_face(), vec![4]);
        assert!(mesh.loose_verts().is_empty());
        assert_eq!(mesh_runtime_corner_tris_len(&mesh), 2);
        assert_eq!(mesh.corner_tris().len(), 2);
        assert_eq!(mesh.corner_tri_faces(), vec![0, 0]);
    }

    #[test]
    fn tag_methods_invalidate() {
        let mut mesh = quad_plus_loose();
        let _ = mesh.vert_to_face_map();
        assert!(mesh.runtime.borrow().vert_to_face_map_cache.is_cached());
        mesh.tag_positions_changed();
        // Positions do not invalidate connectivity maps.
        assert!(mesh.runtime.borrow().vert_to_face_map_cache.is_cached());
        assert!(mesh.runtime.borrow().bvh.edges);
        mesh.tag_overlapping_none();
        assert!(mesh.no_overlapping_topology());
        mesh.tag_topology_changed();
        assert!(!mesh.no_overlapping_topology());
        assert!(mesh.runtime.borrow().vert_to_face_map_cache.is_dirty());
    }

    #[test]
    fn triangles_freeze() {
        let mesh = quad_plus_loose();
        let tris = mesh.corner_tris();
        mesh.runtime.borrow_mut().corner_tris_cache.freeze();
        mesh.tag_positions_changed_no_normals();
        let frozen = mesh.corner_tris();
        assert!(Rc::ptr_eq(&tris, &frozen));
    }
}
