//! Random: Mersenne Twister generator and distribution helpers.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/random.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/random.h";
pub const ORIGINAL_LINES: u32 = 1005;
pub const STATUS: &str = "written-partial: 64-bit-word RandomTraits/RandomCore variant and the templated IntConversion/RealConversion/Mapping/BoolProducer helper types omitted; MT19937 core (seed, seed-array, tempering), real/integer/boolean conversions and all distributions (gauss, lognormal, exponential, gamma, weibull, pareto, poisson, disc, gauss2, exponential2) ported";

const N: usize = 624;
const M: usize = 397;
const MATRIX_A: u32 = 0x9908_b0df;
const UPPER_MASK: u32 = 0x8000_0000;
const LOWER_MASK: u32 = 0x7fff_ffff;

/// Mersenne Twister MT19937 core, as used by the upstream 32-bit
/// `RandomCore`. Period 2^19937-1, equidistributed in 623 dimensions.
#[derive(Clone, Debug)]
pub struct RandomCore {
    state: [u32; N],
    index: usize,
}

impl RandomCore {
    /// Default state: seeded from the upstream fixed seed array.
    pub fn new() -> Self {
        let mut core = RandomCore {
            state: [0; N],
            index: N,
        };
        core.init_state_array(&[0x12345, 0x23456, 0x34567, 0x45678]);
        core
    }

    /// Seed from a single word (Knuth-style multiplicative fill).
    pub fn init_state(&mut self, seed: u32) {
        self.state[0] = seed;
        for i in 1..N {
            let prev = self.state[i - 1];
            self.state[i] = 1_812_433_253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        self.index = N;
    }

    /// Seed from an array of words (the standard init-by-array mixing).
    pub fn init_state_array(&mut self, seed: &[u32]) {
        self.init_state(19_650_218);
        let mut i = 1usize;
        let mut j = 0usize;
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
            let y = (self.state[i] & UPPER_MASK) | (self.state[(i + 1) % N] & LOWER_MASK);
            let mut next = self.state[(i + M) % N] ^ (y >> 1);
            if y & 1 != 0 {
                next ^= MATRIX_A;
            }
            self.state[i] = next;
        }
        self.index = 0;
    }

    /// Next raw 32-bit word, tempered.
    pub fn next_word(&mut self) -> u32 {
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
}

impl Default for RandomCore {
    fn default() -> Self {
        Self::new()
    }
}

/// The upstream `Random` facade over the core generator.
#[derive(Clone, Debug, Default)]
pub struct Random {
    core: RandomCore,
    /// Cached bits for `boolean()` (upstream BoolProducer).
    bool_bits: u32,
    bool_left: u32,
}

impl Random {
    pub fn new() -> Self {
        Random::default()
    }

    pub fn with_seed(seed: u64) -> Self {
        let mut r = Random::new();
        r.seed(seed);
        r
    }

    pub fn with_seed_array(seed: &[u32]) -> Self {
        let mut r = Random::new();
        r.seed_array(seed);
        r
    }

    pub fn seed(&mut self, seed: u64) {
        if seed <= u32::MAX as u64 {
            self.core.init_state(seed as u32);
        } else {
            self.core
                .init_state_array(&[seed as u32, (seed >> 32) as u32]);
        }
        self.bool_left = 0;
    }

    pub fn seed_array(&mut self, seed: &[u32]) {
        self.core.init_state_array(seed);
        self.bool_left = 0;
    }

