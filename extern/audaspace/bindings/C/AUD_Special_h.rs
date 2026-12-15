//! Declarations of the special C helpers: info, waveform read, mixdown, device init.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/C/AUD_Special.h` (155 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Special.h";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written";

pub const FUNCTION_NAMES: [&str; 12] = [
    "AUD_getInfo", "AUD_readSoundBuffer", "AUD_pauseAfter", "AUD_readSound",
    "AUD_mixdown", "AUD_mixdown_per_channel", "AUD_openMixdownDevice",
    "AUD_initOnce", "AUD_exitOnce", "AUD_init", "AUD_exit", "AUD_getDeviceNames",
];
/// Parameters of `AUD_readSoundBuffer` (bandpass + envelope follower for drawing).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReadSoundBufferParams {
    pub low: f32, pub high: f32, pub attack: f32, pub release: f32,
    pub threshold: f32, pub accumulate: bool, pub additive: bool,
    pub square: bool, pub sthreshold: f32, pub samplerate: f64, pub stream: bool,
}
impl ReadSoundBufferParams {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(0.0 <= self.low && self.low < self.high) { return Err("need 0 <= low < high"); }
        if self.attack < 0.0 || self.release < 0.0 { return Err("attack/release must be >= 0"); }
        if !(self.samplerate > 0.0) { return Err("samplerate must be > 0"); }
        Ok(())
    }
}
/// Parameters of `AUD_mixdown` / `AUD_mixdown_per_channel`.
#[derive(Debug, Clone, PartialEq)]
pub struct MixdownParams {
    pub start: u32, pub length: u32, pub buffersize: u32, pub filename: String,
    pub bitrate: u32, pub per_channel: bool,
}
impl MixdownParams {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.filename.is_empty() { return Err("filename empty"); }
        if self.buffersize == 0 { return Err("buffersize must be > 0"); }
        Ok(())
    }
    /// Chunk sizes the progress callback will be invoked with.
    pub fn chunks(&self) -> Vec<u32> {
        let mut out = Vec::new(); let mut left = self.length;
        while left > 0 { let n = left.min(self.buffersize); out.push(n); left -= n; }
        out
    }
    /// Per-channel output name: channel number and underscore prefix the file name.
    pub fn channel_filename(&self, channel: u32) -> String {
        if !self.per_channel { return self.filename.clone(); }
        match self.filename.rfind('/') {
            Some(i) => format!("{}/{}_{}", &self.filename[..i], channel, &self.filename[i+1..]),
            None => format!("{}_{}", channel, self.filename),
        }
    }
}
/// Progress callback: return false to cancel the mixdown.
pub trait MixdownCallback { fn progress(&mut self, fraction: f32) -> bool; }
impl<F: FnMut(f32) -> bool> MixdownCallback for F {
    fn progress(&mut self, fraction: f32) -> bool { self(fraction) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn mixdown_plan() {
        let p = MixdownParams{start:0,length:2500,buffersize:1000,filename:"out.wav".into(),bitrate:0,per_channel:true};
        assert_eq!(p.chunks(), vec![1000,1000,500]);
        assert_eq!(p.channel_filename(1), "1_out.wav");
        assert!(p.validate().is_ok());
    }
}
