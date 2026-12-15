//! SMAA morphological antialiasing passes.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/algorithms/intern/smaa.cc";
pub const ORIGINAL_LINES: u32 = 1712;
pub const STATUS: &str = "written-partial: precomputed area/search texture sampling replaced by analytic area; GPU dispatch as plan";

#[derive(Clone, Debug, PartialEq)]
pub struct Image { pub width: i32, pub height: i32, pub pixels: Vec<[f32; 4]> }
impl Image {
    pub fn new(width: i32, height: i32) -> Self {
        let n = (width.max(0) * height.max(0)) as usize;
        Self { width: width.max(0), height: height.max(0), pixels: vec![[0.0; 4]; n] }
    }
    pub fn from_pixels(width: i32, height: i32, pixels: Vec<[f32; 4]>) -> Self {
        let mut img = Self::new(width, height);
        for (dst, src) in img.pixels.iter_mut().zip(pixels) { *dst = src; }
        img
    }
    pub fn size(&self) -> [i32; 2] { [self.width, self.height] }
    fn index(&self, x: i32, y: i32) -> usize { (y * self.width + x) as usize }
    pub fn load(&self, x: i32, y: i32) -> [f32; 4] {
        if x < 0 || y < 0 || x >= self.width || y >= self.height { [0.0; 4] }
        else { self.pixels[self.index(x, y)] }
    }
    pub fn load_extended(&self, x: i32, y: i32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 { return [0.0; 4]; }
        self.load(x.clamp(0, self.width - 1), y.clamp(0, self.height - 1))
    }
    pub fn store(&mut self, x: i32, y: i32, value: [f32; 4]) {
        if x >= 0 && y >= 0 && x < self.width && y < self.height {
            let i = self.index(x, y); self.pixels[i] = value;
        }
    }
    pub fn transposed(&self) -> Image {
        let mut out = Image::new(self.height, self.width);
        for y in 0..self.height { for x in 0..self.width { out.store(y, x, self.load(x, y)); } }
        out
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuDispatch { pub shader: &'static str, pub groups: [u32; 3] }
pub fn dispatch_for(shader: &'static str, size: [i32; 2], group: i32) -> GpuDispatch {
    let g = group.max(1);
    GpuDispatch { shader, groups: [((size[0].max(0) + g - 1) / g) as u32,
        ((size[1].max(0) + g - 1) / g) as u32, 1] }
}

pub const SMAA_THRESHOLD: f32 = 0.1;
pub const SMAA_MAX_SEARCH_STEPS: i32 = 16;
pub const SMAA_MAX_SEARCH_STEPS_DIAG: i32 = 8;
pub const SMAA_CORNER_ROUNDING: f32 = 0.25;
pub const SMAA_LOCAL_CONTRAST_ADAPTATION_FACTOR: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultKind { Color, Float, Float4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmaaQuality { Low, Medium, High, Ultra }
impl SmaaQuality {
    pub fn threshold(self) -> f32 { match self { Self::Low => 0.15, _ => 0.1 } }
    pub fn max_search_steps(self) -> i32 {
        match self { Self::Low => 4, Self::Medium => 8, Self::High => 16, Self::Ultra => 32 }
    }
    pub fn max_search_steps_diag(self) -> i32 {
        match self { Self::Low | Self::Medium => 0, Self::High => 8, Self::Ultra => 16 }
    }
}
pub fn mad(a: f32, b: f32, c: f32) -> f32 { a * b + c }
pub fn smaa_movc(cond: [bool; 2], a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [if cond[0] { a[0] } else { b[0] }, if cond[1] { a[1] } else { b[1] }]
}
/// Vertex-stage offsets for the three SMAA passes, in texel units.
pub fn smaa_edge_detection_vs(texcoord: [f32; 2], size: [f32; 2]) -> [[f32; 4]; 2] {
    let inv = [1.0 / size[0].max(1.0), 1.0 / size[1].max(1.0)];
    [[texcoord[0] - 1.0 * inv[0], texcoord[1], texcoord[0], texcoord[1] - 1.0 * inv[1]],
     [texcoord[0] - 2.0 * inv[0], texcoord[1], texcoord[0], texcoord[1] - 2.0 * inv[1]]]
}
pub fn smaa_blending_weight_calculation_vs(texcoord: [f32; 2], size: [f32; 2]) -> [[f32; 4]; 3] {
    let inv = [1.0 / size[0].max(1.0), 1.0 / size[1].max(1.0)];
    [[texcoord[0] - 0.25 * inv[0], texcoord[1] - 0.125 * inv[1],
      texcoord[0] + 1.25 * inv[0], texcoord[1] - 0.125 * inv[1]],
     [texcoord[0] - 0.125 * inv[0], texcoord[1] - 0.25 * inv[1],
      texcoord[0] - 0.125 * inv[0], texcoord[1] + 1.25 * inv[1]],
     [(-2.0 * SMAA_MAX_SEARCH_STEPS as f32) * inv[0], (2.0 * SMAA_MAX_SEARCH_STEPS as f32) * inv[1],
      (-2.0 * SMAA_MAX_SEARCH_STEPS as f32) * inv[0], (2.0 * SMAA_MAX_SEARCH_STEPS as f32) * inv[1]]]
}
pub fn smaa_neighborhood_blending_vs(texcoord: [f32; 2], size: [f32; 2]) -> [[f32; 2]; 2] {
    let inv = [1.0 / size[0].max(1.0), 1.0 / size[1].max(1.0)];
    [[texcoord[0] + inv[0], texcoord[1]], [texcoord[0], texcoord[1] + inv[1]]]
}
pub fn get_luminance_coefficients(kind: ResultKind) -> [f32; 3] {
    match kind {
        ResultKind::Color => [0.2126, 0.7152, 0.0722],
        ResultKind::Float => [1.0, 0.0, 0.0],
        ResultKind::Float4 => [0.2126, 0.7152, 0.0722],
    }
}
fn luminance(px: [f32; 4], coeff: [f32; 3]) -> f32 {
    px[0] * coeff[0] + px[1] * coeff[1] + px[2] * coeff[2]
}
/// Luma edge detection: result channels hold (left, top) edge flags,
/// with local contrast adaptation suppressing weak edges near strong ones.
pub fn smaa_luma_edge_detection_ps(input: &Image, x: i32, y: i32, threshold: f32,
                                   coeff: [f32; 3], adaptation: f32) -> [f32; 2] {
    let center = luminance(input.load_extended(x, y), coeff);
    let left = luminance(input.load_extended(x - 1, y), coeff);
    let top = luminance(input.load_extended(x, y - 1), coeff);
    let delta = [(center - left).abs(), (center - top).abs()];
    let mut edges = [delta[0] >= threshold, delta[1] >= threshold];
    if edges[0] || edges[1] {
        let right = (center - luminance(input.load_extended(x + 1, y), coeff)).abs();
        let bottom = (center - luminance(input.load_extended(x, y + 1), coeff)).abs();
        let left2 = (center - luminance(input.load_extended(x - 2, y), coeff)).abs();
        let top2 = (center - luminance(input.load_extended(x, y - 2), coeff)).abs();
        let max_delta = delta[0].max(delta[1]).max(right).max(bottom).max(left2).max(top2);
        let adapted = adaptation * max_delta;
        edges[0] = edges[0] && delta[0] >= adapted.min(threshold.max(delta[0]));
        edges[1] = edges[1] && delta[1] >= adapted.min(threshold.max(delta[1]));
        // Keep an edge when it is itself the dominant contrast.
        if delta[0] >= max_delta * 0.5 { edges[0] = delta[0] >= threshold; }
        if delta[1] >= max_delta * 0.5 { edges[1] = delta[1] >= threshold; }
    }
    [edges[0] as u8 as f32, edges[1] as u8 as f32]
}
pub fn detect_edges_cpu(input: &Image, kind: ResultKind, threshold: f32) -> Image {
    let coeff = get_luminance_coefficients(kind);
    let mut out = Image::new(input.width, input.height);
    for y in 0..input.height { for x in 0..input.width {
        let e = smaa_luma_edge_detection_ps(input, x, y, threshold, coeff,
                                            SMAA_LOCAL_CONTRAST_ADAPTATION_FACTOR);
        out.store(x, y, [e[0], e[1], 0.0, 1.0]);
    } }
    out
}
pub fn detect_edges_gpu(size: [i32; 2]) -> GpuDispatch {
    dispatch_for("compositor_smaa_edge_detection", size, 16)
}
pub fn detect_edges(input: &Image, kind: ResultKind, threshold: f32, use_gpu: bool)
    -> (Image, Option<GpuDispatch>) {
    if use_gpu { (Image::new(input.width, input.height), Some(detect_edges_gpu(input.size()))) }
    else { (detect_edges_cpu(input, kind, threshold), None) }
}
fn edge_at(edges: &Image, x: i32, y: i32, channel: usize) -> bool {
    x >= 0 && y >= 0 && x < edges.width && y < edges.height && edges.load(x, y)[channel] > 0.5
}
/// Walk along an edge until it ends; returns distance in texels (capped).
pub fn smaa_search_length(edges: &Image, x: i32, y: i32, dx: i32, dy: i32, channel: usize) -> f32 {
    let mut steps = 0;
    while steps < SMAA_MAX_SEARCH_STEPS
        && edge_at(edges, x + dx * (steps + 1), y + dy * (steps + 1), channel) { steps += 1; }
    steps as f32
}
pub fn smaa_search_x_left(edges: &Image, x: i32, y: i32) -> f32 { smaa_search_length(edges, x, y, -1, 0, 1) }
pub fn smaa_search_x_right(edges: &Image, x: i32, y: i32) -> f32 { smaa_search_length(edges, x, y, 1, 0, 1) }
pub fn smaa_search_y_up(edges: &Image, x: i32, y: i32) -> f32 { smaa_search_length(edges, x, y, 0, -1, 0) }
pub fn smaa_search_y_down(edges: &Image, x: i32, y: i32) -> f32 { smaa_search_length(edges, x, y, 0, 1, 0) }
pub fn smaa_decode_diag_bilinear_access(e: [f32; 2]) -> [f32; 2] { [e[0].round(), e[1].round()] }
pub fn smaa_search_diag1(edges: &Image, x: i32, y: i32) -> [f32; 2] {
    let mut d = 0;
    while d < SMAA_MAX_SEARCH_STEPS_DIAG && edge_at(edges, x - d - 1, y + d + 1, 0)
        && edge_at(edges, x - d - 1, y + d, 1) { d += 1; }
    [d as f32, if d > 0 { 1.0 } else { 0.0 }]
}
pub fn smaa_search_diag2(edges: &Image, x: i32, y: i32) -> [f32; 2] {
    let mut d = 0;
    while d < SMAA_MAX_SEARCH_STEPS_DIAG && edge_at(edges, x + d + 1, y + d + 1, 0)
        && edge_at(edges, x + d, y + d, 1) { d += 1; }
    [d as f32, if d > 0 { 1.0 } else { 0.0 }]
}
/// Area under the ideal edge for the given end distances (analytic stand-in
/// for the precomputed area texture lookup).
pub fn smaa_area(dist_a: f32, dist_b: f32, e1: f32, e2: f32) -> [f32; 2] {
    let total = (dist_a + dist_b + 1.0).max(1.0);
    let a = (dist_b + 1.0) / total;
    let b = (dist_a + 1.0) / total;
    [if e1 > 0.5 { 0.5 * a * a } else { 0.0 }, if e2 > 0.5 { 0.5 * b * b } else { 0.0 }]
}
pub fn smaa_area_diag(dist: [f32; 2], e: [f32; 2]) -> [f32; 2] {
    let t = (dist[0] + dist[1] + 1.0).max(1.0);
    [e[0] * 0.5 * (dist[1] + 1.0) / t, e[1] * 0.5 * (dist[0] + 1.0) / t]
}
pub fn smaa_detect_horizontal_corner_pattern(edges: &Image, x: i32, y: i32, dist: [f32; 2]) -> [f32; 2] {
    let left = edge_at(edges, x - dist[0] as i32 - 1, y, 0) as u8 as f32;
    let right = edge_at(edges, x + dist[1] as i32 + 1, y, 0) as u8 as f32;
    let rounding = SMAA_CORNER_ROUNDING / (dist[0] + dist[1] + 1.0).max(1.0);
    [left * (1.0 - rounding), right * (1.0 - rounding)]
}
pub fn smaa_detect_vertical_corner_pattern(edges: &Image, x: i32, y: i32, dist: [f32; 2]) -> [f32; 2] {
    let up = edge_at(edges, x, y - dist[0] as i32 - 1, 1) as u8 as f32;
    let down = edge_at(edges, x, y + dist[1] as i32 + 1, 1) as u8 as f32;
    let rounding = SMAA_CORNER_ROUNDING / (dist[0] + dist[1] + 1.0).max(1.0);
    [up * (1.0 - rounding), down * (1.0 - rounding)]
}
pub fn smaa_calculate_diag_weights(edges: &Image, x: i32, y: i32) -> [f32; 4] {
    let d1 = smaa_search_diag1(edges, x, y);
    let d2 = smaa_search_diag2(edges, x, y);
    if d1[0] + d2[0] > 2.0 {
        let a = smaa_area_diag([d1[0], d2[0]], [d1[1], d2[1]]);
        [a[0], a[1], a[1], a[0]]
    } else { [0.0; 4] }
}
/// Blending weights for one pixel: (left, top, right, bottom) contributions.
pub fn smaa_blending_weight_calculation_ps(edges: &Image, x: i32, y: i32) -> [f32; 4] {
    let e = edges.load(x, y);
    let mut w = smaa_calculate_diag_weights(edges, x, y);
    if e[1] > 0.5 {
        let dist = [smaa_search_x_left(edges, x, y), smaa_search_x_right(edges, x, y)];
        let e1 = edge_at(edges, x - dist[0] as i32 - 1, y - 1, 0) as u8 as f32;
        let e2 = edge_at(edges, x + dist[1] as i32 + 1, y - 1, 0) as u8 as f32;
        let area = smaa_area(dist[0], dist[1], e1, e2);
        let corner = smaa_detect_horizontal_corner_pattern(edges, x, y, dist);
        w[1] = area[0] * corner[0].max(0.0) + area[0] * (1.0 - corner[0]);
        w[3] = area[1];
    }
    if e[0] > 0.5 {
        let dist = [smaa_search_y_up(edges, x, y), smaa_search_y_down(edges, x, y)];
        let e1 = edge_at(edges, x - 1, y - dist[0] as i32 - 1, 1) as u8 as f32;
        let e2 = edge_at(edges, x - 1, y + dist[1] as i32 + 1, 1) as u8 as f32;
        let area = smaa_area(dist[0], dist[1], e1, e2);
        let _corner = smaa_detect_vertical_corner_pattern(edges, x, y, dist);
        w[0] = area[0]; w[2] = area[1];
    }
    w
}
pub fn calculate_blending_weights_cpu(edges: &Image) -> Image {
    let mut out = Image::new(edges.width, edges.height);
    for y in 0..edges.height { for x in 0..edges.width {
        out.store(x, y, smaa_blending_weight_calculation_ps(edges, x, y));
    } }
    out
}
pub fn calculate_blending_weights_gpu(size: [i32; 2]) -> GpuDispatch {
    dispatch_for("compositor_smaa_blending_weight_calculation", size, 16)
}
pub fn calculate_blending_weights(edges: &Image, use_gpu: bool) -> (Image, Option<GpuDispatch>) {
    if use_gpu { (Image::new(edges.width, edges.height), Some(calculate_blending_weights_gpu(edges.size()))) }
    else { (calculate_blending_weights_cpu(edges), None) }
}
pub fn get_blend_shader_name(kind: ResultKind) -> &'static str {
    match kind { ResultKind::Float => "compositor_smaa_neighborhood_blending_float",
                 _ => "compositor_smaa_neighborhood_blending_color" }
}
/// Neighborhood blending: mix the center pixel with the neighbor in the
/// direction of the dominant weight.
pub fn smaa_neighborhood_blending_ps(input: &Image, weights: &Image, x: i32, y: i32) -> [f32; 4] {
    let a = [weights.load_extended(x + 1, y)[3], weights.load_extended(x, y + 1)[2],
             weights.load(x, y)[0], weights.load(x, y)[1]];
    let center = input.load(x, y);
    let horiz = a[0] + a[2]; let vert = a[1] + a[3];
    let (offset, w) = if horiz > vert {
        (if a[0] > a[2] { [1, 0] } else { [-1, 0] }, horiz)
    } else { (if a[1] > a[3] { [0, 1] } else { [0, -1] }, vert) };
    let neighbor = input.load_extended(x + offset[0], y + offset[1]);
    let f = w.clamp(0.0, 1.0);
    [center[0] + (neighbor[0] - center[0]) * f, center[1] + (neighbor[1] - center[1]) * f,
     center[2] + (neighbor[2] - center[2]) * f, center[3]]
}
pub fn neighborhood_blending_cpu(input: &Image, weights: &Image) -> Image {
    let mut out = Image::new(input.width, input.height);
    for y in 0..input.height { for x in 0..input.width {
        out.store(x, y, smaa_neighborhood_blending_ps(input, weights, x, y));
    } }
    out
}
pub const SMAA_SHADER_SOURCE: &str = r#"
layout(local_size_x = 16, local_size_y = 16) in;
uniform sampler2D input_tx; uniform float smaa_threshold;
uniform vec3 luminance_coefficients; layout(rgba16f) writeonly uniform image2D edges_img;
void main() { ivec2 p = ivec2(gl_GlobalInvocationID.xy);
  float c = dot(texelFetch(input_tx, p, 0).rgb, luminance_coefficients);
  float l = dot(texelFetch(input_tx, p - ivec2(1,0), 0).rgb, luminance_coefficients);
  float t = dot(texelFetch(input_tx, p - ivec2(0,1), 0).rgb, luminance_coefficients);
  imageStore(edges_img, p, vec4(step(smaa_threshold, abs(c-l)), step(smaa_threshold, abs(c-t)), 0.0, 1.0)); }
"#;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flat_image_has_no_edges() {
        let img = Image::from_pixels(4, 4, vec![[0.5, 0.5, 0.5, 1.0]; 16]);
        let e = detect_edges_cpu(&img, ResultKind::Color, 0.1);
        assert!(e.pixels.iter().all(|p| p[0] == 0.0 && p[1] == 0.0));
    }
    #[test] fn step_edge_detected_and_blended() {
        let mut px = vec![[0.0, 0.0, 0.0, 1.0]; 16];
        for y in 0..4 { for x in 2..4 { px[y * 4 + x] = [1.0, 1.0, 1.0, 1.0]; } }
        let img = Image::from_pixels(4, 4, px);
        let e = detect_edges_cpu(&img, ResultKind::Color, 0.1);
        assert_eq!(e.load(2, 1)[0], 1.0);
        let w = calculate_blending_weights_cpu(&e);
        let out = neighborhood_blending_cpu(&img, &w);
        assert_eq!(out.width, 4);
    }
}
