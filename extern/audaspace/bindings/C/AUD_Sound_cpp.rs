//! Rust counterpart of audaspace `AUD_Sound.cpp`
//! (Apache-2.0, © Jörg Müller).
//!
//! The C++ body is the largest C binding: spec conversion helpers,
//! then one forwarding function per sound constructor/effect, each
//! wrapping the corresponding `aud::` sound class in a shared
//! pointer and converting exceptions to null. Here a sound is a
//! node graph that can be rendered to interleaved float samples:
//! generators, buffers, and the effect wrappers with their actual
//! DSP (fades, ADSR, IIR filter, echo, compressor gain computer,
//! rechannel/resample, join/mix/modulate, list, ...). File
//! decoding/encoding and the FFT/Rubber-Band effects are the
//! unported parts named in STATUS.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Sound.cpp";
pub const ORIGINAL_LINES: u32 = 909;
pub const STATUS: &str = "written-partial: file decode/encode (FFmpeg/libsndfile), AUD_Sound_Convolver/Binaural/equalize (FFTW) and Rubber Band time-stretch not ported; node-graph rendering of generators and DSP effects provided";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum Channels {
    #[default]
    Invalid = 0,
    Mono = 1,
    Stereo = 2,
    StereoLfe = 3,
    Surround4 = 4,
    Surround5 = 5,
    Surround51 = 6,
    Surround61 = 7,
    Surround71 = 8,
}

