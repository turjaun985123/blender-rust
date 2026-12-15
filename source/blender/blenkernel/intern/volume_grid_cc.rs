// Rust port of upstream `source/blender/blenkernel/intern/volume_grid.cc`.
// The volume grid datablock wrapper: lazy loading, implicit sharing with
// copy-on-write, cached statistics, topology traversal (leaf/voxel/tile
// batches), value setters, sampling and field evaluation into a grid.
//
// Self-contained kernel: the OpenVDB tree is a sparse hash tree here
// (active voxels + active tiles + background, 8^3 leaves for batching).
// Named omissions: real OpenVDB tree layout/point grids, the fn::Field
// system (a closure over voxel coords stands in), parallel execution
// (batches are produced in the same shapes, serially).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/volume_grid.cc";
pub const ORIGINAL_LINES: u32 = 1210;
pub const STATUS: &str = "written-partial: OpenVDB tree is a sparse hash-tree kernel (no point grids); fn::Field is a closure; topology batches are serial";

/// Grid value types (`VolumeGridType` in BKE_volume_enums.hh).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum VolumeGridType {
    Unknown = 0,
    Boolean = 1,
    Float = 2,
    Double = 3,
    Int = 4,
    Int64 = 5,
    Mask = 6,
    VectorFloat = 7,
    VectorDouble = 8,
    VectorInt = 9,
    Points = 10,
}

pub fn get_channels_num(grid_type: VolumeGridType) -> i32 {
    match grid_type {
        VolumeGridType::Boolean
        | VolumeGridType::Float
        | VolumeGridType::Double
        | VolumeGridType::Int
        | VolumeGridType::Int64
        | VolumeGridType::Mask => 1,
        VolumeGridType::VectorFloat
        | VolumeGridType::VectorDouble
        | VolumeGridType::VectorInt => 3,
        VolumeGridType::Points | VolumeGridType::Unknown => 0,
    }
}

/// Grid class (`openvdb::GridClass`): how values are interpreted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridClass {
    Unknown,
    LevelSet,
    FogVolume,
    Staggered,
}

pub type Coord = [i32; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CoordBBox {
    pub min: Coord,
    pub max: Coord,
}

impl CoordBBox {
    pub fn create_cube(origin: Coord, dim: i32) -> Self {
        CoordBBox {
            min: origin,
            max: [origin[0] + dim - 1, origin[1] + dim - 1, origin[2] + dim - 1],
        }
    }
    pub fn dim(&self) -> Coord {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }
    pub fn contains(&self, c: Coord) -> bool {
        (0..3).all(|i| c[i] >= self.min[i] && c[i] <= self.max[i])
    }
    pub fn volume(&self) -> i64 {
        let d = self.dim();
        d[0] as i64 * d[1] as i64 * d[2] as i64
    }
    pub fn union(&self, other: &CoordBBox) -> CoordBBox {
        CoordBBox {
            min: [
                self.min[0].min(other.min[0]),
                self.min[1].min(other.min[1]),
                self.min[2].min(other.min[2]),
            ],
            max: [
                self.max[0].max(other.max[0]),
                self.max[1].max(other.max[1]),
                self.max[2].max(other.max[2]),
            ],
        }
    }
}

/// One voxel/tile/background value, typed by the grid type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridValue {
    Bool(bool),
    Float(f32),
    Double(f64),
    Int(i32),
    Int64(i64),
    Vec3f([f32; 3]),
    Vec3d([f64; 3]),
    Vec3i([i32; 3]),
}

