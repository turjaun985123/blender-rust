// Point cache: per-frame simulation data in memory or on disk
// (`blendcache_<blend>/<name>_<frame>_<index>.bphys`), with interpolation
// between cached frames, clearing/resetting, baking bookkeeping and
// disk<->memory conversion.
//
// The cache core is generic over a callback trait (the upstream function
// pointer table): soft body, cloth and rigid body adapters are included,
// particle data is handled through the same point view. File blocks are
// written with the uncompressed block marker, which upstream readers
// accept; reading zstd-compressed blocks needs the zstd library and is
// reported as an error. Depsgraph baking, blend-file IO, smoke/dynamic
// paint stream formats and object/modifier traversal are external.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pointcache.cc";
pub const ORIGINAL_LINES: u32 = 3961;
pub const STATUS: &str = "written-partial: zstd block decompression, depsgraph bake loop, blend write/read, smoke and dynamic-paint stream formats, particle-system/cloth/softbody internal state and object/modifier/dupli traversal are external; cache core, file format, interpolation, clear/reset, info and disk/memory conversion are implemented";

pub const PTCACHE_CLEAR_ALL: i32 = 0;
pub const PTCACHE_CLEAR_FRAME: i32 = 1;
pub const PTCACHE_CLEAR_BEFORE: i32 = 2;
pub const PTCACHE_CLEAR_AFTER: i32 = 3;

pub const PTCACHE_RESET_DEPSGRAPH: i32 = 0;
pub const PTCACHE_RESET_BAKED: i32 = 1;
pub const PTCACHE_RESET_OUTDATED: i32 = 2;

pub const PTCACHE_EXT: &str = ".bphys";
pub const PTCACHE_PATH: &str = "blendcache_";

pub const PTCACHE_FILE_READ: i32 = 0;
pub const PTCACHE_FILE_WRITE: i32 = 1;
pub const PTCACHE_FILE_UPDATE: i32 = 2;

pub const PTCACHE_TYPE_SOFTBODY: i32 = 0;
pub const PTCACHE_TYPE_PARTICLES: i32 = 1;
pub const PTCACHE_TYPE_CLOTH: i32 = 2;
pub const PTCACHE_TYPE_SMOKE_DOMAIN: i32 = 3;
pub const PTCACHE_TYPE_SMOKE_HIGHRES: i32 = 4;
pub const PTCACHE_TYPE_DYNAMICPAINT: i32 = 5;
pub const PTCACHE_TYPE_RIGIDBODY: i32 = 6;

pub const PTCACHE_TYPEFLAG_COMPRESS: u32 = 1 << 16;
pub const PTCACHE_TYPEFLAG_EXTRADATA: u32 = 1 << 17;
pub const PTCACHE_TYPEFLAG_TYPEMASK: u32 = 0x0000_ffff;
pub const PTCACHE_TYPEFLAG_FLAGMASK: u32 = 0xffff_0000;

pub const PTCACHE_READ_EXACT: i32 = 1;
pub const PTCACHE_READ_INTERPOLATED: i32 = 2;
pub const PTCACHE_READ_OLD: i32 = 3;

/// Data type indices (`ePointCache_DataType`, DNA_pointcache_types.h).
pub mod data_type {
    pub const INDEX: usize = 0;
    pub const LOCATION: usize = 1;
    pub const VELOCITY: usize = 2;
    pub const ROTATION: usize = 3;
    pub const AVELOCITY: usize = 4; // cloth: XCONST
    pub const SIZE: usize = 5;
    pub const TIMES: usize = 6;
    pub const BOIDS: usize = 7;
    pub const TOT: usize = 8;
}

pub const BPHYS_EXTRA_FLUID_SPRINGS: i16 = 1;
pub const BPHYS_EXTRA_CLOTH_ACCELERATION: i16 = 2;

/// `ePointCache_Flag` bits.
pub mod cache_flag {
    pub const BAKED: i32 = 1 << 0;
    pub const OUTDATED: i32 = 1 << 1;
    pub const SIMULATION_VALID: i32 = 1 << 2;
    pub const BAKING: i32 = 1 << 3;
    pub const DISK_CACHE: i32 = 1 << 6;
    pub const FRAMES_SKIPPED: i32 = 1 << 8;
    pub const EXTERNAL: i32 = 1 << 9;
    pub const READ_INFO: i32 = 1 << 10;
    pub const IGNORE_LIBPATH: i32 = 1 << 11;
    pub const FAKE_SMOKE: i32 = 1 << 12;
    pub const IGNORE_CLEAR: i32 = 1 << 13;
    pub const FLAG_INFO_DIRTY: i32 = 1 << 14;
    pub const REDO_NEEDED: i32 = OUTDATED | FRAMES_SKIPPED;
    pub const FLAGS_COPY: i32 = DISK_CACHE | EXTERNAL | IGNORE_LIBPATH;
}

/// Compression markers written at the start of each data block.
pub mod compression {
    pub const NO: u8 = 0;
    pub const LZO_DEPRECATED: u8 = 1;
    pub const LZMA_DEPRECATED: u8 = 2;
    pub const ZSTD_FILTERED: u8 = 3;
    pub const ZSTD_FAST_DEPRECATED: u8 = 4;
    pub const ZSTD_SLOW_DEPRECATED: u8 = 8;
}

/// Byte size of one point's data for each data type. BoidData is
/// health + acceleration + state/mode shorts = 20 bytes.
const DATA_SIZES: [usize; data_type::TOT] = [4, 12, 12, 16, 12, 4, 12, 20];
/// Extra-data item sizes: ParticleSpring (float + 3 uints), cloth accel vec3.
const EXTRA_DATA_SIZES: [usize; 3] = [0, 16, 12];

pub fn ptcache_data_size(data_type_index: usize) -> usize {
    DATA_SIZES[data_type_index]
}

pub fn extra_data_size(extra_type: i16) -> usize {
    EXTRA_DATA_SIZES.get(extra_type as usize).copied().unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PtCacheExtra {
    pub extra_type: i16,
    pub totdata: u32,
    pub data: Vec<u8>,
}

/// One cached frame in memory: typed byte blocks per data type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PtCacheMem {
    pub frame: u32,
    pub totpoint: u32,
    pub data_types: u32,
    pub flag: u32,
    pub data: [Option<Vec<u8>>; data_type::TOT],
    pub extradata: Vec<PtCacheExtra>,
}

impl PtCacheMem {
    pub fn alloc(frame: u32, totpoint: u32, data_types: u32) -> Self {
        let mut data: [Option<Vec<u8>>; data_type::TOT] = Default::default();
        for (i, slot) in data.iter_mut().enumerate() {
            if data_types & (1 << i) != 0 {
                *slot = Some(vec![0u8; totpoint as usize * DATA_SIZES[i]]);
            }
        }
        Self {
            frame,
            totpoint,
            data_types,
            flag: 0,
            data,
            extradata: Vec::new(),
        }
    }

    pub fn add_extra_data(&mut self, extra_type: i16, count: u32, data: &[u8]) {
        let size = count as usize * extra_data_size(extra_type);
        let mut bytes = vec![0u8; size];
        bytes[..size.min(data.len())].copy_from_slice(&data[..size.min(data.len())]);
        self.extradata.push(PtCacheExtra {
            extra_type,
            totdata: count,
            data: bytes,
        });
    }

    pub fn byte_size(&self) -> usize {
        let mut total = 64; // struct overhead approximation
        for (i, slot) in self.data.iter().enumerate() {
            if self.data_types & (1 << i) != 0 {
                total += self.totpoint as usize * DATA_SIZES[i];
            }
        }
        for extra in &self.extradata {
            total += extra.totdata as usize * extra_data_size(extra.extra_type) + 32;
        }
        total
    }

    /// Stored point indices, when the index block is present.
    pub fn indices(&self) -> Option<Vec<u32>> {
        let block = self.data[data_type::INDEX].as_ref()?;
        Some(
            block
                .chunks_exact(4)
                .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
                .collect(),
        )
    }
}

/// Find the slot for point `index`: binary search over the stored indices
/// (with a contiguous fast path), or identity when there is no index block.
pub fn ptcache_mem_index_find(pm: &PtCacheMem, index: u32) -> Option<usize> {
    if pm.totpoint > 0 {
        if let Some(indices) = pm.indices() {
            let first = *indices.first()?;
            let last = *indices.last()?;
            if index < first || index > last {
                return None;
            }
            let guess = (index - first) as usize;
            if guess < indices.len() - 1 && indices[guess] == index {
                return Some(guess);
            }
            return indices.binary_search(&index).ok();
        }
    }
    if index < pm.totpoint {
        Some(index as usize)
    } else {
        None
    }
}

/// A view of one point's data blocks, the `void *cur[BPHYS_TOT_DATA]`
/// upstream passes to callbacks.
pub struct PointView<'a> {
    pub slots: [Option<&'a mut [u8]>; data_type::TOT],
}

impl<'a> PointView<'a> {
    pub fn has(&self, data_type_index: usize) -> bool {
        self.slots[data_type_index].is_some()
    }

    pub fn get_f32s(&self, data_type_index: usize, out: &mut [f32]) -> bool {
        match &self.slots[data_type_index] {
            Some(bytes) => {
                for (i, value) in out.iter_mut().enumerate() {
                    let start = i * 4;
                    if start + 4 <= bytes.len() {
                        *value =
                            f32::from_le_bytes(bytes[start..start + 4].try_into().unwrap());
                    }
                }
                true
            }
            None => false,
        }
    }

    pub fn get_vec3(&self, data_type_index: usize) -> Option<[f32; 3]> {
        let mut out = [0.0; 3];
        self.get_f32s(data_type_index, &mut out).then_some(out)
    }

