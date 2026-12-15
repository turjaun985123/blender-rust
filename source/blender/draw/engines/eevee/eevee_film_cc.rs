//! Rust mirror of `source/blender/draw/engines/eevee/eevee_film.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_film.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1164;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU accumulation/copy/cryptomatte passes, texture readback and viewport-compositor write omitted; CPU accumulation, sample table, AOV/mist sync and pass routing mirrored";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Storage { Color, Value }
#[derive(Debug, Clone, PartialEq)]
pub struct AovInfo { pub name: String, pub storage: Storage }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AovsInfo {
    pub aovs: Vec<AovInfo>, pub color_len: usize, pub value_len: usize,
}
impl AovsInfo {
    pub fn init_aovs(&mut self, defs: &[(&str, Storage)]) {
        self.aovs = defs.iter().map(|(n, s)| AovInfo { name: n.to_string(), storage: *s }).collect();
        self.color_len = self.aovs.iter().filter(|a| a.storage == Storage::Color).count();
        self.value_len = self.aovs.iter().filter(|a| a.storage == Storage::Value).count();
    }
    pub fn color_range(&self) -> core::ops::Range<usize> { 0..self.color_len }
    pub fn value_range(&self) -> core::ops::Range<usize> {
        self.color_len..self.color_len + self.value_len
    }
    /// Layer index of an AOV inside its accumulation texture.
    pub fn layer_of(&self, name: &str) -> Option<(Storage, usize)> {
        let aov = self.aovs.iter().find(|a| a.name == name)?;
        let idx = self.aovs.iter().filter(|a| a.storage == aov.storage)
            .position(|a| a.name == name)?;
        Some((aov.storage, idx))
    }
}

/// Mist pass parameters derived from world mist settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MistParams { pub scale: f32, pub bias: f32, pub exponent: f32 }
pub fn sync_mist(start: f32, depth: f32, falloff: f32) -> MistParams {
    // Guard degenerate depth like the original's max() clamps.
    let depth = depth.max(1e-6);
    MistParams { scale: 1.0 / depth, bias: -start / depth, exponent: falloff.max(0.0) }
}
impl MistParams {
    pub fn evaluate(&self, distance: f32) -> f32 {
        let t = (distance * self.scale + self.bias).clamp(0.0, 1.0);
        t.powf(self.exponent)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SampleEntry { pub texel: [i32; 2], pub weight: f32, pub weight_sum_inv: f32 }

pub fn film_filter_weight(filter_radius: f32, dist_sqr: f32) -> f32 {
    if filter_radius <= 0.0 { return 0.0; }
    let r = dist_sqr / (filter_radius * filter_radius);
    let sigma = 0.284f32;
    (-0.5 / (sigma * sigma) * r).exp()
}

/// Precomputed filter sample table: closest texel first, rest by
/// descending weight, capped at the shared maximum of 16.
pub fn update_sample_table(filter_radius: f32, jitter: [f32; 2]) -> Vec<SampleEntry> {
    let radius = filter_radius.ceil() as i32;
    let mut entries = Vec::new();
    for y in -radius..=radius {
        for x in -radius..=radius {
            let dx = x as f32 - jitter[0];
            let dy = y as f32 - jitter[1];
            let d2 = dx * dx + dy * dy;
            if d2 <= filter_radius * filter_radius + 0.5 {
                entries.push(SampleEntry { texel: [x, y],
                    weight: film_filter_weight(filter_radius, d2), weight_sum_inv: 0.0 });
            }
        }
    }
    entries.sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap_or(core::cmp::Ordering::Equal));
    entries.truncate(16);
    let total: f32 = entries.iter().map(|e| e.weight).sum();
    let inv = if total > 0.0 { 1.0 / total } else { 0.0 };
    for e in &mut entries { e.weight_sum_inv = inv; }
    entries
}

/// CPU accumulation buffer for one storage type (layers x pixels x rgba).
#[derive(Debug, Clone)]
pub struct AccumBuffer {
    pub extent: [usize; 2], pub layers: usize, pub data: Vec<f32>,
    pub weight: Vec<f32>,
}
impl AccumBuffer {
    pub fn new(extent: [usize; 2], layers: usize) -> Self {
        Self { extent, layers,
               data: vec![0.0; extent[0] * extent[1] * layers * 4],
               weight: vec![0.0; extent[0] * extent[1]] }
    }
    fn idx(&self, layer: usize, x: usize, y: usize) -> usize {
        ((layer * self.extent[1] + y) * self.extent[0] + x) * 4
    }
    pub fn accumulate(&mut self, layer: usize, x: usize, y: usize, rgba: [f32; 4], w: f32) {
        if layer >= self.layers || x >= self.extent[0] || y >= self.extent[1] { return; }
        let i = self.idx(layer, x, y);
        for c in 0..4 { self.data[i + c] += rgba[c] * w; }
        if layer == 0 { self.weight[y * self.extent[0] + x] += w; }
    }
    /// Resolved (divided by accumulated weight) pixel; the display and
    /// read-pass paths both consume this form.
    pub fn read_pass(&self, layer: usize, x: usize, y: usize) -> [f32; 4] {
        if layer >= self.layers || x >= self.extent[0] || y >= self.extent[1] {
            return [0.0; 4];
        }
        let w = self.weight[y * self.extent[0] + x];
        let i = self.idx(layer, x, y);
        if w <= 0.0 { return [0.0; 4]; }
        [self.data[i] / w, self.data[i + 1] / w, self.data[i + 2] / w, self.data[i + 3] / w]
    }
    pub fn clear(&mut self) {
        self.data.iter_mut().for_each(|v| *v = 0.0);
        self.weight.iter_mut().for_each(|v| *v = 0.0);
    }
}

/// Cryptomatte sample: hashed id + coverage weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CryptoSample { pub id: f32, pub weight: f32 }
/// Sort by descending weight and merge equal ids (post pass logic).
pub fn cryptomatte_sort(samples: &mut Vec<CryptoSample>, max_len: usize) {
    samples.sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap_or(core::cmp::Ordering::Equal));
    let mut merged: Vec<CryptoSample> = Vec::new();
    for s in samples.drain(..) {
        if let Some(m) = merged.iter_mut().find(|m| m.id == s.id) { m.weight += s.weight; }
        else { merged.push(s); }
    }
    merged.sort_by(|a, b| b.weight.partial_cmp(&a.weight).unwrap_or(core::cmp::Ordering::Equal));
    merged.truncate(max_len);
    *samples = merged;
}

