//! Rust mirror of Blender's `source/blender/gpu/CMakeLists.txt`: the
//! build description of the GPU library. The file lists are kept as data
//! (they are the substance of the original), and the conditional logic —
//! which backends, definitions, shader sets and test suites a given
//! configuration selects — is expressed as pure functions over an
//! [`Options`] value instead of CMake variables.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 996;
pub const STATUS: &str = "written";

/// Include directories for the GPU library (`PUBLIC .` first).
pub const INC: &[&str] = &[
    "PUBLIC",
    ".",
    "dummy",
    "intern",
    "metal",
    "opengl",
    "shader_tool",
    "vulkan",
    "../makesrna",
    "../editors/include",
    "../compositor/shaders/infos",
    "../draw/engines/eevee",
    "../draw/engines/gpencil",
    "../draw/engines/select",
    "../draw/engines/workbench",
    "../draw/engines/workbench/shaders/infos",
    "../draw/intern",
    "../draw/intern/shaders",
    "metal/kernels",
    "vulkan/shaders",
    "shaders/infos",
    "shaders/common",
    "shaders/compat",
    "shaders/python",
    "shaders",
    "../../../intern/ghost",
    "../../../intern/mantaflow/extern",
    "../../../intern/opensubdiv",
];

/// Backend-independent sources and public/private headers.
pub const SRC: &[&str] = &[
    "intern/gpu_batch.cc",
    "intern/gpu_batch_presets.cc",
    "intern/gpu_batch_utils.cc",
    "intern/gpu_capabilities.cc",
    "intern/gpu_codegen.cc",
    "intern/gpu_compute.cc",
    "intern/gpu_context.cc",
    "intern/gpu_debug.cc",
    "intern/gpu_framebuffer.cc",
    "intern/gpu_immediate.cc",
    "intern/gpu_immediate_util.cc",
    "intern/gpu_index_buffer.cc",
    "intern/gpu_init_exit.cc",
    "intern/gpu_material.cc",
    "intern/gpu_matrix.cc",
    "intern/gpu_node_graph.cc",
    "intern/gpu_pass.cc",
    "intern/gpu_platform.cc",
    "intern/gpu_query.cc",
    "intern/gpu_ray_tracing.cc",
    "intern/gpu_select.cc",
    "intern/gpu_select_next.cc",
    "intern/gpu_select_pick.cc",
    "intern/gpu_select_sample_query.cc",
    "intern/gpu_shader.cc",
    "intern/gpu_shader_builtin.cc",
    "intern/gpu_shader_create_info.cc",
    "intern/gpu_shader_dependency.cc",
    "intern/gpu_shader_interface.cc",
    "intern/gpu_shader_log.cc",
    "intern/gpu_shader_preprocessor.cc",
    "intern/gpu_state.cc",
    "intern/gpu_storage_buffer.cc",
    "intern/gpu_texture.cc",
    "intern/gpu_texture_mipmap.cc",
    "intern/gpu_texture_pool.cc",
    "intern/gpu_uniform_buffer.cc",
    "intern/gpu_validation.cc",
    "intern/gpu_vertex_buffer.cc",
    "intern/gpu_vertex_format.cc",
    "intern/gpu_vertex_format_normals.cc",
    "intern/gpu_viewport.cc",
    "intern/gpu_work_in_flight.cc",
    "intern/gpu_worker.cc",
    "shader_tool/ast.cc",
    "shader_tool/attribute.cc",
    "shader_tool/enum.cc",
    "shader_tool/flow_control.cc",
    "shader_tool/function.cc",
    "shader_tool/grammar.cc",
    "shader_tool/intermediate.cc",
    "shader_tool/metadata.cc",
    "shader_tool/namespace.cc",
    "shader_tool/preprocessor.cc",
    "shader_tool/processor.cc",
    "shader_tool/resource_table.cc",
    "shader_tool/string.cc",
    "shader_tool/struct.cc",
    "shader_tool/template.cc",
    "shader_tool/union.cc",
    "shader_tool/lexit/lexit.cc",
    "shader_tool/bsl/codegen.cc",
    "shader_tool/bsl/constructor.cc",
    "shader_tool/bsl/grammar.cc",
    "shader_tool/bsl/operator.cc",
    "shader_tool/bsl/resource.cc",
    "shader_tool/bsl/symbol.cc",
    "shader_tool/bsl/symbol_class.cc",
    "shader_tool/bsl/symbol_function.cc",
    "shader_tool/bsl/symbol_scope.cc",
    "shader_tool/bsl/symbol_table.cc",
    "shader_tool/bsl/symbol_template.cc",
    "shader_tool/bsl/symbol_variable.cc",
    "shader_tool/bsl/type_checker.cc",
    "GPU_attribute_convert.hh",
    "GPU_batch.hh",
    "GPU_batch_presets.hh",
    "GPU_batch_utils.hh",
    "GPU_capabilities.hh",
    "GPU_common.hh",
    "GPU_common_types.hh",
    "GPU_compilation_subprocess.hh",
    "GPU_compute.hh",
    "GPU_context.hh",
    "GPU_debug.hh",
    "GPU_format.hh",
    "GPU_framebuffer.hh",
    "GPU_immediate.hh",
    "GPU_immediate_util.hh",
    "GPU_index_buffer.hh",
    "GPU_init_exit.hh",
    "GPU_material.hh",
    "GPU_matrix.hh",
    "GPU_pass.hh",
    "GPU_platform.hh",
    "GPU_platform_backend_enum.h",
    "GPU_primitive.hh",
    "GPU_ray_tracing.hh",
    "GPU_select.hh",
    "GPU_shader.hh",
    "GPU_shader_builtin.hh",
    "GPU_shader_shared.hh",
    "GPU_state.hh",
    "GPU_storage_buffer.hh",
    "GPU_texture.hh",
    "GPU_texture_pool.hh",
    "GPU_uniform_buffer.hh",
    "GPU_vertex_buffer.hh",
    "GPU_vertex_format.hh",
    "GPU_viewport.hh",
    "GPU_work_in_flight.hh",
    "GPU_worker.hh",
    "intern/gpu_backend.hh",
    "intern/gpu_capabilities_private.hh",
    "intern/gpu_codegen.hh",
    "intern/gpu_context_private.hh",
    "intern/gpu_debug_private.hh",
    "intern/gpu_framebuffer_private.hh",
    "intern/gpu_immediate_private.hh",
    "intern/gpu_material_library.hh",
    "intern/gpu_matrix_private.hh",
    "intern/gpu_node_graph.hh",
    "intern/gpu_platform_private.hh",
    "intern/gpu_private.hh",
    "intern/gpu_profile_report.hh",
    "intern/gpu_query.hh",
    "intern/gpu_select_private.hh",
    "intern/gpu_shader_create_info.hh",
    "intern/gpu_shader_create_info_pipeline.hh",
    "intern/gpu_shader_create_info_private.hh",
    "intern/gpu_shader_dead_code_elimination.hh",
    "intern/gpu_shader_dependency_private.hh",
    "intern/gpu_shader_interface.hh",
    "intern/gpu_shader_metadata_private.hh",
    "intern/gpu_shader_private.hh",
    "intern/gpu_state_private.hh",
    "intern/gpu_storage_buffer_private.hh",
    "intern/gpu_texture_pool_private.hh",
    "intern/gpu_texture_private.hh",
    "intern/gpu_uniform_buffer_private.hh",
    "intern/gpu_validation.hh",
    "intern/gpu_vertex_format_private.hh",
    "dummy/dummy_backend.hh",
    "dummy/dummy_batch.hh",
    "dummy/dummy_context.hh",
    "dummy/dummy_framebuffer.hh",
    "dummy/dummy_vertex_buffer.hh",
    "shaders/compat/gpu_shader_compat.hh",
    "shaders/compat/gpu_shader_compat_cxx.hh",
    "shaders/compat/gpu_shader_cxx_attribute.hh",
    "shaders/compat/gpu_shader_cxx_builtin.hh",
    "shaders/compat/gpu_shader_cxx_global.hh",
    "shaders/compat/gpu_shader_cxx_image.hh",
    "shaders/compat/gpu_shader_cxx_matrix.hh",
    "shaders/compat/gpu_shader_cxx_sampler.hh",
    "shaders/compat/gpu_shader_cxx_string.hh",
    "shaders/compat/gpu_shader_cxx_vector.hh",
];

