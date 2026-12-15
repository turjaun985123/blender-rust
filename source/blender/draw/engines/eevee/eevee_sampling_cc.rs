//! Sampling initialisation (counts, DoF web, clamps, jitter override), Halton dimension filling, DoF web lookup and CDF utilities.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_sampling.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 461;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Sampling dimensions (mirror of the shared header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SamplingDimension {
    FilterU = 0, FilterV = 1, LensU = 2, LensV = 3, Time = 4,
    ShadowU = 5, ShadowV = 6, ShadowW = 7, ShadowX = 8, ShadowY = 9,
    Closure = 10, Lightprobe = 11, Transparency = 12,
    SssU = 13, SssV = 14, RaytraceU = 15, RaytraceV = 16,
    RaytraceW = 17, RaytraceX = 18, AoU = 19, AoV = 20, AoW = 21,
    CurvesU = 22, VolumeU = 23, VolumeV = 24, VolumeW = 25,
    ShadowI = 26, ShadowJ = 27, ShadowK = 28,
    GbufferU = 29, GbufferV = 30, GbufferW = 31,
    FilmU = 32, PanoramicU = 33, PanoramicV = 34,
}
impl SamplingDimension { pub fn index(self) -> usize { self as usize } }
pub const SAMPLING_DIMENSION_COUNT: usize = 36;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SamplingData { pub dimensions: [f32; SAMPLING_DIMENSION_COUNT] }
impl Default for SamplingData {
    fn default() -> Self { Self { dimensions: [0.0; SAMPLING_DIMENSION_COUNT] } }
}

pub const DOF_WEB_DENSITY: u64 = 6;
pub const INFINITE_SAMPLE_COUNT: u64 = 0x00FF_FFFF;
pub const INTERACTIVE_SAMPLE_AA: u64 = 8;
pub const INTERACTIVE_SAMPLE_RAYTRACE: u64 = 32;
pub const INTERACTIVE_SAMPLE_VOLUME: u64 = 32;
pub const INTERACTIVE_SAMPLE_MAX: u64 =
    INTERACTIVE_SAMPLE_AA * INTERACTIVE_SAMPLE_RAYTRACE
        * INTERACTIVE_SAMPLE_VOLUME;
pub const UNCLAMPED_MAX: f32 = 1e20;
pub const INTERACTIVE_MODE_THRESHOLD: i64 = 3;

pub fn web_sample_count(web_density: u64, ring_count: u64) -> u64 {
    ((ring_count * ring_count + ring_count) / 2) * web_density + 1
}
pub fn web_ring_count(web_density: u64, sample_count: u64) -> u64 {
    let x = 2.0 * (sample_count as f32 - 1.0) / web_density as f32;
    (0.5 * ((1.0 + 4.0 * x).sqrt() - 1.0)).ceil().max(0.0) as u64
}
fn divide_ceil(a: u64, b: u64) -> u64 { a.div_ceil(b.max(1)) }

