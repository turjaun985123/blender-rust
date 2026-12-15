//! Rust counterpart of upstream Blender file
//! `intern/wayland_dynload/intern/wayland_dynload_utils.h`.
//!
//! Dynamic-loading utility declarations: the `DynamicLibrary`
//! handle type, the dlopen/dlclose/dlsym wrapper macros, and the
//! two error-reporting helpers the loaders use. Expressed as the
//! declaration table plus the macro-expansion logic over a loader
//! stand-in; implementations live in the counterpart of
//! `wayland_dynload_utils.c`. Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/wayland_dynload/intern/wayland_dynload_utils.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 32;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// dlopen flags used by `dynamic_library_open` (`RTLD_NOW`: resolve
/// all symbols eagerly so a broken library fails at open time).
pub const DLOPEN_FLAGS: &str = "RTLD_NOW";

/// Stand-in for the `DynamicLibrary` handle (`void *`): an opaque
/// identifier, `None` being the original's `NULL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DynamicLibrary(pub usize);

/// One wrapper macro of the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WrapperMacro {
    pub name: &'static str,
    /// The `<dlfcn.h>` call it expands to.
    pub expands_to: &'static str,
}

/// Wrapper macros in declaration order.
pub const WRAPPER_MACROS: &[WrapperMacro] = &[
    WrapperMacro {
        name: "dynamic_library_open",
        expands_to: "dlopen(path, RTLD_NOW)",
    },
    WrapperMacro {
        name: "dynamic_library_close",
        expands_to: "dlclose(lib)",
    },
    WrapperMacro {
        name: "dynamic_library_find",
        expands_to: "dlsym(lib, symbol)",
    },
];

/// One error-reporting helper declared by the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Helper {
    pub name: &'static str,
    pub summary: &'static str,
}

/// Helpers in declaration order.
pub const HELPERS: &[Helper] = &[
    Helper {
        name: "dynamic_library_open_array_with_error",
        summary: "loads a library from an array of candidate paths, printing an error when none opens",
    },
    Helper {
        name: "dynamic_library_find_with_error",
        summary: "finds a symbol, printing an error when it isn't found",
    },
];

/// Expansion of a wrapper macro by name.
pub fn macro_expansion(name: &str) -> Option<&'static str> {
    WRAPPER_MACROS
        .iter()
        .find(|m| m.name == name)
        .map(|m| m.expands_to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macro_table() {
        assert_eq!(WRAPPER_MACROS.len(), 3);
        assert_eq!(
            macro_expansion("dynamic_library_open"),
            Some("dlopen(path, RTLD_NOW)")
        );
        assert_eq!(macro_expansion("dynamic_library_nope"), None);
        assert_eq!(HELPERS.len(), 2);
        assert_eq!(DLOPEN_FLAGS, "RTLD_NOW");
    }
}