impl Channels {
    pub fn count(self) -> usize {
        self as usize
    }
    pub fn from_count(n: usize) -> Self {
        match n {
            1 => Self::Mono,
            2 => Self::Stereo,
            3 => Self::StereoLfe,
            4 => Self::Surround4,
            5 => Self::Surround5,
            6 => Self::Surround51,
            7 => Self::Surround61,
            8 => Self::Surround71,
            _ => Self::Invalid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs {
    pub rate: f64,
    pub channels: Channels,
}

impl Default for Specs {
    fn default() -> Self {
        Self { rate: 48000.0, channels: Channels::Stereo }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waveform {
    Sine,
    Square,
    Sawtooth,
    Triangle,
}

impl Waveform {
    /// Sample at phase `p` in cycles (fractional part used).
    pub fn sample(self, p: f64) -> f32 {
        let f = p - p.floor();
        match self {
            Self::Sine => (f * std::f64::consts::TAU).sin() as f32,
            Self::Square => {
                if f < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            Self::Sawtooth => (2.0 * f - 1.0) as f32,
            Self::Triangle => {
                if f < 0.5 {
                    (4.0 * f - 1.0) as f32
                } else {
                    (3.0 - 4.0 * f) as f32
                }
            }
        }
    }
}

/// A sound node. Effects own their input(s), mirroring the shared
/// ownership of the C++ graph (cloning a sound shares structure
/// here by deep copy; `cache` materialises samples).
#[derive(Debug, Clone, PartialEq)]
pub enum Sound {
    Silence { rate: f64 },
    Generator { waveform: Waveform, frequency: f32, rate: f64 },
    Buffer { data: Vec<f32>, specs: Specs },
    Volume { input: Box<Sound>, volume: f32 },
    FadeIn { input: Box<Sound>, start: f32, length: f32 },
    FadeOut { input: Box<Sound>, start: f32, length: f32 },
    Limit { input: Box<Sound>, start: f32, end: f32 },
    Loop { input: Box<Sound>, count: i32 },
    Reverse { input: Box<Sound> },
    PingPong { input: Box<Sound> },
    Delay { input: Box<Sound>, delay: f32 },
    Threshold { input: Box<Sound>, threshold: f32 },
    Sum { input: Box<Sound> },
    Accumulate { input: Box<Sound>, additive: bool },
    Adsr { input: Box<Sound>, attack: f32, decay: f32, sustain: f32, release: f32 },
    Envelope { input: Box<Sound>, attack: f32, release: f32, threshold: f32, arthreshold: f32 },
    Filter { input: Box<Sound>, b: Vec<f32>, a: Vec<f32> },
    HighPass { input: Box<Sound>, frequency: f32, q: f32 },
    LowPass { input: Box<Sound>, frequency: f32, q: f32 },
    Pitch { input: Box<Sound>, factor: f32 },
    Rechannel { input: Box<Sound>, channels: Channels },
    Resample { input: Box<Sound>, rate: f64 },
    Echo { input: Box<Sound>, delay: f32, feedback: f32, mix: f32 },
    PeakDetector { input: Box<Sound> },
    Compress {
        input: Box<Sound>,
        sidechain: Option<Box<Sound>>,
        threshold: f32,
        ratio: f32,
        attack: f32,
        release: f32,
        makeup_gain: f32,
        knee: f32,
    },
    Join { first: Box<Sound>, second: Box<Sound> },
    Mix { first: Box<Sound>, second: Box<Sound> },
    Modulate { first: Box<Sound>, second: Box<Sound> },
    List { sounds: Vec<Sound>, random: bool },
    /// `AUD_Sound_mutable`: wrapper whose input can be swapped;
    /// modelled as a plain indirection.
    Mutable { input: Box<Sound> },
}

impl Sound {
    // ---- sources (`AUD_Sound_sine` etc.) ----

    pub fn silence(rate: f64) -> Self {
        Self::Silence { rate }
    }
    pub fn sine(frequency: f32, rate: f64) -> Self {
        Self::Generator { waveform: Waveform::Sine, frequency, rate }
    }
    pub fn square(frequency: f32, rate: f64) -> Self {
        Self::Generator { waveform: Waveform::Square, frequency, rate }
    }
    pub fn sawtooth(frequency: f32, rate: f64) -> Self {
        Self::Generator { waveform: Waveform::Sawtooth, frequency, rate }
    }
    pub fn triangle(frequency: f32, rate: f64) -> Self {
        Self::Generator { waveform: Waveform::Triangle, frequency, rate }
    }

    /// `AUD_Sound_buffer`: interleaved float samples.
    pub fn buffer(data: Vec<f32>, specs: Specs) -> Option<Self> {
        let ch = specs.channels.count();
        if ch == 0 || specs.rate <= 0.0 || data.len() % ch != 0 {
            return None;
        }
        Some(Self::Buffer { data, specs })
    }

    pub fn list(random: bool) -> Self {
        Self::List { sounds: Vec::new(), random }
    }

    /// `AUD_SoundList_addSound`.
    pub fn list_add(&mut self, sound: Sound) -> bool {
        match self {
            Self::List { sounds, .. } => {
                sounds.push(sound);
                true
            }
            _ => false,
        }
    }

    // ---- inspection ----

    /// `AUD_Sound_getSpecs`.
    pub fn specs(&self) -> Specs {
        match self {
            Self::Silence { rate } => Specs { rate: *rate, channels: Channels::Mono },
            Self::Generator { rate, .. } => Specs { rate: *rate, channels: Channels::Mono },
            Self::Buffer { specs, .. } => *specs,
            Self::Rechannel { channels, input } => {
                Specs { rate: input.specs().rate, channels: *channels }
            }
            Self::Resample { rate, input } => {
                Specs { rate: *rate, channels: input.specs().channels }
            }
            Self::Sum { input } => Specs { rate: input.specs().rate, channels: Channels::Mono },
            Self::Join { first, .. } | Self::Mix { first, .. } | Self::Modulate { first, .. } => {
                first.specs()
            }
            Self::List { sounds, .. } => sounds.first().map(|s| s.specs()).unwrap_or_default(),
            Self::Volume { input, .. }
            | Self::FadeIn { input, .. }
            | Self::FadeOut { input, .. }
            | Self::Limit { input, .. }
            | Self::Loop { input, .. }
            | Self::Reverse { input }
            | Self::PingPong { input }
            | Self::Delay { input, .. }
            | Self::Threshold { input, .. }
            | Self::Accumulate { input, .. }
            | Self::Adsr { input, .. }
            | Self::Envelope { input, .. }
            | Self::Filter { input, .. }
            | Self::HighPass { input, .. }
            | Self::LowPass { input, .. }
            | Self::Pitch { input, .. }
            | Self::Echo { input, .. }
            | Self::PeakDetector { input }
            | Self::Compress { input, .. }
            | Self::Mutable { input } => input.specs(),
        }
    }

    /// Length in frames; `None` for endless (generator, silence,
    /// infinite loop) — C returns -1 there.
    pub fn length_frames(&self) -> Option<usize> {
        match self {
            Self::Silence { .. } | Self::Generator { .. } => None,
            Self::Buffer { data, specs } => Some(data.len() / specs.channels.count().max(1)),
            Self::Limit { input, start, end } => {
                let rate = input.specs().rate;
                let want = ((end - start).max(0.0) as f64 * rate) as usize;
                Some(match input.length_frames() {
                    Some(n) => want.min(n.saturating_sub((*start as f64 * rate) as usize)),
                    None => want,
                })
            }
            Self::Loop { input, count } => {
                if *count < 0 {
                    None
                } else {
                    input.length_frames().map(|n| n * (*count as usize + 1))
                }
            }
            Self::PingPong { input } => input.length_frames().map(|n| n.saturating_mul(2)),
            Self::Delay { input, delay } => input
                .length_frames()
                .map(|n| n + (*delay as f64 * input.specs().rate) as usize),
            Self::Pitch { input, factor } => {
                if *factor > 0.0 {
                    input.length_frames().map(|n| (n as f64 / *factor as f64) as usize)
                } else {
                    None
                }
            }
            Self::Resample { input, rate } => {
                let in_rate = input.specs().rate;
                input.length_frames().map(|n| (n as f64 * rate / in_rate) as usize)
            }
            Self::Join { first, second } => match (first.length_frames(), second.length_frames()) {
                (Some(a), Some(b)) => Some(a + b),
                _ => None,
            },
            Self::Mix { first, second } | Self::Modulate { first, second } => {
                match (first.length_frames(), second.length_frames()) {
                    (Some(a), Some(b)) => Some(a.max(b)),
                    _ => None,
                }
            }
            Self::List { sounds, .. } => {
                let mut total = 0usize;
                for s in sounds {
                    total += s.length_frames()?;
                }
                Some(total)
            }
            Self::Volume { input, .. }
            | Self::FadeIn { input, .. }
            | Self::FadeOut { input, .. }
            | Self::Reverse { input }
            | Self::Threshold { input, .. }
            | Self::Sum { input }
            | Self::Accumulate { input, .. }
            | Self::Adsr { input, .. }
            | Self::Envelope { input, .. }
            | Self::Filter { input, .. }
            | Self::HighPass { input, .. }
            | Self::LowPass { input, .. }
            | Self::Rechannel { input, .. }
            | Self::Echo { input, .. }
            | Self::PeakDetector { input }
            | Self::Compress { input, .. }
            | Self::Mutable { input } => input.length_frames(),
        }
    }

    /// `AUD_Sound_getLength` (samples per channel, -1 unknown).
    pub fn length(&self) -> i32 {
        self.length_frames().map(|n| n as i32).unwrap_or(-1)
    }

    /// `AUD_Sound_cache`: materialise up to `max_frames` into a buffer.
    pub fn cache(&self, max_frames: usize) -> Sound {
        let specs = self.specs();
        Sound::Buffer { data: self.render(max_frames), specs }
    }

    /// `AUD_Sound_data`: decode fully (bounded for endless sounds).
    pub fn data(&self, max_frames: usize) -> (Vec<f32>, Specs) {
        (self.render(max_frames), self.specs())
    }

    // ---- rendering ----

    /// Render up to `max_frames` interleaved frames. Finite sounds
    /// shorter than that render at their natural length.
    pub fn render(&self, max_frames: usize) -> Vec<f32> {
        let frames = match self.length_frames() {
            Some(n) => n.min(max_frames),
            None => max_frames,
        };
        self.render_frames(frames)
    }

    fn render_frames(&self, frames: usize) -> Vec<f32> {
        let ch = self.specs().channels.count().max(1);
        match self {
            Self::Silence { .. } => vec![0.0; frames * ch],
            Self::Generator { waveform, frequency, rate } => (0..frames)
                .map(|i| waveform.sample(*frequency as f64 * i as f64 / rate))
                .collect(),
            Self::Buffer { data, .. } => {
                let mut out = data.clone();
                out.truncate(frames * ch);
                out
            }
            Self::Volume { input, volume } => {
                input.render(frames).iter().map(|s| s * volume).collect()
            }
            Self::FadeIn { input, start, length } => {
                let rate = input.specs().rate;
                input
                    .render(frames)
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let t = (i / ch) as f64 / rate;
                        let g = if *length <= 0.0 {
                            if t >= *start as f64 { 1.0 } else { 0.0 }
                        } else {
                            ((t - *start as f64) / *length as f64).clamp(0.0, 1.0)
                        };
                        s * g as f32
                    })
                    .collect()
            }
            Self::FadeOut { input, start, length } => {
                let rate = input.specs().rate;
                input
                    .render(frames)
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let t = (i / ch) as f64 / rate;
                        let g = if *length <= 0.0 {
                            if t >= *start as f64 { 0.0 } else { 1.0 }
                        } else {
                            (1.0 - (t - *start as f64) / *length as f64).clamp(0.0, 1.0)
                        };
                        s * g as f32
                    })
                    .collect()
            }
            Self::Limit { input, start, end } => {
                let rate = input.specs().rate;
                let skip = (*start as f64 * rate) as usize;
                let all = input.render(skip + frames);
                let _ = end;
                all.into_iter().skip(skip * ch).take(frames * ch).collect()
            }
            Self::Loop { input, .. } => {
                // Finite inputs render at natural length; endless
                // inputs render exactly what is needed.
                let one = input.render(frames);
                if one.is_empty() {
                    return Vec::new();
                }
                let mut out = Vec::with_capacity(frames * ch);
                while out.len() < frames * ch {
                    out.extend_from_slice(&one);
                }
                out.truncate(frames * ch);
                out
            }
            Self::Reverse { input } => {
                let mut data = input.render(frames);
                for frame in data.chunks_exact_mut(ch) {
                    frame.reverse();
                }
                // Reverse frame order, keeping channel order per frame.
                let mut out = Vec::with_capacity(data.len());
                for frame in data.chunks_exact(ch).rev() {
                    let mut f: Vec<f32> = frame.to_vec();
                    f.reverse();
                    out.extend(f);
                }
                out
            }
            Self::PingPong { input } => {
                let fwd = input.render(frames);
                let mut out = fwd.clone();
                for frame in fwd.chunks_exact(ch).rev() {
                    out.extend_from_slice(frame);
                }
                out.truncate(frames * ch);
                out
            }
            Self::Delay { input, delay } => {
                let rate = input.specs().rate;
                let delay_frames = (*delay as f64 * rate).max(0.0) as usize;
                let mut out = vec![0.0; delay_frames.min(frames) * ch];
                out.extend(input.render(frames.saturating_sub(delay_frames)));
                out.truncate(frames * ch);
                out
            }
            Self::Threshold { input, threshold } => input
                .render(frames)
                .iter()
                .map(|s| if s.abs() >= *threshold { *s } else { 0.0 })
                .collect(),
            Self::Sum { input } => {
                let in_ch = input.specs().channels.count().max(1);
                input
                    .render(frames)
                    .chunks_exact(in_ch)
                    .map(|f| f.iter().sum::<f32>() / in_ch as f32)
                    .collect()
            }
            Self::Accumulate { input, additive } => {
                let mut acc = vec![0.0f32; ch];
                input
                    .render(frames)
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let c = i % ch;
                        if *additive {
                            acc[c] += s;
                        } else {
                            acc[c] = (acc[c] + s.abs()).max(0.0);
                        }
                        acc[c]
                    })
                    .collect()
            }
            Self::Adsr { input, attack, decay, sustain, release } => {
                let rate = input.specs().rate;
                let total = frames as f64 / rate;
                input
                    .render(frames)
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let t = (i / ch) as f64 / rate;
                        s * adsr_gain(t, total, *attack, *decay, *sustain, *release)
                    })
                    .collect()
            }
            Self::Envelope { input, attack, release, threshold, arthreshold } => {
                // Gate: follow input level with attack/release
                // smoothing; pass signal scaled by gate openness.
                let rate = input.specs().rate as f32;
                let a_coef = coef(*attack, rate);
                let r_coef = coef(*release, rate);
                let mut level = 0.0f32;
                input
                    .render(frames)
                    .iter()
                    .map(|s| {
                        let target = s.abs();
                        let c = if target > level { a_coef } else { r_coef };
                        level += c * (target - level);
                        let gate = if level >= *threshold {
                            1.0
                        } else if level <= *arthreshold {
                            0.0
                        } else {
                            (level - arthreshold) / (threshold - arthreshold).max(1e-9)
                        };
                        s * gate
                    })
                    .collect()
            }
            Self::Filter { input, b, a } => iir_filter(&input.render(frames), ch, b, a),
            Self::HighPass { input, frequency, q } => {
                let (b, a) = biquad(input.specs().rate, *frequency, *q, true);
                iir_filter(&input.render(frames), ch, &b, &a)
            }
            Self::LowPass { input, frequency, q } => {
                let (b, a) = biquad(input.specs().rate, *frequency, *q, false);
                iir_filter(&input.render(frames), ch, &b, &a)
            }
            Self::Pitch { input, factor } => {
                if *factor <= 0.0 {
                    return vec![0.0; frames * ch];
                }
                let need = (frames as f64 * *factor as f64).ceil() as usize + 1;
                resample_linear(&input.render(need), ch, *factor as f64, frames)
            }
            Self::Rechannel { input, channels } => {
                let in_ch = input.specs().channels.count().max(1);
                let out_ch = channels.count().max(1);
                let mut out = Vec::with_capacity(frames * out_ch);
                for frame in input.render(frames).chunks_exact(in_ch) {
                    if out_ch == 1 {
                        out.push(frame.iter().sum::<f32>() / in_ch as f32);
                    } else if in_ch == 1 {
                        out.extend(std::iter::repeat(frame[0]).take(out_ch));
                    } else {
                        for c in 0..out_ch {
                            out.push(frame[c.min(in_ch - 1)]);
                        }
                    }
                }
                out
            }
            Self::Resample { input, rate } => {
                let ratio = input.specs().rate / rate;
                let need = (frames as f64 * ratio).ceil() as usize + 1;
                resample_linear(&input.render(need), ch, ratio, frames)
            }
            Self::Echo { input, delay, feedback, mix } => {
                let rate = input.specs().rate;
                let delay_frames = ((*delay as f64 * rate) as usize).max(1);
                let mut out = input.render(frames);
                let fb = feedback.clamp(-0.99, 0.99);
                for i in delay_frames * ch..out.len() {
                    out[i] += fb * out[i - delay_frames * ch];
                }
                let m = mix.clamp(0.0, 1.0);
                let dry = input.render(frames);
                out.iter()
                    .zip(dry.iter())
                    .map(|(wet, d)| d * (1.0 - m) + wet * m)
                    .collect()
            }
            Self::PeakDetector { input } => {
                let mut peak = vec![0.0f32; ch];
                input
                    .render(frames)
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let c = i % ch;
                        peak[c] = peak[c].max(s.abs());
                        peak[c]
                    })
                    .collect()
            }
            Self::Compress {
                input,
                sidechain,
                threshold,
                ratio,
                attack,
                release,
                makeup_gain,
                knee,
            } => {
                let rate = input.specs().rate as f32;
                let a_coef = coef(*attack, rate);
                let r_coef = coef(*release, rate);
                let detector_src = match sidechain {
                    Some(sc) => sc.render(frames),
                    None => input.render(frames),
                };
                let mut level = 0.0f32;
                let mut gains = Vec::with_capacity(frames);
                for frame in detector_src.chunks_exact(ch) {
                    let target = frame.iter().fold(0.0f32, |m, s| m.max(s.abs()));
                    let c = if target > level { a_coef } else { r_coef };
                    level += c * (target - level);
                    gains.push(compressor_gain(level, *threshold, *ratio, *knee) * makeup_gain);
                }
                input
                    .render(frames)
                    .iter()
                    .enumerate()
                    .map(|(i, s)| s * gains.get(i / ch).copied().unwrap_or(1.0))
                    .collect()
            }
            Self::Join { first, second } => {
                let mut out = first.render(frames);
                let done = out.len() / ch;
                if done < frames {
                    out.extend(second.render(frames - done));
                }
                out.truncate(frames * ch);
                out
            }
            Self::Mix { first, second } => {
                let a = first.render(frames);
                let b = second.render(frames);
                (0..frames * ch)
                    .map(|i| a.get(i).copied().unwrap_or(0.0) + b.get(i).copied().unwrap_or(0.0))
                    .collect()
            }
            Self::Modulate { first, second } => {
                let a = first.render(frames);
                let b = second.render(frames);
                (0..frames * ch)
                    .map(|i| a.get(i).copied().unwrap_or(0.0) * b.get(i).copied().unwrap_or(0.0))
                    .collect()
            }
            Self::List { sounds, random } => {
                // Deterministic order even for "random" lists: the
                // C++ shuffles with rand(); rendering here keeps
                // list order so results are reproducible. The flag
                // is preserved on the node.
                let _ = random;
                let mut out = Vec::new();
                for s in sounds {
                    if out.len() / ch >= frames {
                        break;
                    }
                    out.extend(s.render(frames - out.len() / ch));
                }
                out.truncate(frames * ch);
                out
            }
            Self::Mutable { input } => input.render(frames),
        }
    }
}

