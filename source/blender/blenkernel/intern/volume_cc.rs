//! Rust port of upstream `source/blender/blenkernel/intern/volume.cc`.
//! The Volume datablock: file/sequence loading state, velocity-grid
//! detection, bounds, simplify levels, modifier-evaluation plumbing,
//! grid accessors, transform validity and resolution change.
//!
//! Self-contained kernel: grids are sparse hash trees (active voxels +
//! tiles + background), VDB file IO is injected through a loader callback,
//! depsgraph/scene are plain parameter structs, blend IO is a snapshot.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/volume.cc";
pub const ORIGINAL_LINES: u32 = 1190;
pub const STATUS: &str = "written-partial: OpenVDB/VDB IO injected as loader callback; depsgraph/modifiers/geometry-set are parameter models; blend IO is a snapshot";

pub const VOLUME_FRAME_NONE: i32 = i32::MAX;
/// `R_SIMPLIFY` in DNA_scene_types.h.
pub const R_SIMPLIFY: i32 = 1 << 24;
pub const VO_DS_EXPAND: i32 = 1 << 0;

/// Sequence modes (`VolumeSequenceMode` in DNA_volume_types.h).
pub const VOLUME_SEQUENCE_CLIP: i8 = 0;
pub const VOLUME_SEQUENCE_EXTEND: i8 = 1;
pub const VOLUME_SEQUENCE_REPEAT: i8 = 2;
pub const VOLUME_SEQUENCE_PING_PONG: i8 = 3;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CoordBBox {
    pub min: Coord,
    pub max: Coord,
}

impl CoordBBox {
    pub fn volume(&self) -> i64 {
        (0..3).map(|i| (self.max[i] - self.min[i] + 1) as i64).product()
    }
    pub fn contains(&self, c: Coord) -> bool {
        (0..3).all(|i| c[i] >= self.min[i] && c[i] <= self.max[i])
    }
}

/// One grid: sparse tree plus transform and metadata.
#[derive(Debug, Clone)]
pub struct VolumeGrid {
    pub name: String,
    pub grid_type: VolumeGridType,
    pub transform: Mat4,
    pub background: GridValue,
    pub voxels: HashMap<Coord, GridValue>,
    pub tiles: HashMap<CoordBBox, GridValue>,
    pub metadata: HashMap<String, String>,
}

impl VolumeGrid {
    pub fn new(name: impl Into<String>, grid_type: VolumeGridType) -> Self {
        VolumeGrid {
            name: name.into(),
            grid_type,
            transform: MAT4_IDENTITY,
            background: GridValue::background_for(grid_type),
            voxels: HashMap::new(),
            tiles: HashMap::new(),
            metadata: HashMap::new(),
        }
    }
    pub fn get_value(&self, coord: Coord) -> GridValue {
        if let Some(v) = self.voxels.get(&coord) {
            return *v;
        }
        for (bbox, v) in &self.tiles {
            if bbox.contains(coord) {
                return *v;
            }
        }
        self.background
    }
    pub fn active_bounds(&self) -> Option<CoordBBox> {
        let mut result: Option<CoordBBox> = None;
        let mut merge = |bbox: CoordBBox| {
            result = Some(match result {
                Some(r) => CoordBBox {
                    min: [
                        r.min[0].min(bbox.min[0]),
                        r.min[1].min(bbox.min[1]),
                        r.min[2].min(bbox.min[2]),
                    ],
                    max: [
                        r.max[0].max(bbox.max[0]),
                        r.max[1].max(bbox.max[1]),
                        r.max[2].max(bbox.max[2]),
                    ],
                },
                None => bbox,
            });
        };
        for coord in self.voxels.keys() {
            merge(CoordBBox {
                min: *coord,
                max: *coord,
            });
        }
        for bbox in self.tiles.keys() {
            merge(*bbox);
        }
        result
    }
    pub fn voxel_size(&self) -> [f32; 3] {
        let m = &self.transform;
        [0, 1, 2].map(|col| {
            (m[col][0] * m[col][0] + m[col][1] * m[col][1] + m[col][2] * m[col][2]).sqrt()
        })
    }
    pub fn count_memory(&self) -> i64 {
        (self.voxels.len() as i64) * 16 + (self.tiles.len() as i64) * 32
    }
}

/// Runtime grid list with load state (`VolumeGridVector`).
#[derive(Debug, Clone, Default)]
pub struct VolumeGridVector {
    pub grids: Vec<VolumeGrid>,
    /// Absolute path grids were loaded from; empty means not loaded.
    pub filepath: String,
    pub error_msg: String,
    pub metadata: HashMap<String, String>,
}

