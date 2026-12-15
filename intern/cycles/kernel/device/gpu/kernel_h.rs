//! Rust port of upstream Blender file `intern/cycles/kernel/device/gpu/kernel.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/gpu/kernel.h";
pub const ORIGINAL_LINES: u32 = 1538;
pub const STATUS: &str = "written-partial: integrator/shader bodies live in their own headers; kernel registry, queue/compaction, film-convert and filter dispatch ported";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l = self.len(); if l > 0.0 { self * (1.0 / l) } else { self } }
    pub fn min_comp(self) -> f32 { self.x.min(self.y).min(self.z) }
    pub fn max_comp(self) -> f32 { self.x.max(self.y).max(self.z) }
}
impl std::ops::Add for Float3 { type Output = Self; fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Float3 { type Output = Self; fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<f32> for Float3 { type Output = Self; fn mul(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) } }
impl std::ops::Div<f32> for Float3 { type Output = Self; fn div(self, s: f32) -> Self { self * (1.0 / s) } }
impl std::ops::Neg for Float3 { type Output = Self; fn neg(self) -> Self { self * -1.0 } }
impl Float4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub fn xyz(self) -> Float3 { Float3::new(self.x, self.y, self.z) }
}
pub fn saturate(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.clamp(lo, hi) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// One warp/wavefront of lanes, modelled explicitly so the collective
/// operations below have exactly the original lane semantics.
#[derive(Clone, Debug, PartialEq)]
pub struct Warp<T> { pub lanes: Vec<T> }
impl<T: Copy> Warp<T> {
    pub fn new(lanes: Vec<T>) -> Self { Self { lanes } }
    pub fn size(&self) -> u32 { self.lanes.len() as u32 }
    pub fn leader(&self, lane: u32) -> bool { lane % self.size().max(1) == 0 }
    pub fn broadcast(&self, lane: u32) -> Option<T> { self.lanes.get(lane as usize).copied() }
    pub fn shuffle_down(&self, lane: u32, offset: u32) -> Option<T> {
        self.lanes.get((lane + offset) as usize).copied()
    }
}
pub fn warp_reduce_add(lanes: &[i32]) -> i32 {
    // Butterfly reduction, as in the shuffle loop of the original.
    let mut v = lanes.to_vec(); let mut off = (v.len() / 2).max(1);
    while off > 0 && v.len() > 1 {
        for i in 0..v.len() { if i + off < v.len() { v[i] += v[i + off]; } }
        if off == 1 { break; } off /= 2;
    }
    v.first().copied().unwrap_or(0)
}
pub fn warp_reduce_min(lanes: &[u32]) -> u32 {
    let mut v = lanes.to_vec(); let mut off = (v.len() / 2).max(1);
    while off > 0 && v.len() > 1 {
        for i in 0..v.len() { if i + off < v.len() { v[i] = v[i].min(v[i + off]); } }
        if off == 1 { break; } off /= 2;
    }
    v.first().copied().unwrap_or(u32::MAX)
}
pub fn warp_exclusive_scan_add(lanes: &[i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(lanes.len()); let mut acc = 0;
    for &x in lanes { out.push(acc); acc += x; } out
}
pub fn ballot(predicates: &[bool]) -> u64 {
    predicates.iter().enumerate().fold(0u64, |m, (i, &p)| if p && i < 64 { m | (1u64 << i) } else { m })
}
pub fn ballot_count(predicates: &[bool]) -> u32 { ballot(predicates).count_ones() }
pub fn ballot_exclusive_rank(predicates: &[bool], lane: u32) -> u32 {
    predicates.iter().take(lane as usize).filter(|&&p| p).count() as u32
}
pub fn thread_mask(lane: u32) -> u64 { if lane >= 64 { u64::MAX } else { (1u64 << lane) - 1 } }
pub fn global_id_x(block_idx: u32, block_dim: u32, thread_idx: u32) -> u32 {
    block_idx * block_dim + thread_idx
}
pub fn global_size_x(grid_dim: u32, block_dim: u32) -> u32 { grid_dim * block_dim }
pub fn warp_index(thread_idx: u32, warp_size: u32) -> u32 { thread_idx / warp_size.max(1) }
pub fn thread_warp(thread_idx: u32, warp_size: u32) -> u32 { thread_idx % warp_size.max(1) }
pub fn num_warps(block_dim: u32, warp_size: u32) -> u32 { block_dim / warp_size.max(1) }
/// IEEE-754 binary16 conversion (round-to-nearest-even), the semantics of
/// the device half intrinsics used through this header.
pub fn float_to_half(f: f32) -> u16 {
    let b = f.to_bits(); let sign = ((b >> 16) & 0x8000) as u16;
    let exp = ((b >> 23) & 0xff) as i32; let frac = b & 0x7f_ffff;
    if exp == 0xff { return sign | 0x7c00 | if frac != 0 { 0x200 } else { 0 }; }
    let e = exp - 112;
    if e >= 31 { return sign | 0x7c00; }
    if e <= 0 {
        if e < -10 { return sign; }
        let m = frac | 0x80_0000; let shift = (14 - e) as u32;
        let mut h = (m >> shift) as u16;
        if (m >> (shift - 1)) & 1 == 1 && ((m & ((1u32 << (shift - 1)) - 1)) != 0 || h & 1 == 1) { h += 1; }
        return sign | h;
    }
    let mut h = sign | ((e as u16) << 10) | (frac >> 13) as u16;
    if frac & 0x1000 != 0 && (frac & 0xfff != 0 || h & 1 == 1) { h += 1; }
    h
}
pub fn half_to_float(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0f32 } else { 1.0 };
    let exp = ((h >> 10) & 0x1f) as i32; let frac = (h & 0x3ff) as f32;
    match exp {
        0 => sign * (frac / 1024.0) * 2f32.powi(-14),
        31 => if frac == 0.0 { sign * f32::INFINITY } else { f32::NAN },
        _ => sign * (1.0 + frac / 1024.0) * 2f32.powi(exp - 15),
    }
}
pub fn uint_as_float(x: u32) -> f32 { f32::from_bits(x) }
pub fn float_as_uint(x: f32) -> u32 { x.to_bits() }
pub fn int_as_float(x: i32) -> f32 { f32::from_bits(x as u32) }
pub fn float_as_int(x: f32) -> i32 { x.to_bits() as i32 }
/// Fast-math aliases the header maps onto device intrinsics.
pub fn fast_cos(x: f32) -> f32 { x.cos() }
pub fn fast_sin(x: f32) -> f32 { x.sin() }
pub fn fast_pow(x: f32, y: f32) -> f32 { x.powf(y) }
pub fn fast_tan(x: f32) -> f32 { x.tan() }
pub fn fast_log(x: f32) -> f32 { x.ln() }
pub fn fast_exp(x: f32) -> f32 { x.exp() }

pub const GPU_KERNELS: &[&str] = &["integrator_reset", "integrator_init_from_camera", "integrator_init_from_bake", "integrator_intersect_closest", "integrator_intersect_shadow", "integrator_intersect_subsurface", "integrator_intersect_volume_stack", "integrator_intersect_dedicated_light", "integrator_intersect_mnee", "integrator_shade_background", "integrator_shade_light_nee", "integrator_shade_light_forward", "integrator_shade_shadow", "integrator_shade_surface", "integrator_shade_surface_raytrace", "integrator_shade_volume", "integrator_shade_volume_ray_marching", "integrator_shade_dedicated_light", "integrator_queued_paths_array", "integrator_queued_shadow_paths_array", "integrator_active_paths_array", "integrator_terminated_paths_array", "integrator_terminated_shadow_paths_array", "integrator_sorted_paths_array", "integrator_sort_bucket_pass", "integrator_sort_write_pass", "integrator_compact_paths_array", "integrator_compact_states", "integrator_compact_shadow_paths_array", "integrator_compact_shadow_states", "prefix_sum", "adaptive_sampling_convergence_check", "adaptive_sampling_filter_x", "adaptive_sampling_filter_y", "cryptomatte_postprocess", "shader_eval_displace", "shader_eval_background", "shader_eval_curve_shadow_transparency", "shader_eval_volume_density", "filter_color_preprocess", "filter_color_preprocess_to_surface", "filter_guiding_preprocess", "filter_guiding_preprocess_to_surface", "filter_guiding_set_fake_albedo", "filter_color_postprocess", "filter_color_postprocess_from_surface", "filter_color_flip_y", "integrator_shadow_catcher_count_possible_splits", "volume_guiding_filter_x", "volume_guiding_filter_y"];
pub const FILM_CONVERT_VARIANTS: &[(&str, usize)] = &[
    ("depth", 1),
    ("mist", 1),
    ("volume_majorant", 1),
    ("sample_count", 1),
    ("float", 1),
    ("light_path", 3),
    ("rgbe", 3),
    ("float3", 3),
    ("motion", 4),
    ("cryptomatte", 4),
    ("shadow_catcher", 4),
    ("shadow_catcher_matte_with_shadow", 4),
    ("combined", 4),
    ("float4", 4),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelClass { Integrator, Queue, Sort, FilmConvert, Filter, ShaderEval, Utility }
pub fn classify(name: &str) -> KernelClass {
    if name.starts_with("film_convert_") { KernelClass::FilmConvert }
    else if name.contains("sort") { KernelClass::Sort }
    else if name.contains("_paths_array") || name.contains("compact") { KernelClass::Queue }
    else if name.starts_with("filter_") || name.contains("guiding_filter")
        || name.starts_with("adaptive_") { KernelClass::Filter }
    else if name.starts_with("shader_eval_") { KernelClass::ShaderEval }
    else if name.starts_with("integrator_") { KernelClass::Integrator }
    else { KernelClass::Utility }
}
pub fn kernel_symbol(name: &str) -> String { format!("kernel_gpu_{name}") }
pub fn is_kernel(name: &str) -> bool {
    GPU_KERNELS.contains(&name)
        || FILM_CONVERT_VARIANTS.iter().any(|(v, _)| {
            name == format!("film_convert_{v}") || name == format!("film_convert_{v}_half_rgba") })
}
/// Block size class: queue kernels use the parallel block sizes, the
/// rest the tunable integrator block size.
pub fn block_size(name: &str, integrator_block: u32, parallel_block: u32, sort_block: u32) -> u32 {
    match classify(name) {
        KernelClass::Queue => parallel_block,
        KernelClass::Sort => sort_block,
        _ => integrator_block,
    }
}
pub fn grid_blocks(work_size: u32, block: u32) -> u32 { work_size.div_ceil(block.max(1)) }
/// State index for a work item: through the path index array when present.
pub fn state_index(path_index_array: Option<&[i32]>, global_index: usize) -> i32 {
    path_index_array.map_or(global_index as i32, |a| a[global_index])
}
// Queue kernels over queued_kernel state.
pub fn queued_paths_array(queued: &[i32], kernel_index: i32) -> Vec<i32> {
    queued.iter().enumerate().filter(|(_, &q)| q == kernel_index)
        .map(|(i, _)| i as i32).collect()
}
pub fn active_paths_array(queued: &[i32]) -> Vec<i32> {
    queued.iter().enumerate().filter(|(_, &q)| q != 0).map(|(i, _)| i as i32).collect()
}
pub fn terminated_paths_array(queued: &[i32]) -> Vec<i32> {
    queued.iter().enumerate().filter(|(_, &q)| q == 0).map(|(i, _)| i as i32).collect()
}
pub fn sorted_paths_array(queued: &[i32], kernel_index: i32, sort_key: &[u32],
                          max_shaders: usize) -> Vec<i32> {
    let mut idx = queued_paths_array(queued, kernel_index);
    idx.sort_by_key(|&i| (sort_key[i as usize] as usize) % max_shaders.max(1));
    idx
}
/// Compaction: move surviving states to the front, return new count.
pub fn compact_states<T: Copy>(states: &mut [T], queued: &[i32]) -> usize {
    let mut write = 0;
    for read in 0..states.len() {
        if queued.get(read).copied().unwrap_or(0) != 0 {
            states[write] = states[read]; write += 1;
        }
    }
    write
}
pub fn integrator_reset(queued: &mut [i32], num_states: usize) {
    for q in queued.iter_mut().take(num_states) { *q = 0; }
}
pub fn prefix_sum(counter: &mut [i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(counter.len()); let mut acc = 0;
    for c in counter.iter_mut() { out.push(acc); acc += *c; *c = 0; }
    out
}
// Film conversion.
#[derive(Clone, Copy, Debug)]
pub struct KernelFilmConvert {
    pub pass_stride: usize, pub pixel_stride: usize, pub exposure: f32,
    pub width: usize, pub height: usize,
}
pub fn film_convert_pixel(variant: &str, pass: &[f32], exposure: f32) -> Float4 {
    let g = |i: usize| pass.get(i).copied().unwrap_or(0.0);
    match variant {
        "depth" | "mist" | "volume_majorant" | "sample_count" | "float" =>
            Float4::new(g(0), g(0), g(0), 1.0),
        "light_path" | "float3" => Float4::new(g(0), g(1), g(2), 1.0),
        "rgbe" => { let e = 2f32.powi(g(3) as i32 - 128);
                    Float4::new(g(0) * e, g(1) * e, g(2) * e, 1.0) }
        "combined" => Float4::new(g(0) * exposure, g(1) * exposure, g(2) * exposure, g(3)),
        _ => Float4::new(g(0), g(1), g(2), g(3)),
    }
}
/// kernel_gpu_film_convert_half_write: pack rgba as half floats.
pub fn film_convert_half_write(pixel: Float4) -> [u16; 4] {
    [float_to_half(pixel.x), float_to_half(pixel.y),
     float_to_half(pixel.z), float_to_half(pixel.w)]
}
pub fn film_convert_buffer(variant: &str, buffer: &[f32], kfc: &KernelFilmConvert) -> Vec<Float4> {
    let pixels = kfc.width * kfc.height;
    (0..pixels).map(|i| {
        let start = i * kfc.pass_stride;
        film_convert_pixel(variant, &buffer[start..], kfc.exposure)
    }).collect()
}
// Filters and postprocess.
pub fn filter_color_flip_y(buffer: &mut [f32], width: usize, height: usize, stride: usize) {
    for y in 0..height / 2 {
        let (a, b) = (y * width * stride, (height - 1 - y) * width * stride);
        for i in 0..width * stride { buffer.swap(a + i, b + i); }
    }
}
pub fn filter_color_preprocess(pixel: Float4) -> Float4 {
    Float4::new(pixel.x.max(0.0), pixel.y.max(0.0), pixel.z.max(0.0), pixel.w)
}
pub fn filter_color_postprocess(pixel: Float4, exposure: f32) -> Float4 {
    Float4::new(saturate(pixel.x * exposure), saturate(pixel.y * exposure),
                saturate(pixel.z * exposure), pixel.w)
}
pub fn cryptomatte_postprocess(ids: &mut [(f32, f32)]) {
    ids.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
}
pub fn adaptive_sampling_filter_3tap(v: &[f32]) -> Vec<f32> {
    v.iter().enumerate().map(|(i, &x)| {
        let l = if i == 0 { x } else { v[i - 1] };
        let r = if i + 1 == v.len() { x } else { v[i + 1] };
        0.25 * l + 0.5 * x + 0.25 * r
    }).collect()
}
pub fn shadow_catcher_count_possible_splits(alpha: &[f32]) -> usize {
    alpha.iter().filter(|&&a| a > 0.0 && a < 1.0).count()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registry_and_queues() {
        assert!(is_kernel("integrator_shade_surface"));
        assert!(is_kernel("film_convert_combined_half_rgba"));
        assert_eq!(classify("integrator_sorted_paths_array"), KernelClass::Sort);
        assert_eq!(queued_paths_array(&[1, 2, 1], 1), vec![0, 2]);
        assert_eq!(terminated_paths_array(&[1, 0, 2]), vec![1]);
        let mut states = [10, 11, 12, 13];
        assert_eq!(compact_states(&mut states, &[1, 0, 1, 0]), 2);
        assert_eq!(&states[..2], &[10, 12]);
    }
    #[test] fn film_and_filters() {
        let p = film_convert_pixel("combined", &[0.5, 0.25, 0.125, 1.0], 2.0);
        assert!((p.x - 1.0).abs() < 1e-6);
        assert_eq!(film_convert_half_write(Float4::new(1.0, 0.0, 0.0, 1.0))[0], 0x3c00);
        let mut buf = vec![1.0, 2.0, 3.0, 4.0];
        filter_color_flip_y(&mut buf, 2, 2, 1);
        assert_eq!(buf, vec![3.0, 4.0, 1.0, 2.0]);
    }
}
