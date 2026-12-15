//! Interface for the libswscale context cache: get a context for a
//! size/format/range/colorspace combination, release it back to the
//! pool, and shut the cache down.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/ffmpeg_swscale.hh";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

/// Opaque swscale context handle (parameters it was created with).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwsContext {
    pub id: u64,
    pub src_width: i32,
    pub src_height: i32,
    pub src_format: i32,
    pub src_full_range: bool,
    /// -1 for defaults, otherwise an AVColorSpace value.
    pub src_color_space: i32,
    pub dst_width: i32,
    pub dst_height: i32,
    pub dst_format: i32,
    pub dst_full_range: bool,
    pub dst_color_space: i32,
    pub flags: i32,
    pub threads: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwscaleParams {
    pub src_width: i32,
    pub src_height: i32,
    pub src_format: i32,
    pub src_full_range: bool,
    pub src_color_space: i32,
    pub dst_width: i32,
    pub dst_height: i32,
    pub dst_format: i32,
    pub dst_full_range: bool,
    pub dst_color_space: i32,
    pub flags: i32,
}
impl SwscaleParams {
    pub fn matches(&self, ctx: &SwsContext) -> bool {
        self.src_width == ctx.src_width
            && self.src_height == ctx.src_height
            && self.src_format == ctx.src_format
            && self.src_full_range == ctx.src_full_range
            && self.src_color_space == ctx.src_color_space
            && self.dst_width == ctx.dst_width
            && self.dst_height == ctx.dst_height
            && self.dst_format == ctx.dst_format
            && self.dst_full_range == ctx.dst_full_range
            && self.dst_color_space == ctx.dst_color_space
            && self.flags == ctx.flags
    }
}

pub trait SwscaleCache {
    /// Get a context; release it with `release_context` when done.
    fn get_context(&mut self, params: SwscaleParams) -> Option<SwsContext>;
    fn release_context(&mut self, ctx: &SwsContext);
    fn exit(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_match() {
        let params = SwscaleParams {
            src_width: 1920, src_height: 1080, src_format: 0,
            src_full_range: false, src_color_space: -1,
            dst_width: 960, dst_height: 540, dst_format: 26,
            dst_full_range: true, dst_color_space: -1, flags: 2,
        };
        let ctx = SwsContext {
            id: 1, src_width: 1920, src_height: 1080, src_format: 0,
            src_full_range: false, src_color_space: -1,
            dst_width: 960, dst_height: 540, dst_format: 26,
            dst_full_range: true, dst_color_space: -1, flags: 2, threads: 4,
        };
        assert!(params.matches(&ctx));
    }
}
