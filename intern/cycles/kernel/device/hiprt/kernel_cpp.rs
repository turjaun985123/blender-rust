//! Rust port of upstream Blender file `intern/cycles/kernel/device/hiprt/kernel.cpp` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/hiprt/kernel.cpp";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: integrator bodies in integrator headers; HIPRT entry dispatch ported";

/// HIPRT intersection kernels: 1024-thread blocks, state resolved
/// through the optional path index array, global stack bound per thread.
pub const GPU_HIPRT_KERNEL_BLOCK_NUM_THREADS: u32 = 1024;
pub const KERNELS: &[&str] = &["integrator_intersect_closest", "integrator_intersect_shadow", "integrator_intersect_subsurface", "integrator_intersect_volume_stack", "integrator_intersect_dedicated_light", "integrator_shade_surface_raytrace", "integrator_intersect_mnee"];
pub const INCLUDES: &[&str] = &[
    "kernel/device/hip/compat.h", "kernel/device/hip/config.h",
    "kernel/device/hiprt/globals.h", "kernel/device/gpu/image.h",
    "kernel/tables.h", "kernel/integrator/state.h",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HiprtKernel {
    IntersectClosest, IntersectShadow, IntersectSubsurface,
    IntersectVolumeStack, IntersectDedicatedLight, ShadeSurfaceRaytrace, IntersectMnee,
}
impl HiprtKernel {
    pub fn name(self) -> &'static str {
        match self {
            Self::IntersectClosest => "integrator_intersect_closest",
            Self::IntersectShadow => "integrator_intersect_shadow",
            Self::IntersectSubsurface => "integrator_intersect_subsurface",
            Self::IntersectVolumeStack => "integrator_intersect_volume_stack",
            Self::IntersectDedicatedLight => "integrator_intersect_dedicated_light",
            Self::ShadeSurfaceRaytrace => "integrator_shade_surface_raytrace",
            Self::IntersectMnee => "integrator_intersect_mnee",
        }
    }
    pub fn writes_render_buffer(self) -> bool {
        matches!(self, Self::IntersectClosest | Self::ShadeSurfaceRaytrace)
    }
    pub const ALL: [HiprtKernel; 7] = [
        Self::IntersectClosest, Self::IntersectShadow, Self::IntersectSubsurface,
        Self::IntersectVolumeStack, Self::IntersectDedicatedLight,
        Self::ShadeSurfaceRaytrace, Self::IntersectMnee];
}
pub fn dispatch<F: FnMut(HiprtKernel, i32)>(
    kernel: HiprtKernel, path_index_array: Option<&[i32]>, work_size: usize,
    global_ids: &[usize], mut body: F) -> usize {
    let mut ran = 0;
    for &gid in global_ids {
        if gid < work_size {
            let state = path_index_array.map_or(gid as i32, |a| a[gid]);
            body(kernel, state); ran += 1;
        }
    }
    ran
}
pub fn grid_blocks(work_size: u32) -> u32 {
    work_size.div_ceil(GPU_HIPRT_KERNEL_BLOCK_NUM_THREADS)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hiprt_dispatch() {
        assert_eq!(KERNELS.len(), HiprtKernel::ALL.len());
        let mut states = Vec::new();
        let ran = dispatch(HiprtKernel::IntersectShadow, Some(&[5, 6, 7]), 2,
                           &[0, 1, 2], |_, s| states.push(s));
        assert_eq!(ran, 2); assert_eq!(states, vec![5, 6]);
        assert!(HiprtKernel::IntersectClosest.writes_render_buffer());
    }
}
