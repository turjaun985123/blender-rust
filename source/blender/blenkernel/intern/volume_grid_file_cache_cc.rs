//! Rust port of upstream `source/blender/blenkernel/intern/volume_grid_file_cache.cc`.
//! Global cache of VDB files: per-file metadata, per-grid lazy handles by
//! simplify level, and a memory cache of loaded trees keyed by
//! (file, grid, simplify level) so reloads after unload are cheap.
//!
//! Self-contained kernel: grids are sparse hash trees, disk reads are an
//! injected reader trait, simplify uses box-average downsampling.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/volume_grid_file_cache.cc";
pub const ORIGINAL_LINES: u32 = 321;
pub const STATUS: &str = "written-partial: OpenVDB file IO is an injected reader; memory cache is a local map (no global memory-pressure eviction)";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

pub type Coord = [i32; 3];
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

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
}

/// One grid (metadata + sparse tree).
#[derive(Debug, Clone)]
pub struct Grid {
    pub name: String,
    pub grid_type: VolumeGridType,
    pub transform: Mat4,
    pub background: GridValue,
    pub voxels: HashMap<Coord, GridValue>,
    pub metadata: HashMap<String, String>,
}

impl Grid {
    pub fn new(name: impl Into<String>, grid_type: VolumeGridType) -> Self {
        Grid {
            name: name.into(),
            grid_type,
            transform: MAT4_IDENTITY,
            background: GridValue::background_for(grid_type),
            voxels: HashMap::new(),
            metadata: HashMap::new(),
        }
    }
    /// Metadata-only copy (no tree), as read by readAllGridMetadata.
    pub fn metadata_copy(&self) -> Grid {
        Grid {
            voxels: HashMap::new(),
            ..self.clone()
        }
    }
    pub fn mem_usage(&self) -> i64 {
        self.voxels.len() as i64 * 16
    }
    /// Downsample by 2^level with box averaging; transform voxel size
    /// scales accordingly and origin shifts by half a new voxel.
    pub fn simplified(&self, level: i32) -> Grid {
        if level <= 0 {
            return self.clone();
        }
        let block = 1i32 << level;
        let mut groups: HashMap<Coord, Vec<GridValue>> = HashMap::new();
        for (coord, value) in &self.voxels {
            let key = [
                coord[0].div_euclid(block),
                coord[1].div_euclid(block),
                coord[2].div_euclid(block),
            ];
            groups.entry(key).or_default().push(*value);
        }
        let mut grid = self.metadata_copy();
        grid.voxels = groups
            .into_iter()
            .map(|(key, values)| (key, GridValue::average(&values)))
            .collect();
        let factor = block as f32;
        for col in 0..3 {
            for row in 0..3 {
                grid.transform[col][row] *= factor;
            }
        }
        for row in 0..3 {
            let voxel = (grid.transform[0][row].powi(2)
                + grid.transform[1][row].powi(2)
                + grid.transform[2][row].powi(2))
            .sqrt();
            let _ = voxel;
            grid.transform[3][row] -= grid.transform[row][row] / 2.0;
        }
        grid
    }
}

/// Disk access, injected. Implementations wrap the OpenVDB reader.
pub trait VdbReader {
    /// All grid metadata + file metadata, without trees.
    fn read_all_grid_metadata(
        &self,
        file_path: &str,
    ) -> Result<(Vec<Grid>, HashMap<String, String>), String>;
    /// One full grid including its tree.
    fn read_grid(&self, file_path: &str, grid_name: &str) -> Result<Grid, String>;
}

/// Lazy grid handle: metadata known, tree loaded on demand through the
/// memory cache. `mutable` tracks implicit-sharing mutability for
/// `unload_unused` (only uniquely-owned handles are dropped upstream).
#[derive(Debug, Clone)]
pub struct LazyGrid {
    pub file_path: String,
    pub grid_name: String,
    pub simplify_level: i32,
    pub metadata_grid: Option<Grid>,
    pub mutable: bool,
}

impl LazyGrid {
    pub fn name(&self) -> &str {
        &self.grid_name
    }
    pub fn grid_type_without_load(&self) -> Option<VolumeGridType> {
        self.metadata_grid.as_ref().map(|g| g.grid_type)
    }
    /// Load the full grid (through the memory cache).
    pub fn load<R: VdbReader>(&self, reader: &R, cache: &mut GlobalCache) -> Option<Grid> {
        load_single_grid_from_disk_cached(
            reader,
            cache,
            &self.file_path,
            &self.grid_name,
            self.simplify_level,
        )
    }
}

/// Cache for one grid in a file.
#[derive(Debug, Clone)]
pub struct GridCache {
    pub meta_data_grid: Grid,
    pub grid_by_simplify_level: HashMap<i32, LazyGrid>,
}

/// Cache for one file.
#[derive(Debug, Clone, Default)]
pub struct FileCache {
    pub error_message: String,
    pub meta_data: HashMap<String, String>,
    pub grids: Vec<GridCache>,
}

impl FileCache {
    pub fn grid_cache_by_name(&mut self, name: &str) -> Option<&mut GridCache> {
        self.grids
            .iter_mut()
            .find(|cache| cache.meta_data_grid.name == name)
    }
}