    /// Seed from `/dev/urandom`; false if unavailable.
    pub fn seed_from_file(&mut self, path: &str) -> bool {
        use std::io::Read;
        let mut buf = [0u8; 16];
        match std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut buf)) {
            Ok(()) => {
                let words: Vec<u32> = buf
                    .chunks_exact(4)
                    .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                    .collect();
                self.seed_array(&words);
                true
            }
            Err(_) => false,
        }
    }

    /// Seed from the system clock and process id.
    pub fn seed_from_time(&mut self) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        let seed = now.as_secs() ^ (now.subsec_nanos() as u64) ^ (std::process::id() as u64);
        self.seed(seed);
        true
    }

    /// Seed from entropy if possible, else from time (upstream `seed()`).
    pub fn seed_entropy(&mut self) -> bool {
        self.seed_from_file("/dev/urandom") || self.seed_from_time()
    }

    /// Raw 32-bit word.
    pub fn uinteger32(&mut self) -> u32 {
        self.core.next_word()
    }

    /// Raw 64-bit word from two core words.
    pub fn uinteger64(&mut self) -> u64 {
        let hi = self.core.next_word() as u64;
        let lo = self.core.next_word() as u64;
        (hi << 32) | lo
    }

    /// Uniform double in [0, 1) with 53 random bits.
    pub fn real(&mut self) -> f64 {
        let a = (self.core.next_word() >> 5) as f64;
        let b = (self.core.next_word() >> 6) as f64;
        (a * 67_108_864.0 + b) / 9_007_199_254_740_992.0
    }

    /// Uniform double in [0, b).
    pub fn real_upto(&mut self, b: f64) -> f64 {
        self.real() * b
    }

    /// Uniform double in [a, b).
    pub fn real_range(&mut self, a: f64, b: f64) -> f64 {
        self.real() * (b - a) + a
    }

    /// Uniform integer in [0, b); b must be positive. Rejection
    /// sampling avoids modulo bias (upstream Mapping).
    pub fn integer(&mut self, b: i64) -> i64 {
        assert!(b > 0);
        let bound = b as u64;
        let zone = u64::MAX - (u64::MAX % bound);
        loop {
            let x = self.uinteger64();
            if x < zone {
                return (x % bound) as i64;
            }
        }
    }

    /// Uniform integer in [a, b).
    pub fn integer_range(&mut self, a: i64, b: i64) -> i64 {
        a + self.integer(b - a)
    }

    /// Uniform signed 32-bit integer over the full range.
    pub fn integer32(&mut self) -> i32 {
        self.core.next_word() as i32
    }

    /// Fair coin flip, consuming one cached bit at a time.
    pub fn boolean(&mut self) -> bool {
        if self.bool_left == 0 {
            self.bool_bits = self.core.next_word();
            self.bool_left = 32;
        }
        let bit = self.bool_bits & 1;
        self.bool_bits >>= 1;
        self.bool_left -= 1;
        bit != 0
    }

    /// True with probability `p`.
    pub fn boolean_p(&mut self, p: f64) -> bool {
        self.real() < p
    }

    /// Standard normal via the Marsaglia polar method.
    pub fn gauss(&mut self) -> f64 {
        loop {
            let v1 = 2.0 * self.real() - 1.0;
            let v2 = 2.0 * self.real() - 1.0;
            let s = v1 * v1 + v2 * v2;
            if s < 1.0 && s > 0.0 {
                return (-2.0 * s.ln() / s).sqrt() * v1;
            }
        }
    }

    pub fn gauss_mean(&mut self, mean: f64, std_dev: f64) -> f64 {
        self.gauss() * std_dev + mean
    }

    pub fn lognormal(&mut self, n_mean: f64, n_std_dev: f64) -> f64 {
        self.gauss_mean(n_mean, n_std_dev).exp()
    }

    /// (n_mean, n_std_dev) for a lognormal with given mean/std-dev.
    pub fn lognormal_params_from_md(mean: f64, std_dev: f64) -> (f64, f64) {
        let fr = (std_dev / mean).powi(2);
        let lg = (1.0 + fr).ln();
        ((mean.ln() - lg / 2.0), lg.sqrt())
    }

    pub fn lognormal_md(&mut self, mean: f64, std_dev: f64) -> f64 {
        let (m, s) = Self::lognormal_params_from_md(mean, std_dev);
        self.lognormal(m, s)
    }

    /// Exponential with rate `lambda` (mean 1/lambda).
    pub fn exponential(&mut self, lambda: f64) -> f64 {
        -(1.0 - self.real()).ln() / lambda
    }

    /// Gamma with integer shape k, scale 1 (sum of exponentials).
    pub fn gamma_int(&mut self, k: i64) -> f64 {
        let mut s = 0.0;
        for _ in 0..k {
            s -= (1.0 - self.real()).ln();
        }
        s
    }

    /// Gamma with shape k and scale theta (Marsaglia-Tsang).
    pub fn gamma(&mut self, k: f64, theta: f64) -> f64 {
        if k < 1.0 {
            // Boost by gamma(k+1) * u^(1/k).
            let u = 1.0 - self.real();
            return self.gamma(k + 1.0, theta) * u.powf(1.0 / k);
        }
        let d = k - 1.0 / 3.0;
        let c = 1.0 / (9.0 * d).sqrt();
        loop {
            let x = self.gauss();
            let v = (1.0 + c * x).powi(3);
            if v <= 0.0 {
                continue;
            }
            let u = 1.0 - self.real();
            if u.ln() < 0.5 * x * x + d * (1.0 - v + v.ln()) {
                return theta * d * v;
            }
        }
    }

    pub fn weibull(&mut self, k: f64, lambda: f64) -> f64 {
        lambda * (-(1.0 - self.real()).ln()).powf(1.0 / k)
    }

    pub fn pareto(&mut self, k: f64, x_min: f64) -> f64 {
        x_min / (1.0 - self.real()).powf(1.0 / k)
    }

    /// Poisson with mean lambda (Knuth's product method).
    pub fn poisson(&mut self, lambda: f64) -> i64 {
        let l = (-lambda).exp();
        let mut p = 1.0;
        let mut count = 0i64;
        loop {
            p *= self.real();
            if p <= l {
                return count;
            }
            count += 1;
        }
    }

    /// Uniform point in the unit disc.
    pub fn disc(&mut self) -> (f64, f64) {
        loop {
            let v1 = 2.0 * self.real() - 1.0;
            let v2 = 2.0 * self.real() - 1.0;
            if v1 * v1 + v2 * v2 < 1.0 {
                return (v1, v2);
            }
        }
    }

    /// Pair of independent standard normals (polar method).
    pub fn gauss2(&mut self) -> (f64, f64) {
        loop {
            let v1 = 2.0 * self.real() - 1.0;
            let v2 = 2.0 * self.real() - 1.0;
            let s = v1 * v1 + v2 * v2;
            if s < 1.0 && s > 0.0 {
                let w = (-2.0 * s.ln() / s).sqrt();
                return (w * v1, w * v2);
            }
        }
    }

    /// 2D exponential point (upstream exponential2).
    pub fn exponential2(&mut self) -> (f64, f64) {
        loop {
            let v1 = 2.0 * self.real() - 1.0;
            let v2 = 2.0 * self.real() - 1.0;
            let s = v1 * v1 + v2 * v2;
            if s < 1.0 && s > 0.0 {
                let w = -s.ln() / s;
                return (w * v1, w * v2);
            }
        }
    }

    /// In-place Fisher-Yates shuffle.
    pub fn shuffle<T>(&mut self, data: &mut [T]) {
        for i in (1..data.len()).rev() {
            let j = self.integer((i + 1) as i64) as usize;
            data.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mt19937_reference_vector() {
        // Well-known MT19937 outputs for seed 5489.
        let mut r = Random::with_seed(5489);
        assert_eq!(r.uinteger32(), 3_499_211_612);
        assert_eq!(r.uinteger32(), 581_869_302);
        assert_eq!(r.uinteger32(), 3_890_346_734);
    }

    #[test]
    fn deterministic_and_in_range() {
        let mut a = Random::with_seed(42);
        let mut b = Random::with_seed(42);
        for _ in 0..1000 {
            let x = a.real();
            assert_eq!(x, b.real());
            assert!((0.0..1.0).contains(&x));
        }
        let mut r = Random::with_seed(7);
        for _ in 0..1000 {
            let v = r.integer_range(-5, 5);
            assert!((-5..5).contains(&v));
        }
    }

    #[test]
    fn distribution_moments() {
        let mut r = Random::with_seed(1234);
        let n = 20_000;
        let mean: f64 = (0..n).map(|_| r.gauss()).sum::<f64>() / n as f64;
        assert!(mean.abs() < 0.05, "gauss mean {mean}");
        let mean: f64 = (0..n).map(|_| r.exponential(2.0)).sum::<f64>() / n as f64;
        assert!((mean - 0.5).abs() < 0.03, "exponential mean {mean}");
        let mean: f64 = (0..n).map(|_| r.poisson(4.0) as f64).sum::<f64>() / n as f64;
        assert!((mean - 4.0).abs() < 0.15, "poisson mean {mean}");
        let mean: f64 = (0..n).map(|_| r.gamma(3.0, 2.0)).sum::<f64>() / n as f64;
        assert!((mean - 6.0).abs() < 0.3, "gamma mean {mean}");
    }

    #[test]
    fn shuffle_is_permutation() {
        let mut r = Random::with_seed(99);
        let mut v: Vec<i64> = (0..50).collect();
        r.shuffle(&mut v);
        let mut sorted = v.clone();
        sorted.sort();
        assert_eq!(sorted, (0..50).collect::<Vec<_>>());
        let (x, y) = r.disc();
        assert!(x * x + y * y < 1.0);
    }
}