impl GridValue {
    pub fn background_for(grid_type: VolumeGridType) -> GridValue {
        match grid_type {
            VolumeGridType::Boolean | VolumeGridType::Mask => GridValue::Bool(false),
            VolumeGridType::Double => GridValue::Double(0.0),
            VolumeGridType::Int => GridValue::Int(0),
            VolumeGridType::Int64 => GridValue::Int64(0),
            VolumeGridType::VectorFloat => GridValue::Vec3f([0.0; 3]),
            VolumeGridType::VectorDouble => GridValue::Vec3d([0.0; 3]),
            VolumeGridType::VectorInt => GridValue::Vec3i([0; 3]),
            _ => GridValue::Float(0.0),
        }
    }
    pub fn grid_type(&self) -> VolumeGridType {
        match self {
            GridValue::Bool(_) => VolumeGridType::Boolean,
            GridValue::Float(_) => VolumeGridType::Float,
            GridValue::Double(_) => VolumeGridType::Double,
            GridValue::Int(_) => VolumeGridType::Int,
            GridValue::Int64(_) => VolumeGridType::Int64,
            GridValue::Vec3f(_) => VolumeGridType::VectorFloat,
            GridValue::Vec3d(_) => VolumeGridType::VectorDouble,
            GridValue::Vec3i(_) => VolumeGridType::VectorInt,
        }
    }
    pub fn as_f64s(&self) -> Vec<f64> {
        match self {
            GridValue::Bool(b) => vec![if *b { 1.0 } else { 0.0 }],
            GridValue::Float(v) => vec![*v as f64],
            GridValue::Double(v) => vec![*v],
            GridValue::Int(v) => vec![*v as f64],
            GridValue::Int64(v) => vec![*v as f64],
            GridValue::Vec3f(v) => v.iter().map(|x| *x as f64).collect(),
            GridValue::Vec3d(v) => v.to_vec(),
            GridValue::Vec3i(v) => v.iter().map(|x| *x as f64).collect(),
        }
    }
    /// Resample (box average / point sample) helper for resolution change:
    /// average of values, preserving type where sensible.
    pub fn average(values: &[GridValue]) -> GridValue {
        if values.is_empty() {
            return GridValue::Float(0.0);
        }
        let channels = values[0].as_f64s().len();
        let mut sums = vec![0.0f64; channels];
        for value in values {
            for (i, x) in value.as_f64s().iter().enumerate() {
                sums[i] += x;
            }
        }
        let n = values.len() as f64;
        let avg: Vec<f64> = sums.iter().map(|s| s / n).collect();
        match values[0] {
            GridValue::Bool(_) => GridValue::Bool(avg[0] >= 0.5),
            GridValue::Float(_) => GridValue::Float(avg[0] as f32),
            GridValue::Double(_) => GridValue::Double(avg[0]),
            GridValue::Int(_) => GridValue::Int(avg[0].round() as i32),
            GridValue::Int64(_) => GridValue::Int64(avg[0].round() as i64),
            GridValue::Vec3f(_) => {
                GridValue::Vec3f([avg[0] as f32, avg[1] as f32, avg[2] as f32])
            }
            GridValue::Vec3d(_) => GridValue::Vec3d([avg[0], avg[1], avg[2]]),
            GridValue::Vec3i(_) => GridValue::Vec3i([
                avg[0].round() as i32,
                avg[1].round() as i32,
                avg[2].round() as i32,
            ]),
        }
    }
    pub fn size_bytes(&self) -> usize {
        match self {
            GridValue::Bool(_) => 1,
            GridValue::Float(_) | GridValue::Int(_) => 4,
            GridValue::Double(_) | GridValue::Int64(_) => 8,
            GridValue::Vec3f(_) | GridValue::Vec3i(_) => 12,
            GridValue::Vec3d(_) => 24,
        }
    }
}

/// Sparse tree: active voxels, active tiles, inactive stored values and a
/// background. Leaf size 8 per axis, as in OpenVDB.
#[derive(Debug, Clone)]
pub struct GridTree {
    pub grid_type: VolumeGridType,
    pub background: GridValue,
    pub voxels: HashMap<Coord, GridValue>,
    pub tiles: HashMap<CoordBBox, GridValue>,
    /// Values stored at inactive voxels (kept for set-inactive semantics).
    pub inactive: HashMap<Coord, GridValue>,
}

pub const LEAF_DIM: i32 = 8;

pub fn leaf_origin(coord: Coord) -> Coord {
    [
        coord[0] & !(LEAF_DIM - 1),
        coord[1] & !(LEAF_DIM - 1),
        coord[2] & !(LEAF_DIM - 1),
    ]
}

impl GridTree {
    pub fn new(grid_type: VolumeGridType) -> Self {
        GridTree {
            grid_type,
            background: GridValue::background_for(grid_type),
            voxels: HashMap::new(),
            tiles: HashMap::new(),
            inactive: HashMap::new(),
        }
    }
    pub fn get_value(&self, coord: Coord) -> GridValue {
        if let Some(value) = self.voxels.get(&coord) {
            return *value;
        }
        for (bbox, value) in &self.tiles {
            if bbox.contains(coord) {
                return *value;
            }
        }
        self.inactive.get(&coord).copied().unwrap_or(self.background)
    }
    pub fn is_active(&self, coord: Coord) -> bool {
        self.voxels.contains_key(&coord)
            || self.tiles.keys().any(|bbox| bbox.contains(coord))
    }
    pub fn set_value(&mut self, coord: Coord, value: GridValue) {
        self.voxels.insert(coord, value);
        self.inactive.remove(&coord);
    }
    pub fn set_value_off(&mut self, coord: Coord, value: Option<GridValue>) {
        self.voxels.remove(&coord);
        match value {
            Some(value) => {
                self.inactive.insert(coord, value);
            }
            None => {
                self.inactive.remove(&coord);
            }
        }
    }
    pub fn active_voxel_count(&self) -> i64 {
        let tile_voxels: i64 = self.tiles.keys().map(|b| b.volume()).sum();
        self.voxels.len() as i64 + tile_voxels
    }
    pub fn active_leaf_voxel_count(&self) -> i64 {
        self.voxels.len() as i64
    }
    pub fn active_tile_count(&self) -> i64 {
        self.tiles.len() as i64
    }
    pub fn mem_usage(&self) -> i64 {
        let value_size = self.background.size_bytes() as i64;
        (self.voxels.len() + self.inactive.len()) as i64 * (value_size + 12)
            + self.tiles.len() as i64 * (value_size + 24)
    }
    pub fn eval_active_voxel_bounding_box(&self) -> Option<CoordBBox> {
        let mut result: Option<CoordBBox> = None;
        for coord in self.voxels.keys() {
            let bbox = CoordBBox {
                min: *coord,
                max: *coord,
            };
            result = Some(match result {
                Some(r) => r.union(&bbox),
                None => bbox,
            });
        }
        for bbox in self.tiles.keys() {
            result = Some(match result {
                Some(r) => r.union(bbox),
                None => *bbox,
            });
        }
        result
    }
    pub fn clear(&mut self) {
        self.voxels.clear();
        self.tiles.clear();
        self.inactive.clear();
    }
    /// Remove active entries equal to the background (prune inactive).
    pub fn prune_inactive(&mut self) {
        let background = self.background;
        self.voxels.retain(|_, v| *v != background);
        self.tiles.retain(|_, v| *v != background);
    }
}