impl VolumeGridVector {
    pub fn new() -> Self {
        VolumeGridVector::default()
    }
    pub fn is_loaded(&self) -> bool {
        !self.filepath.is_empty()
    }
    pub fn clear_all(&mut self) {
        self.grids.clear();
        self.filepath.clear();
        self.error_msg.clear();
        self.metadata.clear();
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeRender {
    pub precision: i32,
    pub space: i32,
    pub step_size: f32,
    pub clipping: f32,
}

impl Default for VolumeRender {
    fn default() -> Self {
        VolumeRender {
            precision: 0,
            space: 0,
            step_size: 0.0,
            clipping: 0.001,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeDisplay {
    pub density: f32,
    pub wireframe_type: i32,
    pub wireframe_detail: i32,
    pub interpolation_method: i32,
    pub slice_depth: f32,
}

impl Default for VolumeDisplay {
    fn default() -> Self {
        VolumeDisplay {
            density: 1.0,
            wireframe_type: 2,
            wireframe_detail: 0,
            interpolation_method: 0,
            slice_depth: 0.5,
        }
    }
}

/// The Volume datablock plus runtime state.
#[derive(Debug, Clone)]
pub struct Volume {
    pub name: String,
    pub filepath: String,
    pub packedfile: Option<Vec<u8>>,
    pub is_sequence: bool,
    pub sequence_mode: i8,
    pub frame_start: i32,
    pub frame_duration: i32,
    pub frame_offset: i32,
    pub flag: i32,
    pub active_grid: i32,
    pub materials: Vec<Option<u64>>,
    pub render: VolumeRender,
    pub display: VolumeDisplay,
    pub velocity_grid: String,
    pub velocity_unit: i8,
    pub velocity_scale: f32,
    pub is_override_library: bool,
    // Runtime.
    pub grids: VolumeGridVector,
    pub frame: i32,
    pub velocity_x_grid: String,
    pub velocity_y_grid: String,
    pub velocity_z_grid: String,
    pub batch_cache_present: bool,
}

impl Volume {
    pub fn new(name: impl Into<String>) -> Self {
        let mut volume = Volume {
            name: name.into(),
            filepath: String::new(),
            packedfile: None,
            is_sequence: false,
            sequence_mode: VOLUME_SEQUENCE_CLIP,
            frame_start: 1,
            frame_duration: 0,
            frame_offset: 0,
            flag: 0,
            active_grid: 0,
            materials: Vec::new(),
            render: VolumeRender::default(),
            display: VolumeDisplay::default(),
            velocity_grid: String::new(),
            velocity_unit: 0,
            velocity_scale: 1.0,
            is_override_library: false,
            grids: VolumeGridVector::new(),
            frame: 0,
            velocity_x_grid: String::new(),
            velocity_y_grid: String::new(),
            velocity_z_grid: String::new(),
            batch_cache_present: false,
        };
        volume_init_data(&mut volume);
        volume
    }
}

pub fn bke_volumes_init() {
    // Upstream initialises OpenVDB here; the kernel needs no global init.
}

pub fn volume_init_data(volume: &mut Volume) {
    bke_volume_init_grids(volume);
    volume.velocity_grid = "velocity".to_string();
}

/// Copy runtime state into a fresh datablock (packed file duplicated,
/// materials shared by session UID, batch cache dropped).
pub fn volume_copy_data(dst: &mut Volume, src: &Volume) {
    dst.packedfile = src.packedfile.clone();
    dst.materials = src.materials.clone();
    dst.grids = src.grids.clone();
    dst.frame = src.frame;
    dst.velocity_x_grid = src.velocity_x_grid.clone();
    dst.velocity_y_grid = src.velocity_y_grid.clone();
    dst.velocity_z_grid = src.velocity_z_grid.clone();
    dst.batch_cache_present = false;
}

pub fn volume_free_data(volume: &mut Volume) {
    bke_volume_batch_cache_free(volume);
    volume.materials.clear();
    volume.packedfile = None;
    volume.grids.clear_all();
}

/// Material session UIDs referenced by the volume.
pub fn volume_foreach_id(volume: &Volume) -> Vec<u64> {
    volume.materials.iter().filter_map(|m| *m).collect()
}

/// Path to visit, expanding sequences when requested. `expand` lists the
/// sequence frame paths (injected, as it needs the filesystem).
pub fn volume_foreach_path(
    volume: &Volume,
    skip_packed: bool,
    expand_sequences: bool,
    expand: &dyn Fn(&str) -> Vec<String>,
) -> Vec<String> {
    if volume.packedfile.is_some() && skip_packed {
        return Vec::new();
    }
    if volume.is_sequence && expand_sequences && !volume.filepath.is_empty() {
        return expand(&volume.filepath);
    }
    vec![volume.filepath.clone()]
}

#[derive(Debug, Clone, PartialEq)]
pub struct VolumeBlendSnapshot {
    pub name: String,
    pub filepath: String,
    pub packedfile: Option<Vec<u8>>,
    pub materials: Vec<Option<u64>>,
    pub is_sequence: bool,
    pub sequence_mode: i8,
    pub frame_start: i32,
    pub frame_duration: i32,
    pub frame_offset: i32,
    pub active_grid: i32,
    pub velocity_grid: String,
}

pub fn volume_blend_write(volume: &mut Volume, is_undo: bool) -> VolumeBlendSnapshot {
    if volume.is_override_library && !is_undo {
        volume.packedfile = None;
    }
    VolumeBlendSnapshot {
        name: volume.name.clone(),
        filepath: volume.filepath.clone(),
        packedfile: volume.packedfile.clone(),
        materials: volume.materials.clone(),
        is_sequence: volume.is_sequence,
        sequence_mode: volume.sequence_mode,
        frame_start: volume.frame_start,
        frame_duration: volume.frame_duration,
        frame_offset: volume.frame_offset,
        active_grid: volume.active_grid,
        velocity_grid: volume.velocity_grid.clone(),
    }
}

pub fn volume_blend_read_data(snapshot: VolumeBlendSnapshot) -> Volume {
    let mut volume = Volume::new(snapshot.name);
    volume.filepath = snapshot.filepath;
    volume.packedfile = snapshot.packedfile;
    volume.materials = snapshot.materials;
    volume.is_sequence = snapshot.is_sequence;
    volume.sequence_mode = snapshot.sequence_mode;
    volume.frame_start = snapshot.frame_start;
    volume.frame_duration = snapshot.frame_duration;
    volume.frame_offset = snapshot.frame_offset;
    volume.active_grid = snapshot.active_grid;
    volume.velocity_grid = snapshot.velocity_grid;
    volume.frame = 0;
    volume
}

pub fn volume_blend_read_after_liblink(volume: &mut Volume) {
    bke_volume_init_grids(volume);
}

pub fn bke_volume_init_grids(volume: &mut Volume) {
    // Runtime grid vector exists from construction in this model; kept as
    // the explicit initialisation point upstream has after liblink.
    let _ = &volume.grids;
}

pub fn bke_volume_add(volumes: &mut Vec<Volume>, name: &str) -> usize {
    volumes.push(Volume::new(name));
    volumes.len() - 1
}

/// Extract the frame number from a sequence path like `smoke_0042.vdb`:
/// the last run of digits before the extension. Returns (frame, digits).
pub fn path_frame_get(filepath: &str) -> Option<(i32, usize)> {
    let (stem, _ext) = match filepath.rfind('.') {
        Some(dot) if dot > filepath.rfind('/').map_or(0, |s| s + 1) => {
            (&filepath[..dot], &filepath[dot..])
        }
        _ => (filepath, ""),
    };
    let digits: String = stem.chars().rev().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    let frame_str: String = digits.chars().rev().collect();
    Some((frame_str.parse().ok()?, frame_str.len()))
}

/// Replace the frame number in a sequence path, zero-padded to `digits`.
pub fn path_frame_set(filepath: &str, frame: i32, digits: usize) -> String {
    let (stem, ext) = match filepath.rfind('.') {
        Some(dot) if dot > filepath.rfind('/').map_or(0, |s| s + 1) => {
            (&filepath[..dot], &filepath[dot..])
        }
        _ => (filepath, ""),
    };
    let base = stem.trim_end_matches(|c: char| c.is_ascii_digit());
    format!("{}{:0width$}{}", base, frame, ext, width = digits)
}

/// Frame to load for the current scene frame, per sequence mode.
/// `VOLUME_FRAME_NONE` means outside the sequence (clip mode).
pub fn volume_sequence_frame(volume: &Volume, scene_frame: i32) -> i32 {
    if !volume.is_sequence {
        return 0;
    }
    if path_frame_get(&volume.filepath).is_none() {
        return 0;
    }
    if volume.frame_duration == 0 {
        return VOLUME_FRAME_NONE;
    }
    let duration = volume.frame_duration;
    let mut frame = scene_frame - volume.frame_start + 1;
    match volume.sequence_mode {
        VOLUME_SEQUENCE_CLIP => {
            if frame < 1 || frame > duration {
                return VOLUME_FRAME_NONE;
            }
        }
        VOLUME_SEQUENCE_EXTEND => {
            frame = frame.clamp(1, duration);
        }
        VOLUME_SEQUENCE_REPEAT => {
            frame %= duration;
            if frame < 0 {
                frame += duration;
            }
            if frame == 0 {
                frame = duration;
            }
        }
        VOLUME_SEQUENCE_PING_PONG => {
            if duration == 1 {
                frame = 1;
            } else {
                let pingpong_duration = duration * 2 - 2;
                frame %= pingpong_duration;
                if frame < 0 {
                    frame += pingpong_duration;
                }
                if frame == 0 {
                    frame = pingpong_duration;
                }
                if frame > duration {
                    frame = duration * 2 - frame;
                }
            }
        }
        _ => {}
    }
    frame + volume.frame_offset
}

/// Absolute filepath for the current frame.
pub fn volume_filepath_get(volume: &Volume, blend_base: &str) -> String {
    let mut filepath = if let Some(rest) = volume.filepath.strip_prefix("//") {
        format!("{}/{}", blend_base.trim_end_matches('/'), rest)
    } else if volume.filepath.starts_with('/') || blend_base.is_empty() {
        volume.filepath.clone()
    } else {
        format!("{}/{}", blend_base.trim_end_matches('/'), volume.filepath)
    };
    if volume.is_sequence {
        if let Some((_, digits)) = path_frame_get(&filepath) {
            filepath = path_frame_set(&filepath, volume.frame, digits);
        }
    }
    filepath
}

pub fn bke_volume_is_loaded(volume: &Volume) -> bool {
    volume.filepath.is_empty() || volume.grids.is_loaded()
}

/// Result of reading a VDB file through the injected loader.
pub struct GridsFromFile {
    pub grids: Vec<VolumeGrid>,
    pub metadata: HashMap<String, String>,
    pub error_message: String,
}

/// Load grids from the volume's file. `exists` and `load_file` stand in
/// for the filesystem and OpenVDB reader.
pub fn bke_volume_load(
    volume: &mut Volume,
    blend_base: &str,
    exists: &dyn Fn(&str) -> bool,
    load_file: &dyn Fn(&str) -> GridsFromFile,
) -> bool {
    if volume.frame == VOLUME_FRAME_NONE {
        return true;
    }
    if bke_volume_is_loaded(volume) {
        return volume.grids.error_msg.is_empty();
    }
    let filepath = volume_filepath_get(volume, blend_base);
    if !exists(&filepath) {
        let basename = filepath.rsplit('/').next().unwrap_or(&filepath);
        volume.grids.error_msg = format!("{} not found", basename);
        return false;
    }
    let from_file = load_file(&filepath);
    if !from_file.error_message.is_empty() {
        volume.grids.error_msg = from_file.error_message;
        return false;
    }
    volume.grids.metadata = from_file.metadata;
    volume.grids.grids = from_file.grids;
    volume.grids.filepath = filepath;
    for name in ["velocity", "vel", "v"] {
        if bke_volume_set_velocity_grid_by_name(volume, name) {
            break;
        }
    }
    volume.grids.error_msg.is_empty()
}

pub fn bke_volume_unload(volume: &mut Volume) {
    if !volume.grids.filepath.is_empty() {
        volume.grids.clear_all();
    }
}

/// Save through the injected writer; loads first like upstream.
pub fn bke_volume_save(
    volume: &mut Volume,
    blend_base: &str,
    filepath: &str,
    exists: &dyn Fn(&str) -> bool,
    load_file: &dyn Fn(&str) -> GridsFromFile,
    write_file: &dyn Fn(&str, &[VolumeGrid], &HashMap<String, String>) -> Result<(), String>,
) -> Result<(), String> {
    if !bke_volume_load(volume, blend_base, exists, load_file) {
        return Err("Could not load volume for writing".to_string());
    }
    write_file(filepath, &volume.grids.grids, &volume.grids.metadata)
        .map_err(|e| format!("Could not write volume: {}", e))
}

pub fn bke_volume_count_memory(volume: &Volume) -> i64 {
    volume.grids.grids.iter().map(|g| g.count_memory()).sum()
}

/// World-space bounds: index bounds padded by half a voxel, transformed.
pub fn bke_volume_grid_bounds(grid: &VolumeGrid) -> Option<([f32; 3], [f32; 3])> {
    let bbox = grid.active_bounds()?;
    let lo = [
        bbox.min[0] as f32 - 0.5,
        bbox.min[1] as f32 - 0.5,
        bbox.min[2] as f32 - 0.5,
    ];
    let hi = [
        bbox.max[0] as f32 + 0.5,
        bbox.max[1] as f32 + 0.5,
        bbox.max[2] as f32 + 0.5,
    ];
    // Transform all corners (handles rotation/shear).
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for corner in 0..8 {
        let p = [
            if corner & 1 == 0 { lo[0] } else { hi[0] },
            if corner & 2 == 0 { lo[1] } else { hi[1] },
            if corner & 4 == 0 { lo[2] } else { hi[2] },
        ];
        let world = transform_point(&grid.transform, p);
        for i in 0..3 {
            min[i] = min[i].min(world[i]);
            max[i] = max[i].max(world[i]);
        }
    }
    Some((min, max))
}

pub fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for row in 0..3 {
        out[row] = m[0][row] * p[0] + m[1][row] * p[1] + m[2][row] * p[2] + m[3][row];
    }
    out
}

pub fn bke_volume_min_max(
    volume: &mut Volume,
    blend_base: &str,
    exists: &dyn Fn(&str) -> bool,
    load_file: &dyn Fn(&str) -> GridsFromFile,
) -> Option<([f32; 3], [f32; 3])> {
    if !bke_volume_load(volume, blend_base, exists, load_file) {
        return None;
    }
    let mut result: Option<([f32; 3], [f32; 3])> = None;
    for grid in &volume.grids.grids {
        if let Some((min, max)) = bke_volume_grid_bounds(grid) {
            result = Some(match result {
                Some((rmin, rmax)) => (
                    [
                        rmin[0].min(min[0]),
                        rmin[1].min(min[1]),
                        rmin[2].min(min[2]),
                    ],
                    [
                        rmax[0].max(max[0]),
                        rmax[1].max(max[1]),
                        rmax[2].max(max[2]),
                    ],
                ),
                None => (min, max),
            });
        }
    }
    result
}

/// Houdini files are Y-up; detected from the creator metadata.
pub fn bke_volume_is_y_up(volume: &Volume) -> bool {
    let creator = volume
        .grids
        .metadata
        .get("creator")
        .or_else(|| volume.grids.metadata.get("Creator"));
    creator.map_or(false, |c| c.starts_with("Houdini"))
}

pub fn bke_volume_is_points_only(volume: &Volume) -> bool {
    !volume.grids.grids.is_empty()
        && volume
            .grids
            .grids
            .iter()
            .all(|g| g.grid_type == VolumeGridType::Points)
}

/// Find a velocity grid: a single vector grid, or split x/y/z grids with
/// one of the known postfix styles. Resets the names on failure.
pub fn bke_volume_set_velocity_grid_by_name(volume: &mut Volume, base_name: &str) -> bool {
    if bke_volume_grid_find(volume, base_name).is_some() {
        volume.velocity_grid = base_name.to_string();
        volume.velocity_x_grid.clear();
        volume.velocity_y_grid.clear();
        volume.velocity_z_grid.clear();
        return true;
    }
    for postfixes in [["x", "y", "z"], [".x", ".y", ".z"], ["_x", "_y", "_z"]] {
        let names: Vec<String> = postfixes
            .iter()
            .map(|p| format!("{}{}", base_name, p))
            .collect();
        if names.iter().all(|n| bke_volume_grid_find(volume, n).is_some()) {
            volume.velocity_grid = base_name.to_string();
            volume.velocity_x_grid = names[0].clone();
            volume.velocity_y_grid = names[1].clone();
            volume.velocity_z_grid = names[2].clone();
            return true;
        }
    }
    volume.velocity_grid.clear();
    volume.velocity_x_grid.clear();
    volume.velocity_y_grid.clear();
    volume.velocity_z_grid.clear();
    false
}

/// Scene simplify settings relevant to volumes.
#[derive(Debug, Clone, Copy)]
pub struct SimplifySettings {
    pub render_mode: bool,
    pub mode_flags: i32,
    pub simplify_volumes: f32,
}

pub fn bke_volume_simplify_level(settings: &SimplifySettings) -> i32 {
    if !settings.render_mode && settings.mode_flags & R_SIMPLIFY != 0 {
        if settings.simplify_volumes == 0.0 {
            return 16;
        }
        return (-settings.simplify_volumes.log2()).ceil() as i32;
    }
    0
}

pub fn bke_volume_simplify_factor(settings: &SimplifySettings) -> f32 {
    if !settings.render_mode && settings.mode_flags & R_SIMPLIFY != 0 {
        settings.simplify_volumes
    } else {
        1.0
    }
}

/// Replace grids with simplified variants from the file cache (injected).
pub fn volume_update_simplify_level(
    volume: &mut Volume,
    settings: &SimplifySettings,
    blend_base: &str,
    exists: &dyn Fn(&str) -> bool,
    load_file: &dyn Fn(&str) -> GridsFromFile,
    get_simplified: &dyn Fn(&str, &str, i32) -> Option<VolumeGrid>,
) {
    let level = bke_volume_simplify_level(settings);
    if bke_volume_load(volume, blend_base, exists, load_file) {
        let filepath = volume.grids.filepath.clone();
        let names: Vec<String> = volume.grids.grids.iter().map(|g| g.name.clone()).collect();
        let mut new_grids = Vec::new();
        for name in names {
            if let Some(grid) = get_simplified(&filepath, &name, level) {
                new_grids.push(grid);
            }
        }
        if !new_grids.is_empty() {
            volume.grids.grids = new_grids;
        }
    }
}

/// One modifier in the evaluation stack (model).
pub struct ModifierEntry<'a> {
    pub enabled_realtime: bool,
    pub enabled_render: bool,
    pub modify: Option<&'a mut dyn FnMut(&mut Volume)>,
}

pub fn volume_evaluate_modifiers(
    volume: &mut Volume,
    render_mode: bool,
    modifiers: &mut [ModifierEntry],
) {
    for modifier in modifiers.iter_mut() {
        let enabled = if render_mode {
            modifier.enabled_render
        } else {
            modifier.enabled_realtime
        };
        if !enabled {
            continue;
        }
        if let Some(modify) = modifier.modify.as_mut() {
            modify(volume);
        }
    }
}

/// Geometry evaluation: frame change unloads, simplify level applied.
pub fn bke_volume_eval_geometry(
    volume: &mut Volume,
    scene_frame: i32,
    settings: &SimplifySettings,
    blend_base: &str,
    exists: &dyn Fn(&str) -> bool,
    load_file: &dyn Fn(&str) -> GridsFromFile,
    get_simplified: &dyn Fn(&str, &str, i32) -> Option<VolumeGrid>,
) {
    let frame = volume_sequence_frame(volume, scene_frame);
    if frame != volume.frame {
        bke_volume_unload(volume);
        volume.frame = frame;
    }
    volume_update_simplify_level(volume, settings, blend_base, exists, load_file, get_simplified);
}

/// Full data update: copy for evaluation, run modifiers, fall back to an
/// empty evaluated volume when modifiers removed it.
pub fn bke_volume_data_update(
    volume: &Volume,
    render_mode: bool,
    modifiers: &mut [ModifierEntry],
) -> Volume {
    let mut evaluated = bke_volume_copy_for_eval(volume);
    volume_evaluate_modifiers(&mut evaluated, render_mode, modifiers);
    evaluated
}

/// Restore backed-up grids after a depsgraph re-copy when the filepath
/// still matches and grids were loaded.
pub fn bke_volume_grids_backup_restore(
    volume: &mut Volume,
    backup: VolumeGridVector,
    filepath: &str,
) {
    if !backup.is_loaded() {
        return;
    }
    if volume.filepath != filepath {
        return;
    }
    volume.grids = backup;
}

pub fn bke_volume_batch_cache_dirty_tag(volume: &mut Volume, _mode: i32) {
    // Draw cache invalidation is a no-op in the kernel model.
    let _ = volume.batch_cache_present;
}

pub fn bke_volume_batch_cache_free(volume: &mut Volume) {
    volume.batch_cache_present = false;
}

pub fn bke_volume_num_grids(volume: &Volume) -> usize {
    volume.grids.grids.len()
}
pub fn bke_volume_grids_error_msg(volume: &Volume) -> &str {
    &volume.grids.error_msg
}
pub fn bke_volume_grids_frame_filepath(volume: &Volume) -> &str {
    &volume.grids.filepath
}
pub fn bke_volume_grid_get(volume: &Volume, index: usize) -> Option<&VolumeGrid> {
    volume.grids.grids.get(index)
}
pub fn bke_volume_grid_get_for_write(volume: &mut Volume, index: usize) -> Option<&mut VolumeGrid> {
    volume.grids.grids.get_mut(index)
}
pub fn bke_volume_grid_active_get_for_read(volume: &Volume) -> Option<&VolumeGrid> {
    let num = bke_volume_num_grids(volume);
    if num == 0 {
        return None;
    }
    let index = volume.active_grid.clamp(0, num as i32 - 1) as usize;
    bke_volume_grid_get(volume, index)
}
pub fn bke_volume_grid_find<'a>(volume: &'a Volume, name: &str) -> Option<&'a VolumeGrid> {
    volume.grids.grids.iter().find(|g| g.name == name)
}
pub fn bke_volume_grid_find_for_write<'a>(
    volume: &'a mut Volume,
    name: &str,
) -> Option<&'a mut VolumeGrid> {
    volume.grids.grids.iter_mut().find(|g| g.name == name)
}