/// Identifies a loaded tree in the memory cache.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GridReadKey {
    pub file_path: String,
    pub grid_name: String,
    pub simplify_level: i32,
}

impl GridReadKey {
    pub fn hash_value(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }
}

/// Cached loaded tree with lazily counted memory.
#[derive(Debug, Clone)]
pub struct GridReadValue {
    pub grid: Grid,
    bytes: std::cell::Cell<i64>,
}

impl GridReadValue {
    pub fn new(grid: Grid) -> Self {
        GridReadValue {
            grid,
            bytes: std::cell::Cell::new(0),
        }
    }
    pub fn count_memory(&self) -> i64 {
        if self.bytes.get() == 0 {
            self.bytes.set(self.grid.mem_usage());
        }
        self.bytes.get()
    }
}

/// The global cache (one per application upstream; explicit here, with a
/// process-wide instance available via `get_global_cache`).
#[derive(Default)]
pub struct GlobalCache {
    pub file_map: HashMap<String, FileCache>,
    pub memory_cache: HashMap<GridReadKey, GridReadValue>,
}

impl GlobalCache {
    pub fn new() -> Self {
        GlobalCache::default()
    }
    pub fn count_memory(&self) -> i64 {
        self.memory_cache.values().map(|v| v.count_memory()).sum()
    }
}

static GLOBAL_CACHE: Mutex<Option<GlobalCache>> = Mutex::new(None);

/// Run `f` with the process-wide cache locked.
pub fn with_global_cache<T>(f: impl FnOnce(&mut GlobalCache) -> T) -> T {
    let mut guard = GLOBAL_CACHE.lock().unwrap();
    let cache = guard.get_or_insert_with(GlobalCache::new);
    f(cache)
}

/// Read file metadata and build its cache; errors are stored, not raised.
pub fn create_file_cache<R: VdbReader>(reader: &R, file_path: &str) -> FileCache {
    match reader.read_all_grid_metadata(file_path) {
        Ok((grids, meta_data)) => FileCache {
            error_message: String::new(),
            meta_data,
            grids: grids
                .into_iter()
                .map(|grid| GridCache {
                    meta_data_grid: grid.metadata_copy(),
                    grid_by_simplify_level: HashMap::new(),
                })
                .collect(),
        },
        Err(message) => FileCache {
            error_message: message,
            meta_data: HashMap::new(),
            grids: Vec::new(),
        },
    }
}

fn get_file_cache<'a, R: VdbReader>(
    reader: &R,
    cache: &'a mut GlobalCache,
    file_path: &str,
) -> &'a mut FileCache {
    cache
        .file_map
        .entry(file_path.to_string())
        .or_insert_with(|| create_file_cache(reader, file_path))
}

pub fn load_single_grid_from_disk<R: VdbReader>(
    reader: &R,
    file_path: &str,
    grid_name: &str,
) -> Result<Grid, String> {
    reader.read_grid(file_path, grid_name)
}

/// Load through the memory cache; simplified levels derive from level 0.
pub fn load_single_grid_from_disk_cached<R: VdbReader>(
    reader: &R,
    cache: &mut GlobalCache,
    file_path: &str,
    grid_name: &str,
    simplify_level: i32,
) -> Option<Grid> {
    let key = GridReadKey {
        file_path: file_path.to_string(),
        grid_name: grid_name.to_string(),
        simplify_level,
    };
    if let Some(value) = cache.memory_cache.get(&key) {
        return Some(value.grid.clone());
    }
    let grid = if simplify_level == 0 {
        load_single_grid_from_disk(reader, file_path, grid_name).ok()?
    } else {
        let main = load_single_grid_from_disk_cached(reader, cache, file_path, grid_name, 0)?;
        main.simplified(simplify_level)
    };
    cache
        .memory_cache
        .insert(key, GridReadValue::new(grid.clone()));
    Some(grid)
}

/// Cached lazy handle for one grid/simplify level, created on first use.
/// The metadata grid is attached only at level 0 (simplified transforms
/// would need updating first, as upstream notes).
fn get_cached_grid(
    file_path: &str,
    grid_cache: &mut GridCache,
    simplify_level: i32,
) -> LazyGrid {
    if let Some(grid) = grid_cache.grid_by_simplify_level.get(&simplify_level) {
        return grid.clone();
    }
    let grid = LazyGrid {
        file_path: file_path.to_string(),
        grid_name: grid_cache.meta_data_grid.name.clone(),
        simplify_level,
        metadata_grid: if simplify_level == 0 {
            Some(grid_cache.meta_data_grid.clone())
        } else {
            None
        },
        mutable: true,
    };
    grid_cache
        .grid_by_simplify_level
        .insert(simplify_level, grid.clone());
    grid
}

pub fn get_grid_from_file<R: VdbReader>(
    reader: &R,
    cache: &mut GlobalCache,
    file_path: &str,
    grid_name: &str,
    simplify_level: i32,
) -> Option<LazyGrid> {
    let file_cache = get_file_cache(reader, cache, file_path);
    let grid_cache = file_cache.grid_cache_by_name(grid_name)?;
    Some(get_cached_grid(file_path, grid_cache, simplify_level))
}

