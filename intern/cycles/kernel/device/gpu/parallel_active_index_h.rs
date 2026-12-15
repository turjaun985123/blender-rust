//! Rust port of upstream Blender file `intern/cycles/kernel/device/gpu/parallel_active_index.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/gpu/parallel_active_index.h";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written";

/// Build indices of active states. Models the warp algorithm: per-warp
/// exclusive scan, per-warp counts, block scan of warp counts, then a
/// single atomic reservation of the output range (here `num_indices`).
pub fn gpu_parallel_active_index_array<F: Fn(u32) -> bool>(
    num_states: u32, warp_size: u32, block_size: u32, is_active: F,
    indices: &mut Vec<i32>, num_indices: &mut i32) {
    let warp_size = warp_size.max(1); let block_size = block_size.max(warp_size);
    let num_warps = block_size / warp_size;
    let mut state = 0u32;
    while state < num_states {
        // One block.
        let mut warp_offset = vec![0i32; (num_warps + 1) as usize];
        let mut thread_offsets: Vec<(u32, u32, i32)> = Vec::new(); // state, warp, offset
        for warp in 0..num_warps {
            let mut active_in_warp = 0i32;
            for lane in 0..warp_size {
                let idx = state + warp * warp_size + lane;
                if idx < num_states && is_active(idx) {
                    thread_offsets.push((idx, warp, active_in_warp));
                    active_in_warp += 1;
                }
            }
            warp_offset[warp as usize] = active_in_warp;
        }
        let mut acc = 0;
        for warp in 0..num_warps {
            let n = warp_offset[warp as usize];
            warp_offset[warp as usize] = acc; acc += n;
        }
        if acc > 0 {
            warp_offset[num_warps as usize] = *num_indices;
            *num_indices += acc; // atomic_fetch_and_add
            if indices.len() < *num_indices as usize { indices.resize(*num_indices as usize, -1); }
            for (idx, warp, off) in thread_offsets {
                let pos = warp_offset[num_warps as usize] + warp_offset[warp as usize] + off;
                indices[pos as usize] = idx as i32;
            }
        }
        state += block_size;
    }
}
pub fn active_indices<F: Fn(u32) -> bool>(num_states: u32, is_active: F) -> Vec<i32> {
    let mut indices = Vec::new(); let mut n = 0;
    gpu_parallel_active_index_array(num_states, 32, 512, is_active, &mut indices, &mut n);
    indices.truncate(n as usize); indices
}
/// Queued-kernel predicates used by the integrator queue kernels.
pub fn queued_for(queued_kernel: &[i32], kernel_index: i32) -> Vec<i32> {
    active_indices(queued_kernel.len() as u32, |i| queued_kernel[i as usize] == kernel_index)
}
pub fn terminated(queued_kernel: &[i32]) -> Vec<i32> {
    active_indices(queued_kernel.len() as u32, |i| queued_kernel[i as usize] == 0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn compaction() {
        assert_eq!(active_indices(10, |i| i % 3 == 0), vec![0, 3, 6, 9]);
        assert_eq!(queued_for(&[1, 2, 1, 0], 1), vec![0, 2]);
        assert_eq!(terminated(&[1, 0, 2, 0]), vec![1, 3]);
        assert!(active_indices(0, |_| true).is_empty());
    }
}