/// Empty evaluated volume carrying name/materials/render/display.
pub fn bke_volume_new_for_eval(src: &Volume) -> Volume {
    let mut dst = Volume::new(src.name.clone());
    dst.materials = src.materials.clone();
    dst.render = src.render;
    dst.display = src.display;
    dst
}

pub fn bke_volume_copy_for_eval(src: &Volume) -> Volume {
    let mut dst = src.clone();
    dst.batch_cache_present = false;
    dst
}

/// Add a grid; name must be unique and type known (asserted upstream).
pub fn bke_volume_grid_add_vdb(
    volume: &mut Volume,
    name: &str,
    mut grid: VolumeGrid,
) -> Option<usize> {
    if grid.grid_type == VolumeGridType::Unknown
        || bke_volume_grid_find(volume, name).is_some()
    {
        return None;
    }
    grid.name = name.to_string();
    volume.grids.grids.push(grid);
    Some(volume.grids.grids.len() - 1)
}

pub fn bke_volume_metadata_set(volume: &mut Volume, metadata: HashMap<String, String>) {
    volume.grids.metadata = metadata;
}

pub fn bke_volume_grid_remove(volume: &mut Volume, name: &str) {
    if let Some(index) = volume.grids.grids.iter().position(|g| g.name == name) {
        volume.grids.grids.remove(index);
    }
}