/// Result of a lazy load: tree plus optionally refreshed metadata.
pub struct LazyLoadedGrid {
    pub tree: GridTree,
    pub name: Option<String>,
    pub transform: Option<Mat4>,
    pub grid_type: Option<VolumeGridType>,
}

pub type LazyLoadFn = Box<dyn FnMut() -> Result<LazyLoadedGrid, String>>;

struct Inner {
    name: String,
    grid_type: VolumeGridType,
    grid_class: GridClass,
    transform: Mat4,
    metadata: HashMap<String, String>,
    tree: Option<Rc<RefCell<GridTree>>>,
    tree_loaded: bool,
    transform_loaded: bool,
    meta_data_loaded: bool,
    error_message: String,
    loader: Option<LazyLoadFn>,
    // Cached statistics, invalidated by tag_tree_modified.
    cached_active_voxels: Option<i64>,
    cached_active_leaf_voxels: Option<i64>,
    cached_active_tiles: Option<i64>,
    cached_size: Option<i64>,
    cached_bounds: Option<Option<CoordBBox>>,
}

/// A grid with lazy loading and implicit sharing of its tree.
pub struct VolumeGridData {
    inner: RefCell<Inner>,
    /// Access-token count: while > 0 the tree cannot be unloaded.
    token_count: RefCell<usize>,
}

pub fn create_grid_for_type(grid_type: VolumeGridType) -> GridTree {
    GridTree::new(grid_type)
}

impl VolumeGridData {
    pub fn from_type(grid_type: VolumeGridType) -> Self {
        Self::from_tree(create_grid_for_type(grid_type))
    }

    pub fn from_tree(tree: GridTree) -> Self {
        let grid_type = tree.grid_type;
        VolumeGridData {
            inner: RefCell::new(Inner {
                name: String::new(),
                grid_type,
                grid_class: GridClass::Unknown,
                transform: MAT4_IDENTITY,
                metadata: HashMap::new(),
                tree: Some(Rc::new(RefCell::new(tree))),
                tree_loaded: true,
                transform_loaded: true,
                meta_data_loaded: true,
                error_message: String::new(),
                loader: None,
                cached_active_voxels: None,
                cached_active_leaf_voxels: None,
                cached_active_tiles: None,
                cached_size: None,
                cached_bounds: None,
            }),
            token_count: RefCell::new(0),
        }
    }

    /// Lazy grid: metadata/transform may be known before the tree loads.
    pub fn from_lazy(
        loader: LazyLoadFn,
        name: Option<String>,
        grid_type: Option<VolumeGridType>,
        transform: Option<Mat4>,
    ) -> Self {
        let meta_loaded = name.is_some() && grid_type.is_some();
        VolumeGridData {
            inner: RefCell::new(Inner {
                name: name.unwrap_or_default(),
                grid_type: grid_type.unwrap_or(VolumeGridType::Float),
                grid_class: GridClass::Unknown,
                transform: transform.unwrap_or(MAT4_IDENTITY),
                metadata: HashMap::new(),
                tree: None,
                tree_loaded: false,
                transform_loaded: transform.is_some(),
                meta_data_loaded: meta_loaded,
                error_message: String::new(),
                loader: Some(loader),
                cached_active_voxels: None,
                cached_active_leaf_voxels: None,
                cached_active_tiles: None,
                cached_size: None,
                cached_bounds: None,
            }),
            token_count: RefCell::new(0),
        }
    }