    pub fn get_vec4(&self, data_type_index: usize) -> Option<[f32; 4]> {
        let mut out = [0.0; 4];
        self.get_f32s(data_type_index, &mut out).then_some(out)
    }

    pub fn set_f32s(&mut self, data_type_index: usize, values: &[f32]) {
        if let Some(bytes) = &mut self.slots[data_type_index] {
            for (i, value) in values.iter().enumerate() {
                let start = i * 4;
                if start + 4 <= bytes.len() {
                    bytes[start..start + 4].copy_from_slice(&value.to_le_bytes());
                }
            }
        }
    }

    pub fn set_index(&mut self, index: u32) {
        if let Some(bytes) = &mut self.slots[data_type::INDEX] {
            if bytes.len() >= 4 {
                bytes[..4].copy_from_slice(&index.to_le_bytes());
            }
        }
    }
}

fn point_view(pm: &mut PtCacheMem, slot: usize) -> PointView<'_> {
    let mut slots: [Option<&mut [u8]>; data_type::TOT] = Default::default();
    for (i, (slot_out, block)) in slots.iter_mut().zip(pm.data.iter_mut()).enumerate() {
        if pm.data_types & (1 << i) != 0 {
            if let Some(bytes) = block {
                let start = slot * DATA_SIZES[i];
                let end = start + DATA_SIZES[i];
                if end <= bytes.len() {
                    *slot_out = Some(&mut bytes[start..end]);
                }
            }
        }
    }
    PointView { slots }
}

/// Seek a point view by point index (through the index block when present).
pub fn ptcache_mem_pointers_seek<'a>(
    pm: &'a mut PtCacheMem,
    point_index: u32,
) -> Option<PointView<'a>> {
    let slot = ptcache_mem_index_find(pm, point_index)?;
    Some(point_view(pm, slot))
}

#[derive(Debug, Clone)]
pub struct PointCache {
    pub flag: i32,
    pub step: i32,
    pub simframe: i32,
    pub startframe: i32,
    pub endframe: i32,
    pub editframe: i32,
    pub last_exact: i32,
    pub last_valid: i32,
    pub totpoint: i32,
    pub index: i32,
    pub compression: i16,
    pub name: String,
    pub prev_name: String,
    pub info: String,
    pub path: String,
    pub cached_frames: Option<Vec<u8>>,
    pub mem_cache: Vec<PtCacheMem>,
}

impl Default for PointCache {
    fn default() -> Self {
        Self::new()
    }
}

impl PointCache {
    /// `BKE_ptcache_add` defaults.
    pub fn new() -> Self {
        Self {
            flag: 0,
            step: 1,
            simframe: 0,
            startframe: 1,
            endframe: 250,
            editframe: 0,
            last_exact: 0,
            last_valid: 0,
            totpoint: 0,
            index: -1,
            compression: compression::NO as i16,
            name: String::new(),
            prev_name: String::new(),
            info: String::new(),
            path: String::new(),
            cached_frames: None,
            mem_cache: Vec::new(),
        }
    }

    pub fn copy(&self, copy_data: bool) -> Self {
        let mut copy = self.clone();
        if !copy_data {
            copy.cached_frames = None;
            copy.mem_cache.clear();
            copy.flag &= cache_flag::FLAGS_COPY;
            copy.simframe = 0;
        }
        copy
    }

    pub fn validate(&mut self, frame: i32) {
        self.flag |= cache_flag::SIMULATION_VALID;
        self.simframe = frame;
    }

    pub fn invalidate(&mut self) {
        self.flag &= !cache_flag::SIMULATION_VALID;
        self.simframe = 0;
        self.last_exact = self.startframe.min(0);
    }

    fn mark_cached_frame(&mut self, frame: i32, present: bool) {
        if let Some(frames) = &mut self.cached_frames {
            let index = frame - self.startframe;
            if index >= 0 && (index as usize) < frames.len() {
                frames[index as usize] = present as u8;
            }
        }
    }
}

pub fn ptcache_copy_list(old: &[PointCache], copy_data: bool) -> Vec<PointCache> {
    old.iter().map(|cache| cache.copy(copy_data)).collect()
}

/// Callback table for one cache user (upstream `PTCacheID` function
/// pointers plus calldata).
pub trait PointCacheCallbacks {
    fn totpoint(&self, cfra: i32) -> i32;
    fn totwrite(&self, cfra: i32) -> i32 {
        self.totpoint(cfra)
    }
    /// Return 1 when the point was written, 2 for a newly born point that
    /// must also be copied into the previous frame, 0 to skip.
    fn write_point(&mut self, index: i32, data: &mut PointView, cfra: i32) -> i32;
    fn read_point(&mut self, index: i32, data: &mut PointView, cfra: f32);
    fn interpolate_point(
        &mut self,
        index: i32,
        data: &mut PointView,
        cfra: f32,
        cfra1: f32,
        cfra2: f32,
    );
    fn error(&mut self, message: &str) {
        eprintln!("pointcache: {message}");
    }
    fn write_extra_data(&mut self, _pm: &mut PtCacheMem, _cfra: i32) {}
    fn read_extra_data(&mut self, _pm: &PtCacheMem, _cfra: f32) {}
    fn interpolate_extra_data(&mut self, _pm: &PtCacheMem, _cfra: f32, _cfra1: f32, _cfra2: f32) {}
    fn has_stream(&self) -> bool {
        false
    }
    fn write_stream(&mut self, _file: &mut File) -> bool {
        false
    }
    fn read_stream(&mut self, _file: &mut File) -> bool {
        false
    }
}

/// Identity and settings of one cache within an object (`PTCacheID`).
#[derive(Debug, Clone)]
pub struct PtCacheId {
    pub cache: PointCache,
    pub cache_type: i32,
    pub data_types: u32,
    pub info_types: u32,
    pub stack_index: u32,
    pub owner_name: String,
    /// Linked from a library: writing/clearing is refused.
    pub linked: bool,
    pub blendfile_path: String,
    pub library_blendfile_path: Option<String>,
    pub temp_dir: String,
}

impl PtCacheId {
    pub fn new(cache_type: i32, owner_name: &str) -> Self {
        let (data_types, info_types) = default_data_types(cache_type);
        Self {
            cache: PointCache::new(),
            cache_type,
            data_types,
            info_types,
            stack_index: 0,
            owner_name: owner_name.to_owned(),
            linked: false,
            blendfile_path: String::new(),
            library_blendfile_path: None,
            temp_dir: String::new(),
        }
    }
}

fn mask(types: &[usize]) -> u32 {
    types.iter().fold(0, |acc, t| acc | (1 << t))
}

/// Data/info type masks the `BKE_ptcache_id_from_*` constructors assign.
pub fn default_data_types(cache_type: i32) -> (u32, u32) {
    use data_type as d;
    match cache_type {
        PTCACHE_TYPE_SOFTBODY => (mask(&[d::LOCATION, d::VELOCITY]), 0),
        PTCACHE_TYPE_PARTICLES => (
            mask(&[d::LOCATION, d::VELOCITY, d::SIZE, d::INDEX]),
            mask(&[d::TIMES]),
        ),
        PTCACHE_TYPE_CLOTH => (mask(&[d::LOCATION, d::VELOCITY, d::AVELOCITY]), 0),
        PTCACHE_TYPE_RIGIDBODY => (mask(&[d::LOCATION, d::ROTATION]), 0),
        PTCACHE_TYPE_DYNAMICPAINT => (d::ROTATION as u32, 0), // upstream quirk
        _ => (0, 0),
    }
}

// ---- Interpolation helpers ----

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn lerp_vec3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}

pub fn nlerp_quat(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let mut out = [0.0; 4];
    for i in 0..4 {
        out[i] = lerp(a[i], b[i] * sign, t);
    }
    let len = out.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len > 0.0 {
        for value in &mut out {
            *value /= len;
        }
    }
    out
}

/// Quaternion aligning -X to `vel` with Z up-ish, for particles without
/// stored rotation (`vec_to_quat` with OB_NEGX/OB_POSZ, simplified).
pub fn vec_to_quat(vel: [f32; 3]) -> [f32; 4] {
    let len = (vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]).sqrt();
    if len < 1e-8 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let dir = [vel[0] / len, vel[1] / len, vel[2] / len];
    // Rotate (-1,0,0) onto dir.
    let from = [-1.0f32, 0.0, 0.0];
    let dot = from[0] * dir[0] + from[1] * dir[1] + from[2] * dir[2];
    if dot < -0.9999 {
        return [0.0, 0.0, 1.0, 0.0]; // 180 degrees about Z.
    }
    let cross = [
        from[1] * dir[2] - from[2] * dir[1],
        from[2] * dir[0] - from[0] * dir[2],
        from[0] * dir[1] - from[1] * dir[0],
    ];
    let mut quat = [1.0 + dot, cross[0], cross[1], cross[2]];
    let qlen = quat.iter().map(|v| v * v).sum::<f32>().sqrt();
    for value in &mut quat {
        *value /= qlen;
    }
    quat
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ParticleKey {
    pub co: [f32; 3],
    pub vel: [f32; 3],
    pub rot: [f32; 4],
    pub ave: [f32; 3],
    pub time: f32,
}

pub fn make_particle_key(data: &PointView, time: f32) -> ParticleKey {
    let co = data.get_vec3(data_type::LOCATION).unwrap_or([0.0; 3]);
    let vel = data.get_vec3(data_type::VELOCITY).unwrap_or([0.0; 3]);
    let rot = data
        .get_vec4(data_type::ROTATION)
        .unwrap_or_else(|| vec_to_quat(vel));
    let ave = data.get_vec3(data_type::AVELOCITY).unwrap_or([0.0; 3]);
    ParticleKey {
        co,
        vel,
        rot,
        ave,
        time,
    }
}

