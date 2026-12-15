//! Rust port of upstream Blender file `source/blender/blenlib/BLI_probing_strategies.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Probing strategies for open-addressing hash tables. Each yields a sequence
//! of hash values from an initial hash; `linear_steps` bounds consecutive
//! slots tried between jumps. Every strategy eventually yields every `u64`.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_probing_strategies.hh";
pub const ORIGINAL_LINES: u32 = 232;
pub const STATUS: &str = "written";

pub trait ProbingStrategy {
    fn new(hash: u64) -> Self;
    fn get(&self) -> u64;
    fn next(&mut self);
    fn linear_steps(&self) -> i64;
    /// Slot indices for a power-of-two table (`mask = size - 1`), mirroring
    /// the upstream SLOT_PROBING loop. Infinite: caller stops at its slot.
    fn slot_indices(&self, mask: u64) -> SlotIndices<Self>
    where
        Self: Sized + Clone,
    {
        SlotIndices { strategy: self.clone(), mask, linear_offset: 0, current: self.get() }
    }
}

#[derive(Clone, Debug)]
pub struct SlotIndices<S> {
    strategy: S,
    mask: u64,
    linear_offset: i64,
    current: u64,
}
impl<S: ProbingStrategy> Iterator for SlotIndices<S> {
    type Item = i64;
    fn next(&mut self) -> Option<i64> {
        if self.linear_offset >= self.strategy.linear_steps() {
            self.strategy.next();
            self.current = self.strategy.get();
            self.linear_offset = 0;
        }
        let slot = (self.current.wrapping_add(self.linear_offset as u64) & self.mask) as i64;
        self.linear_offset += 1;
        Some(slot)
    }
}

/// Consecutive slots; clusters badly unless the hash is very good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinearProbingStrategy {
    hash: u64,
}
impl ProbingStrategy for LinearProbingStrategy {
    fn new(hash: u64) -> Self {
        Self { hash }
    }
    fn get(&self) -> u64 {
        self.hash
    }
    fn next(&mut self) {
        self.hash = self.hash.wrapping_add(1);
    }
    fn linear_steps(&self) -> i64 {
        i64::MAX
    }
}

/// Triangular offsets `(i*i + i) / 2`, which (unlike `i*i`) reach every slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuadraticProbingStrategy {
    original_hash: u64,
    current_hash: u64,
    iteration: u64,
}
impl ProbingStrategy for QuadraticProbingStrategy {
    fn new(hash: u64) -> Self {
        Self { original_hash: hash, current_hash: hash, iteration: 1 }
    }
    fn get(&self) -> u64 {
        self.current_hash
    }
    fn next(&mut self) {
        let i = self.iteration;
        self.current_hash =
            self.original_hash.wrapping_add((i.wrapping_mul(i).wrapping_add(i)) >> 1);
        self.iteration += 1;
    }
    fn linear_steps(&self) -> i64 {
        1
    }
}

/// CPython's strategy: collisions fold in more hash bits via `perturb`.
/// `PRE_SHUFFLE` applies one `next()` up front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PythonProbingStrategy<const LINEAR_STEPS: u64 = 1, const PRE_SHUFFLE: bool = false> {
    hash: u64,
    perturb: u64,
}
impl<const L: u64, const P: bool> ProbingStrategy for PythonProbingStrategy<L, P> {
    fn new(hash: u64) -> Self {
        let mut s = Self { hash, perturb: hash };
        if P {
            s.next();
        }
        s
    }
    fn get(&self) -> u64 {
        self.hash
    }
    fn next(&mut self) {
        self.perturb >>= 5;
        self.hash = self.hash.wrapping_mul(5).wrapping_add(1).wrapping_add(self.perturb);
    }
    fn linear_steps(&self) -> i64 {
        L as i64
    }
}

/// Shuffles harder per step, then falls back to `5*h + 1` once `perturb`
/// is exhausted (that sequence hits every slot).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShuffleProbingStrategy<const LINEAR_STEPS: u64 = 2, const PRE_SHUFFLE: bool = false> {
    hash: u64,
    perturb: u64,
}
impl<const L: u64, const P: bool> ProbingStrategy for ShuffleProbingStrategy<L, P> {
    fn new(hash: u64) -> Self {
        let mut s = Self { hash, perturb: hash };
        if P {
            s.next();
        }
        s
    }
    fn get(&self) -> u64 {
        self.hash
    }
    fn next(&mut self) {
        if self.perturb != 0 {
            self.perturb >>= 10;
            self.hash = ((self.hash >> 16) ^ self.hash)
                .wrapping_mul(0x45d9_f3b)
                .wrapping_add(self.perturb);
        } else {
            self.hash = self.hash.wrapping_mul(5).wrapping_add(1);
        }
    }
    fn linear_steps(&self) -> i64 {
        L as i64
    }
}

pub type DefaultProbingStrategy = PythonProbingStrategy<1, false>;

#[cfg(test)]
mod tests {
    use super::*;
    fn seq<S: ProbingStrategy>(hash: u64, n: usize) -> Vec<u64> {
        let mut s = S::new(hash);
        (0..n)
            .map(|_| {
                let v = s.get();
                s.next();
                v
            })
            .collect()
    }
    #[test]
    fn sequences() {
        assert_eq!(seq::<LinearProbingStrategy>(10, 4), vec![10, 11, 12, 13]);
        assert_eq!(seq::<QuadraticProbingStrategy>(10, 5), vec![10, 11, 13, 16, 20]);
        assert_eq!(seq::<DefaultProbingStrategy>(0, 3), vec![0, 1, 6]);
        assert_eq!(ShuffleProbingStrategy::<2, false>::new(0).linear_steps(), 2);
    }
    #[test]
    fn slot_indices_cover_table() {
        fn covers<S: ProbingStrategy + Clone>(hash: u64) {
            let seen: std::collections::HashSet<i64> =
                S::new(hash).slot_indices(15).take(4096).collect();
            assert_eq!(seen.len(), 16);
        }
        covers::<LinearProbingStrategy>(3);
        covers::<QuadraticProbingStrategy>(3);
        covers::<PythonProbingStrategy<1, false>>(0x1234_5678);
        covers::<ShuffleProbingStrategy<2, true>>(0x1234_5678);
    }
}
