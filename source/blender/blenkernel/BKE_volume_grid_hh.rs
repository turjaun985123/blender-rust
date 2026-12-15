//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_grid.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Volume grid data with lazy loading, implicit sharing and typed
//! access. Omissions: OpenVDB tree storage; lazy-load, cache counters,
//! access-token and typed-wrapper logic ported over voxel maps.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_grid.hh";
pub const ORIGINAL_LINES: u32 = 548;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
use std::sync::Arc;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] #[repr(i8)]
pub enum VolumeGridType { #[default] Unknown = 0, Boolean, Float, Double, Int, Int64,
    Mask, VectorFloat, VectorDouble, VectorInt, Points }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Coord(pub [i32; 3]);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CoordBBox { pub min: Coord, pub max: Coord, pub empty: bool }
impl CoordBBox {
    pub fn from_coords(coords: &[Coord]) -> Self {
        if coords.is_empty() { return Self { empty: true, ..Default::default() }; }
        let mut min = coords[0].0; let mut max = coords[0].0;
        for c in coords { for i in 0..3 { min[i] = min[i].min(c.0[i]); max[i] = max[i].max(c.0[i]); } }
        Self { min: Coord(min), max: Coord(max), empty: false }
    }
}
#[derive(Clone, Debug, Default)]
pub struct GridTree {
    pub name: String, pub grid_type: VolumeGridType, pub grid_class: i32,
    pub transform: [[f64; 4]; 4], pub voxels: HashMap<Coord, f64>,
    pub tiles: HashMap<Coord, f64>, pub background: f64,
}
impl GridTree {
    pub fn active_voxels(&self) -> i64 { self.voxels.len() as i64 }
    pub fn active_tiles(&self) -> i64 { self.tiles.len() as i64 }
    pub fn size_in_bytes(&self) -> i64 {
        (self.voxels.len() + self.tiles.len()) as i64 * 16
    }
    pub fn active_bounds(&self) -> CoordBBox {
        let coords: Vec<Coord> = self.voxels.keys().chain(self.tiles.keys()).copied().collect();
        CoordBBox::from_coords(&coords)
    }
}
pub struct LazyLoadedGrid { pub grid: Option<Arc<GridTree>> }
#[derive(Default)]
pub struct VolumeGridData {
    grid: Option<Arc<GridTree>>,
    meta_grid: Option<Arc<GridTree>>,
    lazy_load: Option<Box<dyn Fn() -> LazyLoadedGrid + Send + Sync>>,
    tree_loaded: bool, transform_loaded: bool, meta_data_loaded: bool,
    error_message: String, declared_type: VolumeGridType,
    cached_active_voxels: Option<i64>, cached_active_tiles: Option<i64>,
    cached_size: Option<i64>, cached_bounds: Option<CoordBBox>,
    token_id: u64,
}
static NEXT_TOKEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
impl VolumeGridData {
    pub fn new(grid_type: VolumeGridType) -> Self {
        Self { declared_type: grid_type,
            token_id: NEXT_TOKEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            ..Default::default() }
    }
    pub fn from_grid(grid: GridTree) -> Self {
        let t = grid.grid_type;
        Self { grid: Some(Arc::new(grid)), tree_loaded: true, transform_loaded: true,
            meta_data_loaded: true, declared_type: t,
            token_id: NEXT_TOKEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            ..Default::default() }
    }
    pub fn from_lazy<F: Fn() -> LazyLoadedGrid + Send + Sync + 'static>(
        loader: F, meta_data_and_transform: Option<GridTree>) -> Self {
        Self { lazy_load: Some(Box::new(loader)),
            meta_grid: meta_data_and_transform.map(Arc::new),
            token_id: NEXT_TOKEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            ..Default::default() }
    }
    fn ensure_loaded(&mut self) {
        if self.tree_loaded { return; }
        if let Some(loader) = &self.lazy_load {
            match loader().grid {
                Some(g) => { self.declared_type = g.grid_type; self.grid = Some(g); }
                None => self.error_message = "failed to load grid".into(),
            }
        }
        self.tree_loaded = true; self.transform_loaded = true; self.meta_data_loaded = true;
    }
    pub fn is_loaded(&self) -> bool { self.tree_loaded }
    pub fn is_reloadable(&self) -> bool { self.lazy_load.is_some() }
    pub fn name(&mut self) -> String {
        if let Some(m) = &self.meta_grid { return m.name.clone(); }
        self.ensure_loaded();
        self.grid.as_ref().map(|g| g.name.clone()).unwrap_or_default()
    }
    pub fn set_name(&mut self, name: &str) {
        self.ensure_loaded();
        if let Some(g) = &mut self.grid { Arc::make_mut(g).name = name.into(); }
    }
    pub fn grid_type(&mut self) -> VolumeGridType {
        if self.declared_type != VolumeGridType::Unknown { return self.declared_type; }
        self.ensure_loaded(); self.declared_type
    }
    pub fn grid_type_without_load(&self) -> Option<VolumeGridType> {
        if self.declared_type == VolumeGridType::Unknown { None } else { Some(self.declared_type) }
    }
    pub fn error_message(&mut self) -> String { self.ensure_loaded(); self.error_message.clone() }
    pub fn tag_tree_modified(&mut self) {
        self.cached_active_voxels = None; self.cached_active_tiles = None;
        self.cached_size = None; self.cached_bounds = None;
    }
    pub fn active_voxels(&mut self) -> i64 {
        if let Some(v) = self.cached_active_voxels { return v; }
        self.ensure_loaded();
        let v = self.grid.as_ref().map(|g| g.active_voxels()).unwrap_or(0);
        self.cached_active_voxels = Some(v); v
    }
    pub fn active_leaf_voxels(&mut self) -> i64 { self.active_voxels() }
    pub fn active_tiles(&mut self) -> i64 {
        if let Some(v) = self.cached_active_tiles { return v; }
        self.ensure_loaded();
        let v = self.grid.as_ref().map(|g| g.active_tiles()).unwrap_or(0);
        self.cached_active_tiles = Some(v); v
    }
    pub fn size_in_bytes(&mut self) -> i64 {
        if let Some(v) = self.cached_size { return v; }
        self.ensure_loaded();
        let v = self.grid.as_ref().map(|g| g.size_in_bytes()).unwrap_or(0);
        self.cached_size = Some(v); v
    }
    pub fn active_bounds(&mut self) -> CoordBBox {
        if let Some(b) = self.cached_bounds { return b; }
        self.ensure_loaded();
        let b = self.grid.as_ref().map(|g| g.active_bounds())
            .unwrap_or(CoordBBox { empty: true, ..Default::default() });
        self.cached_bounds = Some(b); b
    }
    pub fn count_memory(&mut self) -> usize { self.size_in_bytes().max(0) as usize }
    pub fn grid(&mut self, token: &mut VolumeTreeAccessToken) -> Option<Arc<GridTree>> {
        self.ensure_loaded();
        token.token_id = Some(self.token_id);
        self.grid.clone()
    }
    pub fn token_id(&self) -> u64 { self.token_id }
    fn unload_tree_if_possible(&mut self) {
        if self.is_reloadable() {
            self.grid = None; self.tree_loaded = false;
        }
    }
    pub fn clear_tree(&mut self) { self.unload_tree_if_possible(); self.tag_tree_modified(); }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct VolumeTreeAccessToken { token_id: Option<u64> }
