//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_cpu_processor.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_cpu_processor.hh";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: OCIO CPU processor replaced by closure";

use std::sync::Arc;
pub type PixelFn = Arc<dyn Fn(&mut [f32; 4]) + Send + Sync>;
#[derive(Clone)]
pub struct LibOcioCpuProcessor { pub noop: bool, pub func: PixelFn }
impl LibOcioCpuProcessor {
    pub fn new(noop: bool, func: PixelFn) -> Self { Self { noop, func } }
    pub fn identity() -> Self { Self::new(true, Arc::new(|_| {})) }
    pub fn is_noop(&self) -> bool { self.noop }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn identity() { assert!(LibOcioCpuProcessor::identity().is_noop()); }
}
