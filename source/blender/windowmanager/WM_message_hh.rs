//! Umbrella header: the original file only re-exports the message-bus
//! header (`message_bus/wm_message_bus.hh`) so includers of
//! `WM_message.hh` see the full message-bus API. This module records
//! that re-export and the symbols it brings into scope; the message-bus
//! types themselves live with their own mirrored file.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/WM_message.hh";
pub const ORIGINAL_LINES: u32 = 11;
pub const STATUS: &str = "written";

/// Header re-exported by the original (IWYU export pragma).
pub const REEXPORTED_HEADER: &str = "message_bus/wm_message_bus.hh";

/// Types made visible through the re-export.
pub const REEXPORTED_TYPES: &[&str] = &[
    "wmMsg",
    "wmMsgBus",
    "wmMsgSubscribeKey",
    "wmMsgSubscribeValue",
    "wmMsgSubscribeValueLink",
    "wmMsgTypeInfo",
    "wmMsgParams_Static",
    "wmMsg_Static",
    "wmMsgSubscribeKey_Static",
    "wmMsgParams_RemoteIO",
    "wmMsg_RemoteIO",
    "wmMsgSubscribeKey_RemoteIO",
    "wmMsgParams_RNA",
    "wmMsg_RNA",
    "wmMsgSubscribeKey_RNA",
    "wmMsgNotifyFn",
    "wmMsgSubscribeValueFreeDataFn",
    "wmMsgSubscribeValueUpdateIdFn",
];

/// Functions and macros made visible through the re-export.
pub const REEXPORTED_FUNCTIONS: &[&str] = &[
    "WM_msgbus_types_init",
    "WM_msgbus_create",
    "WM_msgbus_destroy",
    "WM_msgbus_clear_by_owner",
    "WM_msg_dump",
    "WM_msgbus_handle",
    "WM_msg_publish_with_key",
    "WM_msg_subscribe_with_key",
    "WM_msg_id_update",
    "WM_msg_id_remove",
    "WM_msgtypeinfo_init_static",
    "WM_msg_lookup_static",
    "WM_msg_publish_static_params",
    "WM_msg_publish_static",
    "WM_msg_subscribe_static_params",
    "WM_msg_subscribe_static",
    "WM_msgtypeinfo_init_remote_io",
    "WM_msg_lookup_remote_io",
    "WM_msg_publish_remote_io_params",
    "WM_msg_publish_remote_io",
    "WM_msg_subscribe_remote_io_params",
    "WM_msg_subscribe_remote_io",
    "WM_msgtypeinfo_init_rna",
    "WM_msg_lookup_rna",
    "WM_msg_publish_rna_params",
    "WM_msg_publish_rna",
    "WM_msg_subscribe_rna_params",
    "WM_msg_subscribe_rna",
    "WM_msg_subscribe_ID",
    "WM_msg_publish_ID",
    "WM_msg_publish_rna_prop",
    "WM_msg_subscribe_rna_prop",
];

pub fn reexports_type(name: &str) -> bool {
    REEXPORTED_TYPES.contains(&name)
}

pub fn reexports_function(name: &str) -> bool {
    REEXPORTED_FUNCTIONS.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reexport_surface() {
        assert_eq!(REEXPORTED_HEADER, "message_bus/wm_message_bus.hh");
        assert!(reexports_type("wmMsgBus"));
        assert!(reexports_function("WM_msg_publish_ID"));
        assert!(!reexports_function("WM_operator_call"));
    }
}
