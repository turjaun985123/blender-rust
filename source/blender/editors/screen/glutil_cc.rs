//! Rust port of `source/blender/editors/screen/glutil.cc`.
//! Pixel-bitmap drawing plan (texture format/mipmap/quad decisions),
//! ImBuf draw dispatch, and border-corner line geometry. GPU calls are
//! represented as the computed plan a backend would execute.

pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/glutil.cc";
pub const ORIGINAL_LINES: u32 = 228;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    Invalid,
    Unorm8_8_8_8,
    SFloat16,
    SFloat16_16_16,
    SFloat16_16_16_16,
}

impl TextureFormat {
    pub fn is_float(self) -> bool {
        matches!(self, Self::SFloat16 | Self::SFloat16_16_16 | Self::SFloat16_16_16_16)
    }
    /// Data format used when uploading pixels.
    pub fn data_format(self) -> &'static str {
        if self.is_float() {
            "GPU_DATA_FLOAT"
        } else {
            "GPU_DATA_UBYTE"
        }
    }
}

/// Vertex attributes registered by `init_vertex_attributes`, in order.
pub const VERTEX_ATTRIBUTES: [(&str, &str); 2] =
    [("pos", "SFLOAT_32_32"), ("texCoord", "SFLOAT_32_32")];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadVertex {
    pub pos: [f32; 2],
    pub texco: [f32; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct BitmapDrawPlan {
    pub draw_width: f32,
    pub draw_height: f32,
    pub use_mipmap: bool,
    pub mip_len: i32,
    pub usage_shader_write: bool,
    pub format: TextureFormat,
    pub color: [f32; 4],
    pub set_color_uniform: bool,
    pub vertices: [QuadVertex; 4], // triangle fan
}

/// `PixelBitmapDrawer`: optional builtin shader; colour uniform is set
/// only when a shader exists and exposes `color` (GLSL OCIO path has
/// no shader and needs none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelBitmapDrawer {
    pub has_shader: bool,
    pub shader_has_color_uniform: bool,
}

impl PixelBitmapDrawer {
    pub fn new() -> Self {
        Self { has_shader: false, shader_has_color_uniform: false }
    }
    pub fn with_builtin_shader(shader_has_color_uniform: bool) -> Self {
        Self { has_shader: true, shader_has_color_uniform }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_plan(
        &self,
        x: f32,
        y: f32,
        img_w: i32,
        img_h: i32,
        format: TextureFormat,
        use_filter: bool,
        scale_x: f32,
        scale_y: f32,
        color: Option<[f32; 4]>,
    ) -> BitmapDrawPlan {
        let draw_width = img_w as f32 * scale_x;
        let draw_height = img_h as f32 * scale_y;
        // Downscaling past 2x gets mipmaps + trilinear filtering.
        let use_mipmap = use_filter && (scale_x < 0.5 || scale_y < 0.5);
        BitmapDrawPlan {
            draw_width,
            draw_height,
            use_mipmap,
            mip_len: if use_mipmap { 9999 } else { 1 },
            usage_shader_write: use_mipmap,
            format,
            color: color.unwrap_or([1.0, 1.0, 1.0, 1.0]),
            set_color_uniform: self.has_shader && self.shader_has_color_uniform,
            vertices: [
                QuadVertex { pos: [x, y], texco: [0.0, 0.0] },
                QuadVertex { pos: [x + draw_width, y], texco: [1.0, 0.0] },
                QuadVertex { pos: [x + draw_width, y + draw_height], texco: [1.0, 1.0] },
                QuadVertex { pos: [x, y + draw_height], texco: [0.0, 1.0] },
            ],
        }
    }
}

impl Default for PixelBitmapDrawer {
    fn default() -> Self {
        Self::new()
    }
}

/// Stand-in `ImBuf` header for the draw dispatch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImBufInfo {
    pub width: i32,
    pub height: i32,
    pub channels: i32,
    pub has_byte_data: bool,
    pub has_float_data: bool,
    pub dither: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImBufDrawPlan {
    pub format: TextureFormat,
    pub predivide: bool,
    pub use_float_colorspace: bool,
    pub plan: BitmapDrawPlan,
}

/// `ED_draw_imbuf`: early-out with no pixels, pick format from float
/// channel count (1/3/4) or byte RGBA, predivide only for float data.
/// `glsl_setup_ok` stands in for the OCIO GLSL setup result.
pub fn draw_imbuf_plan(
    ibuf: &ImBufInfo,
    x: f32,
    y: f32,
    use_filter: bool,
    zoom_x: f32,
    zoom_y: f32,
    glsl_setup_ok: bool,
) -> Option<ImBufDrawPlan> {
    if !ibuf.has_byte_data && !ibuf.has_float_data {
        return None;
    }
    if !glsl_setup_ok {
        return None;
    }
    let format = if ibuf.has_float_data {
        match ibuf.channels {
            1 => TextureFormat::SFloat16,
            3 => TextureFormat::SFloat16_16_16,
            4 => TextureFormat::SFloat16_16_16_16,
            _ => TextureFormat::Invalid,
        }
    } else {
        TextureFormat::Unorm8_8_8_8
    };
    if format == TextureFormat::Invalid {
        return None;
    }
    let drawer = PixelBitmapDrawer::new();
    Some(ImBufDrawPlan {
        format,
        predivide: ibuf.has_float_data,
        use_float_colorspace: ibuf.has_float_data,
        plan: drawer.draw_plan(x, y, ibuf.width, ibuf.height, format, use_filter, zoom_x, zoom_y, None),
    })
}

/// `immDrawBorderCorners`: four 3-vertex line strips. Corner arm
/// length is `4 * ui_scale / zoom`, clamped to the border size.
pub fn border_corners(
    border: [i32; 4], // xmin, xmax, ymin, ymax
    zoom_x: f32,
    zoom_y: f32,
    ui_scale: f32,
) -> [[[f32; 2]; 3]; 4] {
    let (xmin, xmax, ymin, ymax) =
        (border[0] as f32, border[1] as f32, border[2] as f32, border[3] as f32);
    let dx = (4.0 * ui_scale / zoom_x).min(xmax - xmin);
    let dy = (4.0 * ui_scale / zoom_y).min(ymax - ymin);
    [
        [[xmin, ymin + dy], [xmin, ymin], [xmin + dx, ymin]],       // left bottom
        [[xmin, ymax - dy], [xmin, ymax], [xmin + dx, ymax]],       // left top
        [[xmax - dx, ymin], [xmax, ymin], [xmax, ymin + dy]],       // right bottom
        [[xmax - dx, ymax], [xmax, ymax], [xmax, ymax - dy]],       // right top
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mipmap_rule() {
        let d = PixelBitmapDrawer::with_builtin_shader(true);
        let p = d.draw_plan(0.0, 0.0, 100, 50, TextureFormat::Unorm8_8_8_8, true, 0.4, 1.0, None);
        assert!(p.use_mipmap && p.mip_len == 9999 && p.usage_shader_write);
        assert_eq!(p.color, [1.0; 4]);
        assert!(p.set_color_uniform);
        let q = d.draw_plan(0.0, 0.0, 100, 50, TextureFormat::Unorm8_8_8_8, true, 0.5, 1.0, None);
        assert!(!q.use_mipmap && q.mip_len == 1);
        let no_filter =
            d.draw_plan(0.0, 0.0, 100, 50, TextureFormat::Unorm8_8_8_8, false, 0.1, 0.1, None);
        assert!(!no_filter.use_mipmap);
    }

    #[test]
    fn imbuf_dispatch() {
        let float3 = ImBufInfo {
            width: 8,
            height: 8,
            channels: 3,
            has_byte_data: false,
            has_float_data: true,
            dither: 0.0,
        };
        let p = draw_imbuf_plan(&float3, 0.0, 0.0, true, 1.0, 1.0, true).unwrap();
        assert_eq!(p.format, TextureFormat::SFloat16_16_16);
        assert!(p.predivide);
        let empty = ImBufInfo { has_float_data: false, ..float3 };
        assert!(draw_imbuf_plan(&empty, 0.0, 0.0, true, 1.0, 1.0, true).is_none());
        let bad = ImBufInfo { channels: 2, ..float3 };
        assert!(draw_imbuf_plan(&bad, 0.0, 0.0, true, 1.0, 1.0, true).is_none());
    }

    #[test]
    fn corners_clamp() {
        let c = border_corners([0, 3, 0, 100], 1.0, 1.0, 1.0);
        assert_eq!(c[0][2], [3.0, 0.0]); // dx clamped to width
        assert_eq!(c[0][0], [0.0, 4.0]);
    }
}