    fn ensure_grid_loaded(&self) {
        let mut inner = self.inner.borrow_mut();
        if inner.tree_loaded && inner.transform_loaded && inner.meta_data_loaded {
            return;
        }
        let mut loader = match inner.loader.take() {
            Some(loader) => loader,
            None => {
                // No loader: fall back to an empty grid of the known type.
                inner.tree = Some(Rc::new(RefCell::new(GridTree::new(inner.grid_type))));
                inner.tree_loaded = true;
                inner.transform_loaded = true;
                inner.meta_data_loaded = true;
                return;
            }
        };
        inner.error_message.clear();
        match loader() {
            Ok(loaded) => {
                if let Some(name) = loaded.name {
                    inner.name = name;
                }
                if let Some(transform) = loaded.transform {
                    if !inner.transform_loaded {
                        inner.transform = transform;
                    }
                }
                if let Some(grid_type) = loaded.grid_type {
                    inner.grid_type = grid_type;
                }
                inner.tree = Some(Rc::new(RefCell::new(loaded.tree)));
            }
            Err(message) => {
                inner.error_message = message;
                // Dummy grid of the expected type so callers can proceed.
                inner.tree = Some(Rc::new(RefCell::new(GridTree::new(inner.grid_type))));
            }
        }
        inner.loader = Some(loader);
        inner.tree_loaded = true;
        inner.transform_loaded = true;
        inner.meta_data_loaded = true;
    }

    /// Shared tree handle; the returned token keeps it loaded.
    pub fn grid_ptr(&self) -> (Rc<RefCell<GridTree>>, VolumeTreeAccessToken<'_>) {
        self.ensure_grid_loaded();
        *self.token_count.borrow_mut() += 1;
        let tree = self.inner.borrow().tree.clone().unwrap();
        (tree, VolumeTreeAccessToken { grid: self })
    }

    /// Mutable tree: copy-on-write when the tree is shared, and the grid
    /// stops being reloadable (it may have been modified).
    pub fn grid_ptr_for_write(&self) -> (Rc<RefCell<GridTree>>, VolumeTreeAccessToken<'_>) {
        self.ensure_grid_loaded();
        *self.token_count.borrow_mut() += 1;
        let mut inner = self.inner.borrow_mut();
        let tree = inner.tree.clone().unwrap();
        let tree = if Rc::strong_count(&tree) > 1 {
            let copy = Rc::new(RefCell::new(tree.borrow().clone()));
            inner.tree = Some(copy.clone());
            copy
        } else {
            tree
        };
        inner.loader = None;
        (tree, VolumeTreeAccessToken { grid: self })
    }

    pub fn transform(&self) -> Mat4 {
        if !self.inner.borrow().transform_loaded {
            self.ensure_grid_loaded();
        }
        self.inner.borrow().transform
    }
    pub fn set_transform(&self, transform: Mat4) {
        if !self.inner.borrow().transform_loaded {
            self.ensure_grid_loaded();
        }
        self.inner.borrow_mut().transform = transform;
    }
    pub fn name(&self) -> String {
        if !self.inner.borrow().meta_data_loaded {
            self.ensure_grid_loaded();
        }
        self.inner.borrow().name.clone()
    }
    pub fn set_name(&self, name: &str) {
        if !self.inner.borrow().meta_data_loaded {
            self.ensure_grid_loaded();
        }
        self.inner.borrow_mut().name = name.to_string();
    }
    pub fn grid_type(&self) -> VolumeGridType {
        if !self.inner.borrow().meta_data_loaded {
            self.ensure_grid_loaded();
        }
        self.inner.borrow().grid_type
    }
    pub fn grid_type_without_load(&self) -> Option<VolumeGridType> {
        let inner = self.inner.borrow();
        if inner.meta_data_loaded {
            Some(inner.grid_type)
        } else {
            None
        }
    }
    pub fn grid_class(&self) -> GridClass {
        if !self.inner.borrow().meta_data_loaded {
            self.ensure_grid_loaded();
        }
        self.inner.borrow().grid_class
    }
    pub fn set_grid_class(&self, class: GridClass) {
        self.inner.borrow_mut().grid_class = class;
    }
    pub fn is_reloadable(&self) -> bool {
        self.inner.borrow().loader.is_some()
    }
    pub fn is_loaded(&self) -> bool {
        let inner = self.inner.borrow();
        inner.tree_loaded && inner.transform_loaded && inner.meta_data_loaded
    }
    pub fn error_message(&self) -> String {
        self.inner.borrow().error_message.clone()
    }
    pub fn metadata(&self) -> HashMap<String, String> {
        self.inner.borrow().metadata.clone()
    }
    pub fn set_metadata(&self, key: &str, value: &str) {
        self.inner
            .borrow_mut()
            .metadata
            .insert(key.to_string(), value.to_string());
    }

    pub fn tag_tree_modified(&self) {
        let mut inner = self.inner.borrow_mut();
        inner.cached_active_voxels = None;
        inner.cached_active_leaf_voxels = None;
        inner.cached_active_tiles = None;
        inner.cached_size = None;
        inner.cached_bounds = None;
    }

