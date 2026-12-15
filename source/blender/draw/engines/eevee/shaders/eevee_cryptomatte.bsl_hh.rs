// Cryptomatte ID encoding: name hashing, coverage accumulation, false colour.
//
// Own-word Rust mirror: shader/pass descriptors, binding and state
// tables, and CPU-side logic over plain stand-in types. No GPU calls
// are made here; a backend consumes these descriptions later.
// Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_cryptomatte.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 119;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: hash/encoding maths mirrored; render-pass accumulation is a descriptor";

/// Small 3-vector stand-in shared by the CPU mirrors in this file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-8 { self * (1.0/l) } else { Self::ZERO }
    }
    pub fn map(self, f: impl Fn(f32)->f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn clamp(self, lo: f32, hi: f32) -> Self { self.map(|v| v.clamp(lo, hi)) }
    pub fn max_component(self) -> f32 { self.x.max(self.y).max(self.z) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)} }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)} }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)} }
impl std::ops::Mul<Vec3> for Vec3 { type Output=Self; fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)} }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self{self*-1.0} }
pub fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b-a)*t }

/// Cryptomatte identifies objects/materials by a hash of their name,
/// stored in render passes so compositors can select mattes by name
/// without extra render layers. The hash must be stable across
/// sessions and machines.
pub fn cryptomatte_hash(name: &str) -> u32 {
    // FNV-1a style mixing over the name bytes.
    let mut hash: u32 = 0x811c_9dc5;
    for b in name.bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    // Avoid the reserved values: 0 means "no ID", and values whose
    // float encoding is NaN/Inf must never be produced.
    if hash == 0 { 1 } else { hash }
}

/// Encode an ID hash as the float stored in the pass. The exponent
/// bits are forced into a safe range so the value survives float
/// render buffers exactly.
pub fn hash_to_float(hash: u32) -> f32 {
    let exponent = ((hash >> 23) & 0xff).clamp(1, 254);
    let bits = (hash & 0x807f_ffff) | (exponent << 23);
    f32::from_bits(bits)
}
pub fn float_to_hash(value: f32) -> u32 { value.to_bits() }

/// One cryptomatte sample: an ID plus its pixel coverage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CryptomatteSample { pub id: u32, pub coverage: f32 }

/// Accumulator for one pixel: keeps the strongest IDs and merges
/// coverage of repeats, mirroring the sorted pass layout.
#[derive(Clone, Debug, Default)]
pub struct CryptomatteOutput {
    pub samples: Vec<CryptomatteSample>,
    pub max_samples: usize,
}
impl CryptomatteOutput {
    pub fn new(max_samples: usize) -> Self {
        Self { samples: Vec::new(), max_samples: max_samples.max(1) }
    }
    pub fn add(&mut self, id: u32, coverage: f32) {
        if coverage <= 0.0 || id == 0 { return; }
        if let Some(s) = self.samples.iter_mut().find(|s| s.id == id) {
            s.coverage += coverage;
        } else {
            self.samples.push(CryptomatteSample { id, coverage });
        }
        self.samples.sort_by(|a, b| b.coverage.partial_cmp(&a.coverage)
            .unwrap_or(std::cmp::Ordering::Equal));
        self.samples.truncate(self.max_samples);
    }
    pub fn total_coverage(&self) -> f32 {
        self.samples.iter().map(|s| s.coverage).sum()
    }
    pub fn coverage_of(&self, id: u32) -> f32 {
        self.samples.iter().find(|s| s.id == id).map(|s| s.coverage).unwrap_or(0.0)
    }
    /// Matte extraction: coverage of one named object in this pixel.
    pub fn matte_for_name(&self, name: &str) -> f32 {
        self.coverage_of(cryptomatte_hash(name))
    }
}

/// Deterministic false colour for previewing IDs: hash bits spread
/// into hue so neighbouring objects rarely share a colour.
pub fn false_color(id: u32) -> Vec3 {
    let h = (id.wrapping_mul(0x9e37_79b9) >> 8) as f32 / 16_777_216.0;
    let sector = (h * 6.0).floor();
    let f = h * 6.0 - sector;
    match sector as i32 % 6 {
        0 => Vec3::new(1.0, f, 0.0),
        1 => Vec3::new(1.0 - f, 1.0, 0.0),
        2 => Vec3::new(0.0, 1.0, f),
        3 => Vec3::new(0.0, 1.0 - f, 1.0),
        4 => Vec3::new(f, 0.0, 1.0),
        _ => Vec3::new(1.0, 0.0, 1.0 - f),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_is_stable_and_nonzero() {
        assert_eq!(cryptomatte_hash("Cube"), cryptomatte_hash("Cube"));
        assert_ne!(cryptomatte_hash("Cube"), cryptomatte_hash("Sphere"));
        assert_ne!(cryptomatte_hash(""), 0);
        let f = hash_to_float(cryptomatte_hash("Cube"));
        assert!(f.is_finite());
    }
    #[test]
    fn accumulation_merges_and_sorts() {
        // Binary-exact coverages: in f32, 0.3 + 0.4 = 0.70000005 != 0.7,
        // so decimal coverages cannot be asserted with exact equality.
        let mut out = CryptomatteOutput::new(2);
        out.add(10, 0.25);
        out.add(20, 0.5);
        out.add(10, 0.5);
        out.add(30, 0.125);
        assert_eq!(out.samples.len(), 2);
        assert_eq!(out.coverage_of(10), 0.75);
        assert_eq!(out.samples[0].id, 10);
    }
    #[test]
    fn false_colour_in_range() {
        for id in [1u32, 42, 123_456] {
            let c = false_color(id);
            assert!(c.x >= 0.0 && c.x <= 1.0 && c.y >= 0.0 && c.z <= 1.0);
        }
    }
}
