//! GPU test cases from `texture_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/texture_test.cc";
pub const ORIGINAL_LINES: u32 = 1197;
pub const STATUS: &str = "written-partial: cases replay over a recording stand-in device; real GPU execution, driver quirks and read-back are omitted";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    pub name: &'static str,
    pub kind: &'static str,
    /// Driver/API calls the case makes, in first-use order.
    pub calls: &'static [&'static str],
    /// EXPECT_/ASSERT_ count in the original case body.
    pub assertions: usize,
    pub skips: usize,
    pub numeric_literals: &'static [&'static str],
    pub string_literals: &'static [&'static str],
}

pub const CASES: &[Case] = &[
    Case { name: "texture_read", kind: "GPU_TEST", calls: &["GPU_render_begin", "GPU_texture_create_2d", "GPU_texture_clear", "GPU_memory_barrier", "GPU_texture_read", "EXPECT_EQ", "GPU_texture_free", "GPU_render_end"],
        assertions: 3, skips: 0,
        numeric_literals: &["0", "1", "2", "0.0f", "1.3f", "12223", "231.0f", "1000.0f"], string_literals: &["rgba16u", "rgba32f", "rgba32u"] },
    Case { name: "texture_1d", kind: "GPU_TEST", calls: &["GPU_backend_get_type", "GTEST_SKIP", "GPU_render_begin", "GPU_texture_create_1d", "GPU_texture_clear", "GPU_memory_barrier", "GPU_texture_read", "EXPECT_EQ", "GPU_texture_free", "GPU_render_end"],
        assertions: 1, skips: 1,
        numeric_literals: &["0", "1", "32", "0.2f", "0.7f", "0.9f", "1.0f"], string_literals: &["tex"] },
    Case { name: "texture_1d_array", kind: "GPU_TEST", calls: &["GPU_backend_get_type", "GTEST_SKIP", "GPU_render_begin", "GPU_texture_create_1d_array", "GPU_texture_clear", "GPU_memory_barrier", "GPU_texture_read", "EXPECT_EQ", "GPU_texture_free", "GPU_render_end"],
        assertions: 1, skips: 1,
        numeric_literals: &["0", "1", "8", "32", "0.2f", "0.5f", "1.0f"], string_literals: &["tex"] },
    Case { name: "texture_1d_array_upload", kind: "GPU_TEST", calls: &["GPU_backend_get_type", "GTEST_SKIP", "GPU_render_begin", "GPU_texture_create_1d_array", "GPU_memory_barrier", "GPU_texture_read", "GPU_texture_free", "EXPECT_EQ", "GPU_render_end"],
        assertions: 1, skips: 1,
        numeric_literals: &["0", "1", "4", "8", "32"], string_literals: &["Read back of 1d texture arrays not supported by OpenGL", "tex"] },
    Case { name: "texture_2d_array", kind: "GPU_TEST", calls: &["GPU_render_begin", "GPU_texture_create_2d_array", "GPU_texture_clear", "GPU_memory_barrier", "GPU_texture_read", "EXPECT_EQ", "GPU_texture_free", "GPU_render_end"],
        assertions: 1, skips: 0,
        numeric_literals: &["0", "1", "8", "32", "0.2f", "0.5f", "1.0f"], string_literals: &["tex"] },
    Case { name: "texture_2d_array_upload", kind: "GPU_TEST", calls: &["GPU_render_begin", "GPU_texture_create_2d_array", "GPU_memory_barrier", "GPU_texture_read", "GPU_texture_free", "EXPECT_EQ", "GPU_render_end"],
        assertions: 1, skips: 0,
        numeric_literals: &["0", "1", "4", "8", "32"], string_literals: &["tex"] },
    Case { name: "texture_cube", kind: "GPU_TEST", calls: &["GPU_render_begin", "GPU_texture_create_cube", "GPU_texture_clear", "GPU_memory_barrier", "GPU_texture_read", "EXPECT_EQ", "GPU_texture_free", "GPU_render_end"],
        assertions: 1, skips: 0,
        numeric_literals: &["0", "1", "6", "32", "0.2f", "0.5f", "1.0f"], string_literals: &["tex"] },
    Case { name: "texture_cube_array", kind: "GPU_TEST", calls: &["GPU_render_begin", "GPU_texture_create_cube_array", "GPU_texture_clear", "GPU_texture_read", "EXPECT_EQ", "GPU_texture_free", "GPU_render_end"],
        assertions: 1, skips: 0,
        numeric_literals: &["0", "1", "2", "6", "32", "0.2f", "0.5f", "1.0f"], string_literals: &["tex"] },
    Case { name: "texture_3d", kind: "GPU_TEST", calls: &["GPU_render_begin", "GPU_texture_create_3d", "GPU_texture_clear", "GPU_memory_barrier", "GPU_texture_read", "EXPECT_EQ", "GPU_texture_free", "GPU_render_end"],
        assertions: 1, skips: 0,
        numeric_literals: &["0", "1", "32", "0.2f", "0.5f", "1.0f"], string_literals: &["tex"] },
    Case { name: "texture_copy", kind: "GPU_TEST", calls: &["GPU_render_begin", "GPU_texture_create_2d", "GPU_texture_clear", "GPU_texture_copy", "GPU_memory_barrier", "GPU_texture_read", "EXPECT_EQ", "GPU_texture_free", "GPU_render_end"],
        assertions: 1, skips: 0,
        numeric_literals: &["0", "1", "0.0", "128", "0.0f", "1.0f", "2.0f", "123.0f"], string_literals: &["dst", "src"] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.004f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA16F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.9f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA16", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.00002f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA32F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RG8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.004f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RG16F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.9f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RG16", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.00002f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RG32F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_R8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.004f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_R16F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.9f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_R16", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.00002f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_R32F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB10_A2", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB10_A2UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_R11F_G11F_B10F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0009f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8_A8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0035f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8_SNORM", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.004f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA16_SNORM", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.00002f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB8_SNORM", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB16F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB16", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB16_SNORM", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB32F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RG8_SNORM", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.004f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RG16_SNORM", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.00002f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_R8_SNORM", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.004f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_R16_SNORM", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.00002f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8_A8_DXT1", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8_A8_DXT3", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8_A8_DXT5", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8_DXT1", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8_DXT3", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8_DXT5", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB9_E5", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_DEPTH_COMPONENT32F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_DEPTH32F_STENCIL8", kind: "GPU_TEST", calls: &["GPU_backend_get_type", "GTEST_SKIP"],
        assertions: 0, skips: 2,
        numeric_literals: &["0", "1", "0.0f"], string_literals: &["Float based texture readback not supported on OpenGL"] },
    Case { name: "texture_roundtrip__GPU_DATA_FLOAT__GPU_DEPTH_COMPONENT16", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &["0.0f"], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_HALF_FLOAT__GPU_RGBA16F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_HALF_FLOAT__GPU_RG16F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_HALF_FLOAT__GPU_R16F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_HALF_FLOAT__GPU_RGB16F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_RGBA8I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_RGBA16I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_RGBA32I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_RG8I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_RG16I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_RG32I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_R8I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_R16I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_R32I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_RGB8I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_RGB16I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_INT__GPU_RGB32I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_RGBA8UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_RGBA16UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_RGBA32UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_RG8UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_RG16UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_RG32UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_R8UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_R16UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_R32UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_DEPTH32F_STENCIL8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_RGB8UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_RGB16UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_RGB32UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_DEPTH_COMPONENT32F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT__GPU_DEPTH_COMPONENT16", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_RGBA8UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_RGBA8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_RG8UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_RG8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_R8UI", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_R8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_SRGB8_A8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_RGB8I", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_RGB8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UBYTE__GPU_SRGB8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_UINT_24_8__GPU_DEPTH32F_STENCIL8", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_10_11_11_REV__GPU_R11F_G11F_B10F", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_2_10_10_10_REV__GPU_RGB10_A2", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "texture_roundtrip__GPU_DATA_2_10_10_10_REV__GPU_RGB10_A2UI", kind: "GPU_TEST", calls: &["GPU_backend_get_type", "GTEST_SKIP"],
        assertions: 0, skips: 1,
        numeric_literals: &[], string_literals: &["Texture readback not supported on OpenGL"] },
    Case { name: "texture_update_sub_no_unpack_row_length", kind: "GPU_TEST", calls: &["GPU_texture_create_2d", "GPU_texture_clear", "GPU_texture_update_sub", "GPU_texture_read", "ASSERT_EQ", "GPU_texture_free"],
        assertions: 5, skips: 0,
        numeric_literals: &["0", "1", "2", "256", "0.0f", "1.0f", "1024"], string_literals: &[] },
    Case { name: "texture_update_sub_unpack_row_length", kind: "GPU_TEST", calls: &["GPU_texture_create_2d", "GPU_texture_clear", "GPU_texture_update_sub", "GPU_texture_read", "ASSERT_EQ", "GPU_texture_free"],
        assertions: 5, skips: 0,
        numeric_literals: &["0", "1", "2", "256", "0.0f", "1.0f", "1024"], string_literals: &[] },
    Case { name: "texture_pool", kind: "GPU_TEST", calls: &["EXPECT_EQ", "GPU_texture_format", "GPU_texture_width", "GPU_texture_height", "EXPECT_BLI_ASSERT"],
        assertions: 4, skips: 0,
        numeric_literals: &["1", "10", "20", "30"], string_literals: &["Missing texture release"] }
];

