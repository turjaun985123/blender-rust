//! Rust port of `intern/cycles/device/hiprt/queue.cpp`: HIP-RT
//! enqueue — non-intersection kernels delegate to the HIP queue,
//! intersection kernels launch at a fixed group size with a
//! just-in-time grown global traversal-stack buffer.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/hiprt/queue.cpp";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written";

pub const HIPRT_THREAD_STACK_SIZE: u32 = 64;
pub const HIPRT_THREAD_GROUP_SIZE: i32 = 256;

/// Intersection kernels take the HIP-RT launch path.
pub const INTERSECTION_KERNELS: [&str; 7] = [
    "integrator_intersect_closest",
    "integrator_intersect_shadow",
    "integrator_intersect_subsurface",
    "integrator_intersect_volume_stack",
    "integrator_intersect_dedicated_light",
    "integrator_intersect_mnee",
    "integrator_shade_surface_raytrace",
];

pub fn kernel_has_intersection(kernel_name: &str) -> bool {
    INTERSECTION_KERNELS.contains(&kernel_name)
}

/// Concurrent states given a memory budget: each state also carries
/// its global traversal stack.
pub fn num_concurrent_states(state_size: usize, memory_budget: usize) -> usize {
    let effective = state_size + HIPRT_THREAD_STACK_SIZE as usize * 4;
    if effective == 0 {
        return 0;
    }
    memory_budget / effective
}

/// Global stack buffer state: data handle and stack count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlobalStackBuffer {
    pub stack_data: u64,
    pub stack_count: i32,
}

#[derive(Clone, Debug, Default)]
pub struct HiprtDeviceQueue {
    pub stream: u64,
    pub device_has_error: bool,
    pub stack_buffer: GlobalStackBuffer,
    pub actions: Vec<String>,
    pub errors: Vec<String>,
}

impl HiprtDeviceQueue {
    pub fn new(stream: u64) -> Self {
        Self { stream, ..Self::default() }
    }

    pub fn synchronize(&mut self) -> bool {
        if self.device_has_error {
            return false;
        }
        self.actions.push("hipStreamSynchronize".into());
        true
    }

    /// Enqueue a kernel. `create_stack_buffer` stands in for
    /// `hiprtCreateGlobalStackBuffer` (result code, data handle).
    pub fn enqueue(
        &mut self,
        kernel_name: &str,
        work_size: i32,
        create_stack_buffer: impl Fn(i32) -> (i32, u64),
    ) -> bool {
        if self.device_has_error {
            return false;
        }
        if !kernel_has_intersection(kernel_name) {
            self.actions.push(format!("HIPDeviceQueue::enqueue({kernel_name}, {work_size})"));
            return true;
        }
        let num_threads_per_block = HIPRT_THREAD_GROUP_SIZE;
        let num_blocks = (work_size + num_threads_per_block - 1) / num_threads_per_block;
        let num_stacks = num_blocks * num_threads_per_block;

        // Grow the stack buffer just in time; its size is only known
        // at launch. Replacing it waits for kernels still using it.
        if self.stack_buffer.stack_data == 0 || self.stack_buffer.stack_count < num_stacks {
            if self.stack_buffer.stack_data != 0 {
                if !self.synchronize() {
                    return false;
                }
                self.actions.push("hiprtDestroyGlobalStackBuffer".into());
                self.stack_buffer = GlobalStackBuffer::default();
            }
            self.actions.push(format!(
                "hiprtCreateGlobalStackBuffer(global, integer, entry_size={HIPRT_THREAD_STACK_SIZE}, count={num_stacks})"
            ));
            let (result, data) = create_stack_buffer(num_stacks);
            if result != 0 {
                self.errors.push("Failed to create hiprt Global Stack Buffer".into());
                return false;
            }
            self.stack_buffer = GlobalStackBuffer { stack_data: data, stack_count: num_stacks };
        }

        self.actions.push(format!(
            "hipModuleLaunchKernel({kernel_name}, blocks={num_blocks}, threads={num_threads_per_block}, shared=0, args+=HIPRT_GLOBAL_STACK)"
        ));
        !self.device_has_error
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concurrent_states_include_stack() {
        assert_eq!(num_concurrent_states(744, 1000 * 1000), 1000);
        assert_eq!(num_concurrent_states(0, 255), 0);
    }
    #[test]
    fn enqueue_paths() {
        let mut q = HiprtDeviceQueue::new(1);
        assert!(q.enqueue("integrator_shade_surface", 100, |_| (0, 1)));
        assert!(q.actions[0].contains("HIPDeviceQueue::enqueue"));
        assert!(q.enqueue("integrator_intersect_closest", 1000, |_| (0, 9)));
        assert_eq!(q.stack_buffer.stack_count, 1024);
        // Smaller launch reuses the buffer.
        let before = q.actions.len();
        assert!(q.enqueue("integrator_intersect_shadow", 10, |_| (0, 10)));
        assert_eq!(q.actions.len(), before + 1);
        // Larger launch synchronises, destroys, recreates.
        assert!(q.enqueue("integrator_intersect_closest", 100_000, |_| (0, 11)));
        assert!(q.actions.iter().any(|a| a == "hiprtDestroyGlobalStackBuffer"));
        assert_eq!(q.stack_buffer.stack_data, 11);
    }
    #[test]
    fn stack_failure_and_error() {
        let mut q = HiprtDeviceQueue::new(1);
        assert!(!q.enqueue("integrator_intersect_closest", 10, |_| (1, 0)));
        assert_eq!(q.errors.len(), 1);
        q.device_has_error = true;
        assert!(!q.enqueue("integrator_reset", 10, |_| (0, 1)));
    }
}
