//! Python binding for Noise: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_FrsNoise.cpp";
pub const ORIGINAL_LINES: u32 = 461;
pub const STATUS: &str = "written-partial: Perlin noise kernel replaced by deterministic hash value-noise stand-in";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Method { pub name: &'static str, pub flags: &'static str }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSet { pub name: &'static str, pub writable: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyTypeDescriptor { pub name: &'static str, pub base: &'static str, pub hierarchy: &'static str,
    pub basetype: bool, pub methods: &'static [Method], pub getsets: &'static [GetSet],
    pub type_constants: &'static [(&'static str, i64)], pub registered_types: &'static [&'static str] }
pub const TYPE_DESCRIPTOR: PyTypeDescriptor = PyTypeDescriptor {
    name: "Noise", base: "object", hierarchy: "", basetype: true,
    methods: &[Method { name: "turbulence1", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "turbulence2", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "turbulence3", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "smoothNoise1", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "smoothNoise2", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "smoothNoise3", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "rand", flags: "METH_VARARGS | METH_KEYWORDS" }, Method { name: "turbulence_smooth", flags: "METH_VARARGS | METH_KEYWORDS" }], getsets: &[],
    type_constants: &[], registered_types: &["Noise"] };
/// Mirrors the upstream `BPy_*_Check` isinstance test by type name (no CPython FFI).
pub fn check_type(type_name: &str) -> bool { type_name == TYPE_DESCRIPTOR.name }

/// Module registration: fails on a null module, else registers the types above.
pub fn module_init(module_present: bool) -> Result<&'static [&'static str], String> {
    if module_present { Ok(TYPE_DESCRIPTOR.registered_types) }
    else { Err("module is null".to_string()) } }

/// Deterministic stand-in noise: seeded hash value-noise with octave turbulence.
/// Upstream Perlin kernel is not reproduced; argument surface/defaults are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noise { pub seed: i64 }
impl Noise {
    /// `__init__(seed=-1)`; negative seed means time-seeded upstream (kept as given here).
    pub fn new(seed: i64) -> Self { Self { seed } }
    fn hash(&self, x: i64, y: i64, z: i64) -> f64 {
        let mut h = (self.seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for v in [x, y, z] { h ^= (v as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9); h = h.rotate_left(27); }
        ((h >> 11) as f64) / ((1u64 << 53) as f64) * 2.0 - 1.0 }
    fn smooth(&self, p: [f64; 3]) -> f64 {
        let i = [p[0].floor(), p[1].floor(), p[2].floor()];
        let f = [p[0] - i[0], p[1] - i[1], p[2] - i[2]];
        let u = [f[0] * f[0] * (3.0 - 2.0 * f[0]), f[1] * f[1] * (3.0 - 2.0 * f[1]),
                 f[2] * f[2] * (3.0 - 2.0 * f[2])];
        let mut acc = 0.0;
        for dx in 0..2 { for dy in 0..2 { for dz in 0..2 {
            let w = [if dx == 0 { 1.0 - u[0] } else { u[0] }, if dy == 0 { 1.0 - u[1] } else { u[1] },
                     if dz == 0 { 1.0 - u[2] } else { u[2] }];
            acc += w[0] * w[1] * w[2] * self.hash(i[0] as i64 + dx, i[1] as i64 + dy, i[2] as i64 + dz);
        } } }
        acc }
    fn turbulence(&self, p: [f64; 3], freq: f32, amp: f32, oct: u32) -> f64 {
        let (mut sum, mut a, mut f) = (0.0, amp as f64, freq as f64);
        for _ in 0..oct { sum += a * self.smooth([p[0] * f, p[1] * f, p[2] * f]); a *= 0.5; f *= 2.0; }
        sum }
    pub fn turbulence1(&self, v: f64, freq: f32, amp: f32, oct: u32) -> f64 { self.turbulence([v, 0.0, 0.0], freq, amp, oct) }
    pub fn turbulence2(&self, v: [f64; 2], freq: f32, amp: f32, oct: u32) -> Result<f64, String> {
        Ok(self.turbulence([v[0], v[1], 0.0], freq, amp, oct)) }
    pub fn turbulence3(&self, v: [f64; 3], freq: f32, amp: f32, oct: u32) -> f64 { self.turbulence(v, freq, amp, oct) }
    pub fn smooth_noise1(&self, v: f64) -> f64 { self.smooth([v, 0.0, 0.0]) }
    pub fn smooth_noise2(&self, v: [f64; 2]) -> f64 { self.smooth([v[0], v[1], 0.0]) }
    pub fn smooth_noise3(&self, v: [f64; 3]) -> f64 { self.smooth(v) }
    pub fn turbulence_smooth(&self, v: f64, oct: u32) -> f64 { self.turbulence([v, 0.0, 0.0], 1.0, 1.0, oct) }
    /// `rand(seed=0)`: reseeds only when seed is non-zero upstream.
    pub fn rand(seed: u32) -> f64 { Noise::new(seed as i64).hash(seed as i64, 0, 0) * 0.5 + 0.5 }
}
/// Default octave count in the turbulence signatures.
pub const DEFAULT_OCTAVES: u32 = 4;

#[cfg(test)]
mod tests { use super::*;
    #[test] fn noise_logic() {
        assert_eq!(TYPE_DESCRIPTOR.name, "Noise");
        assert_eq!(TYPE_DESCRIPTOR.methods.len(), 8);
        let n = Noise::new(42);
        assert_eq!(n.turbulence1(1.5, 1.0, 1.0, DEFAULT_OCTAVES),
                   Noise::new(42).turbulence1(1.5, 1.0, 1.0, 4));
        assert!(n.smooth_noise3([0.1, 0.2, 0.3]).abs() <= 1.0);
        assert!((0.0..=1.0).contains(&Noise::rand(7)));
    }
}
