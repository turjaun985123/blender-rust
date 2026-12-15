//! Shader create-info for the backbuffer blit compute shader: flips the
//! image vertically while converting extended sRGB to linear scRGB.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/shaders/vk_backbuffer_blit_infos.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Compute }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageAccess { Read, Write }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageBinding {
    pub slot: u32,
    pub format: &'static str,
    pub access: ImageAccess,
    pub image_type: &'static str,
    pub name: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PushConstant {
    pub type_name: &'static str,
    pub name: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderCreateInfo {
    pub name: &'static str,
    pub stage: ShaderStage,
    pub local_group_size: (u32, u32),
    pub images: &'static [ImageBinding],
    pub push_constants: &'static [PushConstant],
    pub compute_source: &'static str,
    pub additional_info: &'static [&'static str],
    pub defines: &'static [&'static str],
    pub static_compilation: bool,
}

pub const VK_BACKBUFFER_BLIT: ShaderCreateInfo = ShaderCreateInfo {
    name: "vk_backbuffer_blit",
    stage: ShaderStage::Compute,
    local_group_size: (16, 16),
    images: &[
        ImageBinding { slot: 0, format: "SFLOAT_16_16_16_16", access: ImageAccess::Read, image_type: "Float2D", name: "src_img" },
        ImageBinding { slot: 1, format: "SFLOAT_16_16_16_16", access: ImageAccess::Write, image_type: "Float2D", name: "dst_img" },
    ],
    push_constants: &[
        PushConstant { type_name: "float", name: "sdr_scale" },
        PushConstant { type_name: "bool", name: "use_gamma22" },
    ],
    compute_source: "vk_backbuffer_blit_comp.glsl",
    additional_info: &["gpu_srgb_to_framebuffer_space"],
    defines: &[],
    static_compilation: true,
};

/// Gamma-2.2 variant: same interface, `USE_GAMMA22` defined.
pub const VK_BACKBUFFER_BLIT_GAMMA22: ShaderCreateInfo = ShaderCreateInfo {
    name: "vk_backbuffer_blit_gamma22",
    additional_info: &["vk_backbuffer_blit"],
    defines: &["USE_GAMMA22"],
    ..VK_BACKBUFFER_BLIT
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn descriptor_layout() {
        assert_eq!(VK_BACKBUFFER_BLIT.local_group_size, (16, 16));
        assert_eq!(VK_BACKBUFFER_BLIT.images[0].access, ImageAccess::Read);
        assert_eq!(VK_BACKBUFFER_BLIT.images[1].access, ImageAccess::Write);
        assert_eq!(VK_BACKBUFFER_BLIT_GAMMA22.defines, ["USE_GAMMA22"]);
        assert!(VK_BACKBUFFER_BLIT.static_compilation);
    }
}
