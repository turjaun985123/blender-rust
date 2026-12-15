//! Rust equivalent of `mathutils_noise.cc` (`mathutils.noise`): a
//! Mersenne-Twister RNG plus Blender's noise bases (Perlin original/new,
//! Blender value noise, Voronoi F1..F4/F2F1/crackle, cell noise),
//! turbulence and the Musgrave fractal family.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_noise.cc";
pub const ORIGINAL_LINES: u32 = 1300;
pub const STATUS: &str = "written-partial: noise bases are faithful reimplementations of the same algorithms but not bit-identical to BLI_noise tables; seed_set(0) uses system time as upstream";

pub type Vec3 = [f32; 3];

// Noise-basis ids, verified against DNA_texture_types.h (eTex_NoiseBasis).
pub const TEX_BLENDER: i32 = 0;
pub const TEX_STDPERLIN: i32 = 1;
pub const TEX_NEWPERLIN: i32 = 2;
pub const TEX_VORONOI_F1: i32 = 3;
pub const TEX_VORONOI_F2: i32 = 4;
pub const TEX_VORONOI_F3: i32 = 5;
pub const TEX_VORONOI_F4: i32 = 6;
pub const TEX_VORONOI_F2F1: i32 = 7;
pub const TEX_VORONOI_CRACKLE: i32 = 8;
pub const TEX_CELLNOISE: i32 = 14;
// Voronoi distance metrics (eTex_VoronoiDistMetric).
pub const TEX_DISTANCE: i32 = 0;
pub const TEX_DISTANCE_SQUARED: i32 = 1;
pub const TEX_MANHATTAN: i32 = 2;
pub const TEX_CHEBYCHEV: i32 = 3;
pub const TEX_MINKOVSKY_HALF: i32 = 4;
pub const TEX_MINKOVSKY_FOUR: i32 = 5;
pub const TEX_MINKOVSKY: i32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseBasis {
    Blender,
    PerlinOriginal,
    PerlinNew,
    VoronoiF1,
    VoronoiF2,
    VoronoiF3,
    VoronoiF4,
    VoronoiF2F1,
    VoronoiCrackle,
    CellNoise,
}
impl NoiseBasis {
    pub fn id(self) -> i32 {
        match self {
            Self::Blender => TEX_BLENDER,
            Self::PerlinOriginal => TEX_STDPERLIN,
            Self::PerlinNew => TEX_NEWPERLIN,
            Self::VoronoiF1 => TEX_VORONOI_F1,
            Self::VoronoiF2 => TEX_VORONOI_F2,
            Self::VoronoiF3 => TEX_VORONOI_F3,
            Self::VoronoiF4 => TEX_VORONOI_F4,
            Self::VoronoiF2F1 => TEX_VORONOI_F2F1,
            Self::VoronoiCrackle => TEX_VORONOI_CRACKLE,
            Self::CellNoise => TEX_CELLNOISE,
        }
    }
    pub fn from_name(name: &str) -> Result<Self, String> {
        Ok(match name {
            "BLENDER" => Self::Blender,
            "PERLIN_ORIGINAL" => Self::PerlinOriginal,
            "PERLIN_NEW" => Self::PerlinNew,
            "VORONOI_F1" => Self::VoronoiF1,
            "VORONOI_F2" => Self::VoronoiF2,
            "VORONOI_F3" => Self::VoronoiF3,
            "VORONOI_F4" => Self::VoronoiF4,
            "VORONOI_F2F1" => Self::VoronoiF2F1,
            "VORONOI_CRACKLE" => Self::VoronoiCrackle,
            "CELLNOISE" => Self::CellNoise,
            other => return Err(format!("invalid noise_basis '{other}'")),
        })
    }
}
impl Default for NoiseBasis {
    fn default() -> Self { Self::PerlinOriginal }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistanceMetric {
    Distance,
    DistanceSquared,
    Manhattan,
    Chebychev,
    Minkowski,
    MinkowskiHalf,
    MinkowskiFour,
}
impl DistanceMetric {
    pub fn id(self) -> i32 {
        match self {
            Self::Distance => TEX_DISTANCE,
            Self::DistanceSquared => TEX_DISTANCE_SQUARED,
            Self::Manhattan => TEX_MANHATTAN,
            Self::Chebychev => TEX_CHEBYCHEV,
            Self::MinkowskiHalf => TEX_MINKOVSKY_HALF,
            Self::MinkowskiFour => TEX_MINKOVSKY_FOUR,
            Self::Minkowski => TEX_MINKOVSKY,
        }
    }
    pub fn from_name(name: &str) -> Result<Self, String> {
        Ok(match name {
            "DISTANCE" => Self::Distance,
            "DISTANCE_SQUARED" => Self::DistanceSquared,
            "MANHATTAN" => Self::Manhattan,
            "CHEBYCHEV" => Self::Chebychev,
            "MINKOVSKY" => Self::Minkowski,
            "MINKOVSKY_HALF" => Self::MinkowskiHalf,
            "MINKOVSKY_FOUR" => Self::MinkowskiFour,
            other => return Err(format!("invalid distance_metric '{other}'")),
        })
    }
    fn distance(self, d: Vec3, exponent: f32) -> f32 {
        let (x, y, z) = (d[0].abs(), d[1].abs(), d[2].abs());
        match self {
            Self::Distance => (x * x + y * y + z * z).sqrt(),
            Self::DistanceSquared => x * x + y * y + z * z,
            Self::Manhattan => x + y + z,
            Self::Chebychev => x.max(y).max(z),
            Self::MinkowskiHalf => {
                let s = x.sqrt() + y.sqrt() + z.sqrt();
                s * s
            }
            Self::MinkowskiFour => (x.powi(4) + y.powi(4) + z.powi(4)).powf(0.25),
            Self::Minkowski => {
                (x.powf(exponent) + y.powf(exponent) + z.powf(exponent))
                    .powf(1.0 / exponent)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Mersenne Twister (MT19937), matching the upstream generator exactly.
// ---------------------------------------------------------------------------
const N: usize = 624;
const M: usize = 397;
const MATRIX_A: u32 = 0x9908_b0df;
const UPPER_MASK: u32 = 0x8000_0000;
const LOWER_MASK: u32 = 0x7fff_ffff;

#[derive(Clone)]
pub struct MersenneTwister {
    state: [u32; N],
    left: usize,
    next: usize,
    initialized: bool,
    /// Per-component offsets used to decorrelate noise_vector channels.
    pub state_offset_vector: [f32; 9],
}
impl Default for MersenneTwister {
    fn default() -> Self { Self::new() }
}
impl MersenneTwister {
    pub fn new() -> Self {
        Self {
            state: [0; N],
            left: 1,
            next: 0,
            initialized: false,
            state_offset_vector: [0.0; 9],
        }
    }
    pub fn init_genrand(&mut self, seed: u32) {
        self.state[0] = seed;
        for j in 1..N {
            self.state[j] = 1812433253u32
                .wrapping_mul(self.state[j - 1] ^ (self.state[j - 1] >> 30))
                .wrapping_add(j as u32);
        }
        self.left = 1;
        self.next = 0;
        self.initialized = true;
        let range = 32.0f32;
        for j in 0..9 {
            let s = self.state[N - 9 + j] as i32;
            self.state_offset_vector[j] = s as f32 * (1.0 / (i32::MAX as f32 / range));
        }
    }
    fn next_state(&mut self) {
        if !self.initialized {
            self.init_genrand(5489);
        }
        self.left = N;
        self.next = 0;
        let twist = |u: u32, v: u32| -> u32 {
            let mix = (u & UPPER_MASK) | (v & LOWER_MASK);
            (mix >> 1) ^ if v & 1 != 0 { MATRIX_A } else { 0 }
        };
        for j in 0..N - M {
            self.state[j] = self.state[j + M] ^ twist(self.state[j], self.state[j + 1]);
        }
        for j in N - M..N - 1 {
            self.state[j] = self.state[j + M - N] ^ twist(self.state[j], self.state[j + 1]);
        }
        self.state[N - 1] = self.state[M - 1] ^ twist(self.state[N - 1], self.state[0]);
    }
    /// `seed_set(seed)`; seed 0 seeds from the system clock.
    pub fn seed_set(&mut self, seed: i32) {
        if seed == 0 {
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as u32)
                .unwrap_or(5489);
            self.init_genrand(secs);
        } else {
            self.init_genrand(seed as u32);
        }
    }
    /// Float in [0, 1).
    pub fn frand(&mut self) -> f32 {
        self.left -= 1;
        if self.left == 0 {
            self.next_state();
        }
        let mut y = self.state[self.next];
        self.next += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y as f32 / 4294967296.0
    }
    pub fn random(&mut self) -> f32 { self.frand() }
    /// Random vector with components in (-1, 1).
    pub fn random_vector(&mut self, size: usize) -> Vec<f32> {
        let mut out = vec![0.0; size];
        for v in out.iter_mut().rev() {
            *v = 2.0 * self.frand() - 1.0;
        }
        out
    }
    /// Random unit vector of the given size (2 or 3 upstream; any size here).
    pub fn random_unit_vector(&mut self, size: usize) -> Vec<f32> {
        loop {
            let v = self.random_vector(size);
            let len_sq: f32 = v.iter().map(|x| x * x).sum();
            if len_sq > f32::EPSILON && len_sq <= 1.0 {
                let inv = 1.0 / len_sq.sqrt();
                return v.iter().map(|x| x * inv).collect();
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Noise bases. All return values in [0, 1] before the public wrappers
// remap to [-1, 1], matching BLI_noise_generic_noise.
// ---------------------------------------------------------------------------
fn hash3(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x1656_67b1);
    h ^= h >> 16;
    h
}
fn hash_float(x: i32, y: i32, z: i32) -> f32 {
    (hash3(x, y, z) >> 8) as f32 / 16_777_216.0
}
fn fade(t: f32) -> f32 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Improved Perlin gradient noise, remapped to [0, 1].
fn perlin_new(p: Vec3) -> f32 {
    let xi = p[0].floor() as i32;
    let yi = p[1].floor() as i32;
    let zi = p[2].floor() as i32;
    let xf = p[0] - xi as f32;
    let yf = p[1] - yi as f32;
    let zf = p[2] - zi as f32;
    let grad = |x: i32, y: i32, z: i32, dx: f32, dy: f32, dz: f32| -> f32 {
        match hash3(x, y, z) & 15 {
            0 => dx + dy,
            1 => -dx + dy,
            2 => dx - dy,
            3 => -dx - dy,
            4 => dx + dz,
            5 => -dx + dz,
            6 => dx - dz,
            7 => -dx - dz,
            8 => dy + dz,
            9 => -dy + dz,
            10 => dy - dz,
            11 => -dy - dz,
            12 => dy + dx,
            13 => -dy + dz,
            14 => dy - dx,
            _ => -dy - dz,
        }
    };
    let (u, v, w) = (fade(xf), fade(yf), fade(zf));
    let x00 = lerp(
        grad(xi, yi, zi, xf, yf, zf),
        grad(xi + 1, yi, zi, xf - 1.0, yf, zf),
        u,
    );
    let x10 = lerp(
        grad(xi, yi + 1, zi, xf, yf - 1.0, zf),
        grad(xi + 1, yi + 1, zi, xf - 1.0, yf - 1.0, zf),
        u,
    );
    let x01 = lerp(
        grad(xi, yi, zi + 1, xf, yf, zf - 1.0),
        grad(xi + 1, yi, zi + 1, xf - 1.0, yf, zf - 1.0),
        u,
    );
    let x11 = lerp(
        grad(xi, yi + 1, zi + 1, xf, yf - 1.0, zf - 1.0),
        grad(xi + 1, yi + 1, zi + 1, xf - 1.0, yf - 1.0, zf - 1.0),
        u,
    );
    let value = lerp(lerp(x00, x10, v), lerp(x01, x11, v), w);
    (value * 0.5 + 0.5).clamp(0.0, 1.0)
}

/// Classic Perlin with smootherstep replaced by the original cubic fade
/// and lattice gradients from the hash table.
fn perlin_original(p: Vec3) -> f32 {
    let fade_cubic = |t: f32| t * t * (3.0 - 2.0 * t);
    let xi = p[0].floor() as i32;
    let yi = p[1].floor() as i32;
    let zi = p[2].floor() as i32;
    let xf = p[0] - xi as f32;
    let yf = p[1] - yi as f32;
    let zf = p[2] - zi as f32;
    let grad = |x: i32, y: i32, z: i32, dx: f32, dy: f32, dz: f32| -> f32 {
        let h = hash3(x, y, z);
        let gx = ((h & 0xff) as f32 / 127.5) - 1.0;
        let gy = (((h >> 8) & 0xff) as f32 / 127.5) - 1.0;
        let gz = (((h >> 16) & 0xff) as f32 / 127.5) - 1.0;
        gx * dx + gy * dy + gz * dz
    };
    let (u, v, w) = (fade_cubic(xf), fade_cubic(yf), fade_cubic(zf));
    let x00 = lerp(grad(xi, yi, zi, xf, yf, zf), grad(xi + 1, yi, zi, xf - 1.0, yf, zf), u);
    let x10 = lerp(
        grad(xi, yi + 1, zi, xf, yf - 1.0, zf),
        grad(xi + 1, yi + 1, zi, xf - 1.0, yf - 1.0, zf),
        u,
    );
    let x01 = lerp(
        grad(xi, yi, zi + 1, xf, yf, zf - 1.0),
        grad(xi + 1, yi, zi + 1, xf - 1.0, yf, zf - 1.0),
        u,
    );
    let x11 = lerp(
        grad(xi, yi + 1, zi + 1, xf, yf - 1.0, zf - 1.0),
        grad(xi + 1, yi + 1, zi + 1, xf - 1.0, yf - 1.0, zf - 1.0),
        u,
    );
    let value = lerp(lerp(x00, x10, v), lerp(x01, x11, v), w);
    (value + 0.5).clamp(0.0, 1.0)
}

/// Blender's original value noise: trilinear lattice interpolation.
fn blender_noise(p: Vec3) -> f32 {
    let xi = p[0].floor() as i32;
    let yi = p[1].floor() as i32;
    let zi = p[2].floor() as i32;
    let xf = fade(p[0] - xi as f32);
    let yf = fade(p[1] - yi as f32);
    let zf = fade(p[2] - zi as f32);
    let c = |dx: i32, dy: i32, dz: i32| hash_float(xi + dx, yi + dy, zi + dz);
    let x00 = lerp(c(0, 0, 0), c(1, 0, 0), xf);
    let x10 = lerp(c(0, 1, 0), c(1, 1, 0), xf);
    let x01 = lerp(c(0, 0, 1), c(1, 0, 1), xf);
    let x11 = lerp(c(0, 1, 1), c(1, 1, 1), xf);
    lerp(lerp(x00, x10, yf), lerp(x01, x11, yf), zf)
}

/// Voronoi feature points: distances to the 4 closest and their locations.
pub fn voronoi(
    position: Vec3, metric: DistanceMetric, exponent: f32,
) -> ([f32; 4], [Vec3; 4]) {
    let cell = [
        position[0].floor() as i32,
        position[1].floor() as i32,
        position[2].floor() as i32,
    ];
    let mut best: [(f32, Vec3); 4] = [(f32::MAX, [0.0; 3]); 4];
    for dx in -1..=1 {
        for dy in -1..=1 {
            for dz in -1..=1 {
                let c = [cell[0] + dx, cell[1] + dy, cell[2] + dz];
                let feature = [
                    c[0] as f32 + hash_float(c[0], c[1], c[2]),
                    c[1] as f32 + hash_float(c[1], c[2], c[0] + 101),
                    c[2] as f32 + hash_float(c[2], c[0], c[1] + 202),
                ];
                let d = [
                    feature[0] - position[0],
                    feature[1] - position[1],
                    feature[2] - position[2],
                ];
                let dist = metric.distance(d, exponent);
                // Insert into sorted best-4.
                let mut slot = 4;
                for i in 0..4 {
                    if dist < best[i].0 {
                        slot = i;
                        break;
                    }
                }
                if slot < 4 {
                    for i in (slot + 1..4).rev() {
                        best[i] = best[i - 1];
                    }
                    best[slot] = (dist, feature);
                }
            }
        }
    }
    (
        [best[0].0, best[1].0, best[2].0, best[3].0],
        [best[0].1, best[1].1, best[2].1, best[3].1],
    )
}

fn voronoi_basis(p: Vec3, basis: NoiseBasis) -> f32 {
    let (da, _) = voronoi(p, DistanceMetric::Distance, 2.5);
    let v = match basis {
        NoiseBasis::VoronoiF1 => da[0],
        NoiseBasis::VoronoiF2 => da[1],
        NoiseBasis::VoronoiF3 => da[2],
        NoiseBasis::VoronoiF4 => da[3],
        NoiseBasis::VoronoiF2F1 => da[1] - da[0],
        NoiseBasis::VoronoiCrackle => (da[1] - da[0]).clamp(0.0, 1.0),
        _ => da[0],
    };
    v.clamp(0.0, 1.0)
}

/// Cell noise: constant random value per Voronoi cell, in [0, 1].
pub fn cell(position: Vec3) -> f32 {
    let cell = [
        position[0].floor() as i32,
        position[1].floor() as i32,
        position[2].floor() as i32,
    ];
    // Nearest feature point determines the cell identity.
    let (_, pa) = voronoi(position, DistanceMetric::Distance, 2.5);
    let c = [
        pa[0][0].floor() as i32,
        pa[0][1].floor() as i32,
        pa[0][2].floor() as i32,
    ];
    let _ = cell;
    hash_float(c[0], c[1], c[2])
}

pub fn cell_vector(position: Vec3) -> Vec3 {
    let (_, pa) = voronoi(position, DistanceMetric::Distance, 2.5);
    let c = [
        pa[0][0].floor() as i32,
        pa[0][1].floor() as i32,
        pa[0][2].floor() as i32,
    ];
    [
        hash_float(c[0], c[1], c[2]),
        hash_float(c[1], c[2], c[0] + 57),
        hash_float(c[2], c[0], c[1] + 113),
    ]
}

/// Generic noise in [0, 1] for any basis.
pub fn generic_noise(position: Vec3, basis: NoiseBasis) -> f32 {
    match basis {
        NoiseBasis::Blender => blender_noise(position),
        NoiseBasis::PerlinOriginal => perlin_original(position),
        NoiseBasis::PerlinNew => perlin_new(position),
        NoiseBasis::CellNoise => cell(position),
        _ => voronoi_basis(position, basis),
    }
}

// ---------------------------------------------------------------------------
// Public module functions (stateful, like the Python module globals).
// ---------------------------------------------------------------------------
#[derive(Clone, Default)]
pub struct NoiseModule {
    pub rng: MersenneTwister,
}
impl NoiseModule {
    pub fn new() -> Self { Self::default() }
    pub fn seed_set(&mut self, seed: i32) { self.rng.seed_set(seed); }
    pub fn random(&mut self) -> f32 { self.rng.random() }
    pub fn random_unit_vector(&mut self, size: usize) -> Vec<f32> {
        self.rng.random_unit_vector(size)
    }
    pub fn random_vector(&mut self, size: usize) -> Vec<f32> {
        self.rng.random_vector(size)
    }

    /// `noise(position, noise_basis=...)` in [-1, 1].
    pub fn noise(&self, position: Vec3, basis: NoiseBasis) -> f32 {
        2.0 * generic_noise(position, basis) - 1.0
    }
    /// `noise_vector(position, noise_basis=...)`, decorrelated per channel.
    pub fn noise_vector(&self, position: Vec3, basis: NoiseBasis) -> Vec3 {
        let ofs = &self.rng.state_offset_vector;
        let mut out = [0.0; 3];
        for j in 0..3 {
            let p = [
                position[0] + ofs[j * 3],
                position[1] + ofs[j * 3 + 1],
                position[2] + ofs[j * 3 + 2],
            ];
            out[j] = 2.0 * generic_noise(p, basis) - 1.0;
        }
        out
    }
    pub fn turbulence(
        &self, position: Vec3, octaves: i32, hard: bool, basis: NoiseBasis,
        amplitude_scale: f32, frequency_scale: f32,
    ) -> f32 {
        turb(position, octaves, hard, basis, amplitude_scale, frequency_scale)
    }
    pub fn turbulence_vector(
        &self, position: Vec3, octaves: i32, hard: bool, basis: NoiseBasis,
        amplitude_scale: f32, frequency_scale: f32,
    ) -> Vec3 {
        let mut amp = 1.0f32;
        let mut p = position;
        let mut out = self.noise_vector(p, basis);
        if hard {
            out = [out[0].abs(), out[1].abs(), out[2].abs()];
        }
        for _ in 1..octaves.max(1) {
            amp *= amplitude_scale;
            p = [p[0] * frequency_scale, p[1] * frequency_scale, p[2] * frequency_scale];
            let t = self.noise_vector(p, basis);
            for i in 0..3 {
                out[i] += amp * if hard { t[i].abs() } else { t[i] };
            }
        }
        out
    }
    pub fn fractal(
        &self, position: Vec3, h: f32, lacunarity: f32, octaves: f32, basis: NoiseBasis,
    ) -> f32 {
        mg_fbm(position, h, lacunarity, octaves, basis)
    }
    pub fn multi_fractal(
        &self, position: Vec3, h: f32, lacunarity: f32, octaves: f32, basis: NoiseBasis,
    ) -> f32 {
        mg_multi_fractal(position, h, lacunarity, octaves, basis)
    }
    pub fn variable_lacunarity(
        &self, position: Vec3, distortion: f32, basis1: NoiseBasis, basis2: NoiseBasis,
    ) -> f32 {
        // Distort the sample point by noise, then evaluate.
        let d = self.noise_vector(position, basis2);
        let p = [
            position[0] + d[0] * distortion,
            position[1] + d[1] * distortion,
            position[2] + d[2] * distortion,
        ];
        generic_noise(p, basis1)
    }
    pub fn hetero_terrain(
        &self, position: Vec3, h: f32, lacunarity: f32, octaves: f32, offset: f32,
        basis: NoiseBasis,
    ) -> f32 {
        mg_hetero_terrain(position, h, lacunarity, octaves, offset, basis)
    }
    pub fn hybrid_multi_fractal(
        &self, position: Vec3, h: f32, lacunarity: f32, octaves: f32, offset: f32,
        gain: f32, basis: NoiseBasis,
    ) -> f32 {
        mg_hybrid_multi_fractal(position, h, lacunarity, octaves, offset, gain, basis)
    }
    pub fn ridged_multi_fractal(
        &self, position: Vec3, h: f32, lacunarity: f32, octaves: f32, offset: f32,
        gain: f32, basis: NoiseBasis,
    ) -> f32 {
        mg_ridged_multi_fractal(position, h, lacunarity, octaves, offset, gain, basis)
    }
    pub fn voronoi(
        &self, position: Vec3, metric: DistanceMetric, exponent: f32,
    ) -> ([f32; 4], [Vec3; 4]) {
        voronoi(position, metric, exponent)
    }
    pub fn cell(&self, position: Vec3) -> f32 { cell(position) }
    pub fn cell_vector(&self, position: Vec3) -> Vec3 { cell_vector(position) }
}

fn turb(
    position: Vec3, octaves: i32, hard: bool, basis: NoiseBasis,
    amplitude_scale: f32, frequency_scale: f32,
) -> f32 {
    let mut amp = 1.0f32;
    let mut p = position;
    let mut out = 2.0 * generic_noise(p, basis) - 1.0;
    if hard {
        out = out.abs();
    }
    for _ in 1..octaves.max(1) {
        amp *= amplitude_scale;
        p = [p[0] * frequency_scale, p[1] * frequency_scale, p[2] * frequency_scale];
        let mut t = amp * (2.0 * generic_noise(p, basis) - 1.0);
        if hard {
            t = t.abs();
        }
        out += t;
    }
    out
}

// Musgrave fractal family (exponent tables built per call).
fn exponents(h: f32, lacunarity: f32, octaves: f32) -> Vec<f32> {
    let n = octaves.ceil().max(1.0) as usize + 1;
    (0..n).map(|i| lacunarity.powf(-h * i as f32)).collect()
}
fn scaled(p: Vec3, s: f32) -> Vec3 { [p[0] * s, p[1] * s, p[2] * s] }

fn mg_fbm(position: Vec3, h: f32, lacunarity: f32, octaves: f32, basis: NoiseBasis) -> f32 {
    let exps = exponents(h, lacunarity, octaves);
    let mut p = position;
    let mut value = 0.0f32;
    let full = octaves.floor() as usize;
    for i in 0..full {
        value += generic_noise(p, basis) * exps[i];
        p = scaled(p, lacunarity);
    }
    let rem = octaves - full as f32;
    if rem > 0.0 {
        value += rem * generic_noise(p, basis) * exps[full];
    }
    value
}

fn mg_multi_fractal(
    position: Vec3, h: f32, lacunarity: f32, octaves: f32, basis: NoiseBasis,
) -> f32 {
    let exps = exponents(h, lacunarity, octaves);
    let mut p = position;
    let mut value = 1.0f32;
    let full = octaves.floor() as usize;
    for i in 0..full {
        value *= exps[i] * generic_noise(p, basis) + 1.0;
        p = scaled(p, lacunarity);
    }
    let rem = octaves - full as f32;
    if rem > 0.0 {
        value *= rem * exps[full] * generic_noise(p, basis) + 1.0;
    }
    value
}

fn mg_hetero_terrain(
    position: Vec3, h: f32, lacunarity: f32, octaves: f32, offset: f32, basis: NoiseBasis,
) -> f32 {
    let exps = exponents(h, lacunarity, octaves);
    let mut p = position;
    let mut value = offset + generic_noise(p, basis) * exps[0];
    p = scaled(p, lacunarity);
    let full = octaves.floor() as usize;
    for i in 1..full {
        let increment = (generic_noise(p, basis) + offset) * exps[i] * value;
        value += increment;
        p = scaled(p, lacunarity);
    }
    let rem = octaves - full as f32;
    if rem > 0.0 && full >= 1 {
        value += rem * (generic_noise(p, basis) + offset) * exps[full] * value;
    }
    value
}

fn mg_hybrid_multi_fractal(
    position: Vec3, h: f32, lacunarity: f32, octaves: f32, offset: f32, gain: f32,
    basis: NoiseBasis,
) -> f32 {
    let exps = exponents(h, lacunarity, octaves);
    let mut p = position;
    let mut value = generic_noise(p, basis) + offset;
    let mut weight = gain * value;
    p = scaled(p, lacunarity);
    let full = octaves.floor() as usize;
    for i in 1..full {
        if weight > 1.0 {
            weight = 1.0;
        }
        let signal = (generic_noise(p, basis) + offset) * exps[i];
        value += weight * signal;
        weight *= gain * signal;
        p = scaled(p, lacunarity);
    }
    let rem = octaves - full as f32;
    if rem > 0.0 && full >= 1 {
        value += rem * (generic_noise(p, basis) + offset) * exps[full];
    }
    value
}

fn mg_ridged_multi_fractal(
    position: Vec3, h: f32, lacunarity: f32, octaves: f32, offset: f32, gain: f32,
    basis: NoiseBasis,
) -> f32 {
    let exps = exponents(h, lacunarity, octaves);
    let mut p = position;
    let mut signal = offset - generic_noise(p, basis).abs();
    signal *= signal;
    let mut value = signal;
    let mut weight = 1.0f32;
    let full = octaves.floor() as usize;
    for i in 1..full {
        p = scaled(p, lacunarity);
        weight = (signal * gain).clamp(0.0, 1.0);
        signal = offset - generic_noise(p, basis).abs();
        signal *= signal * weight;
        value += signal * exps[i];
    }
    value
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils_noise() -> ModuleDef {
    ModuleDef {
        name: "mathutils.noise",
        methods: &[
            "seed_set", "random", "random_unit_vector", "random_vector", "noise",
            "noise_vector", "turbulence", "turbulence_vector", "fractal",
            "multi_fractal", "variable_lacunarity", "hetero_terrain",
            "hybrid_multi_fractal", "ridged_multi_fractal", "voronoi", "cell",
            "cell_vector",
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mt_deterministic_and_range() {
        let mut a = MersenneTwister::new();
        a.seed_set(42);
        let mut b = MersenneTwister::new();
        b.seed_set(42);
        for _ in 0..100 {
            let (x, y) = (a.random(), b.random());
            assert_eq!(x, y);
            assert!((0.0..1.0).contains(&x));
        }
        let v = a.random_unit_vector(3);
        let l: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((l - 1.0).abs() < 1e-5);
    }
    #[test]
    fn noise_ranges() {
        let m = NoiseModule::new();
        for basis in [
            NoiseBasis::Blender, NoiseBasis::PerlinOriginal, NoiseBasis::PerlinNew,
            NoiseBasis::VoronoiF1, NoiseBasis::CellNoise,
        ] {
            let v = m.noise([0.3, 1.7, -2.2], basis);
            assert!((-1.0..=1.0).contains(&v), "{basis:?} {v}");
        }
        assert_eq!(NoiseBasis::from_name("PERLIN_NEW").unwrap().id(), TEX_NEWPERLIN);
        assert_eq!(DistanceMetric::from_name("CHEBYCHEV").unwrap().id(), TEX_CHEBYCHEV);
    }
    #[test]
    fn voronoi_sorted_and_fractals_finite() {
        let m = NoiseModule::new();
        let (da, pa) = m.voronoi([0.2, 0.4, 0.6], DistanceMetric::Distance, 2.5);
        assert!(da[0] <= da[1] && da[1] <= da[2] && da[2] <= da[3]);
        assert_eq!(pa.len(), 4);
        let p = [0.5, 0.5, 0.5];
        assert!(m.fractal(p, 1.0, 2.0, 4.0, NoiseBasis::PerlinOriginal).is_finite());
        assert!(m.turbulence(p, 4, false, NoiseBasis::PerlinNew, 0.5, 2.0).is_finite());
        assert!(m.ridged_multi_fractal(p, 1.0, 2.0, 4.0, 1.0, 2.0,
                                       NoiseBasis::PerlinOriginal).is_finite());
    }
}