/// OpenGL backend sources, added when that backend is enabled.
pub const OPENGL_SRC: &[&str] = &[
    "opengl/gl_backend.cc",
    "opengl/gl_batch.cc",
    "opengl/gl_compilation_subprocess.cc",
    "opengl/gl_compute.cc",
    "opengl/gl_context.cc",
    "opengl/gl_debug.cc",
    "opengl/gl_framebuffer.cc",
    "opengl/gl_immediate.cc",
    "opengl/gl_index_buffer.cc",
    "opengl/gl_query.cc",
    "opengl/gl_shader.cc",
    "opengl/gl_shader_interface.cc",
    "opengl/gl_shader_log.cc",
    "opengl/gl_state.cc",
    "opengl/gl_storage_buffer.cc",
    "opengl/gl_texture.cc",
    "opengl/gl_texture_pool.cc",
    "opengl/gl_uniform_buffer.cc",
    "opengl/gl_vertex_array.cc",
    "opengl/gl_vertex_buffer.cc",
    "opengl/gl_work_in_flight.cc",
    "opengl/gl_backend.hh",
    "opengl/gl_batch.hh",
    "opengl/gl_compilation_subprocess.hh",
    "opengl/gl_compute.hh",
    "opengl/gl_context.hh",
    "opengl/gl_debug.hh",
    "opengl/gl_framebuffer.hh",
    "opengl/gl_immediate.hh",
    "opengl/gl_index_buffer.hh",
    "opengl/gl_primitive.hh",
    "opengl/gl_query.hh",
    "opengl/gl_shader.hh",
    "opengl/gl_shader_interface.hh",
    "opengl/gl_state.hh",
    "opengl/gl_storage_buffer.hh",
    "opengl/gl_texture.hh",
    "opengl/gl_texture_pool.hh",
    "opengl/gl_uniform_buffer.hh",
    "opengl/gl_vertex_array.hh",
    "opengl/gl_vertex_buffer.hh",
    "opengl/gl_work_in_flight.hh",
];

