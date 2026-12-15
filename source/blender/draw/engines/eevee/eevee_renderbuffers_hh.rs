//! Render-buffer textures (depth, combined, vectors, raycast, cryptomatte, render-pass arrays) and pass storage classification.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_renderbuffers.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 88;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Texture formats (names mirror the GPU format enum).
pub mod formats {
    pub const COLOR: &str = "SFLOAT_16_16_16_16";
    pub const FLOAT: &str = "SFLOAT_16";
    pub const DEPTH: &str = "SFLOAT_32_DEPTH_UINT_8";
    pub const OBJECT_ID: &str = "UINT_16";
    pub const PREPASS_NORMAL: &str = "UNORM_10_10_10_2";
    pub const CRYPTOMATTE: &str = "SFLOAT_32_32_32_32";
    pub const VECTOR_FULL: &str = "SFLOAT_16_16_16_16";
    pub const VECTOR_RG: &str = "SFLOAT_16_16";
}

/// Render passes (stand-in bit positions).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PassFlags(pub u32);
impl PassFlags {
    pub const DEPTH: u32 = 1 << 0;
    pub const MIST: u32 = 1 << 1;
    pub const NORMAL: u32 = 1 << 2;
    pub const POSITION: u32 = 1 << 3;
    pub const DIFFUSE_LIGHT: u32 = 1 << 4;
    pub const DIFFUSE_COLOR: u32 = 1 << 5;
    pub const SPECULAR_LIGHT: u32 = 1 << 6;
    pub const SPECULAR_COLOR: u32 = 1 << 7;
    pub const TRANSMISSION_LIGHT: u32 = 1 << 8;
    pub const TRANSMISSION_COLOR: u32 = 1 << 9;
    pub const VOLUME_LIGHT: u32 = 1 << 10;
    pub const EMIT: u32 = 1 << 11;
    pub const ENVIRONMENT: u32 = 1 << 12;
    pub const SHADOW: u32 = 1 << 13;
    pub const AO: u32 = 1 << 14;
    pub const TRANSPARENT: u32 = 1 << 15;
    pub const VECTOR: u32 = 1 << 16;
    pub const CRYPTOMATTE_OBJECT: u32 = 1 << 17;
    pub const CRYPTOMATTE_ASSET: u32 = 1 << 18;
    pub const CRYPTOMATTE_MATERIAL: u32 = 1 << 19;
    pub const DENOISING_DEPTH: u32 = 1 << 20;
    pub const DENOISING_NORMAL: u32 = 1 << 21;
    pub const DENOISING_ROUGHNESS: u32 = 1 << 22;
    pub const DENOISING_DIFFUSE_ALBEDO: u32 = 1 << 23;
    pub const DENOISING_SPECULAR_ALBEDO: u32 = 1 << 24;
    pub fn has(self, flag: u32) -> bool { self.0 & flag != 0 }
    pub fn any(self, flags: u32) -> bool { self.0 & flags != 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassStorageType { Color, Value, Cryptomatte }

/// Storage class of a pass. Note RenderBuffers and Film disagree on
/// AO/shadow storage upstream; this is the RenderBuffers side.
pub fn pass_storage_type(pass: u32) -> PassStorageType {
    match pass {
        PassFlags::DEPTH | PassFlags::MIST | PassFlags::SHADOW
        | PassFlags::AO | PassFlags::DENOISING_DEPTH
        | PassFlags::DENOISING_ROUGHNESS => PassStorageType::Value,
        PassFlags::CRYPTOMATTE_OBJECT | PassFlags::CRYPTOMATTE_ASSET
        | PassFlags::CRYPTOMATTE_MATERIAL => PassStorageType::Cryptomatte,
        _ => PassStorageType::Color,
    }
}

/// Buffer inventory: name, format, always-allocated or conditional.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderBufferDesc {
    pub name: &'static str,
    pub format: &'static str,
    pub condition: &'static str,
}
pub const RENDER_BUFFERS: &[RenderBufferDesc] = &[
    RenderBufferDesc { name: "depth_tx", format: formats::DEPTH,
        condition: "always" },
    RenderBufferDesc { name: "combined_tx", format: formats::COLOR,
        condition: "always" },
    RenderBufferDesc { name: "vector_tx", format: "vector_tx_format()",
        condition: "always" },
    RenderBufferDesc { name: "raycast_depth_tx", format: formats::DEPTH,
        condition: "raycast pipelines, else 1x1 dummy" },
    RenderBufferDesc { name: "object_id_tx", format: formats::OBJECT_ID,
        condition: "raycast pipelines, else 1x1 dummy" },
    RenderBufferDesc { name: "prepass_normal_tx",
        format: formats::PREPASS_NORMAL,
        condition: "raycast pipelines, else 1x1 dummy" },
    RenderBufferDesc { name: "cryptomatte_tx", format: formats::CRYPTOMATTE,
        condition: "cryptomatte pass, else 1x1 dummy" },
    RenderBufferDesc { name: "rp_color_tx", format: formats::COLOR,
        condition: "2D array, color passes + color AOVs" },
    RenderBufferDesc { name: "rp_value_tx", format: formats::FLOAT,
        condition: "2D array, value passes + value AOVs" },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderBuffers {
    pub extent: [i32; 2],
}
impl RenderBuffers {
    pub fn extent_get(&self) -> [i32; 2] { self.extent }
    /// Full RGBA vectors only for the vector pass / motion-blur post-fx
    /// outside the viewport; viewport keeps RG (previous motion) only.
    pub fn vector_tx_format(enabled: PassFlags, motion_blur_postfx: bool,
                            is_viewport: bool) -> &'static str {
        let full = (enabled.has(PassFlags::VECTOR) || motion_blur_postfx)
            && !is_viewport;
        if full { formats::VECTOR_FULL } else { formats::VECTOR_RG }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storage_and_vector_format() {
        assert_eq!(pass_storage_type(PassFlags::AO), PassStorageType::Value);
        assert_eq!(pass_storage_type(PassFlags::CRYPTOMATTE_OBJECT),
                   PassStorageType::Cryptomatte);
        assert_eq!(pass_storage_type(PassFlags::NORMAL),
                   PassStorageType::Color);
        assert_eq!(RenderBuffers::vector_tx_format(
            PassFlags(PassFlags::VECTOR), false, true), formats::VECTOR_RG);
        assert_eq!(RenderBuffers::vector_tx_format(
            PassFlags(PassFlags::VECTOR), false, false), formats::VECTOR_FULL);
    }
}
