// Volume draw batch cache: grid textures, face wireframe and selection
// surface, extracted over stand-in grid geometry. GPU work is recorded
// as [`UploadRequest`] values; extraction arithmetic is real.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl_volume.cc";
pub const ORIGINAL_LINES: u32 = 355;
pub const STATUS: &str = "written-partial: cache lifecycle, wireframe/selection extraction \
    and grid lookup converted; OpenVDB traversal and 3D texture upload are recorded requests";

pub type Vec3 = [f32; 3];

#[derive(Clone, Debug, PartialEq)]
pub enum UploadRequest {
    VertBuf { name: &'static str, format: &'static str, vert_count: usize },
    IndexBuf { name: &'static str, prim: &'static str, index_count: usize },
    Texture3d { grid_name: String, dims: [i32; 3] },
    Discard { name: &'static str },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub name: &'static str,
    pub prim: &'static str,
    pub vert_count: usize,
    pub index_count: usize,
}

/// Stand-in for one named volume grid, carrying the payloads the
/// upstream wireframe / selection-surface callbacks would deliver.
#[derive(Clone, Debug)]
pub struct VolumeGrid {
    pub name: String,
    pub dims: [i32; 3],
    pub wire_verts: Vec<Vec3>,
    pub wire_edges: Vec<[u32; 2]>,
    pub surface_verts: Vec<Vec3>,
    pub surface_tris: Vec<[u32; 3]>,
    pub has_texture: bool,
}

impl VolumeGrid {
    pub fn new(name: &str, dims: [i32; 3]) -> Self {
        Self {
            name: name.to_string(),
            dims,
            wire_verts: Vec::new(),
            wire_edges: Vec::new(),
            surface_verts: Vec::new(),
            surface_tris: Vec::new(),
            has_texture: false,
        }
    }
    fn is_empty(&self) -> bool {
        self.dims.iter().any(|d| *d <= 0)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Volume {
    pub grids: Vec<VolumeGrid>,
    pub cache: Option<VolumeBatchCache>,
}

#[derive(Clone, Debug, Default)]
pub struct CachedGrid {
    pub name: String,
    pub has_texture: bool,
    pub dims: [i32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct VolumeBatchCache {
    pub grids: Vec<CachedGrid>,
    pub face_wire_pos_nor: Option<Vec<WireVert>>,
    pub face_wire_batch: Option<Batch>,
    pub selection_surface: Option<Batch>,
    pub selection_verts: Vec<Vec3>,
    pub selection_indices: Vec<u32>,
    pub is_dirty: bool,
    pub uploads: Vec<UploadRequest>,
}

/// Wireframe vertex. Upstream stamps every normal with unit X; packing
/// width follows the high-quality-normals setting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WireVert {
    pub pos: Vec3,
    pub packed_normal: [i16; 4],
    pub hq: bool,
}

pub const WIRE_FORMAT: &str = "pos:SFLOAT_32_32_32,nor:SNORM_10_10_10_2";
pub const WIRE_FORMAT_HQ: &str = "pos:SFLOAT_32_32_32,nor:SNORM_16_16_16_16";
pub const SELECTION_FORMAT: &str = "pos:SFLOAT_32_32_32";
pub const WIRE_NORMAL: Vec3 = [1.0, 0.0, 0.0];
pub const BATCH_DIRTY_ALL: i32 = 0;

pub fn pack_normal(normal: Vec3, hq: bool) -> [i16; 4] {
    let scale = if hq { 32767.0 } else { 511.0 };
    let mut out = [0i16; 4];
    for i in 0..3 {
        out[i] = (normal[i].clamp(-1.0, 1.0) * scale).round() as i16;
    }
    out
}

fn cache_valid(volume: &Volume) -> bool {
    matches!(&volume.cache, Some(c) if !c.is_dirty)
}

fn cache_init(volume: &mut Volume) {
    let uploads = volume.cache.take().map(|c| c.uploads).unwrap_or_default();
    volume.cache = Some(VolumeBatchCache { is_dirty: false, uploads, ..Default::default() });
}

fn cache_clear(volume: &mut Volume) {
    if let Some(cache) = &mut volume.cache {
        for _ in cache.grids.drain(..) {
            cache.uploads.push(UploadRequest::Discard { name: "grid_texture" });
        }
        if cache.face_wire_pos_nor.take().is_some() {
            cache.uploads.push(UploadRequest::Discard { name: "face_wire.pos_nor_in_order" });
        }
        cache.face_wire_batch = None;
        cache.selection_surface = None;
        cache.selection_verts.clear();
        cache.selection_indices.clear();
    }
}

pub fn drw_volume_batch_cache_validate(volume: &mut Volume) {
    if !cache_valid(volume) {
        cache_clear(volume);
        cache_init(volume);
    }
}

fn cache_get(volume: &mut Volume) -> &mut VolumeBatchCache {
    drw_volume_batch_cache_validate(volume);
    volume.cache.as_mut().expect("validated cache")
}

/// Only the "all" dirty mode exists upstream; unknown modes are
/// reported (`false`) instead of asserted.
pub fn drw_volume_batch_cache_dirty_tag(volume: &mut Volume, mode: i32) -> bool {
    match &mut volume.cache {
        Some(cache) if mode == BATCH_DIRTY_ALL => {
            cache.is_dirty = true;
            true
        }
        _ => false,
    }
}

pub fn drw_volume_batch_cache_free(volume: &mut Volume) {
    cache_clear(volume);
    volume.cache = None;
}

/// Expand edge pairs into an in-order vertex list, two verts per edge.
pub fn wireframe_callback(verts: &[Vec3], edges: &[[u32; 2]], hq: bool) -> Vec<WireVert> {
    let packed = pack_normal(WIRE_NORMAL, hq);
    let mut out = Vec::with_capacity(edges.len() * 2);
    for edge in edges {
        for &idx in edge {
            if let Some(pos) = verts.get(idx as usize) {
                out.push(WireVert { pos: *pos, packed_normal: packed, hq });
            }
        }
    }
    out
}

pub fn drw_volume_batch_cache_get_wireframes_face(
    volume: &mut Volume,
    hq_normals: bool,
) -> Option<Batch> {
    let grids: Vec<_> = volume
        .grids
        .iter()
        .filter(|g| !g.is_empty())
        .map(|g| (g.wire_verts.clone(), g.wire_edges.clone()))
        .collect();
    let cache = cache_get(volume);
    if cache.face_wire_batch.is_none() {
        let mut all = Vec::new();
        for (verts, edges) in &grids {
            all.extend(wireframe_callback(verts, edges, hq_normals));
        }
        cache.uploads.push(UploadRequest::VertBuf {
            name: "face_wire.pos_nor_in_order",
            format: if hq_normals { WIRE_FORMAT_HQ } else { WIRE_FORMAT },
            vert_count: all.len(),
        });
        cache.face_wire_batch = Some(Batch {
            name: "face_wire",
            prim: "lines",
            vert_count: all.len(),
            index_count: 0,
        });
        cache.face_wire_pos_nor = Some(all);
    }
    cache.face_wire_batch.clone()
}

pub fn drw_volume_batch_cache_get_selection_surface(volume: &mut Volume) -> Option<Batch> {
    let grids: Vec<_> = volume
        .grids
        .iter()
        .filter(|g| !g.is_empty())
        .map(|g| (g.surface_verts.clone(), g.surface_tris.clone()))
        .collect();
    let cache = cache_get(volume);
    if cache.selection_surface.is_none() {
        let mut verts = Vec::new();
        let mut indices = Vec::new();
        for (gv, gt) in &grids {
            let base = verts.len() as u32;
            for tri in gt {
                if tri.iter().all(|i| (*i as usize) < gv.len()) {
                    indices.extend(tri.iter().map(|i| i + base));
                }
            }
            verts.extend(gv.iter().copied());
        }
        cache.uploads.push(UploadRequest::VertBuf {
            name: "selection_surface.pos",
            format: SELECTION_FORMAT,
            vert_count: verts.len(),
        });
        cache.uploads.push(UploadRequest::IndexBuf {
            name: "selection_surface.tris",
            prim: "tris",
            index_count: indices.len(),
        });
        cache.selection_surface = Some(Batch {
            name: "selection_surface",
            prim: "tris",
            vert_count: verts.len(),
            index_count: indices.len(),
        });
        cache.selection_verts = verts;
        cache.selection_indices = indices;
    }
    cache.selection_surface.clone()
}

/// Find or create the cached entry for a grid, by name. Creating one
/// records the 3D-texture upload request.
pub fn volume_grid_cache_get<'a>(volume: &'a mut Volume, grid_name: &str) -> Option<&'a CachedGrid> {
    let grid = volume.grids.iter().find(|g| g.name == grid_name)?.clone();
    let cache = cache_get(volume);
    if let Some(pos) = cache.grids.iter().position(|g| g.name == grid_name) {
        return cache.grids.get(pos);
    }
    cache.uploads.push(UploadRequest::Texture3d { grid_name: grid.name.clone(), dims: grid.dims });
    let has_texture = grid.has_texture || !grid.is_empty();
    cache.grids.push(CachedGrid {
        name: grid.name,
        has_texture,
        dims: grid.dims,
    });
    cache.grids.last()
}

/// `None` when the grid has no texture yet.
pub fn drw_volume_batch_cache_get_grid<'a>(
    volume: &'a mut Volume,
    grid_name: &str,
) -> Option<&'a CachedGrid> {
    match volume_grid_cache_get(volume, grid_name) {
        Some(g) if g.has_texture => Some(g),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Volume {
        let mut g = VolumeGrid::new("density", [4, 4, 4]);
        g.wire_verts = vec![[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]];
        g.wire_edges = vec![[0, 1], [1, 2]];
        g.surface_verts = g.wire_verts.clone();
        g.surface_tris = vec![[0, 1, 2]];
        Volume { grids: vec![g], cache: None }
    }

    #[test]
    fn wireframe_expands_edges() {
        let mut v = sample();
        let batch = drw_volume_batch_cache_get_wireframes_face(&mut v, true).unwrap();
        assert_eq!(batch.vert_count, 4);
        let cache = v.cache.as_ref().unwrap();
        assert_eq!(cache.face_wire_pos_nor.as_ref().unwrap()[0].packed_normal[0], 32767);
        assert!(matches!(cache.uploads[0], UploadRequest::VertBuf { format: WIRE_FORMAT_HQ, .. }));
    }

    #[test]
    fn dirty_then_validate_rebuilds() {
        let mut v = sample();
        let _ = drw_volume_batch_cache_get_selection_surface(&mut v);
        assert!(drw_volume_batch_cache_dirty_tag(&mut v, BATCH_DIRTY_ALL));
        assert!(!drw_volume_batch_cache_dirty_tag(&mut v, 99));
        drw_volume_batch_cache_validate(&mut v);
        assert!(v.cache.as_ref().unwrap().selection_surface.is_none());
        drw_volume_batch_cache_free(&mut v);
        assert!(v.cache.is_none());
    }

    #[test]
    fn grid_lookup_by_name() {
        let mut v = sample();
        assert_eq!(drw_volume_batch_cache_get_grid(&mut v, "density").unwrap().dims, [4, 4, 4]);
        assert!(drw_volume_batch_cache_get_grid(&mut v, "missing").is_none());
        let _ = drw_volume_batch_cache_get_grid(&mut v, "density");
        let tex = v.cache.as_ref().unwrap().uploads.iter()
            .filter(|u| matches!(u, UploadRequest::Texture3d { .. })).count();
        assert_eq!(tex, 1);
    }
}
