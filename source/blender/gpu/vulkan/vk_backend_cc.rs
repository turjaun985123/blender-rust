//! Vulkan backend implementation: supported-driver rules, required
//! capability checks, loader layer restriction, device listing, extension
//! and workaround detection, capability limits and dispatch recording.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_backend.cc";
pub const ORIGINAL_LINES: u32 = 954;
pub const STATUS: &str = "written-partial: Volk instance/device enumeration, GHOST platform globals and shader compiler replaced by property records and recorded nodes; decision logic ported";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OsType { Windows, MacOs, Unix }
pub fn determine_os_type() -> OsType {
    if cfg!(target_os = "windows") {
        OsType::Windows
    } else if cfg!(target_os = "macos") {
        OsType::MacOs
    } else {
        OsType::Unix
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vendor { Unknown, Amd, Apple, Intel, Nvidia, Qualcomm }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverId {
    Unknown, AmdProprietary, AmdOpenSource, MesaRadV, NvidiaProprietary,
    IntelProprietaryWindows, IntelOpenSourceMesa, QualcommProprietary,
    AppleProprietary, MesaLlvmpipe,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceType { Other, IntegratedGpu, DiscreteGpu, VirtualGpu, Cpu }

#[derive(Clone, Debug, Default)]
pub struct PhysicalDeviceProperties {
    pub vendor_id: u32,
    pub device_id: u32,
    pub device_name: String,
    pub device_type: DeviceType,
    pub driver_version: u32,
    pub vendor: Vendor,
    pub driver_id: DriverId,
    pub driver_info: String,
    pub conformance_version: [u8; 4],
    pub device_uuid: [u8; 16],
    pub device_luid: [u8; 8],
    pub device_luid_valid: bool,
    pub device_node_mask: u32,
    pub supported_extensions: Vec<String>,
    pub features: DeviceFeatures,
    pub limits: DeviceLimits,
    pub accel_properties: AccelProperties,
    pub device_generation: u32,
}
impl Default for DeviceType { fn default() -> Self { Self::Other } }
impl Default for Vendor { fn default() -> Self { Self::Unknown } }
impl Default for DriverId { fn default() -> Self { Self::Unknown } }

#[derive(Clone, Copy, Debug, Default)]
pub struct DeviceFeatures {
    pub geometry_shader: bool,
    pub fragment_stores_and_atomics: bool,
    pub dual_src_blend: bool,
    pub image_cube_array: bool,
    pub draw_indirect_first_instance: bool,
    pub wide_lines: bool,
    pub multi_draw_indirect: bool,
    pub shader_clip_distance: bool,
    pub vertex_pipeline_stores_and_atomics: bool,
    pub multi_viewport: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct DeviceLimits {
    pub max_image_dimension_1d: u32,
    pub max_image_dimension_2d: u32,
    pub max_image_dimension_3d: u32,
    pub max_image_array_layers: u32,
    pub max_per_stage_descriptor_sampled_images: u32,
    pub max_per_stage_descriptor_storage_images: u32,
    pub max_compute_work_group_count: [u32; 3],
    pub max_compute_work_group_size: [u32; 3],
    pub max_per_stage_descriptor_uniform_buffers: u32,
    pub max_texel_buffer_elements: u32,
    pub max_draw_indexed_index_value: u32,
    pub max_vertex_input_attributes: u32,
    pub max_vertex_output_components: u32,
    pub max_fragment_input_components: u32,
    pub max_per_stage_descriptor_storage_buffers: u32,
    pub max_uniform_buffer_range: u32,
    pub max_storage_buffer_range: u32,
    pub min_storage_buffer_offset_alignment: u64,
    pub max_viewports: u32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct AccelProperties {
    pub max_geometry_count: u64,
    pub max_primitive_count: u64,
    pub max_instance_count: u64,
}

/// VK_MAKE_VERSION / VK_MAKE_API_VERSION packing.
pub const fn vk_make_version(major: u32, minor: u32, patch: u32) -> u32 {
    (major << 22) | (minor << 12) | patch
}
pub const fn vk_make_api_version(variant: u32, major: u32, minor: u32, patch: u32) -> u32 {
    (variant << 29) | (major << 22) | (minor << 12) | patch
}

/// Drivers with known-broken Vulkan paths are rejected before any device
/// creation is attempted.
pub fn gpu_vulkan_is_supported_driver(props: &PhysicalDeviceProperties, os: OsType) -> bool {
    // Old Intel Windows drivers corrupt rendering on integrated GPUs.
    if os == OsType::Windows
        && props.vendor == Vendor::Intel
        && props.driver_id == DriverId::IntelProprietaryWindows
        && props.device_type == DeviceType::IntegratedGpu
    {
        let major = props.driver_version >> 14;
        let minor = props.driver_version & 0x3fff;
        if major < 101 || (major == 101 && minor < 2140) {
            return false;
        }
    }
    if os != OsType::Windows
        && props.vendor == Vendor::Nvidia
        && props.driver_id == DriverId::NvidiaProprietary
    {
        if props.conformance_version < [1, 3, 7, 2] {
            return false;
        }
        // Two specific broken Linux driver builds.
        if props.driver_info.contains("580.76.5") || props.driver_info.contains("580.76.05") {
            return false;
        }
    }
    if os == OsType::Windows
        && props.vendor == Vendor::Qualcomm
        && props.driver_version < vk_make_version(512, 827, 0)
    {
        return false;
    }
    true
}

pub const REQUIRED_EXTENSIONS: [&str; 7] = [
    "VK_KHR_swapchain",
    "VK_KHR_dynamic_rendering",
    "VK_KHR_timeline_semaphore",
    "VK_KHR_buffer_device_address",
    "VK_KHR_depth_stencil_resolve",
    "VK_KHR_create_renderpass2",
    "VK_KHR_separate_depth_stencil_layouts",
];

/// Names of required capabilities the device lacks (empty = usable).
pub fn missing_capabilities_get(props: &PhysicalDeviceProperties, os: OsType) -> Vec<&'static str> {
    let mut missing = Vec::new();
    for extension in REQUIRED_EXTENSIONS {
        if !props.supported_extensions.iter().any(|e| e == extension) {
            // Extension names are reported verbatim upstream.
            missing.push(match extension {
                "VK_KHR_swapchain" => "VK_KHR_swapchain",
                "VK_KHR_dynamic_rendering" => "VK_KHR_dynamic_rendering",
                "VK_KHR_timeline_semaphore" => "VK_KHR_timeline_semaphore",
                "VK_KHR_buffer_device_address" => "VK_KHR_buffer_device_address",
                "VK_KHR_depth_stencil_resolve" => "VK_KHR_depth_stencil_resolve",
                "VK_KHR_create_renderpass2" => "VK_KHR_create_renderpass2",
                _ => "VK_KHR_separate_depth_stencil_layouts",
            });
        }
    }
    let features = &props.features;
    // Apple/MoltenVK cannot provide geometry shaders; not required there.
    if os != OsType::MacOs && !features.geometry_shader {
        missing.push("geometry shaders");
    }
    if !features.fragment_stores_and_atomics {
        missing.push("fragment stores and atomics");
    }
    if !features.dual_src_blend {
        missing.push("dual source blending");
    }
    if !features.image_cube_array {
        missing.push("image cube array");
    }
    if !features.draw_indirect_first_instance {
        missing.push("draw indirect first instance");
    }
    missing
}

pub fn device_is_usable(props: &PhysicalDeviceProperties, os: OsType) -> bool {
    gpu_vulkan_is_supported_driver(props, os) && missing_capabilities_get(props, os).is_empty()
}

/// Loader layer restriction: implicit layers off, vendor layers allowed,
/// debug layers only with --debug-gpu. Returned as environment pairs.
pub fn vk_restrict_loader_layers(debug_gpu: bool) -> [(&'static str, String); 2] {
    let mut allow = String::from(
        "VK_LAYER_KHRONOS_*,VK_LAYER_AMD_*,VK_LAYER_INTEL_*,VK_LAYER_NV_*,VK_LAYER_MESA_*",
    );
    if debug_gpu {
        allow.push_str(",VK_LAYER_LUNARG_*,VK_LAYER_RENDERDOC_*");
    }
    [
        ("VK_LOADER_LAYERS_DISABLE", "~implicit~".to_string()),
        ("VK_LOADER_LAYERS_ALLOW", allow),
    ]
}

#[derive(Clone, Debug, Default)]
pub struct Extensions {
    pub shader_viewport_index_layer: bool,
    pub fragment_shader_barycentric: bool,
    pub dynamic_rendering_local_read: bool,
    pub dynamic_rendering_unused_attachments: bool,
    pub pageable_device_local_memory: bool,
    pub wide_lines: bool,
    pub line_rasterization: bool,
    pub extended_dynamic_state: bool,
    pub multi_draw_indirect: bool,
    pub provoking_vertex: bool,
    pub spirv_1_4: bool,
    pub external_memory: bool,
    pub maintenance4: bool,
    pub memory_priority: bool,
    pub graphics_pipeline_library: bool,
    pub vertex_input_dynamic_state: bool,
    pub host_image_copy: bool,
    pub shader_clip_distance: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Workarounds {
    pub not_aligned_pixel_formats: bool,
    pub static_viewport_scissor: bool,
    pub missing_srgb_clear_conversion: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Capabilities {
    pub geometry_shader: bool,
    pub stencil_export: bool,
    pub vertex_pipeline_stores_and_atomics: bool,
    pub ray_query: bool,
    pub multi_viewport: bool,
    pub srgb_write_view: bool,
    pub max_texture_size: i32,
    pub max_texture_3d_size: i32,
    pub max_texture_layers: i32,
    pub max_textures: i32,
    pub max_images: i32,
    pub max_work_group_count: [i32; 3],
    pub max_work_group_size: [i32; 3],
    pub max_uniforms_vert: i32,
    pub max_uniforms_frag: i32,
    pub max_buffer_texture_size: u32,
    pub max_batch_indices: i32,
    pub max_batch_vertices: i32,
    pub max_vertex_attribs: i32,
    pub max_varying_floats: i32,
    pub max_storage_buffer_bindings: i32,
    pub max_uniform_buffer_size: i32,
    pub max_storage_buffer_size: i32,
    pub storage_buffer_alignment: i32,
    pub max_parallel_compilations: i32,
    pub mem_stats: bool,
    pub texture_pool_workaround: bool,
}
pub const GPU_MAX_VIEWPORTS: u32 = 16;

fn clamp_i32(value: u32) -> i32 {
    value.min(i32::MAX as u32) as i32
}

#[derive(Clone, Debug, Default)]
pub struct Device {
    pub extensions: Extensions,
    pub workarounds: Workarounds,
    pub capabilities: Capabilities,
    pub props: PhysicalDeviceProperties,
    pub initialized: bool,
    pub pipelines_compiled: u32,
    /// Mirrors the tracker's local-read switch.
    pub tracker_use_dynamic_rendering_local_read: bool,
}
impl Device {
    pub fn supports_extension(&self, name: &str) -> bool {
        self.props.supported_extensions.iter().any(|e| e == name)
    }
    pub fn pipelines_compiled_since_last_reset(&self) -> u32 { self.pipelines_compiled }
    pub fn pipelines_compiled_reset(&mut self) { self.pipelines_compiled = 0; }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DebugFlags {
    pub gpu: bool,
    pub force_workarounds: bool,
    pub no_texture_pool: bool,
    pub no_hw_raytracing: bool,
}

/// Extension/workaround detection for one physical device.
pub fn detect_workarounds(device: &mut Device, os: OsType, debug: DebugFlags) {
    let props = device.props.clone();
    if debug.force_workarounds {
        device.workarounds.not_aligned_pixel_formats = true;
        device.workarounds.static_viewport_scissor = true;
        device.extensions = Extensions::default();
        device.capabilities.ray_query = false;
        device.capabilities.stencil_export = false;
        device.capabilities.vertex_pipeline_stores_and_atomics = false;
        device.capabilities.multi_viewport = false;
        device.capabilities.texture_pool_workaround = true;
        return;
    }
    if debug.no_texture_pool {
        device.capabilities.texture_pool_workaround = true;
    }
    if props.vendor == Vendor::Qualcomm {
        device.workarounds.static_viewport_scissor = true;
    }
    let ext = &mut device.extensions;
    ext.shader_viewport_index_layer = device.supports_extension("VK_EXT_shader_viewport_index_layer");
    ext.fragment_shader_barycentric = device.supports_extension("VK_KHR_fragment_shader_barycentric");
    ext.dynamic_rendering_local_read = device.supports_extension("VK_KHR_dynamic_rendering_local_read");
    ext.dynamic_rendering_unused_attachments =
        device.supports_extension("VK_EXT_dynamic_rendering_unused_attachments");
    ext.pageable_device_local_memory = device.supports_extension("VK_EXT_pageable_device_local_memory");
    ext.wide_lines = device.supports_extension("VK_EXT_line_rasterization") || props.features.wide_lines;
    ext.line_rasterization = device.supports_extension("VK_EXT_line_rasterization");
    ext.extended_dynamic_state = device.supports_extension("VK_EXT_extended_dynamic_state");
    ext.multi_draw_indirect =
        device.supports_extension("VK_KHR_draw_indirect_count") || props.features.multi_draw_indirect;
    ext.provoking_vertex = device.supports_extension("VK_EXT_provoking_vertex");
    ext.spirv_1_4 = device.supports_extension("VK_KHR_spirv_1_4");
    ext.maintenance4 = device.supports_extension("VK_KHR_maintenance4");
    ext.memory_priority = device.supports_extension("VK_EXT_memory_priority");
    ext.graphics_pipeline_library = device.supports_extension("VK_EXT_graphics_pipeline_library");
    ext.vertex_input_dynamic_state = device.supports_extension("VK_EXT_vertex_input_dynamic_state");
    ext.shader_clip_distance = props.features.shader_clip_distance;
    // Host image copy is disabled upstream pending driver fixes.
    ext.host_image_copy = false;
    ext.external_memory = match os {
        OsType::Windows => device.supports_extension("VK_KHR_external_memory_win32"),
        OsType::MacOs => false,
        OsType::Unix => device.supports_extension("VK_KHR_external_memory_fd"),
    };
    if props.vendor == Vendor::Amd || props.vendor == Vendor::Apple || os == OsType::MacOs {
        device.workarounds.not_aligned_pixel_formats = true;
    }
    if props.vendor == Vendor::Amd && props.driver_id == DriverId::AmdProprietary {
        device.extensions.graphics_pipeline_library = false;
        device.extensions.dynamic_rendering_local_read = false;
        if debug.gpu {
            device.extensions.vertex_input_dynamic_state = false;
        }
        if os == OsType::Windows
            && props.driver_version <= vk_make_api_version(2, 0, 294, 0)
        {
            device.workarounds.missing_srgb_clear_conversion = true;
        }
    }
    if props.vendor == Vendor::Qualcomm && os == OsType::Windows {
        device.extensions.vertex_input_dynamic_state = false;
    }
    if props.vendor == Vendor::Intel
        && os == OsType::Windows
        && props.driver_id == DriverId::IntelProprietaryWindows
        && props.device_generation <= 11
    {
        device.extensions.vertex_input_dynamic_state = false;
        device.capabilities.texture_pool_workaround = true;
    }
    if props.vendor == Vendor::Apple {
        device.extensions.extended_dynamic_state = false;
    }
    if props.vendor == Vendor::Nvidia && props.driver_id == DriverId::NvidiaProprietary {
        device.extensions.host_image_copy = false;
    }
}

pub fn capabilities_init(
    device: &mut Device,
    os: OsType,
    debug: DebugFlags,
    thread_count: i32,
) {
    let props = device.props.clone();
    let limits = props.limits;
    let mut caps = Capabilities::default();
    caps.geometry_shader = true;
    caps.stencil_export = device.supports_extension("VK_EXT_shader_stencil_export");
    caps.vertex_pipeline_stores_and_atomics =
        props.features.vertex_pipeline_stores_and_atomics;
    caps.ray_query = device.supports_extension("VK_KHR_ray_query")
        && props.accel_properties.max_geometry_count > 0
        && props.accel_properties.max_primitive_count > 0
        && props.accel_properties.max_instance_count > 0
        && !debug.no_hw_raytracing;
    caps.multi_viewport =
        props.features.multi_viewport && limits.max_viewports >= GPU_MAX_VIEWPORTS;
    caps.srgb_write_view = true;
    caps.max_texture_size = clamp_i32(
        limits.max_image_dimension_1d.max(limits.max_image_dimension_2d),
    );
    caps.max_texture_3d_size = clamp_i32(limits.max_image_dimension_3d);
    caps.max_texture_layers = clamp_i32(limits.max_image_array_layers);
    caps.max_textures = clamp_i32(limits.max_per_stage_descriptor_sampled_images);
    caps.max_images = clamp_i32(limits.max_per_stage_descriptor_storage_images);
    caps.max_work_group_count = limits.max_compute_work_group_count.map(clamp_i32);
    caps.max_work_group_size = limits.max_compute_work_group_size.map(clamp_i32);
    caps.max_uniforms_vert = clamp_i32(limits.max_per_stage_descriptor_uniform_buffers);
    caps.max_uniforms_frag = caps.max_uniforms_vert;
    caps.max_buffer_texture_size = limits.max_texel_buffer_elements;
    caps.max_batch_indices = i32::MAX;
    caps.max_batch_vertices = clamp_i32(limits.max_draw_indexed_index_value);
    caps.max_vertex_attribs = clamp_i32(limits.max_vertex_input_attributes);
    caps.max_varying_floats = clamp_i32(
        limits.max_vertex_output_components.min(limits.max_fragment_input_components),
    );
    caps.max_storage_buffer_bindings =
        clamp_i32(limits.max_per_stage_descriptor_storage_buffers);
    caps.max_uniform_buffer_size = clamp_i32(limits.max_uniform_buffer_range);
    caps.max_storage_buffer_size = clamp_i32(limits.max_storage_buffer_range);
    caps.storage_buffer_alignment =
        limits.min_storage_buffer_offset_alignment.min(i32::MAX as u64) as i32;
    caps.max_parallel_compilations = thread_count;
    caps.mem_stats = true;
    device.capabilities = caps;
    detect_workarounds(device, os, debug);
    device.tracker_use_dynamic_rendering_local_read =
        device.extensions.dynamic_rendering_local_read;
}

#[derive(Clone, Debug, Default)]
pub struct PlatformDevice {
    pub identifier: String,
    pub index: usize,
    pub vendor_id: u32,
    pub device_id: u32,
    pub name: String,
}
#[derive(Clone, Debug, Default)]
pub struct Platform {
    pub device_list: Vec<PlatformDevice>,
    pub vendor: String,
    pub device: String,
    pub driver: String,
    pub device_uuid: Vec<u8>,
    pub device_luid: Vec<u8>,
    pub device_luid_node_mask: u32,
    pub initialized: bool,
}

pub fn device_identifier(props: &PhysicalDeviceProperties, index: usize) -> String {
    format!("{:04x}:{:04x}:{}", props.vendor_id, props.device_id, index)
}

/// Supported devices for the platform list, sorted by name then index.
pub fn init_device_list(
    devices: &[PhysicalDeviceProperties],
    os: OsType,
) -> Vec<PlatformDevice> {
    let mut list: Vec<PlatformDevice> = devices
        .iter()
        .enumerate()
        .filter(|(_, props)| device_is_usable(props, os))
        .map(|(index, props)| PlatformDevice {
            identifier: device_identifier(props, index),
            index,
            vendor_id: props.vendor_id,
            device_id: props.device_id,
            name: props.device_name.clone(),
        })
        .collect();
    list.sort_by(|a, b| a.name.cmp(&b.name).then(a.index.cmp(&b.index)));
    list
}

/// `is_supported`: any enumerated device with a supported driver and no
/// missing required capabilities.
pub fn is_supported(devices: Option<&[PhysicalDeviceProperties]>, os: OsType) -> bool {
    match devices {
        None => false,
        Some(devices) => devices.iter().any(|props| device_is_usable(props, os)),
    }
}

/// Table of supported devices (index counts all enumerated devices).
pub fn supported_devices_print(
    devices: Option<&[PhysicalDeviceProperties]>,
    os: OsType,
) -> String {
    let Some(devices) = devices else {
        return "Unable to initialize a Vulkan 1.2 instance.\n".to_string();
    };
    let rows: Vec<(usize, String, String)> = devices
        .iter()
        .enumerate()
        .filter(|(_, props)| device_is_usable(props, os))
        .map(|(index, props)| (index, device_identifier(props, index), props.device_name.clone()))
        .collect();
    if rows.is_empty() {
        return " (no supported Vulkan devices found)\n".to_string();
    }
    let index_width = rows.iter().map(|(i, _, _)| i.to_string().len()).max().unwrap().max(5);
    let id_width = rows.iter().map(|(_, id, _)| id.len()).max().unwrap().max(9);
    let mut out = format!("  {:<index_width$} {:<id_width$} {}\n", "Index", "Device-ID", "Name");
    for (index, identifier, name) in rows {
        out.push_str(&format!("  {:<index_width$} {:<id_width$} {}\n", index, identifier, name));
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllocKind {
    Context, Batch, Fence, WorkInFlight, Framebuffer, IndexBuffer, PixelBuffer,
    QueryPool, Shader, Texture, TexturePool, UniformBuffer, StorageBuffer,
    VertexBuffer, Tlas, Blas,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllocatedObject {
    pub kind: AllocKind,
    /// Texture pool implementation chosen from the workaround flag.
    pub implementation: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordedNode {
    Dispatch { groups: [u32; 3] },
    DispatchIndirect { buffer: u64, offset: u64 },
}

#[derive(Default)]
pub struct VkBackend {
    pub device: Device,
    pub platform: Platform,
    pub resources_initialized: bool,
    pub main_worker_context: bool,
    pub shader_cache_dir: String,
    pub contexts: Vec<u64>,
    next_context: u64,
    pub render_depth: i32,
    pub debug_capture_active: bool,
    pub recorded_nodes: Vec<RecordedNode>,
    pub flush_count: u32,
}

impl VkBackend {
    pub fn new() -> Self {
        Self::default()
    }
    /// Generic platform init: any device/driver, Vulkan, IMR.
    pub fn platform_init_generic(&mut self) {
        self.platform.initialized = true;
    }
    pub fn platform_init_device(
        &mut self,
        devices: &[PhysicalDeviceProperties],
        chosen: usize,
        os: OsType,
    ) {
        // The device list survives re-initialization.
        let list = init_device_list(devices, os);
        self.platform.device_list = list;
        let props = &devices[chosen];
        self.platform.vendor = format!("{:?}", props.vendor);
        self.platform.device = props.device_name.clone();
        self.platform.driver = format!("{:?} {}", props.driver_id, props.driver_info);
        self.platform.device_uuid = props.device_uuid.to_vec();
        if props.device_luid_valid {
            self.platform.device_luid = props.device_luid.to_vec();
            self.platform.device_luid_node_mask = props.device_node_mask;
        } else {
            self.platform.device_luid.clear();
            self.platform.device_luid_node_mask = 0;
        }
        self.platform.initialized = true;
        self.device.props = props.clone();
        self.device.initialized = true;
    }
    pub fn platform_exit(&mut self) {
        self.platform = Platform::default();
        self.device.initialized = false;
    }
    pub fn init_resources(&mut self) {
        self.resources_initialized = true;
        self.main_worker_context = true;
    }
    pub fn delete_resources(&mut self) {
        self.main_worker_context = false;
        self.resources_initialized = false;
    }
    pub fn shader_cache_dir_clear_old(&mut self) {
        self.shader_cache_dir.clear();
    }
    pub fn compute_dispatch(&mut self, groups_x: u32, groups_y: u32, groups_z: u32) {
        self.recorded_nodes.push(RecordedNode::Dispatch {
            groups: [groups_x, groups_y, groups_z],
        });
    }
    pub fn compute_dispatch_indirect(&mut self, buffer: u64) {
        self.recorded_nodes.push(RecordedNode::DispatchIndirect { buffer, offset: 0 });
    }
    pub fn alloc(&mut self, kind: AllocKind) -> AllocatedObject {
        let implementation = match kind {
            AllocKind::TexturePool => {
                if self.device.capabilities.texture_pool_workaround {
                    "TexturePoolImpl"
                } else {
                    "VKTexturePool"
                }
            }
            _ => "default",
        };
        AllocatedObject { kind, implementation }
    }
    pub fn context_alloc(&mut self) -> u64 {
        if !self.device.initialized {
            self.device.initialized = true;
        }
        self.next_context += 1;
        self.contexts.push(self.next_context);
        self.next_context
    }
    pub fn render_begin(&mut self) {
        self.render_depth += 1;
        debug_assert!(self.render_depth >= 0);
    }
    pub fn render_end(&mut self, background: bool) {
        self.render_depth -= 1;
        debug_assert!(self.render_depth >= 0);
        if background && self.render_depth == 0 && !self.contexts.is_empty() {
            self.flush_count += 1;
        }
    }
    pub fn render_step(&mut self) {}
    pub fn debug_capture_begin(&mut self) { self.debug_capture_active = true; }
    pub fn debug_capture_end(&mut self) { self.debug_capture_active = false; }
    pub fn pipelines_compiled_since_last_reset(&self) -> u32 {
        self.device.pipelines_compiled_since_last_reset()
    }
    pub fn pipelines_compiled_reset(&mut self) {
        self.device.pipelines_compiled_reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usable_props() -> PhysicalDeviceProperties {
        let mut props = PhysicalDeviceProperties {
            device_name: "Test GPU".to_string(),
            vendor_id: 0x10de,
            device_id: 0x1234,
            ..Default::default()
        };
        props.supported_extensions =
            REQUIRED_EXTENSIONS.iter().map(|s| s.to_string()).collect();
        props.features = DeviceFeatures {
            geometry_shader: true,
            fragment_stores_and_atomics: true,
            dual_src_blend: true,
            image_cube_array: true,
            draw_indirect_first_instance: true,
            ..Default::default()
        };
        props
    }

    #[test]
    fn driver_rejection_rules() {
        let mut props = usable_props();
        props.vendor = Vendor::Nvidia;
        props.driver_id = DriverId::NvidiaProprietary;
        props.conformance_version = [1, 3, 7, 1];
        assert!(!gpu_vulkan_is_supported_driver(&props, OsType::Unix));
        props.conformance_version = [1, 3, 7, 2];
        assert!(gpu_vulkan_is_supported_driver(&props, OsType::Unix));
        props.driver_info = "580.76.05".to_string();
        assert!(!gpu_vulkan_is_supported_driver(&props, OsType::Unix));
        props.driver_info.clear();
        props.vendor = Vendor::Qualcomm;
        props.driver_version = vk_make_version(512, 826, 0);
        assert!(!gpu_vulkan_is_supported_driver(&props, OsType::Windows));
    }

    #[test]
    fn missing_capabilities_and_printing() {
        let mut props = usable_props();
        assert!(missing_capabilities_get(&props, OsType::Unix).is_empty());
        props.features.dual_src_blend = false;
        assert_eq!(missing_capabilities_get(&props, OsType::Unix), ["dual source blending"]);
        props.features.dual_src_blend = true;
        let printed = supported_devices_print(Some(&[props]), OsType::Unix);
        assert!(printed.contains("Index"));
        assert!(printed.contains("10de:1234:0"));
        assert!(supported_devices_print(None, OsType::Unix).contains("1.2"));
        assert!(supported_devices_print(Some(&[]), OsType::Unix).contains("no supported"));
    }

    #[test]
    fn layer_restriction() {
        let plain = vk_restrict_loader_layers(false);
        assert_eq!(plain[0], ("VK_LOADER_LAYERS_DISABLE", "~implicit~".to_string()));
        assert!(!plain[1].1.contains("RENDERDOC"));
        assert!(vk_restrict_loader_layers(true)[1].1.contains("VK_LAYER_RENDERDOC_*"));
    }

    #[test]
    fn forced_workarounds() {
        let mut device = Device { props: usable_props(), ..Default::default() };
        detect_workarounds(
            &mut device,
            OsType::Unix,
            DebugFlags { force_workarounds: true, ..Default::default() },
        );
        assert!(device.workarounds.static_viewport_scissor);
        assert!(!device.extensions.dynamic_rendering_local_read);
        assert!(device.capabilities.texture_pool_workaround);
    }
}
