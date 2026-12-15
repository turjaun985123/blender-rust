//! Rust port of upstream Blender file `intern/cycles/test/integrator_tile_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/integrator_tile_test.cpp";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

//! tile_calculate_best_size (integrator/tile.cpp).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileSize { pub width: i32, pub height: i32, pub num_samples: i32 }
impl TileSize { pub fn new(w: i32, h: i32, n: i32) -> Self { Self { width: w, height: h, num_samples: n } } }
fn round_down_to_power_of_two(x: i32) -> i32 {
    if x <= 0 { return 0; }
    1 << (31 - x.leading_zeros())
}
fn round_up_to_power_of_two(x: i32) -> i32 {
    if x <= 1 { return 1; }
    1 << (32 - (x - 1).leading_zeros())
}
pub fn tile_calculate_best_size(accel_rt: bool, image: (i32, i32), num_samples: i32,
                                max_num_path_states: i32, scrambling_distance: f32) -> TileSize {
    if max_num_path_states == 1 { return TileSize::new(1, 1, 1); }
    let num_pixels = image.0 as i64 * image.1 as i64;
    if max_num_path_states as i64 >= num_pixels * num_samples as i64 {
        return TileSize::new(image.0, image.1, num_samples);
    }
    let per_sample = max_num_path_states / num_samples;
    let (width, height) = if scrambling_distance < 0.9 && accel_rt {
        let w = image.0.min(max_num_path_states);
        (w, image.1.min((max_num_path_states / w).max(1)))
    } else if per_sample != 0 {
        let w = round_down_to_power_of_two((per_sample as f64).sqrt().round() as i32);
        (w, w)
    } else {
        (1, 1)
    };
    let samples = if num_samples == 1 {
        1
    } else {
        let s = round_up_to_power_of_two(((num_samples / 2) as f64).sqrt().round() as i32)
            .min(num_samples);
        s.min(max_num_path_states / (width * height))
    };
    debug_assert!(width >= 1 && height >= 1 && samples >= 1);
    debug_assert!(width * height * samples <= max_num_path_states);
    TileSize::new(width, height, samples)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn basic() {
        assert_eq!(tile_calculate_best_size(false, (1920,1080), 1, 1, 1.0), TileSize::new(1,1,1));
        assert_eq!(tile_calculate_best_size(false, (1920,1080), 100, 1, 1.0), TileSize::new(1,1,1));
        assert_eq!(tile_calculate_best_size(false, (1920,1080), 1, 1920*1080, 1.0),
                   TileSize::new(1920,1080,1));
        assert_eq!(tile_calculate_best_size(false, (1920,1080), 100, 1920*1080*100, 1.0),
                   TileSize::new(1920,1080,100));
    }
    #[test] fn extreme() {
        assert_eq!(tile_calculate_best_size(false, (32,32), 262144, 131072, 1.0), TileSize::new(1,1,512));
        assert_eq!(tile_calculate_best_size(false, (32,32), 1048576, 131072, 1.0), TileSize::new(1,1,1024));
        assert_eq!(tile_calculate_best_size(false, (32,32), 10485760, 131072, 1.0), TileSize::new(1,1,4096));
        assert_eq!(tile_calculate_best_size(false, (32,32), 8192*8192*2, 1024, 1.0), TileSize::new(1,1,1024));
    }
}
