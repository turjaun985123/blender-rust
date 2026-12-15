//! Rust port of upstream Blender file `source/blender/blenlib/BLI_voxel.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Voxel grid indexing and trilinear sampling. The declared sampler is
//! implemented here (upstream defines it in `intern/voxel.cc`).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_voxel.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 22;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Linear index of voxel `(x, y, z)` in a grid of resolution `res`
/// (`BLI_VOXEL_INDEX` macro): x fastest, then y, then z, in 64-bit.
pub fn bli_voxel_index(x: i64, y: i64, z: i64, res: [i32; 3]) -> i64 {
    x + y * res[0] as i64 + z * res[0] as i64 * res[1] as i64
}

/// Trilinear sample of a voxel grid (`BLI_voxel_sample_trilinear`).
/// `co` is in the unit cube (0.0..=1.0 per axis, cell centres at
/// `(i + 0.5) / res`); coordinates outside clamp to the edge voxels.
/// Empty data samples as 0.0, matching upstream's null-data case.
/// `data` must hold at least `res[0]*res[1]*res[2]` values.
pub fn bli_voxel_sample_trilinear(data: &[f32], res: [i32; 3], co: [f32; 3]) -> f32 {
    if data.is_empty() || res.iter().any(|&r| r <= 0) {
        return 0.0;
    }
    // Position in voxel-centre space, and its integer corner.
    let f = [
        co[0] * res[0] as f32 - 0.5,
        co[1] * res[1] as f32 - 0.5,
        co[2] * res[2] as f32 - 0.5,
    ];
    let base = [f[0].floor() as i32, f[1].floor() as i32, f[2].floor() as i32];
    let frac = [f[0] - base[0] as f32, f[1] - base[1] as f32, f[2] - base[2] as f32];

    // Clamped corner indices per axis (edge replication).
    let corner = |axis: usize, offset: i32| -> i64 {
        (base[axis] + offset).clamp(0, res[axis] - 1) as i64
    };
    let at = |dx: i32, dy: i32, dz: i32| -> f32 {
        let idx = bli_voxel_index(corner(0, dx), corner(1, dy), corner(2, dz), res);
        data[idx as usize]
    };
    let lerp = |a: f32, b: f32, t: f32| a * (1.0 - t) + b * t;
    let x00 = lerp(at(0, 0, 0), at(1, 0, 0), frac[0]);
    let x10 = lerp(at(0, 1, 0), at(1, 1, 0), frac[0]);
    let x01 = lerp(at(0, 0, 1), at(1, 0, 1), frac[0]);
    let x11 = lerp(at(0, 1, 1), at(1, 1, 1), frac[0]);
    lerp(lerp(x00, x10, frac[1]), lerp(x01, x11, frac[1]), frac[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn index_and_trilinear() {
        assert_eq!(bli_voxel_index(1, 2, 3, [4, 5, 6]), 1 + 2 * 4 + 3 * 4 * 5);
        // 2x1x1 grid: values 0 and 10, centres at x=0.25 and 0.75.
        let data = [0.0f32, 10.0];
        let res = [2, 1, 1];
        assert_eq!(bli_voxel_sample_trilinear(&data, res, [0.25, 0.5, 0.5]), 0.0);
        assert_eq!(bli_voxel_sample_trilinear(&data, res, [0.75, 0.5, 0.5]), 10.0);
        assert_eq!(bli_voxel_sample_trilinear(&data, res, [0.5, 0.5, 0.5]), 5.0);
        // Outside the cube clamps to the edge voxel.
        assert_eq!(bli_voxel_sample_trilinear(&data, res, [0.0, 0.5, 0.5]), 0.0);
        assert_eq!(bli_voxel_sample_trilinear(&data, res, [1.0, 0.5, 0.5]), 10.0);
        assert_eq!(bli_voxel_sample_trilinear(&[], res, [0.5, 0.5, 0.5]), 0.0);
        // Uniform grid samples uniformly anywhere.
        let uni = [3.0f32; 8];
        assert_eq!(bli_voxel_sample_trilinear(&uni, [2, 2, 2], [0.3, 0.6, 0.9]), 3.0);
    }
}