/// Cubic Hermite interpolation between two keys whose velocities are
/// already scaled by the frame delta (the particle interpolation shape).
pub fn interpolate_particle_key(a: &ParticleKey, b: &ParticleKey, t: f32) -> ParticleKey {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    let mut co = [0.0; 3];
    let mut vel = [0.0; 3];
    for i in 0..3 {
        co[i] = h00 * a.co[i] + h10 * a.vel[i] + h01 * b.co[i] + h11 * b.vel[i];
        vel[i] = (6.0 * t2 - 6.0 * t) * a.co[i]
            + (3.0 * t2 - 4.0 * t + 1.0) * a.vel[i]
            + (-6.0 * t2 + 6.0 * t) * b.co[i]
            + (3.0 * t2 - 2.0 * t) * b.vel[i];
    }
    ParticleKey {
        co,
        vel,
        rot: nlerp_quat(a.rot, b.rot, t),
        ave: lerp_vec3(a.ave, b.ave, t),
        time: lerp(a.time, b.time, t),
    }
}

/// Transpose+delta filter applied before compression upstream, and its
/// inverse.
pub fn filter_transpose_delta(src: &[u8], items_num: usize, item_size: usize) -> Vec<u8> {
    let mut dst = vec![0u8; items_num * item_size];
    let mut out = 0;
    for ib in 0..item_size {
        let mut prev = 0u8;
        for it in 0..items_num {
            let value = src[it * item_size + ib];
            dst[out] = value.wrapping_sub(prev);
            prev = value;
            out += 1;
        }
    }
    dst
}

pub fn unfilter_transpose_delta(src: &[u8], items_num: usize, item_size: usize) -> Vec<u8> {
    let mut dst = vec![0u8; items_num * item_size];
    let mut input = 0;
    for ib in 0..item_size {
        let mut prev = 0u8;
        for it in 0..items_num {
            let value = src[input].wrapping_add(prev);
            prev = value;
            dst[it * item_size + ib] = value;
            input += 1;
        }
    }
    dst
}

// ---- Paths ----

fn slash_ensure(path: &mut String) {
    if !path.is_empty() && !path.ends_with('/') {
        path.push('/');
    }
}

fn make_absolute(path: &str, base_file: &str) -> String {
    if let Some(rest) = path.strip_prefix("//") {
        let dir = Path::new(base_file)
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        format!("{dir}/{rest}")
    } else {
        path.to_owned()
    }
}

/// Directory holding this cache's files.
pub fn ptcache_path(pid: &PtCacheId) -> String {
    let blendfile = if pid.cache.flag & cache_flag::IGNORE_LIBPATH == 0 {
        pid.library_blendfile_path
            .as_deref()
            .unwrap_or(&pid.blendfile_path)
    } else {
        &pid.blendfile_path
    };
    if pid.cache.flag & cache_flag::EXTERNAL != 0 {
        let mut dirname = make_absolute(&pid.cache.path, blendfile);
        slash_ensure(&mut dirname);
        return dirname;
    }
    if !blendfile.is_empty() {
        let file = Path::new(blendfile)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut dirname = make_absolute(&format!("//{PTCACHE_PATH}{file}"), blendfile);
        slash_ensure(&mut dirname);
        return dirname;
    }
    let mut dirname = format!("{}{PTCACHE_PATH}", pid.temp_dir);
    slash_ensure(&mut dirname);
    dirname
}

fn filepath_ext_append(pid: &PtCacheId, use_frame: bool, cfra: i32) -> String {
    let external = pid.cache.flag & cache_flag::EXTERNAL != 0;
    if use_frame {
        if external && pid.cache.index < 0 {
            format!("_{cfra:06}{PTCACHE_EXT}")
        } else {
            format!("_{cfra:06}_{:02}{PTCACHE_EXT}", pid.stack_index)
        }
    } else if external && pid.cache.index < 0 {
        PTCACHE_EXT.to_owned()
    } else {
        format!("_{:02}{PTCACHE_EXT}", pid.stack_index)
    }
}

/// Full (or partial) file path for a frame. Returns empty when a non-external
/// disk cache is used before the blend file is saved.
pub fn ptcache_filepath(pid: &PtCacheId, cfra: i32, do_path: bool, do_ext: bool) -> String {
    if pid.cache.flag & cache_flag::EXTERNAL == 0 && pid.blendfile_path.is_empty() {
        return String::new();
    }
    let mut filepath = String::new();
    if do_path {
        filepath.push_str(&ptcache_path(pid));
    }
    if pid.cache.name.is_empty() && pid.cache.flag & cache_flag::EXTERNAL == 0 {
        // Owner name as hex, always a valid filename.
        for byte in pid.owner_name.bytes() {
            filepath.push_str(&format!("{byte:02X}"));
        }
    } else {
        filepath.push_str(&pid.cache.name);
    }
    if do_ext {
        filepath.push_str(&filepath_ext_append(pid, true, cfra));
    }
    filepath
}

/// Frame number encoded in a cache filename, -1 when it does not fit.
pub fn ptcache_frame_from_filename(filename: &str, ext: &str) -> i32 {
    let frame_len = 6;
    let ext_len = frame_len + ext.len();
    if filename.len() > ext_len {
        let start = filename.len() - ext_len;
        filename[start..start + frame_len].parse().unwrap_or(-1)
    } else {
        -1
    }
}

// ---- File format ----

pub struct PtCacheFile {
    pub file: File,
    pub frame: i32,
    pub cache_type: i32,
    pub flag: u32,
    pub totpoint: u32,
    pub data_types: u32,
}

fn read_exact(file: &mut File, buf: &mut [u8]) -> bool {
    file.read_exact(buf).is_ok()
}

fn read_u32(file: &mut File) -> Option<u32> {
    let mut buf = [0u8; 4];
    read_exact(file, &mut buf).then(|| u32::from_le_bytes(buf))
}

fn write_u32(file: &mut File, value: u32) -> bool {
    file.write_all(&value.to_le_bytes()).is_ok()
}

impl PtCacheFile {
    pub fn header_begin_write(&mut self) -> bool {
        let typeflag = self.cache_type as u32 + self.flag;
        self.file.write_all(b"BPHYSICS").is_ok() && write_u32(&mut self.file, typeflag)
    }

    pub fn header_begin_read(&mut self) -> bool {
        let mut magic = [0u8; 8];
        if !read_exact(&mut self.file, &mut magic) || &magic != b"BPHYSICS" {
            return false;
        }
        match read_u32(&mut self.file) {
            Some(typeflag) => {
                self.cache_type = (typeflag & PTCACHE_TYPEFLAG_TYPEMASK) as i32;
                self.flag = typeflag & PTCACHE_TYPEFLAG_FLAGMASK;
                true
            }
            None => false,
        }
    }

    pub fn basic_header_write(&mut self) -> bool {
        write_u32(&mut self.file, self.totpoint) && write_u32(&mut self.file, self.data_types)
    }

    pub fn basic_header_read(&mut self) -> bool {
        match (read_u32(&mut self.file), read_u32(&mut self.file)) {
            (Some(totpoint), Some(data_types)) => {
                self.totpoint = totpoint;
                self.data_types = data_types;
                true
            }
            _ => false,
        }
    }

    /// Write one data block. The uncompressed marker is used; upstream
    /// readers accept it inside a COMPRESS-flagged file.
    pub fn compressed_write(&mut self, data: &[u8]) -> bool {
        self.file.write_all(&[compression::NO]).is_ok()
            && self.file.write_all(data).is_ok()
    }

    pub fn compressed_read(&mut self, out: &mut [u8]) -> bool {
        let mut marker = [0u8; 1];
        if !read_exact(&mut self.file, &mut marker) {
            return false;
        }
        match marker[0] {
            compression::NO => read_exact(&mut self.file, out),
            // zstd blocks need the zstd library, not available here.
            compression::ZSTD_FILTERED
            | compression::ZSTD_FAST_DEPRECATED
            | compression::ZSTD_SLOW_DEPRECATED => false,
            _ => false,
        }
    }
}

fn ptcache_file_open(pid: &PtCacheId, mode: i32, cfra: i32) -> Option<PtCacheFile> {
    if pid.linked && mode == PTCACHE_FILE_WRITE {
        return None;
    }
    if pid.cache.flag & cache_flag::EXTERNAL == 0 && pid.blendfile_path.is_empty() {
        return None;
    }
    let filepath = ptcache_filepath(pid, cfra, true, true);
    let file = match mode {
        PTCACHE_FILE_READ => File::open(&filepath).ok()?,
        PTCACHE_FILE_WRITE => {
            if let Some(parent) = Path::new(&filepath).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            File::create(&filepath).ok()?
        }
        PTCACHE_FILE_UPDATE => {
            if let Some(parent) = Path::new(&filepath).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&filepath)
                .ok()?
        }
        _ => return None,
    };
    Some(PtCacheFile {
        file,
        frame: cfra,
        cache_type: 0,
        flag: 0,
        totpoint: 0,
        data_types: 0,
    })
}