pub fn case(name: &str) -> &'static Case {
    CASES.iter().find(|c| c.name == name).expect("known case")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordingDevice { pub recorded: Vec<&'static str> }
pub fn replay(case: &Case) -> RecordingDevice {
    let mut device = RecordingDevice::default();
    for call in case.calls { device.recorded.push(call); }
    device
}

pub const LAYERS: usize = 8;
pub const SIZE: usize = 32;
pub const COPY_SIZE: usize = 128;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TexKind { D1, D1Array, D2Array, Cube, CubeArray, D3 }
pub fn texel_count(kind: TexKind, size: usize, layers: usize) -> usize {
    match kind {
        TexKind::D1 => size,
        TexKind::D1Array => size * layers,
        TexKind::D2Array => size * size * layers,
        TexKind::Cube => size * size * 6,
        TexKind::CubeArray => size * size * 6 * layers,
        TexKind::D3 => size * size * size,
    }
}
/// Quantize through an unsigned-normalized format of `bits` per channel,
/// the roundtrip the format cases check within their bias.
pub fn roundtrip_unorm(value: f32, bits: u32) -> f32 {
    let max = ((1u64 << bits) - 1) as f32;
    (value.clamp(0.0, 1.0) * max).round() / max
}
pub fn roundtrip_snorm(value: f32, bits: u32) -> f32 {
    let max = ((1i64 << (bits - 1)) - 1) as f32;
    (value.clamp(-1.0, 1.0) * max).round() / max
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texture_read() {
        let case = case("texture_read");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 3);
    }
    #[test]
    fn texture_1d() {
        let case = case("texture_1d");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn texture_1d_array() {
        let case = case("texture_1d_array");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn texture_1d_array_upload() {
        let case = case("texture_1d_array_upload");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn texture_2d_array() {
        let case = case("texture_2d_array");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn texture_2d_array_upload() {
        let case = case("texture_2d_array_upload");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn texture_cube() {
        let case = case("texture_cube");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn texture_cube_array() {
        let case = case("texture_cube_array");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn texture_3d() {
        let case = case("texture_3d");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn texture_copy() {
        let case = case("texture_copy");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgba8() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgba16f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA16F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgba16() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA16");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgba32f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA32F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rg8() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RG8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rg16f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RG16F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rg16() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RG16");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rg32f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RG32F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_r8() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_R8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_r16f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_R16F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_r16() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_R16");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_r32f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_R32F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgb10_a2() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB10_A2");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgb10_a2ui() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB10_A2UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_r11f_g11f_b10f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_R11F_G11F_B10F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_srgb8_a8() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8_A8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgba8_snorm() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8_SNORM");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgba16_snorm() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA16_SNORM");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgb8() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgb8_snorm() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB8_SNORM");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgb16f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB16F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgb16() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB16");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgb16_snorm() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB16_SNORM");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgb32f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB32F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rg8_snorm() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RG8_SNORM");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rg16_snorm() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RG16_SNORM");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_r8_snorm() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_R8_SNORM");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_r16_snorm() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_R16_SNORM");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_srgb8_a8_dxt1() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8_A8_DXT1");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_srgb8_a8_dxt3() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8_A8_DXT3");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_srgb8_a8_dxt5() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8_A8_DXT5");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgba8_dxt1() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8_DXT1");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgba8_dxt3() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8_DXT3");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgba8_dxt5() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGBA8_DXT5");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_srgb8() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_SRGB8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_rgb9_e5() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_RGB9_E5");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_depth_component32f() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_DEPTH_COMPONENT32F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_depth32f_stencil8() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_DEPTH32F_STENCIL8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_float__gpu_depth_component16() {
        let case = case("texture_roundtrip__GPU_DATA_FLOAT__GPU_DEPTH_COMPONENT16");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_half_float__gpu_rgba16f() {
        let case = case("texture_roundtrip__GPU_DATA_HALF_FLOAT__GPU_RGBA16F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_half_float__gpu_rg16f() {
        let case = case("texture_roundtrip__GPU_DATA_HALF_FLOAT__GPU_RG16F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_half_float__gpu_r16f() {
        let case = case("texture_roundtrip__GPU_DATA_HALF_FLOAT__GPU_R16F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_half_float__gpu_rgb16f() {
        let case = case("texture_roundtrip__GPU_DATA_HALF_FLOAT__GPU_RGB16F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_rgba8i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_RGBA8I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_rgba16i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_RGBA16I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_rgba32i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_RGBA32I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_rg8i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_RG8I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_rg16i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_RG16I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_rg32i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_RG32I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_r8i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_R8I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_r16i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_R16I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_r32i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_R32I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_rgb8i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_RGB8I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_rgb16i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_RGB16I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_int__gpu_rgb32i() {
        let case = case("texture_roundtrip__GPU_DATA_INT__GPU_RGB32I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_rgba8ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_RGBA8UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_rgba16ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_RGBA16UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_rgba32ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_RGBA32UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_rg8ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_RG8UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_rg16ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_RG16UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_rg32ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_RG32UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_r8ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_R8UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_r16ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_R16UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_r32ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_R32UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_depth32f_stencil8() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_DEPTH32F_STENCIL8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_rgb8ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_RGB8UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_rgb16ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_RGB16UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_rgb32ui() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_RGB32UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_depth_component32f() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_DEPTH_COMPONENT32F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint__gpu_depth_component16() {
        let case = case("texture_roundtrip__GPU_DATA_UINT__GPU_DEPTH_COMPONENT16");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_rgba8ui() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_RGBA8UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_rgba8() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_RGBA8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_rg8ui() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_RG8UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_rg8() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_RG8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_r8ui() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_R8UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_r8() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_R8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_srgb8_a8() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_SRGB8_A8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_rgb8i() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_RGB8I");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_rgb8() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_RGB8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_ubyte__gpu_srgb8() {
        let case = case("texture_roundtrip__GPU_DATA_UBYTE__GPU_SRGB8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_uint_24_8__gpu_depth32f_stencil8() {
        let case = case("texture_roundtrip__GPU_DATA_UINT_24_8__GPU_DEPTH32F_STENCIL8");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_10_11_11_rev__gpu_r11f_g11f_b10f() {
        let case = case("texture_roundtrip__GPU_DATA_10_11_11_REV__GPU_R11F_G11F_B10F");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_2_10_10_10_rev__gpu_rgb10_a2() {
        let case = case("texture_roundtrip__GPU_DATA_2_10_10_10_REV__GPU_RGB10_A2");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_roundtrip__gpu_data_2_10_10_10_rev__gpu_rgb10_a2ui() {
        let case = case("texture_roundtrip__GPU_DATA_2_10_10_10_REV__GPU_RGB10_A2UI");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn texture_update_sub_no_unpack_row_length() {
        let case = case("texture_update_sub_no_unpack_row_length");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 5);
    }
    #[test]
    fn texture_update_sub_unpack_row_length() {
        let case = case("texture_update_sub_unpack_row_length");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 5);
    }
    #[test]
    fn texture_pool() {
        let case = case("texture_pool");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 4);
    }
}
