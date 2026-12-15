//! Rust counterpart of upstream Blender file
//! `intern/wayland_dynload/extern/wayland_dynload_client.h`.
//!
//! Wrapper declarations for `<wayland-client.h>`: the X-macro symbol lists
//! (`WAYLAND_DYNLOAD_FN` / `WAYLAND_DYNLOAD_IFACE`, re-included by
//! the loader to resolve every symbol) and the `WaylandDynload_Client`
//! function-pointer table those symbols fill, with macros aliasing
//! each `wl_*` name to the table entry. Expressed here as the exact
//! symbol/signature tables plus the handle state; the loader lives
//! in the counterpart of `wayland_dynload_client.c`. The
//! `WAYLAND_DYNLOAD_VALIDATE` re-inclusion (checking signatures
//! against the real header) has no runtime counterpart and is
//! represented by the recorded signature strings. Self-contained
//! (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/wayland_dynload/extern/wayland_dynload_client.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 196;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Header whose functions are wrapped.
pub const WRAPPED_HEADER: &str = "<wayland-client.h>";

/// Function-pointer table struct name in the original.
pub const TABLE_STRUCT: &str = "WaylandDynload_Client";

/// Global table instance name in the original.
pub const TABLE_HANDLE: &str = "wayland_dynload_client";

/// One dynamically loaded function: symbol name plus the signature
/// declared in the table (return type and parameter list as written
/// in the original, over the real Wayland types).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionSymbol {
    pub name: &'static str,
    pub return_type: &'static str,
    pub parameters: &'static str,
}

/// Function symbols (`WAYLAND_DYNLOAD_FN` list) in declaration
/// order — the loader resolves them in this order and fails on the
/// first missing one.
pub const FUNCTION_SYMBOLS: &[FunctionSymbol] = &[
    FunctionSymbol { name: "wl_display_connect", return_type: "struct wl_display *", parameters: "const char *name" },
    FunctionSymbol { name: "wl_display_disconnect", return_type: "void", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_dispatch", return_type: "int", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_dispatch_pending", return_type: "int", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_dispatch_queue", return_type: "int", parameters: "struct wl_display *display, struct wl_event_queue *queue" },
    FunctionSymbol { name: "wl_display_dispatch_queue_pending", return_type: "int", parameters: "struct wl_display *display, struct wl_event_queue *queue" },
    FunctionSymbol { name: "wl_display_create_queue", return_type: "struct wl_event_queue *", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_get_fd", return_type: "int", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_get_protocol_error", return_type: "uint32_t", parameters: "struct wl_display *display, const struct wl_interface **interface, uint32_t *id" },
    FunctionSymbol { name: "wl_display_prepare_read", return_type: "int", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_prepare_read_queue", return_type: "int", parameters: "struct wl_display *display, struct wl_event_queue *queue" },
    FunctionSymbol { name: "wl_display_read_events", return_type: "int", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_cancel_read", return_type: "void", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_roundtrip", return_type: "int", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_flush", return_type: "int", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_display_get_error", return_type: "int", parameters: "struct wl_display *display" },
    FunctionSymbol { name: "wl_event_queue_destroy", return_type: "void", parameters: "struct wl_event_queue *queue" },
    FunctionSymbol { name: "wl_log_set_handler_client", return_type: "void", parameters: "wl_log_func_t" },
    FunctionSymbol { name: "wl_proxy_add_listener", return_type: "int", parameters: "struct wl_proxy *proxy, void (**implementation)(void), void *data" },
    FunctionSymbol { name: "wl_proxy_create_wrapper", return_type: "void *", parameters: "void *proxy" },
    FunctionSymbol { name: "wl_proxy_destroy", return_type: "void", parameters: "struct wl_proxy *proxy" },
    FunctionSymbol { name: "wl_proxy_wrapper_destroy", return_type: "void", parameters: "void *proxy_wrapper" },
    FunctionSymbol { name: "wl_proxy_marshal_flags", return_type: "struct wl_proxy *", parameters: "struct wl_proxy *proxy, uint32_t opcode, const struct wl_interface *interface, uint32_t version, uint32_t flags, ..." },
    FunctionSymbol { name: "wl_proxy_marshal_array_flags", return_type: "struct wl_proxy *", parameters: "struct wl_proxy *proxy, uint32_t opcode, const struct wl_interface *interface, uint32_t version, uint32_t flags, union wl_argument *args" },
    FunctionSymbol { name: "wl_proxy_set_queue", return_type: "void", parameters: "struct wl_proxy *proxy, struct wl_event_queue *queue" },
    FunctionSymbol { name: "wl_proxy_set_user_data", return_type: "void", parameters: "struct wl_proxy *proxy, void *user_data" },
    FunctionSymbol { name: "wl_proxy_get_user_data", return_type: "void *", parameters: "struct wl_proxy *proxy" },
    FunctionSymbol { name: "wl_proxy_get_version", return_type: "uint32_t", parameters: "struct wl_proxy *proxy" },
    FunctionSymbol { name: "wl_proxy_get_tag", return_type: "const char *const *", parameters: "struct wl_proxy *proxy" },
    FunctionSymbol { name: "wl_proxy_set_tag", return_type: "void", parameters: "struct wl_proxy *proxy, const char *const *tag" },
];

/// Interface data symbols (`WAYLAND_DYNLOAD_IFACE` list) in
/// declaration order; the loader copies each `wl_interface` struct
/// out of the library. Empty when the library exports none.
pub const INTERFACE_SYMBOLS: &[&str] = &[
    "wl_buffer_interface",
    "wl_callback_interface",
    "wl_compositor_interface",
    "wl_data_device_interface",
    "wl_data_device_manager_interface",
    "wl_data_source_interface",
    "wl_keyboard_interface",
    "wl_output_interface",
    "wl_pointer_interface",
    "wl_region_interface",
    "wl_registry_interface",
    "wl_seat_interface",
    "wl_shm_interface",
    "wl_shm_pool_interface",
    "wl_subcompositor_interface",
    "wl_subsurface_interface",
    "wl_surface_interface",
    "wl_touch_interface",
];

/// Look up a function symbol by name.
pub fn function_symbol(name: &str) -> Option<&'static FunctionSymbol> {
    FUNCTION_SYMBOLS.iter().find(|f| f.name == name)
}

/// Whether `name` is one of the interface data symbols.
pub fn is_interface_symbol(name: &str) -> bool {
    INTERFACE_SYMBOLS.contains(&name)
}

/// Total symbols the loader must resolve (functions + interfaces).
pub fn symbol_count() -> usize {
    FUNCTION_SYMBOLS.len() + INTERFACE_SYMBOLS.len()
}

/// State of the function-pointer table: which entries have been
/// resolved. The original zero-initializes the table (`= {NULL}`)
/// and fills it during init; calling through an unresolved entry
/// would crash, so init failure must be honored by callers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynloadTable {
    resolved: Vec<bool>,
    interfaces_resolved: Vec<bool>,
}

