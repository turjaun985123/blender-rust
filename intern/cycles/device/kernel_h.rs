//! Rust port of `intern/cycles/device/kernel.h`: kernel classification
//! queries, kernel naming, and the device-kernel bitmask type.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/kernel.h";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

/// Declared free functions, in header order.
pub const FUNCTIONS: [&str; 5] = [
    "device_kernel_has_shading",
    "device_kernel_has_intersection",
    "device_kernel_has_gpu_function",
    "device_kernel_as_string",
    "device_kernel_mask_as_string",
];

/// Bitmask over device-kernel ordinals (the original derives from a
/// fixed-size bitset). Two 64-bit words cover every kernel ordinal of
/// the current table with room to spare.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DeviceKernelMask {
    words: [u64; 2],
}

impl DeviceKernelMask {
    pub const CAPACITY: usize = 128;
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set(&mut self, kernel: usize) {
        if kernel < Self::CAPACITY {
            self.words[kernel / 64] |= 1u64 << (kernel % 64);
        }
    }
    pub fn reset(&mut self, kernel: usize) {
        if kernel < Self::CAPACITY {
            self.words[kernel / 64] &= !(1u64 << (kernel % 64));
        }
    }
    pub fn test(&self, kernel: usize) -> bool {
        kernel < Self::CAPACITY && (self.words[kernel / 64] >> (kernel % 64)) & 1 == 1
    }
    pub fn count(&self) -> u32 {
        self.words.iter().map(|w| w.count_ones()).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.count() == 0
    }
    pub fn union(&self, other: &Self) -> Self {
        Self { words: [self.words[0] | other.words[0], self.words[1] | other.words[1]] }
    }
    pub fn intersection(&self, other: &Self) -> Self {
        Self { words: [self.words[0] & other.words[0], self.words[1] & other.words[1]] }
    }
    /// Ordinals set in the mask, ascending — the order the mask string
    /// form lists kernel names in.
    pub fn ordinals(&self) -> Vec<usize> {
        (0..Self::CAPACITY).filter(|&i| self.test(i)).collect()
    }
    /// Lexicographic order by first differing bit, matching the
    /// original's `operator<`: at the first index where the masks
    /// differ, the mask without the bit sorts first.
    pub fn lexicographically_before(&self, other: &Self) -> bool {
        for i in 0..Self::CAPACITY {
            if self.test(i) != other.test(i) {
                return other.test(i);
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mask_ops() {
        let mut a = DeviceKernelMask::new();
        a.set(2);
        a.set(70);
        a.set(999);
        assert!(a.test(2) && a.test(70) && !a.test(3));
        assert_eq!(a.count(), 2);
        assert_eq!(a.ordinals(), [2, 70]);
        let mut b = DeviceKernelMask::new();
        b.set(2);
        b.set(3);
        assert_eq!(a.union(&b).count(), 3);
        assert_eq!(a.intersection(&b).ordinals(), [2]);
        a.reset(2);
        assert!(!a.test(2));
        assert!(DeviceKernelMask::new().is_empty());
    }
    #[test]
    fn mask_ordering() {
        let empty = DeviceKernelMask::new();
        let mut one = DeviceKernelMask::new();
        one.set(0);
        assert!(empty.lexicographically_before(&one));
        assert!(!one.lexicographically_before(&empty));
        assert!(!one.lexicographically_before(&one));
    }
}