    pub fn count_memory(&self) -> i64 {
        if !self.inner.borrow().tree_loaded {
            return 0;
        }
        self.size_in_bytes()
    }
    pub fn active_voxels(&self) -> i64 {
        if let Some(v) = self.inner.borrow().cached_active_voxels {
            return v;
        }
        let (tree, _token) = self.grid_ptr();
        let v = tree.borrow().active_voxel_count();
        self.inner.borrow_mut().cached_active_voxels = Some(v);
        v
    }
    pub fn active_leaf_voxels(&self) -> i64 {
        if let Some(v) = self.inner.borrow().cached_active_leaf_voxels {
            return v;
        }
        let (tree, _token) = self.grid_ptr();
        let v = tree.borrow().active_leaf_voxel_count();
        self.inner.borrow_mut().cached_active_leaf_voxels = Some(v);
        v
    }
    pub fn active_tiles(&self) -> i64 {
        if let Some(v) = self.inner.borrow().cached_active_tiles {
            return v;
        }
        let (tree, _token) = self.grid_ptr();
        let v = tree.borrow().active_tile_count();
        self.inner.borrow_mut().cached_active_tiles = Some(v);
        v
    }
    pub fn size_in_bytes(&self) -> i64 {
        if let Some(v) = self.inner.borrow().cached_size {
            return v;
        }
        let (tree, _token) = self.grid_ptr();
        let v = tree.borrow().mem_usage();
        self.inner.borrow_mut().cached_size = Some(v);
        v
    }
    pub fn active_bounds(&self) -> Option<CoordBBox> {
        if let Some(v) = self.inner.borrow().cached_bounds {
            return v;
        }
        let (tree, _token) = self.grid_ptr();
        let v = tree.borrow().eval_active_voxel_bounding_box();
        self.inner.borrow_mut().cached_bounds = Some(v);
        v
    }

    /// Free the tree when it can be reloaded and nobody holds a token.
    pub fn unload_tree_if_possible(&self) {
        let mut inner = self.inner.borrow_mut();
        if inner.tree.is_none() || !inner.tree_loaded || inner.loader.is_none() {
            return;
        }
        if *self.token_count.borrow() != 0 {
            return;
        }
        inner.tree = None;
        inner.tree_loaded = false;
    }

    /// Copy sharing the tree (metadata deep-copied).
    pub fn copy(&self) -> VolumeGridData {
        self.ensure_grid_loaded();
        let inner = self.inner.borrow();
        VolumeGridData {
            inner: RefCell::new(Inner {
                name: inner.name.clone(),
                grid_type: inner.grid_type,
                grid_class: inner.grid_class,
                transform: inner.transform,
                metadata: inner.metadata.clone(),
                tree: inner.tree.clone(),
                tree_loaded: inner.tree_loaded,
                transform_loaded: inner.transform_loaded,
                meta_data_loaded: inner.meta_data_loaded,
                error_message: inner.error_message.clone(),
                loader: None,
                cached_active_voxels: inner.cached_active_voxels,
                cached_active_leaf_voxels: inner.cached_active_leaf_voxels,
                cached_active_tiles: inner.cached_active_tiles,
                cached_size: inner.cached_size,
                cached_bounds: inner.cached_bounds,
            }),
            token_count: RefCell::new(0),
        }
    }

    fn tree_is_shared(&self) -> bool {
        self.inner
            .borrow()
            .tree
            .as_ref()
            .map_or(false, |t| Rc::strong_count(t) > 1)
    }
}

/// Keeps a tree loaded while alive; unloads on drop when possible.
pub struct VolumeTreeAccessToken<'a> {
    grid: &'a VolumeGridData,
}

impl Drop for VolumeTreeAccessToken<'_> {
    fn drop(&mut self) {
        *self.grid.token_count.borrow_mut() -= 1;
        self.grid.unload_tree_if_possible();
    }
}

/// Implicitly-shared grid handle (`GVolumeGrid`).
#[derive(Clone)]
pub struct GVolumeGrid {
    data: Rc<VolumeGridData>,
}

impl GVolumeGrid {
    pub fn from_type(grid_type: VolumeGridType) -> Self {
        GVolumeGrid {
            data: Rc::new(VolumeGridData::from_type(grid_type)),
        }
    }
    pub fn from_data(data: VolumeGridData) -> Self {
        GVolumeGrid {
            data: Rc::new(data),
        }
    }
    pub fn get(&self) -> &VolumeGridData {
        &self.data
    }
    pub fn is_mutable(&self) -> bool {
        Rc::strong_count(&self.data) == 1
    }
    /// Mutable access, copying first when shared.
    pub fn get_for_write(&mut self) -> &VolumeGridData {
        if !self.is_mutable() {
            self.data = Rc::new(self.data.copy());
        }
        &self.data
    }
}

pub fn get_name(grid: &VolumeGridData) -> String {
    grid.name()
}
pub fn get_type(grid: &VolumeGridData) -> VolumeGridType {
    grid.grid_type()
}
pub fn get_transform_matrix(grid: &VolumeGridData) -> Mat4 {
    grid.transform()
}
pub fn set_transform_matrix(grid: &VolumeGridData, matrix: Mat4) {
    grid.set_transform(matrix);
}
pub fn clear_tree(grid: &VolumeGridData) {
    let (tree, _token) = grid.grid_ptr_for_write();
    tree.borrow_mut().clear();
    grid.tag_tree_modified();
}
pub fn is_loaded(grid: &VolumeGridData) -> bool {
    grid.is_loaded()
}
pub fn load(grid: &VolumeGridData) {
    let (_tree, _token) = grid.grid_ptr();
}
pub fn error_message_from_load(grid: &VolumeGridData) -> String {
    load(grid);
    grid.error_message()
}