/// Which shader writes a pass into the viewport compositor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritePassShader { Color, Value, Cryptomatte, Depth }
pub fn get_write_pass_shader_type(storage_is_color: bool, is_cryptomatte: bool) -> WritePassShader {
    if is_cryptomatte { WritePassShader::Cryptomatte }
    else if storage_is_color { WritePassShader::Color } else { WritePassShader::Value }
}
pub fn get_aov_write_pass_shader_type(storage: Storage) -> WritePassShader {
    match storage { Storage::Color => WritePassShader::Color, Storage::Value => WritePassShader::Value }
}

/// Overscan in pixels for a percentage of the larger dimension.
pub fn overscan_pixels_get(extent: [i32; 2], percent: f32) -> i32 {
    ((extent[0].max(extent[1]) as f32) * percent / 100.0).ceil() as i32
}
pub fn divide_ceil_u(a: u32, b: u32) -> u32 { if b == 0 { 0 } else { a.div_ceil(b) } }

/// Enabled-pass bitset routing used by display/compositor write.
#[derive(Debug, Clone, Default)]
pub struct EnabledPasses { pub names: Vec<String> }
impl EnabledPasses {
    pub fn contains(&self, name: &str) -> bool { self.names.iter().any(|n| n == name) }
    pub fn viewport_compositor_subset(&self) -> Vec<String> {
        // Depth/vector style data passes are not written to compositor.
        self.names.iter().filter(|n| !matches!(n.as_str(), "Vector" | "Position"))
            .cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accumulate_and_read() {
        let mut b = AccumBuffer::new([2, 2], 1);
        b.accumulate(0, 0, 0, [1.0, 0.5, 0.0, 1.0], 1.0);
        b.accumulate(0, 0, 0, [0.0, 0.5, 1.0, 1.0], 1.0);
        assert_eq!(b.read_pass(0, 0, 0), [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(b.read_pass(0, 1, 1), [0.0; 4]);
    }
    #[test]
    fn sample_table_sorted() {
        let t = update_sample_table(1.5, [0.0, 0.0]);
        assert!(!t.is_empty() && t.len() <= 16);
        assert_eq!(t[0].texel, [0, 0]);
        assert!(t.windows(2).all(|w| w[0].weight >= w[1].weight));
    }
    #[test]
    fn crypto_merge() {
        let mut s = vec![CryptoSample { id: 1.0, weight: 0.3 },
                         CryptoSample { id: 2.0, weight: 0.5 },
                         CryptoSample { id: 1.0, weight: 0.4 }];
        cryptomatte_sort(&mut s, 4);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].id, 1.0);
    }
    #[test]
    fn mist_curve() {
        let m = sync_mist(10.0, 20.0, 1.0);
        assert_eq!(m.evaluate(10.0), 0.0);
        assert_eq!(m.evaluate(30.0), 1.0);
    }
}