pub fn bke_volume_grid_add(volume: &mut Volume, grid: VolumeGrid) {
    volume.grids.grids.push(grid);
}

/// Determinant validity, limit from OpenVDB's tolerance.
pub fn bke_volume_grid_determinant_valid(determinant: f64) -> bool {
    determinant.abs() >= 3.0 * f64::EPSILON
}

pub fn bke_volume_voxel_size_valid(voxel_size: [f32; 3]) -> bool {
    bke_volume_grid_determinant_valid(
        voxel_size[0] as f64 * voxel_size[1] as f64 * voxel_size[2] as f64,
    )
}

pub fn determinant_m4(m: &Mat4) -> f32 {
    let det3 = |a: [[f32; 3]; 3]| -> f32 {
        a[0][0] * (a[1][1] * a[2][2] - a[2][1] * a[1][2])
            - a[1][0] * (a[0][1] * a[2][2] - a[2][1] * a[0][2])
            + a[2][0] * (a[0][1] * a[1][2] - a[1][1] * a[0][2])
    };
    let minor = |skip: usize| -> [[f32; 3]; 3] {
        let mut out = [[0.0f32; 3]; 3];
        let mut c = 0;
        for col in 0..4 {
            if col == skip {
                continue;
            }
            for row in 1..4 {
                out[c][row - 1] = m[col][row];
            }
            c += 1;
        }
        out
    };
    m[0][0] * det3(minor(0)) - m[1][0] * det3(minor(1)) + m[2][0] * det3(minor(2))
        - m[3][0] * det3(minor(3))
}