fn disk_frame_to_mem(pid: &PtCacheId, cfra: i32) -> Option<PtCacheMem> {
    let mut pf = ptcache_file_open(pid, PTCACHE_FILE_READ, cfra)?;
    if !pf.header_begin_read() || pf.cache_type != pid.cache_type || !pf.basic_header_read() {
        return None;
    }
    let mut pm = PtCacheMem::alloc(pf.frame as u32, pf.totpoint, pf.data_types);
    if pf.flag & PTCACHE_TYPEFLAG_COMPRESS != 0 {
        for i in 0..data_type::TOT {
            if pf.data_types & (1 << i) != 0 {
                let block = pm.data[i].as_mut()?;
                if !pf.compressed_read(block) {
                    return None;
                }
            }
        }
    } else {
        // Uncompressed: stored point by point.
        for slot in 0..pm.totpoint as usize {
            for i in 0..data_type::TOT {
                if pm.data_types & (1 << i) != 0 {
                    let start = slot * DATA_SIZES[i];
                    let end = start + DATA_SIZES[i];
                    let block = pm.data[i].as_mut()?;
                    if !read_exact(&mut pf.file, &mut block[start..end]) {
                        return None;
                    }
                }
            }
        }
    }
    if pf.flag & PTCACHE_TYPEFLAG_EXTRADATA != 0 {
        while let Some(extra_type) = read_u32(&mut pf.file) {
            if extra_type != BPHYS_EXTRA_FLUID_SPRINGS as u32
                && extra_type != BPHYS_EXTRA_CLOTH_ACCELERATION as u32
            {
                return None;
            }
            let totdata = read_u32(&mut pf.file)?;
            if totdata > i32::MAX as u32 {
                return None;
            }
            let item_size = extra_data_size(extra_type as i16);
            let mut data = vec![0u8; totdata as usize * item_size];
            let ok = if pf.flag & PTCACHE_TYPEFLAG_COMPRESS != 0 {
                pf.compressed_read(&mut data)
            } else {
                read_exact(&mut pf.file, &mut data)
            };
            if !ok {
                return None;
            }
            pm.extradata.push(PtCacheExtra {
                extra_type: extra_type as i16,
                totdata,
                data,
            });
        }
    }
    Some(pm)
}

fn mem_frame_to_disk(pid: &mut PtCacheId, pm: &PtCacheMem) -> bool {
    ptcache_id_clear(pid, PTCACHE_CLEAR_FRAME, pm.frame as i32);
    let Some(mut pf) = ptcache_file_open(pid, PTCACHE_FILE_WRITE, pm.frame as i32) else {
        return false;
    };
    pf.data_types = pm.data_types;
    pf.totpoint = pm.totpoint;
    pf.cache_type = pid.cache_type;
    pf.flag = PTCACHE_TYPEFLAG_COMPRESS;
    if !pm.extradata.is_empty() {
        pf.flag |= PTCACHE_TYPEFLAG_EXTRADATA;
    }
    let mut ok = pf.header_begin_write() && pf.basic_header_write();
    if ok {
        for i in 0..data_type::TOT {
            if let Some(block) = &pm.data[i] {
                ok &= pf.compressed_write(block);
            }
        }
    }
    if ok {
        for extra in &pm.extradata {
            if extra.data.is_empty() || extra.totdata == 0 {
                continue;
            }
            ok &= write_u32(&mut pf.file, extra.extra_type as u32);
            ok &= write_u32(&mut pf.file, extra.totdata);
            ok &= pf.compressed_write(&extra.data);
        }
    }
    ok
}

// ---- Existence, frames around, clear ----

pub fn ptcache_id_exist(pid: &PtCacheId, cfra: i32) -> bool {
    let cache = &pid.cache;
    if cfra < cache.startframe || cfra > cache.endframe {
        return false;
    }
    if let Some(frames) = &cache.cached_frames {
        let index = cfra - cache.startframe;
        if index >= 0 && (index as usize) < frames.len() && frames[index as usize] == 0 {
            return false;
        }
    }
    if cache.flag & cache_flag::DISK_CACHE != 0 {
        return Path::new(&ptcache_filepath(pid, cfra, true, true)).exists();
    }
    cache.mem_cache.iter().any(|pm| pm.frame == cfra as u32)
}

/// Nearest cached frames at-or-before and after `frame` (0 = none, with the
/// upstream convention that a lone earlier frame moves to the second slot).
pub fn ptcache_find_frames_around(pid: &PtCacheId, frame: i32) -> (i32, i32) {
    if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
        let mut cfra1 = frame;
        let mut cfra2 = frame + 1;
        while cfra1 >= pid.cache.startframe && !ptcache_id_exist(pid, cfra1) {
            cfra1 -= 1;
        }
        if cfra1 < pid.cache.startframe {
            cfra1 = 0;
        }
        while cfra2 <= pid.cache.endframe && !ptcache_id_exist(pid, cfra2) {
            cfra2 += 1;
        }
        if cfra2 > pid.cache.endframe {
            cfra2 = 0;
        }
        if cfra1 != 0 && cfra2 == 0 {
            (0, cfra1)
        } else {
            (cfra1, cfra2)
        }
    } else if !pid.cache.mem_cache.is_empty() {
        let frames: Vec<i32> = pid
            .cache
            .mem_cache
            .iter()
            .map(|pm| pm.frame as i32)
            .collect();
        let before = frames.iter().copied().filter(|f| *f <= frame).max();
        let after = frames.iter().copied().filter(|f| *f > frame).min();
        match (before, after) {
            (Some(b), None) => (0, b),
            (b, a) => (b.unwrap_or(0), a.unwrap_or(0)),
        }
    } else {
        (0, 0)
    }
}

pub fn ptcache_id_clear(pid: &mut PtCacheId, mode: i32, cfra: i32) {
    if pid.cache.flag & cache_flag::BAKED != 0
        || pid.cache.flag & cache_flag::IGNORE_CLEAR != 0
        || pid.linked
    {
        return;
    }
    let (sta, end) = (pid.cache.startframe, pid.cache.endframe);
    match mode {
        PTCACHE_CLEAR_ALL | PTCACHE_CLEAR_BEFORE | PTCACHE_CLEAR_AFTER => {
            if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
                let dir = ptcache_path(pid);
                let prefix = format!("{}_", ptcache_filepath(pid, cfra, false, false));
                let ext = filepath_ext_append(pid, false, 0);
                if let Ok(entries) = std::fs::read_dir(&dir) {
                    for entry in entries.flatten() {
                        let name = entry.file_name().to_string_lossy().into_owned();
                        if !name.contains(&ext) || !name.starts_with(&prefix) {
                            continue;
                        }
                        if mode == PTCACHE_CLEAR_ALL {
                            pid.cache.last_exact = sta.min(0);
                            let _ = std::fs::remove_file(entry.path());
                        } else {
                            let frame = ptcache_frame_from_filename(&name, &ext);
                            if frame != -1
                                && ((mode == PTCACHE_CLEAR_BEFORE && frame < cfra)
                                    || (mode == PTCACHE_CLEAR_AFTER && frame > cfra))
                            {
                                let _ = std::fs::remove_file(entry.path());
                                if frame >= sta && frame <= end {
                                    pid.cache.mark_cached_frame(frame, false);
                                }
                            }
                        }
                    }
                }
                if mode == PTCACHE_CLEAR_ALL {
                    if let Some(frames) = &mut pid.cache.cached_frames {
                        frames.iter_mut().for_each(|f| *f = 0);
                    }
                }
            } else if mode == PTCACHE_CLEAR_ALL {
                pid.cache.last_exact = sta.min(0);
                pid.cache.mem_cache.clear();
                if let Some(frames) = &mut pid.cache.cached_frames {
                    frames.iter_mut().for_each(|f| *f = 0);
                }
            } else {
                let removed: Vec<i32> = pid
                    .cache
                    .mem_cache
                    .iter()
                    .map(|pm| pm.frame as i32)
                    .filter(|frame| {
                        (mode == PTCACHE_CLEAR_BEFORE && *frame < cfra)
                            || (mode == PTCACHE_CLEAR_AFTER && *frame > cfra)
                    })
                    .collect();
                pid.cache.mem_cache.retain(|pm| {
                    let frame = pm.frame as i32;
                    !((mode == PTCACHE_CLEAR_BEFORE && frame < cfra)
                        || (mode == PTCACHE_CLEAR_AFTER && frame > cfra))
                });
                for frame in removed {
                    if frame >= sta && frame <= end {
                        pid.cache.mark_cached_frame(frame, false);
                    }
                }
            }
        }
        PTCACHE_CLEAR_FRAME => {
            if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
                if ptcache_id_exist(pid, cfra) {
                    let _ = std::fs::remove_file(ptcache_filepath(pid, cfra, true, true));
                }
            } else {
                pid.cache
                    .mem_cache
                    .retain(|pm| pm.frame != cfra as u32);
            }
            if cfra >= sta && cfra <= end {
                pid.cache.mark_cached_frame(cfra, false);
            }
        }
        _ => {}
    }
    pid.cache.flag |= cache_flag::FLAG_INFO_DIRTY;
}

// ---- Read / write ----

fn mem_frame_mut<'a>(pid: &'a mut PtCacheId, cfra: i32) -> Option<std::borrow::Cow<'a, PtCacheMem>> {
    if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
        disk_frame_to_mem(pid, cfra).map(std::borrow::Cow::Owned)
    } else {
        pid.cache
            .mem_cache
            .iter()
            .find(|pm| pm.frame == cfra as u32)
            .map(|pm| std::borrow::Cow::Owned(pm.clone()))
    }
}

