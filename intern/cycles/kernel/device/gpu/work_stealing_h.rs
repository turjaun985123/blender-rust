//! Rust port of upstream Blender file `intern/cycles/kernel/device/gpu/work_stealing.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/gpu/work_stealing.h";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkTile { pub x: u32, pub y: u32, pub w: u32, pub h: u32,
                      pub start_sample: u32, pub num_samples: u32 }
/// Map a global work index to tile pixel and sample. Below the 0.9
/// scrambling threshold threads of one sample stay together; above it
/// threads of one pixel stay together (better on CUDA/OptiX).
pub fn get_work_pixel(tile: &WorkTile, global_work_index: u32, scrambling_distance: f32)
    -> (u32, u32, u32) {
    let (sample_offset, pixel_offset) = if scrambling_distance < 0.9 {
        let tile_pixels = tile.w * tile.h;
        let s = global_work_index / tile_pixels;
        (s, global_work_index - s * tile_pixels)
    } else {
        (global_work_index % tile.num_samples, global_work_index / tile.num_samples)
    };
    let y_offset = pixel_offset / tile.w;
    let x_offset = pixel_offset - y_offset * tile.w;
    (tile.x + x_offset, tile.y + y_offset, tile.start_sample + sample_offset)
}
pub fn total_work(tile: &WorkTile) -> u32 { tile.w * tile.h * tile.num_samples }
/// Inverse mapping, for validation and tile splitting.
pub fn work_index(tile: &WorkTile, x: u32, y: u32, sample: u32, scrambling_distance: f32) -> u32 {
    let pixel_offset = (y - tile.y) * tile.w + (x - tile.x);
    let sample_offset = sample - tile.start_sample;
    if scrambling_distance < 0.9 { sample_offset * tile.w * tile.h + pixel_offset }
    else { pixel_offset * tile.num_samples + sample_offset }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trip_both_modes() {
        let tile = WorkTile { x: 10, y: 20, w: 4, h: 3, start_sample: 5, num_samples: 7 };
        for sd in [0.0f32, 0.95] {
            for i in 0..total_work(&tile) {
                let (x, y, s) = get_work_pixel(&tile, i, sd);
                assert_eq!(work_index(&tile, x, y, s, sd), i);
            }
        }
    }
}
