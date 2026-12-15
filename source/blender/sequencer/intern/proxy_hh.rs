//! Rust port of upstream Blender file `source/blender/sequencer/intern/proxy.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/proxy.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

//! Declarations for proxy fetch/build helpers (see proxy_cc).

/// FILE_MAXDIR (768) * 2 + FILE_MAXFILE (256) upstream.
pub const PROXY_MAXFILE: usize = 2 * 768 + 256;
pub const SEQ_STORAGE_PROXY_NONE: u8 = 0;
pub const SEQ_STORAGE_PROXY_CUSTOM_FILE: u8 = 1 << 1;
pub const SEQ_STORAGE_PROXY_CUSTOM_DIR: u8 = 1 << 2;
pub const SEQ_PROXY_IMAGE_SIZE_NONE: u16 = 0;
pub const SEQ_PROXY_IMAGE_SIZE_25: u16 = 1 << 0;
pub const SEQ_PROXY_IMAGE_SIZE_50: u16 = 1 << 1;
pub const SEQ_PROXY_IMAGE_SIZE_75: u16 = 1 << 2;
pub const SEQ_PROXY_IMAGE_SIZE_100: u16 = 1 << 3;
pub const SEQ_PROXY_SKIP_EXISTING: u16 = 1;

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub byte_pixels: Vec<u8>,
}
#[derive(Clone, Debug, Default)]
pub struct Editing {
    pub proxy_dir: String,
    pub proxy_storage: u32,
}
#[derive(Clone, Debug, Default)]
pub struct MovieReader {
    pub filepath: String,
    pub custom_proxy_dir: String,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub has_proxy: bool,
    pub proxy_anim_open: bool,
}
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub use_proxies: bool,
    pub preview_render_size: i32,
    pub view_id: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProxyOp {
    Fetch,
    GetCustomFileFilepath,
    GetCustomDir,
    FreeStripProxy,
    IndexDirSet,
}
pub const PROXY_OPS: [ProxyOp; 5] = [
    ProxyOp::Fetch,
    ProxyOp::GetCustomFileFilepath,
    ProxyOp::GetCustomDir,
    ProxyOp::FreeStripProxy,
    ProxyOp::IndexDirSet,
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants_match_dna() {
        assert_eq!(PROXY_MAXFILE, 1792);
        assert_eq!(SEQ_PROXY_IMAGE_SIZE_100, 8);
        assert_eq!(SEQ_STORAGE_PROXY_CUSTOM_FILE, 2);
    }
}