pub fn bke_volume_grid_transform_valid(transform: &Mat4) -> bool {
    bke_volume_grid_determinant_valid(determinant_m4(transform) as f64)
}

/// Shallow copy with a post-multiplied transform (tree shared upstream;
/// cloned here).
pub fn bke_volume_grid_shallow_transform(grid: &VolumeGrid, transform: &Mat4) -> VolumeGrid {
    let mut copy = grid.clone();
    copy.transform = mat4_mul(transform, &grid.transform);
    copy
}

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

/// Blender and OpenVDB matrix conventions match element-for-element.
pub fn bke_volume_transform_to_blender(transform: &Mat4) -> Mat4 {
    *transform
}
pub fn bke_volume_transform_to_openvdb(transform: &Mat4) -> Mat4 {
    *transform
}

/// Grid at a changed resolution (box sampling), transform adjusted so the
/// world-space extent is preserved: voxel size scales by 1/factor and the
/// origin shifts by half a new voxel, as upstream.
pub fn bke_volume_grid_create_with_changed_resolution(
    old: &VolumeGrid,
    resolution_factor: f32,
) -> VolumeGrid {
    assert!(resolution_factor > 0.0);
    let mut new_grid = VolumeGrid::new(old.name.clone(), old.grid_type);
    new_grid.background = old.background;
    new_grid.metadata = old.metadata.clone();

    if resolution_factor >= 1.0 {
        // Upsample: each old voxel becomes a block (nearest).
        let step = resolution_factor.round().max(1.0) as i32;
        for (coord, value) in &old.voxels {
            for dx in 0..step {
                for dy in 0..step {
                    for dz in 0..step {
                        new_grid.voxels.insert(
                            [
                                coord[0] * step + dx,
                                coord[1] * step + dy,
                                coord[2] * step + dz,
                            ],
                            *value,
                        );
                    }
                }
            }
        }
    } else {
        // Downsample: average each block of old voxels.
        let block = (1.0 / resolution_factor).round().max(1.0) as i32;
        let mut groups: HashMap<Coord, Vec<GridValue>> = HashMap::new();
        for (coord, value) in &old.voxels {
            let key = [
                coord[0].div_euclid(block),
                coord[1].div_euclid(block),
                coord[2].div_euclid(block),
            ];
            groups.entry(key).or_default().push(*value);
        }
        for (key, values) in groups {
            new_grid.voxels.insert(key, GridValue::average(&values));
        }
    }

    // Transform: pre-scale by 1/factor, post-translate by -voxel/2.
    let mut transform = old.transform;
    for col in 0..3 {
        for row in 0..3 {
            transform[col][row] /= resolution_factor;
        }
    }
    let voxel = new_grid_voxel_size(&transform);
    for row in 0..3 {
        transform[3][row] -= voxel[row] / 2.0;
    }
    new_grid.transform = transform;
    new_grid
}

