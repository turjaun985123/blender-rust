//! Rust port of upstream Blender file `source/blender/compositor/shaders/infos/compositor_glare_infos.hh`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader create-info descriptors: every `GPU_SHADER_CREATE_INFO`
//! block in the original becomes one `ShaderCreateInfo` entry with
//! its workgroup size, inherited infos, defines, compute source /
//! function, static-compilation flag and resource bindings
//! (samplers, images, buffers, push constants, shared memory).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/infos/compositor_glare_infos.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 226;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Kind of a shader resource binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingKind {
    Sampler,
    Image,
    UniformBuffer,
    StorageBuffer,
    PushConstant,
    PushConstantArray,
    GroupShared,
    CompilationConstant,
}

/// One resource declared by a create-info block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceBinding {
    pub kind: BindingKind,
    /// Binding slot, or -1 for slot-less declarations (push
    /// constants, group-shared variables, compilation constants).
    pub slot: i32,
    /// GLSL type of the resource (image/sampler type for textures).
    pub type_name: &'static str,
    /// Declared name, including any array suffix.
    pub name: &'static str,
    /// Extra qualifiers: image format/access, buffer access,
    /// array length or compilation-constant value; empty if none.
    pub extra: &'static str,
}

/// One `GPU_SHADER_CREATE_INFO` block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderCreateInfo {
    pub name: &'static str,
    /// `LOCAL_GROUP_SIZE`, padded with 1s; `None` when inherited.
    pub local_group_size: Option<[u32; 3]>,
    /// Infos merged in via `ADDITIONAL_INFO`, in order.
    pub additional_infos: &'static [&'static str],
    /// `(name, value)` defines; `None` value is a flag define.
    pub defines: &'static [(&'static str, Option<&'static str>)],
    pub compute_source: Option<&'static str>,
    pub compute_function: Option<&'static str>,
    pub static_compilation: bool,
    pub bindings: &'static [ResourceBinding],
}

/// All create-info blocks declared by this file, in source order.
pub const CREATE_INFOS: &[ShaderCreateInfo] = &[
    ShaderCreateInfo {
        name: "compositor_glare_highlights",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_highlights.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "threshold", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "highlights_smoothness", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "max_brightness", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "int", name: "quality", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_mix",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_mix.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "saturation", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float3", name: "tint", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 1, type_name: "sampler2D", name: "glare_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_write_glare_output",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_write_glare_output.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "saturation", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float3", name: "tint", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_write_highlights_output",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_write_highlights_output.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_ghost_base",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_ghost_base.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "small_ghost_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 1, type_name: "sampler2D", name: "big_ghost_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "combined_ghost_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_ghost_accumulate",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_ghost_accumulate.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float4", name: "scales", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstantArray, slot: -1, type_name: "float4", name: "color_modulators", extra: "len=4" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_ghost_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "accumulated_ghost_img", extra: "format=SFLOAT_16_16_16_16 access=read_write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_simple_star_horizontal_pass",
        local_group_size: Some([16, 1, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_simple_star_horizontal_pass.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "int", name: "iterations", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "fade_factor", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "horizontal_img", extra: "format=SFLOAT_16_16_16_16 access=read_write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_simple_star_vertical_pass",
        local_group_size: Some([16, 1, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_simple_star_vertical_pass.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "int", name: "iterations", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "fade_factor", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "horizontal_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "vertical_img", extra: "format=SFLOAT_16_16_16_16 access=read_write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_simple_star_diagonal_pass",
        local_group_size: Some([16, 1, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_simple_star_diagonal_pass.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "int", name: "iterations", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "fade_factor", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "diagonal_img", extra: "format=SFLOAT_16_16_16_16 access=read_write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_simple_star_anti_diagonal_pass",
        local_group_size: Some([16, 1, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_simple_star_anti_diagonal_pass.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "int", name: "iterations", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "fade_factor", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "diagonal_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "anti_diagonal_img", extra: "format=SFLOAT_16_16_16_16 access=read_write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_streaks_filter",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_streaks_filter.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "color_modulator", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float3", name: "fade_factors", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float2", name: "streak_vector", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_streak_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_streak_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_streaks_accumulate",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_streaks_accumulate.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "attenuation_factor", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "streak_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "accumulated_streaks_img", extra: "format=SFLOAT_16_16_16_16 access=read_write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_bloom_downsample_shared",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_bloom_downsample.glsl"),
        compute_function: None,
        static_compilation: false,
        bindings: &[
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_bloom_downsample_simple_average",
        local_group_size: None,
        additional_infos: &["compositor_glare_bloom_downsample_shared"],
        defines: &[("SIMPLE_AVERAGE", None)],
        compute_source: None,
        compute_function: None,
        static_compilation: true,
        bindings: &[
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_bloom_downsample_karis_average",
        local_group_size: None,
        additional_infos: &["compositor_glare_bloom_downsample_shared"],
        defines: &[("KARIS_AVERAGE", None)],
        compute_source: None,
        compute_function: None,
        static_compilation: true,
        bindings: &[
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_bloom_upsample",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_bloom_upsample.glsl"),
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=read_write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_sun_beams_shared",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_sun_beams.glsl"),
        compute_function: None,
        static_compilation: false,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float2", name: "source", extra: "" },
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "int", name: "max_steps", extra: "" },
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_tx", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_sun_beams",
        local_group_size: None,
        additional_infos: &["compositor_glare_sun_beams_shared"],
        defines: &[],
        compute_source: None,
        compute_function: None,
        static_compilation: true,
        bindings: &[
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_sun_beams_jitter",
        local_group_size: None,
        additional_infos: &["compositor_glare_sun_beams_shared"],
        defines: &[("JITTER", None)],
        compute_source: None,
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float", name: "jitter_factor", extra: "" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_kernel_downsample_shared",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_glare_kernel_downsample.glsl"),
        compute_function: None,
        static_compilation: false,
        bindings: &[
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_tx", extra: "" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_kernel_downsample_color",
        local_group_size: None,
        additional_infos: &["compositor_glare_kernel_downsample_shared"],
        defines: &[],
        compute_source: None,
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_glare_kernel_downsample_float",
        local_group_size: None,
        additional_infos: &["compositor_glare_kernel_downsample_shared"],
        defines: &[],
        compute_source: None,
        compute_function: None,
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
];

/// Look up a create-info block by name.
pub fn create_info(name: &str) -> Option<&'static ShaderCreateInfo> {
    CREATE_INFOS.iter().find(|info| info.name == name)
}

/// Names of all create-info blocks, in source order.
pub fn create_info_names() -> impl Iterator<Item = &'static str> {
    CREATE_INFOS.iter().map(|info| info.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_is_complete_and_unique() {
        assert_eq!(CREATE_INFOS.len(), 22);
        assert_eq!(
            CREATE_INFOS.iter().filter(|i| i.static_compilation).count(),
            19
        );
        let mut names: Vec<&str> = create_info_names().collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), CREATE_INFOS.len());
        assert!(create_info("compositor_glare_highlights").is_some());
        assert!(create_info("no_such_info").is_none());
        for info in CREATE_INFOS {
            for binding in info.bindings {
                assert!(!binding.name.is_empty());
                assert!(binding.slot >= -1);
            }
        }
    }
}
