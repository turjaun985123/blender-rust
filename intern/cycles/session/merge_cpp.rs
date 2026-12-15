//! Rust equivalent of upstream `intern/cycles/session/merge.cpp`.
//! Sample-weighted merging of multi-layer renders: channel operations
//! (copy/sum/average/sample-count), metadata and render-time merging.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/merge.cpp";
pub const ORIGINAL_LINES: u32 = 611;
pub const STATUS: &str = "written-partial: OpenImageIO EXR IO replaced by in-memory images; sample-pass offset taken from channel offset";

use std::collections::{BTreeMap, HashMap};
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageSpec {
    pub width: i32, pub height: i32, pub depth: i32,
    pub channel_names: Vec<String>,
    pub attributes: BTreeMap<String, String>,
    pub multiview: bool, pub deep: bool,
}
impl ImageSpec { pub fn num_channels(&self) -> usize { self.channel_names.len() } }
pub fn split_last_dot(s: &str) -> Option<(&str, &str)> {
    s.rfind('.').map(|pos| (&s[..pos], &s[pos + 1..]))
}
pub fn parse_channel_name(name: &str, multiview: bool) -> Option<(String, String, String)> {
    let (rest, channel) = split_last_dot(name)?;
    let (rest, view) = if multiview {
        let (r, v) = split_last_dot(rest)?; (r, Some(v))
    } else { (rest, None) };
    let (layer, pass) = split_last_dot(rest)?;
    let layer = match view { Some(v) => format!("{}.{}", layer, v), None => layer.to_string() };
    Some((layer, pass.to_string(), channel.to_string()))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeChannelOp { Nop, Copy, Sum, Average, Samples }
pub fn parse_channel_operation(pass_name: &str) -> MergeChannelOp {
    if pass_name == "Depth" || pass_name == "IndexMA" || pass_name == "IndexOB"
        || pass_name.starts_with("Crypto") {
        return MergeChannelOp::Copy;
    }
    if pass_name.starts_with("Debug BVH") || pass_name.starts_with("Debug Ray")
        || pass_name.starts_with("Debug Render Time") {
        return MergeChannelOp::Sum;
    }
    if pass_name.starts_with("Debug Sample Count") { return MergeChannelOp::Samples; }
    MergeChannelOp::Average
}
#[derive(Clone, Debug, PartialEq)]
pub struct MergeImagePass {
    pub channel_name: String, pub name: String,
    pub op: MergeChannelOp, pub offset: usize, pub merge_offset: usize,
}
#[derive(Clone, Debug, Default)]
pub struct SampleCount { pub total: i32, pub per_pixel: Vec<f32> }
#[derive(Clone, Debug, Default)]
pub struct MergeImageLayer {
    pub name: String, pub passes: Vec<MergeImagePass>, pub samples: i32,
    pub has_sample_pass: bool, pub sample_pass_offset: usize,
}
#[derive(Clone, Debug)]
pub struct MergeImage {
    pub spec: ImageSpec, pub pixels: Vec<f32>,
    pub filepath: String, pub layers: Vec<MergeImageLayer>,
}
pub fn parse_channels(spec: &ImageSpec) -> Result<Vec<MergeImageLayer>, String> {
    let mut file_layers: BTreeMap<String, MergeImageLayer> = BTreeMap::new();
    for i in 0..spec.num_channels() {
        let channel_name = spec.channel_names[i].clone();
        let (layer_name, pass_name, op) =
            match parse_channel_name(&channel_name, spec.multiview) {
                Some((layer, pass, _)) => {
                    let op = parse_channel_operation(&pass);
                    (layer, pass, op)
                }
                None => (String::new(), channel_name.clone(),
                         parse_channel_operation(&channel_name)),
            };
        file_layers.entry(layer_name).or_default().passes.push(MergeImagePass {
            channel_name, name: pass_name, op, offset: i, merge_offset: i });
    }
    // Single unnamed layer: name it from cycles.<layer>.samples metadata.
    if file_layers.len() == 1 && file_layers.contains_key("") {
        for key in spec.attributes.keys() {
            if key.starts_with("cycles.") && key.ends_with(".samples") {
                let layer_name = key["cycles.".len()..key.len() - ".samples".len()].to_string();
                let layer = file_layers.remove("").unwrap();
                file_layers.insert(layer_name, layer);
                break;
            }
        }
    }
    let mut layers = Vec::new();
    for (name, mut layer) in file_layers {
        layer.name = name.clone();
        layer.samples = 0;
        if layer.name.is_empty() {
            layer.samples = 1;
        } else if let Some(s) = spec.attributes.get(&format!("cycles.{}.samples", name)) {
            layer.samples = s.trim().parse::<i32>()
                .map_err(|_| format!("Failed to parse samples metadata: {}", s))?;
        }
        if layer.samples < 1 {
            return Err(format!(
                "No sample number specified in the file for layer {} or on the command line",
                name));
        }
        if let Some(pos) = layer.passes.iter().position(|p| p.name == "Debug Sample Count") {
            layer.has_sample_pass = true;
            layer.sample_pass_offset = pos;
        }
        layers.push(layer);
    }
    Ok(layers)
}
pub fn time_human_readable_to_seconds(s: &str) -> f64 {
    // Accepts "HH:MM:SS.ss", "MM:SS.ss" or plain seconds.
    let mut total = 0.0;
    for part in s.split(':') {
        total = total * 60.0 + part.trim().parse::<f64>().unwrap_or(0.0);
    }
    total
}
pub fn time_human_readable_from_seconds(seconds: f64) -> String {
    let s = seconds.max(0.0);
    let h = (s / 3600.0) as i64;
    let m = ((s - h as f64 * 3600.0) / 60.0) as i64;
    let sec = s - h as f64 * 3600.0 - m as f64 * 60.0;
    format!("{:02}:{:02}:{:05.2}", h, m, sec)
}
fn merge_render_time(spec: &mut ImageSpec, images: &[MergeImage], name: &str, average: bool) {
    let mut time: f64 = images.iter()
        .map(|im| time_human_readable_to_seconds(
            im.spec.attributes.get(name).map(|s| s.as_str()).unwrap_or("")))
        .sum();
    if average && !images.is_empty() { time /= images.len() as f64; }
    spec.attributes.insert(name.to_string(), time_human_readable_from_seconds(time));
}
pub fn merge_channels_metadata(images: &mut [MergeImage]) -> ImageSpec {
    let mut out_spec = images[0].spec.clone();
    out_spec.channel_names.clear();
    for image in images.iter_mut() {
        for layer in &mut image.layers {
            for pass in &mut layer.passes {
                if let Some(index) = out_spec.channel_names.iter()
                    .position(|c| *c == pass.channel_name) {
                    pass.merge_offset = index;
                    if pass.op == MergeChannelOp::Copy { pass.op = MergeChannelOp::Nop; }
                } else {
                    pass.merge_offset = out_spec.channel_names.len();
                    out_spec.channel_names.push(pass.channel_name.clone());
                }
            }
        }
    }
    merge_render_time(&mut out_spec, images, "RenderTime", false);
    let mut layer_samples: BTreeMap<String, i32> = BTreeMap::new();
    for image in images.iter() {
        for layer in &image.layers {
            if !layer.name.is_empty() {
                *layer_samples.entry(layer.name.clone()).or_insert(0) += layer.samples;
            }
        }
    }
    for (layer_name, samples) in layer_samples {
        out_spec.attributes.insert(
            format!("cycles.{}.samples", layer_name), samples.to_string());
        for (time_name, average) in [("total_time", false), ("render_time", false),
                                     ("synchronization_time", true)] {
            let name = format!("cycles.{}.{}", layer_name, time_name);
            merge_render_time(&mut out_spec, images, &name, average);
        }
    }
    out_spec
}
pub fn read_layer_samples(images: &[MergeImage]) -> HashMap<String, SampleCount> {
    let mut layer_samples: HashMap<String, SampleCount> = HashMap::new();
    for image in images {
        let num_pixels = (image.spec.width * image.spec.height).max(0) as usize;
        for layer in &image.layers {
            let entry = layer_samples.entry(layer.name.clone()).or_insert_with(|| {
                SampleCount { total: 0, per_pixel: vec![0.0; num_pixels] }
            });
            if layer.has_sample_pass {
                let stride = image.spec.num_channels();
                let offset = layer.passes[layer.sample_pass_offset].offset;
                for i in 0..num_pixels {
                    entry.per_pixel[i] += image.pixels[i * stride + offset] * layer.samples as f32;
                }
            } else {
                for v in &mut entry.per_pixel { *v += layer.samples as f32; }
            }
            entry.total += layer.samples;
        }
    }
    layer_samples
}
pub fn merge_pixels(images: &[MergeImage], out_spec: &ImageSpec,
                    layer_samples: &HashMap<String, SampleCount>) -> Vec<f32> {
    let out_stride = out_spec.num_channels();
    let num_pixels = (out_spec.width * out_spec.height).max(0) as usize;
    let mut out = vec![0.0f32; num_pixels * out_stride];
    for image in images {
        let stride = image.spec.num_channels();
        for layer in &image.layers {
            let samples = &layer_samples[&layer.name];
            for pass in &layer.passes {
                for i in 0..num_pixels {
                    let src = image.pixels[i * stride + pass.offset];
                    let dst = &mut out[i * out_stride + pass.merge_offset];
                    match pass.op {
                        MergeChannelOp::Nop => {}
                        MergeChannelOp::Copy => *dst = src,
                        MergeChannelOp::Sum => *dst += src,
                        MergeChannelOp::Average => {
                            let layer_samples = if layer.has_sample_pass {
                                let so = layer.passes[layer.sample_pass_offset].offset;
                                image.pixels[i * stride + so] * layer.samples as f32
                            } else { layer.samples as f32 };
                            *dst += src * layer_samples / samples.per_pixel[i];
                        }
                        MergeChannelOp::Samples => {
                            *dst = samples.per_pixel[i] / samples.total as f32;
                        }
                    }
                }
            }
        }
    }
    out
}
#[derive(Debug, Default)]
pub struct ImageMerger {
    pub error: String, pub input: Vec<String>, pub output: String,
}
impl ImageMerger {
    pub fn new() -> Self { Self::default() }
    /// Merge in-memory images (OIIO file IO stand-in).
    pub fn run(&mut self, mut images: Vec<MergeImage>)
        -> Result<(ImageSpec, Vec<f32>), String>
    {
        if self.input.is_empty() {
            self.error = "No input file paths specified.".into();
            return Err(self.error.clone());
        }
        if self.output.is_empty() {
            self.error = "No output file path specified.".into();
            return Err(self.error.clone());
        }
        for image in &mut images {
            image.layers = parse_channels(&image.spec).map_err(|e| {
                self.error = e.clone(); e
            })?;
            if image.layers.is_empty() {
                self.error = "Could not find a render layer for merging".into();
                return Err(self.error.clone());
            }
            if image.spec.deep {
                self.error = "Merging deep images not supported.".into();
                return Err(self.error.clone());
            }
        }
        if let Some(first) = images.first() {
            for image in &images[1..] {
                if image.spec.width != first.spec.width
                    || image.spec.height != first.spec.height
                    || image.spec.depth != first.spec.depth
                    || image.spec.deep != first.spec.deep {
                    self.error = "Images do not have matching size and data layout.".into();
                    return Err(self.error.clone());
                }
            }
        }
        let layer_samples = read_layer_samples(&images);
        let out_spec = merge_channels_metadata(&mut images);
        let out_pixels = merge_pixels(&images, &out_spec, &layer_samples);
        Ok((out_spec, out_pixels))
    }
}

#[cfg(test)]
mod tests { use super::*;
    fn image(samples: i32, combined: f32, depth: f32) -> MergeImage {
        let mut spec = ImageSpec { width: 1, height: 1, channel_names: vec![
            "ViewLayer.Combined.R".into(), "ViewLayer.Depth.Z".into()],
            ..Default::default() };
        spec.attributes.insert("cycles.ViewLayer.samples".into(), samples.to_string());
        MergeImage { spec, pixels: vec![combined, depth],
                     filepath: "in.exr".into(), layers: Vec::new() }
    }
    #[test] fn weighted_average_and_copy() {
        let mut merger = ImageMerger::new();
        merger.input = vec!["a.exr".into(), "b.exr".into()];
        merger.output = "out.exr".into();
        let (spec, pixels) = merger.run(vec![image(10, 1.0, 5.0), image(30, 2.0, 9.0)]).unwrap();
        assert_eq!(spec.attributes["cycles.ViewLayer.samples"], "40");
        assert!((pixels[0] - 1.75).abs() < 1e-6); // sample-weighted
        assert_eq!(pixels[1], 5.0); // Depth copied from first
    }
    #[test] fn channel_ops() {
        assert_eq!(parse_channel_operation("Depth"), MergeChannelOp::Copy);
        assert_eq!(parse_channel_operation("CryptoObject"), MergeChannelOp::Copy);
        assert_eq!(parse_channel_operation("Debug BVH Traversals"), MergeChannelOp::Sum);
        assert_eq!(parse_channel_operation("Combined"), MergeChannelOp::Average);
    }
    #[test] fn time_roundtrip() {
        assert_eq!(time_human_readable_to_seconds("01:02:03.50"), 3723.5);
        assert_eq!(time_human_readable_from_seconds(3723.5), "01:02:03.50");
    }
}