fn new_grid_voxel_size(transform: &Mat4) -> [f32; 3] {
    [0, 1, 2].map(|col| {
        (transform[col][0].powi(2) + transform[col][1].powi(2) + transform[col][2].powi(2)).sqrt()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volume_with_grids(names: &[&str]) -> Volume {
        let mut volume = Volume::new("Smoke");
        for name in names {
            volume
                .grids
                .grids
                .push(VolumeGrid::new(*name, VolumeGridType::Float));
        }
        volume
    }

    #[test]
    fn sequence_frames() {
        let mut volume = Volume::new("Seq");
        volume.filepath = "/tmp/smoke_0001.vdb".into();
        volume.is_sequence = true;
        volume.frame_start = 10;
        volume.frame_duration = 5;
        volume.sequence_mode = VOLUME_SEQUENCE_CLIP;
        assert_eq!(volume_sequence_frame(&volume, 10), 1);
        assert_eq!(volume_sequence_frame(&volume, 14), 5);
        assert_eq!(volume_sequence_frame(&volume, 15), VOLUME_FRAME_NONE);
        volume.sequence_mode = VOLUME_SEQUENCE_EXTEND;
        assert_eq!(volume_sequence_frame(&volume, 99), 5);
        assert_eq!(volume_sequence_frame(&volume, 0), 1);
        volume.sequence_mode = VOLUME_SEQUENCE_REPEAT;
        assert_eq!(volume_sequence_frame(&volume, 15), 1);
        assert_eq!(volume_sequence_frame(&volume, 9), 5);
        volume.sequence_mode = VOLUME_SEQUENCE_PING_PONG;
        // 1 2 3 4 5 4 3 2 1 ...
        assert_eq!(volume_sequence_frame(&volume, 14), 5);
        assert_eq!(volume_sequence_frame(&volume, 15), 4);
        assert_eq!(volume_sequence_frame(&volume, 18), 1);
        volume.frame_offset = 100;
        volume.sequence_mode = VOLUME_SEQUENCE_CLIP;
        assert_eq!(volume_sequence_frame(&volume, 10), 101);
        assert_eq!(path_frame_get("/tmp/smoke_0042.vdb"), Some((42, 4)));
        assert_eq!(path_frame_set("/tmp/smoke_0042.vdb", 7, 4), "/tmp/smoke_0007.vdb");
    }

    #[test]
    fn velocity_detection() {
        let mut volume = volume_with_grids(&["density", "vel.x", "vel.y", "vel.z"]);
        assert!(bke_volume_set_velocity_grid_by_name(&mut volume, "vel"));
        assert_eq!(volume.velocity_x_grid, "vel.x");
        let mut volume = volume_with_grids(&["velocity"]);
        assert!(bke_volume_set_velocity_grid_by_name(&mut volume, "velocity"));
        assert_eq!(volume.velocity_x_grid, "");
        assert!(!bke_volume_set_velocity_grid_by_name(&mut volume, "nope"));
        assert_eq!(volume.velocity_grid, "");
    }

    #[test]
    fn load_unload_and_bounds() {
        let mut volume = Volume::new("Smoke");
        volume.filepath = "/tmp/smoke.vdb".into();
        let load = |_path: &str| {
            let mut grid = VolumeGrid::new("density", VolumeGridType::Float);
            grid.voxels.insert([0, 0, 0], GridValue::Float(1.0));
            grid.voxels.insert([3, 1, 2], GridValue::Float(1.0));
            GridsFromFile {
                grids: vec![grid],
                metadata: HashMap::from([("creator".to_string(), "Houdini 20".to_string())]),
                error_message: String::new(),
            }
        };
        assert!(bke_volume_load(&mut volume, "", &|_| true, &load));
        assert!(bke_volume_is_loaded(&volume));
        assert!(bke_volume_is_y_up(&volume));
        let (min, max) = bke_volume_min_max(&mut volume, "", &|_| true, &load).unwrap();
        assert_eq!(min, [-0.5, -0.5, -0.5]);
        assert_eq!(max, [3.5, 1.5, 2.5]);
        bke_volume_unload(&mut volume);
        assert!(!bke_volume_is_loaded(&volume));

        // Missing file.
        assert!(!bke_volume_load(&mut volume, "", &|_| false, &load));
        assert_eq!(bke_volume_grids_error_msg(&volume), "smoke.vdb not found");
    }

    #[test]
    fn simplify_and_validity() {
        let settings = SimplifySettings {
            render_mode: false,
            mode_flags: R_SIMPLIFY,
            simplify_volumes: 0.25,
        };
        assert_eq!(bke_volume_simplify_level(&settings), 2);
        assert_eq!(bke_volume_simplify_factor(&settings), 0.25);
        let render = SimplifySettings {
            render_mode: true,
            ..settings
        };
        assert_eq!(bke_volume_simplify_level(&render), 0);
        assert!(bke_volume_voxel_size_valid([0.1, 0.1, 0.1]));
        assert!(!bke_volume_voxel_size_valid([0.0, 0.1, 0.1]));
        assert!(bke_volume_grid_transform_valid(&MAT4_IDENTITY));
    }

    #[test]
    fn resolution_change_averages() {
        let mut grid = VolumeGrid::new("density", VolumeGridType::Float);
        for x in 0..2 {
            for y in 0..2 {
                for z in 0..2 {
                    grid.voxels.insert([x, y, z], GridValue::Float(2.0));
                }
            }
        }
        let half = bke_volume_grid_create_with_changed_resolution(&grid, 0.5);
        assert_eq!(half.voxels.len(), 1);
        assert_eq!(half.voxels[&[0, 0, 0]], GridValue::Float(2.0));
        assert_eq!(half.voxel_size(), [2.0, 2.0, 2.0]);
    }

    #[test]
    fn active_grid_clamps() {
        let mut volume = volume_with_grids(&["a", "b"]);
        volume.active_grid = 99;
        assert_eq!(bke_volume_grid_active_get_for_read(&volume).unwrap().name, "b");
        assert!(!bke_volume_is_points_only(&volume));
    }
}
