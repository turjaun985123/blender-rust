//! Rust equivalent of upstream `extern/volk/volk_impl.cc`
//! (Blender Authors, GPL-2.0-or-later): the single translation unit that
//! instantiates the vendored volk Vulkan loader for Blender.
//!
//! The C++ file does three things before including `volk.h`:
//!
//! 1. defines `VOLK_IMPLEMENTATION`, so the header pulls in `volk.c` and
//!    this unit contains the loader implementation and the global
//!    function-pointer definitions;
//! 2. selects the Vulkan platform surface extensions for the host OS
//!    (Win32 on Windows, Metal on Apple platforms, Wayland + Xlib
//!    elsewhere);
//! 3. defines `VOLK_NAMESPACE` and `VOLK_NO_GLOBAL_PROTOTYPES`, because
//!    Blender uses per-device symbol tables: hiding the global device
//!    prototypes and namespacing the instance symbols turns most
//!    "extension not loaded" mistakes from runtime null-pointer calls
//!    into compile-time errors. (A runtime failure is still possible
//!    when an extension is not enabled or the driver lacks it.)
//!
//! This module models that configuration as data: the platform choice,
//! the preprocessor definitions in order, and a renderer that reproduces
//! the translation unit.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/volk/volk_impl.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 24;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Host platform families the upstream `#ifdef` chain distinguishes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform {
    /// `_WIN32`
    Windows,
    /// `__APPLE__`
    Apple,
    /// Everything else (Linux/BSD desktops in practice).
    Other,
}

impl Platform {
    /// The platform this build targets, mirroring the preprocessor
    /// selection: Windows first, then Apple, then the fallback.
    pub const fn current() -> Self {
        if cfg!(windows) {
            Platform::Windows
        } else if cfg!(target_vendor = "apple") {
            Platform::Apple
        } else {
            Platform::Other
        }
    }

    /// Vulkan platform macros defined for this platform, in order.
    pub const fn platform_defines(self) -> &'static [&'static str] {
        match self {
            Platform::Windows => &["VK_USE_PLATFORM_WIN32_KHR"],
            Platform::Apple => &["VK_USE_PLATFORM_METAL_EXT"],
            Platform::Other => &["VK_USE_PLATFORM_WAYLAND_KHR", "VK_USE_PLATFORM_XLIB_KHR"],
        }
    }
}

/// Instantiate the volk implementation in this translation unit.
pub const VOLK_IMPLEMENTATION: bool = true;
/// Put the instance symbols in the `volk` namespace (C++ only upstream).
pub const VOLK_NAMESPACE: bool = true;
/// Hide the global device prototypes; Blender loads per-device tables.
pub const VOLK_NO_GLOBAL_PROTOTYPES: bool = true;

/// Header included after the definitions above.
pub const INCLUDED_HEADER: &str = "volk.h";

/// All preprocessor definitions the file establishes for a platform, in
/// the order they appear: implementation first, then the platform
/// selection, then Blender's namespace/prototype policy.
pub fn defines(platform: Platform) -> Vec<&'static str> {
    let mut out = vec!["VOLK_IMPLEMENTATION"];
    out.extend_from_slice(platform.platform_defines());
    out.push("VOLK_NAMESPACE");
    out.push("VOLK_NO_GLOBAL_PROTOTYPES");
    out
}

/// Render the equivalent C++ translation unit for a platform.
pub fn render_translation_unit(platform: Platform) -> String {
    let mut out = String::from("#define VOLK_IMPLEMENTATION\n");
    for define in platform.platform_defines() {
        out.push_str(&format!("#define {define}\n"));
    }
    out.push_str("#define VOLK_NAMESPACE\n#define VOLK_NO_GLOBAL_PROTOTYPES\n\n");
    out.push_str(&format!("#include \"{INCLUDED_HEADER}\"\n"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_defines_match_upstream() {
        assert_eq!(Platform::Windows.platform_defines(), ["VK_USE_PLATFORM_WIN32_KHR"]);
        assert_eq!(Platform::Apple.platform_defines(), ["VK_USE_PLATFORM_METAL_EXT"]);
        assert_eq!(
            Platform::Other.platform_defines(),
            ["VK_USE_PLATFORM_WAYLAND_KHR", "VK_USE_PLATFORM_XLIB_KHR"]
        );
    }

    #[test]
    fn define_order_is_implementation_platform_policy() {
        let defs = defines(Platform::Other);
        assert_eq!(defs.first(), Some(&"VOLK_IMPLEMENTATION"));
        assert_eq!(defs[defs.len() - 2..], ["VOLK_NAMESPACE", "VOLK_NO_GLOBAL_PROTOTYPES"]);
        let text = render_translation_unit(Platform::Windows);
        assert!(text.ends_with("#include \"volk.h\"\n"));
        assert!(text.contains("#define VK_USE_PLATFORM_WIN32_KHR\n"));
    }
}