#[derive(Clone, Copy, Debug, Default)]
pub struct SamplingInitInputs {
    pub view_layer_samples: u64,
    pub taa_render_samples: u64,
    pub taa_samples: u64,
    pub is_viewport: bool,
    pub is_image_render: bool,
    pub preview_pixel_size: u64,
    pub motion_blur_enabled: bool,
    pub motion_blur_steps: u64,
    pub dof_jitter: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SamplingInit {
    pub sample_count: u64,
    pub motion_blur_steps: u64,
    pub dof_ring_count: u64,
    pub dof_sample_count: u64,
}
pub fn sampling_init(input: &SamplingInitInputs) -> SamplingInit {
    // View-layer override wins when non-zero (Cycles "Use" behaviour).
    let render_count = if input.view_layer_samples > 0 {
        input.view_layer_samples } else { input.taa_render_samples };
    let mut sample_count = if input.is_viewport {
        input.taa_samples } else { render_count };
    if input.is_image_render { sample_count = sample_count.max(1); }
    if sample_count == 0 { sample_count = INFINITE_SAMPLE_COUNT; }
    if input.is_viewport && input.preview_pixel_size > 1 {
        // Render at least every film pixel once.
        sample_count = sample_count.max(
            input.preview_pixel_size * input.preview_pixel_size);
    }
    let motion_blur_steps = if !input.is_viewport
        && input.motion_blur_enabled {
        input.motion_blur_steps.max(1) } else { 1 };
    sample_count = divide_ceil(sample_count, motion_blur_steps);
    let (dof_ring_count, dof_sample_count) = if input.dof_jitter {
        let rings = if sample_count == INFINITE_SAMPLE_COUNT {
            6 // clamp so jittered DoF still converges
        } else {
            web_ring_count(DOF_WEB_DENSITY, sample_count)
        };
        let count = web_sample_count(DOF_WEB_DENSITY, rings);
        // Fill the web pattern entirely.
        sample_count = divide_ceil(sample_count, count) * count;
        (rings, count)
    } else { (0, 1) };
    // Full DoF web pattern per motion-blur step.
    sample_count *= motion_blur_steps;
    SamplingInit { sample_count, motion_blur_steps,
                   dof_ring_count, dof_sample_count }
}

/// Probe-bake initialisation.
pub fn probe_sample_count(grid_bake_samples: i64) -> u64 {
    grid_bake_samples.max(1) as u64
}

/// Non-positive clamp settings mean "unclamped".
pub fn clamp_value_load(value: f32) -> f32 {
    if value > 0.0 { value } else { UNCLAMPED_MAX }
}

/// Custom pixel-jitter override: accepted only as a 2-element array.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JitterOverride { None, Custom([f32; 2]), InvalidLength(usize) }
pub fn jitter_override(values: &[f32]) -> JitterOverride {
    match values.len() {
        0 => JitterOverride::None,
        2 => JitterOverride::Custom([values[0], values[1]]),
        n => JitterOverride::InvalidLength(n),
    }
}

/// End-of-sync interactive/static accumulation decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndSyncDecision {
    pub interactive_mode: bool,
    pub sample: u64,
    pub viewport_sample: i64,
}
pub fn end_sync(
    reset: bool, is_viewport: bool, viewport_sample: i64, sample: u64,
    taa_reprojection_enabled: bool, is_viewport_image_render: bool,
) -> EndSyncDecision {
    let viewport_sample = if reset { 0 } else { viewport_sample };
    if !is_viewport {
        return EndSyncDecision { interactive_mode: false, sample,
                                 viewport_sample };
    }
    let mut interactive = viewport_sample < INTERACTIVE_MODE_THRESHOLD;
    let mut sample = sample;
    if !taa_reprojection_enabled || is_viewport_image_render {
        interactive = false;
        sample = viewport_sample.max(0) as u64;
    } else if interactive {
        if (viewport_sample as u64) < INTERACTIVE_SAMPLE_MAX {
            sample %= INTERACTIVE_SAMPLE_MAX;
        } else {
            sample = INTERACTIVE_SAMPLE_MAX;
        }
    }
    EndSyncDecision { interactive_mode: interactive, sample, viewport_sample }
}

pub fn time_limit_reached(time_limit: f32, sample: u64,
                          viewport_sample: i64, start: f32,
                          current: f32) -> bool {
    time_limit > 0.0 && sample > 0 && viewport_sample > 0
        && current - start >= time_limit
}

/// Halton radical inverse in `base` for `index` (index >= 1 upstream).
pub fn halton(base: u64, mut index: u64) -> f64 {
    let mut result = 0.0f64;
    let mut fraction = 1.0 / base as f64;
    while index > 0 {
        result += fraction * (index % base) as f64;
        index /= base;
        fraction /= base as f64;
    }
    result
}
fn fract(v: f64) -> f32 { (v - v.floor()) as f32 }

