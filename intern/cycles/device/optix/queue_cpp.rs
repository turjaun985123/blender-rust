//! Rust port of `intern/cycles/device/optix/queue.cpp`: OptiX queue
//! execution — deciding which kernels launch through OptiX (ray
//! tracing) versus plain CUDA, and recording launches with their
//! shader binding table / launch-parameter state as descriptors.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/optix/queue.cpp";
pub const ORIGINAL_LINES: u32 = 231;
pub const STATUS: &str = "written";

/// Kernels that trace rays and therefore launch via OptiX when hardware
/// ray tracing is active; everything else runs as a CUDA kernel.
pub const OPTIX_KERNELS: [&str; 6] = [
    "integrator_intersect_closest",
    "integrator_intersect_shadow",
    "integrator_intersect_subsurface",
    "integrator_intersect_volume_stack",
    "integrator_intersect_next_kernel",
    "bake_intersect",
];

pub fn is_optix_specific_kernel(kernel: &str) -> bool {
    OPTIX_KERNELS.contains(&kernel)
}

/// Which launch path a kernel takes on this queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchPath {
    Optix,
    Cuda,
}

pub fn launch_path(kernel: &str, hardware_raytracing: bool) -> LaunchPath {
    if hardware_raytracing && is_optix_specific_kernel(kernel) {
        LaunchPath::Optix
    } else {
        LaunchPath::Cuda
    }
}

/// One recorded launch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchRecord {
    pub kernel: String,
    pub work_size: i32,
    pub path: LaunchPath,
    /// Launch dimensions for OptiX (width, height, depth); CUDA launches
    /// record (work_size, 1, 1).
    pub dimensions: (u32, u32, u32),
}

/// OptiX launch dimensions: work is spread over a 2D grid capped per
/// dimension, depth always 1 for path tracing launches.
pub fn optix_launch_dimensions(work_size: i32) -> (u32, u32, u32) {
    if work_size <= 0 {
        return (0, 0, 0);
    }
    let max_dim: u32 = 1 << 30;
    let width = (work_size as u32).min(max_dim);
    let height = (work_size as u32).div_ceil(width.max(1));
    (width, height, 1)
}

/// Queue state: device, hardware-raytracing flag, launch-parameter
/// readiness, and pending/completed launches.
#[derive(Clone, Debug, Default)]
pub struct OptixDeviceQueue {
    pub device_id: String,
    pub hardware_raytracing: bool,
    pub execution_initialised: bool,
    pub launch_params_ready: bool,
    pending: Vec<LaunchRecord>,
    pub completed: Vec<LaunchRecord>,
    pub error: String,
}

impl OptixDeviceQueue {
    pub fn new(device_id: impl Into<String>, hardware_raytracing: bool) -> Self {
        Self { device_id: device_id.into(), hardware_raytracing, ..Self::default() }
    }
    /// Bind launch parameters and mark execution ready; OptiX launches
    /// additionally require the parameter block to be uploaded.
    pub fn init_execution(&mut self) {
        self.execution_initialised = true;
        self.launch_params_ready = true;
    }
    pub fn enqueue(&mut self, kernel: &str, work_size: i32) -> bool {
        if !self.execution_initialised {
            self.error = "OptiX queue used before init_execution".into();
            return false;
        }
        if work_size <= 0 {
            return false;
        }
        let path = launch_path(kernel, self.hardware_raytracing);
        if path == LaunchPath::Optix && !self.launch_params_ready {
            self.error = "OptiX launch parameters not uploaded".into();
            return false;
        }
        let dimensions = match path {
            LaunchPath::Optix => optix_launch_dimensions(work_size),
            LaunchPath::Cuda => (work_size as u32, 1, 1),
        };
        self.pending.push(LaunchRecord {
            kernel: kernel.to_string(),
            work_size,
            path,
            dimensions,
        });
        true
    }
    pub fn synchronize(&mut self) -> bool {
        self.completed.append(&mut self.pending);
        self.error.is_empty()
    }
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
    pub fn optix_launch_count(&self) -> usize {
        self.completed.iter().filter(|r| r.path == LaunchPath::Optix).count()
    }
    pub fn cuda_launch_count(&self) -> usize {
        self.completed.iter().filter(|r| r.path == LaunchPath::Cuda).count()
    }
    /// Toggling hardware ray tracing reroutes intersect kernels.
    pub fn set_hardware_raytracing(&mut self, enabled: bool) {
        self.hardware_raytracing = enabled;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routing_decision() {
        assert!(is_optix_specific_kernel("integrator_intersect_closest"));
        assert!(!is_optix_specific_kernel("integrator_shade_surface"));
        assert_eq!(launch_path("integrator_intersect_shadow", true), LaunchPath::Optix);
        assert_eq!(launch_path("integrator_intersect_shadow", false), LaunchPath::Cuda);
        assert_eq!(launch_path("integrator_shade_surface", true), LaunchPath::Cuda);
    }
    #[test]
    fn enqueue_flow() {
        let mut q = OptixDeviceQueue::new("OPTIX_0", true);
        assert!(!q.enqueue("integrator_intersect_closest", 100));
        q.init_execution();
        assert!(q.enqueue("integrator_intersect_closest", 100));
        assert!(q.enqueue("integrator_shade_surface", 100));
        assert!(!q.enqueue("integrator_shade_surface", 0));
        assert!(q.synchronize());
        assert_eq!(q.optix_launch_count(), 1);
        assert_eq!(q.cuda_launch_count(), 1);
        assert_eq!(optix_launch_dimensions(0), (0, 0, 0));
    }
}
