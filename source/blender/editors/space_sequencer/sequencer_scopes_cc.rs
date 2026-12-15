//! Histogram computation over float or byte RGBA pixels, with an optional
//! per-pixel scope-space transform supplied by colour management.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_scopes.cc";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written-partial: OCIO display processor construction and parallel reduction omitted; transform is a caller-supplied closure, accumulation is chunked serially";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeHistogram { pub data: Vec<[u32; 3]>, pub max_value: [u32; 3] }
impl ScopeHistogram {
    pub const NUM_BINS: usize = 256;
    pub fn float_to_bin(f: f32) -> usize {
        ((f * Self::NUM_BINS as f32) as i32).clamp(0, Self::NUM_BINS as i32 - 1) as usize
    }
    fn accumulate(&mut self, pixels: &[[f32; 4]]) {
        if self.data.len() != Self::NUM_BINS { self.data = vec![[0; 3]; Self::NUM_BINS]; }
        for p in pixels {
            for ch in 0..3 { self.data[Self::float_to_bin(p[ch])][ch] += 1; }
        }
    }
    fn finish(&mut self) {
        self.max_value = [0; 3];
        for bin in &self.data {
            for ch in 0..3 { self.max_value[ch] = self.max_value[ch].max(bin[ch]); }
        }
    }
    /// Float pixels are premultiplied; alpha zero yields straight black.
    pub fn calc_from_float<F: Fn(&mut [[f32; 4]])>(&mut self, src: &[[f32; 4]], transform: Option<F>) {
        self.data = vec![[0; 3]; Self::NUM_BINS];
        for chunk in src.chunks(16 * 1024) {
            let mut pixels: Vec<[f32; 4]> = chunk.iter().map(|p| premul_to_straight(*p)).collect();
            if let Some(t) = &transform { t(&mut pixels); }
            self.accumulate(&pixels);
        }
        self.finish();
    }
    pub fn calc_from_byte<F: Fn(&mut [[f32; 4]])>(&mut self, src: &[[u8; 4]], transform: Option<F>) {
        self.data = vec![[0; 3]; Self::NUM_BINS];
        for chunk in src.chunks(16 * 1024) {
            let mut pixels: Vec<[f32; 4]> = chunk.iter()
                .map(|p| [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0, p[3] as f32 / 255.0])
                .collect();
            if let Some(t) = &transform { t(&mut pixels); }
            self.accumulate(&pixels);
        }
        self.finish();
    }
}
pub fn premul_to_straight(p: [f32; 4]) -> [f32; 4] {
    if p[3] == 0.0 { return [0.0, 0.0, 0.0, 0.0]; }
    [p[0] / p[3], p[1] / p[3], p[2] / p[3], p[3]]
}
/// Convert a strided slice into packed scope-space pixels.
pub fn pixels_to_scope_space<F: Fn(&mut [[f32; 4]])>(src: &[[f32; 4]], stride: usize, transform: F) -> Vec<[f32; 4]> {
    let step = stride.max(1);
    let mut out: Vec<[f32; 4]> = src.iter().step_by(step).map(|p| premul_to_straight(*p)).collect();
    transform(&mut out);
    out
}
#[derive(Clone, Debug, Default)]
pub struct SeqScopes {
    pub last_ibuf_id: Option<u64>,
    pub last_timeline_frame: i32,
    pub histogram: ScopeHistogram,
}
impl SeqScopes {
    pub fn cleanup(&mut self) {
        self.histogram.data.clear();
        self.histogram.max_value = [0; 3];
        self.last_ibuf_id = None;
        self.last_timeline_frame = 0;
    }
}
impl Drop for SeqScopes { fn drop(&mut self) { self.cleanup(); } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn byte_histogram() {
        let mut h = ScopeHistogram::default();
        h.calc_from_byte::<fn(&mut [[f32; 4]])>(&[[255, 0, 0, 255], [255, 0, 0, 255]], None);
        assert_eq!(h.data[255][0], 2);
        assert_eq!(h.max_value, [2, 2, 2]);
    }
    #[test] fn premul_and_cleanup() {
        assert_eq!(premul_to_straight([0.5, 0.25, 0.0, 0.5]), [1.0, 0.5, 0.0, 0.5]);
        let mut s = SeqScopes::default();
        s.last_timeline_frame = 9; s.cleanup();
        assert_eq!(s.last_timeline_frame, 0);
    }
}
