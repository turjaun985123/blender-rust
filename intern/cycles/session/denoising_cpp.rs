//! Rust equivalent of upstream `intern/cycles/session/denoising.cpp`.
//! Channel detection/mapping, pixel reshuffling (with motion-Y flip),
//! temporal previous-frame handling, and the frame pipeline.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/denoising.cpp";
pub const ORIGINAL_LINES: u32 = 710;
pub const STATUS: &str = "written-partial: OpenImageIO EXR IO replaced by in-memory images; OIDN replaced by guided box-blur approximation";

use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageSpec {
    pub width: i32, pub height: i32, pub depth: i32,
    pub channel_names: Vec<String>,
    pub attributes: BTreeMap<String, String>,
    pub multiview: bool, pub deep: bool,
}
impl ImageSpec {
    pub fn num_channels(&self) -> usize { self.channel_names.len() }
    pub fn get_string_attribute(&self, name: &str) -> Option<&str> {
        self.attributes.get(name).map(|s| s.as_str())
    }
}
pub fn split_last_dot(s: &str) -> Option<(&str, &str)> {
    s.rfind('.').map(|pos| (&s[..pos], &s[pos + 1..]))
}
/// Parse `RenderLayer.Pass.Channel` (or with view) channel names.
/// Returns (render_layer, pass, channel).
pub fn parse_channel_name(name: &str, multiview: bool) -> Option<(String, String, String)> {
    let (rest, channel) = split_last_dot(name)?;
    let (rest, view) = if multiview {
        let (r, v) = split_last_dot(rest)?; (r, Some(v))
    } else { (rest, None) };
    let (layer, pass) = split_last_dot(rest)?;
    let layer = match view {
        Some(v) => format!("{}.{}", layer, v),
        None => layer.to_string(),
    };
    Some((layer, pass.to_string(), channel.to_string()))
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenoiseImageLayer {
    pub name: String,
    pub channels: Vec<String>,
    pub layer_to_image_channel: Vec<i32>,
    pub samples: i32,
    pub input_to_image_channel: Vec<i32>,
    pub output_to_image_channel: Vec<i32>,
    pub previous_output_to_image_channel: Vec<i32>,
}
pub const INPUT_NUM_CHANNELS: usize = 13;
pub const INPUT_NOISY_IMAGE: usize = 0;
pub const INPUT_DENOISING_NORMAL: usize = 3;
pub const INPUT_DENOISING_ALBEDO: usize = 6;
pub const INPUT_MOTION: usize = 9;
pub const OUTPUT_NUM_CHANNELS: usize = 3;
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelMapping { pub channel: usize, pub name: String }
pub fn fill_mapping(map: &mut Vec<ChannelMapping>, pos: usize, name: &str, channels: &str) {
    for (i, c) in channels.chars().enumerate() {
        map.push(ChannelMapping { channel: pos + i, name: format!("{}.{}", name, c) });
    }
}
pub fn input_channels() -> Vec<ChannelMapping> {
    let mut map = Vec::new();
    fill_mapping(&mut map, INPUT_NOISY_IMAGE, "Combined", "RGB");
    fill_mapping(&mut map, INPUT_DENOISING_NORMAL, "Denoising Normal", "XYZ");
    fill_mapping(&mut map, INPUT_DENOISING_ALBEDO, "Denoising Albedo", "RGB");
    fill_mapping(&mut map, INPUT_MOTION, "Vector", "XYZW");
    map
}
pub fn output_channels() -> Vec<ChannelMapping> {
    let mut map = Vec::new();
    fill_mapping(&mut map, 0, "Combined", "RGB");
    map
}
impl DenoiseImageLayer {
    pub fn detect_denoising_channels(&mut self) -> bool {
        self.input_to_image_channel = vec![-1; INPUT_NUM_CHANNELS];
        for mapping in input_channels() {
            let Some(pos) = self.channels.iter().position(|c| *c == mapping.name) else {
                return false;
            };
            self.input_to_image_channel[mapping.channel] = self.layer_to_image_channel[pos];
        }
        self.output_to_image_channel = vec![-1; OUTPUT_NUM_CHANNELS];
        for mapping in output_channels() {
            let Some(pos) = self.channels.iter().position(|c| *c == mapping.name) else {
                return false;
            };
            self.output_to_image_channel[mapping.channel] = self.layer_to_image_channel[pos];
        }
        self.input_to_image_channel.iter().all(|&c| c >= 0)
            && self.output_to_image_channel.iter().all(|&c| c >= 0)
    }
    pub fn match_channels(&mut self, channel_names: &[String],
                          neighbor_channel_names: &[String]) -> bool {
        self.previous_output_to_image_channel =
            vec![-1; self.output_to_image_channel.len()];
        for i in 0..self.output_to_image_channel.len() {
            let channel = &channel_names[self.output_to_image_channel[i] as usize];
            let Some(pos) = neighbor_channel_names.iter().position(|c| c == channel) else {
                return false;
            };
            self.previous_output_to_image_channel[i] = pos as i32;
        }
        true
    }
}
#[derive(Clone, Debug, Default)]
pub struct DenoiseImage {
    pub width: i32, pub height: i32, pub num_channels: usize,
    pub samples: i32, pub pixels: Vec<f32>,
    pub spec: ImageSpec, pub layers: Vec<DenoiseImageLayer>,
    pub previous_pixels: Option<Vec<f32>>,
    pub previous_num_channels: usize,
}
impl DenoiseImage {
    pub fn new() -> Self { Self::default() }
    pub fn free(&mut self) { self.pixels.clear(); self.previous_pixels = None; }
    pub fn parse_channels(&mut self, spec: &ImageSpec) -> Result<(), String> {
        let mut file_layers: BTreeMap<String, DenoiseImageLayer> = BTreeMap::new();
        for (i, name) in spec.channel_names.iter().enumerate() {
            if let Some((layer, pass, channel)) = parse_channel_name(name, spec.multiview) {
                let entry = file_layers.entry(layer).or_default();
                entry.channels.push(format!("{}.{}", pass, channel));
                entry.layer_to_image_channel.push(i as i32);
            }
        }
        self.layers.clear();
        for (name, mut layer) in file_layers {
            if !layer.detect_denoising_channels() { continue; }
            layer.name = name.clone();
            layer.samples = self.samples;
            if layer.samples < 1 {
                if let Some(s) = spec.get_string_attribute(&format!("cycles.{}.samples", name)) {
                    layer.samples = s.trim().parse::<i32>()
                        .map_err(|_| format!("Failed to parse samples metadata: {}", s))?;
                }
            }
            if layer.samples < 1 {
                return Err(format!(
                    "No sample number specified in the file for layer {} or on the command line",
                    name));
            }
            self.layers.push(layer);
        }
        Ok(())
    }
    /// Load from an in-memory image (OIIO file reading stand-in).
    pub fn load(&mut self, spec: ImageSpec, pixels: Vec<f32>) -> Result<(), String> {
        self.width = spec.width; self.height = spec.height;
        self.num_channels = spec.num_channels();
        if pixels.len() != (self.width * self.height).max(0) as usize * self.num_channels {
            return Err("Failed to read image: pixel count mismatch".into());
        }
        self.pixels = pixels;
        self.spec = spec.clone();
        self.parse_channels(&spec)?;
        if self.layers.is_empty() {
            return Err("Could not find a render layer containing denoising data \
                        and motion vector passes".into());
        }
        Ok(())
    }
    pub fn load_previous(&mut self, spec: &ImageSpec, pixels: Vec<f32>) -> Result<(), String> {
        if spec.width != self.width || spec.height != self.height {
            return Err("Neighbor frame has different dimensions".into());
        }
        for layer in &mut self.layers {
            if !layer.match_channels(&self.spec.channel_names, &spec.channel_names) {
                return Err("Neighbor frame misses denoising data passes".into());
            }
        }
        self.previous_num_channels = spec.num_channels();
        self.previous_pixels = Some(pixels);
        Ok(())
    }
    /// Reshuffle image channels into the device buffer layout:
    /// [Combined RGB | Normal XYZ | Albedo RGB | Motion XYZW | Previous RGB | Denoised RGB]
    pub fn read_pixels(&self, layer: &DenoiseImageLayer, pass_stride: usize,
                       offsets: &PassOffsets, input_pixels: &mut [f32]) {
        let map = &layer.input_to_image_channel;
        let groups: [(usize, usize, usize); 4] = [
            (offsets.combined, INPUT_NOISY_IMAGE, 3),
            (offsets.normal, INPUT_DENOISING_NORMAL, 3),
            (offsets.albedo, INPUT_DENOISING_ALBEDO, 3),
            (offsets.motion, INPUT_MOTION, 4),
        ];
        for i in 0..(self.width * self.height).max(0) as usize {
            for (offset, input_base, count) in groups {
                for j in 0..count {
                    let image_channel = map[input_base + j] as usize;
                    // Motion Y components are negated (top-down image layout).
                    let sign = if input_base == INPUT_MOTION && (j == 1 || j == 3) {
                        -1.0 } else { 1.0 };
                    input_pixels[i * pass_stride + offset + j] =
                        sign * self.pixels[i * self.num_channels + image_channel];
                }
            }
        }
    }
    pub fn read_previous_pixels(&self, layer: &DenoiseImageLayer, pass_stride: usize,
                                offsets: &PassOffsets, input_pixels: &mut [f32]) -> bool {
        let Some(prev) = &self.previous_pixels else { return false };
        for i in 0..(self.width * self.height).max(0) as usize {
            for j in 0..3 {
                let image_channel = layer.previous_output_to_image_channel[j] as usize;
                input_pixels[i * pass_stride + offsets.previous + j] =
                    prev[i * self.previous_num_channels + image_channel];
            }
        }
        true
    }
    pub fn output_spec(&self) -> ImageSpec {
        let mut spec = self.spec.clone();
        for layer in &self.layers {
            let name = format!("cycles.{}.samples", layer.name);
            spec.attributes.entry(name).or_insert_with(|| layer.samples.to_string());
        }
        spec
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassOffsets {
    pub combined: usize, pub albedo: usize, pub normal: usize,
    pub motion: usize, pub previous: usize, pub denoised: usize,
}
impl PassOffsets {
    /// Pass order used by DenoiseTask::load.
    pub fn standard() -> (Self, usize) {
        (Self { combined: 0, albedo: 4, normal: 7, motion: 10, previous: 14, denoised: 17 }, 21)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenoiseParams { pub temporally_stable: bool, pub radius: i32 }
impl Default for DenoiseParams {
    fn default() -> Self { Self { temporally_stable: false, radius: 1 } }
}

/// Guided box-blur denoiser approximation (OIDN stand-in): averages the
/// noisy Combined pass over a window, weighting by albedo/normal
/// similarity; blends the previous frame when temporally stable.
pub fn denoise_buffer(buffer: &mut [f32], width: usize, height: usize,
                      pass_stride: usize, offsets: &PassOffsets, params: &DenoiseParams) {
    let src = buffer.to_vec();
    let radius = params.radius.max(0);
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            let center = (y as usize * width + x as usize) * pass_stride;
            let mut sum = [0.0f32; 3];
            let mut weight_sum = 0.0f32;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 { continue; }
                    let n = (ny as usize * width + nx as usize) * pass_stride;
                    let mut diff = 0.0f32;
                    for c in 0..3 {
                        diff += (src[n + offsets.albedo + c] - src[center + offsets.albedo + c]).abs();
                        diff += (src[n + offsets.normal + c] - src[center + offsets.normal + c]).abs();
                    }
                    let w = 1.0 / (1.0 + 8.0 * diff);
                    for c in 0..3 { sum[c] += w * src[n + offsets.combined + c]; }
                    weight_sum += w;
                }
            }
            for c in 0..3 {
                let mut v = sum[c] / weight_sum.max(1e-9);
                if params.temporally_stable {
                    v = 0.5 * v + 0.5 * src[center + offsets.previous + c];
                }
                buffer[center + offsets.denoised + c] = v;
            }
        }
    }
}
impl DenoiseTask {
    pub fn load(&mut self, spec: ImageSpec, pixels: Vec<f32>,
                previous: Option<(ImageSpec, Vec<f32>)>,
                params: &mut DenoiseParams) -> bool {
        if let Err(e) = self.image.load(spec, pixels) { self.error = e; return false; }
        if self.frame > 0 {
            match previous {
                Some((pspec, ppix)) => {
                    if let Err(e) = self.image.load_previous(&pspec, ppix) {
                        self.error = e; return false;
                    }
                }
                None => { self.error = "Missing previous frame".into(); return false; }
            }
        }
        if self.image.layers.is_empty() {
            self.error = "No image layers found to denoise".into(); return false;
        }
        params.temporally_stable = self.frame > 0;
        let (offsets, stride) = PassOffsets::standard();
        self.offsets = Some(offsets);
        self.pass_stride = stride;
        self.buffer = vec![0.0;
            (self.image.width * self.image.height).max(0) as usize * stride];
        self.current_layer = 0;
        self.load_input_pixels(0)
    }
    pub fn load_input_pixels(&mut self, layer: usize) -> bool {
        let offsets = self.offsets.unwrap();
        let image_layer = self.image.layers[layer].clone();
        self.image.read_pixels(&image_layer, self.pass_stride, &offsets, &mut self.buffer);
        if self.frame > 0
            && !self.image.read_previous_pixels(&image_layer, self.pass_stride,
                                                &offsets, &mut self.buffer) {
            self.error = "Failed to read neighbor frame pixels".into();
            return false;
        }
        true
    }
    pub fn exec(&mut self, params: &DenoiseParams) -> bool {
        let offsets = self.offsets.unwrap();
        for layer_idx in 0..self.image.layers.len() {
            self.current_layer = layer_idx;
            if layer_idx > 0 && !self.load_input_pixels(layer_idx) { return false; }
            denoise_buffer(&mut self.buffer, self.image.width.max(0) as usize,
                           self.image.height.max(0) as usize,
                           self.pass_stride, &offsets, params);
            let output_map = self.image.layers[layer_idx].output_to_image_channel.clone();
            for i in 0..(self.image.width * self.image.height).max(0) as usize {
                for j in 0..OUTPUT_NUM_CHANNELS {
                    let image_channel = output_map[j] as usize;
                    self.image.pixels[i * self.image.num_channels + image_channel] =
                        self.buffer[i * self.pass_stride + offsets.denoised + j];
                }
            }
        }
        true
    }
    /// Returns (spec, pixels) to write; caller persists (OIIO stand-in).
    pub fn save(&mut self) -> (ImageSpec, Vec<f32>) {
        let out = (self.image.output_spec(), self.image.pixels.clone());
        self.free();
        out
    }
}
#[derive(Debug, Default)]
pub struct DenoiserPipeline {
    pub error: String, pub input: Vec<String>, pub output: Vec<String>,
    pub params: DenoiseParams,
}
impl DenoiserPipeline {
    pub fn new(params: DenoiseParams) -> Self { Self { params, ..Default::default() } }
    /// Run over in-memory frames; empty output entries are skipped but
    /// still feed temporal denoising of later frames.
    pub fn run(&mut self, frames: Vec<(ImageSpec, Vec<f32>)>)
        -> Result<Vec<Option<(ImageSpec, Vec<f32>)>>, String>
    {
        assert_eq!(self.input.len(), self.output.len());
        assert_eq!(frames.len(), self.output.len());
        let mut results: Vec<Option<(ImageSpec, Vec<f32>)>> = Vec::new();
        let mut previous_output: Option<(ImageSpec, Vec<f32>)> = None;
        for (frame, (spec, pixels)) in frames.into_iter().enumerate() {
            if self.output[frame].is_empty() {
                // Still denoise to produce the temporal reference.
                let mut task = DenoiseTask::new(frame);
                let mut params = self.params;
                if !task.load(spec, pixels, previous_output.clone(), &mut params)
                    || !task.exec(&params) {
                    self.error = task.error.clone();
                    return Err(self.error.clone());
                }
                previous_output = Some(task.save());
                results.push(None);
                continue;
            }
            let mut task = DenoiseTask::new(frame);
            let mut params = self.params;
            if !task.load(spec, pixels, previous_output.clone(), &mut params)
                || !task.exec(&params) {
                self.error = task.error.clone();
                return Err(self.error.clone());
            }
            let out = task.save();
            previous_output = Some(out.clone());
            results.push(Some(out));
        }
        Ok(results)
    }
}
#[derive(Debug, Default)]
pub struct DenoiseTask {
    pub error: String, pub frame: usize, pub current_layer: usize,
    pub image: DenoiseImage, pub buffer: Vec<f32>,
    pub pass_stride: usize, pub offsets: Option<PassOffsets>,
}
impl DenoiseTask {
    pub fn new(frame: usize) -> Self { Self { frame, ..Default::default() } }
    pub fn free(&mut self) { self.image.free(); self.buffer.clear(); }
}

#[cfg(test)]
mod tests { use super::*;
    pub fn test_image() -> (ImageSpec, Vec<f32>) {
        let mut names = Vec::new();
        for (pass, chans) in [("Combined", "RGBA"), ("Denoising Normal", "XYZ"),
                              ("Denoising Albedo", "RGB"), ("Vector", "XYZW")] {
            for c in chans.chars() { names.push(format!("ViewLayer.{}.{}", pass, c)); }
        }
        let n = names.len();
        let mut spec = ImageSpec { width: 2, height: 1, channel_names: names,
                                   ..Default::default() };
        spec.attributes.insert("cycles.ViewLayer.samples".into(), "16".into());
        let mut pixels = vec![0.0; 2 * n];
        // Combined R = 1 and 3 for the two pixels; albedo/normal equal.
        pixels[0] = 1.0; pixels[n] = 3.0;
        (spec, pixels)
    }
    #[test] fn load_and_denoise() {
        let (spec, pixels) = test_image();
        let mut pipeline = DenoiserPipeline::new(DenoiseParams::default());
        pipeline.input = vec!["in.exr".into()];
        pipeline.output = vec!["out.exr".into()];
        let results = pipeline.run(vec![(spec, pixels)]).unwrap();
        let (out_spec, out) = results[0].clone().unwrap();
        assert_eq!(out_spec.attributes["cycles.ViewLayer.samples"], "16");
        // Guided blur of R values 1,3 with equal guides -> both 2.
        assert!((out[0] - 2.0).abs() < 1e-6);
    }
    #[test] fn missing_channels_rejected() {
        let spec = ImageSpec { width: 1, height: 1,
            channel_names: vec!["ViewLayer.Combined.R".into()], ..Default::default() };
        let mut img = DenoiseImage::new();
        assert!(img.load(spec, vec![0.0]).is_err());
    }
}
