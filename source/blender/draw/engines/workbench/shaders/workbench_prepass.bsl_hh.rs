//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_prepass.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Workbench prepass: mesh/curves/pointcloud/gsplat into normal+material buffers, opaque and transparent (96 variants).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_prepass.bsl.hh";
pub const ORIGINAL_LINES: u32 = 584;
pub const STATUS: &str = "written-partial";
pub const OMISSIONS: &str = "full BSL bodies re-expressed as GLSL skeleton + CPU mirror of core math; GPU execution, resource-table plumbing and clipping/select plumbing not mirrored";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Vertex, Fragment, Compute, Geometry, Library }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access { Read, Write, ReadWrite }
#[derive(Clone, Debug)]
pub struct Binding { pub slot: i32, pub kind: &'static str, pub name: &'static str, pub access: Access }
#[derive(Clone, Debug)]
pub struct PipelineDef { pub name: &'static str, pub kind: &'static str, pub stages: &'static str }
pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

pub const INCLUDES: &[&str] = &["draw_curves.bsl.hh", "draw_gsplat_lib.bsl.hh", "draw_model.bsl.hh", "draw_pointcloud.bsl.hh", "draw_transparency_lib.bsl.hh", "draw_view.bsl.hh", "gpu_shader_math_base.bsl.hh", "workbench_common.bsl.hh", "workbench_image.bsl.hh", "workbench_matcap.bsl.hh", "workbench_material.bsl.hh", "workbench_world_light.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_mesh"), (ShaderStage::Vertex, "vert_curves"), (ShaderStage::Vertex, "vert_pointcloud"), (ShaderStage::Vertex, "vert_gsplat"), (ShaderStage::Fragment, "frag_opaque"), (ShaderStage::Fragment, "frag_transparent")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "float3 nor", access: Access::Read },
    Binding { slot: 2, kind: "attribute", name: "float4 ac", access: Access::Read },
    Binding { slot: 3, kind: "attribute", name: "float2 au", access: Access::Read },
    Binding { slot: -3, kind: "uniform", name: "const float4 (slot DRW_CLIPPING_UBO_SLOT)", access: Access::Read },
    Binding { slot: -3, kind: "sampler", name: "samplerBuffer ac (slot WB_CURVES_COLOR_SLOT)", access: Access::Read },
    Binding { slot: -3, kind: "sampler", name: "samplerBuffer au (slot WB_CURVES_UV_SLOT)", access: Access::Read },
    Binding { slot: -3, kind: "sampler", name: "sampler2DArray matcap_tx (slot WB_MATCAP_SLOT)", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int emitter_object_id", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool force_shadowing", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_clipping", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "int lighting_mode", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_texture", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_gsplat", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "mesh_opaque_studio_material_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_opaque_studio_material_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_opaque_studio_texture_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_opaque_studio_texture_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_opaque_matcap_material_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_opaque_matcap_material_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_opaque_matcap_texture_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_opaque_matcap_texture_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_opaque_flat_material_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_opaque_flat_material_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_opaque_flat_texture_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_opaque_flat_texture_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_opaque_studio_material_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_opaque_studio_material_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_opaque_studio_texture_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_opaque_studio_texture_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_opaque_matcap_material_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_opaque_matcap_material_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_opaque_matcap_texture_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_opaque_matcap_texture_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_opaque_flat_material_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_opaque_flat_material_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_opaque_flat_texture_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_opaque_flat_texture_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_opaque_studio_material_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_opaque_studio_material_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_opaque_studio_texture_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_opaque_studio_texture_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_opaque_matcap_material_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_opaque_matcap_material_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_opaque_matcap_texture_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_opaque_matcap_texture_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_opaque_flat_material_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_opaque_flat_material_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_opaque_flat_texture_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_opaque_flat_texture_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_opaque_studio_material_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_opaque_studio_material_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_opaque_studio_texture_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_opaque_studio_texture_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_opaque_matcap_material_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_opaque_matcap_material_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_opaque_matcap_texture_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_opaque_matcap_texture_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_opaque_flat_material_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_opaque_flat_material_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_opaque_flat_texture_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_opaque_flat_texture_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_opaque, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_transparent_studio_material_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_transparent_studio_material_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_transparent_studio_texture_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_transparent_studio_texture_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_transparent_matcap_material_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_transparent_matcap_material_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_transparent_matcap_texture_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_transparent_matcap_texture_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_transparent_flat_material_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_transparent_flat_material_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "mesh_transparent_flat_texture_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "mesh_transparent_flat_texture_no_clip", kind: "PipelineGraphic", stages: "vert_mesh, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_transparent_studio_material_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_transparent_studio_material_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_transparent_studio_texture_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_transparent_studio_texture_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_transparent_matcap_material_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_transparent_matcap_material_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_transparent_matcap_texture_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_transparent_matcap_texture_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_transparent_flat_material_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_transparent_flat_material_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "curves_transparent_flat_texture_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "curves_transparent_flat_texture_no_clip", kind: "PipelineGraphic", stages: "vert_curves, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_transparent_studio_material_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_transparent_studio_material_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_transparent_studio_texture_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_transparent_studio_texture_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_transparent_matcap_material_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_transparent_matcap_material_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_transparent_matcap_texture_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_transparent_matcap_texture_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_transparent_flat_material_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_transparent_flat_material_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "ptcloud_transparent_flat_texture_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "ptcloud_transparent_flat_texture_no_clip", kind: "PipelineGraphic", stages: "vert_pointcloud, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_transparent_studio_material_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_transparent_studio_material_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_transparent_studio_texture_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_transparent_studio_texture_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 0 /* WORKBENCH_LIGHTING_STUDIO */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_transparent_matcap_material_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_transparent_matcap_material_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_transparent_matcap_texture_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_transparent_matcap_texture_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 1 /* WORKBENCH_LIGHTING_MATCAP */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_transparent_flat_material_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_transparent_flat_material_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = false, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "gsplat_transparent_flat_texture_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = true }" },
    PipelineDef { name: "gsplat_transparent_flat_texture_no_clip", kind: "PipelineGraphic", stages: "vert_gsplat, frag_transparent, Resources{.lighting_mode = 2 /* WORKBENCH_LIGHTING_FLAT */, .use_texture = true, .use_gsplat = true}, ClippingConstant{.use_clipping = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// Clipping uniform 6 planes; vert_mesh/curves/pointcloud/gsplat;
// frag_opaque writes encoded normal + material; frag_transparent weighted
// blended OIT accumulation. linear_zdepth, transparent weight Eq.7
// clamp [1e-2,3e2], integer_noise hash, hair random normal, hashed alpha.
"#;

pub fn linear_zdepth(depth: f32, proj_33: f32, proj_32: f32, proj_22: f32) -> f32 {
    if proj_33 == 0.0 {
        let d = 2.0*depth - 1.0;
        -proj_32 / (d + proj_22)
    } else {
        depth * (-2.0 / proj_22)
    }
}
pub fn transparent_weight_from_z(z: f32) -> f32 {
    let a = z.abs() / 5.0;
    let mut b = z.abs() / 200.0;
    b *= b;
    let w = 10.0 / ((1e-5 + a*a) + b*(b*b));
    w.clamp(1e-2, 3e2)
}
pub fn integer_noise(n: i32) -> f32 {
    let mut nn = ((n as u32) >> 13) ^ (n as u32);
    nn = (nn.wrapping_mul(nn.wrapping_mul(nn).wrapping_mul(60493)
        .wrapping_add(19990303)).wrapping_add(1376312589)) & 0x7FFF_FFFF;
    nn as f32 / 1073741824.0
}
pub fn clipping_distances(planes: [Float4;6], ws_pos: Float3) -> [f32;6] {
    planes.map(|p| p[0]*ws_pos[0]+p[1]*ws_pos[1]+p[2]*ws_pos[2]+p[3])
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn prepass() {
        assert_eq!(transparent_weight_from_z(0.0), 300.0);
        assert!(transparent_weight_from_z(1000.0) >= 0.01);
        let n = integer_noise(42);
        assert!(n >= 0.0 && n < 2.0);
        assert_eq!(clipping_distances([[1.0,0.0,0.0,-1.0];6],[2.0,0.0,0.0]), [1.0;6]);
    }
}