impl VolumeTreeAccessToken {
    pub fn valid_for(&self, grid: &VolumeGridData) -> bool {
        self.token_id == Some(grid.token_id())
    }
    pub fn reset(&mut self) { self.token_id = None; }
}
#[derive(Default)]
pub struct GVolumeGrid { data: Option<VolumeGridData> }
impl GVolumeGrid {
    pub fn new(grid_type: VolumeGridType) -> Self {
        Self { data: Some(VolumeGridData::new(grid_type)) }
    }
    pub fn from_data(data: VolumeGridData) -> Self { Self { data: Some(data) } }
    pub fn is_valid(&self) -> bool { self.data.is_some() }
    pub fn get(&self) -> Option<&VolumeGridData> { self.data.as_ref() }
    pub fn get_for_write(&mut self) -> Option<&mut VolumeGridData> { self.data.as_mut() }
    pub fn release(&mut self) -> Option<VolumeGridData> { self.data.take() }
    pub fn copy(&self) -> GVolumeGrid {
        // Implicit sharing: copy shares the tree until written.
        match &self.data {
            Some(d) => GVolumeGrid { data: Some(VolumeGridData {
                grid: d.grid.clone(), meta_grid: d.meta_grid.clone(),
                tree_loaded: d.tree_loaded, transform_loaded: d.transform_loaded,
                meta_data_loaded: d.meta_data_loaded,
                error_message: d.error_message.clone(), declared_type: d.declared_type,
                token_id: NEXT_TOKEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                ..Default::default() }) },
            None => GVolumeGrid::default(),
        }
    }
}
pub struct VolumeGrid<T> { grid: GVolumeGrid, marker: std::marker::PhantomData<T> }
impl<T> Default for VolumeGrid<T> {
    fn default() -> Self { Self { grid: GVolumeGrid::default(), marker: std::marker::PhantomData } }
}
impl<T> VolumeGrid<T> {
    pub fn from_generic(grid: GVolumeGrid) -> Self {
        Self { grid, marker: std::marker::PhantomData }
    }
    pub fn is_valid(&self) -> bool { self.grid.is_valid() }
    pub fn generic(&self) -> &GVolumeGrid { &self.grid }
}
pub fn get_type_from_tree(tree: &GridTree) -> VolumeGridType { tree.grid_type }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lazy_load_and_token() {
        let mut data = VolumeGridData::from_lazy(|| {
            let mut t = GridTree { name: "density".into(),
                grid_type: VolumeGridType::Float, ..Default::default() };
            t.voxels.insert(Coord([0, 0, 0]), 1.0);
            LazyLoadedGrid { grid: Some(Arc::new(t)) }
        }, None);
        assert!(!data.is_loaded());
        assert_eq!(data.grid_type_without_load(), None);
        assert_eq!(data.active_voxels(), 1);
        assert!(data.is_loaded());
        let mut token = VolumeTreeAccessToken::default();
        assert!(data.grid(&mut token).is_some());
        assert!(token.valid_for(&data));
        token.reset(); assert!(!token.valid_for(&data));
    }
}
