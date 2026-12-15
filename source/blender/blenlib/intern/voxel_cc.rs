//! Rust port of upstream Blender file `source/blender/blenlib/intern/voxel.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/voxel.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 87;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Voxel grid sampling: trilinear interpolation over a dense float grid
//! with coordinates in [0, 1] mapped to voxel centers, clamped at the
//! borders.

/// Flat index of voxel (x, y, z) (`BLI_VOXEL_INDEX`).
pub fn voxel_index(x: usize, y: usize, z: usize, res: [usize; 3]) -> usize {
    x + y * res[0] + z * res[0] * res[1]
}

/// Clamped voxel fetch (upstream `D` helper).
pub fn voxel_fetch(data: &[f32], res: [i32; 3], x: i32, y: i32, z: i32) -> f32 {
    let x = x.clamp(0, res[0] - 1) as usize;
    let y = y.clamp(0, res[1] - 1) as usize;
    let z = z.clamp(0, res[2] - 1) as usize;
    data[voxel_index(x, y, z, [res[0] as usize, res[1] as usize, res[2] as usize])]
}

/// Highest integer <= x (`FLOORI`).
fn floori(x: f32) -> i32 {
    let r = x as i32;
    if x >= 0.0 || r as f32 == x { r } else { r - 1 }
}

fn clamp_i64(a: i32, b: i32, c: i32) -> i64 {
    if a < b {
        b as i64
    } else if a > c {
        c as i64
    } else {
        a as i64
    }
}

/// Trilinear sample at normalized coordinates `co`
/// (`BLI_voxel_sample_trilinear`). Empty data samples as 0, like a null
/// pointer upstream.
pub fn bli_voxel_sample_trilinear(data: &[f32], res: [i32; 3], co: [f32; 3]) -> f32 {
    if data.is_empty() {
        return 0.0;
    }
    let xf = co[0] * res[0] as f32 - 0.5;
    let yf = co[1] * res[1] as f32 - 0.5;
    let zf = co[2] * res[2] as f32 - 0.5;
    let (x, y, z) = (floori(xf), floori(yf), floori(zf));
    let xc = [clamp_i64(x, 0, res[0] - 1), clamp_i64(x + 1, 0, res[0] - 1)];
    let yc = [
        clamp_i64(y, 0, res[1] - 1) * res[0] as i64,
        clamp_i64(y + 1, 0, res[1] - 1) * res[0] as i64,
    ];
    let zc = [
        clamp_i64(z, 0, res[2] - 1) * res[0] as i64 * res[1] as i64,
        clamp_i64(z + 1, 0, res[2] - 1) * res[0] as i64 * res[1] as i64,
    ];
    let (dx, dy, dz) = (xf - x as f32, yf - y as f32, zf - z as f32);
    let u = [1.0 - dx, dx];
    let v = [1.0 - dy, dy];
    let w = [1.0 - dz, dz];
    let at = |i: usize, j: usize, k: usize| data[(xc[i] + yc[j] + zc[k]) as usize];
    w[0] * (v[0] * (u[0] * at(0, 0, 0) + u[1] * at(1, 0, 0))
        + v[1] * (u[0] * at(0, 1, 0) + u[1] * at(1, 1, 0)))
        + w[1]
            * (v[0] * (u[0] * at(0, 0, 1) + u[1] * at(1, 0, 1))
                + v[1] * (u[0] * at(0, 1, 1) + u[1] * at(1, 1, 1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trilinear_gradient() {
        // 2x2x2 grid, value = x + 2y + 4z at voxel centers.
        let mut data = vec![0.0f32; 8];
        for z in 0..2 {
            for y in 0..2 {
                for x in 0..2 {
                    data[voxel_index(x, y, z, [2, 2, 2])] = (x + 2 * y + 4 * z) as f32;
                }
            }
        }
        // Center of the grid averages all corners: 3.5.
        assert_eq!(bli_voxel_sample_trilinear(&data, [2, 2, 2], [0.5, 0.5, 0.5]), 3.5);
        // Voxel centers reproduce values.
        assert_eq!(bli_voxel_sample_trilinear(&data, [2, 2, 2], [0.25, 0.25, 0.25]), 0.0);
        assert_eq!(bli_voxel_sample_trilinear(&data, [2, 2, 2], [0.75, 0.75, 0.75]), 7.0);
        // Outside clamps to the border.
        assert_eq!(bli_voxel_sample_trilinear(&data, [2, 2, 2], [-1.0, 0.25, 0.25]), 0.0);
        assert_eq!(bli_voxel_sample_trilinear(&[], [2, 2, 2], [0.5, 0.5, 0.5]), 0.0);
    }
}
