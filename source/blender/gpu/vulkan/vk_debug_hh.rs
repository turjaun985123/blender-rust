//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_debug.hh` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_debug.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: debug-utils messenger modelled without Vulkan function pointers";

/// Severity bits matching VkDebugUtilsMessageSeverityFlagBitsEXT.
pub mod severity {
    pub const VERBOSE: u32 = 0x0000_0001;
    pub const INFO: u32 = 0x0000_0010;
    pub const WARNING: u32 = 0x0000_0100;
    pub const ERROR: u32 = 0x0000_1000;
}
/// Message type bits matching VkDebugUtilsMessageTypeFlagBitsEXT.
pub mod message_type {
    pub const GENERAL: u32 = 0x0000_0001;
    pub const VALIDATION: u32 = 0x0000_0002;
    pub const PERFORMANCE: u32 = 0x0000_0004;
}

/// Object types that can carry a debug label (subset, values per Vulkan spec).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Unknown = 0, Instance = 1, PhysicalDevice = 2, Device = 3, Queue = 4,
    Semaphore = 5, CommandBuffer = 6, Fence = 7, DeviceMemory = 8, Buffer = 9,
    Image = 10, Event = 11, QueryPool = 12, BufferView = 13, ImageView = 14,
    ShaderModule = 15, PipelineCache = 16, PipelineLayout = 17, RenderPass = 18,
    Pipeline = 19, DescriptorSetLayout = 20, Sampler = 21, DescriptorPool = 22,
    DescriptorSet = 23, Framebuffer = 24, CommandPool = 25,
}

pub const LABEL_SIZE: usize = 256;

/// One labelled object, as reported to the messenger callback.
#[derive(Clone, Debug)]
pub struct ObjectLabel {
    pub object_type: ObjectType,
    pub handle: u64,
    pub label: String,
}
impl ObjectLabel {
    pub fn new(object_type: ObjectType, handle: u64, label: &str) -> Self {
        let truncated: String = label.chars().take(LABEL_SIZE - 1).collect();
        Self { object_type, handle, label: truncated }
    }
}

/// Debugging-tools state: messenger lifecycle plus recorded messages.
#[derive(Debug, Default)]
pub struct VkDebuggingTools {
    pub messenger_active: bool,
    pub labels: Vec<ObjectLabel>,
    pub messages: Vec<(u32, u32, String)>,
    pub stats: u64,
}
impl VkDebuggingTools {
    pub fn init(&mut self) { self.init_messenger(); }
    pub fn deinit(&mut self) { self.destroy_messenger(); self.labels.clear(); }
    pub fn init_messenger(&mut self) { self.messenger_active = true; }
    pub fn destroy_messenger(&mut self) { self.messenger_active = false; }
    pub fn object_label(&mut self, object_type: ObjectType, handle: u64, label: &str) {
        self.labels.retain(|l| !(l.object_type == object_type && l.handle == handle));
        self.labels.push(ObjectLabel::new(object_type, handle, label));
    }
    pub fn print_labels(&self) -> Vec<String> {
        self.labels.iter()
            .map(|l| format!("{:?} {:#x}: {}", l.object_type, l.handle, l.label))
            .collect()
    }
    /// Returns true when the message should abort (error severity), matching
    /// the convention that the callback result requests no abort otherwise.
    pub fn raise_message(&mut self, sev: u32, ty: u32, message: impl Into<String>) -> bool {
        self.stats += 1;
        self.messages.push((sev, ty, message.into()));
        sev & severity::ERROR != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_replace() {
        let mut d = VkDebuggingTools::default();
        d.init();
        d.object_label(ObjectType::Buffer, 42, "a");
        d.object_label(ObjectType::Buffer, 42, "b");
        assert_eq!(d.labels.len(), 1);
        assert_eq!(d.labels[0].label, "b");
        assert!(d.raise_message(severity::ERROR, message_type::VALIDATION, "boom"));
        assert!(!d.raise_message(severity::WARNING, message_type::GENERAL, "hm"));
    }
}