/// Vulkan backend sources, added when that backend is enabled.
pub const VULKAN_SRC: &[&str] = &[
    "vulkan/vk_backend.cc",
    "vulkan/vk_batch.cc",
    "vulkan/vk_buffer.cc",
    "vulkan/vk_buffer_pool.cc",
    "vulkan/vk_common.cc",
    "vulkan/vk_context.cc",
    "vulkan/vk_data_conversion.cc",
    "vulkan/vk_debug.cc",
    "vulkan/vk_descriptor_pools.cc",
    "vulkan/vk_descriptor_set.cc",
    "vulkan/vk_descriptor_set_layouts.cc",
    "vulkan/vk_device.cc",
    "vulkan/vk_device_submission.cc",
    "vulkan/vk_fence.cc",
    "vulkan/vk_framebuffer.cc",
    "vulkan/vk_image_view.cc",
    "vulkan/vk_immediate.cc",
    "vulkan/vk_index_buffer.cc",
    "vulkan/vk_memory_layout.cc",
    "vulkan/vk_memory_pool.cc",
    "vulkan/vk_pipeline_pool.cc",
    "vulkan/vk_pixel_buffer.cc",
    "vulkan/vk_push_constants.cc",
    "vulkan/vk_query.cc",
    "vulkan/vk_ray_tracing.cc",
    "vulkan/render_graph/nodes/vk_pipeline_data.cc",
    "vulkan/render_graph/vk_command_buffer_wrapper.cc",
    "vulkan/render_graph/vk_command_builder.cc",
    "vulkan/render_graph/vk_render_graph.cc",
    "vulkan/render_graph/vk_render_graph_links.cc",
    "vulkan/render_graph/vk_resource_access_info.cc",
    "vulkan/render_graph/vk_resource_state_tracker.cc",
    "vulkan/render_graph/vk_scheduler.cc",
    "vulkan/vk_resource_pool.cc",
    "vulkan/vk_sampler.cc",
    "vulkan/vk_samplers.cc",
    "vulkan/vk_shader.cc",
    "vulkan/vk_shader_compiler.cc",
    "vulkan/vk_shader_interface.cc",
    "vulkan/vk_shader_log.cc",
    "vulkan/vk_shader_module.cc",
    "vulkan/vk_staging_buffer.cc",
    "vulkan/vk_state_manager.cc",
    "vulkan/vk_storage_buffer.cc",
    "vulkan/vk_streaming_buffer.cc",
    "vulkan/vk_texture.cc",
    "vulkan/vk_texture_pool.cc",
    "vulkan/vk_to_string.cc",
    "vulkan/vk_uniform_buffer.cc",
    "vulkan/vk_vertex_attribute_object.cc",
    "vulkan/vk_vertex_attribute_object_cache.cc",
    "vulkan/vk_vertex_buffer.cc",
    "vulkan/vk_work_in_flight.cc",
    "vulkan/vk_backend.hh",
    "vulkan/vk_batch.hh",
    "vulkan/vk_buffer.hh",
    "vulkan/vk_buffer_pool.hh",
    "vulkan/vk_common.hh",
    "vulkan/vk_context.hh",
    "vulkan/vk_data_conversion.hh",
    "vulkan/vk_debug.hh",
    "vulkan/vk_descriptor_pools.hh",
    "vulkan/vk_descriptor_set.hh",
    "vulkan/vk_descriptor_set_layouts.hh",
    "vulkan/vk_device.hh",
    "vulkan/vk_fence.hh",
    "vulkan/vk_framebuffer.hh",
    "vulkan/vk_ghost_api.hh",
    "vulkan/vk_graphics_pipeline.hh",
    "vulkan/vk_image_view.hh",
    "vulkan/vk_immediate.hh",
    "vulkan/vk_index_buffer.hh",
    "vulkan/vk_memory.hh",
    "vulkan/vk_memory_layout.hh",
    "vulkan/vk_memory_pool.hh",
    "vulkan/vk_pipeline_pool.hh",
    "vulkan/vk_pixel_buffer.hh",
    "vulkan/vk_push_constants.hh",
    "vulkan/vk_query.hh",
    "vulkan/vk_ray_tracing.hh",
    "vulkan/render_graph/nodes/vk_begin_query_node.hh",
    "vulkan/render_graph/nodes/vk_begin_rendering_node.hh",
    "vulkan/render_graph/nodes/vk_blit_image_node.hh",
    "vulkan/render_graph/nodes/vk_build_acceleration_structure_node.hh",
    "vulkan/render_graph/nodes/vk_clear_attachments_node.hh",
    "vulkan/render_graph/nodes/vk_clear_color_image_node.hh",
    "vulkan/render_graph/nodes/vk_clear_depth_stencil_image_node.hh",
    "vulkan/render_graph/nodes/vk_copy_buffer_node.hh",
    "vulkan/render_graph/nodes/vk_copy_buffer_to_image_node.hh",
    "vulkan/render_graph/nodes/vk_copy_image_node.hh",
    "vulkan/render_graph/nodes/vk_copy_image_to_buffer_node.hh",
    "vulkan/render_graph/nodes/vk_dispatch_indirect_node.hh",
    "vulkan/render_graph/nodes/vk_dispatch_node.hh",
    "vulkan/render_graph/nodes/vk_draw_indexed_indirect_node.hh",
    "vulkan/render_graph/nodes/vk_draw_indexed_node.hh",
    "vulkan/render_graph/nodes/vk_draw_indirect_node.hh",
    "vulkan/render_graph/nodes/vk_draw_node.hh",
    "vulkan/render_graph/nodes/vk_end_query_node.hh",
    "vulkan/render_graph/nodes/vk_end_rendering_node.hh",
    "vulkan/render_graph/nodes/vk_fill_buffer_node.hh",
    "vulkan/render_graph/nodes/vk_node_info.hh",
    "vulkan/render_graph/nodes/vk_pipeline_data.hh",
    "vulkan/render_graph/nodes/vk_reset_query_pool_node.hh",
    "vulkan/render_graph/nodes/vk_synchronization_node.hh",
    "vulkan/render_graph/nodes/vk_synchronize_readback_node.hh",
    "vulkan/render_graph/nodes/vk_update_buffer_node.hh",
    "vulkan/render_graph/nodes/vk_update_mipmaps_node.hh",
    "vulkan/render_graph/vk_command_buffer_wrapper.hh",
    "vulkan/render_graph/vk_command_builder.hh",
    "vulkan/render_graph/vk_render_graph.hh",
    "vulkan/render_graph/vk_render_graph_links.hh",
    "vulkan/render_graph/vk_render_graph_node.hh",
    "vulkan/render_graph/vk_resource_access_info.hh",
    "vulkan/render_graph/vk_resource_state_tracker.hh",
    "vulkan/render_graph/vk_scheduler.hh",
    "vulkan/vk_resource_pool.hh",
    "vulkan/vk_sampler.hh",
    "vulkan/vk_samplers.hh",
    "vulkan/vk_shader.hh",
    "vulkan/vk_shader_compiler.hh",
    "vulkan/vk_shader_interface.hh",
    "vulkan/vk_shader_log.hh",
    "vulkan/vk_shader_module.hh",
    "vulkan/vk_staging_buffer.hh",
    "vulkan/vk_state_manager.hh",
    "vulkan/vk_storage_buffer.hh",
    "vulkan/vk_streaming_buffer.hh",
    "vulkan/vk_texture.hh",
    "vulkan/vk_texture_pool.hh",
    "vulkan/vk_to_string.hh",
    "vulkan/vk_uniform_buffer.hh",
    "vulkan/vk_vertex_attribute_object.hh",
    "vulkan/vk_vertex_attribute_object_cache.hh",
    "vulkan/vk_vertex_buffer.hh",
    "vulkan/vk_vertex_input_description.hh",
    "vulkan/vk_work_in_flight.hh",
];

/// Metal backend sources, added when that backend is enabled.
pub const METAL_SRC: &[&str] = &[
    "metal/mtl_backend.mm",
    "metal/mtl_batch.mm",
    "metal/mtl_command_buffer.mm",
    "metal/mtl_context.mm",
    "metal/mtl_debug.mm",
    "metal/mtl_framebuffer.mm",
    "metal/mtl_immediate.mm",
    "metal/mtl_index_buffer.mm",
    "metal/mtl_memory.mm",
    "metal/mtl_push_constant.cc",
    "metal/mtl_query.mm",
    "metal/mtl_ray_tracing.mm",
    "metal/mtl_shader.mm",
    "metal/mtl_shader_generate.cc",
    "metal/mtl_shader_interface.mm",
    "metal/mtl_shader_log.mm",
    "metal/mtl_state.mm",
    "metal/mtl_storage_buffer.mm",
    "metal/mtl_texture.mm",
    "metal/mtl_texture_pool.mm",
    "metal/mtl_texture_util.mm",
    "metal/mtl_uniform_buffer.mm",
    "metal/mtl_vertex_buffer.mm",
    "metal/mtl_work_in_flight.mm",
    "metal/mtl_backend.hh",
    "metal/mtl_batch.hh",
    "metal/mtl_capabilities.hh",
    "metal/mtl_command_buffer.hh",
    "metal/mtl_common.hh",
    "metal/mtl_context.hh",
    "metal/mtl_debug.hh",
    "metal/mtl_framebuffer.hh",
    "metal/mtl_immediate.hh",
    "metal/mtl_index_buffer.hh",
    "metal/mtl_memory.hh",
    "metal/mtl_primitive.hh",
    "metal/mtl_pso_descriptor_state.hh",
    "metal/mtl_push_constant.hh",
    "metal/mtl_query.hh",
    "metal/mtl_ray_tracing.hh",
    "metal/mtl_shader.hh",
    "metal/mtl_shader_generate.hh",
    "metal/mtl_shader_interface.hh",
    "metal/mtl_shader_interface_type.hh",
    "metal/mtl_shader_log.hh",
    "metal/mtl_shader_shared.hh",
    "metal/mtl_state.hh",
    "metal/mtl_storage_buffer.hh",
    "metal/mtl_texture.hh",
    "metal/mtl_texture_pool.hh",
    "metal/mtl_uniform_buffer.hh",
    "metal/mtl_vertex_buffer.hh",
    "metal/mtl_work_in_flight.hh",
];

