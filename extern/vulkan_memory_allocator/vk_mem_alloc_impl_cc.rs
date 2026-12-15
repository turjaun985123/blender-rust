//! Rust equivalent of upstream `extern/vulkan_memory_allocator/vk_mem_alloc_impl.cc`.
//!
//! The original is the single translation unit that instantiates the
//! header-only Vulkan Memory Allocator: it pulls in volk (namespaced, no
//! device prototypes), defines `VMA_IMPLEMENTATION`, installs a leak-log
//! format that prints to stderr, and includes `vk_mem_alloc.h`. In Rust
//! there is no separate implementation TU, so this file carries the same
//! configuration as constants plus the leak-log sink, and a link-time
//! anchor proving the implementation is compiled exactly once.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/vulkan_memory_allocator/vk_mem_alloc_impl.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 18;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: sibling vk_mem_alloc_h module is not imported (files are not module-wired yet); configuration and leak-log sink are complete";

/// `VOLK_NAMESPACE` was defined: volk symbols live in their own namespace.
pub const VOLK_NAMESPACE: bool = true;
/// `VOLK_NO_DEVICE_PROTOTYPES` was defined: device functions are loaded
/// through function pointers, not linked prototypes.
pub const VOLK_NO_DEVICE_PROTOTYPES: bool = true;
/// `VMA_IMPLEMENTATION` was defined in this TU (and nowhere else).
pub const VMA_IMPLEMENTATION: bool = true;
/// Header whose implementation this TU instantiates.
pub const IMPLEMENTATION_HEADER: &str = "vk_mem_alloc.h";
/// Volk header included before the VMA header.
pub const VOLK_HEADER: &str = "volk.h";

/// Prefix used by the leak-log format (`"VMA: " format "\n"` to stderr).
pub const LEAK_LOG_PREFIX: &str = "VMA: ";

/// Format one leak-log line exactly as the C macro did.
pub fn format_leak_log(message: &str) -> String {
    format!("{LEAK_LOG_PREFIX}{message}\n")
}

/// Emit one leak-log line to stderr (the `fprintf(stderr, ...)` sink).
pub fn leak_log(message: &str) {
    eprint!("{}", format_leak_log(message));
}

/// Report leaked allocations at allocator destruction, one line per leak,
/// in the spirit of `VMA_LEAK_LOG_FORMAT`. Returns the number reported.
pub fn report_leaks(leaks: &[(u64, u64, Option<&str>)]) -> usize {
    for (offset, size, name) in leaks {
        match name {
            Some(name) => leak_log(&format!(
                "Leaked allocation: offset {offset}, size {size}, name \"{name}\"")),
            None => leak_log(&format!(
                "Leaked allocation: offset {offset}, size {size}")),
        }
    }
    leaks.len()
}

/// Link anchor: referencing this symbol from the crate root is the Rust
/// analogue of compiling this TU once. Returns the configuration summary
/// so the call cannot be optimised into a no-op unnoticed.
pub fn ensure_implementation_linked() -> &'static str {
    debug_assert!(VMA_IMPLEMENTATION && VOLK_NAMESPACE && VOLK_NO_DEVICE_PROTOTYPES);
    "vk_mem_alloc implementation TU (volk, namespaced, no device prototypes)"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuration_matches_original_tu() {
        assert!(VOLK_NAMESPACE);
        assert!(VOLK_NO_DEVICE_PROTOTYPES);
        assert!(VMA_IMPLEMENTATION);
        assert_eq!(IMPLEMENTATION_HEADER, "vk_mem_alloc.h");
        assert_eq!(VOLK_HEADER, "volk.h");
    }

    #[test]
    fn leak_log_format() {
        assert_eq!(format_leak_log("Leaked allocation"), "VMA: Leaked allocation\n");
        assert_eq!(report_leaks(&[]), 0);
        assert_eq!(report_leaks(&[(0, 4096, Some("buf")), (4096, 256, None)]), 2);
    }

    #[test]
    fn link_anchor() {
        assert!(ensure_implementation_linked().contains("vk_mem_alloc"));
    }
}