/// One-pole smoothing coefficient for a time constant in seconds.
fn coef(seconds: f32, rate: f32) -> f32 {
    if seconds <= 0.0 || rate <= 0.0 {
        1.0
    } else {
        1.0 - (-1.0 / (seconds * rate)).exp()
    }
}

/// ADSR gain at time `t` of a sound lasting `total` seconds; the
/// release phase is anchored to the end of the sound.
fn adsr_gain(t: f64, total: f64, attack: f32, decay: f32, sustain: f32, release: f32) -> f32 {
    let (a, d, r) = (attack as f64, decay as f64, release as f64);
    let sustain = sustain.clamp(0.0, 1.0);
    if t < a && a > 0.0 {
        (t / a) as f32
    } else if t < a + d && d > 0.0 {
        1.0 - (1.0 - sustain) * ((t - a) / d) as f32
    } else if r > 0.0 && t > total - r {
        sustain * ((total - t) / r).clamp(0.0, 1.0) as f32
    } else {
        sustain.max(if a == 0.0 && d == 0.0 { 1.0 } else { sustain })
    }
}

/// RBJ biquad coefficients (lowpass/highpass), normalised so a[0]=1.
fn biquad(rate: f64, frequency: f32, q: f32, highpass: bool) -> (Vec<f32>, Vec<f32>) {
    let f = (frequency as f64).clamp(10.0, rate * 0.49);
    let q = if q > 0.0 { q as f64 } else { std::f64::consts::FRAC_1_SQRT_2 };
    let w = std::f64::consts::TAU * f / rate;
    let alpha = w.sin() / (2.0 * q);
    let cos = w.cos();
    let (b0, b1, b2) = if highpass {
        ((1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0)
    } else {
        ((1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0)
    };
    let a0 = 1.0 + alpha;
    (
        vec![(b0 / a0) as f32, (b1 / a0) as f32, (b2 / a0) as f32],
        vec![1.0, (-2.0 * cos / a0) as f32, ((1.0 - alpha) / a0) as f32],
    )
}

/// Direct-form IIR: y[n] = sum(b[k] x[n-k]) - sum(a[k] y[n-k], k>=1),
/// per channel. `a[0]` is assumed 1 (audiospace convention).
fn iir_filter(input: &[f32], channels: usize, b: &[f32], a: &[f32]) -> Vec<f32> {
    let frames = input.len() / channels.max(1);
    let mut out = vec![0.0f32; input.len()];
    for n in 0..frames {
        for c in 0..channels {
            let mut y = 0.0f32;
            for (k, &bk) in b.iter().enumerate() {
                if n >= k {
                    y += bk * input[(n - k) * channels + c];
                }
            }
            for (k, &ak) in a.iter().enumerate().skip(1) {
                if n >= k {
                    y -= ak * out[(n - k) * channels + c];
                }
            }
            out[n * channels + c] = y;
        }
    }
    out
}

/// Linear-interpolation resample: output frame i reads input at
/// i*ratio. (C++ default quality is also linear; higher JOS
/// qualities are part of the unported resampler.)
fn resample_linear(input: &[f32], channels: usize, ratio: f64, out_frames: usize) -> Vec<f32> {
    let in_frames = input.len() / channels.max(1);
    let mut out = Vec::with_capacity(out_frames * channels);
    for i in 0..out_frames {
        let pos = i as f64 * ratio;
        let idx = pos.floor() as usize;
        let frac = (pos - idx as f64) as f32;
        for c in 0..channels {
            let s0 = if idx < in_frames { input[idx * channels + c] } else { 0.0 };
            let s1 = if idx + 1 < in_frames { input[(idx + 1) * channels + c] } else { 0.0 };
            out.push(s0 + frac * (s1 - s0));
        }
    }
    out
}

/// Compressor gain (linear) for detector `level`: soft-knee static
/// curve in the dB domain. Threshold/knee in dB, ratio >= 1.
fn compressor_gain(level: f32, threshold_db: f32, ratio: f32, knee_db: f32) -> f32 {
    if level <= 0.0 || ratio <= 1.0 {
        return 1.0;
    }
    let level_db = 20.0 * level.log10();
    let over = level_db - threshold_db;
    let knee = knee_db.max(0.0);
    let compressed_over = if over <= -knee / 2.0 {
        over
    } else if over >= knee / 2.0 || knee == 0.0 {
        over / ratio
    } else {
        // Quadratic soft-knee interpolation.
        let x = over + knee / 2.0;
        over + (1.0 / ratio - 1.0) * x * x / (2.0 * knee)
    };
    let gain_db = compressed_over - over;
    10f32.powf(gain_db / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mono(data: Vec<f32>) -> Sound {
        Sound::buffer(data, Specs { rate: 4.0, channels: Channels::Mono }).unwrap()
    }

    #[test]
    fn generators_and_specs() {
        let s = Sound::sine(1.0, 4.0);
        assert_eq!(s.length(), -1);
        let out = s.render(4);
        assert!(out[0].abs() < 1e-6 && (out[1] - 1.0).abs() < 1e-6);
        assert_eq!(Sound::square(1.0, 4.0).render(4), vec![1.0, 1.0, -1.0, -1.0]);
    }

    #[test]
    fn buffer_volume_fade_limit() {
        let s = mono(vec![1.0, 1.0, 1.0, 1.0]);
        let v = Sound::Volume { input: Box::new(s.clone()), volume: 0.5 };
        assert_eq!(v.render(4), vec![0.5; 4]);
        let f = Sound::FadeIn { input: Box::new(s.clone()), start: 0.0, length: 1.0 };
        assert_eq!(f.render(4), vec![0.0, 0.25, 0.5, 0.75]);
        let l = Sound::Limit { input: Box::new(s), start: 0.25, end: 0.75 };
        assert_eq!(l.length(), 2);
        assert_eq!(l.render(10), vec![1.0, 1.0]);
    }

    #[test]
    fn loop_reverse_pingpong_join_mix() {
        let s = mono(vec![1.0, 2.0]);
        let l = Sound::Loop { input: Box::new(s.clone()), count: 1 };
        assert_eq!(l.render(10), vec![1.0, 2.0, 1.0, 2.0]);
        let r = Sound::Reverse { input: Box::new(s.clone()) };
        assert_eq!(r.render(2), vec![2.0, 1.0]);
        let p = Sound::PingPong { input: Box::new(s.clone()) };
        assert_eq!(p.render(4), vec![1.0, 2.0, 2.0, 1.0]);
        let j = Sound::Join { first: Box::new(s.clone()), second: Box::new(mono(vec![3.0])) };
        assert_eq!(j.render(10), vec![1.0, 2.0, 3.0]);
        let m = Sound::Mix { first: Box::new(s.clone()), second: Box::new(mono(vec![10.0])) };
        assert_eq!(m.render(2), vec![11.0, 2.0]);
        let md = Sound::Modulate { first: Box::new(s), second: Box::new(mono(vec![0.5, 0.5])) };
        assert_eq!(md.render(2), vec![0.5, 1.0]);
    }

    #[test]
    fn rechannel_and_sum() {
        let stereo = Sound::buffer(
            vec![1.0, 3.0, 2.0, 4.0],
            Specs { rate: 48000.0, channels: Channels::Stereo },
        )
        .unwrap();
        let sum = Sound::Sum { input: Box::new(stereo.clone()) };
        assert_eq!(sum.specs().channels, Channels::Mono);
        assert_eq!(sum.render(2), vec![2.0, 3.0]);
        let mono_s = Sound::Rechannel { input: Box::new(stereo), channels: Channels::Mono };
        assert_eq!(mono_s.render(2), vec![2.0, 3.0]);
    }

    #[test]
    fn filter_and_echo_and_threshold() {
        // Moving-average FIR.
        let s = mono(vec![1.0, 0.0, 0.0, 0.0]);
        let f = Sound::Filter { input: Box::new(s.clone()), b: vec![0.5, 0.5], a: vec![1.0] };
        assert_eq!(f.render(4), vec![0.5, 0.5, 0.0, 0.0]);
        let t = Sound::Threshold { input: Box::new(mono(vec![0.1, 0.9])), threshold: 0.5 };
        assert_eq!(t.render(2), vec![0.0, 0.9]);
        let e = Sound::Echo { input: Box::new(s), delay: 0.25, feedback: 0.5, mix: 1.0 };
        assert_eq!(e.render(4), vec![1.0, 0.5, 0.25, 0.125]);
    }

    #[test]
    fn compressor_reduces_loud_signal() {
        assert_eq!(compressor_gain(0.1, -20.0, 4.0, 0.0), 1.0);
        let g = compressor_gain(1.0, -20.0, 4.0, 0.0);
        assert!(g < 0.3 && g > 0.0);
        // Soft knee is gentler near threshold than hard knee.
        let hard = compressor_gain(0.2, -20.0, 4.0, 0.0);
        let soft = compressor_gain(0.2, -20.0, 4.0, 12.0);
        assert!(soft >= hard);
    }

    #[test]
    fn list_and_cache() {
        let mut l = Sound::list(false);
        assert!(l.list_add(mono(vec![1.0])));
        assert!(l.list_add(mono(vec![2.0, 3.0])));
        assert_eq!(l.length(), 3);
        assert_eq!(l.render(10), vec![1.0, 2.0, 3.0]);
        let cached = Sound::sine(1.0, 4.0).cache(4);
        assert_eq!(cached.length(), 4);
    }

    #[test]
    fn pitch_and_resample_lengths() {
        let s = mono(vec![0.0, 1.0, 0.0, -1.0]);
        let p = Sound::Pitch { input: Box::new(s.clone()), factor: 2.0 };
        assert_eq!(p.length(), 2);
        let r = Sound::Resample { input: Box::new(s), rate: 8.0 };
        assert_eq!(r.length(), 8);
        assert_eq!(r.specs().rate, 8.0);
    }
}