/// Fill every sampling dimension for one sample, mirroring the prime
/// bases, leaps and decorrelation reuse of the original. First filter
/// sample lands on (0,0) so overlays composite in static scenes.
pub fn fill_dimensions(
    sample: u64, interactive: bool, film_scaling_factor: u64,
    custom_jitter: Option<[f32; 2]>,
) -> SamplingData {
    use SamplingDimension as D;
    let mut data = SamplingData::default();
    let set = |data: &mut SamplingData, dim: D, v: f32| {
        data.dimensions[dim.index()] = v;
    };
    {
        let mut sample_filter = sample
            / (film_scaling_factor.max(1) * film_scaling_factor.max(1));
        if interactive { sample_filter %= INTERACTIVE_SAMPLE_AA; }
        let r = match custom_jitter {
            Some(j) => [f64::from(j[0]), f64::from(j[1])],
            None => [halton(2, sample_filter + 1),
                     halton(3, sample_filter + 1)],
        };
        set(&mut data, D::FilterU, fract(r[0] + 0.5));
        set(&mut data, D::FilterV, fract(r[1] + 2.0 / 3.0));
        // For a custom jitter the offsets above still apply upstream
        // via fract(custom + 0.5) on both axes; keep the Halton offsets
        // only for the sequence path.
        if let Some(j) = custom_jitter {
            set(&mut data, D::FilterU, fract(f64::from(j[0]) + 0.5));
            set(&mut data, D::FilterV, fract(f64::from(j[1]) + 0.5));
        }
        set(&mut data, D::Time, r[0] as f32);
        set(&mut data, D::Closure, r[1] as f32);
        set(&mut data, D::RaytraceX, r[0] as f32);
    }
    {
        let r = [halton(5, sample + 1), halton(7, sample + 1),
                 halton(3, sample + 1)];
        set(&mut data, D::LensU, r[0] as f32);
        set(&mut data, D::LensV, r[1] as f32);
        set(&mut data, D::Lightprobe, r[0] as f32);
        set(&mut data, D::Transparency, r[1] as f32);
        set(&mut data, D::AoU, r[0] as f32);
        set(&mut data, D::AoV, r[1] as f32);
        set(&mut data, D::AoW, r[2] as f32);
        set(&mut data, D::CurvesU, r[0] as f32);
    }
    {
        let mut s = sample;
        if interactive { s %= INTERACTIVE_SAMPLE_RAYTRACE; }
        let idx = s * 13 + 1; // leaped Halton
        let r = [halton(5, idx), halton(7, idx), halton(11, idx)];
        set(&mut data, D::ShadowU, r[0] as f32);
        set(&mut data, D::ShadowV, r[1] as f32);
        set(&mut data, D::ShadowW, r[2] as f32);
        set(&mut data, D::RaytraceU, r[0] as f32);
        set(&mut data, D::RaytraceV, r[1] as f32);
        set(&mut data, D::RaytraceW, r[2] as f32);
    }
    {
        let r = [halton(2, sample + 1), halton(3, sample + 1),
                 halton(5, sample + 1)];
        set(&mut data, D::ShadowI, fract(r[0] + 0.5));
        set(&mut data, D::ShadowJ, fract(r[1] + 2.0 / 3.0));
        set(&mut data, D::ShadowK, fract(r[2] + 0.8));
    }
    {
        let mut s = sample;
        if interactive { s %= INTERACTIVE_SAMPLE_VOLUME; }
        let r = [halton(2, s + 1), halton(3, s + 1), halton(5, s + 1)];
        set(&mut data, D::VolumeU, fract(r[0] + 0.5));
        set(&mut data, D::VolumeV, fract(r[1] + 2.0 / 3.0));
        set(&mut data, D::VolumeW, fract(r[2] + 0.8));
    }
    {
        let idx = sample * 5 + 1;
        let r = [halton(2, idx), halton(3, idx)];
        set(&mut data, D::ShadowX, r[0] as f32);
        set(&mut data, D::ShadowY, r[1] as f32);
        set(&mut data, D::SssU, r[0] as f32);
        set(&mut data, D::SssV, r[1] as f32);
    }
    {
        let r = [halton(11, sample + 1), halton(13, sample + 1),
                 halton(17, sample + 1)];
        set(&mut data, D::GbufferU, r[0] as f32);
        set(&mut data, D::GbufferV, r[1] as f32);
        set(&mut data, D::GbufferW, r[2] as f32);
    }
    set(&mut data, D::FilmU, halton(19, sample + 1) as f32);
    {
        let idx = sample * 4 + 1;
        set(&mut data, D::PanoramicU, halton(5, idx) as f32);
        set(&mut data, D::PanoramicV, halton(7, idx) as f32);
    }
    data
}

