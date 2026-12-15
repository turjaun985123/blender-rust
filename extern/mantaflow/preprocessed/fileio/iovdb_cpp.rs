//! OpenVDB file IO (`fileio/iovdb.cpp`): conversion between dense
//! MantaFlow grids/particles and sparse VDB-style grids, grid options,
//! clipping, and object read/write dispatch. The sparse model and
//! conversion logic are ported; the OpenVDB library/file format is
//! named in STATUS.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/fileio/iovdb.cpp";
pub const ORIGINAL_LINES: u32 = 908;
pub const STATUS: &str =
    "written-partial: OpenVDB library tree/file format and custom \
     codecs unported; sparse conversion, options and dispatch ported";
use std::collections::BTreeMap;
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i { pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } } }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn scale(self, s: Real) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
}
pub const COMPRESSION_NONE: i32 = 0;
pub const COMPRESSION_ZIP: i32 = 1;
pub const COMPRESSION_BLOSC: i32 = 2;
pub const PRECISION_FULL: i32 = 0;
pub const PRECISION_HALF: i32 = 1;
/// Sparse grid model standing in for an OpenVDB grid: active voxels
/// only, plus background value and metadata (upstream setGridOptions).
#[derive(Clone, Debug, PartialEq)]
pub struct SparseGrid<T> {
    pub name: String,
    pub background: T,
    pub voxels: BTreeMap<Vec3i, T>,
    pub voxel_size: f32,
    pub grid_class: GridClass,
    pub compression: i32,
    pub precision: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridClass { Unknown, LevelSet, FogVolume, Staggered }
impl<T: Clone> SparseGrid<T> {
    pub fn new(name: &str, background: T) -> Self {
        Self { name: name.to_string(), background,
               voxels: BTreeMap::new(), voxel_size: 1.0,
               grid_class: GridClass::Unknown,
               compression: COMPRESSION_ZIP,
               precision: PRECISION_HALF }
    }
    pub fn set(&mut self, p: Vec3i, v: T) { self.voxels.insert(p, v); }
    pub fn get(&self, p: Vec3i) -> T {
        self.voxels.get(&p).cloned().unwrap_or_else(|| self.background.clone())
    }
    pub fn active_count(&self) -> usize { self.voxels.len() }
    /// Active bounding box, if any voxel is active.
    pub fn bbox(&self) -> Option<(Vec3i, Vec3i)> {
        let mut it = self.voxels.keys();
        let first = *it.next()?;
        let (mut lo, mut hi) = (first, first);
        for p in it {
            lo = Vec3i::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = Vec3i::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        Some((lo, hi))
    }
}
/// Upstream `setGridOptions`: name, voxel size from world scale,
/// compression and precision metadata.
pub fn set_grid_options<T: Clone>(grid: &mut SparseGrid<T>, name: &str,
                                  scale: f32, compression: i32,
                                  precision: i32) {
    grid.name = name.to_string();
    grid.voxel_size = if scale > 0.0 { 1.0 / scale } else { 1.0 };
    grid.compression = compression;
    grid.precision = precision;
}
/// Dense grid shape the conversion reads/writes (upstream `Grid<T>`).
#[derive(Clone, Debug)]
pub struct DenseGrid<T: Clone + Default> {
    pub size: Vec3i,
    pub data: Vec<T>,
}
impl<T: Clone + Default> DenseGrid<T> {
    pub fn new(size: Vec3i) -> Self {
        let n = (size.x.max(0) as usize) * (size.y.max(0) as usize)
            * (size.z.max(0) as usize);
        Self { size, data: vec![T::default(); n] }
    }
    pub fn lin_idx(&self, p: Vec3i) -> Option<usize> {
        let s = self.size;
        if p.x < 0 || p.y < 0 || p.z < 0 || p.x >= s.x || p.y >= s.y
            || p.z >= s.z { return None; }
        Some((p.z as usize * s.y as usize + p.y as usize)
            * s.x as usize + p.x as usize)
    }
    pub fn get(&self, p: Vec3i) -> Option<&T> {
        self.lin_idx(p).map(|i| &self.data[i])
    }
    pub fn set(&mut self, p: Vec3i, v: T) {
        if let Some(i) = self.lin_idx(p) { self.data[i] = v; }
    }
}
/// Upstream `exportVDB(Grid<T>*, clip, clipGrid)`: keep voxels whose
/// magnitude exceeds `clip` (and, when a clip grid is given, whose
/// clip value is inside the surface, clipGrid <= 0).
pub fn export_vdb_real(from: &DenseGrid<Real>, name: &str, clip: f32,
                       clip_grid: Option<&DenseGrid<Real>>)
    -> SparseGrid<Real>
{
    let mut out = SparseGrid::new(name, 0.0);
    let s = from.size;
    for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        let p = Vec3i::new(x, y, z);
        let v = from.get(p).copied().unwrap_or(0.0);
        if v.abs() <= clip { continue; }
        if let Some(cg) = clip_grid {
            if cg.get(p).copied().unwrap_or(1.0) > 0.0 { continue; }
        }
        out.set(p, v);
    }}}
    out
}
pub fn export_vdb_int(from: &DenseGrid<i32>, name: &str)
    -> SparseGrid<i32>
{
    let mut out = SparseGrid::new(name, 0);
    let s = from.size;
    for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        let p = Vec3i::new(x, y, z);
        let v = from.get(p).copied().unwrap_or(0);
        if v != 0 { out.set(p, v); }
    }}}
    out
}
pub fn export_vdb_vec3(from: &DenseGrid<Vec3>, name: &str, clip: f32)
    -> SparseGrid<Vec3>
{
    let mut out = SparseGrid::new(name, Vec3::default());
    let s = from.size;
    for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        let p = Vec3i::new(x, y, z);
        let v = from.get(p).copied().unwrap_or_default();
        let mag = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
        if mag > clip { out.set(p, v); }
    }}}
    out
}
/// Upstream `importVDB(GridType::Ptr, Grid<T>*)`: scatter active
/// voxels into the dense grid (out-of-range voxels dropped).
pub fn import_vdb_real(from: &SparseGrid<Real>, to: &mut DenseGrid<Real>) {
    for (p, v) in &from.voxels { to.set(*p, *v); }
}
pub fn import_vdb_int(from: &SparseGrid<i32>, to: &mut DenseGrid<i32>) {
    for (p, v) in &from.voxels { to.set(*p, *v); }
}
pub fn import_vdb_vec3(from: &SparseGrid<Vec3>, to: &mut DenseGrid<Vec3>) {
    for (p, v) in &from.voxels { to.set(*p, *v); }
}
/// Particle record + per-particle data channel (upstream
/// BasicParticleSystem / ParticleDataImpl<T> shapes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Particle { pub pos: Vec3, pub flag: i32 }
#[derive(Clone, Debug, Default)]
pub struct ParticleSystem {
    pub particles: Vec<Particle>,
    pub grid_size: Vec3i,
}
impl ParticleSystem {
    pub fn alive(&self, skip_deleted: bool) -> Vec<Particle> {
        self.particles.iter().copied()
            .filter(|p| !skip_deleted || p.flag >= 0).collect()
    }
}
/// Point-data grid model (upstream openvdb::points::PointDataGrid):
/// positions in voxel space plus named attribute channels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointDataGrid {
    pub name: String,
    pub positions: Vec<Vec3>,
    pub voxel_size: f32,
    pub attributes: BTreeMap<String, Vec<f32>>,
}
/// Upstream `exportVDB(BasicParticleSystem*, ...)`: positions scaled
/// into world/voxel space; deleted particles optionally skipped.
pub fn export_vdb_particles(from: &ParticleSystem, name: &str,
                            scale: f32, skip_deleted: bool)
    -> PointDataGrid
{
    let alive = from.alive(skip_deleted);
    PointDataGrid {
        name: name.to_string(),
        positions: alive.iter().map(|p| p.pos.scale(scale)).collect(),
        voxel_size: if scale > 0.0 { 1.0 / scale } else { 1.0 },
        attributes: BTreeMap::new(),
    }
}
/// Upstream `exportVDB(ParticleDataImpl<T>*, ...)`: attach a scalar
/// channel aligned with the (possibly filtered) particle list.
pub fn export_vdb_pdata(grid: &mut PointDataGrid, channel: &str,
                        values: &[f32]) {
    grid.attributes.insert(channel.to_string(), values.to_vec());
}
/// Upstream `importVDB(PointDataGrid::Ptr, BasicParticleSystem*, ...)`
/// and the per-particle `importVDB(value, pdata, index, voxelSize)`.
pub fn import_vdb_particles(from: &PointDataGrid, scale: f32)
    -> ParticleSystem
{
    let inv = if scale != 0.0 { 1.0 / scale } else { 1.0 };
    ParticleSystem {
        particles: from.positions.iter()
            .map(|p| Particle { pos: p.scale(inv), flag: 0 }).collect(),
        grid_size: Vec3i::default(),
    }
}
pub fn import_vdb_pdata_value(value: f32, voxel_size: f32) -> f32 {
    // Velocity-like channels are stored per-voxel upstream.
    value * voxel_size
}
/// Objects handed to write/readObjectsVDB (upstream `PbClass*` list).
#[derive(Clone, Debug, PartialEq)]
pub enum VdbObject {
    RealGrid { name: String, grid: SparseGrid<Real> },
    IntGrid { name: String, grid: SparseGrid<i32> },
    Vec3Grid { name: String, grid: SparseGrid<Vec3> },
    Points { name: String, grid: PointDataGrid },
}
impl VdbObject {
    pub fn name(&self) -> &str {
        match self {
            Self::RealGrid { name, .. } => name,
            Self::IntGrid { name, .. } => name,
            Self::Vec3Grid { name, .. } => name,
            Self::Points { name, .. } => name,
        }
    }
}
/// Upstream `writeObjectsVDB` options/defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WriteObjectsOptions {
    pub scale: f32,
    pub skip_deleted_parts: bool,
    pub compression: i32,
    pub precision: i32,
    pub clip: f32,
    pub meta: bool,
}
impl Default for WriteObjectsOptions {
    fn default() -> Self {
        Self { scale: 1.0, skip_deleted_parts: false,
               compression: COMPRESSION_ZIP,
               precision: PRECISION_HALF, clip: 1e-4, meta: false }
    }
}
/// In-memory object store standing in for the .vdb file (see STATUS):
/// write/read round-trip through named object lists.
#[derive(Clone, Debug, Default)]
pub struct VdbFile {
    pub grids: Vec<VdbObject>,
    pub metadata: BTreeMap<String, String>,
}
/// Upstream `writeObjectsVDB(filename, objects, ...)`.
pub fn write_objects_vdb(objects: &[VdbObject],
                         opts: &WriteObjectsOptions) -> VdbFile {
    let mut file = VdbFile { grids: objects.to_vec(),
                             metadata: BTreeMap::new() };
    if opts.meta {
        file.metadata.insert("creator".into(), "MantaFlow".into());
        file.metadata.insert("scale".into(), opts.scale.to_string());
    }
    file
}
/// Upstream `readObjectsVDB(filename, objects, scale)`: returns the
/// objects whose names were requested (empty request = all).
pub fn read_objects_vdb(file: &VdbFile, requested: &[&str],
                        _scale: f32) -> Vec<VdbObject> {
    if requested.is_empty() { return file.grids.clone(); }
    file.grids.iter()
        .filter(|g| requested.contains(&g.name()))
        .cloned().collect()
}
/// Upstream `clearAll`: drop buffered particle-data objects after a
/// read, keeping grids.
pub fn clear_all(objects: &mut Vec<VdbObject>) {
    objects.retain(|o| !matches!(o, VdbObject::Points { .. }));
}
/// Upstream `registerCustomCodecs`: codec names this build registers
/// (half-float precision is the custom piece upstream).
pub fn register_custom_codecs() -> Vec<&'static str> {
    vec!["half-float", "zip", "blosc"]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_import_real_with_clip() {
        let mut dense = DenseGrid::<Real>::new(Vec3i::new(3, 1, 1));
        dense.data = vec![0.0, 0.5, 2.0];
        let sparse = export_vdb_real(&dense, "density", 1e-4, None);
        assert_eq!(sparse.active_count(), 2);
        assert_eq!(sparse.bbox().unwrap(),
                   (Vec3i::new(1, 0, 0), Vec3i::new(2, 0, 0)));
        let mut clip_grid = DenseGrid::<Real>::new(Vec3i::new(3, 1, 1));
        clip_grid.data = vec![-1.0, 1.0, -1.0];
        let clipped = export_vdb_real(&dense, "density", 1e-4,
                                      Some(&clip_grid));
        assert_eq!(clipped.active_count(), 1);
        let mut back = DenseGrid::<Real>::new(Vec3i::new(3, 1, 1));
        import_vdb_real(&sparse, &mut back);
        assert_eq!(back.data, dense.data);
    }
    #[test]
    fn int_vec3_and_options() {
        let mut di = DenseGrid::<i32>::new(Vec3i::new(2, 1, 1));
        di.data = vec![0, 7];
        let si = export_vdb_int(&di, "flags");
        assert_eq!(si.active_count(), 1);
        let mut back_i = DenseGrid::<i32>::new(Vec3i::new(2, 1, 1));
        import_vdb_int(&si, &mut back_i);
        assert_eq!(back_i.data, di.data);
        let mut dv = DenseGrid::<Vec3>::new(Vec3i::new(2, 1, 1));
        dv.data = vec![Vec3::default(), Vec3::new(1.0, 0.0, 0.0)];
        let mut sv = export_vdb_vec3(&dv, "vel", 1e-4);
        set_grid_options(&mut sv, "velocity", 2.0,
                         COMPRESSION_BLOSC, PRECISION_FULL);
        assert_eq!(sv.name, "velocity");
        assert_eq!(sv.voxel_size, 0.5);
        let mut back_v = DenseGrid::<Vec3>::new(Vec3i::new(2, 1, 1));
        import_vdb_vec3(&sv, &mut back_v);
        assert_eq!(back_v.data, dv.data);
    }
    #[test]
    fn particles_and_file_round_trip() {
        let ps = ParticleSystem {
            particles: vec![
                Particle { pos: Vec3::new(1.0, 0.0, 0.0), flag: 0 },
                Particle { pos: Vec3::new(2.0, 0.0, 0.0), flag: -1 },
            ],
            grid_size: Vec3i::new(8, 8, 8),
        };
        let mut points = export_vdb_particles(&ps, "particles", 2.0, true);
        assert_eq!(points.positions.len(), 1);
        assert_eq!(points.positions[0].x, 2.0);
        export_vdb_pdata(&mut points, "v", &[0.25]);
        assert_eq!(points.attributes["v"], vec![0.25]);
        let back = import_vdb_particles(&points, 2.0);
        assert_eq!(back.particles[0].pos.x, 1.0);
        assert_eq!(import_vdb_pdata_value(2.0, 0.5), 1.0);
        let objs = vec![VdbObject::Points {
            name: "particles".into(), grid: points }];
        let opts = WriteObjectsOptions { meta: true,
                                         ..Default::default() };
        let file = write_objects_vdb(&objs, &opts);
        assert_eq!(file.metadata["creator"], "MantaFlow");
        assert_eq!(read_objects_vdb(&file, &["particles"], 1.0).len(), 1);
        assert_eq!(read_objects_vdb(&file, &["nope"], 1.0).len(), 0);
        let mut all = read_objects_vdb(&file, &[], 1.0);
        clear_all(&mut all);
        assert!(all.is_empty());
        assert!(register_custom_codecs().contains(&"half-float"));
    }
}