/// Link libraries, with their CMake visibility keywords kept in order.
pub const LIB: &[&str] = &[
    "PRIVATE",
    "bf::blenkernel",
    "PRIVATE",
    "bf::blenlib",
    "PRIVATE",
    "bf::bmesh",
    "PRIVATE",
    "bf::dna",
    "PRIVATE",
    "bf::draw",
    "PRIVATE",
    "bf::imbuf",
    "PRIVATE",
    "bf::intern::clog",
    "PRIVATE",
    "bf::intern::guardedalloc",
    "PRIVATE",
    "bf::nodes",
    "PRIVATE",
    "bf::dependencies::opencolorio",
];

/// Shader sources converted to C arrays for every backend.
pub const GLSL_SRC: &[&str] = &[
    "GPU_shader_shared.hh",
    "shaders/infos/gpu_index_load_infos.hh",
    "shaders/infos/gpu_shader_fullscreen_infos.hh",
    "shaders/infos/gpu_shader_print_infos.hh",
    "shaders/infos/gpu_srgb_to_framebuffer_space_infos.hh",
    "shaders/gpu_shader_area_borders.bsl.hh",
    "shaders/gpu_shader_icon.bsl.hh",
    "shaders/gpu_shader_node_socket.bsl.hh",
    "shaders/gpu_shader_nodelink.bsl.hh",
    "shaders/gpu_shader_polyline.bsl.hh",
    "shaders/gpu_shader_update_mipmaps.bsl.hh",
    "shaders/gpu_shader_widget_base.bsl.hh",
    "shaders/gpu_shader_widget_shadow.bsl.hh",
    "shaders/gpu_shader_keyframe_shape.bsl.hh",
    "shaders/gpu_shader_text.bsl.hh",
    "shaders/gpu_shader_sequencer_scope.bsl.hh",
    "shaders/gpu_shader_sequencer_widget.bsl.hh",
    "shaders/gpu_shader_sequencer_zebra.bsl.hh",
    "shaders/gpu_shader_codegen_lib.bsl.hh",
    "shaders/python/gpu_shader_python_base.glsl",
    "shaders/python/gpu_shader_python_colorspace_lib.glsl",
    "shaders/python/gpu_shader_python_comp.glsl",
    "shaders/python/gpu_shader_python_frag.glsl",
    "shaders/python/gpu_shader_python_typedef_lib.glsl",
    "shaders/python/gpu_shader_python_vert.glsl",
    "shaders/gpu_shader_colorspace.bsl.hh",
    "shaders/gpu_shader_image.bsl.hh",
    "shaders/gpu_shader_simple.bsl.hh",
    "shaders/common/gpu_shader_attribute_load_lib.glsl",
    "shaders/common/gpu_shader_attribute_load.bsl.hh",
    "shaders/common/gpu_shader_bicubic_sampler.bsl.hh",
    "shaders/common/gpu_shader_debug_gradients.bsl.hh",
    "shaders/common/gpu_shader_fullscreen_vert.glsl",
    "shaders/common/gpu_shader_fullscreen.bsl.hh",
    "shaders/common/gpu_shader_index_load_lib.glsl",
    "shaders/common/gpu_shader_index_load.bsl.hh",
    "shaders/common/gpu_shader_index_range_lib.bsl.hh",
    "shaders/common/gpu_shader_math_angle.bsl.hh",
    "shaders/common/gpu_shader_math_axis_angle.bsl.hh",
    "shaders/common/gpu_shader_math_base.bsl.hh",
    "shaders/common/gpu_shader_math_constants.bsl.hh",
    "shaders/common/gpu_shader_math_euler.bsl.hh",
    "shaders/common/gpu_shader_math_fast.bsl.hh",
    "shaders/common/gpu_shader_math_matrix.bsl.hh",
    "shaders/common/gpu_shader_math_matrix_adjoint.bsl.hh",
    "shaders/common/gpu_shader_math_matrix_compare.bsl.hh",
    "shaders/common/gpu_shader_math_matrix_construct.bsl.hh",
    "shaders/common/gpu_shader_math_matrix_conversion.bsl.hh",
    "shaders/common/gpu_shader_math_matrix_interpolate.bsl.hh",
    "shaders/common/gpu_shader_math_matrix_normalize.bsl.hh",
    "shaders/common/gpu_shader_math_matrix_projection.bsl.hh",
    "shaders/common/gpu_shader_math_matrix_transform.bsl.hh",
    "shaders/common/gpu_shader_math_octahedral.bsl.hh",
    "shaders/common/gpu_shader_math_precise.bsl.hh",
    "shaders/common/gpu_shader_math_quaternion.bsl.hh",
    "shaders/common/gpu_shader_math_rotation.bsl.hh",
    "shaders/common/gpu_shader_math_rotation_conversion.bsl.hh",
    "shaders/common/gpu_shader_math_safe.bsl.hh",
    "shaders/common/gpu_shader_math_spherical_harmonics.bsl.hh",
    "shaders/common/gpu_shader_math_vector.bsl.hh",
    "shaders/common/gpu_shader_math_vector_compare.bsl.hh",
    "shaders/common/gpu_shader_math_vector_reduce.bsl.hh",
    "shaders/common/gpu_shader_math_vector_safe.bsl.hh",
    "shaders/common/gpu_shader_offset_indices_lib.glsl",
    "shaders/common/gpu_shader_print_lib.glsl",
    "shaders/common/gpu_shader_ray.bsl.hh",
    "shaders/common/gpu_shader_ray_utils.bsl.hh",
    "shaders/common/gpu_shader_sampling.bsl.hh",
    "shaders/common/gpu_shader_shared_exponent.bsl.hh",
    "shaders/common/gpu_shader_smaa_lib.glsl",
    "shaders/common/gpu_shader_smaa_lib.bsl.hh",
    "shaders/common/gpu_shader_test_lib.bsl.hh",
    "shaders/common/gpu_shader_tiled_image_lookup.bsl.hh",
    "shaders/common/gpu_shader_utildefines.bsl.hh",
    "shaders/nodes/gpu_shader_common_color_ramp.bsl.hh",
    "shaders/nodes/gpu_shader_common_color_utils.bsl.hh",
    "shaders/nodes/gpu_shader_common_curves.bsl.hh",
    "shaders/nodes/gpu_shader_common_hash.bsl.hh",
    "shaders/nodes/gpu_shader_common_math.bsl.hh",
    "shaders/nodes/gpu_shader_common_math_utils.bsl.hh",
    "shaders/nodes/gpu_shader_common_mix_rgb.bsl.hh",
    "shaders/material/gpu_shader_material_interface.bsl.hh",
    "shaders/material/gpu_shader_material_add_shader.bsl.hh",
    "shaders/material/gpu_shader_material_align_rotation_to_vector.bsl.hh",
    "shaders/material/gpu_shader_material_ambient_occlusion.bsl.hh",
    "shaders/material/gpu_shader_material_attribute.bsl.hh",
    "shaders/material/gpu_shader_material_axes_to_rotation.bsl.hh",
    "shaders/material/gpu_shader_material_axis_angle_to_rotation.bsl.hh",
    "shaders/material/gpu_shader_material_background.bsl.hh",
    "shaders/material/gpu_shader_material_bevel.bsl.hh",
    "shaders/material/gpu_shader_material_bit_math.bsl.hh",
    "shaders/material/gpu_shader_material_blackbody.bsl.hh",
    "shaders/material/gpu_shader_material_boolean_math.bsl.hh",
    "shaders/material/gpu_shader_material_bright_contrast.bsl.hh",
    "shaders/material/gpu_shader_material_bump.bsl.hh",
    "shaders/material/gpu_shader_material_camera.bsl.hh",
    "shaders/material/gpu_shader_material_clamp.bsl.hh",
    "shaders/material/gpu_shader_material_combine_color.bsl.hh",
    "shaders/material/gpu_shader_material_combine_transform.bsl.hh",
    "shaders/material/gpu_shader_material_combine_xyz.bsl.hh",
    "shaders/material/gpu_shader_material_compare.bsl.hh",
    "shaders/material/gpu_shader_material_diffuse.bsl.hh",
    "shaders/material/gpu_shader_material_displacement.bsl.hh",
    "shaders/material/gpu_shader_material_eevee_specular.bsl.hh",
    "shaders/material/gpu_shader_material_emission.bsl.hh",
    "shaders/material/gpu_shader_material_euler_to_rotation.bsl.hh",
    "shaders/material/gpu_shader_material_float_to_int.bsl.hh",
    "shaders/material/gpu_shader_material_fractal_noise.bsl.hh",
    "shaders/material/gpu_shader_material_fractal_voronoi.bsl.hh",
    "shaders/material/gpu_shader_material_fresnel.bsl.hh",
    "shaders/material/gpu_shader_material_gamma.bsl.hh",
    "shaders/material/gpu_shader_material_geometry.bsl.hh",
    "shaders/material/gpu_shader_material_get_vector_component.bsl.hh",
    "shaders/material/gpu_shader_material_glass.bsl.hh",
    "shaders/material/gpu_shader_material_glossy.bsl.hh",
    "shaders/material/gpu_shader_material_hair.bsl.hh",
    "shaders/material/gpu_shader_material_hair_info.bsl.hh",
    "shaders/material/gpu_shader_material_hash_value.bsl.hh",
    "shaders/material/gpu_shader_material_holdout.bsl.hh",
    "shaders/material/gpu_shader_material_hue_sat_val.bsl.hh",
    "shaders/material/gpu_shader_material_implicit_defaults.bsl.hh",
    "shaders/material/gpu_shader_material_integer_math.bsl.hh",
    "shaders/material/gpu_shader_material_invert.bsl.hh",
    "shaders/material/gpu_shader_material_invert_rotation.bsl.hh",
    "shaders/material/gpu_shader_material_layer_weight.bsl.hh",
    "shaders/material/gpu_shader_material_light_accumulation.bsl.hh",
    "shaders/material/gpu_shader_material_light_evaluation.bsl.hh",
    "shaders/material/gpu_shader_material_light_falloff.bsl.hh",
    "shaders/material/gpu_shader_material_light_info.bsl.hh",
    "shaders/material/gpu_shader_material_light_iter_internal.bsl.hh",
    "shaders/material/gpu_shader_material_light_path.bsl.hh",
    "shaders/material/gpu_shader_material_map_range.bsl.hh",
    "shaders/material/gpu_shader_material_mapping.bsl.hh",
    "shaders/material/gpu_shader_material_matrix_svd.bsl.hh",
    "shaders/material/gpu_shader_material_metallic.bsl.hh",
    "shaders/material/gpu_shader_material_mix_color.bsl.hh",
    "shaders/material/gpu_shader_material_mix_shader.bsl.hh",
    "shaders/material/gpu_shader_material_noise.bsl.hh",
    "shaders/material/gpu_shader_material_normal.bsl.hh",
    "shaders/material/gpu_shader_material_normal_map.bsl.hh",
    "shaders/material/gpu_shader_material_object_info.bsl.hh",
    "shaders/material/gpu_shader_material_open_pbr.bsl.hh",
    "shaders/material/gpu_shader_material_open_pbr_util.bsl.hh",
    "shaders/material/gpu_shader_material_output_aov.bsl.hh",
    "shaders/material/gpu_shader_material_output_material.bsl.hh",
    "shaders/material/gpu_shader_material_output_world.bsl.hh",
    "shaders/material/gpu_shader_material_particle_info.bsl.hh",
    "shaders/material/gpu_shader_material_point_info.bsl.hh",
    "shaders/material/gpu_shader_material_principled.bsl.hh",
    "shaders/material/gpu_shader_material_quaternion_to_rotation.bsl.hh",
    "shaders/material/gpu_shader_material_radial_tiling.bsl.hh",
    "shaders/material/gpu_shader_material_radial_tiling_shared.glsl",
    "shaders/material/gpu_shader_material_random_value.bsl.hh",
    "shaders/material/gpu_shader_material_ray_portal.bsl.hh",
    "shaders/material/gpu_shader_material_raycast.bsl.hh",
    "shaders/material/gpu_shader_material_refraction.bsl.hh",
    "shaders/material/gpu_shader_material_repeat_zone.bsl.hh",
    "shaders/material/gpu_shader_material_rgb_to_bw.bsl.hh",
    "shaders/material/gpu_shader_material_rotate_rotation.bsl.hh",
    "shaders/material/gpu_shader_material_rotate_vector.bsl.hh",
    "shaders/material/gpu_shader_material_rotation_to_axis_angle.bsl.hh",
    "shaders/material/gpu_shader_material_rotation_to_euler.bsl.hh",
    "shaders/material/gpu_shader_material_rotation_to_quaternion.bsl.hh",
    "shaders/material/gpu_shader_material_scene_time.bsl.hh",
    "shaders/material/gpu_shader_material_separate_color.bsl.hh",
    "shaders/material/gpu_shader_material_separate_transform.bsl.hh",
    "shaders/material/gpu_shader_material_separate_xyz.bsl.hh",
    "shaders/material/gpu_shader_material_set.bsl.hh",
    "shaders/material/gpu_shader_material_shader_to_rgba.bsl.hh",
    "shaders/material/gpu_shader_material_shadow_raycast.bsl.hh",
    "shaders/material/gpu_shader_material_sheen.bsl.hh",
    "shaders/material/gpu_shader_material_squeeze.bsl.hh",
    "shaders/material/gpu_shader_material_subsurface_scattering.bsl.hh",
    "shaders/material/gpu_shader_material_tangent.bsl.hh",
    "shaders/material/gpu_shader_material_tex_brick.bsl.hh",
    "shaders/material/gpu_shader_material_tex_checker.bsl.hh",
    "shaders/material/gpu_shader_material_tex_environment.bsl.hh",
    "shaders/material/gpu_shader_material_tex_gabor.bsl.hh",
    "shaders/material/gpu_shader_material_tex_gradient.bsl.hh",
    "shaders/material/gpu_shader_material_tex_image.bsl.hh",
    "shaders/material/gpu_shader_material_tex_magic.bsl.hh",
    "shaders/material/gpu_shader_material_tex_noise.bsl.hh",
    "shaders/material/gpu_shader_material_tex_sky.bsl.hh",
    "shaders/material/gpu_shader_material_tex_voronoi.bsl.hh",
    "shaders/material/gpu_shader_material_tex_wave.bsl.hh",
    "shaders/material/gpu_shader_material_tex_white_noise.bsl.hh",
    "shaders/material/gpu_shader_material_texture_coordinates.bsl.hh",
    "shaders/material/gpu_shader_material_toon.bsl.hh",
    "shaders/material/gpu_shader_material_transform_utils.bsl.hh",
    "shaders/material/gpu_shader_material_translucent.bsl.hh",
    "shaders/material/gpu_shader_material_transparent.bsl.hh",
    "shaders/material/gpu_shader_material_uv_map.bsl.hh",
    "shaders/material/gpu_shader_material_vector_displacement.bsl.hh",
    "shaders/material/gpu_shader_material_vector_math.bsl.hh",
    "shaders/material/gpu_shader_material_vector_rotate.bsl.hh",
    "shaders/material/gpu_shader_material_vertex_color.bsl.hh",
    "shaders/material/gpu_shader_material_volume_absorption.bsl.hh",
    "shaders/material/gpu_shader_material_volume_coefficients.bsl.hh",
    "shaders/material/gpu_shader_material_volume_principled.bsl.hh",
    "shaders/material/gpu_shader_material_volume_scatter.bsl.hh",
    "shaders/material/gpu_shader_material_voronoi.bsl.hh",
    "shaders/material/gpu_shader_material_wavelength.bsl.hh",
    "shaders/material/gpu_shader_material_wireframe.bsl.hh",
    "shaders/gpu_shader_annotation.bsl.hh",
    "shaders/gpu_shader_display_fallback.bsl.hh",
    "shaders/compat/gpu_shader_compat_glsl.glsl",
    "shaders/compat/gpu_shader_glsl_extension.glsl",
    "shaders/compat/gpu_shader_glsl_ray_query.glsl",
    "GPU_shader_shared_utils.hh",
];

