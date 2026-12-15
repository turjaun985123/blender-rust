//! Example: convolve a sound with an impulse response at low volume.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/convolution.py` (10 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/convolution.py";
pub const ORIGINAL_LINES: u32 = 10;
pub const STATUS: &str = "written";

pub const HANDLE_VOLUME: f32 = 0.1;
#[derive(Debug, Clone, PartialEq)]
pub struct ConvolutionPlan { pub sound_file: String, pub impulse_file: String, pub threads: usize }
impl ConvolutionPlan {
    pub fn from_args(args: &[String], cpu_count: usize) -> Result<Self, String> {
        match (args.get(1), args.get(2)) {
            (Some(s), Some(i)) => Ok(Self { sound_file: s.clone(), impulse_file: i.clone(),
                threads: cpu_count.max(1) }),
            _ => Err("usage: convolution.py <sound> <impulse response>".into()),
        }
    }
    /// Output length of the convolution in frames.
    pub fn output_frames(&self, sound_frames: usize, impulse_frames: usize) -> usize {
        if sound_frames == 0 || impulse_frames == 0 { 0 }
        else { sound_frames + impulse_frames - 1 }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plan() {
        let p = ConvolutionPlan::from_args(
            &["c.py".into(), "a.wav".into(), "ir.wav".into()], 8).unwrap();
        assert_eq!(p.output_frames(100, 10), 109);
        assert_eq!(HANDLE_VOLUME, 0.1);
    }
}