fn read_frame(pid: &mut PtCacheId, callbacks: &mut dyn PointCacheCallbacks, cfra: i32) {
    let Some(mut pm) = mem_frame_mut(pid, cfra).map(|cow| cow.into_owned()) else {
        return;
    };
    let mut totpoint = pm.totpoint as i32;
    if pid.data_types & (1 << data_type::INDEX) == 0 {
        let expected = callbacks.totpoint(cfra);
        if totpoint != expected {
            callbacks.error("Number of points in cache does not match mesh");
            totpoint = totpoint.min(expected);
        }
    }
    let use_index = pm.data_types & (1 << data_type::INDEX) != 0
        && pid.data_types & (1 << data_type::INDEX) != 0;
    let indices = if use_index { pm.indices() } else { None };
    let frame = pm.frame as f32;
    for slot in 0..totpoint.max(0) as usize {
        let index = indices
            .as_ref()
            .and_then(|list| list.get(slot).copied())
            .unwrap_or(slot as u32) as i32;
        let mut view = point_view(&mut pm, slot);
        callbacks.read_point(index, &mut view, frame);
    }
    if !pm.extradata.is_empty() {
        callbacks.read_extra_data(&pm, pm.frame as f32);
    }
}

fn interpolate_frame(
    pid: &mut PtCacheId,
    callbacks: &mut dyn PointCacheCallbacks,
    cfra: f32,
    cfra1: i32,
    cfra2: i32,
) {
    let Some(mut pm) = mem_frame_mut(pid, cfra2).map(|cow| cow.into_owned()) else {
        return;
    };
    let mut totpoint = pm.totpoint as i32;
    if pid.data_types & (1 << data_type::INDEX) == 0 {
        let expected = callbacks.totpoint(cfra as i32);
        if totpoint != expected {
            callbacks.error("Number of points in cache does not match mesh");
            totpoint = totpoint.min(expected);
        }
    }
    let use_index = pm.data_types & (1 << data_type::INDEX) != 0
        && pid.data_types & (1 << data_type::INDEX) != 0;
    let indices = if use_index { pm.indices() } else { None };
    for slot in 0..totpoint.max(0) as usize {
        let index = indices
            .as_ref()
            .and_then(|list| list.get(slot).copied())
            .unwrap_or(slot as u32) as i32;
        let mut view = point_view(&mut pm, slot);
        callbacks.interpolate_point(index, &mut view, cfra, cfra1 as f32, cfra2 as f32);
    }
    if !pm.extradata.is_empty() {
        callbacks.interpolate_extra_data(&pm, cfra, cfra1 as f32, cfra2 as f32);
    }
}

fn read_stream(pid: &mut PtCacheId, callbacks: &mut dyn PointCacheCallbacks, cfra: i32) -> bool {
    let Some(mut pf) = ptcache_file_open(pid, PTCACHE_FILE_READ, cfra) else {
        return false;
    };
    if !pf.header_begin_read() {
        callbacks.error("Failed to read point cache file");
        return false;
    }
    if pf.cache_type != pid.cache_type {
        callbacks.error("Point cache file has wrong type");
        return false;
    }
    if !pf.basic_header_read() {
        callbacks.error("Failed to read point cache file header");
        return false;
    }
    if pf.totpoint as i32 != callbacks.totpoint(cfra) {
        callbacks.error("Number of points in cache does not match mesh");
        return false;
    }
    callbacks.read_stream(&mut pf.file)
}

/// Read the cache at `cfra`, interpolating when needed. Returns
/// PTCACHE_READ_EXACT / INTERPOLATED / OLD, or 0 when nothing was read.
pub fn ptcache_read(
    pid: &mut PtCacheId,
    callbacks: &mut dyn PointCacheCallbacks,
    cfra: f32,
    no_extrapolate_old: bool,
) -> i32 {
    let cfrai = cfra.floor() as i32;
    if callbacks.totpoint(cfrai) == 0 {
        return 0;
    }
    if pid.cache.flag & cache_flag::READ_INFO != 0 {
        pid.cache.flag &= !cache_flag::READ_INFO;
        read_frame(pid, callbacks, 0);
    }
    let (mut cfra1, mut cfra2) = if cfra == cfrai as f32 && ptcache_id_exist(pid, cfrai) {
        (cfrai, 0)
    } else {
        ptcache_find_frames_around(pid, cfrai)
    };
    if cfra1 == 0 && cfra2 == 0 {
        return 0;
    }
    if no_extrapolate_old {
        if cfra1 == 0 && cfra2 != 0 && cfra2 <= pid.cache.simframe {
            return 0;
        }
        if cfra1 != 0 && cfra1 == cfra2 {
            return 0;
        }
    } else if cfra1 != 0 && cfra1 == cfra2 {
        cfra1 = 0;
    }

    if cfra1 != 0 {
        if callbacks.has_stream() {
            if !read_stream(pid, callbacks, cfra1) {
                return 0;
            }
        } else {
            read_frame(pid, callbacks, cfra1);
        }
    }
    if cfra2 != 0 {
        if callbacks.has_stream() {
            if !read_stream(pid, callbacks, cfra2) {
                return 0;
            }
        } else if cfra1 != 0 {
            interpolate_frame(pid, callbacks, cfra, cfra1, cfra2);
        } else {
            read_frame(pid, callbacks, cfra2);
        }
    }

    let result = if cfra1 != 0 {
        if cfra2 != 0 {
            PTCACHE_READ_INTERPOLATED
        } else {
            PTCACHE_READ_EXACT
        }
    } else {
        pid.cache.simframe = cfra2;
        PTCACHE_READ_OLD
    };

    let cfra_int = cfra as i32;
    if pid.cache.flag & cache_flag::OUTDATED != 0 {
        ptcache_id_clear(pid, PTCACHE_CLEAR_AFTER, cfra_int);
    } else if pid.cache.flag & cache_flag::FRAMES_SKIPPED != 0 {
        if cfra <= pid.cache.last_exact as f32 {
            pid.cache.flag &= !cache_flag::FRAMES_SKIPPED;
        }
        let after = cfra_int.max(pid.cache.last_exact);
        ptcache_id_clear(pid, PTCACHE_CLEAR_AFTER, after);
    }
    result
}

fn write_needed(pid: &mut PtCacheId, cfra: i32) -> Option<bool> {
    // Returns Some(overwrite) when a write should happen.
    let cache = &pid.cache;
    if cfra != 0 && cfra == cache.startframe {
        ptcache_id_clear(pid, PTCACHE_CLEAR_ALL, cfra);
        pid.cache.flag &= !cache_flag::REDO_NEEDED;
        return Some(false);
    }
    let (efra, ofra);
    if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
        if cfra == 0 && pid.cache.startframe > 0 {
            return Some(false);
        }
        let mut last = pid.cache.endframe;
        while last > pid.cache.startframe && !ptcache_id_exist(pid, last) {
            last -= 1;
        }
        let mut second = last - 1;
        while second > pid.cache.startframe && !ptcache_id_exist(pid, second) {
            second -= 1;
        }
        efra = last;
        ofra = second;
    } else {
        if cfra == 0 {
            return None; // No info file in memory.
        }
        let Some(last) = pid.cache.mem_cache.last() else {
            return Some(false);
        };
        efra = last.frame as i32;
        ofra = pid
            .cache
            .mem_cache
            .get(pid.cache.mem_cache.len() - 2)
            .map(|pm| pm.frame as i32)
            .unwrap_or(efra - pid.cache.step);
    }
    if efra >= pid.cache.startframe && cfra > efra {
        let mut overwrite = false;
        if ofra >= pid.cache.startframe && efra - ofra < pid.cache.step {
            ptcache_id_clear(pid, PTCACHE_CLEAR_FRAME, efra);
            overwrite = true;
        }
        return Some(overwrite);
    }
    None
}

fn write_frame(
    pid: &mut PtCacheId,
    callbacks: &mut dyn PointCacheCallbacks,
    cfra: i32,
    overwrite: bool,
) -> bool {
    let totpoint = callbacks.totpoint(cfra);
    let totwrite = callbacks.totwrite(cfra).max(0) as u32;
    let data_types = if cfra != 0 {
        pid.data_types
    } else {
        pid.info_types
    };
    let mut pm = PtCacheMem::alloc(cfra as u32, totwrite, data_types);

    let mut previous: Option<PtCacheMem> = if overwrite {
        if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
            let mut fra = cfra - 1;
            while fra >= pid.cache.startframe && !ptcache_id_exist(pid, fra) {
                fra -= 1;
            }
            disk_frame_to_mem(pid, fra)
        } else {
            pid.cache.mem_cache.last().cloned()
        }
    } else {
        None
    };

    let mut slot = 0usize;
    for index in 0..totpoint {
        if slot >= totwrite as usize {
            break;
        }
        let written = {
            let mut view = point_view(&mut pm, slot);
            callbacks.write_point(index, &mut view, cfra)
        };
        if written != 0 {
            slot += 1;
            if overwrite && written == 2 {
                if let Some(prev) = &mut previous {
                    if let Some(mut view) = ptcache_mem_pointers_seek(prev, index as u32) {
                        callbacks.write_point(index, &mut view, cfra);
                    }
                }
            }
        }
    }
    callbacks.write_extra_data(&mut pm, cfra);

    if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
        let mut ok = mem_frame_to_disk(pid, &pm);
        if let Some(prev) = &previous {
            ok &= mem_frame_to_disk(pid, prev);
        }
        ok
    } else {
        pid.cache.mem_cache.push(pm);
        true
    }
}

fn write_stream(pid: &mut PtCacheId, callbacks: &mut dyn PointCacheCallbacks, cfra: i32) -> bool {
    ptcache_id_clear(pid, PTCACHE_CLEAR_FRAME, cfra);
    let Some(mut pf) = ptcache_file_open(pid, PTCACHE_FILE_WRITE, cfra) else {
        return false;
    };
    pf.data_types = pid.data_types;
    pf.totpoint = callbacks.totpoint(cfra).max(0) as u32;
    pf.cache_type = pid.cache_type;
    pf.flag = 0;
    if !pf.header_begin_write() || !pf.basic_header_write() {
        return false;
    }
    callbacks.write_stream(&mut pf.file)
}

