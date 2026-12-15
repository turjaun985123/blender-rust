//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/utility.cpp`.
//! Upstream commit: 7d892b4e. Definitions of PI/deg2rad/rad2deg/epsilon/epsilon2 and sizes.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/utility.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 24;
/// Conversion status of this file.
pub const STATUS: &str = "written";
pub const STREAM_BUFFER_SIZE: i32 = 10000;
pub const MAX_LEN_FILENAME: i32 = 255;
pub const PI: f64 = 3.1415926535897932384626433832795;
pub const DEG2RAD: f64 = 0.01745329251994329576923690768488;
pub const RAD2DEG: f64 = 57.2957795130823208767981548141052;
pub const EPSILON: f64 = 0.000001;
pub const EPSILON2: f64 = 0.000001 * 0.000001;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn values() {
        assert_eq!(STREAM_BUFFER_SIZE, 10000);
        assert_eq!(MAX_LEN_FILENAME, 255);
        assert!((PI - std::f64::consts::PI).abs() < 1e-15);
        assert_eq!(EPSILON2, EPSILON * EPSILON);
    }
}
