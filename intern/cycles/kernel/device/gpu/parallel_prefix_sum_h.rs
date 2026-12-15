//! Rust port of upstream Blender file `intern/cycles/kernel/device/gpu/parallel_prefix_sum.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/gpu/parallel_prefix_sum.h";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

pub fn divide_up(a: i32, b: i32) -> i32 { (a + b - 1) / b }
/// Exclusive prefix sum with the original's partition structure: when
/// there are at least `local_size` values each lane owns a partition,
/// partition totals are scanned by lane 0, then each partition is
/// scanned with its offset. Counters are zeroed, as in the original.
pub fn gpu_parallel_prefix_sum(counter: &mut [i32], local_size: usize) -> Vec<i32> {
    let num_values = counter.len();
    let mut prefix = vec![0i32; num_values.max(local_size)];
    if num_values >= local_size && local_size > 0 {
        let partition_size = divide_up(num_values as i32, local_size as i32) as usize;
        let mut totals = vec![0i32; local_size];
        for lane in 0..local_size {
            let start = partition_size * lane;
            let end = num_values.min(start + partition_size);
            totals[lane] = counter[start..end].iter().sum();
        }
        let mut offsets = vec![0i32; local_size]; let mut acc = 0;
        for lane in 0..local_size { offsets[lane] = acc; acc += totals[lane]; }
        for lane in 0..local_size {
            let start = partition_size * lane;
            let end = num_values.min(start + partition_size);
            let mut offset = offsets[lane];
            for i in start..end {
                let next = offset + counter[i];
                prefix[i] = offset; counter[i] = 0; offset = next;
            }
        }
    } else {
        let mut offset = 0;
        for i in 0..num_values {
            let next = offset + counter[i];
            prefix[i] = offset; counter[i] = 0; offset = next;
        }
    }
    prefix.truncate(num_values); prefix
}
pub fn total(counter: &[i32]) -> i32 { counter.iter().sum() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn scan_both_paths() {
        let mut c = vec![1, 2, 3, 4, 5];
        assert_eq!(gpu_parallel_prefix_sum(&mut c, 2), vec![0, 1, 3, 6, 10]);
        assert!(c.iter().all(|&x| x == 0));
        let mut c = vec![3, 1];
        assert_eq!(gpu_parallel_prefix_sum(&mut c, 512), vec![0, 3]);
    }
}
