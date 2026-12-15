//! Rust port of upstream Blender file `intern/cycles/kernel/device/gpu/parallel_sorted_index.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/gpu/parallel_sorted_index.h";
pub const ORIGINAL_LINES: u32 = 319;
pub const STATUS: &str = "written";

pub const INACTIVE_KEY: u32 = !0;
/// Bucket pass: count active states per shader-sort key within each
/// partition and turn counts into partition-local offsets. Keys are
/// taken modulo max_shaders, inactive states fall in the extra bucket.
pub fn gpu_parallel_sort_bucket_pass(
    num_states: usize, queued_kernel: &[i32], wanted_kernel: i32,
    sort_key: &[u32], max_shaders: usize, num_partitions: usize)
    -> Vec<i32> {
    let stride = max_shaders + 1;
    let mut offsets = vec![0i32; num_partitions * stride];
    let partition_size = num_states.div_ceil(num_partitions.max(1));
    for part in 0..num_partitions {
        let start = part * partition_size;
        let end = num_states.min(start + partition_size);
        let mut buckets = vec![0i32; stride];
        for i in start..end {
            let active = queued_kernel.get(i).copied().unwrap_or(0) == wanted_kernel;
            let key = if active { (sort_key[i] as usize) % max_shaders } else { max_shaders };
            buckets[key] += 1;
        }
        let mut acc = 0;
        for k in 0..max_shaders {
            offsets[part * stride + k] = acc; acc += buckets[k];
        }
        offsets[part * stride + max_shaders] = acc;
    }
    offsets
}
/// Write pass: scatter active state indices ordered by key, using the
/// bucket offsets plus the global per-key prefix (partition offsets
/// accumulated across partitions), capped at num_states_limit.
pub fn gpu_parallel_sort_write_pass(
    num_states: usize, num_states_limit: usize, queued_kernel: &[i32],
    wanted_kernel: i32, sort_key: &[u32], max_shaders: usize,
    partition_key_offsets: &[i32], num_partitions: usize) -> Vec<i32> {
    let stride = max_shaders + 1;
    // Global offset of each key = sum of earlier partitions' totals for
    // keys before it plus this partition's local offset.
    let mut key_base = vec![0i32; max_shaders];
    {
        let mut acc = 0;
        for k in 0..max_shaders {
            key_base[k] = acc;
            for part in 0..num_partitions {
                let local = partition_key_offsets[part * stride + k];
                let next = if k + 1 < max_shaders {
                    partition_key_offsets[part * stride + k + 1]
                } else { partition_key_offsets[part * stride + max_shaders] };
                acc += next - local;
            }
        }
    }
    let partition_size = num_states.div_ceil(num_partitions.max(1));
    let mut cursors: Vec<Vec<i32>> = (0..num_partitions).map(|part| {
        (0..max_shaders).map(|k| {
            let mut before = 0;
            for p in 0..part {
                let local = partition_key_offsets[p * stride + k];
                let next = if k + 1 < max_shaders {
                    partition_key_offsets[p * stride + k + 1]
                } else { partition_key_offsets[p * stride + max_shaders] };
                before += next - local;
            }
            key_base[k] + before
        }).collect()
    }).collect();
    let total: usize = (0..num_states)
        .filter(|&i| queued_kernel.get(i).copied().unwrap_or(0) == wanted_kernel).count();
    let mut indices = vec![-1i32; total.min(num_states_limit)];
    for part in 0..num_partitions {
        let start = part * partition_size;
        let end = num_states.min(start + partition_size);
        for i in start..end {
            if queued_kernel.get(i).copied().unwrap_or(0) != wanted_kernel { continue; }
            let key = (sort_key[i] as usize) % max_shaders;
            let pos = cursors[part][key]; cursors[part][key] += 1;
            if (pos as usize) < indices.len() { indices[pos as usize] = i as i32; }
        }
    }
    indices
}
pub fn sorted_indices(queued_kernel: &[i32], wanted: i32, sort_key: &[u32],
                      max_shaders: usize) -> Vec<i32> {
    let n = queued_kernel.len();
    let offsets = gpu_parallel_sort_bucket_pass(n, queued_kernel, wanted, sort_key, max_shaders, 4);
    gpu_parallel_sort_write_pass(n, n, queued_kernel, wanted, sort_key, max_shaders, &offsets, 4)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sorts_by_key_stably() {
        let q = [1, 1, 2, 1, 1]; let keys = [2u32, 0, 0, 2, 1];
        assert_eq!(sorted_indices(&q, 1, &keys, 4), vec![1, 4, 0, 3]);
    }
}