/// DoF web lookup: radius/theta for the just-rendered sample
/// (`sample` is the post-increment counter upstream).
pub fn dof_disk_sample(sample: u64, dof_ring_count: u64,
                       dof_sample_count: u64) -> (f32, f32) {
    if dof_ring_count == 0 { return (0.0, 0.0); }
    let mut s = (sample as i64 - 1) * (DOF_WEB_DENSITY as i64 - 1);
    s %= dof_sample_count.max(1) as i64;
    let mut ring = 0i64;
    let mut ring_sample_count = 1i64;
    let mut ring_sample = 1i64;
    let mut samples_passed = 1i64;
    while s >= samples_passed {
        ring += 1;
        ring_sample_count = ring * DOF_WEB_DENSITY as i64;
        ring_sample = (s - samples_passed + 1) % ring_sample_count;
        samples_passed += ring_sample_count;
    }
    (ring as f32 / dof_ring_count as f32,
     2.0 * std::f32::consts::PI * ring_sample as f32
         / ring_sample_count as f32)
}

/// Discrete CDF from curve evaluations at x = (u+1)/(n-1), normalised.
pub fn cdf_from_evaluations(evaluate: impl Fn(f32) -> f32, len: usize)
    -> Vec<f32> {
    assert!(len > 1);
    let mut cdf = vec![0.0f32; len];
    for u in 0..len - 1 {
        let x = (u + 1) as f32 / (len - 1) as f32;
        cdf[u + 1] = cdf[u] + evaluate(x);
    }
    let last = cdf[len - 1];
    for v in cdf.iter_mut() { *v /= last; }
    cdf[len - 1] = 1.0;
    cdf
}

/// Invert a CDF into `out_len` evenly spaced quantiles.
pub fn cdf_invert(cdf: &[f32], out_len: usize) -> Vec<f32> {
    assert!(cdf.first() == Some(&0.0) && cdf.last() == Some(&1.0));
    let mut out = vec![0.0f32; out_len];
    for (u, slot) in out.iter_mut().enumerate() {
        let x = (u as f32 / (out_len - 1) as f32).clamp(1e-5, 1.0 - 1e-5);
        for i in 1..cdf.len() {
            if cdf[i] >= x {
                let t = (x - cdf[i]) / (cdf[i] - cdf[i - 1]);
                *slot = (i as f32 + t) / (cdf.len() - 1) as f32;
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn init_and_dimensions() {
        let init = sampling_init(&SamplingInitInputs {
            taa_render_samples: 64, motion_blur_enabled: true,
            motion_blur_steps: 2, ..Default::default() });
        assert_eq!(init.sample_count, 64);
        let dof = sampling_init(&SamplingInitInputs {
            taa_samples: 16, is_viewport: true, dof_jitter: true,
            ..Default::default() });
        assert_eq!(dof.dof_sample_count,
                   web_sample_count(6, dof.dof_ring_count));
        assert_eq!(dof.sample_count % dof.dof_sample_count, 0);
        let data = fill_dimensions(0, false, 1, None);
        assert!(data.dimensions.iter().all(|v| *v >= 0.0 && *v < 1.0));
        assert_eq!(data.dimensions[SamplingDimension::FilterU.index()], 0.0);
        assert_eq!(dof_disk_sample(1, 0, 1), (0.0, 0.0));
        let cdf = cdf_from_evaluations(|_| 1.0, 5);
        assert_eq!(cdf, vec![0.0, 0.25, 0.5, 0.75, 1.0]);
        let inv = cdf_invert(&cdf, 5);
        assert!((inv[2] - 0.5).abs() < 1e-4);
        assert_eq!(jitter_override(&[0.1]), JitterOverride::InvalidLength(1));
    }
}