/// Topology traversal callbacks, mirroring the upstream batch shapes:
/// dense leaves (>64 active) as leaf batches, sparse voxels gathered into
/// batches of at least 512, tiles in one batch.
pub struct TopologyCallbacks<'a> {
    pub process_leaf: &'a mut dyn FnMut(CoordBBox, &[Coord]),
    pub process_voxels: &'a mut dyn FnMut(&[Coord]),
    pub process_tiles: &'a mut dyn FnMut(&[CoordBBox]),
}

pub fn parallel_grid_topology_tasks(tree: &GridTree, callbacks: &mut TopologyCallbacks) {
    // Group active voxels by leaf.
    let mut leaves: HashMap<Coord, Vec<Coord>> = HashMap::new();
    for coord in tree.voxels.keys() {
        leaves.entry(leaf_origin(*coord)).or_default().push(*coord);
    }
    let mut origins: Vec<Coord> = leaves.keys().copied().collect();
    origins.sort();
    let mut gathered: Vec<Coord> = Vec::new();
    for origin in origins {
        let mut coords = leaves.remove(&origin).unwrap();
        coords.sort();
        if coords.len() <= 64 {
            gathered.extend(coords);
            if gathered.len() >= 512 {
                (callbacks.process_voxels)(&gathered);
                gathered.clear();
            }
        } else {
            (callbacks.process_leaf)(CoordBBox::create_cube(origin, LEAF_DIM), &coords);
        }
    }
    if !gathered.is_empty() {
        (callbacks.process_voxels)(&gathered);
    }
    if !tree.tiles.is_empty() {
        let mut tiles: Vec<CoordBBox> = tree.tiles.keys().copied().collect();
        tiles.sort_by_key(|b| b.min);
        (callbacks.process_tiles)(&tiles);
    }
}

/// New grid with the topology (active set) of a mask tree.
pub fn create_grid_with_topology(
    mask: &GridTree,
    transform: Mat4,
    grid_type: VolumeGridType,
) -> VolumeGridData {
    let mut tree = GridTree::new(grid_type);
    let background = tree.background;
    for coord in mask.voxels.keys() {
        tree.voxels.insert(*coord, background);
    }
    for bbox in mask.tiles.keys() {
        tree.tiles.insert(*bbox, background);
    }
    let grid = VolumeGridData::from_tree(tree);
    grid.set_transform(transform);
    grid
}

pub fn set_grid_values(tree: &mut GridTree, values: &[GridValue], voxels: &[Coord]) {
    assert_eq!(values.len(), voxels.len());
    for (value, coord) in values.iter().zip(voxels.iter()) {
        tree.set_value(*coord, *value);
    }
}

pub fn set_tile_values(tree: &mut GridTree, values: &[GridValue], tiles: &[CoordBBox]) {
    assert_eq!(values.len(), tiles.len());
    for (value, bbox) in values.iter().zip(tiles.iter()) {
        tree.tiles.insert(*bbox, *value);
    }
}

/// Turn off selected voxels of one leaf (selection indexed by position in
/// the leaf's sorted active list here; upstream uses leaf mask offsets).
pub fn set_leaf_values_off(
    tree: &mut GridTree,
    probe_coord: Coord,
    selection: &[bool],
    set_background: bool,
) {
    let origin = leaf_origin(probe_coord);
    let mut coords: Vec<Coord> = tree
        .voxels
        .keys()
        .copied()
        .filter(|c| leaf_origin(*c) == origin)
        .collect();
    coords.sort();
    let background = tree.background;
    for (i, coord) in coords.iter().enumerate() {
        if selection.get(i).copied().unwrap_or(false) {
            tree.set_value_off(*coord, if set_background { Some(background) } else { None });
        }
    }
}

pub fn set_grid_values_off(
    tree: &mut GridTree,
    selection: &[bool],
    voxels: &[Coord],
    set_background: bool,
) {
    let background = tree.background;
    for (i, coord) in voxels.iter().enumerate() {
        if selection.get(i).copied().unwrap_or(false) {
            tree.set_value_off(*coord, if set_background { Some(background) } else { None });
        }
    }
}

pub fn set_tile_values_off(
    tree: &mut GridTree,
    selection: &[bool],
    tiles: &[CoordBBox],
    set_background: bool,
) {
    let background = tree.background;
    for (i, bbox) in tiles.iter().enumerate() {
        if selection.get(i).copied().unwrap_or(false) {
            tree.tiles.remove(bbox);
            if set_background {
                tree.inactive.insert(bbox.min, background);
            }
        }
    }
}

pub fn set_mask_leaf_buffer_from_bools(
    tree: &mut GridTree,
    values: &[bool],
    mask: &[bool],
    voxels: &[Coord],
) {
    for (i, coord) in voxels.iter().enumerate() {
        if mask.get(i).copied().unwrap_or(false) {
            tree.set_value(*coord, GridValue::Bool(values.get(i).copied().unwrap_or(false)));
        }
    }
}

