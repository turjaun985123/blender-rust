//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_debug.cc` (write-only conversion).
//! Self-contained: local stand-in Vulkan/GPU types, no external crates.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_debug.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 299;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: callback formatting modelled; no Vulkan messenger creation";

/// Severity bits (VkDebugUtilsMessageSeverityFlagBitsEXT values).
pub const SEVERITY_VERBOSE: u32 = 0x1;
pub const SEVERITY_INFO: u32 = 0x10;
pub const SEVERITY_WARNING: u32 = 0x100;
pub const SEVERITY_ERROR: u32 = 0x1000;

pub fn severity_name(sev: u32) -> &'static str {
    if sev & SEVERITY_ERROR != 0 { "ERROR" }
    else if sev & SEVERITY_WARNING != 0 { "WARNING" }
    else if sev & SEVERITY_INFO != 0 { "INFO" }
    else { "VERBOSE" }
}
pub fn message_type_name(ty: u32) -> &'static str {
    match ty {
        0x1 => "GENERAL",
        0x2 => "VALIDATION",
        0x4 => "PERFORMANCE",
        _ => "UNKNOWN",
    }
}

#[derive(Clone, Debug, Default)]
pub struct CallbackData {
    pub message_id_name: String,
    pub message_id_number: i32,
    pub message: String,
    pub queue_labels: Vec<String>,
    pub command_buffer_labels: Vec<String>,
    pub objects: Vec<(u32, u64, String)>,
}

/// Format one validation message the way the messenger callback prints it:
/// severity/type header, id, message, then label stacks and objects.
pub fn format_callback(sev: u32, ty: u32, data: &CallbackData) -> String {
    let mut out = format!(
        "[{}][{}] {} ({}): {}",
        severity_name(sev), message_type_name(ty),
        data.message_id_name, data.message_id_number, data.message
    );
    for label in &data.queue_labels {
        out.push_str(&format!("\n  queue label: {label}"));
    }
    for label in &data.command_buffer_labels {
        out.push_str(&format!("\n  command buffer label: {label}"));
    }
    for (object_type, handle, name) in &data.objects {
        out.push_str(&format!("\n  object type={object_type} handle={handle:#x} name={name}"));
    }
    out
}

/// Messenger lifecycle + counters.
#[derive(Debug, Default)]
pub struct DebugMessenger {
    pub active: bool,
    pub message_count: u64,
    pub error_count: u64,
    pub last_formatted: String,
}
impl DebugMessenger {
    pub fn init(&mut self) { self.active = true; }
    pub fn deinit(&mut self) { self.active = false; }
    /// Callback entry: records and formats; never requests abort.
    pub fn on_message(&mut self, sev: u32, ty: u32, data: &CallbackData) -> bool {
        if !self.active { return false; }
        self.message_count += 1;
        if sev & SEVERITY_ERROR != 0 { self.error_count += 1; }
        self.last_formatted = format_callback(sev, ty, data);
        false
    }
    pub fn object_label(&self, object_type: u32, handle: u64, label: &str) -> String {
        format!("label type={object_type} handle={handle:#x}: {label}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formatting_includes_labels() {
        let data = CallbackData {
            message_id_name: "VUID-x".into(), message_id_number: 3,
            message: "bad".into(), queue_labels: vec!["q".into()],
            ..Default::default()
        };
        let s = format_callback(SEVERITY_ERROR, 0x2, &data);
        assert!(s.contains("ERROR"));
        assert!(s.contains("queue label: q"));
        let mut m = DebugMessenger::default();
        m.init();
        assert!(!m.on_message(SEVERITY_ERROR, 0x2, &data));
        assert_eq!(m.error_count, 1);
    }
}