/// Extra shader sources only built with the backend tests.
pub const GLSL_TEST_SRC: &[&str] = &[
    "shaders/infos/gpu_shader_test_infos.hh",
    "tests/shaders/gpu_math_test.bsl.hh",
    "tests/shaders/gpu_buffer_texture_test.glsl",
    "tests/shaders/gpu_compute_1d_test.glsl",
    "tests/shaders/gpu_compute_2d_test.glsl",
    "tests/shaders/gpu_compute_ibo_test.glsl",
    "tests/shaders/gpu_compute_ssbo_test.glsl",
    "tests/shaders/gpu_compute_vbo_test.glsl",
    "tests/shaders/gpu_compute_dummy_test.glsl",
    "tests/shaders/gpu_specialization_test.glsl",
    "tests/shaders/gpu_framebuffer_layer_viewport_test.glsl",
    "tests/shaders/gpu_framebuffer_subpass_input_test.glsl",
    "tests/shaders/gpu_push_constants_test.glsl",
    "tests/shaders/gpu_ray_query_test.glsl",
    "tests/shaders/gpu_ray_query_raster_test.glsl",
    "tests/shaders/gpu_ray_query_custom_index_test.glsl",
    "tests/shaders/gpu_texture_test.glsl",
    "tests/shaders/gpu_texture_atomic_test.glsl",
];

