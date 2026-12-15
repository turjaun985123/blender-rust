//! Rust port of `intern/cycles/integrator/pass_accessor.cpp`: dispatch
//! from pass type to film-convert family, kernel-convert parameter setup,
//! destination padding and tile pixel write-back. Kernel execution itself
//! lives in the CPU/GPU accessor files; here it is a recorded hook.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/pass_accessor.cpp";
pub const ORIGINAL_LINES: u32 = 330;
pub const STATUS: &str = "written-partial: Pass/BufferParams types and film-convert kernels are stand-ins; dispatch/padding/write-back logic is a CPU mirror";

pub const PASS_UNUSED: i32 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassType {
    None, Combined, Depth, Mist, Normal, Uv, Vector, Motion, ObjectId,
    MaterialId, DiffuseColor, DiffuseDirect, DiffuseIndirect, GlossyColor,
    GlossyDirect, GlossyIndirect, TransmissionColor, TransmissionDirect,
    TransmissionIndirect, Emission, Background, Ao, ShadowCatcher,
    ShadowCatcherMatte, SampleCount, Cryptomatte, VolumeMajorant,
    GuidingColor, GuidingProbability, GuidingAvgRoughness, LightGroup,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassMode { Noisy, Denoised }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassInfo {
    pub num_components: i32,
    pub use_exposure: bool,
    pub use_filter: bool,
    pub scale: f32,
    pub divide_type: PassType,
    pub direct_type: PassType,
    pub indirect_type: PassType,
}
impl PassInfo {
    pub fn for_pass(pass: PassType, mode: PassMode) -> Self {
        use PassType::*;
        let components = match pass {
            Depth | Mist | VolumeMajorant | SampleCount | ObjectId
            | MaterialId | GuidingProbability => 1,
            Combined | Motion | Cryptomatte => 4,
            ShadowCatcher | ShadowCatcherMatte => 4,
            _ => 3,
        };
        let (divide, direct, indirect) = match pass {
            DiffuseDirect | DiffuseIndirect => (DiffuseColor, DiffuseDirect, DiffuseIndirect),
            GlossyDirect | GlossyIndirect => (GlossyColor, GlossyDirect, GlossyIndirect),
            TransmissionDirect | TransmissionIndirect =>
                (TransmissionColor, TransmissionDirect, TransmissionIndirect),
            _ => (None, None, None),
        };
        let _ = mode;
        Self { num_components: components, use_exposure: true, use_filter: true,
               scale: 1.0, divide_type: divide, direct_type: direct,
               indirect_type: indirect }
    }
}
pub fn is_volume_guiding_pass(pass: PassType) -> bool {
    matches!(pass, PassType::GuidingProbability | PassType::GuidingAvgRoughness)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassAccessInfo {
    pub pass_type: PassType, pub mode: PassMode,
    pub include_albedo: bool, pub is_lightgroup: bool, pub offset: i32,
    pub use_sample_count: bool,
    pub use_approximate_shadow_catcher: bool,
    pub use_approximate_shadow_catcher_background: bool,
    pub show_active_pixels: bool,
}
impl Default for PassAccessInfo {
    fn default() -> Self {
        Self { pass_type: PassType::None, mode: PassMode::Noisy,
               include_albedo: false, is_lightgroup: false, offset: PASS_UNUSED,
               use_sample_count: true, use_approximate_shadow_catcher: false,
               use_approximate_shadow_catcher_background: false,
               show_active_pixels: false }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams {
    pub width: i32, pub height: i32, pub pass_stride: i32,
    pub combined: i32, pub sample_count: i32, pub adaptive_aux: i32,
    pub motion_weight: i32, pub shadow_catcher: i32,
    pub shadow_catcher_sample_count: i32, pub shadow_catcher_matte: i32,
    pub background: i32,
    pub divide_offset: i32, pub direct_offset: i32, pub indirect_offset: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertFamily {
    Rgbe, Float, Depth, Mist, VolumeMajorant, SampleCount, Motion,
    Cryptomatte, ShadowCatcherMatteWithShadow, ShadowCatcher, LightPath,
    Float3, Combined, Float4,
}
impl ConvertFamily {
    pub fn kernel_name(&self) -> &'static str {
        match self {
            Self::Rgbe => "film_convert_rgbe", Self::Float => "film_convert_float",
            Self::Depth => "film_convert_depth", Self::Mist => "film_convert_mist",
            Self::VolumeMajorant => "film_convert_volume_majorant",
            Self::SampleCount => "film_convert_sample_count",
            Self::Motion => "film_convert_motion",
            Self::Cryptomatte => "film_convert_cryptomatte",
            Self::ShadowCatcherMatteWithShadow =>
                "film_convert_shadow_catcher_matte_with_shadow",
            Self::ShadowCatcher => "film_convert_shadow_catcher",
            Self::LightPath => "film_convert_light_path",
            Self::Float3 => "film_convert_float3",
            Self::Combined => "film_convert_combined",
            Self::Float4 => "film_convert_float4",
        }
    }
}

/// Dispatch exactly as the original branch structure; also returns the
/// number of components the kernel writes (for padding decisions).
pub fn dispatch(info: &PassAccessInfo, dest_components: i32)
                -> (ConvertFamily, i32) {
    use PassType::*;
    let pass_info = PassInfo::for_pass(info.pass_type, info.mode);
    let mut written = pass_info.num_components;
    let family = if pass_info.num_components == 1 {
        if is_volume_guiding_pass(info.pass_type) {
            written = 3;
            ConvertFamily::Rgbe
        } else if info.mode == PassMode::Denoised {
            ConvertFamily::Float // denoised scalar: already final
        } else {
            match info.pass_type {
                Depth => ConvertFamily::Depth,
                Mist => ConvertFamily::Mist,
                VolumeMajorant => ConvertFamily::VolumeMajorant,
                SampleCount => ConvertFamily::SampleCount,
                _ => ConvertFamily::Float,
            }
        }
    } else if info.pass_type == Motion {
        debug_assert_eq!(dest_components, 4);
        ConvertFamily::Motion
    } else if info.pass_type == Cryptomatte {
        debug_assert_eq!(dest_components, 4);
        ConvertFamily::Cryptomatte
    } else if info.pass_type == ShadowCatcherMatte
        && info.use_approximate_shadow_catcher {
        ConvertFamily::ShadowCatcherMatteWithShadow
    } else if info.pass_type == ShadowCatcher && info.mode != PassMode::Denoised {
        ConvertFamily::ShadowCatcher
    } else if (pass_info.divide_type != None || pass_info.direct_type != None
        || pass_info.indirect_type != None) && info.mode != PassMode::Denoised {
        written = 4;
        ConvertFamily::LightPath
    } else if pass_info.num_components == 3 {
        if matches!(info.pass_type, DiffuseColor | GlossyColor | TransmissionColor) {
            written = dest_components; // alpha written for colour passes
        }
        ConvertFamily::Float3
    } else if dest_components == 3 {
        ConvertFamily::Float3 // denoiser reading RGBA without alpha
    } else if matches!(info.pass_type, Combined | ShadowCatcher | ShadowCatcherMatte) {
        ConvertFamily::Combined // transparency in 4th component
    } else {
        ConvertFamily::Float4
    };
    (family, written)
}

/// Destination description (float and/or half-rgba targets).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Destination {
    pub num_components: i32,
    pub pixel_stride: i32, // 0 = num_components
    pub offset: usize,     // in pixels
    pub stride: i32,
    pub has_float: bool,
    pub has_half_rgba: bool,
}
impl Destination {
    pub fn from_pass(pass: PassType, mode: PassMode) -> Self {
        Self { num_components: PassInfo::for_pass(pass, mode).num_components,
               pixel_stride: 0, offset: 0, stride: 0,
               has_float: true, has_half_rgba: false }
    }
    pub fn effective_pixel_stride(&self) -> i32 {
        if self.pixel_stride != 0 { self.pixel_stride } else { self.num_components }
    }
}

/// Pad missing components: replicate scalar to RGB, alpha = 1.
pub fn pad_pixels(dest: &mut [f32], dest_info: &Destination,
                  num_pixels: usize, src_components: i32) {
    let dest_components = dest_info.num_components;
    if src_components >= dest_components { return; }
    let pixel_stride = dest_info.effective_pixel_stride() as usize;
    for i in 0..num_pixels {
        let base = (dest_info.offset + i) * pixel_stride;
        if base + dest_components as usize > dest.len() { break; }
        if dest_components >= 3 && src_components == 1 {
            dest[base + 1] = dest[base];
            dest[base + 2] = dest[base];
        }
        if dest_components >= 4 {
            dest[base + 3] = 1.0;
        }
    }
}
/// Half-rgba padding mirror (values as f32 stand-ins for half bits).
pub fn pad_pixels_half(dest: &mut [[f32; 4]], dest_components: i32,
                       src_components: i32) {
    if src_components >= dest_components { return; }
    for pixel in dest.iter_mut() {
        if dest_components >= 3 && src_components == 1 {
            pixel[1] = pixel[0];
            pixel[2] = pixel[0];
        }
        if dest_components >= 4 { pixel[3] = 1.0; }
    }
}

/// KernelFilmConvert parameter block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KernelFilmConvert {
    pub pass_offset: i32, pub pass_stride: i32,
    pub pass_use_exposure: bool, pub pass_use_filter: bool,
    pub pass_indirect: i32, pub pass_divide: i32,
    pub pass_combined: i32, pub pass_sample_count: i32,
    pub pass_adaptive_aux_buffer: i32, pub pass_motion_weight: i32,
    pub pass_shadow_catcher: i32, pub pass_shadow_catcher_sample_count: i32,
    pub pass_shadow_catcher_matte: i32, pub pass_background: i32,
    pub scale: f32, pub exposure: f32, pub scale_exposure: f32,
    pub use_approximate_shadow_catcher: bool,
    pub use_approximate_shadow_catcher_background: bool,
    pub show_active_pixels: bool,
    pub num_components: i32, pub pixel_stride: i32, pub is_denoised: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassAccessor {
    pub info: PassAccessInfo,
    pub exposure: f32,
    pub num_samples: i32,
}
impl PassAccessor {
    pub fn new(info: PassAccessInfo, exposure: f32, num_samples: i32) -> Self {
        Self { info, exposure, num_samples }
    }
    pub fn init_kernel_film_convert(&self, params: &BufferParams,
                                    dest: &Destination) -> KernelFilmConvert {
        let pass_info = PassInfo::for_pass(self.info.pass_type, self.info.mode);
        let mut k = KernelFilmConvert {
            pass_offset: self.info.offset,
            pass_stride: params.pass_stride,
            pass_use_exposure: pass_info.use_exposure,
            pass_use_filter: pass_info.use_filter,
            pass_indirect: params.indirect_offset,
            pass_divide: params.divide_offset,
            pass_combined: params.combined,
            pass_sample_count: params.sample_count,
            pass_adaptive_aux_buffer: params.adaptive_aux,
            pass_motion_weight: params.motion_weight,
            pass_shadow_catcher: params.shadow_catcher,
            pass_shadow_catcher_sample_count: params.shadow_catcher_sample_count,
            pass_shadow_catcher_matte: params.shadow_catcher_matte,
            // Background is never denoised: always the noisy pass.
            pass_background: params.background,
            ..Default::default()
        };
        if pass_info.direct_type != PassType::None {
            k.pass_offset = params.direct_offset;
        }
        // With a sample-count pass the kernel divides per pixel, except
        // when reading the sample-count pass itself.
        let divide_by_samples = self.info.pass_type == PassType::SampleCount
            || k.pass_sample_count == PASS_UNUSED;
        if pass_info.use_filter && divide_by_samples {
            k.scale = if self.num_samples != 0 {
                pass_info.scale / self.num_samples as f32
            } else { 0.0 };
        } else {
            k.scale = pass_info.scale;
            if !self.info.use_sample_count {
                k.pass_use_filter = false;
            }
        }
        k.exposure = if pass_info.use_exposure { self.exposure } else { 1.0 };
        k.scale_exposure = k.scale * k.exposure;
        k.use_approximate_shadow_catcher = self.info.use_approximate_shadow_catcher;
        k.use_approximate_shadow_catcher_background =
            self.info.use_approximate_shadow_catcher_background;
        k.show_active_pixels = self.info.show_active_pixels;
        k.num_components = dest.num_components;
        k.pixel_stride = dest.effective_pixel_stride();
        k.is_denoised = self.info.mode == PassMode::Denoised;
        k
    }

    /// Get tile pixels: dispatch to the family kernel (hook), then pad.
    pub fn get_render_tile_pixels(&self, buffer_present: bool,
                                  params: &BufferParams, dest_info: &Destination,
                                  dest: &mut [f32],
                                  run_kernel: &mut dyn FnMut(ConvertFamily)) -> bool {
        if !buffer_present { return false; }
        let (family, written) = dispatch(&self.info, dest_info.num_components);
        run_kernel(family);
        let num_pixels = (params.width.max(0) as usize)
            * (params.height.max(0) as usize);
        pad_pixels(dest, dest_info, num_pixels, written);
        true
    }

    /// Write source pixels back into the render buffer pass area.
    pub fn set_render_tile_pixels(&self, buffer: &mut [f32],
                                  params: &BufferParams,
                                  source: &[f32], source_components: i32,
                                  source_offset_pixels: usize) -> bool {
        if buffer.is_empty() { return false; }
        let pass_info = PassInfo::for_pass(self.info.pass_type, self.info.mode);
        let size = (params.width.max(0) as usize) * (params.height.max(0) as usize);
        let copy = source_components.min(pass_info.num_components).max(0) as usize;
        for i in 0..size {
            let out = (self.info.offset.max(0) as usize)
                + i * (params.pass_stride.max(0) as usize);
            let inp = (source_offset_pixels + i)
                * (source_components.max(0) as usize);
            for c in 0..copy {
                if let (Some(&v), Some(slot)) =
                    (source.get(inp + c), buffer.get_mut(out + c)) {
                    *slot = v;
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn info(pass: PassType, mode: PassMode) -> PassAccessInfo {
        PassAccessInfo { pass_type: pass, mode, ..Default::default() }
    }
    #[test]
    fn dispatch_families() {
        assert_eq!(dispatch(&info(PassType::Depth, PassMode::Noisy), 1).0,
                   ConvertFamily::Depth);
        assert_eq!(dispatch(&info(PassType::Depth, PassMode::Denoised), 1).0,
                   ConvertFamily::Float);
        assert_eq!(dispatch(&info(PassType::Combined, PassMode::Noisy), 4).0,
                   ConvertFamily::Combined);
        assert_eq!(dispatch(&info(PassType::Combined, PassMode::Noisy), 3).0,
                   ConvertFamily::Float3);
        assert_eq!(dispatch(&info(PassType::DiffuseDirect, PassMode::Noisy), 4),
                   (ConvertFamily::LightPath, 4));
        assert_eq!(dispatch(&info(PassType::GuidingProbability, PassMode::Noisy), 4),
                   (ConvertFamily::Rgbe, 3));
        assert_eq!(dispatch(&info(PassType::Motion, PassMode::Noisy), 4).0,
                   ConvertFamily::Motion);
    }
    #[test]
    fn padding_and_convert_params() {
        let mut dest = vec![0.5f32, 0.0, 0.0, 0.0];
        let dest_info = Destination { num_components: 4, pixel_stride: 0,
            offset: 0, stride: 0, has_float: true, has_half_rgba: false };
        pad_pixels(&mut dest, &dest_info, 1, 1);
        assert_eq!(dest, [0.5, 0.5, 0.5, 1.0]);
        let accessor = PassAccessor::new(info(PassType::Combined, PassMode::Noisy),
                                         2.0, 4);
        let params = BufferParams { width: 1, height: 1, pass_stride: 8,
                                    sample_count: PASS_UNUSED,
                                    ..Default::default() };
        let k = accessor.init_kernel_film_convert(&params, &dest_info);
        assert_eq!(k.scale, 0.25); // divided by samples here
        assert_eq!(k.scale_exposure, 0.5);
        let params = BufferParams { sample_count: 7, ..params };
        let k = accessor.init_kernel_film_convert(&params, &dest_info);
        assert_eq!(k.scale, 1.0); // kernel divides per pixel instead
    }
    #[test]
    fn set_pixels_round_trip() {
        let mut buffer = vec![0.0f32; 16];
        let params = BufferParams { width: 2, height: 1, pass_stride: 8,
                                    ..Default::default() };
        let mut inf = info(PassType::Combined, PassMode::Noisy);
        inf.offset = 0;
        let accessor = PassAccessor::new(inf, 1.0, 1);
        assert!(accessor.set_render_tile_pixels(
            &mut buffer, &params, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0], 4, 0));
        assert_eq!(buffer[0], 1.0);
        assert_eq!(buffer[8], 5.0);
    }
}
