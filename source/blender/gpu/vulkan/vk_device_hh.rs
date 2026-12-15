//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_device.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_device.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 476;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: extension/feature structs and device state modelled; no Vulkan instance/device creation";

/// Optional device extensions the backend probes for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkExtensions {
    pub fragment_shader_barycentric: bool,
    pub wide_lines: bool,
    pub dynamic_rendering_local_read: bool,
    pub dynamic_rendering_unused_attachments: bool,
    pub external_memory: bool,
    pub maintenance4: bool,
    pub memory_priority: bool,
    pub pageable_device_local_memory: bool,
    pub graphics_pipeline_library: bool,
    pub line_rasterization: bool,
    pub extended_dynamic_state: bool,
    pub vertex_input_dynamic_state: bool,
    pub provoking_vertex: bool,
    pub host_image_copy: bool,
    pub shader_viewport_index_layer: bool,
    pub spirv_1_4: bool,
    pub multi_draw_indirect: bool,
    pub shader_clip_distance: bool,
}
impl VkExtensions {
    pub fn log(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.graphics_pipeline_library { out.push("graphics_pipeline_library"); }
        if self.external_memory { out.push("external_memory"); }
        if self.maintenance4 { out.push("maintenance4"); }
        if self.spirv_1_4 { out.push("spirv_1_4"); }
        if self.multi_draw_indirect { out.push("multi_draw_indirect"); }
        out
    }
    pub fn enabled_count(&self) -> usize {
        [
            self.fragment_shader_barycentric, self.wide_lines,
            self.dynamic_rendering_local_read, self.dynamic_rendering_unused_attachments,
            self.external_memory, self.maintenance4, self.memory_priority,
            self.pageable_device_local_memory, self.graphics_pipeline_library,
            self.line_rasterization, self.extended_dynamic_state,
            self.vertex_input_dynamic_state, self.provoking_vertex, self.host_image_copy,
            self.shader_viewport_index_layer, self.spirv_1_4, self.multi_draw_indirect,
            self.shader_clip_distance,
        ].iter().filter(|b| **b).count()
    }
}

