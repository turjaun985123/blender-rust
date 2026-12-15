//! Rust port of upstream Blender file `source/blender/gpu/GPU_shader_shared.hh`.
//! Upstream commit: 7d892b4e. Host/shader shared structs with explicit layout sizes and flag enums.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_shader_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 281;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Layout note: fields keep upstream order and padding so byte sizes
// match the shader-side blocks. `bool32` is a 32-bit boolean.

pub type Bool32 = i32;
pub const MAX_SOCKET_PARAMETERS: usize = 4;
pub const MAX_SOCKET_INSTANCE: usize = 32;
pub const MIPMAP_UPDATE_TILE_SIZE: i32 = 8;
pub const MIPMAP_UPDATE_CHUNK_SIZE: i32 = 256;
pub const MAX_CALLS: usize = 16;
pub const SEQ_STRIP_DRAW_DATA_LEN: usize = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyframeShapes(pub u32);
impl KeyframeShapes {
    pub const DIAMOND: Self = Self(1 << 0);
    pub const CIRCLE: Self = Self(1 << 1);
    pub const CLIPPED_VERTICAL: Self = Self(1 << 2);
    pub const CLIPPED_HORIZONTAL: Self = Self(1 << 3);
    pub const INNER_DOT: Self = Self(1 << 4);
    pub const ARROW_END_MAX: Self = Self(1 << 8);
    pub const ARROW_END_MIN: Self = Self(1 << 9);
    pub const ARROW_END_MIXED: Self = Self(1 << 10);
    pub const SQUARE: Self = Self(Self::CLIPPED_VERTICAL.0
                                  | Self::CLIPPED_HORIZONTAL.0);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl std::ops::BitOr for KeyframeShapes {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct NodeSocketShaderParameters {
    pub rect: [f32; 4],
    pub color_inner: [f32; 4],
    pub color_outline: [f32; 4],
    pub outline_thickness: f32,
    pub outline_offset: f32,
    pub shape: f32,
    pub aspect: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct NodeLinkData {
    pub start_color: [f32; 4],
    pub end_color: [f32; 4],
    pub bezier_p0: [f32; 2],
    pub bezier_p1: [f32; 2],
    pub bezier_p2: [f32; 2],
    pub bezier_p3: [f32; 2],
    pub color_ids: u32,
    pub dash_length: f32,
    pub dash_factor: f32,
    pub dash_alpha: f32,
    pub dim_factor: f32,
    pub thickness: f32,
    pub aspect: f32,
    pub do_arrow: Bool32,
    pub do_muted: Bool32,
    pub has_back_link: Bool32,
    pub pad0: f32,
    pub pad1: f32,
}
impl NodeLinkData {
    /// Point on the cubic Bezier at `t` in [0, 1].
    pub fn bezier_point(&self, t: f32) -> [f32; 2] {
        let u = 1.0 - t;
        let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        let pts = [self.bezier_p0, self.bezier_p1, self.bezier_p2, self.bezier_p3];
        [
            (0..4).map(|i| w[i] * pts[i][0]).sum(),
            (0..4).map(|i| w[i] * pts[i][1]).sum(),
        ]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct MipmapChunkCoord { pub coord: [i32; 2] }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct NodeLinkUniformData {
    pub colors: [[f32; 4]; 6],
    pub aspect: f32,
    pub arrow_size: f32,
    pub pad: [f32; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct GPencilStrokeData {
    pub viewport: [f32; 2],
    pub pixsize: f32,
    pub objscale: f32,
    pub caps_start: i32,
    pub caps_end: i32,
    pub fill_stroke: Bool32,
    pub pad: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ClipPlanes {
    pub clip_model_matrix: [[f32; 4]; 4],
    pub world: [[f32; 4]; 6],
}
impl ClipPlanes {
    /// Signed distance of a world point to plane `index`.
    pub fn distance(&self, index: usize, point: [f32; 3]) -> f32 {
        let p = self.world[index];
        p[0] * point[0] + p[1] * point[1] + p[2] * point[2] + p[3]
    }
    pub fn point_clipped(&self, point: [f32; 3]) -> bool {
        (0..6).any(|i| self.world[i] != [0.0; 4] && self.distance(i, point) < 0.0)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct SimpleLightingData {
    pub l_color: [f32; 4],
    pub light: [f32; 3],
    pub pad: f32,
}
impl SimpleLightingData {
    /// Clamped diffuse term for a surface normal.
    pub fn diffuse(&self, normal: [f32; 3]) -> [f32; 4] {
        let len = (self.light[0].powi(2) + self.light[1].powi(2)
                   + self.light[2].powi(2)).sqrt();
        if len == 0.0 { return [0.0; 4]; }
        let dot = (normal[0] * self.light[0] + normal[1] * self.light[1]
                   + normal[2] * self.light[2]) / len;
        let f = dot.clamp(0.0, 1.0);
        [self.l_color[0] * f, self.l_color[1] * f,
         self.l_color[2] * f, self.l_color[3]]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct MultiIconCallData {
    pub calls_data: [[f32; 4]; MAX_CALLS * 3],
}
impl Default for MultiIconCallData {
    fn default() -> Self { Self { calls_data: [[0.0; 4]; MAX_CALLS * 3] } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeqFlags(pub u32);
impl SeqFlags {
    pub const BACKGROUND: Self = Self(1 << 0);
    pub const SINGLE_IMAGE: Self = Self(1 << 1);
    pub const COLOR_BAND: Self = Self(1 << 2);
    pub const TRANSITION: Self = Self(1 << 3);
    pub const LOCKED: Self = Self(1 << 4);
    pub const MISSING_TITLE: Self = Self(1 << 5);
    pub const MISSING_CONTENT: Self = Self(1 << 6);
    pub const SELECTED: Self = Self(1 << 7);
    pub const ACTIVE: Self = Self(1 << 8);
    pub const HIGHLIGHT: Self = Self(1 << 9);
    pub const BORDER: Self = Self(1 << 10);
    pub const SELECTED_LH: Self = Self(1 << 11);
    pub const SELECTED_RH: Self = Self(1 << 12);
    pub const OVERLAP: Self = Self(1 << 15);
    pub const CLAMPED: Self = Self(1 << 16);
    pub const THUMBNAILS_BACKGROUND: Self = Self(1 << 17);
    pub const ANY_HANDLE: Self = Self(Self::SELECTED_LH.0 | Self::SELECTED_RH.0);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl std::ops::BitOr for SeqFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct GlyphQuad {
    pub position: [i32; 4],
    pub glyph_color: [f32; 4],
    pub glyph_size: [i32; 2],
    pub offset: i32,
    pub flags: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct SeqStripDrawData {
    pub left_handle: f32,
    pub right_handle: f32,
    pub content_start: f32,
    pub content_end: f32,
    pub handle_width: f32,
    pub bottom: f32,
    pub top: f32,
    pub strip_content_top: f32,
    pub flags: u32,
    pub col_background: u32,
    pub col_outline: u32,
    pub col_color_band: u32,
    pub col_transition_in: u32,
    pub col_transition_out: u32,
    pub pad0: f32,
    pub pad1: f32,
}
// The whole array must fit the minimum-spec uniform block (16 KiB).
const _: () = assert!(
    std::mem::size_of::<SeqStripDrawData>() * SEQ_STRIP_DRAW_DATA_LEN <= 16384);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct SeqStripThumbData {
    pub left: f32,
    pub right: f32,
    pub bottom: f32,
    pub top: f32,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub u1: f32,
    pub v1: f32,
    pub u2: f32,
    pub v2: f32,
    pub tint_color: [f32; 4],
}
const _: () = assert!(
    std::mem::size_of::<SeqStripThumbData>() * SEQ_STRIP_DRAW_DATA_LEN <= 16384);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct SeqContextDrawData {
    pub round_radius: f32,
    pub pixelsize: f32,
    pub col_back: u32,
    pub pad0: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct SeqScopeRasterData {
    pub col_r: u32,
    pub col_g: u32,
    pub col_b: u32,
    pub col_a: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct GreasePencilStrokeData {
    pub position: [f32; 3],
    pub stroke_thickness: f32,
    pub stroke_color: [f32; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum TestStatus { #[default] None = 0, Passed = 1, Failed = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum TestType {
    #[default]
    Bool = 0, Uint, Int, Float, Ivec2, Ivec3, Ivec4, Uvec2, Uvec3, Uvec4,
    Vec2, Vec3, Vec4, Mat2x2, Mat2x3, Mat2x4, Mat3x2, Mat3x3, Mat3x4,
    Mat4x2, Mat4x3, Mat4x4,
}
impl TestType {
    pub fn component_count(self) -> usize {
        match self {
            Self::Bool | Self::Uint | Self::Int | Self::Float => 1,
            Self::Ivec2 | Self::Uvec2 | Self::Vec2 => 2,
            Self::Ivec3 | Self::Uvec3 | Self::Vec3 => 3,
            Self::Ivec4 | Self::Uvec4 | Self::Vec4 | Self::Mat2x2 => 4,
            Self::Mat2x3 | Self::Mat3x2 => 6,
            Self::Mat2x4 | Self::Mat4x2 => 8,
            Self::Mat3x3 => 9,
            Self::Mat3x4 | Self::Mat4x3 => 12,
            Self::Mat4x4 => 16,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct TestOutputRawData { pub data: [u32; 16] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct TestOutput {
    pub expect: TestOutputRawData,
    pub result: TestOutputRawData,
    pub status: u32,
    pub line: i32,
    pub ty: u32,
    pub pad0: i32,
}
/// Build a test record the way the shader-side helper does.
pub fn test_output(expect: TestOutputRawData, result: TestOutputRawData,
                   passed: bool, ty: TestType) -> TestOutput {
    TestOutput {
        expect, result,
        status: if passed { TestStatus::Passed as u32 }
                else { TestStatus::Failed as u32 },
        line: 0, ty: ty as u32, pad0: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layouts_and_flags() {
        assert_eq!(std::mem::size_of::<SeqStripDrawData>(), 64);
        assert_eq!(std::mem::size_of::<SeqStripThumbData>(), 64);
        assert_eq!(std::mem::size_of::<TestOutput>(), 144);
        assert!(KeyframeShapes::SQUARE.contains(KeyframeShapes::CLIPPED_VERTICAL));
        assert!(SeqFlags::ANY_HANDLE.intersects(SeqFlags::SELECTED_LH));
        let link = NodeLinkData {
            bezier_p0: [0.0, 0.0], bezier_p1: [0.0, 1.0],
            bezier_p2: [1.0, 1.0], bezier_p3: [1.0, 0.0],
            ..NodeLinkData::default()
        };
        let mid = link.bezier_point(0.5);
        assert!((mid[0] - 0.5).abs() < 1e-6 && (mid[1] - 0.75).abs() < 1e-6);
        assert_eq!(TestType::Mat4x4.component_count(), 16);
    }
}