pub struct GridsFromFile {
    pub grids: Vec<LazyGrid>,
    pub file_meta_data: HashMap<String, String>,
    pub error_message: String,
}

pub fn get_all_grids_from_file<R: VdbReader>(
    reader: &R,
    cache: &mut GlobalCache,
    file_path: &str,
    simplify_level: i32,
) -> GridsFromFile {
    let file_cache = get_file_cache(reader, cache, file_path);
    if !file_cache.error_message.is_empty() {
        return GridsFromFile {
            grids: Vec::new(),
            file_meta_data: HashMap::new(),
            error_message: file_cache.error_message.clone(),
        };
    }
    let file_meta_data = file_cache.meta_data.clone();
    let grids = file_cache
        .grids
        .iter_mut()
        .map(|grid_cache| get_cached_grid(file_path, grid_cache, simplify_level))
        .collect();
    GridsFromFile {
        grids,
        file_meta_data,
        error_message: String::new(),
    }
}

/// Drop cached lazy handles that are uniquely owned (mutable); shared
/// handles stay so their trees are not reloaded needlessly.
pub fn unload_unused(cache: &mut GlobalCache) {
    for file_cache in cache.file_map.values_mut() {
        for grid_cache in &mut file_cache.grids {
            grid_cache
                .grid_by_simplify_level
                .retain(|_, grid| !grid.mutable);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FakeReader {
        reads: RefCell<usize>,
    }

    impl VdbReader for FakeReader {
        fn read_all_grid_metadata(
            &self,
            file_path: &str,
        ) -> Result<(Vec<Grid>, HashMap<String, String>), String> {
            if file_path == "missing.vdb" {
                return Err("Unknown error reading VDB file".to_string());
            }
            let mut density = Grid::new("density", VolumeGridType::Float);
            density.voxels.insert([0, 0, 0], GridValue::Float(1.0));
            Ok((
                vec![density, Grid::new("temperature", VolumeGridType::Float)],
                HashMap::from([("creator".to_string(), "Houdini".to_string())]),
            ))
        }
        fn read_grid(&self, _file_path: &str, grid_name: &str) -> Result<Grid, String> {
            *self.reads.borrow_mut() += 1;
            let mut grid = Grid::new(grid_name, VolumeGridType::Float);
            for x in 0..2 {
                for y in 0..2 {
                    for z in 0..2 {
                        grid.voxels.insert([x, y, z], GridValue::Float(2.0));
                    }
                }
            }
            Ok(grid)
        }
    }

    #[test]
    fn file_cache_and_lazy_handles() {
        let reader = FakeReader {
            reads: RefCell::new(0),
        };
        let mut cache = GlobalCache::new();
        let all = get_all_grids_from_file(&reader, &mut cache, "smoke.vdb", 0);
        assert_eq!(all.grids.len(), 2);
        assert_eq!(all.file_meta_data["creator"], "Houdini");
        assert!(all.grids[0].metadata_grid.is_some());
        // Same handle returned from cache.
        let again = get_grid_from_file(&reader, &mut cache, "smoke.vdb", "density", 0).unwrap();
        assert_eq!(again.grid_name, "density");
        assert!(get_grid_from_file(&reader, &mut cache, "smoke.vdb", "nope", 0).is_none());

        let missing = get_all_grids_from_file(&reader, &mut cache, "missing.vdb", 0);
        assert!(!missing.error_message.is_empty());
        assert!(missing.grids.is_empty());
    }

    #[test]
    fn memory_cache_and_simplify() {
        let reader = FakeReader {
            reads: RefCell::new(0),
        };
        let mut cache = GlobalCache::new();
        let grid =
            load_single_grid_from_disk_cached(&reader, &mut cache, "smoke.vdb", "density", 0)
                .unwrap();
        assert_eq!(grid.voxels.len(), 8);
        let _again =
            load_single_grid_from_disk_cached(&reader, &mut cache, "smoke.vdb", "density", 0)
                .unwrap();
        assert_eq!(*reader.reads.borrow(), 1);

        let half =
            load_single_grid_from_disk_cached(&reader, &mut cache, "smoke.vdb", "density", 1)
                .unwrap();
        assert_eq!(half.voxels.len(), 1);
        assert_eq!(half.voxels[&[0, 0, 0]], GridValue::Float(2.0));
        assert_eq!(*reader.reads.borrow(), 1);
        assert!(cache.count_memory() > 0);
    }

    #[test]
    fn unload_unused_drops_mutable_handles() {
        let reader = FakeReader {
            reads: RefCell::new(0),
        };
        let mut cache = GlobalCache::new();
        let _ = get_all_grids_from_file(&reader, &mut cache, "smoke.vdb", 0);
        unload_unused(&mut cache);
        let file_cache = &cache.file_map["smoke.vdb"];
        assert!(file_cache
            .grids
            .iter()
            .all(|g| g.grid_by_simplify_level.is_empty()));
    }
}