/// Metal-backend shader/compat sources.
pub const MTL_BACKEND_GLSL_SRC: &[&str] = &[
    "metal/kernels/depth_2d_update_infos.hh",
    "metal/kernels/gpu_shader_fullscreen_blit_infos.hh",
    "metal/kernels/depth_2d_update_float_frag.glsl",
    "metal/kernels/depth_2d_update_int24_frag.glsl",
    "metal/kernels/depth_2d_update_int32_frag.glsl",
    "metal/kernels/depth_2d_update_vert.glsl",
    "metal/kernels/gpu_shader_fullscreen_blit_vert.glsl",
    "metal/kernels/gpu_shader_fullscreen_blit_frag.glsl",
    "shaders/compat/gpu_shader_msl_atomic.msl",
    "shaders/compat/gpu_shader_msl_attribute.msl",
    "shaders/compat/gpu_shader_msl_builtin.msl",
    "shaders/compat/gpu_shader_msl_image.msl",
    "shaders/compat/gpu_shader_msl_matrix_legacy.msl",
    "shaders/compat/gpu_shader_msl_matrix.msl",
    "shaders/compat/gpu_shader_msl_ray_query.msl",
    "shaders/compat/gpu_shader_msl_sampler.msl",
    "shaders/compat/gpu_shader_msl_string.msl",
    "shaders/compat/gpu_shader_msl_types.msl",
    "shaders/compat/gpu_shader_msl_types_legacy.msl",
    "shaders/compat/gpu_shader_msl_defines.msl",
    "shaders/compat/gpu_shader_msl_wrapper.msl",
    "shaders/compat/gpu_shader_compat_msl.msl",
];

/// Native Metal shading-language sources.
pub const MSL_SRC: &[&str] = &[
    "metal/mtl_shader_shared.hh",
    "metal/kernels/compute_texture_update.msl",
    "metal/kernels/compute_texture_read.msl",
];

/// Vulkan-backend shader sources.
pub const VULKAN_BACKEND_GLSL_SRC: &[&str] = &[
    "vulkan/shaders/vk_backbuffer_blit_infos.hh",
    "vulkan/shaders/vk_backbuffer_blit_comp.glsl",
];

