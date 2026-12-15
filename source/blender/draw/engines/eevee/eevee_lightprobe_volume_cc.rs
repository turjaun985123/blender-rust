//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightprobe_volume.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightprobe_volume.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1506;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU surfel rasterization, ray/cluster/propagation and irradiance capture passes omitted; brick allocation, surfel CPU model, atlas sizing and readback packing mirrored";

pub const ATLAS_COL_COUNT_MIN: u32 = 16;
pub const ATLAS_COL_COUNT_MAX: u32 = 16384;
/// Texels per brick edge in the irradiance atlas.
pub const BRICK_EXTENT: u32 = 4;

/// Atlas extent for `brick_count` bricks: near-square layout with
/// column count clamped to the original bounds.
pub fn atlas_extent(brick_count: u32) -> [u32; 2] {
    if brick_count == 0 { return [0, 0]; }
    let cols = (brick_count as f32).sqrt().ceil() as u32;
    let cols = cols.clamp(ATLAS_COL_COUNT_MIN, ATLAS_COL_COUNT_MAX)
        .next_power_of_two().min(ATLAS_COL_COUNT_MAX);
    let rows = brick_count.div_ceil(cols).next_power_of_two();
    [cols * BRICK_EXTENT, rows * BRICK_EXTENT]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Brick { pub atlas_coord: [u32; 2], pub allocated: bool }
pub fn brick_pack(b: &Brick) -> u32 {
    (b.atlas_coord[0] & 0xFFFF) | ((b.atlas_coord[1] & 0xFFFF) << 16)
}

/// Free-list brick allocator over the atlas grid.
#[derive(Debug, Clone, Default)]
pub struct BrickAllocator {
    pub bricks: Vec<Brick>,
    pub cols: u32,
}
impl BrickAllocator {
    pub fn new(capacity: u32) -> Self {
        let extent = atlas_extent(capacity.max(1));
        let cols = (extent[0] / BRICK_EXTENT).max(1);
        let bricks = (0..capacity).map(|i| Brick {
            atlas_coord: [(i % cols) * BRICK_EXTENT, (i / cols) * BRICK_EXTENT],
            allocated: false }).collect();
        Self { bricks, cols }
    }
    /// `bricks_alloc`: reserve `count` consecutive bricks, returns
    /// the first index (grid brick_offset) or None if exhausted.
    pub fn bricks_alloc(&mut self, count: usize) -> Option<usize> {
        if count == 0 { return Some(0); }
        let mut run_start = 0usize;
        let mut run = 0usize;
        for i in 0..self.bricks.len() {
            if self.bricks[i].allocated { run = 0; run_start = i + 1; }
            else {
                run += 1;
                if run == count {
                    for b in &mut self.bricks[run_start..run_start + count] {
                        b.allocated = true;
                    }
                    return Some(run_start);
                }
            }
        }
        None
    }
    pub fn bricks_free(&mut self, offset: usize, count: usize) {
        for b in self.bricks.iter_mut().skip(offset).take(count) {
            b.allocated = false;
        }
    }
    pub fn allocated_count(&self) -> usize {
        self.bricks.iter().filter(|b| b.allocated).count()
    }
}

/// Grid descriptor synced from a volume probe object.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridInfo {
    pub size: [i32; 3],
    pub brick_offset: i32,
    pub normal_bias: f32, pub view_bias: f32, pub facing_bias: f32,
}
impl GridInfo {
    pub fn brick_count(&self) -> i64 {
        // Padded by one brick on each side for border sampling.
        self.size.iter().map(|&v| (v.max(0) + 2) as i64).product()
    }
    pub fn sample_count(&self) -> i64 {
        self.size.iter().map(|&v| v.max(0) as i64).product()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surfel {
    pub position: [f32; 3], pub normal: [f32; 3],
    pub albedo: [f32; 3], pub radiance: [f32; 3],
    pub cluster_id: i32, pub ray_distance: f32,
}
impl Default for Surfel {
    fn default() -> Self {
        Self { position: [0.0; 3], normal: [0.0, 0.0, 1.0], albedo: [0.0; 3],
               radiance: [0.0; 3], cluster_id: -1, ray_distance: 0.0 }
    }
}

/// `clusters_build` CPU core: assign surfels to a coarse voxel grid.
pub fn clusters_build(surfels: &mut [Surfel], cell_size: f32) -> usize {
    let cell = cell_size.max(1e-6);
    let mut keys: Vec<[i32; 3]> = Vec::new();
    for s in surfels.iter_mut() {
        let key = [ (s.position[0] / cell).floor() as i32,
                    (s.position[1] / cell).floor() as i32,
                    (s.position[2] / cell).floor() as i32 ];
        s.cluster_id = match keys.iter().position(|k| *k == key) {
            Some(i) => i as i32,
            None => { keys.push(key); (keys.len() - 1) as i32 }
        };
    }
    keys.len()
}

/// `propagate_light` CPU core: one bounce, radiance scaled by albedo.
pub fn propagate_light(surfels: &mut [Surfel], incoming: [f32; 3]) {
    for s in surfels.iter_mut() {
        for c in 0..3 { s.radiance[c] += incoming[c] * s.albedo[c]; }
    }
}

/// Sort surfels along a ray direction (ray list build ordering).
pub fn sort_along_ray(surfels: &mut [Surfel], origin: [f32; 3], dir: [f32; 3]) {
    for s in surfels.iter_mut() {
        s.ray_distance = (s.position[0]-origin[0]) * dir[0]
            + (s.position[1]-origin[1]) * dir[1]
            + (s.position[2]-origin[2]) * dir[2];
    }
    surfels.sort_by(|a, b| a.ray_distance.partial_cmp(&b.ray_distance)
        .unwrap_or(core::cmp::Ordering::Equal));
}

/// Ordered-int-bits float encoding used for atomic scene bounds.
pub fn ordered_int_bits_to_float(bits: i32) -> f32 {
    let flipped = if bits < 0 { bits ^ 0x7FFF_FFFF } else { bits };
    f32::from_bits(flipped as u32)
}
pub fn float_to_ordered_int_bits(v: f32) -> i32 {
    let bits = v.to_bits() as i32;
    if bits < 0 { bits ^ 0x7FFF_FFFF } else { bits }
}

/// Virtual offset: push a grid sample away from nearby surfaces.
pub fn virtual_offset(sample: [f32; 3], nearest_surface: [f32; 3],
                      min_distance: f32, max_offset: f32) -> [f32; 3] {
    let d = [sample[0]-nearest_surface[0], sample[1]-nearest_surface[1],
             sample[2]-nearest_surface[2]];
    let dist = (d[0]*d[0] + d[1]*d[1] + d[2]*d[2]).sqrt();
    if dist >= min_distance || dist <= 0.0 { return [0.0; 3]; }
    let push = (min_distance - dist).min(max_offset);
    [d[0]/dist*push, d[1]/dist*push, d[2]/dist*push]
}

/// Packed readback: L0 irradiance + validity into RGBA halves is
/// GPU-side; CPU mirror packs float4 samples to bytes (clamped).
pub fn read_result_packed(samples: &[[f32; 4]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(samples.len() * 4);
    for s in samples {
        for c in s { out.push((c.clamp(0.0, 1.0) * 255.0).round() as u8); }
    }
    out
}
pub fn read_result_unpacked(bytes: &[u8]) -> Vec<[f32; 4]> {
    bytes.chunks_exact(4).map(|c| [c[0] as f32/255.0, c[1] as f32/255.0,
                                    c[2] as f32/255.0, c[3] as f32/255.0]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brick_alloc_free() {
        let mut a = BrickAllocator::new(64);
        let first = a.bricks_alloc(10).unwrap();
        let second = a.bricks_alloc(10).unwrap();
        assert_eq!((first, second), (0, 10));
        a.bricks_free(first, 10);
        assert_eq!(a.bricks_alloc(5), Some(0));
        assert_eq!(a.allocated_count(), 15);
        assert!(a.bricks_alloc(1000).is_none());
    }
    #[test]
    fn atlas_and_clusters() {
        let e = atlas_extent(100);
        assert!(e[0] >= ATLAS_COL_COUNT_MIN * BRICK_EXTENT);
        let mut surfels = vec![Surfel::default(); 3];
        surfels[1].position = [10.0, 0.0, 0.0];
        surfels[2].position = [10.5, 0.0, 0.0];
        assert_eq!(clusters_build(&mut surfels, 1.0), 2);
    }
    #[test]
    fn ordered_bits_roundtrip() {
        for v in [-3.5f32, 0.0, 2.25] {
            assert_eq!(ordered_int_bits_to_float(float_to_ordered_int_bits(v)), v);
        }
        assert!(float_to_ordered_int_bits(-1.0) < float_to_ordered_int_bits(1.0));
    }
}