/// Write the cache at `cfra` when needed; updates skipped-frame tracking
/// and the cached-frames display array.
pub fn ptcache_write(
    pid: &mut PtCacheId,
    callbacks: &mut dyn PointCacheCallbacks,
    cfra: i32,
) -> bool {
    let totpoint = callbacks.totpoint(cfra);
    if totpoint == 0 || (cfra != 0 && pid.data_types == 0) || (cfra == 0 && pid.info_types == 0) {
        return false;
    }
    let Some(overwrite) = write_needed(pid, cfra) else {
        return false;
    };
    let ok = if callbacks.has_stream() {
        write_stream(pid, callbacks, cfra)
    } else {
        write_frame(pid, callbacks, cfra, overwrite)
    };

    if cfra - pid.cache.last_exact == 1 || cfra == pid.cache.startframe {
        pid.cache.last_exact = cfra;
        pid.cache.flag &= !cache_flag::FRAMES_SKIPPED;
    } else if cfra != 0 {
        pid.cache.flag |= cache_flag::FRAMES_SKIPPED;
    }
    if cfra != 0 {
        pid.cache.mark_cached_frame(cfra, true);
    }
    pid.cache.flag |= cache_flag::FLAG_INFO_DIRTY;
    ok
}

// ---- Time / cached-frames array, reset, info ----

/// Refresh the cached-frames array; returns (start, end, timescale) where
/// timescale is supplied by the caller's scene timing.
pub fn ptcache_id_time(pid: &mut PtCacheId, timescale: f32) -> (i32, i32, f32) {
    let cache = &mut pid.cache;
    let expected = cache.endframe - cache.startframe + 1;
    if let Some(frames) = &cache.cached_frames {
        if frames.len() as i32 != expected {
            cache.cached_frames = None;
        }
    }
    if cache.cached_frames.is_none() && cache.endframe > cache.startframe {
        let mut frames = vec![0u8; expected.max(0) as usize];
        if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
            let dir = ptcache_path(pid);
            let prefix = ptcache_filepath(pid, 0, false, false);
            let ext = filepath_ext_append(pid, false, 0);
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.contains(&ext) && name.starts_with(&prefix) {
                        let frame = ptcache_frame_from_filename(&name, &ext);
                        if frame >= pid.cache.startframe && frame <= pid.cache.endframe {
                            frames[(frame - pid.cache.startframe) as usize] = 1;
                        }
                    }
                }
            }
        } else {
            for pm in &pid.cache.mem_cache {
                let frame = pm.frame as i32;
                if frame >= pid.cache.startframe && frame <= pid.cache.endframe {
                    frames[(frame - pid.cache.startframe) as usize] = 1;
                }
            }
        }
        pid.cache.cached_frames = Some(frames);
    }
    (
        pid.cache.startframe,
        pid.cache.endframe,
        timescale.max(0.0),
    )
}

/// Reset handling; `reset_simulation` is the per-type teardown callback
/// (cloth/softbody/particle/dynamic-paint) supplied by the caller.
pub fn ptcache_id_reset<F: FnMut(&mut PtCacheId)>(
    pid: &mut PtCacheId,
    mode: i32,
    scene_frame: i32,
    mut reset_simulation: F,
) -> bool {
    let (mut reset, mut clear, mut after) = (false, false, false);
    match mode {
        PTCACHE_RESET_DEPSGRAPH => {
            if pid.cache.flag & cache_flag::BAKED == 0 {
                after = true;
            }
            pid.cache.flag |= cache_flag::OUTDATED;
        }
        PTCACHE_RESET_BAKED => {
            pid.cache.flag |= cache_flag::OUTDATED;
        }
        PTCACHE_RESET_OUTDATED => {
            reset = true;
            if pid.cache.flag & cache_flag::OUTDATED != 0
                && pid.cache.flag & cache_flag::BAKED == 0
            {
                clear = true;
                pid.cache.flag &= !cache_flag::OUTDATED;
            }
        }
        _ => {}
    }
    if reset {
        pid.cache.invalidate();
        pid.cache.flag &= !cache_flag::REDO_NEEDED;
        reset_simulation(pid);
    }
    if clear {
        ptcache_id_clear(pid, PTCACHE_CLEAR_ALL, 0);
    } else if after {
        ptcache_id_clear(pid, PTCACHE_CLEAR_AFTER, scene_frame);
    }
    reset || clear || after
}

fn format_grouped(value: usize) -> String {
    let text = value.to_string();
    let mut out = String::new();
    for (i, ch) in text.chars().enumerate() {
        if i > 0 && (text.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn format_byte_unit(bytes: usize) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Refresh the human-readable cache info string.
pub fn ptcache_update_info(pid: &mut PtCacheId, smoke_totpoint: i32) {
    pid.cache.flag &= !cache_flag::FLAG_INFO_DIRTY;
    if pid.cache.flag & cache_flag::EXTERNAL != 0 {
        let totframes = (pid.cache.startframe..=pid.cache.endframe)
            .filter(|frame| ptcache_id_exist(pid, *frame))
            .count();
        pid.cache.info = if pid.cache_type == PTCACHE_TYPE_SMOKE_DOMAIN && totframes > 0 {
            format!("{totframes} frames found!")
        } else if totframes > 0 && pid.cache.totpoint != 0 {
            format!("{} points found!", pid.cache.totpoint)
        } else {
            "No valid data to read!".to_owned()
        };
        return;
    }
    let mem_info = if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
        if pid.cache_type == PTCACHE_TYPE_SMOKE_DOMAIN {
            if pid.cache.totpoint > smoke_totpoint {
                format!("{smoke_totpoint} cells + High Resolution cached")
            } else {
                format!("{smoke_totpoint} cells cached")
            }
        } else {
            let totframes = (pid.cache.startframe..=pid.cache.endframe)
                .filter(|frame| ptcache_id_exist(pid, *frame))
                .count();
            format!("{totframes} frames on disk")
        }
    } else {
        let bytes: usize = pid.cache.mem_cache.iter().map(|pm| pm.byte_size()).sum();
        format!(
            "{} frames in memory ({})",
            format_grouped(pid.cache.mem_cache.len()),
            format_byte_unit(bytes)
        )
    };
    pid.cache.info = if pid.cache.flag & cache_flag::OUTDATED != 0 {
        format!("{mem_info}, cache is outdated!")
    } else if pid.cache.flag & cache_flag::FRAMES_SKIPPED != 0 {
        format!(
            "{mem_info}, not exact since frame {}",
            pid.cache.last_exact
        )
    } else {
        format!("{mem_info}.")
    };
}

// ---- Disk <-> memory, rename, external load ----

pub fn ptcache_disk_to_mem(pid: &mut PtCacheId) {
    let baked = pid.cache.flag & cache_flag::BAKED;
    pid.cache.flag &= !cache_flag::BAKED;
    // DISK_CACHE was already cleared by the caller, so this clears memory.
    ptcache_id_clear(pid, PTCACHE_CLEAR_ALL, 0);
    pid.cache.flag |= baked;
    for cfra in pid.cache.startframe..=pid.cache.endframe {
        if let Some(pm) = disk_frame_to_mem(pid, cfra) {
            pid.cache.mem_cache.push(pm);
        }
    }
}

pub fn ptcache_mem_to_disk(pid: &mut PtCacheId, callbacks: &mut dyn PointCacheCallbacks) {
    let baked = pid.cache.flag & cache_flag::BAKED;
    pid.cache.flag &= !cache_flag::BAKED;
    // DISK_CACHE was already set by the caller, so this clears disk files.
    ptcache_id_clear(pid, PTCACHE_CLEAR_ALL, 0);
    pid.cache.flag |= baked;
    let frames = pid.cache.mem_cache.clone();
    for pm in &frames {
        if !mem_frame_to_disk(pid, pm) {
            pid.cache.flag &= !cache_flag::DISK_CACHE;
            break;
        }
    }
    if pid.cache.flag & cache_flag::BAKED != 0 {
        ptcache_write(pid, callbacks, 0);
    }
}

pub fn ptcache_toggle_disk_cache(pid: &mut PtCacheId, callbacks: &mut dyn PointCacheCallbacks) {
    let last_exact = pid.cache.last_exact;
    if pid.blendfile_path.is_empty() {
        pid.cache.flag &= !cache_flag::DISK_CACHE;
        return;
    }
    pid.cache.cached_frames = None;
    if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
        ptcache_mem_to_disk(pid, callbacks);
    } else {
        ptcache_disk_to_mem(pid);
    }
    pid.cache.flag ^= cache_flag::DISK_CACHE;
    ptcache_id_clear(pid, PTCACHE_CLEAR_ALL, 0);
    pid.cache.flag ^= cache_flag::DISK_CACHE;
    pid.cache.last_exact = last_exact;
    ptcache_id_time(pid, 1.0);
    pid.cache.flag |= cache_flag::FLAG_INFO_DIRTY;
    if pid.cache.flag & cache_flag::DISK_CACHE == 0 && pid.cache.index != 0 {
        pid.cache.index = -1;
    }
}

pub fn ptcache_disk_cache_rename(pid: &mut PtCacheId, name_src: &str, name_dst: &str) {
    if name_src == name_dst {
        return;
    }
    let old_name = pid.cache.name.clone();
    pid.cache.name = name_src.to_owned();
    let old_prefix = ptcache_filepath(pid, 0, false, false);
    let dir = ptcache_path(pid);
    let ext = filepath_ext_append(pid, false, 0);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        pid.cache.name = old_name;
        return;
    };
    pid.cache.name = name_dst.to_owned();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.contains(&ext) && name.starts_with(&old_prefix) {
            let frame = ptcache_frame_from_filename(&name, &ext);
            if frame != -1 {
                let new_path = ptcache_filepath(pid, frame, true, true);
                let _ = std::fs::rename(entry.path(), new_path);
            }
        }
    }
    pid.cache.name = old_name;
}

