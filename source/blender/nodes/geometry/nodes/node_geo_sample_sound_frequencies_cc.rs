//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sample_sound_frequencies.cc` (upstream 7d892b4e).
//! Sample Sound Frequencies: FFT band amplitude at a time in a sound.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sample_sound_frequencies.cc";
pub const ORIGINAL_LINES: u32 = 347;
pub const STATUS: &str = "written-partial: FFT replaced by direct DFT over the windowed segment";

pub const UI_NAMES: &[&str] = &["Sample Sound Frequencies"];
pub const UI_DESCRIPTION: &str = "Retrieve the amplitude from a sound data-block of a frequency range at a given time";
pub const IDNAMES: &[&str] = &["GeometryNodeSampleSoundFrequencies", "GeometryNodeSampleSoundFrequencies"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_CONVERTER"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Sound", identifier: "Sound", socket_type: "Sound", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Sound to sample" },
    SocketDef { name: "Time", identifier: "Time", socket_type: "Float", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "Time in seconds of the sound to sample at" },
    SocketDef { name: "All Channels", identifier: "All Channels", socket_type: "Bool", structure_type: "Dynamic", default_value: "true", min: "", max: "", flags: "", description: "Mix all channels before sampling the sound (e.g. stereo to mono)" },
    SocketDef { name: "Channel", identifier: "All Channels", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Low", identifier: "Low", socket_type: "Float", structure_type: "Dynamic", default_value: "0.0f", min: "0.0f", max: "", flags: "", description: "Lower bound of the sampled frequency range" },
    SocketDef { name: "High", identifier: "High", socket_type: "Float", structure_type: "Dynamic", default_value: "10'000.0f", min: "0.0f", max: "", flags: "", description: "Upper bound of the sampled frequency range" },
    SocketDef { name: "FFT Size", identifier: "FFT Size", socket_type: "Menu", structure_type: "Single", default_value: "FFTSize::_4096", min: "", max: "", flags: "", description: "Number of samples to process in the discrete fourier transformation at once. Higher values have higher frequency but lower time resolution and vice versa" },
    SocketDef { name: "Window Function", identifier: "Window Function", socket_type: "Menu", structure_type: "Single", default_value: "WindowFunction::Hann", min: "", max: "", flags: "", description: "Applies a tapering function to the windowed samples to minimize discontinuities at the edges, improving frequency resolution and reducing artifacts" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Amplitude", identifier: "Amplitude", socket_type: "Float", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "Sum of amplitudes of the frequencies in the given range" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowFunction { Hann, Hamming, Blackman, Rectangular }
impl WindowFunction {
    pub fn weight(self, i: usize, n: usize) -> f32 {
        if n <= 1 { return 1.0; }
        let x = 2.0*std::f32::consts::PI*i as f32/(n-1) as f32;
        match self {
            WindowFunction::Rectangular => 1.0,
            WindowFunction::Hann => 0.5*(1.0-x.cos()),
            WindowFunction::Hamming => 0.54-0.46*x.cos(),
            WindowFunction::Blackman => 0.42-0.5*x.cos()+0.08*(2.0*x).cos(),
        }
    }
}
pub const FFT_SIZES: &[i32] = &[128,256,512,1024,2048,4096,8192,16384,32768];
#[derive(Clone, Debug, PartialEq)]
pub struct Sound { pub sample_rate: f32, pub channels: Vec<Vec<f32>> }
/// Sum of DFT magnitudes for bins whose frequency lies in [low, high],
/// over an FFT-size window centred at `time` seconds. Channel selection:
/// all channels averaged, or one clamped channel index.
pub fn execute(sound: &Sound, time: f32, low: f32, high: f32, fft_size: i32,
               window: WindowFunction, all_channels: bool, channel: i32) -> f32 {
    if sound.channels.is_empty() || sound.sample_rate <= 0.0 { return 0.0; }
    let n = fft_size.max(2) as usize;
    let centre = (time * sound.sample_rate).round() as i64;
    let start = centre - (n/2) as i64;
    let chans: Vec<usize> = if all_channels { (0..sound.channels.len()).collect() }
        else { vec![channel.clamp(0, sound.channels.len() as i32 - 1) as usize] };
    let mut total = 0.0;
    for &ch in &chans {
        let samples: Vec<f32> = (0..n).map(|i| {
            let idx = start + i as i64;
            let s = if idx >= 0 { sound.channels[ch].get(idx as usize).copied().unwrap_or(0.0) }
                    else { 0.0 };
            s * window.weight(i, n)
        }).collect();
        for bin in 0..=n/2 {
            let freq = bin as f32 * sound.sample_rate / n as f32;
            if freq < low || freq > high { continue; }
            let (mut re, mut im) = (0.0f32, 0.0f32);
            for (i, &s) in samples.iter().enumerate() {
                let ang = -2.0*std::f32::consts::PI*bin as f32*i as f32/n as f32;
                re += s*ang.cos(); im += s*ang.sin();
            }
            total += (re*re+im*im).sqrt() / n as f32;
        }
    }
    total / chans.len() as f32
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn window_weights() { assert!((WindowFunction::Hann.weight(0,101)).abs()<1e-6);
        assert!((WindowFunction::Hann.weight(50,101)-1.0).abs()<1e-6);
        assert_eq!(WindowFunction::Rectangular.weight(3,10),1.0); }
    #[test] fn dc_signal_in_low_band() {
        let sound=Sound{sample_rate:1000.0,channels:vec![vec![1.0;2000]]};
        let a=execute(&sound,1.0,0.0,10.0,128,WindowFunction::Rectangular,false,0);
        assert!(a>0.9);
        let b=execute(&sound,1.0,400.0,500.0,128,WindowFunction::Rectangular,false,0);
        assert!(b<0.01); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 8);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
