//! Rust port of `intern/cycles/integrator/denoiser_oidn_gpu.h`:
//! declaration of the GPU OpenImageDenoise denoiser.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_oidn_gpu.h";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written-partial: OIDN handles/device pointers are stand-ins";

/// Initial OIDN filter memory limit (MB), halved on out-of-memory retries.
pub const INITIAL_MAX_MEM_MB: i32 = 768;
pub const MIN_MAX_MEM_MB: i32 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecMode { Sync, Async }

/// One filter image binding as passed to OIDN.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterPassBinding {
    pub name: String,
    pub format: String,
    pub width: i32,
    pub height: i32,
    pub offset_bytes: usize,
    pub pixel_stride_bytes: usize,
    pub row_stride_bytes: usize,
    pub shared_metal_buffer: bool,
}
impl FilterPassBinding {
    pub fn new(name: &str, width: i32, height: i32, offset_floats: i32,
               pass_stride_floats: i32, stride_pixels: i32,
               metal: bool) -> Self {
        Self {
            name: name.to_string(),
            format: "float3".to_string(),
            width, height,
            offset_bytes: (offset_floats.max(0) as usize) * 4,
            pixel_stride_bytes: (pass_stride_floats.max(0) as usize) * 4,
            row_stride_bytes: (stride_pixels.max(0) as usize)
                * (pass_stride_floats.max(0) as usize) * 4,
            shared_metal_buffer: metal,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OidnDenoiserGpu {
    pub max_mem_mb: i32,
    pub has_device: bool,
    pub has_filter: bool,
}
impl Default for OidnDenoiserGpu {
    fn default() -> Self {
        Self { max_mem_mb: INITIAL_MAX_MEM_MB, has_device: false, has_filter: false }
    }
}
impl OidnDenoiserGpu {
    /// Halve the memory limit after an OOM; false when below the floor.
    pub fn reduce_max_mem(&mut self) -> bool {
        if self.max_mem_mb < MIN_MAX_MEM_MB { return false; }
        self.max_mem_mb /= 2;
        true
    }
    pub fn interface() -> &'static [&'static str] {
        &["is_device_supported", "denoise_create_if_needed",
          "denoise_configure_if_needed", "denoise_run",
          "commit_and_execute_filter", "set_filter_pass"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mem_halving_and_binding_strides() {
        let mut d = OidnDenoiserGpu::default();
        assert_eq!(d.max_mem_mb, 768);
        assert!(d.reduce_max_mem());
        assert_eq!(d.max_mem_mb, 384);
        assert!(d.reduce_max_mem());
        assert_eq!(d.max_mem_mb, 192);
        assert!(!d.reduce_max_mem());
        let b = FilterPassBinding::new("color", 8, 4, 3, 20, 8, false);
        assert_eq!(b.offset_bytes, 12);
        assert_eq!(b.pixel_stride_bytes, 80);
        assert_eq!(b.row_stride_bytes, 640);
    }
}