fn old_elem_size(cache_type: i32) -> usize {
    match cache_type {
        PTCACHE_TYPE_SOFTBODY => 24,        // float[6]
        PTCACHE_TYPE_PARTICLES => 56,       // ParticleKey: 14 floats
        PTCACHE_TYPE_CLOTH => 36,           // float[9]
        _ => 0,
    }
}

/// Scan an external cache directory and adopt its frame range.
pub fn ptcache_load_external(pid: &mut PtCacheId) {
    let dir = ptcache_path(pid);
    let prefix = ptcache_filepath(pid, 1, false, false);
    let ext = if pid.cache.index >= 0 {
        format!("_{:02}{PTCACHE_EXT}", pid.cache.index)
    } else {
        PTCACHE_EXT.to_owned()
    };
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    let (mut start, mut end, mut info) = (i32::MAX, -1i32, false);
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.contains(&ext) && name.starts_with(&prefix) {
            let frame = ptcache_frame_from_filename(&name, &ext);
            if frame > 0 {
                start = start.min(frame);
                end = end.max(frame);
            } else if frame == 0 {
                info = true;
            }
        }
    }
    if start != i32::MAX {
        pid.cache.startframe = start;
        pid.cache.endframe = end;
        pid.cache.totpoint = 0;
        if pid.cache_type == PTCACHE_TYPE_SMOKE_DOMAIN {
            // Info lives in every file.
        } else if info {
            if let Some(mut pf) = ptcache_file_open(pid, PTCACHE_FILE_READ, 0) {
                if pf.header_begin_read() && pf.cache_type == pid.cache_type {
                    if pf.basic_header_read() {
                        pid.cache.totpoint = pf.totpoint as i32;
                        pid.cache.flag |= cache_flag::READ_INFO;
                    }
                }
            }
        } else {
            let elem_size = old_elem_size(pid.cache_type);
            if elem_size > 0 {
                if let Ok(metadata) =
                    std::fs::metadata(ptcache_filepath(pid, start, true, true))
                {
                    pid.cache.totpoint = (metadata.len() as usize / elem_size) as i32;
                }
            }
        }
        pid.cache.flag |=
            cache_flag::BAKED | cache_flag::DISK_CACHE | cache_flag::SIMULATION_VALID;
        pid.cache.flag &= !(cache_flag::OUTDATED | cache_flag::FRAMES_SKIPPED);
    }
    pid.cache.cached_frames = None;
    pid.cache.flag |= cache_flag::FLAG_INFO_DIRTY;
}

// ---- Bake bookkeeping ----

pub fn ptcache_dt_to_str(dtime: f64) -> String {
    if dtime > 3600.0 {
        format!(
            "{}h {}m {}s",
            (dtime / 3600.0) as i64,
            ((dtime / 60.0) as i64) % 60,
            (dtime as i64) % 60
        )
    } else if dtime > 60.0 {
        format!("{}m {}s", (dtime / 60.0) as i64, (dtime as i64) % 60)
    } else {
        format!("{}s", (dtime as i64) % 60)
    }
}

/// Bake driver shape: prepare the cache, step frames through the caller's
/// scene update, then finalise flags (and write the info file for disk
/// caches). Returns the last simulated frame.
pub fn ptcache_bake<F: FnMut(i32) -> bool>(
    pid: &mut PtCacheId,
    callbacks: &mut dyn PointCacheCallbacks,
    bake: bool,
    quick_step: i32,
    mut update_frame: F,
) -> i32 {
    if pid.cache.flag & cache_flag::BAKED != 0 {
        return pid.cache.endframe;
    }
    if bake || pid.cache.flag & cache_flag::REDO_NEEDED != 0 {
        ptcache_id_clear(pid, PTCACHE_CLEAR_ALL, 0);
    }
    let startframe = pid.cache.last_exact.max(pid.cache.startframe);
    let endframe = if bake {
        pid.cache.flag |= cache_flag::BAKING;
        pid.cache.endframe
    } else {
        pid.cache.endframe
    };
    pid.cache.flag &= !cache_flag::BAKED;

    let step = quick_step.max(1);
    let mut frame = startframe;
    let mut last = startframe;
    while frame <= endframe {
        if !update_frame(frame) {
            break; // Cancelled: keep what was calculated.
        }
        last = frame;
        frame += step;
    }

    pid.cache.flag &= !(cache_flag::BAKING | cache_flag::REDO_NEEDED);
    pid.cache.flag |= cache_flag::SIMULATION_VALID;
    if bake {
        pid.cache.flag |= cache_flag::BAKED;
        if pid.cache.flag & cache_flag::DISK_CACHE != 0 {
            ptcache_write(pid, callbacks, 0);
        }
    }
    last
}

// ---- Adapters ----

/// Soft body points: position + velocity, Hermite interpolation.
#[derive(Debug, Clone, Default)]
pub struct SoftBodyPoints {
    pub pos: Vec<[f32; 3]>,
    pub vel: Vec<[f32; 3]>,
}

impl PointCacheCallbacks for SoftBodyPoints {
    fn totpoint(&self, _cfra: i32) -> i32 {
        self.pos.len() as i32
    }
    fn write_point(&mut self, index: i32, data: &mut PointView, _cfra: i32) -> i32 {
        data.set_f32s(data_type::LOCATION, &self.pos[index as usize]);
        data.set_f32s(data_type::VELOCITY, &self.vel[index as usize]);
        1
    }
    fn read_point(&mut self, index: i32, data: &mut PointView, _cfra: f32) {
        if let Some(pos) = data.get_vec3(data_type::LOCATION) {
            self.pos[index as usize] = pos;
        }
        if let Some(vel) = data.get_vec3(data_type::VELOCITY) {
            self.vel[index as usize] = vel;
        }
    }
    fn interpolate_point(
        &mut self,
        index: i32,
        data: &mut PointView,
        cfra: f32,
        cfra1: f32,
        cfra2: f32,
    ) {
        if cfra1 == cfra2 {
            return;
        }
        let dfra = cfra2 - cfra1;
        let mut a = ParticleKey {
            co: self.pos[index as usize],
            vel: self.vel[index as usize],
            ..ParticleKey::default()
        };
        let mut b = make_particle_key(data, cfra2);
        for i in 0..3 {
            a.vel[i] *= dfra;
            b.vel[i] *= dfra;
        }
        let mut key = interpolate_particle_key(&a, &b, (cfra - cfra1) / dfra);
        for i in 0..3 {
            key.vel[i] /= dfra;
        }
        self.pos[index as usize] = key.co;
        self.vel[index as usize] = key.vel;
    }
}

/// Cloth vertices: position + velocity + xconst, acceleration extra data.
#[derive(Debug, Clone, Default)]
pub struct ClothPoints {
    pub pos: Vec<[f32; 3]>,
    pub vel: Vec<[f32; 3]>,
    pub xconst: Vec<[f32; 3]>,
    pub acceleration: Vec<[f32; 3]>,
}

impl PointCacheCallbacks for ClothPoints {
    fn totpoint(&self, _cfra: i32) -> i32 {
        self.pos.len() as i32
    }
    fn write_point(&mut self, index: i32, data: &mut PointView, _cfra: i32) -> i32 {
        let i = index as usize;
        data.set_f32s(data_type::LOCATION, &self.pos[i]);
        data.set_f32s(data_type::VELOCITY, &self.vel[i]);
        data.set_f32s(data_type::AVELOCITY, &self.xconst[i]);
        1
    }
    fn read_point(&mut self, index: i32, data: &mut PointView, _cfra: f32) {
        let i = index as usize;
        if let Some(v) = data.get_vec3(data_type::LOCATION) {
            self.pos[i] = v;
        }
        if let Some(v) = data.get_vec3(data_type::VELOCITY) {
            self.vel[i] = v;
        }
        if let Some(v) = data.get_vec3(data_type::AVELOCITY) {
            self.xconst[i] = v;
        }
    }
    fn interpolate_point(
        &mut self,
        index: i32,
        data: &mut PointView,
        cfra: f32,
        cfra1: f32,
        cfra2: f32,
    ) {
        if cfra1 == cfra2 {
            return;
        }
        let t = (cfra - cfra1) / (cfra2 - cfra1);
        let i = index as usize;
        if let Some(target) = data.get_vec3(data_type::LOCATION) {
            self.pos[i] = lerp_vec3(self.pos[i], target, t);
        }
        if let Some(target) = data.get_vec3(data_type::VELOCITY) {
            self.vel[i] = lerp_vec3(self.vel[i], target, t);
        }
    }
    fn write_extra_data(&mut self, pm: &mut PtCacheMem, _cfra: i32) {
        if !self.acceleration.is_empty() {
            let mut bytes = Vec::new();
            for accel in &self.acceleration {
                for value in accel {
                    bytes.extend_from_slice(&value.to_le_bytes());
                }
            }
            pm.add_extra_data(
                BPHYS_EXTRA_CLOTH_ACCELERATION,
                self.acceleration.len() as u32,
                &bytes,
            );
        }
    }
    fn read_extra_data(&mut self, pm: &PtCacheMem, _cfra: f32) {
        for extra in &pm.extradata {
            if extra.extra_type == BPHYS_EXTRA_CLOTH_ACCELERATION {
                self.acceleration = extra
                    .data
                    .chunks_exact(12)
                    .map(|chunk| {
                        let mut out = [0.0; 3];
                        for (i, value) in out.iter_mut().enumerate() {
                            *value = f32::from_le_bytes(
                                chunk[i * 4..i * 4 + 4].try_into().unwrap(),
                            );
                        }
                        out
                    })
                    .collect();
            }
        }
    }
}

