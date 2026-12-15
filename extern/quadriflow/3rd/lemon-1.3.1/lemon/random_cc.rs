//! Global random number generator instance (`lemon::rnd`).
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/random.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: the upstream file only instantiates the
//! global Mersenne Twister `rnd`; the core is redeclared here in
//! compact form rather than imported from the sibling `random_h`
//! module, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/random.cc";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

use std::sync::{Mutex, OnceLock};

const N: usize = 624;
const M: usize = 397;

/// Compact MT19937 core backing the global instance, seeded with the
/// upstream default seed array exactly as `Random`'s default state.
#[derive(Clone, Debug)]
pub struct GlobalRandom {
    state: [u32; N],
    index: usize,
}

impl GlobalRandom {
    pub fn new() -> Self {
        let mut g = GlobalRandom {
            state: [0; N],
            index: N,
        };
        g.seed_array(&[0x12345, 0x23456, 0x34567, 0x45678]);
        g
    }

    pub fn seed(&mut self, seed: u32) {
        self.state[0] = seed;
        for i in 1..N {
            let prev = self.state[i - 1];
            self.state[i] = 1_812_433_253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        self.index = N;
    }

    pub fn seed_array(&mut self, seed: &[u32]) {
        self.seed(19_650_218);
        let (mut i, mut j) = (1usize, 0usize);
        let mut k = N.max(seed.len());
        while k > 0 {
            let prev = self.state[i - 1];
            self.state[i] = (self.state[i]
                ^ (prev ^ (prev >> 30)).wrapping_mul(1_664_525))
            .wrapping_add(seed[j])
            .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= N {
                self.state[0] = self.state[N - 1];
                i = 1;
            }
            if j >= seed.len() {
                j = 0;
            }
            k -= 1;
        }
        let mut k = N - 1;
        while k > 0 {
            let prev = self.state[i - 1];
            self.state[i] = (self.state[i]
                ^ (prev ^ (prev >> 30)).wrapping_mul(1_566_083_941))
            .wrapping_sub(i as u32);
            i += 1;
            if i >= N {
                self.state[0] = self.state[N - 1];
                i = 1;
            }
            k -= 1;
        }
        self.state[0] = 0x8000_0000;
        self.index = N;
    }

    fn generate(&mut self) {
        for i in 0..N {
            let y = (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % N] & 0x7fff_ffff);
            let mut next = self.state[(i + M) % N] ^ (y >> 1);
            if y & 1 != 0 {
                next ^= 0x9908_b0df;
            }
            self.state[i] = next;
        }
        self.index = 0;
    }

    /// Next raw 32-bit word, tempered.
    pub fn uinteger32(&mut self) -> u32 {
        if self.index >= N {
            self.generate();
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }

    /// Uniform double in [0, 1).
    pub fn real(&mut self) -> f64 {
        let a = (self.uinteger32() >> 5) as f64;
        let b = (self.uinteger32() >> 6) as f64;
        (a * 67_108_864.0 + b) / 9_007_199_254_740_992.0
    }

    /// Uniform integer in [0, b); b must be positive.
    pub fn integer(&mut self, b: i64) -> i64 {
        assert!(b > 0);
        (self.real() * b as f64) as i64
    }

    pub fn boolean(&mut self) -> bool {
        self.uinteger32() & 1 != 0
    }
}

impl Default for GlobalRandom {
    fn default() -> Self {
        Self::new()
    }
}

/// The global generator instance, upstream `lemon::rnd`. Locked per
/// call, so it is safe to share between threads (upstream is not).
pub fn rnd() -> &'static Mutex<GlobalRandom> {
    static RND: OnceLock<Mutex<GlobalRandom>> = OnceLock::new();
    RND.get_or_init(|| Mutex::new(GlobalRandom::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn global_instance_is_shared_and_deterministic_after_seed() {
        let mut g = rnd().lock().unwrap();
        g.seed(5489);
        assert_eq!(g.uinteger32(), 3_499_211_612);
        let x = g.real();
        assert!((0.0..1.0).contains(&x));
        assert!((0..10).contains(&g.integer(10)));
    }

    #[test]
    fn default_state_produces_values() {
        let mut g = GlobalRandom::new();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..100 {
            seen.insert(g.uinteger32());
        }
        assert!(seen.len() > 90);
    }
}