/// Include directories searched while converting shaders.
pub const GLSL_INC: &[&str] = &[
    ".",
    "intern",
    "shaders",
    "shaders/common",
    "shaders/compat",
    "shaders/infos",
    "shaders/material",
    "shaders/nodes",
    "shaders/python",
    "vulkan/shaders",
];


/// Build options the original file branches on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub with_buildinfo: bool,
    pub with_renderdoc: bool,
    pub with_gpu_shader_assert: bool,
    pub with_xr_openxr: bool,
    pub with_opengl_backend: bool,
    pub with_metal_backend: bool,
    pub with_vulkan_backend: bool,
    pub with_mod_fluid: bool,
    pub with_opensubdiv: bool,
    pub with_gpu_backend_tests: bool,
    pub with_gtests: bool,
    pub cxx_warn_no_suggest_override: bool,
    /// `execinfo.h` present on a BSD system (extra link library).
    pub have_execinfo_on_bsd: bool,
}

/// Preprocessor definitions the configuration adds, in original order.
pub fn definitions(opts: &Options) -> Vec<&'static str> {
    let mut defs = Vec::new();
    if opts.with_buildinfo {
        defs.push("WITH_BUILDINFO");
    }
    if opts.with_renderdoc {
        defs.push("WITH_RENDERDOC");
    }
    if opts.with_gpu_shader_assert {
        defs.push("WITH_GPU_SHADER_ASSERT");
    }
    if opts.with_xr_openxr {
        defs.push("WITH_XR_OPENXR");
    }
    if opts.with_opengl_backend {
        defs.push("WITH_OPENGL_BACKEND");
    }
    if opts.with_vulkan_backend {
        defs.push("WITH_VULKAN_BACKEND");
    }
    if opts.with_mod_fluid {
        defs.push("WITH_FLUID");
    }
    if opts.with_opensubdiv {
        defs.push("WITH_OPENSUBDIV");
    }
    if opts.with_gpu_backend_tests {
        defs.push("WITH_GPU_BACKEND_TESTS");
    }
    if opts.with_gtests {
        defs.push("WITH_GTESTS");
    }
    defs
}

/// Include directories: the base list, RenderDoc's when enabled, the
/// Vulkan externals when that backend is on, and always the binary dir
/// (generated shader lists land there).
pub fn include_dirs(opts: &Options) -> Vec<&'static str> {
    let mut inc: Vec<&str> = INC.to_vec();
    if opts.with_renderdoc {
        inc.extend([
            "../../../extern/renderdoc/include",
            "../../../intern/renderdoc_dynload/include",
        ]);
    }
    if opts.with_vulkan_backend {
        inc.extend([
            "../../../extern/volk",
            "../../../extern/vulkan_memory_allocator",
        ]);
    }
    inc.push("${CMAKE_CURRENT_BINARY_DIR}");
    inc
}

/// System include directories (Vulkan/shaderc only; empty otherwise).
pub fn system_include_dirs(opts: &Options) -> Vec<&'static str> {
    if opts.with_vulkan_backend {
        vec!["${VULKAN_INCLUDE_DIRS}", "${SHADERC_INCLUDE_DIRS}"]
    } else {
        Vec::new()
    }
}

/// Library sources: the common set plus each enabled backend's set, plus
/// the three generated shader-list files.
pub fn sources(opts: &Options) -> Vec<&'static str> {
    let mut src: Vec<&str> = SRC.to_vec();
    if opts.with_opengl_backend {
        src.extend(OPENGL_SRC);
    }
    if opts.with_metal_backend {
        src.extend(METAL_SRC);
    }
    if opts.with_vulkan_backend {
        src.extend(VULKAN_SRC);
    }
    src.extend(GENERATED_SHADER_LISTS);
    src
}

/// Link libraries in order, visibility keywords included as in [`LIB`].
pub fn libraries(opts: &Options) -> Vec<&'static str> {
    let mut lib: Vec<&str> = LIB.to_vec();
    if opts.with_opengl_backend {
        lib.extend(["PRIVATE", "bf::dependencies::epoxy"]);
    }
    if opts.with_vulkan_backend {
        lib.extend([
            "PRIVATE",
            "bf::extern::vulkan_memory_allocator",
            "PRIVATE",
            "bf::extern::xxhash",
            "PRIVATE",
            "bf::dependencies::optional::vulkan",
            "PRIVATE",
            "bf::dependencies::optional::shaderc",
            "${SHADERC_LIBRARIES}",
            "extern_volk",
            "extern_vulkan_memory_allocator",
        ]);
    }
    // The shader library is always linked into the GPU library.
    lib.push("bf_gpu_shaders");
    lib
}

/// Shader sources converted to C for this configuration: the common set,
/// test shaders only with backend tests under GTest, then the Metal and
/// Vulkan backend sets when those backends are enabled.
pub fn shader_sources(opts: &Options) -> Vec<&'static str> {
    let mut glsl: Vec<&str> = GLSL_SRC.to_vec();
    if opts.with_gtests && opts.with_gpu_backend_tests {
        glsl.extend(GLSL_TEST_SRC);
    }
    if opts.with_metal_backend {
        glsl.extend(MTL_BACKEND_GLSL_SRC);
    }
    if opts.with_vulkan_backend {
        glsl.extend(VULKAN_BACKEND_GLSL_SRC);
    }
    glsl
}

/// Whether native MSL sources are also converted (Metal backend only).
pub fn converts_msl(opts: &Options) -> bool {
    opts.with_metal_backend
}

/// The shader library target and its unity-build batch size.
pub const SHADER_LIBRARY: &str = "bf_gpu_shaders";
pub const SHADER_LIBRARY_UNITY_BATCH: u32 = 10;

/// The GPU library target and its public alias.
pub const GPU_LIBRARY: &str = "bf_gpu";
pub const GPU_LIBRARY_ALIAS: &str = "bf::gpu";

/// Shader libraries linked publicly into `bf_gpu` unconditionally.
pub const PUBLIC_SHADER_LIBRARIES: &[&str] = &[
    "bf_compositor_shaders",
    "bf_draw_shaders",
    "bf_gpu_shaders",
    "bf_imbuf_opencolorio_shaders",
];

/// Extra public link libraries selected by the configuration.
pub fn public_libraries(opts: &Options) -> Vec<&'static str> {
    let mut libs: Vec<&str> = PUBLIC_SHADER_LIBRARIES.to_vec();
    if opts.have_execinfo_on_bsd {
        libs.push("execinfo");
    }
    if opts.with_opensubdiv {
        libs.push("bf_osd_shaders");
    }
    if opts.with_renderdoc {
        libs.push("bf_intern_renderdoc_dynload");
    }
    libs
}