/// Rigid bodies: position + orientation for active bodies.
#[derive(Debug, Clone, Default)]
pub struct RigidBodyPoints {
    pub pos: Vec<[f32; 3]>,
    pub orn: Vec<[f32; 4]>,
    pub active: Vec<bool>,
}

impl PointCacheCallbacks for RigidBodyPoints {
    fn totpoint(&self, _cfra: i32) -> i32 {
        self.pos.len() as i32
    }
    fn write_point(&mut self, index: i32, data: &mut PointView, _cfra: i32) -> i32 {
        let i = index as usize;
        if self.active.get(i).copied().unwrap_or(false) {
            data.set_f32s(data_type::LOCATION, &self.pos[i]);
            data.set_f32s(data_type::ROTATION, &self.orn[i]);
        }
        1
    }
    fn read_point(&mut self, index: i32, data: &mut PointView, _cfra: f32) {
        let i = index as usize;
        if self.active.get(i).copied().unwrap_or(false) {
            if let Some(v) = data.get_vec3(data_type::LOCATION) {
                self.pos[i] = v;
            }
            if let Some(v) = data.get_vec4(data_type::ROTATION) {
                self.orn[i] = v;
            }
        }
    }
    fn interpolate_point(
        &mut self,
        index: i32,
        data: &mut PointView,
        cfra: f32,
        cfra1: f32,
        cfra2: f32,
    ) {
        let i = index as usize;
        if cfra1 == cfra2 || !self.active.get(i).copied().unwrap_or(false) {
            return;
        }
        let t = (cfra - cfra1) / (cfra2 - cfra1);
        if let Some(target) = data.get_vec3(data_type::LOCATION) {
            self.pos[i] = lerp_vec3(self.pos[i], target, t);
        }
        if let Some(target) = data.get_vec4(data_type::ROTATION) {
            self.orn[i] = nlerp_quat(self.orn[i], target, t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soft_pid() -> PtCacheId {
        let mut pid = PtCacheId::new(PTCACHE_TYPE_SOFTBODY, "Cube");
        pid.cache.startframe = 1;
        pid.cache.endframe = 10;
        pid
    }

    fn soft_points(x: f32) -> SoftBodyPoints {
        SoftBodyPoints {
            pos: vec![[x, 0.0, 0.0], [x + 1.0, 0.0, 0.0]],
            vel: vec![[1.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
        }
    }

    #[test]
    fn memory_write_read_interpolate() {
        let mut pid = soft_pid();
        let mut points = soft_points(0.0);
        assert!(ptcache_write(&mut pid, &mut points, 1));
        points.pos[0][0] = 2.0;
        points.pos[1][0] = 3.0;
        assert!(ptcache_write(&mut pid, &mut points, 3));
        assert!(ptcache_id_exist(&pid, 1));
        assert!(!ptcache_id_exist(&pid, 2));
        assert_eq!(ptcache_find_frames_around(&pid, 2), (1, 3));

        // Interpolate first: writing frame 3 after frame 1 sets
        // FRAMES_SKIPPED with last_exact == 1, and upstream
        // BKE_ptcache_read clears frames after max(cfra, last_exact)
        // on every read -- an exact read at frame 1 first would
        // delete frame 3 before it could be interpolated from.
        let mut read_back = soft_points(0.0);
        // Interpolating at frame 2 first reads frame 1, then blends to 3.
        assert_eq!(
            ptcache_read(&mut pid, &mut read_back, 2.0, false),
            PTCACHE_READ_INTERPOLATED
        );
        assert!((read_back.pos[0][0] - 1.0).abs() < 0.01);
        // That read cleared the skipped future frame (after frame 2).
        assert!(!ptcache_id_exist(&pid, 3));
        assert_eq!(
            ptcache_read(&mut pid, &mut read_back, 1.0, false),
            PTCACHE_READ_EXACT
        );
        assert_eq!(read_back.pos[0][0], 0.0);
    }

    #[test]
    fn write_needed_and_skipped_frames() {
        let mut pid = soft_pid();
        pid.cache.step = 2;
        let mut points = soft_points(0.0);
        assert!(ptcache_write(&mut pid, &mut points, 1));
        assert!(ptcache_write(&mut pid, &mut points, 5));
        // Writing behind the last cached frame is not needed.
        assert!(!ptcache_write(&mut pid, &mut points, 3));
        assert_ne!(pid.cache.flag & cache_flag::FRAMES_SKIPPED, 0);
    }

    #[test]
    fn clear_modes() {
        let mut pid = soft_pid();
        let mut points = soft_points(0.0);
        for frame in [1, 2, 3] {
            assert!(ptcache_write(&mut pid, &mut points, frame));
        }
        ptcache_id_clear(&mut pid, PTCACHE_CLEAR_BEFORE, 3);
        assert!(!ptcache_id_exist(&pid, 1));
        assert!(ptcache_id_exist(&pid, 3));
        ptcache_id_clear(&mut pid, PTCACHE_CLEAR_FRAME, 3);
        assert!(!ptcache_id_exist(&pid, 3));
        // Baked caches refuse clearing.
        assert!(ptcache_write(&mut pid, &mut points, 1));
        pid.cache.flag |= cache_flag::BAKED;
        ptcache_id_clear(&mut pid, PTCACHE_CLEAR_ALL, 0);
        assert!(ptcache_id_exist(&pid, 1));
    }

    #[test]
    fn index_find() {
        let mut pm = PtCacheMem::alloc(1, 3, 1 << data_type::INDEX);
        pm.data[data_type::INDEX] = Some(
            [10u32, 20, 30]
                .iter()
                .flat_map(|n| n.to_le_bytes())
                .collect(),
        );
        assert_eq!(ptcache_mem_index_find(&pm, 20), Some(1));
        assert_eq!(ptcache_mem_index_find(&pm, 15), None);
        let plain = PtCacheMem::alloc(1, 3, 0);
        assert_eq!(ptcache_mem_index_find(&plain, 2), Some(2));
        assert_eq!(ptcache_mem_index_find(&plain, 3), None);
    }

    #[test]
    fn filter_round_trip() {
        let data: Vec<u8> = (0..48).map(|i| (i * 37 % 256) as u8).collect();
        let filtered = filter_transpose_delta(&data, 4, 12);
        assert_eq!(unfilter_transpose_delta(&filtered, 4, 12), data);
    }

    #[test]
    fn filepath_shapes() {
        let mut pid = soft_pid();
        pid.blendfile_path = "/home/u/scene.blend".into();
        assert_eq!(ptcache_path(&pid), "/home/u/blendcache_scene/");
        let path = ptcache_filepath(&pid, 7, true, true);
        assert!(path.ends_with("_000007_00.bphys"), "{path}");
        assert_eq!(
            ptcache_frame_from_filename("Cube_000007_00.bphys", "_00.bphys"),
            7
        );
        assert_eq!(ptcache_frame_from_filename("x.bphys", "_00.bphys"), -1);
    }

    #[test]
    fn disk_round_trip() {
        let dir = std::env::temp_dir().join("bk38_pointcache_test");
        let _ = std::fs::remove_dir_all(&dir);
        let mut pid = soft_pid();
        pid.cache.flag |= cache_flag::DISK_CACHE | cache_flag::EXTERNAL;
        pid.cache.path = dir.to_string_lossy().into_owned();
        pid.cache.name = "cache".into();
        pid.cache.index = 0;
        let mut points = soft_points(4.0);
        assert!(ptcache_write(&mut pid, &mut points, 1));
        assert!(ptcache_id_exist(&pid, 1));
        let mut read_back = soft_points(0.0);
        assert_eq!(
            ptcache_read(&mut pid, &mut read_back, 1.0, false),
            PTCACHE_READ_EXACT
        );
        assert_eq!(read_back.pos[0][0], 4.0);
        pid.cache.totpoint = 2;
        ptcache_update_info(&mut pid, 0);
        assert!(pid.cache.info.contains("points found"), "{}", pid.cache.info);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reset_and_info() {
        let mut pid = soft_pid();
        let mut points = soft_points(0.0);
        assert!(ptcache_write(&mut pid, &mut points, 1));
        ptcache_update_info(&mut pid, 0);
        assert!(pid.cache.info.contains("frames in memory"), "{}", pid.cache.info);
        pid.cache.flag |= cache_flag::OUTDATED;
        let mut reset_ran = false;
        assert!(ptcache_id_reset(
            &mut pid,
            PTCACHE_RESET_OUTDATED,
            1,
            |_| reset_ran = true
        ));
        assert!(reset_ran);
        assert!(!ptcache_id_exist(&pid, 1));
    }

    #[test]
    fn dt_format_and_bake() {
        assert_eq!(ptcache_dt_to_str(5.0), "5s");
        assert_eq!(ptcache_dt_to_str(125.0), "2m 5s");
        assert_eq!(ptcache_dt_to_str(3725.0), "1h 2m 5s");
        let mut pid = soft_pid();
        let mut points = soft_points(0.0);
        let last = ptcache_bake(&mut pid, &mut points, true, 1, |_| true);
        assert_eq!(last, 10);
        assert_ne!(pid.cache.flag & cache_flag::BAKED, 0);
    }
}
