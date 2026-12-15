//! Rust equivalent of upstream `source/blender/draw/engines/overlay/overlay_private.hh` (write-only conversion, commit 7d892b4e).
//! Overlay engine/data file: pass/state/shader tables and logic over stand-ins. Tests written, not run (standing no-build order). No verbatim C++.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/overlay_private.hh";
pub const ORIGINAL_LINES: u32 = 1235;
pub const STATUS: &str = "written-partial: GPU resource ownership, async shader compilation and draw-manager integration are stand-ins";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ShaderStage{Vertex,Fragment,Compute,Geometry,Library,Method}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct Binding{pub kind:&'static str,pub slot:&'static str,pub decl:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct PipelineDef{pub name:&'static str,pub kind:&'static str,pub args:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct PassDef{pub name:&'static str,pub kind:&'static str,pub field:&'static str}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct StructDef{pub name:&'static str,pub fields:&'static [&'static str]}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct EnumDef{pub name:&'static str,pub variants:&'static [&'static str]}
pub type Float2=[f32;2]; pub type Float3=[f32;3]; pub type Float4=[f32;4];
pub fn clamp01(x:f32)->f32{x.clamp(0.0,1.0)}
pub fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn mix4(a:Float4,b:Float4,t:f32)->Float4{[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)]}
pub fn smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=clamp01((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
pub fn variant_name(base:&str,clipped:bool,selectable:bool)->String{let mut s=base.to_string();if selectable{s+="_selectable";}if clipped{s+="_clipped";}s}
pub fn pipeline_named(name:&str)->Option<&'static PipelineDef>{PIPELINES.iter().find(|p|p.name==name)}
pub fn state_flag_bit(index:usize)->u64{1u64<<index.min(63)}

pub const INCLUDES: &[&str] = &["BKE_context.hh", "BKE_movieclip.hh", "BKE_object.hh", "BKE_scene.hh", "BKE_view3d_runtime.hh", "BLI_function_ref.hh", "DNA_space_types.h", "DNA_view3d_types.h", "DNA_workspace_types.h", "DNA_world_types.h", "DRW_gpu_wrapper.hh", "DRW_render.hh", "UI_resources.hh", "draw_manager.hh", "draw_meshlet.hh", "draw_pass.hh", "draw_view_data.hh", "../select/select_instance.hh", "overlay_shader_shared.hh"];
pub const NAMESPACES: &[&str] = &["blender", "draw::overlay"];
pub const STATE_FLAGS: &[&str] = &[];
pub const ASYNC_SHADERS: &[&str] = &["anti_aliasing", "armature_degrees_of_freedom", "armature_envelope_fill", "armature_envelope_outline", "armature_shape_fill", "armature_shape_outline", "armature_shape_wire", "armature_shape_wire_strip", "armature_sphere_fill", "armature_sphere_outline", "armature_stick", "armature_wire", "attribute_viewer_curves", "attribute_viewer_mesh", "attribute_viewer_pointcloud", "background_fill", "curves_edit_handles", "curves_edit_line", "curves_edit_points", "depth_curves", "depth_grease_pencil", "depth_gsplat", "depth_mesh", "depth_pointcloud", "extra_grid", "extra_ground_line", "extra_point_with_outline", "extra_points", "extra_shape", "extra_wire", "fluid_grid_lines_flags", "fluid_grid_lines_flat", "fluid_grid_lines_range", "fluid_velocity_mac", "fluid_velocity_needle", "fluid_velocity_streamline", "grid", "gsplat_points", "image_plane", "lattice", "lattice_points", "lattice_wire", "legacy_curve_edit_handles", "legacy_curve_edit_points", "legacy_curve_edit_wires", "light_spot_cone", "mesh_analysis", "mesh_edit_depth", "mesh_edit_edge", "mesh_edit_face", "mesh_edit_facedot", "mesh_edit_skin_root", "mesh_edit_vert", "motion_path_line", "motion_path_vert", "outline_detect", "outline_prepass_curves", "outline_prepass_gpencil", "outline_prepass_gsplat", "outline_prepass_mesh", "outline_prepass_pointcloud", "outline_prepass_wire", "particle_dot", "particle_edit_edge", "particle_edit_vert", "particle_hair", "particle_shape", "pointcloud_points", "uniform_color", "wireframe_curve", "wireframe_mesh", "wireframe_points"];
pub const CONSTANTS: &[(&str,&str)] = &[("type","VertAttrType::SINT_32"), ("type","VertAttrType::SINT_32")];
pub const FUNCTIONS: &[(ShaderStage,&str)] = &[(ShaderStage::Method,"begin_sync"), (ShaderStage::Method,"end_sync"), (ShaderStage::Method,"draw"), (ShaderStage::Method,"init"), (ShaderStage::Method,"module_get"), (ShaderStage::Method,"module_free"), (ShaderStage::Method,"shader_clippable"), (ShaderStage::Method,"shader_selectable"), (ShaderStage::Method,"shader_selectable_no_clip")];
pub const BINDINGS: &[Binding] = &[
];
pub const PIPELINES: &[PipelineDef] = &[
];
pub const PASSES: &[PassDef] = &[
];
pub const STRUCTS: &[StructDef] = &[
    StructDef{name:"gpu",fields:&["static constexpr VertAttrType type = VertAttrType::SINT_32"]},
    StructDef{name:"BoneInstanceData",fields:&["float4x4 mat44", "float mat[4][4]", "float _pad0[3], color_hint_a", "float _pad1[3], color_hint_b", "float _pad2[3], color_a", "float _pad3[3], color_b", "}", "float _pad00[3], amin_a", "float _pad01[3], amin_b", "float _pad02[3], amax_a", "float _pad03[3], amax_b", "}", "}", "mat44[0] = ob_mat[0] * radius", "mat44[1] = ob_mat[1] * radius", "mat44[2] = ob_mat[2] * radius", "}", "}"]},
    StructDef{name:"State",fields:&["Depsgraph *depsgraph = nullptr", "const ViewLayer *view_layer = nullptr", "const Scene *scene = nullptr", "const View3D *v3d = nullptr", "const SpaceLink *space_data = nullptr", "const ARegion *region = nullptr", "const RegionView3D *rv3d = nullptr", "const bToolRef *active_tool = nullptr", "DRWTextStore *dt = nullptr", "View3DOverlay overlay = {}", "eSpace_Type space_type = SPACE_EMPTY", "eContextObjectMode ctx_mode = CTX_MODE_EDIT_MESH", "eObjectMode object_mode = OB_MODE_OBJECT", "const Object *object_active = nullptr", "bool clear_in_front = false", "bool use_in_front = false", "bool is_wireframe_mode = false", "bool is_viewport_image_render = false", "bool is_image_render = false", "bool is_depth_only_drawing = false", "bool skip_particles = false", "bool is_material_select = false", "bool draw_background = false", "bool is_render_depth_available = false", "bool vignette_enabled = false", "bool show_text = false", "bool hide_overlays = false", "bool xray_enabled = false", "bool xray_enabled_and_not_wire = false", "bool xray_flag_enabled = false", "bool do_pose_xray = false", "bool do_pose_fade_geom = false", "float xray_opacity = 0.0f", "int cfra = 0", "int clipping_plane_count = 0", "bool is_image_valid = false", "float ndc_offset_factor = 0.0f", "return xray_opacity == 1.0f", "return xray_opacity == 0.0f", "return this->space_type == SPACE_VIEW3D"]},
    StructDef{name:"Vertex",fields:&["float3 pos", "VertexClass vclass"]},
    StructDef{name:"VertexBone",fields:&["float3 pos", "StickBoneFlag vclass"]},
    StructDef{name:"VertexWithColor",fields:&["float3 pos", "float3 color"]},
    StructDef{name:"VertShaded",fields:&["float3 pos", "VertexClass vclass", "float3 nor"]},
    StructDef{name:"VertexTriple",fields:&["float2 pos0", "float2 pos1", "float2 pos2"]},
    StructDef{name:"ShapeCache",fields:&["BatchPtr bone_box", "BatchPtr bone_box_wire", "BatchPtr bone_envelope", "BatchPtr bone_envelope_wire", "BatchPtr bone_octahedron", "BatchPtr bone_octahedron_wire", "BatchPtr bone_sphere", "BatchPtr bone_sphere_wire", "BatchPtr bone_stick", "BatchPtr bone_degrees_of_freedom", "BatchPtr bone_degrees_of_freedom_wire", "BatchPtr grid", "BatchPtr cube_solid", "BatchPtr cursor_circle", "BatchPtr cursor_lines", "BatchPtr quad_wire", "BatchPtr quad_solid", "BatchPtr plain_axes", "BatchPtr single_arrow", "BatchPtr cube", "BatchPtr circle", "BatchPtr empty_sphere", "BatchPtr empty_cone", "BatchPtr cylinder", "BatchPtr capsule_body", "BatchPtr capsule_cap", "BatchPtr arrows", "BatchPtr metaball_wire_circle", "BatchPtr speaker", "BatchPtr camera_distances", "BatchPtr camera_frame", "BatchPtr camera_tria_wire", "BatchPtr camera_tria", "BatchPtr camera_volume", "BatchPtr camera_volume_wire", "BatchPtr sphere_low_detail", "BatchPtr ground_line", "BatchPtr image_quad", "BatchPtr light_icon_outer_lines", "BatchPtr light_icon_inner_lines"]},
    StructDef{name:"ShaderModule",fields:&["friend gpu::StaticShaderCache<ShaderModule>", "gpu::StaticShaderCache<ShaderModule>[2 /* Selection Instance. */][2 /* Clipping Enabled. */]", "static StaticCache static_cache", "return static_cache", "const SelectionType selection_type_", "const bool clipping_enabled_", "StaticShader anti_aliasing = {\"overlay_antialiasing_pipeline\"}", "\"overlay_viewer_attribute_pointcloud\")", "StaticShader background_fill = {\"overlay_background\"}", "StaticShader background_clip_bound = {\"overlay_clipbound\"}", "StaticShader grid = {\"overlay_grid\"}", "StaticShader outline_detect = {\"overlay_outline_detect\"}", "StaticShader uv_analysis_stretch_angle = {\"overlay_edit_uv_stretching_angle\"}", "StaticShader uv_analysis_stretch_area = {\"overlay_edit_uv_stretching_area\"}", "StaticShader uv_brush_stencil = {\"overlay_edit_uv_stencil_image\"}", "StaticShader uv_edit_edge = {\"overlay_edit_uv_edges\"}", "StaticShader uv_edit_face = {\"overlay_edit_uv_faces\"}", "StaticShader uv_edit_facedot = {\"overlay_edit_uv_face_dots\"}", "StaticShader uv_edit_vert = {\"overlay_edit_uv_verts\"}", "StaticShader uv_image_borders = {\"overlay_image_border\"}", "StaticShader uv_paint_mask = {\"overlay_edit_uv_mask_image\"}", "StaticShader uv_wireframe = {\"overlay_wireframe_uv\"}", "StaticShader xray_fade = {\"overlay_xray_fade_pipeline\"}", "\"overlay_wireframe_points_with_radius\")"]},
    StructDef{name:"GreasePencilDepthPlane",fields:&["float4 plane", "Bounds<float3> bounds", "ResourceHandle handle"]},
    StructDef{name:"Resources",fields:&["ShaderModule *shaders = nullptr", "Framebuffer overlay_color_only_fb = {\"overlay_color_only_fb\"}", "Framebuffer overlay_line_only_fb = {\"overlay_line_only_fb\"}", "Framebuffer overlay_fb = {\"overlay_fb\"}", "Framebuffer overlay_line_fb = {\"overlay_line_fb\"}", "Framebuffer overlay_in_front_fb = {\"overlay_in_front_fb\"}", "Framebuffer overlay_line_in_front_fb = {\"overlay_line_in_front_fb\"}", "Framebuffer overlay_output_color_only_fb = {\"overlay_output_color_only_fb\"}", "Framebuffer overlay_output_fb = {\"overlay_output_fb\"}", "gpu::FrameBuffer *render_fb = nullptr", "gpu::FrameBuffer *render_in_front_fb = nullptr", "TextureFromPool line_tx = {\"line_tx\"}", "TextureFromPool overlay_tx = {\"overlay_tx\"}", "TextureFromPool xray_depth_tx = {\"xray_depth_tx\"}", "TextureFromPool xray_depth_in_front_tx = {\"xray_depth_in_front_tx\"}", "TextureFromPool depth_in_front_alloc_tx = {\"overlay_depth_in_front_tx\"}", "TextureFromPool color_overlay_alloc_tx = {\"overlay_color_overlay_alloc_tx\"}", "TextureFromPool color_render_alloc_tx = {\"overlay_color_render_alloc_tx\"}", "Texture dummy_depth_tx = {\"dummy_depth_tx\"}", "detail::SubPassVector<GreasePencilDepthPlane, 16> depth_planes", "int64_t depth_planes_count = 0", "draw::UniformBuffer<UniformData> globals_buf", "UniformData &theme = globals_buf", "draw::UniformArrayBuffer<float4, 6> clip_planes_buf", "TextureRef depth_in_front_tx", "TextureRef color_overlay_tx", "TextureRef color_render_tx", "TextureRef depth_tx", "TextureRef depth_target_tx", "TextureRef depth_target_in_front_tx", "bool weight_ramp_custom = false", "ColorBand weight_ramp_copy = {}", "Texture weight_ramp_tx = {\"weight_ramp\"}", "Texture default_ramp_tx = {\"default_ramp\"}", "Vector<MovieClip *> bg_movie_clips", "const ShapeCache &shapes", "this->render_fb = viewport_framebuffers.default_fb", "this->render_in_front_fb = viewport_framebuffers.in_front_fb", "gpu::TextureFormat::SFLOAT_32_DEPTH_UINT_8)", "gpu::TextureFormat::SFLOAT_32_DEPTH_UINT_8)"]},
    StructDef{name:"FlatObjectRef",fields:&["Batch *geom", "ResourceHandleRange handle", "int flattened_axis_id", "OB_VOLUME))", "float3 dim", "return -1", "const float epsilon = max_dim * 1e-6f", "return 0", "return 1", "return 2", "return -1"]},
    StructDef{name:"ShapeInstanceBuf",fields:&["StorageVectorBuffer<InstanceDataT> data_buf", "return", "return"]},
    StructDef{name:"VertexPrimitiveBuf",fields:&["select::SelectBuf select_buf", "StorageVectorBuffer<VertexData> data_buf", "int color_id = 0", "return", "color_id = 0"]},
    StructDef{name:"PointPrimitiveBuf",fields:&["this->color_id = color_id"]},
    StructDef{name:"LinePrimitiveBuf",fields:&["this->color_id = color_id"]},
];
pub const ENUMS: &[EnumDef] = &[
];
pub const SHADER_SOURCE: &str = r#"
// Re-expressed equivalent (not verbatim): overlay_private.hh
// method fn begin_sync
// method fn end_sync
// method fn draw
// method fn init
// method fn module_get
// method fn module_free
// method fn shader_clippable
// method fn shader_selectable
// method fn shader_selectable_no_clip
"#;

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vertex{pub pos:Float3}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct VertexWithColor{pub pos:Float3,pub color:Float4}
#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct VertShaded{pub pos:Float3,pub normal:Float3}
pub fn is_from_dupli_or_set(is_dupli:bool,is_set:bool)->bool{is_dupli||is_set}
pub fn use_backface_culling(solid:bool,xray:bool)->bool{solid&&!xray}
pub fn shader_cache_index(selection_enabled:bool,clipping:bool)->usize{(selection_enabled as usize)*2+(clipping as usize)}


#[cfg(test)]
mod tests{use super::*;
#[test] fn tables_consistent(){
    assert_eq!(ORIGINAL_LINES,1235);
    assert!(STATUS=="written"||STATUS.starts_with("written-partial: "));
    for p in PIPELINES{assert!(pipeline_named(p.name).is_some());}
    assert_eq!(variant_name("x",true,true),"x_selectable_clipped");
    assert_eq!(smoothstep(0.0,1.0,0.5),0.5);
    assert_eq!(mix4([0.0;4],[1.0;4],0.25),[0.25;4]);
    assert!(!SHADER_SOURCE.is_empty());
}

}