/// Private compile options (`-Wsuggest-override` when the compiler
/// supports warning about it).
pub fn compile_options(opts: &Options) -> Vec<&'static str> {
    if opts.cxx_warn_no_suggest_override {
        vec!["-Wsuggest-override"]
    } else {
        Vec::new()
    }
}

/// Generated files listing every converted shader, appended to the
/// library sources.
pub const GENERATED_SHADER_LISTS: &[&str] = &[
    "${CMAKE_CURRENT_BINARY_DIR}/glsl_gpu_source_list.h",
    "${CMAKE_CURRENT_BINARY_DIR}/glsl_gpu_metadata_list.hh",
    "${CMAKE_CURRENT_BINARY_DIR}/glsl_gpu_infos_list.hh",
];

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Content of `glsl_gpu_source_list.h`: one `SHADER_SOURCE` entry per
/// shader, named by file name with dots turned to underscores.
pub fn glsl_source_list_content(shader_files: &[&str]) -> String {
    let mut content = String::new();
    for file in shader_files {
        let name = file_name(file);
        let symbol = format!("{}_tmp", name.replace('.', "_"));
        content.push_str(&format!("SHADER_SOURCE({symbol}, \"{name}\", \"{file}\")\n"));
    }
    content
}

/// Content of `glsl_gpu_metadata_list.hh`: an include per shader's
/// generated metadata header.
pub fn glsl_metadata_list_content(shader_files: &[&str]) -> String {
    shader_files
        .iter()
        .map(|file| format!("#include \"{file}.hh\"\n"))
        .collect()
}

/// Content of `glsl_gpu_infos_list.hh`: an include per shader's
/// generated create-info header.
pub fn glsl_infos_list_content(shader_files: &[&str]) -> String {
    shader_files
        .iter()
        .map(|file| format!("#include \"{file}.info\"\n"))
        .collect()
}

/// Libraries the GPU test suite links.
pub const TEST_LIBRARIES: &[&str] = &["bf_intern_ghost", "bf_imbuf", "bf_windowmanager"];

/// Test sources shared by every test configuration.
pub const TEST_COMMON_SOURCES: &[&str] = &["tests/gpu_testing.cc", "tests/gpu_testing.hh"];

/// Backend test sources, only with `WITH_GPU_BACKEND_TESTS`.
pub const BACKEND_TEST_SOURCES: &[&str] = &[
    "tests/buffer_texture_test.cc",
    "tests/compute_test.cc",
    "tests/framebuffer_test.cc",
    "tests/immediate_test.cc",
    "tests/index_buffer_test.cc",
    "tests/mipmap_test.cc",
    "tests/push_constants_test.cc",
    "tests/ray_tracing_test.cc",
    "tests/shader_create_info_test.cc",
    "tests/shader_test.cc",
    "tests/specialization_constants_test.cc",
    "tests/state_blend_test.cc",
    "tests/storage_buffer_test.cc",
    "tests/texture_test.cc",
    "tests/texture_view_test.cc",
    "tests/vertex_buffer_test.cc",
];

/// Vulkan test sources, only with the Vulkan backend.
pub const VULKAN_TEST_SOURCES: &[&str] = &[
    "vulkan/tests/vk_data_conversion_test.cc",
    "vulkan/tests/vk_memory_layout_test.cc",
    "vulkan/tests/vk_push_constants_test.cc",
    "vulkan/render_graph/tests/vk_render_graph_test_compute.cc",
    "vulkan/render_graph/tests/vk_render_graph_test_present.cc",
    "vulkan/render_graph/tests/vk_render_graph_test_render.cc",
    "vulkan/render_graph/tests/vk_render_graph_test_scheduler.cc",
    "vulkan/render_graph/tests/vk_render_graph_test_transfer.cc",
    "vulkan/render_graph/tests/vk_render_graph_test_types.hh",
];

/// Whether a GPU test suite target is created at all.
pub fn builds_test_suite(opts: &Options) -> bool {
    opts.with_gtests
}

/// Test-suite sources for the configuration (empty without GTest).
pub fn test_sources(opts: &Options) -> Vec<&'static str> {
    if !opts.with_gtests {
        return Vec::new();
    }
    let mut src = Vec::new();
    if opts.with_gpu_backend_tests {
        src.extend(BACKEND_TEST_SOURCES);
    }
    if opts.with_vulkan_backend {
        src.extend(VULKAN_TEST_SOURCES);
    }
    src
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_are_populated_and_unique_within_src() {
        assert!(SRC.len() > 100);
        assert!(GLSL_SRC.len() > 100);
        let mut sorted = SRC.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), SRC.len());
    }

    #[test]
    fn backend_selection_adds_sources_and_definitions() {
        let none = Options::default();
        let gl = Options {
            with_opengl_backend: true,
            ..Default::default()
        };
        assert_eq!(sources(&gl).len(), sources(&none).len() + OPENGL_SRC.len());
        assert!(definitions(&gl).contains(&"WITH_OPENGL_BACKEND"));
        assert!(!definitions(&none).contains(&"WITH_OPENGL_BACKEND"));
        assert!(libraries(&gl).contains(&"bf::dependencies::epoxy"));
    }

    #[test]
    fn shader_test_sources_need_gtests_and_backend_tests() {
        let plain = Options::default();
        assert_eq!(shader_sources(&plain).len(), GLSL_SRC.len());
        let half = Options {
            with_gtests: true,
            ..Default::default()
        };
        assert_eq!(shader_sources(&half).len(), GLSL_SRC.len());
        let both = Options {
            with_gtests: true,
            with_gpu_backend_tests: true,
            ..Default::default()
        };
        assert_eq!(
            shader_sources(&both).len(),
            GLSL_SRC.len() + GLSL_TEST_SRC.len()
        );
    }

    #[test]
    fn generated_list_contents_follow_naming_rule() {
        let files = ["shaders/gpu_shader_simple.bsl.hh"];
        assert_eq!(
            glsl_source_list_content(&files),
            "SHADER_SOURCE(gpu_shader_simple_bsl_hh_tmp, \
             \"gpu_shader_simple.bsl.hh\", \"shaders/gpu_shader_simple.bsl.hh\")\n"
        );
        assert_eq!(
            glsl_metadata_list_content(&files),
            "#include \"shaders/gpu_shader_simple.bsl.hh.hh\"\n"
        );
        assert_eq!(
            glsl_infos_list_content(&files),
            "#include \"shaders/gpu_shader_simple.bsl.hh.info\"\n"
        );
    }

    #[test]
    fn test_suite_gated_on_gtests() {
        assert!(!builds_test_suite(&Options::default()));
        assert!(test_sources(&Options::default()).is_empty());
        let opts = Options {
            with_gtests: true,
            with_vulkan_backend: true,
            ..Default::default()
        };
        assert_eq!(test_sources(&opts).len(), VULKAN_TEST_SOURCES.len());
    }
}