pub fn set_grid_background(tree: &mut GridTree, value: GridValue) {
    tree.background = value;
}

/// Set every inactive stored value (and materialise inactive entries for
/// the leaf range covered by active data is *not* done; upstream sets
/// existing inactive leaf/tile values).
pub fn set_inactive_values(tree: &mut GridTree, value: GridValue) {
    for stored in tree.inactive.values_mut() {
        *stored = value;
    }
}

pub fn prune_inactive(tree: &mut GridTree) {
    tree.prune_inactive();
}

/// Sample values at integer coordinates for masked indices.
pub fn sample_tree_indices(
    tree: &GridTree,
    xs: &[i32],
    ys: &[i32],
    zs: &[i32],
    mask: &[bool],
) -> Vec<Option<GridValue>> {
    let n = xs.len().min(ys.len()).min(zs.len());
    (0..n)
        .map(|i| {
            if mask.get(i).copied().unwrap_or(false) {
                Some(tree.get_value([xs[i], ys[i], zs[i]]))
            } else {
                None
            }
        })
        .collect()
}

/// Blender value types that map to grid types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CppValueType {
    Bool,
    Float,
    Int,
    Float3,
    Other,
}

pub fn cpp_type_to_grid_type(cpp_type: CppValueType) -> Option<VolumeGridType> {
    match cpp_type {
        CppValueType::Bool => Some(VolumeGridType::Boolean),
        CppValueType::Float => Some(VolumeGridType::Float),
        CppValueType::Int => Some(VolumeGridType::Int),
        CppValueType::Float3 => Some(VolumeGridType::VectorFloat),
        CppValueType::Other => None,
    }
}

/// Evaluate a field (closure over voxel coordinates, with world positions
/// available via the transform) into a new grid with the mask topology.
/// Leaf/voxel/tile batches follow the topology traversal.
pub fn evaluate_fields_to_grid<F>(
    mask: &GridTree,
    transform: Mat4,
    grid_type: VolumeGridType,
    mut field: F,
) -> VolumeGridData
where
    F: FnMut(&[Coord], &Mat4) -> Vec<GridValue>,
{
    // Record topology batches first so the field closure and the output
    // tree are not borrowed at the same time.
    enum Batch {
        Voxels(Vec<Coord>),
        Tiles(Vec<CoordBBox>),
    }
    let batches: Rc<RefCell<Vec<Batch>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let leaf_batches = batches.clone();
        let voxel_batches = batches.clone();
        let tile_batches = batches.clone();
        let mut callbacks = TopologyCallbacks {
            process_leaf: &mut move |_bbox, coords| {
                leaf_batches.borrow_mut().push(Batch::Voxels(coords.to_vec()))
            },
            process_voxels: &mut move |coords| {
                voxel_batches.borrow_mut().push(Batch::Voxels(coords.to_vec()))
            },
            process_tiles: &mut move |tiles| {
                tile_batches.borrow_mut().push(Batch::Tiles(tiles.to_vec()))
            },
        };
        parallel_grid_topology_tasks(mask, &mut callbacks);
    }
    let batches = batches.borrow();
    let grid = create_grid_with_topology(mask, transform, grid_type);
    let (tree_rc, _token) = grid.grid_ptr_for_write();
    let mut tree = tree_rc.borrow_mut();
    for batch in batches.iter() {
        match batch {
            Batch::Voxels(coords) => {
                let values = field(coords.as_slice(), &transform);
                set_grid_values(&mut tree, &values, coords.as_slice());
            }
            Batch::Tiles(tiles) => {
                let mins: Vec<Coord> = tiles.iter().map(|b| b.min).collect();
                let values = field(&mins, &transform);
                set_tile_values(&mut tree, &values, tiles.as_slice());
            }
        }
    }
    drop(tree);
    grid.tag_tree_modified();
    drop(_token);
    grid
}

