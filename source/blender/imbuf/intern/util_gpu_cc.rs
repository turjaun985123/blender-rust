//! GPU texture creation from image buffers: format selection,
//! grayscale handling, upload conversion (premultiply / straighten),
//! size limiting, partial updates and mipmap chunk tracking. The GPU
//! texture itself is a plain record holding the uploaded samples.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/util_gpu.cc";
pub const ORIGINAL_LINES: u32 = 884;
pub const STATUS: &str =
    "written-partial: GPU texture object modelled as sample record; colour-management conversion reduced to premultiply/straighten";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat {
    Sfloat16, Sfloat32, Sfloat16x4, Sfloat32x4,
    Unorm8, Unorm8x4, Srgb8x4,
    SrgbDxt1, SnormDxt1, SrgbDxt3, SnormDxt3, SrgbDxt5, SnormDxt5,
}
impl TextureFormat {
    pub fn component_len(&self) -> usize {
        match self {
            TextureFormat::Sfloat16 | TextureFormat::Sfloat32
            | TextureFormat::Unorm8 => 1,
            _ => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode { Bw, Rgb, Rgba }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorspaceKind { Data, SceneLinear, SceneLinearSrgb, Other }

pub const OPENEXR_HALF: u32 = 1 << 0;
pub const DDS_COMPRESSED_DXT1: u32 = 1 << 0;
pub const DDS_COMPRESSED_DXT3: u32 = 1 << 1;
pub const DDS_COMPRESSED_DXT5: u32 = 1 << 2;
pub const IMB_FTYPE_DDS: i32 = 13;
pub const GPU_TEXTURE_MIPMAP_UPDATE_CHUNK_SIZE: i32 = 128;

pub mod gpu_texture_create_flags {
    pub const HIGH_BIT_DEPTH: u8 = 1 << 0;
    pub const PREMULTIPLIED: u8 = 1 << 1;
    pub const LIMIT_SIZE: u8 = 1 << 2;
    pub const ENABLE_MIPMAPS: u8 = 1 << 3;
}

#[derive(Clone, Debug, Default)]
pub struct GpuTexture {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub layers: i32,
    pub format: Option<TextureFormat>,
    pub swizzle: String,
    pub mipmaps: bool,
    pub mipmap_levels: i32,
    /// Uploaded samples (float path) or bytes widened to f32.
    pub data: Vec<f32>,
    pub is_float_data: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub color_mode: ColorMode,
    pub ftype: i32,
    pub foptions_flag: u32,
    pub byte_data: Option<Vec<u8>>,
    pub byte_colorspace: ColorspaceKind,
    pub float_data: Option<Vec<f32>>,
    pub float_colorspace: ColorspaceKind,
    pub alpha_packed: bool,
    pub gpu_texture: Option<GpuTexture>,
    pub gpu_load_failed: bool,
    pub partial_update_changeset_id: i64,
}
impl Default for ColorMode {
    fn default() -> Self { ColorMode::Rgba }
}
impl Default for ColorspaceKind {
    fn default() -> Self { ColorspaceKind::Other }
}

fn is_grayscale_compatible(ibuf: &ImBuf) -> bool {
    if ibuf.color_mode != ColorMode::Bw { return false; }
    if ibuf.byte_data.is_some() && ibuf.float_data.is_none() {
        return matches!(ibuf.byte_colorspace,
                        ColorspaceKind::SceneLinearSrgb | ColorspaceKind::SceneLinear);
    }
    matches!(ibuf.float_colorspace,
             ColorspaceKind::Data | ColorspaceKind::SceneLinearSrgb
             | ColorspaceKind::SceneLinear)
}

pub fn imb_gpu_get_format(ibuf: &ImBuf, high_bitdepth: bool,
                          use_grayscale: bool) -> TextureFormat {
    let is_grayscale = use_grayscale && is_grayscale_compatible(ibuf);
    if ibuf.float_data.is_some() {
        let use_high = ibuf.foptions_flag & OPENEXR_HALF == 0 && high_bitdepth;
        match (is_grayscale, use_high) {
            (true, true) => TextureFormat::Sfloat32,
            (true, false) => TextureFormat::Sfloat16,
            (false, true) => TextureFormat::Sfloat32x4,
            (false, false) => TextureFormat::Sfloat16x4,
        }
    } else {
        match ibuf.byte_colorspace {
            ColorspaceKind::Data | ColorspaceKind::SceneLinear => {
                if is_grayscale { TextureFormat::Unorm8 } else { TextureFormat::Unorm8x4 }
            }
            ColorspaceKind::SceneLinearSrgb => {
                if is_grayscale { TextureFormat::Sfloat16 } else { TextureFormat::Srgb8x4 }
            }
            ColorspaceKind::Other => {
                if is_grayscale { TextureFormat::Sfloat16 } else { TextureFormat::Sfloat16x4 }
            }
        }
    }
}

pub fn imb_gpu_get_swizzle(ibuf: &ImBuf) -> &'static str {
    if is_grayscale_compatible(ibuf) { "rrra" } else { "rgba" }
}

pub fn imb_gpu_get_compressed_format(ibuf: &ImBuf) -> Option<TextureFormat> {
    if ibuf.ftype != IMB_FTYPE_DDS { return None; }
    let use_srgb = !matches!(ibuf.byte_colorspace,
                             ColorspaceKind::Data | ColorspaceKind::SceneLinear);
    if ibuf.foptions_flag & DDS_COMPRESSED_DXT1 != 0 {
        Some(if use_srgb { TextureFormat::SrgbDxt1 } else { TextureFormat::SnormDxt1 })
    } else if ibuf.foptions_flag & DDS_COMPRESSED_DXT3 != 0 {
        Some(if use_srgb { TextureFormat::SrgbDxt3 } else { TextureFormat::SnormDxt3 })
    } else if ibuf.foptions_flag & DDS_COMPRESSED_DXT5 != 0 {
        Some(if use_srgb { TextureFormat::SrgbDxt5 } else { TextureFormat::SnormDxt5 })
    } else {
        None
    }
}

pub fn imb_gpu_extract_first_channel<T: Copy>(src: &[T], channels: usize,
                                              stride: usize, w: usize,
                                              h: usize) -> Vec<T> {
    let mut gray = Vec::with_capacity(w * h);
    for row in 0..h {
        for col in 0..w {
            gray.push(src[(row * stride + col) * channels]);
        }
    }
    gray
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuTextureConversion { None, Byte, Float }

fn alpha_affects_rgb(ibuf: &ImBuf) -> bool { !ibuf.alpha_packed }

pub fn imb_gpu_texture_conversion(ibuf: &ImBuf, is_grayscale: bool,
                                  store_premultiplied: bool) -> GpuTextureConversion {
    if ibuf.float_data.is_some() {
        return if ibuf.channels != 4 || !store_premultiplied {
            GpuTextureConversion::Float
        } else {
            GpuTextureConversion::None
        };
    }
    match ibuf.byte_colorspace {
        ColorspaceKind::Data => GpuTextureConversion::None,
        ColorspaceKind::SceneLinear => {
            let premultiply = !is_grayscale && store_premultiplied
                && alpha_affects_rgb(ibuf);
            if premultiply { GpuTextureConversion::Byte } else { GpuTextureConversion::None }
        }
        ColorspaceKind::SceneLinearSrgb => {
            if is_grayscale { return GpuTextureConversion::Float; }
            let premultiply = store_premultiplied && alpha_affects_rgb(ibuf);
            if premultiply { GpuTextureConversion::Byte } else { GpuTextureConversion::None }
        }
        ColorspaceKind::Other => GpuTextureConversion::Float,
    }
}

#[derive(Clone, Debug, Default)]
pub struct GpuTextureUpload {
    pub data: Vec<f32>,
    pub is_float: bool,
    pub stride: i32,
    pub size: [i32; 2],
    pub channels: usize,
}

/// Prepare upload samples for a sub-rectangle, optionally box-scaled
/// and/or reduced to grayscale. Premultiplied storage is ensured when
/// requested (and alpha is not packed), straight otherwise.
pub fn get_gpu_texture_data(ibuf: &ImBuf, src_offset: [i32; 2], src_size: [i32; 2],
                            scaled_size: Option<[i32; 2]>,
                            premultiplied_alpha: bool,
                            is_grayscale: bool) -> GpuTextureUpload {
    let conversion = imb_gpu_texture_conversion(ibuf, is_grayscale, premultiplied_alpha);
    let is_float = conversion == GpuTextureConversion::Float
        || (conversion == GpuTextureConversion::None && ibuf.float_data.is_some());
    let ch = if is_float && conversion == GpuTextureConversion::None {
        ibuf.channels.max(1) as usize
    } else { 4 };
    let mut data = Vec::with_capacity(
        (src_size[0] * src_size[1]) as usize * ch);
    for y in 0..src_size[1] {
        for x in 0..src_size[0] {
            let sx = src_offset[0] + x;
            let sy = src_offset[1] + y;
            let idx = (sy * ibuf.x + sx) as usize;
            let mut px = [0.0f32, 0.0, 0.0, 1.0];
            if ibuf.float_data.is_some() && (is_float || conversion != GpuTextureConversion::Byte) {
                let src = ibuf.float_data.as_ref().unwrap();
                let sch = ibuf.channels.max(1) as usize;
                for c in 0..sch.min(4) { px[c] = src[idx * sch + c]; }
                if sch == 1 { px[1] = px[0]; px[2] = px[0]; }
                // Float buffers are premultiplied by convention.
                if !premultiplied_alpha && px[3] > 0.0 && alpha_affects_rgb(ibuf) {
                    for c in 0..3 { px[c] /= px[3]; }
                }
            } else if let Some(src) = &ibuf.byte_data {
                for c in 0..4 { px[c] = src[idx * 4 + c] as f32 / 255.0; }
                // Byte buffers are straight alpha.
                if premultiplied_alpha && alpha_affects_rgb(ibuf) {
                    for c in 0..3 { px[c] *= px[3]; }
                }
            }
            data.extend_from_slice(&px[..ch]);
        }
    }
    let mut size = src_size;
    if let Some(scaled) = scaled_size {
        data = box_scale(&data, size, ch, scaled);
        size = scaled;
    }
    let mut channels = ch;
    if is_grayscale {
        data = imb_gpu_extract_first_channel(
            &data, ch, size[0] as usize, size[0] as usize, size[1] as usize);
        channels = 1;
    }
    GpuTextureUpload { data, is_float, stride: size[0], size, channels }
}

fn box_scale(src: &[f32], src_size: [i32; 2], channels: usize,
             dst_size: [i32; 2]) -> Vec<f32> {
    let (sw, sh) = (src_size[0] as usize, src_size[1] as usize);
    let (dw, dh) = (dst_size[0] as usize, dst_size[1] as usize);
    let mut dst = vec![0.0; dw * dh * channels];
    for y in 0..dh {
        let y0 = y * sh / dh;
        let y1 = ((y + 1) * sh / dh).max(y0 + 1).min(sh);
        for x in 0..dw {
            let x0 = x * sw / dw;
            let x1 = ((x + 1) * sw / dw).max(x0 + 1).min(sw);
            let count = ((y1 - y0) * (x1 - x0)) as f32;
            for c in 0..channels {
                let mut acc = 0.0;
                for sy in y0..y1 {
                    for sx in x0..x1 {
                        acc += src[(sy * sw + sx) * channels + c];
                    }
                }
                dst[(y * dw + x) * channels + c] = acc / count;
            }
        }
    }
    dst
}

fn default_init(tex: &mut GpuTexture, ibuf: &ImBuf) {
    tex.swizzle = imb_gpu_get_swizzle(ibuf).to_string();
}
fn default_init_mipmap(tex: &mut GpuTexture) {
    tex.mipmaps = true;
    let mut levels = 1;
    let mut size = tex.width.max(tex.height);
    while size > 1 { size /= 2; levels += 1; }
    tex.mipmap_levels = levels;
}

/// Create an empty texture of the given size (content undefined until
/// `imb_update_gpu_texture_sub`).
pub fn imb_touch_gpu_texture(name: &str, ibuf: &ImBuf, w: i32, h: i32,
                             layers: i32, use_high_bitdepth: bool,
                             use_grayscale: bool) -> GpuTexture {
    let mut tex = GpuTexture {
        name: name.to_string(), width: w, height: h, layers,
        format: Some(imb_gpu_get_format(ibuf, use_high_bitdepth, use_grayscale)),
        swizzle: String::new(), mipmaps: false, mipmap_levels: 1,
        data: Vec::new(), is_float_data: ibuf.float_data.is_some(),
    };
    default_init(&mut tex, ibuf);
    tex
}

pub fn imb_update_gpu_texture_sub(tex: &mut GpuTexture, ibuf: &ImBuf,
                                  x: i32, y: i32, _z: i32, w: i32, h: i32,
                                  use_grayscale: bool, use_premult: bool) {
    let is_grayscale = use_grayscale && is_grayscale_compatible(ibuf);
    let scaled = if tex.width != ibuf.x || tex.height != ibuf.y {
        Some([tex.width, tex.height])
    } else { None };
    let upload = get_gpu_texture_data(ibuf, [x, y], [w, h], scaled,
                                      use_premult, is_grayscale);
    tex.data = upload.data;
    tex.is_float_data = upload.is_float;
}

pub fn imb_create_gpu_texture(name: &str, ibuf: &ImBuf, flags: u8,
                              glreslimit: i32) -> Option<GpuTexture> {
    use gpu_texture_create_flags as f;
    let use_mipmap = flags & f::ENABLE_MIPMAPS != 0;
    let premultiplied = flags & f::PREMULTIPLIED != 0;
    let high_bitdepth = flags & f::HIGH_BIT_DEPTH != 0;
    let mut size = [ibuf.x, ibuf.y];
    if flags & f::LIMIT_SIZE != 0 && glreslimit > 0 {
        let long = size[0].max(size[1]);
        if long > glreslimit {
            let scale = glreslimit as f32 / long as f32;
            size = [((size[0] as f32 * scale) as i32).max(1),
                    ((size[1] as f32 * scale) as i32).max(1)];
        }
    }
    let is_grayscale = is_grayscale_compatible(ibuf);
    let format = imb_gpu_get_compressed_format(ibuf)
        .unwrap_or_else(|| imb_gpu_get_format(ibuf, high_bitdepth, true));
    let scaled = if size != [ibuf.x, ibuf.y] { Some(size) } else { None };
    let upload = get_gpu_texture_data(ibuf, [0, 0], [ibuf.x, ibuf.y], scaled,
                                      premultiplied, is_grayscale);
    let mut tex = GpuTexture {
        name: name.to_string(), width: size[0], height: size[1], layers: 1,
        format: Some(format), swizzle: String::new(), mipmaps: false,
        mipmap_levels: 1, data: upload.data, is_float_data: upload.is_float,
    };
    default_init(&mut tex, ibuf);
    if use_mipmap { default_init_mipmap(&mut tex); }
    Some(tex)
}

// ---- partial updates ------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl RectI {
    pub fn is_empty(&self) -> bool { self.xmin >= self.xmax || self.ymin >= self.ymax }
    pub fn intersect(&self, other: &RectI) -> Option<RectI> {
        let r = RectI { xmin: self.xmin.max(other.xmin),
                        xmax: self.xmax.min(other.xmax),
                        ymin: self.ymin.max(other.ymin),
                        ymax: self.ymax.min(other.ymax) };
        if r.is_empty() { None } else { Some(r) }
    }
}

pub fn imb_gpu_mipmap_modified_chunks_size(tex: &GpuTexture) -> [i32; 2] {
    let chunk = GPU_TEXTURE_MIPMAP_UPDATE_CHUNK_SIZE;
    [(tex.width + chunk - 1) / chunk, (tex.height + chunk - 1) / chunk]
}

pub fn imb_gpu_mipmap_modified_chunks_mark(modified: &mut [bool], size: [i32; 2],
                                           bounds: &RectI) {
    let chunk = GPU_TEXTURE_MIPMAP_UPDATE_CHUNK_SIZE;
    if bounds.is_empty() { return; }
    let tx_begin = bounds.xmin.max(0) / chunk;
    let ty_begin = bounds.ymin.max(0) / chunk;
    let tx_end = ((bounds.xmax - 1) / chunk).min(size[0] - 1);
    let ty_end = ((bounds.ymax - 1) / chunk).min(size[1] - 1);
    for ty in ty_begin..=ty_end {
        for tx in tx_begin..=tx_end {
            modified[(ty * size[0] + tx) as usize] = true;
        }
    }
}

pub fn imb_gpu_texture_update_offset_size(offset: &mut [i32; 2], size: [i32; 2],
                                          limit: [i32; 2], full: [i32; 2]) -> [i32; 2] {
    let xratio = limit[0] as f32 / full[0] as f32;
    let yratio = limit[1] as f32 / full[1] as f32;
    offset[0] = (offset[0] as f32 * xratio) as i32;
    offset[1] = (offset[1] as f32 * yratio) as i32;
    let mut scaled = [(xratio * size[0] as f32).ceil() as i32,
                      (yratio * size[1] as f32).ceil() as i32];
    if offset[0] + scaled[0] > limit[0] { scaled[0] -= 1; }
    if offset[1] + scaled[1] > limit[1] { scaled[1] -= 1; }
    scaled
}

#[derive(Clone, Debug, Default)]
pub struct PartialChanges {
    pub regions: Vec<RectI>,
    pub modified_chunks: Vec<bool>,
}

/// Apply changed regions to the texture; returns the mipmap chunks
/// that need regeneration.
pub fn imb_gpu_texture_apply_partial_update(
    tex: &mut GpuTexture, ibuf: &ImBuf, store_premultiplied: bool,
    changes: &PartialChanges, layer: i32, tile_offset: [i32; 2],
    tile_size: [i32; 2]) -> Vec<bool> {
    let compute_chunks = tex.width != ibuf.x || tex.height != ibuf.y
        || (layer >= 0 && (tile_offset != [0, 0] || tile_size != [ibuf.x, ibuf.y]));
    let chunks_size = imb_gpu_mipmap_modified_chunks_size(tex);
    let mut modified = vec![false; (chunks_size[0] * chunks_size[1]) as usize];
    let buffer_rect = RectI { xmin: 0, xmax: ibuf.x, ymin: 0, ymax: ibuf.y };
    let limit = if layer >= 0 { tile_size } else { [tex.width, tex.height] };
    let scaled_tex = ibuf.x != limit[0] || ibuf.y != limit[1];
    for region in &changes.regions {
        let Some(clipped) = buffer_rect.intersect(region) else { continue };
        let (mut x, mut y) = (clipped.xmin, clipped.ymin);
        let (mut w, mut h) = (clipped.xmax - clipped.xmin,
                              clipped.ymax - clipped.ymin);
        if scaled_tex {
            let padding = 4;
            let xmax = (x + w + padding).min(ibuf.x);
            let ymax = (y + h + padding).min(ibuf.y);
            x = (x - padding).max(0);
            y = (y - padding).max(0);
            w = xmax - x;
            h = ymax - y;
        }
        let use_grayscale = tex.format.map(|f| f.component_len() == 1)
            .unwrap_or(false);
        let mut offset = [x, y];
        let scaled_size = if scaled_tex {
            Some(imb_gpu_texture_update_offset_size(
                &mut offset, [w, h], limit, [ibuf.x, ibuf.y]))
        } else { None };
        if layer >= 0 {
            offset[0] += tile_offset[0];
            offset[1] += tile_offset[1];
        }
        let upload = get_gpu_texture_data(ibuf, [x, y], [w, h], scaled_size,
                                          store_premultiplied, use_grayscale);
        if !upload.data.is_empty() {
            tex.data = upload.data;
            let bounds = RectI { xmin: offset[0],
                                 xmax: offset[0] + upload.size[0],
                                 ymin: offset[1],
                                 ymax: offset[1] + upload.size[1] };
            if compute_chunks {
                imb_gpu_mipmap_modified_chunks_mark(&mut modified, chunks_size, &bounds);
            }
        }
    }
    if compute_chunks { modified } else { changes.modified_chunks.clone() }
}

// ---- acquire / free / assign ----------------------------------------------

pub fn imb_acquire_gpu_texture<'a>(name: &str, ibuf: &'a mut ImBuf, flags: u8,
                                   try_only: bool, glreslimit: i32)
                                   -> Option<&'a GpuTexture> {
    if ibuf.gpu_texture.is_none() {
        if try_only || ibuf.gpu_load_failed { return None; }
        ibuf.gpu_texture = imb_create_gpu_texture(name, ibuf, flags, glreslimit);
        if ibuf.gpu_texture.is_none() {
            ibuf.gpu_load_failed = true;
            return None;
        }
    }
    ibuf.gpu_texture.as_ref()
}