/// Driver quirks requiring workarounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VkWorkarounds {
    pub not_aligned_pixel_formats: bool,
    pub static_viewport_scissor: bool,
    pub missing_srgb_clear_conversion: bool,
}
impl VkWorkarounds {
    pub fn log(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.not_aligned_pixel_formats { out.push("not_aligned_pixel_formats"); }
        if self.static_viewport_scissor { out.push("static_viewport_scissor"); }
        if self.missing_srgb_clear_conversion { out.push("missing_srgb_clear_conversion"); }
        out
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeviceType { #[default] Other, IntegratedGpu, DiscreteGpu, VirtualGpu, Cpu }
impl DeviceType {
    /// VkPhysicalDeviceType values.
    pub fn vk_value(self) -> u32 {
        match self {
            Self::Other => 0, Self::IntegratedGpu => 1, Self::DiscreteGpu => 2,
            Self::VirtualGpu => 3, Self::Cpu => 4,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PhysicalDeviceProperties {
    pub device_name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub api_version: u32,
    pub driver_version: u32,
    pub device_type: DeviceType,
    pub max_push_constants_size: u32,
    pub max_bound_descriptor_sets: u32,
}
impl PhysicalDeviceProperties {
    pub fn vendor_name(&self) -> &'static str {
        match self.vendor_id {
            0x10de => "NVIDIA", 0x1002 => "AMD", 0x8086 => "Intel",
            0x13b5 => "ARM", 0x5143 => "Qualcomm", 0x106b => "Apple",
            _ => "Unknown",
        }
    }
    pub fn api_version_string(&self) -> String {
        format!("{}.{}.{}", self.api_version >> 22, (self.api_version >> 12) & 0x3ff, self.api_version & 0xfff)
    }
}

/// Central device object state.
#[derive(Debug, Default)]
pub struct VkDevice {
    pub instance: u64,
    pub physical_device: u64,
    pub device: u64,
    pub queue_family: u32,
    pub queue: u64,
    pub initialized: bool,
    pub extensions: VkExtensions,
    pub workarounds: VkWorkarounds,
    pub properties: PhysicalDeviceProperties,
    pub contexts: Vec<u64>,
    pub timeline_semaphore: u64,
    pub submission_finished_timeline: u64,
    pub submission_thread_running: bool,
    pub dummy_buffer: u64,
    pub total_memory_kb: u64,
    pub free_memory_kb: u64,
}
impl VkDevice {
    pub fn init(&mut self, instance: u64, physical_device: u64, device: u64, queue_family: u32) {
        self.instance = instance;
        self.physical_device = physical_device;
        self.device = device;
        self.queue_family = queue_family;
        self.queue = device.wrapping_add(1);
        self.timeline_semaphore = device.wrapping_add(2);
        self.dummy_buffer = device.wrapping_add(3);
        self.initialized = true;
        self.submission_thread_running = true;
    }
    pub fn reinit(&mut self) {
        let (i, p, d, q) = (self.instance, self.physical_device, self.device, self.queue_family);
        self.deinit();
        self.init(i, p, d, q);
    }
    pub fn deinit(&mut self) {
        self.submission_thread_running = false;
        self.contexts.clear();
        self.initialized = false;
        self.device = 0;
        self.queue = 0;
    }
    pub fn is_initialized(&self) -> bool { self.initialized }
    pub fn vk_handle(&self) -> u64 { self.device }
    pub fn device_type(&self) -> DeviceType { self.properties.device_type }
    pub fn vendor_name(&self) -> &'static str { self.properties.vendor_name() }
    pub fn driver_version(&self) -> u32 { self.properties.driver_version }
    pub fn supports_extension(&self, name: &str) -> bool {
        match name {
            "VK_EXT_graphics_pipeline_library" => self.extensions.graphics_pipeline_library,
            "VK_KHR_external_memory" => self.extensions.external_memory,
            "VK_KHR_maintenance4" => self.extensions.maintenance4,
            "VK_KHR_spirv_1_4" => self.extensions.spirv_1_4,
            "VK_EXT_provoking_vertex" => self.extensions.provoking_vertex,
            _ => false,
        }
    }
    pub fn context_register(&mut self, context: u64) {
        if !self.contexts.contains(&context) { self.contexts.push(context); }
    }
    pub fn context_unregister(&mut self, context: u64) {
        self.contexts.retain(|c| *c != context);
    }
    pub fn contexts_get(&self) -> &[u64] { &self.contexts }
    pub fn wait_for_timeline(&mut self, value: u64) {
        if value > self.submission_finished_timeline {
            self.submission_finished_timeline = value;
        }
    }
    pub fn wait_queue_idle(&mut self) {}
    pub fn submission_finished_timeline_get(&self) -> u64 { self.submission_finished_timeline }
    pub fn memory_statistics_get(&self) -> (i32, i32) {
        (self.total_memory_kb as i32, self.free_memory_kb as i32)
    }
    pub fn debug_print(&self) -> String {
        format!("{} ({}) api {} extensions={}",
            self.properties.device_name, self.vendor_name(),
            self.properties.api_version_string(), self.extensions.enabled_count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let mut d = VkDevice::default();
        d.properties.vendor_id = 0x1002;
        d.properties.api_version = (1 << 22) | (3 << 12) | 0;
        d.init(1, 2, 3, 0);
        assert!(d.is_initialized());
        assert_eq!(d.vendor_name(), "AMD");
        assert_eq!(d.properties.api_version_string(), "1.3.0");
        d.context_register(9); d.context_register(9);
        assert_eq!(d.contexts_get().len(), 1);
        d.deinit();
        assert!(!d.is_initialized());
    }
}