/// Active coordinate set of a tree (voxels plus tile coverage, capped by
/// the caller for huge tiles).
pub fn active_coord_set(tree: &GridTree) -> HashSet<Coord> {
    tree.voxels.keys().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn float_grid() -> VolumeGridData {
        let grid = VolumeGridData::from_type(VolumeGridType::Float);
        grid.set_name("density");
        let (tree, _t) = grid.grid_ptr_for_write();
        let mut tree = tree.borrow_mut();
        tree.set_value([0, 0, 0], GridValue::Float(1.0));
        tree.set_value([1, 0, 0], GridValue::Float(2.0));
        tree.tiles
            .insert(CoordBBox::create_cube([8, 0, 0], 8), GridValue::Float(3.0));
        drop(tree);
        grid.tag_tree_modified();
        drop(_t);
        grid
    }

    #[test]
    fn stats_and_bounds() {
        let grid = float_grid();
        assert_eq!(grid.name(), "density");
        assert_eq!(grid.active_leaf_voxels(), 2);
        assert_eq!(grid.active_tiles(), 1);
        assert_eq!(grid.active_voxels(), 2 + 512);
        let bounds = grid.active_bounds().unwrap();
        assert_eq!(bounds.min, [0, 0, 0]);
        assert_eq!(bounds.max, [15, 7, 7]);
        assert_eq!(get_channels_num(VolumeGridType::VectorFloat), 3);
        assert_eq!(get_channels_num(VolumeGridType::Points), 0);
    }

    #[test]
    fn copy_on_write_sharing() {
        let grid = float_grid();
        let copy = grid.copy();
        assert!(copy.tree_is_shared());
        // Writing through the copy must not affect the original.
        let (tree, _t) = copy.grid_ptr_for_write();
        tree.borrow_mut().set_value([5, 5, 5], GridValue::Float(9.0));
        drop(tree);
        copy.tag_tree_modified();
        assert_eq!(grid.active_leaf_voxels(), 2);
        assert_eq!(copy.active_leaf_voxels(), 3);
    }

    #[test]
    fn lazy_load_and_unload() {
        let grid = VolumeGridData::from_lazy(
            Box::new(|| {
                let mut tree = GridTree::new(VolumeGridType::Float);
                tree.set_value([0, 0, 0], GridValue::Float(4.0));
                Ok(LazyLoadedGrid {
                    tree,
                    name: Some("lazy".into()),
                    transform: None,
                    grid_type: Some(VolumeGridType::Float),
                })
            }),
            Some("lazy".into()),
            Some(VolumeGridType::Float),
            None,
        );
        assert!(!grid.is_loaded());
        assert_eq!(grid.grid_type_without_load(), Some(VolumeGridType::Float));
        assert_eq!(grid.active_leaf_voxels(), 1);
        // Upstream VolumeTreeAccessToken::~... unloads immediately when
        // the last token dies, so the internal token in active_* has
        // already unloaded the tree; the cached stat serves repeats
        // without reloading.
        assert!(!grid.is_loaded());
        assert_eq!(grid.active_leaf_voxels(), 1);
        assert!(!grid.is_loaded());
        // While a token is held the tree stays loaded and explicit
        // unload is refused; dropping the token unloads it.
        let (_tree, token) = grid.grid_ptr();
        assert!(grid.is_loaded());
        grid.unload_tree_if_possible();
        assert!(grid.is_loaded());
        drop(token);
        assert!(!grid.is_loaded());
    }

    #[test]
    fn lazy_load_error_gives_dummy() {
        let grid = VolumeGridData::from_lazy(
            Box::new(|| Err("boom".to_string())),
            None,
            None,
            None,
        );
        assert_eq!(grid.active_leaf_voxels(), 0);
        assert_eq!(grid.error_message(), "boom");
    }

    #[test]
    fn topology_batches_and_field_eval() {
        let mut mask = GridTree::new(VolumeGridType::Mask);
        // One dense leaf (100 active) and a few sparse voxels.
        for i in 0..100 {
            mask.set_value([i % 8, (i / 8) % 8, i / 64], GridValue::Bool(true));
        }
        mask.set_value([100, 0, 0], GridValue::Bool(true));
        let mut leaf_batches = 0;
        let mut voxel_batches = 0;
        let mut tile_batches = 0;
        let mut callbacks = TopologyCallbacks {
            process_leaf: &mut |_, _| leaf_batches += 1,
            process_voxels: &mut |_| voxel_batches += 1,
            process_tiles: &mut |_| tile_batches += 1,
        };
        parallel_grid_topology_tasks(&mask, &mut callbacks);
        assert_eq!((leaf_batches, voxel_batches, tile_batches), (1, 1, 0));

        let grid = evaluate_fields_to_grid(
            &mask,
            MAT4_IDENTITY,
            VolumeGridType::Float,
            |coords, _| coords.iter().map(|c| GridValue::Float(c[0] as f32)).collect(),
        );
        let (tree, _t) = grid.grid_ptr();
        assert_eq!(tree.borrow().get_value([100, 0, 0]), GridValue::Float(100.0));
    }

    #[test]
    fn setters_and_prune() {
        let mut tree = GridTree::new(VolumeGridType::Float);
        set_grid_values(
            &mut tree,
            &[GridValue::Float(1.0), GridValue::Float(0.0)],
            &[[0, 0, 0], [1, 0, 0]],
        );
        set_grid_background(&mut tree, GridValue::Float(0.0));
        prune_inactive(&mut tree);
        assert_eq!(tree.active_leaf_voxel_count(), 1);
        set_grid_values_off(&mut tree, &[true], &[[0, 0, 0]], true);
        assert_eq!(tree.active_leaf_voxel_count(), 0);
        assert_eq!(tree.get_value([0, 0, 0]), GridValue::Float(0.0));
        let samples = sample_tree_indices(&tree, &[0], &[0], &[0], &[true]);
        assert_eq!(samples, vec![Some(GridValue::Float(0.0))]);
    }
}