impl DynloadTable {
    /// Zero-initialized table, as at program start.
    pub fn new() -> Self {
        DynloadTable {
            resolved: vec![false; FUNCTION_SYMBOLS.len()],
            interfaces_resolved: vec![false; INTERFACE_SYMBOLS.len()],
        }
    }

    /// Mark a function symbol resolved; false if unknown.
    pub fn resolve_function(&mut self, name: &str) -> bool {
        match FUNCTION_SYMBOLS.iter().position(|f| f.name == name) {
            Some(i) => {
                self.resolved[i] = true;
                true
            }
            None => false,
        }
    }

    /// Mark an interface symbol resolved; false if unknown.
    pub fn resolve_interface(&mut self, name: &str) -> bool {
        match INTERFACE_SYMBOLS.iter().position(|i| *i == name) {
            Some(i) => {
                self.interfaces_resolved[i] = true;
                true
            }
            None => false,
        }
    }

    /// Whether every symbol is resolved (successful init).
    pub fn fully_resolved(&self) -> bool {
        self.resolved.iter().all(|r| *r) && self.interfaces_resolved.iter().all(|r| *r)
    }

    /// First unresolved symbol, in loader order (interfaces first
    /// for the client library, matching the original init).
    pub fn first_unresolved(&self) -> Option<&'static str> {
        for (i, done) in self.interfaces_resolved.iter().enumerate() {
            if !done {
                return Some(INTERFACE_SYMBOLS[i]);
            }
        }
        for (i, done) in self.resolved.iter().enumerate() {
            if !done {
                return Some(FUNCTION_SYMBOLS[i].name);
            }
        }
        None
    }
}

impl Default for DynloadTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_tables() {
        assert_eq!(symbol_count(), FUNCTION_SYMBOLS.len() + INTERFACE_SYMBOLS.len());
        assert!(function_symbol(FUNCTION_SYMBOLS[0].name).is_some());
        assert!(function_symbol("wl_no_such_function").is_none());
    }

    #[test]
    fn table_resolution() {
        let mut table = DynloadTable::new();
        assert!(!table.fully_resolved() || symbol_count() == 0);
        for iface in INTERFACE_SYMBOLS {
            assert!(table.resolve_interface(iface));
            assert!(is_interface_symbol(iface));
        }
        for func in FUNCTION_SYMBOLS {
            assert!(table.resolve_function(func.name));
        }
        assert!(table.fully_resolved());
        assert_eq!(table.first_unresolved(), None);
        assert!(!table.resolve_function("wl_no_such_function"));
    }
}