pub fn imb_gpu_get_texture_format(ibuf: &ImBuf, high_bitdepth: bool,
                                  use_grayscale: bool) -> TextureFormat {
    imb_gpu_get_format(ibuf, high_bitdepth, use_grayscale)
}

pub fn imb_free_gpu_textures(ibuf: &mut ImBuf) {
    ibuf.gpu_texture = None;
    ibuf.gpu_load_failed = false;
    ibuf.partial_update_changeset_id = -1;
}

pub fn imb_assign_gpu_texture(ibuf: &mut ImBuf, texture: Option<GpuTexture>,
                              next_changeset_id: i64) {
    ibuf.partial_update_changeset_id =
        if texture.is_some() { next_changeset_id } else { -1 };
    ibuf.gpu_texture = texture;
}

/// Clamp float samples to the half-float range so they can be stored
/// in half-float GPU textures.
pub fn imb_gpu_clamp_half_float(ibuf: &mut ImBuf) {
    const HALF_MIN: f32 = -65504.0;
    const HALF_MAX: f32 = 65504.0;
    if let Some(data) = &mut ibuf.float_data {
        for v in data.iter_mut() { *v = v.clamp(HALF_MIN, HALF_MAX); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn byte_img() -> ImBuf {
        ImBuf { x: 2, y: 2, channels: 4, byte_data: Some(vec![255; 16]),
                byte_colorspace: ColorspaceKind::SceneLinearSrgb,
                ..Default::default() }
    }
    #[test]
    fn format_selection() {
        let img = byte_img();
        assert_eq!(imb_gpu_get_texture_format(&img, false, false),
                   TextureFormat::Srgb8x4);
        assert_eq!(imb_gpu_get_swizzle(&img), "rgba");
    }
    #[test]
    fn clamp_and_chunks() {
        let mut img = ImBuf { x: 1, y: 1, channels: 4,
                              float_data: Some(vec![1.0e9, -1.0e9, 0.5, 1.0]),
                              ..Default::default() };
        imb_gpu_clamp_half_float(&mut img);
        assert_eq!(img.float_data.as_ref().unwrap()[0], 65504.0);
        let tex = GpuTexture { width: 300, height: 130, ..Default::default() };
        assert_eq!(imb_gpu_mipmap_modified_chunks_size(&tex), [3, 2]);
    }
    #[test]
    fn create_and_acquire() {
        let mut img = byte_img();
        let tex = imb_acquire_gpu_texture("t", &mut img, 0, false, 0).unwrap();
        assert_eq!(tex.width, 2);
        imb_free_gpu_textures(&mut img);
        assert!(imb_acquire_gpu_texture("t", &mut img, 0, true, 0).is_none());
    }
}
