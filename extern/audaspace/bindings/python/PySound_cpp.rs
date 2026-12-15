//! Python Sound: factory constructors and the immutable effect-chain graph, with sample rendering for generated sounds.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PySound.cpp` (2359 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PySound.cpp";
pub const ORIGINAL_LINES: u32 = 2359;
pub const STATUS: &str = "written-partial: CPython/NumPy glue, file/stream decoding, FFT convolver/binaural, RubberBand time-stretch and writer codecs not ported; sound graph, validation, specs/length and oscillator/envelope rendering implemented";

/// How a sound's samples are produced. Effect methods wrap the previous
/// sound in a new node, exactly like the Python API's immutable chaining.
#[derive(Debug, Clone, PartialEq)]
pub enum SoundKind {
    File { filename: String, stream: bool },
    Sine { frequency: f64 }, Square { frequency: f64 },
    Sawtooth { frequency: f64 }, Triangle { frequency: f64 },
    Silence,
    Buffer { samples: Vec<f32>, channels: i32 },
    List { random: bool, sounds: Vec<PySound> },
    Mutable { inner: Box<PySound> },
    Cache { inner: Box<PySound> },
    Limit { inner: Box<PySound>, start: f64, end: f64 },
    FadeIn { inner: Box<PySound>, start: f64, end: f64 },
    FadeOut { inner: Box<PySound>, start: f64, end: f64 },
    Volume { inner: Box<PySound>, volume: f32 },
    Pitch { inner: Box<PySound>, pitch: f64 },
    Loop { inner: Box<PySound>, count: i32 },
    Reverse { inner: Box<PySound> },
    Threshold { inner: Box<PySound> },
    Delay { inner: Box<PySound>, delay: f64 },
    Echo { inner: Box<PySound>, delay: f64, feedback: f32, add: f32 },
    Filter { inner: Box<PySound>, b: [f64; 3], a: [f64; 2] },
    Highpass { inner: Box<PySound>, frequency: f64, q: f64 },
    Lowpass { inner: Box<PySound>, frequency: f64, q: f64 },
    Envelope { inner: Box<PySound>, attack: f64, release: f64, threshold: f32, arthreshold: f32 },
    Adsr { inner: Box<PySound>, attack: f64, decay: f64, sustain: f32, release: f64 },
    Mix { a: Box<PySound>, b: Box<PySound> },
    Join { a: Box<PySound>, b: Box<PySound> },
    Sum { sounds: Vec<PySound> },
    Modulate { a: Box<PySound>, b: Box<PySound> },
    Rechannel { inner: Box<PySound>, channels: i32 },
    Resample { inner: Box<PySound>, rate: f64, quality: i32 },
    Accumulate { inner: Box<PySound>, additive: bool, square: bool, threshold: f32 },
    PeakDetector { inner: Box<PySound>, attack: f64, release: f64, threshold: f32, arthreshold: f32 },
    PingPong { inner: Box<PySound>, delay: f64, feedback: f32, add: f32 },
    Compress { inner: Box<PySound>, threshold: f32, ratio: f32, attack: f64, release: f64, makeup_gain: f32, knee: f32 },
    Sidechain { a: Box<PySound>, b: Box<PySound>, threshold: f32, ratio: f32 },
    Convolver { inner: Box<PySound>, impulse_response_id: u64, thread_pool_id: u64 },
    Binaural { inner: Box<PySound>, hrtf_id: u64, source_id: u64, thread_pool_id: u64 },
    TimeStretchPitchScale { inner: Box<PySound>, time_stretch: f64, pitch_scale: f64,
        quality: i32, preserve_formant: bool },
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs { pub rate: f64, pub channels: i32 }
#[derive(Debug, Clone, PartialEq)]
pub struct PySound { pub kind: SoundKind, pub specs: Specs, pub length: Option<f64> }
fn check_freq(f: f64) -> Result<(), String> {
    if f.is_finite() && f > 0.0 { Ok(()) } else { Err("frequency must be > 0".into()) }
}
impl PySound {
    fn generated(kind: SoundKind, rate: f64) -> Result<Self, String> {
        if !(rate > 0.0) { return Err("rate must be > 0".into()); }
        Ok(Self { kind, specs: Specs { rate, channels: 1 }, length: None })
    }
    pub fn file(filename: &str, stream: bool) -> Result<Self, String> {
        if filename.is_empty() { return Err("filename empty".into()); }
        Ok(Self { kind: SoundKind::File { filename: filename.into(), stream },
                  specs: Specs { rate: 0.0, channels: 0 }, length: None })
    }
    pub fn sine(frequency: f64, rate: f64) -> Result<Self, String> {
        check_freq(frequency)?; Self::generated(SoundKind::Sine { frequency }, rate)
    }
    pub fn square(frequency: f64, rate: f64) -> Result<Self, String> {
        check_freq(frequency)?; Self::generated(SoundKind::Square { frequency }, rate)
    }
    pub fn sawtooth(frequency: f64, rate: f64) -> Result<Self, String> {
        check_freq(frequency)?; Self::generated(SoundKind::Sawtooth { frequency }, rate)
    }
    pub fn triangle(frequency: f64, rate: f64) -> Result<Self, String> {
        check_freq(frequency)?; Self::generated(SoundKind::Triangle { frequency }, rate)
    }
    pub fn silence(rate: f64) -> Result<Self, String> { Self::generated(SoundKind::Silence, rate) }
    pub fn buffer(samples: Vec<f32>, rate: f64, channels: i32) -> Result<Self, String> {
        if !(1..=8).contains(&channels) { return Err("channels must be in 1..=8".into()); }
        if samples.len() % channels as usize != 0 {
            return Err("buffer length must be a multiple of channels".into());
        }
        let frames = samples.len() / channels as usize;
        let mut s = Self::generated(SoundKind::Buffer { samples, channels }, rate)?;
        s.specs.channels = channels;
        s.length = Some(frames as f64 / rate);
        Ok(s)
    }
    pub fn list(random: bool) -> Self {
        Self { kind: SoundKind::List { random, sounds: Vec::new() },
               specs: Specs { rate: 48000.0, channels: 1 }, length: None }
    }
    pub fn add_sound(&mut self, sound: PySound) -> Result<(), String> {
        match &mut self.kind {
            SoundKind::List { sounds, .. } => { sounds.push(sound); Ok(()) }
            _ => Err("addSound only works on a list sound".into()),
        }
    }
    pub fn mutable(inner: PySound) -> Self { Self::wrap(SoundKind::Mutable { inner: Box::new(inner) }) }
    fn wrap(kind: SoundKind) -> Self {
        // Specs/length are inherited by most wrappers; recomputed where needed.
        let (specs, length) = match &kind {
            SoundKind::Limit { inner, start, end } => (inner.specs, Some((end - start).max(0.0))),
            SoundKind::Loop { inner, count } => (inner.specs,
                if *count < 0 { None } else { inner.length.map(|l| l * (*count as f64 + 1.0)) }),
            SoundKind::Pitch { inner, pitch } => (inner.specs, inner.length.map(|l| l / pitch)),
            SoundKind::Delay { inner, delay } => (inner.specs, inner.length.map(|l| l + delay)),
            SoundKind::Join { a, b } => (a.specs, match (a.length, b.length) {
                (Some(x), Some(y)) => Some(x + y), _ => None }),
            SoundKind::Mix { a, b } | SoundKind::Modulate { a, b } => (a.specs, match (a.length, b.length) {
                (Some(x), Some(y)) => Some(x.min(y)), _ => None }),
            SoundKind::Rechannel { inner, channels } =>
                (Specs { rate: inner.specs.rate, channels: *channels }, inner.length),
            SoundKind::Resample { inner, rate, .. } =>
                (Specs { rate: *rate, channels: inner.specs.channels }, inner.length),
            SoundKind::TimeStretchPitchScale { inner, time_stretch, .. } =>
                (inner.specs, inner.length.map(|l| l * time_stretch)),
            _ => {
                let inner = kind_inner(&kind);
                match inner { Some(i) => (i.specs, i.length), None => (Specs{rate:48000.0,channels:1}, None) }
            }
        };
        Self { kind, specs, length }
    }
    pub fn cache(self) -> Self { Self::wrap(SoundKind::Cache { inner: Box::new(self) }) }
    pub fn limit(self, start: f64, end: f64) -> Result<Self, String> {
        if start < 0.0 || end < start { return Err("need 0 <= start <= end".into()); }
        Ok(Self::wrap(SoundKind::Limit { inner: Box::new(self), start, end }))
    }
    pub fn fadein(self, start: f64, end: f64) -> Result<Self, String> {
        if end < start { return Err("fade end before start".into()); }
        Ok(Self::wrap(SoundKind::FadeIn { inner: Box::new(self), start, end }))
    }
    pub fn fadeout(self, start: f64, end: f64) -> Result<Self, String> {
        if end < start { return Err("fade end before start".into()); }
        Ok(Self::wrap(SoundKind::FadeOut { inner: Box::new(self), start, end }))
    }
    pub fn volume(self, volume: f32) -> Self {
        Self::wrap(SoundKind::Volume { inner: Box::new(self), volume })
    }
    pub fn pitch(self, pitch: f64) -> Result<Self, String> {
        if !(pitch > 0.0) { return Err("pitch must be > 0".into()); }
        Ok(Self::wrap(SoundKind::Pitch { inner: Box::new(self), pitch }))
    }
    /// loop(count): -1 loops forever, 0 plays once more after the first pass
    /// in the engine's counting; length follows that convention.
    pub fn loop_count(self, count: i32) -> Self {
        Self::wrap(SoundKind::Loop { inner: Box::new(self), count })
    }
    pub fn reverse(self) -> Self { Self::wrap(SoundKind::Reverse { inner: Box::new(self) }) }
    pub fn threshold(self) -> Self { Self::wrap(SoundKind::Threshold { inner: Box::new(self) }) }
    pub fn delay(self, delay: f64) -> Result<Self, String> {
        if delay < 0.0 { return Err("delay must be >= 0".into()); }
        Ok(Self::wrap(SoundKind::Delay { inner: Box::new(self), delay }))
    }
    pub fn echo(self, delay: f64, feedback: f32, add: f32) -> Result<Self, String> {
        if delay < 0.0 { return Err("delay must be >= 0".into()); }
        Ok(Self::wrap(SoundKind::Echo { inner: Box::new(self), delay, feedback, add }))
    }
    pub fn filter(self, b: [f64; 3], a: [f64; 2]) -> Self {
        Self::wrap(SoundKind::Filter { inner: Box::new(self), b, a })
    }
    pub fn highpass(self, frequency: f64, q: f64) -> Result<Self, String> {
        check_freq(frequency)?;
        Ok(Self::wrap(SoundKind::Highpass { inner: Box::new(self), frequency, q }))
    }
    pub fn lowpass(self, frequency: f64, q: f64) -> Result<Self, String> {
        check_freq(frequency)?;
        Ok(Self::wrap(SoundKind::Lowpass { inner: Box::new(self), frequency, q }))
    }
    pub fn mix(self, other: PySound) -> Self {
        Self::wrap(SoundKind::Mix { a: Box::new(self), b: Box::new(other) })
    }
    pub fn join(self, other: PySound) -> Self {
        Self::wrap(SoundKind::Join { a: Box::new(self), b: Box::new(other) })
    }
    pub fn sum(sounds: Vec<PySound>) -> Result<Self, String> {
        if sounds.is_empty() { return Err("sum needs at least one sound".into()); }
        let specs = sounds[0].specs;
        let length = sounds.iter().filter_map(|s| s.length).reduce(f64::min);
        Ok(Self { kind: SoundKind::Sum { sounds }, specs, length })
    }
    pub fn modulate(self, other: PySound) -> Self {
        Self::wrap(SoundKind::Modulate { a: Box::new(self), b: Box::new(other) })
    }
    pub fn rechannel(self, channels: i32) -> Result<Self, String> {
        if !(1..=8).contains(&channels) { return Err("channels must be in 1..=8".into()); }
        Ok(Self::wrap(SoundKind::Rechannel { inner: Box::new(self), channels }))
    }
    pub fn resample(self, rate: f64, quality: i32) -> Result<Self, String> {
        if !(rate > 0.0) { return Err("rate must be > 0".into()); }
        if !(0..=3).contains(&quality) { return Err("quality must be in 0..=3".into()); }
        Ok(Self::wrap(SoundKind::Resample { inner: Box::new(self), rate, quality }))
    }
    pub fn convolver(self, impulse_response_id: u64, thread_pool_id: u64) -> Self {
        Self::wrap(SoundKind::Convolver { inner: Box::new(self), impulse_response_id, thread_pool_id })
    }
    pub fn binaural(self, hrtf_id: u64, source_id: u64, thread_pool_id: u64) -> Self {
        Self::wrap(SoundKind::Binaural { inner: Box::new(self), hrtf_id, source_id, thread_pool_id })
    }
    /// Render mono samples for generated/buffer sounds and simple wrappers.
    /// File, convolver, binaural and list sounds need the engine: Err.
    pub fn render(&self, frames: usize) -> Result<Vec<f32>, String> {
        let rate = self.specs.rate;
        let osc = |f: f64, shape: fn(f64) -> f64| -> Vec<f32> {
            (0..frames).map(|i| shape(f * i as f64 / rate) as f32).collect()
        };
        match &self.kind {
            SoundKind::Silence => Ok(vec![0.0; frames]),
            SoundKind::Sine { frequency } =>
                Ok(osc(*frequency, |p| (2.0 * std::f64::consts::PI * p).sin())),
            SoundKind::Square { frequency } =>
                Ok(osc(*frequency, |p| if p.fract() < 0.5 { 1.0 } else { -1.0 })),
            SoundKind::Sawtooth { frequency } =>
                Ok(osc(*frequency, |p| 2.0 * p.fract() - 1.0)),
            SoundKind::Triangle { frequency } =>
                Ok(osc(*frequency, |p| 2.0 * (2.0 * p.fract() - 1.0).abs() - 1.0)),
            SoundKind::Buffer { samples, channels } => {
                let ch = (*channels).max(1) as usize;
                Ok((0..frames).map(|i| samples.get(i * ch).copied().unwrap_or(0.0)).collect())
            }
            SoundKind::Volume { inner, volume } =>
                Ok(inner.render(frames)?.iter().map(|s| s * volume).collect()),
            SoundKind::Threshold { inner } =>
                Ok(inner.render(frames)?.iter().map(|s| if *s >= 0.0 { 1.0 } else { -1.0 }).collect()),
            SoundKind::Limit { inner, start, end } => {
                let skip = (start * rate) as usize;
                let take = ((end - start) * rate) as usize;
                let all = inner.render(skip + take.min(frames))?;
                let mut out: Vec<f32> = all.into_iter().skip(skip).take(frames).collect();
                out.resize(frames, 0.0);
                Ok(out)
            }
            SoundKind::FadeIn { inner, start, end } => {
                let mut out = inner.render(frames)?;
                for (i, s) in out.iter_mut().enumerate() {
                    let t = i as f64 / rate;
                    *s *= if t <= *start { 0.0 } else if t >= *end { 1.0 }
                          else { ((t - start) / (end - start)) as f32 };
                }
                Ok(out)
            }
            SoundKind::FadeOut { inner, start, end } => {
                let mut out = inner.render(frames)?;
                for (i, s) in out.iter_mut().enumerate() {
                    let t = i as f64 / rate;
                    *s *= if t <= *start { 1.0 } else if t >= *end { 0.0 }
                          else { (1.0 - (t - start) / (end - start)) as f32 };
                }
                Ok(out)
            }
            SoundKind::Mix { a, b } => {
                let (x, y) = (a.render(frames)?, b.render(frames)?);
                Ok(x.iter().zip(&y).map(|(p, q)| p + q).collect())
            }
            SoundKind::Modulate { a, b } => {
                let (x, y) = (a.render(frames)?, b.render(frames)?);
                Ok(x.iter().zip(&y).map(|(p, q)| p * q).collect())
            }
            SoundKind::Join { a, b } => {
                let a_len = a.length.map(|l| (l * rate) as usize).unwrap_or(frames);
                let mut out = a.render(a_len.min(frames))?;
                if out.len() < frames { out.extend(b.render(frames - out.len())?); }
                out.resize(frames, 0.0);
                Ok(out)
            }
            SoundKind::Reverse { inner } => {
                let mut out = inner.render(frames)?;
                out.reverse();
                Ok(out)
            }
            SoundKind::Delay { inner, delay } => {
                let d = (delay * rate) as usize;
                let mut out = vec![0.0f32; d.min(frames)];
                if frames > d { out.extend(inner.render(frames - d)?); }
                Ok(out)
            }
            SoundKind::Cache { inner } | SoundKind::Mutable { inner } => inner.render(frames),
            _ => Err("sound kind needs the audaspace engine to render".into()),
        }
    }
}
fn kind_inner(kind: &SoundKind) -> Option<&PySound> {
    match kind {
        SoundKind::Mutable { inner } | SoundKind::Cache { inner }
        | SoundKind::Reverse { inner } | SoundKind::Threshold { inner }
        | SoundKind::FadeIn { inner, .. } | SoundKind::FadeOut { inner, .. }
        | SoundKind::Volume { inner, .. } | SoundKind::Echo { inner, .. }
        | SoundKind::Filter { inner, .. } | SoundKind::Highpass { inner, .. }
        | SoundKind::Lowpass { inner, .. } | SoundKind::Envelope { inner, .. }
        | SoundKind::Adsr { inner, .. } | SoundKind::Accumulate { inner, .. }
        | SoundKind::PeakDetector { inner, .. } | SoundKind::PingPong { inner, .. }
        | SoundKind::Compress { inner, .. } | SoundKind::Convolver { inner, .. }
        | SoundKind::Binaural { inner, .. } => Some(inner),
        _ => None,
    }
}
/// write(filename, rate, channels, format, container, codec, bitrate, buffersize)
#[derive(Debug, Clone, PartialEq)]
pub struct WriteRequest {
    pub filename: String, pub rate: f64, pub channels: i32, pub format: i32,
    pub container: i32, pub codec: i32, pub bitrate: u32, pub buffersize: u32,
}
impl WriteRequest {
    pub fn validate(&self) -> Result<(), String> {
        if self.filename.is_empty() { return Err("filename empty".into()); }
        if !(self.rate > 0.0) { return Err("rate must be > 0".into()); }
        if !(1..=8).contains(&self.channels) { return Err("channels must be in 1..=8".into()); }
        if self.container == 0 || self.codec == 0 {
            return Err("container and codec must not be INVALID".into());
        }
        if self.buffersize == 0 { return Err("buffersize must be > 0".into()); }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn chain_and_render() {
        let s = PySound::sine(440.0, 44100.0).unwrap()
            .limit(0.0, 0.5).unwrap().fadein(0.0, 0.05).unwrap().volume(0.5);
        assert_eq!(s.length, Some(0.5));
        let samples = s.render(4410).unwrap();
        assert_eq!(samples[0], 0.0);
        assert!(samples.iter().all(|v| v.abs() <= 0.5));
        let sq = PySound::sine(440.0, 44100.0).unwrap().threshold();
        assert!(sq.render(100).unwrap().iter().all(|v| *v == 1.0 || *v == -1.0));
        let joined = PySound::silence(10.0).unwrap().limit(0.0, 1.0).unwrap()
            .join(PySound::buffer(vec![1.0; 10], 10.0, 1).unwrap());
        assert_eq!(joined.length, Some(2.0));
        assert_eq!(joined.render(15).unwrap()[14], 1.0);
        assert!(PySound::sine(-1.0, 44100.0).is_err());
        assert!(PySound::file("", false).is_err());
    }
}
