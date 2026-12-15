//! Internal imbuf header: platform includes and default DPI.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/imbuf.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";
pub const IMB_DPI_DEFAULT: f64 = 72.0;
/// `O_BINARY`: 0 on POSIX; Rust files are always binary.
pub const O_BINARY: i32 = if cfg!(windows) { 0x8000 } else { 0 };
pub fn default_ppm() -> f64 { IMB_DPI_DEFAULT / 0.0254 }
#[cfg(test)] mod tests { use super::*;
    #[test] fn dpi(){ assert_eq!(IMB_DPI_DEFAULT,72.0);
        assert!((default_ppm()-2834.645669).abs()<1e-3); } }
