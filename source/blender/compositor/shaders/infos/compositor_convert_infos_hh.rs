//! Rust port of upstream Blender file `source/blender/compositor/shaders/infos/compositor_convert_infos.hh`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader create-info descriptors: every `GPU_SHADER_CREATE_INFO`
//! block in the original becomes one `ShaderCreateInfo` entry with
//! its workgroup size, inherited infos, defines, compute source /
//! function, static-compilation flag and resource bindings
//! (samplers, images, buffers, push constants, shared memory).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/infos/compositor_convert_infos.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 653;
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
        name: "compositor_convert_float_shared",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_convert.glsl"),
        compute_function: None,
        static_compilation: false,
        bindings: &[
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2D", name: "input_tx", extra: "" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int_shared",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_convert.glsl"),
        compute_function: None,
        static_compilation: false,
        bindings: &[
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "isampler2D", name: "input_tx", extra: "" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4x4_shared",
        local_group_size: Some([16, 16, 1]),
        additional_infos: &[],
        defines: &[],
        compute_source: Some("compositor_convert.glsl"),
        compute_function: None,
        static_compilation: false,
        bindings: &[
            ResourceBinding { kind: BindingKind::Sampler, slot: 0, type_name: "sampler2DArray", name: "input_tx", extra: "" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float_to_int",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float_to_int"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float_to_int2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float_to_int2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float_to_int3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float_to_int3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float_to_float2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float_to_float2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float_to_float3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float_to_float3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float_to_color",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float_to_color"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float_to_float4",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float_to_float4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float_to_bool",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float_to_bool"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_8 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float_to_quaternion",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float_to_quaternion"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int_to_int2",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int_to_int2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int_to_int3",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int_to_int3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int_to_float",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int_to_float"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int_to_float2",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int_to_float2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int_to_float3",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int_to_float3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int_to_color",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int_to_color"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int_to_float4",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int_to_float4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int_to_bool",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int_to_bool"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_8 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int2_to_int",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int2_to_int"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int2_to_int3",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int2_to_int3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int2_to_float",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int2_to_float"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int2_to_float2",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int2_to_float2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int2_to_float3",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int2_to_float3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int2_to_color",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int2_to_color"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int2_to_float4",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int2_to_float4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int2_to_bool",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int2_to_bool"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_8 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int3_to_int",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int3_to_int"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int3_to_int2",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int3_to_int2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int3_to_float",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int3_to_float"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int3_to_float2",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int3_to_float2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int3_to_float3",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int3_to_float3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int3_to_color",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int3_to_color"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int3_to_float4",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int3_to_float4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_int3_to_bool",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_int3_to_bool"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_8 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float2_to_float",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float2_to_float"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float2_to_int",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float2_to_int"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float2_to_int2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float2_to_int2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float2_to_int3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float2_to_int3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float2_to_float3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float2_to_float3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float2_to_color",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float2_to_color"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float2_to_float4",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float2_to_float4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float2_to_bool",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float2_to_bool"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_8 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float2_to_quaternion",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float2_to_quaternion"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float3_to_float",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float3_to_float"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float3_to_int",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float3_to_int"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float3_to_int2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float3_to_int2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float3_to_int3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float3_to_int3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float3_to_float2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float3_to_float2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float3_to_color",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float3_to_color"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float3_to_float4",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float3_to_float4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float3_to_bool",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float3_to_bool"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_8 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float3_to_quaternion",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float3_to_quaternion"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_color_to_float",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_color_to_float"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float3", name: "luminance_coefficients_u", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_color_to_int",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_color_to_int"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float3", name: "luminance_coefficients_u", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_color_to_int2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_color_to_int2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_color_to_int3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_color_to_int3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_color_to_float2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_color_to_float2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_color_to_float3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_color_to_float3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_color_to_float4",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_color_to_float4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_color_to_bool",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_color_to_bool"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::PushConstant, slot: -1, type_name: "float3", name: "luminance_coefficients_u", extra: "" },
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_8 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4_to_float",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4_to_float"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4_to_int",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4_to_int"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4_to_int2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4_to_int2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4_to_int3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4_to_int3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4_to_float2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4_to_float2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4_to_float3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4_to_float3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4_to_color",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4_to_color"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4_to_bool",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4_to_bool"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_8 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4_to_quaternion",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4_to_quaternion"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_bool_to_float",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_bool_to_float"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_bool_to_int",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_bool_to_int"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_bool_to_int2",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_bool_to_int2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_bool_to_int3",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_bool_to_int3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "iimage2D", name: "output_img", extra: "format=SINT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_bool_to_float2",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_bool_to_float2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_bool_to_float3",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_bool_to_float3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_bool_to_color",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_bool_to_color"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_bool_to_float4",
        local_group_size: None,
        additional_infos: &["compositor_convert_int_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_bool_to_float4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_color_to_alpha",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_color_to_alpha"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_float4x4_to_quaternion",
        local_group_size: None,
        additional_infos: &["compositor_convert_float4x4_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_float4x4_to_quaternion"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_quaternion_to_float2",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_quaternion_to_float2"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_quaternion_to_float3",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_quaternion_to_float3"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_quaternion_to_float4",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_quaternion_to_float4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2D", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
        ],
    },
    ShaderCreateInfo {
        name: "compositor_convert_quaternion_to_float4x4",
        local_group_size: None,
        additional_infos: &["compositor_convert_float_shared"],
        defines: &[],
        compute_source: None,
        compute_function: Some("convert_quaternion_to_float4x4"),
        static_compilation: true,
        bindings: &[
            ResourceBinding { kind: BindingKind::Image, slot: 0, type_name: "image2DArray", name: "output_img", extra: "format=SFLOAT_16_16_16_16 access=write" },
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
        assert_eq!(CREATE_INFOS.len(), 85);
        assert_eq!(
            CREATE_INFOS.iter().filter(|i| i.static_compilation).count(),
            82
        );
        let mut names: Vec<&str> = create_info_names().collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), CREATE_INFOS.len());
        assert!(create_info("compositor_convert_float_shared").is_some());
        assert!(create_info("no_such_info").is_none());
        for info in CREATE_INFOS {
            for binding in info.bindings {
                assert!(!binding.name.is_empty());
                assert!(binding.slot >= -1);
            }
        }
    }
}
