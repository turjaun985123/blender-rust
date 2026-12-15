//! Rust port of `intern/cycles/integrator/denoiser_oidn.cpp`: CPU OIDN
//! denoising — guiding-pass scaling/prefiltering, fake albedo, filter
//! execution with progress cancellation, and output postprocessing.
//! The render buffer is a plain float slice; OIDN execution is a hook.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_oidn.cpp";
pub const ORIGINAL_LINES: u32 = 742;
pub const STATUS: &str = "written-partial: OIDN library, device queue copies and pass-accessor kernels are stand-ins; buffer scaling/postprocess logic is a CPU mirror";

pub const PASS_UNUSED: i32 = -1;
pub const PASS_ALBEDO: u32 = 1 << 0;
pub const PASS_NORMAL: u32 = 1 << 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassType {
    Combined, ShadowCatcherMatte, ShadowCatcher,
    DenoisingAlbedo, DenoisingNormal, SampleCount,
}
impl PassType {
    pub fn num_components(&self) -> i32 {
        match self { PassType::SampleCount => 1,
                     PassType::Combined | PassType::ShadowCatcher
                     | PassType::ShadowCatcherMatte => 4,
                     _ => 3 }
    }
    pub fn use_compositing(&self) -> bool {
        matches!(self, PassType::ShadowCatcherMatte)
    }
    pub fn use_denoising_albedo(&self) -> bool {
        matches!(self, PassType::Combined | PassType::ShadowCatcherMatte)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassMode { Noisy, Denoised }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prefilter { None, Fast, Accurate }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality { Fast, Balanced, High }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams {
    pub width: i32, pub height: i32, pub full_x: i32, pub full_y: i32,
    pub offset: i32, pub stride: i32, pub pass_stride: i32,
}
impl BufferParams {
    /// Float index of pixel (x, y)'s pass area.
    pub fn pixel_index(&self, x: i32, y: i32) -> usize {
        let pixel = self.offset + (self.full_x + x)
            + (self.full_y + y) * self.stride;
        (pixel.max(0) as usize) * (self.pass_stride.max(0) as usize)
    }
    pub fn num_pixels(&self) -> usize {
        (self.width.max(0) as usize) * (self.height.max(0) as usize)
    }
}

/// One OIDN image pass descriptor.
#[derive(Clone, Debug, PartialEq)]
pub struct OidnPass {
    pub name: String, // color / albedo / normal / output; empty = absent
    pub pass_type: PassType,
    pub mode: PassMode,
    pub num_components: i32,
    pub use_compositing: bool,
    pub use_denoising_albedo: bool,
    pub offset: i32,
    pub need_scale: bool,
    pub is_filtered: bool,
    pub scaled_buffer: Vec<f32>,
}
impl Default for OidnPass {
    fn default() -> Self {
        Self { name: String::new(), pass_type: PassType::Combined,
               mode: PassMode::Noisy, num_components: -1,
               use_compositing: false, use_denoising_albedo: true,
               offset: -1, need_scale: false, is_filtered: false,
               scaled_buffer: Vec::new() }
    }
}
impl OidnPass {
    pub fn new(name: &str, pass_type: PassType, mode: PassMode, offset: i32) -> Self {
        Self {
            name: name.to_string(), pass_type, mode,
            num_components: pass_type.num_components(),
            use_compositing: pass_type.use_compositing(),
            use_denoising_albedo: pass_type.use_denoising_albedo(),
            offset,
            // Albedo/normal need sample-count scaling; colour relies on
            // OIDN auto-exposure unless adaptive sampling is in play.
            need_scale: matches!(pass_type,
                                 PassType::DenoisingAlbedo | PassType::DenoisingNormal),
            is_filtered: false, scaled_buffer: Vec::new(),
        }
    }
    pub fn present(&self) -> bool { !self.name.is_empty() }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenoiseParams {
    pub passes: u32, pub prefilter: Prefilter, pub quality: Quality,
}
impl Default for DenoiseParams {
    fn default() -> Self {
        Self { passes: PASS_ALBEDO | PASS_NORMAL,
               prefilter: Prefilter::Accurate, quality: Quality::High }
    }
}

/// Pass offsets in the render buffer, supplied by the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PassOffsets {
    pub combined_noisy: i32, pub combined_denoised: i32,
    pub matte_noisy: i32, pub matte_denoised: i32,
    pub shadow_noisy: i32, pub shadow_denoised: i32,
    pub albedo: i32, pub normal: i32, pub sample_count: i32,
}
impl PassOffsets {
    pub fn offset(&self, pass: PassType, mode: PassMode) -> i32 {
        match (pass, mode) {
            (PassType::Combined, PassMode::Noisy) => self.combined_noisy,
            (PassType::Combined, PassMode::Denoised) => self.combined_denoised,
            (PassType::ShadowCatcherMatte, PassMode::Noisy) => self.matte_noisy,
            (PassType::ShadowCatcherMatte, PassMode::Denoised) => self.matte_denoised,
            (PassType::ShadowCatcher, PassMode::Noisy) => self.shadow_noisy,
            (PassType::ShadowCatcher, PassMode::Denoised) => self.shadow_denoised,
            (PassType::DenoisingAlbedo, _) => self.albedo,
            (PassType::DenoisingNormal, _) => self.normal,
            (PassType::SampleCount, _) => self.sample_count,
        }
    }
}

pub struct OidnDenoiseContext {
    pub params: DenoiseParams,
    pub buffer_params: BufferParams,
    pub offsets: PassOffsets,
    pub num_samples: i32,
    pub allow_inplace: bool,
    pub albedo_pass: OidnPass,
    pub normal_pass: OidnPass,
    pub albedo_replaced_with_fake: bool,
    pub log: Vec<String>,
}
impl OidnDenoiseContext {
    pub fn new(params: DenoiseParams, buffer_params: BufferParams,
               offsets: PassOffsets, num_samples: i32, allow_inplace: bool) -> Self {
        let albedo_pass = if params.passes & PASS_ALBEDO != 0 {
            OidnPass::new("albedo", PassType::DenoisingAlbedo, PassMode::Noisy,
                          offsets.albedo)
        } else { OidnPass::default() };
        let normal_pass = if params.passes & PASS_NORMAL != 0 {
            OidnPass::new("normal", PassType::DenoisingNormal, PassMode::Noisy,
                          offsets.normal)
        } else { OidnPass::default() };
        Self { params, buffer_params, offsets, num_samples, allow_inplace,
               albedo_pass, normal_pass, albedo_replaced_with_fake: false,
               log: Vec::new() }
    }
    pub fn need_denoising(&self) -> bool {
        !(self.buffer_params.width == 0 && self.buffer_params.height == 0)
    }
    fn sample_count_at(&self, buffer: &[f32], pixel: usize) -> Option<f32> {
        if self.offsets.sample_count == PASS_UNUSED { return None; }
        // Sample count is stored bit-cast in a float slot upstream.
        buffer.get(pixel + self.offsets.sample_count as usize)
            .map(|v| v.to_bits() as f32)
    }
    pub fn is_pass_scale_needed(&self, pass: &OidnPass) -> bool {
        if self.offsets.sample_count != PASS_UNUSED {
            return true; // adaptive sampling: per-pixel counts differ
        }
        if !pass.need_scale { return false; }
        if self.num_samples == 1 { return false; }
        true
    }

    /// Scale a guiding pass down by sample count, in place or into a
    /// side buffer when inplace modification is not allowed.
    pub fn read_guiding_pass(&mut self, buffer: &mut [f32], which_albedo: bool) {
        let pass = if which_albedo { &self.albedo_pass } else { &self.normal_pass };
        if !pass.present() { return; }
        if self.params.prefilter != Prefilter::Accurate
            && !self.is_pass_scale_needed(pass) {
            return;
        }
        if self.allow_inplace {
            self.scale_pass_in_buffer(buffer, which_albedo);
        } else {
            self.read_pass_into_buffer(buffer, which_albedo);
        }
    }
    fn scale_pass_in_buffer(&mut self, buffer: &mut [f32], which_albedo: bool) {
        let offset = if which_albedo { self.albedo_pass.offset }
                     else { self.normal_pass.offset };
        if offset == PASS_UNUSED { return; }
        for y in 0..self.buffer_params.height {
            for x in 0..self.buffer_params.width {
                let pixel = self.buffer_params.pixel_index(x, y);
                let scale = 1.0 / self.sample_count_at(buffer, pixel)
                    .unwrap_or(self.num_samples as f32);
                for c in 0..3 {
                    let idx = pixel + offset as usize + c;
                    if let Some(v) = buffer.get_mut(idx) { *v *= scale; }
                }
            }
        }
    }
    fn read_pass_into_buffer(&mut self, buffer: &[f32], which_albedo: bool) {
        let (offset, name) = if which_albedo {
            (self.albedo_pass.offset, "albedo")
        } else {
            (self.normal_pass.offset, "normal")
        };
        self.log.push(format!("alloc_scaled_buffer({name})"));
        let mut scaled = vec![0.0f32; self.buffer_params.num_pixels() * 3];
        for y in 0..self.buffer_params.height {
            for x in 0..self.buffer_params.width {
                let pixel = self.buffer_params.pixel_index(x, y);
                let scale = 1.0 / self.sample_count_at(buffer, pixel)
                    .unwrap_or(self.num_samples as f32);
                let dst = ((y * self.buffer_params.width + x).max(0) as usize) * 3;
                for c in 0..3 {
                    if offset != PASS_UNUSED {
                        if let Some(&v) = buffer.get(pixel + offset as usize + c) {
                            scaled[dst + c] = v * scale;
                        }
                    }
                }
            }
        }
        if which_albedo { self.albedo_pass.scaled_buffer = scaled; }
        else { self.normal_pass.scaled_buffer = scaled; }
    }
    pub fn read_guiding_passes(&mut self, buffer: &mut [f32]) {
        self.read_guiding_pass(buffer, true);
        self.read_guiding_pass(buffer, false);
    }

    /// Accurate prefilter denoises guiding passes once, in place.
    pub fn filter_guiding_pass_if_needed(
        &mut self, which_albedo: bool,
        execute: &mut dyn FnMut(&str) -> bool) -> bool {
        let pass = if which_albedo { &self.albedo_pass } else { &self.normal_pass };
        if self.params.prefilter != Prefilter::Accurate || !pass.present()
            || pass.is_filtered {
            return true;
        }
        let filter = if pass.pass_type == PassType::DenoisingAlbedo {
            "albedo_filter" } else { "normal_filter" };
        if !execute(filter) { return false; }
        if which_albedo { self.albedo_pass.is_filtered = true; }
        else { self.normal_pass.is_filtered = true; }
        true
    }

    /// Replace real albedo with flat 0.5 grey for passes that must not
    /// use it; afterwards real-albedo passes can no longer run.
    pub fn set_fake_albedo_pass(&mut self) {
        if !self.albedo_replaced_with_fake {
            let n = self.buffer_params.num_pixels() * 3;
            self.albedo_pass.scaled_buffer = vec![0.5; n];
            self.albedo_replaced_with_fake = true;
        }
        self.log.push("set_pass(albedo=fake)".into());
    }

    /// Denoise one pass. `execute` stands in for commit+execute of the
    /// main filter (and guiding prefilters); it receives the filter name
    /// and the cleanAux flag via the log.
    pub fn denoise_pass(&mut self, buffer: &mut [f32], pass_type: PassType,
                        has_filter: bool,
                        execute: &mut dyn FnMut(&str) -> bool) -> bool {
        let color = OidnPass::new("color", pass_type, PassMode::Noisy,
                                  self.offsets.offset(pass_type, PassMode::Noisy));
        if color.offset == PASS_UNUSED { return true; }
        if color.use_denoising_albedo && self.albedo_replaced_with_fake {
            return false;
        }
        let output = OidnPass::new("output", pass_type, PassMode::Denoised,
                                   self.offsets.offset(pass_type, PassMode::Denoised));
        if output.offset == PASS_UNUSED { return false; }
        // Input may be read into the output slot when compositing/scaling
        // is required; recorded, values already live in the buffer here.
        if color.use_compositing || self.is_pass_scale_needed(&color) {
            self.log.push("read_input_pass(into_output)".into());
        }
        if !has_filter { return false; }
        if !self.filter_guiding_pass_if_needed(true, execute) { return false; }
        if !self.filter_guiding_pass_if_needed(false, execute) { return false; }
        self.log.push("set_input_pass(color)".into());
        if self.albedo_pass.present() {
            if color.use_denoising_albedo {
                self.log.push("set_pass(albedo)".into());
            } else {
                self.set_fake_albedo_pass();
            }
        }
        if self.normal_pass.present() {
            self.log.push("set_pass(normal)".into());
        }
        self.log.push("set_output_pass(output)".into());
        let clean_aux = self.params.prefilter != Prefilter::Fast;
        self.log.push(format!("cleanAux={clean_aux}"));
        if !execute("filter") { return false; }
        self.postprocess_output(buffer, &color, &output);
        true
    }

    /// Rescale denoised RGB back up (sample count / compositing) and fix
    /// the alpha channel from the noisy pass or zero.
    pub fn postprocess_output(&self, buffer: &mut [f32],
                              input: &OidnPass, output: &OidnPass) {
        let has_sample_count = self.offsets.sample_count != PASS_UNUSED;
        let need_scale = has_sample_count || input.use_compositing;
        for y in 0..self.buffer_params.height {
            for x in 0..self.buffer_params.width {
                let pixel = self.buffer_params.pixel_index(x, y);
                let out = pixel + output.offset as usize;
                if need_scale {
                    let scale = self.sample_count_at(buffer, pixel)
                        .unwrap_or(self.num_samples as f32);
                    for c in 0..3 {
                        if let Some(v) = buffer.get_mut(out + c) { *v *= scale; }
                    }
                }
                if output.num_components != 3 {
                    if !input.use_compositing {
                        let noisy_alpha = buffer
                            .get(pixel + input.offset as usize + 3).copied();
                        if let (Some(a), Some(slot)) =
                            (noisy_alpha, buffer.get_mut(out + 3)) {
                            *slot = a;
                        }
                    } else if let Some(slot) = buffer.get_mut(out + 3) {
                        *slot = 0.0;
                    }
                }
            }
        }
    }
}

/// Progress monitor: returning false cancels OIDN execution.
pub fn progress_monitor(cancelled: bool) -> bool { !cancelled }

#[derive(Clone, Debug, Default)]
pub struct OidnDenoiser {
    pub has_device: bool,
    pub has_filter: bool,
    pub has_albedo_filter: bool,
    pub has_normal_filter: bool,
    pub quality: Quality,
    pub use_pass_albedo: bool,
    pub use_pass_normal: bool,
    pub configured_size: (i32, i32),
    pub is_configured: bool,
    pub cancelled: bool,
    pub error: Option<String>,
    pub mutex_locked: bool,
    pub log: Vec<String>,
}
impl Default for Quality { fn default() -> Self { Quality::High } }
impl OidnDenoiser {
    pub fn new() -> Self { Self::default() }
    /// Commit+execute; cancelled is not an error.
    pub fn commit_and_execute_filter(&mut self, result: &str) -> bool {
        match result {
            "ok" | "cancelled" => true,
            other => {
                self.error = Some(other.to_string());
                false
            }
        }
    }
    pub fn denoise_create_if_needed(&mut self, params: &DenoiseParams,
                                    create_ok: bool) -> bool {
        if !self.has_device {
            if !create_ok { return false; }
            self.has_device = true;
            self.log.push("oidnNewDevice(CPU,setAffinity=false)".into());
        }
        let use_albedo = params.passes & PASS_ALBEDO != 0;
        let use_normal = params.passes & PASS_NORMAL != 0;
        let recreate = !self.has_filter
            || self.use_pass_albedo != use_albedo
            || self.use_pass_normal != use_normal
            || self.quality != params.quality;
        if !recreate { return true; }
        self.has_albedo_filter = false;
        self.has_normal_filter = false;
        self.has_filter = false;
        if !create_ok { return false; }
        self.has_filter = true;
        self.has_albedo_filter = use_albedo;
        self.has_normal_filter = use_normal;
        self.use_pass_albedo = use_albedo;
        self.use_pass_normal = use_normal;
        self.quality = params.quality;
        self.log.push("set_progress_monitor(all filters)".into());
        true
    }
    fn configure(&mut self, width: i32, height: i32) -> bool {
        if self.is_configured && self.configured_size == (width, height) {
            return true;
        }
        self.configured_size = (width, height);
        self.is_configured = true;
        true
    }

    /// Whole-buffer entry: lock, stage host data, denoise the three
    /// passes in order, copy back. Without OIDN support this is a no-op
    /// success upstream (the path is not supposed to be reached).
    pub fn denoise_buffer(&mut self, params: &DenoiseParams,
                          buffer_params: BufferParams, offsets: PassOffsets,
                          buffer: &mut [f32], num_samples: i32,
                          allow_inplace: bool, with_oidn: bool,
                          has_gpu_queue: bool,
                          execute: &mut dyn FnMut(&str) -> bool) -> bool {
        if !with_oidn { return true; }
        if self.mutex_locked { return false; }
        self.mutex_locked = true;
        self.log.push(if has_gpu_queue {
            "queue_copy_from_device".into()
        } else {
            "copy_from_device".into()
        });
        let mut ctx = OidnDenoiseContext::new(
            *params, buffer_params, offsets, num_samples, allow_inplace);
        let mut ok = true;
        if ctx.need_denoising() {
            ctx.read_guiding_passes(buffer);
            if !self.denoise_create_if_needed(params, true) {
                ok = false;
            } else if !self.configure(buffer_params.width, buffer_params.height) {
                ok = false;
            } else {
                for pass in [PassType::Combined, PassType::ShadowCatcherMatte,
                             PassType::ShadowCatcher] {
                    if !ctx.denoise_pass(buffer, pass, self.has_filter, execute) {
                        ok = false;
                        break;
                    }
                    if self.cancelled { ok = false; break; }
                }
                if ok {
                    self.log.push(if has_gpu_queue {
                        "queue_copy_to_device".into()
                    } else {
                        "copy_to_device".into()
                    });
                }
            }
        }
        self.log.extend(ctx.log);
        self.mutex_locked = false;
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (BufferParams, PassOffsets, Vec<f32>) {
        let bp = BufferParams { width: 2, height: 1, full_x: 0, full_y: 0,
                                offset: 0, stride: 2, pass_stride: 16 };
        let offsets = PassOffsets {
            combined_noisy: 0, combined_denoised: 4,
            matte_noisy: PASS_UNUSED, matte_denoised: PASS_UNUSED,
            shadow_noisy: PASS_UNUSED, shadow_denoised: PASS_UNUSED,
            albedo: 8, normal: 11, sample_count: PASS_UNUSED,
        };
        let mut buffer = vec![0.0f32; 32];
        // pixel 0: noisy rgba, denoised rgb, albedo rgb
        buffer[0..4].copy_from_slice(&[4.0, 2.0, 1.0, 0.25]);
        buffer[4..8].copy_from_slice(&[1.0, 1.0, 1.0, 9.0]);
        buffer[8..11].copy_from_slice(&[8.0, 4.0, 2.0]);
        (bp, offsets, buffer)
    }
    #[test]
    fn guiding_scale_and_alpha_postprocess() {
        let (bp, offsets, mut buffer) = setup();
        let mut d = OidnDenoiser::new();
        let params = DenoiseParams::default();
        let ok = d.denoise_buffer(&params, bp, offsets, &mut buffer, 4, true,
                                  true, false, &mut |_| true);
        assert!(ok);
        // Albedo scaled down by 4 samples in place.
        assert_eq!(buffer[8], 2.0);
        // Alpha copied from noisy pass.
        assert_eq!(buffer[7], 0.25);
        assert!(d.log.iter().any(|l| l == "cleanAux=true"));
    }
    #[test]
    fn fake_albedo_blocks_later_real_pass() {
        let (bp, offsets, mut buffer) = setup();
        let mut ctx = OidnDenoiseContext::new(
            DenoiseParams::default(), bp, offsets, 4, true);
        ctx.set_fake_albedo_pass();
        assert!(ctx.albedo_pass.scaled_buffer.iter().all(|&v| v == 0.5));
        assert!(!ctx.denoise_pass(&mut buffer, PassType::Combined, true,
                                  &mut |_| true));
        // Missing noisy pass is a silent success.
        let mut ctx = OidnDenoiseContext::new(
            DenoiseParams::default(), bp, offsets, 4, true);
        assert!(ctx.denoise_pass(&mut buffer, PassType::ShadowCatcher, true,
                                 &mut |_| true));
    }
    #[test]
    fn scale_needed_rules() {
        let (bp, offsets, _) = setup();
        let ctx = OidnDenoiseContext::new(DenoiseParams::default(), bp, offsets, 1, true);
        assert!(!ctx.is_pass_scale_needed(&ctx.albedo_pass)); // 1 sample
        let ctx = OidnDenoiseContext::new(DenoiseParams::default(), bp, offsets, 8, true);
        assert!(ctx.is_pass_scale_needed(&ctx.albedo_pass));
        assert!(progress_monitor(false));
        assert!(!progress_monitor(true));
    }
}
