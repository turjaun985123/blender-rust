//! Rust counterpart of upstream Blender file
//! `intern/dbus_dynload/extern/dbus_dynload.h`.
//!
//! Wrapper declarations for `<dbus/dbus.h>`: the `DBusDynload`
//! struct of function pointers that `dbus_dynload_init` fills by
//! resolving symbols from the runtime-loaded libdbus, plus the
//! macros that let callers write plain `dbus_error_init(...)` and
//! have it dispatch through the table. The header is written to be
//! included three ways: with `DBUS_DYNLOAD_FN` defined it expands
//! to a bare symbol list (the loader's resolution loop); with
//! `DBUS_DYNLOAD_VALIDATE` it re-declares the functions so the
//! compiler checks the table's signatures against the real header;
//! otherwise it declares the struct and the dispatch macros.
//!
//! Here the symbol list, the table (as resolved-address slots), and
//! the call surface (as the [`DbusFunctions`] trait over stand-in
//! handle types) are modeled. Omissions: the real libdbus types
//! from `<dbus/dbus.h>` and the C function-pointer fields/macros
//! are not reproduced; handles are opaque identifiers and the
//! variadic `dbus_message_append_args` takes a slice of typed
//! arguments instead of C varargs.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/dbus_dynload/extern/dbus_dynload.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 144;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: libdbus types from <dbus/dbus.h> and C function-pointer table/dispatch macros not reproduced; symbol list, address-slot table and call surface modeled over stand-in handles";

/// Every symbol the loader resolves, in the header's order. This is
/// the `DBUS_DYNLOAD_FN` expansion list and also the field order of
/// `struct DBusDynload`; the two must stay in sync, which the
/// original achieves by generating both from this one header.
pub const SYMBOL_NAMES: &[&str] = &[
    "dbus_error_init",
    "dbus_error_is_set",
    "dbus_error_free",
    "dbus_message_new_method_call",
    "dbus_message_append_args",
    "dbus_message_is_signal",
    "dbus_message_unref",
    "dbus_connection_send_with_reply_and_block",
    "dbus_connection_read_write_dispatch",
    "dbus_connection_get_dispatch_status",
    "dbus_connection_get_unix_fd",
    "dbus_connection_set_exit_on_disconnect",
    "dbus_connection_add_filter",
    "dbus_connection_flush",
    "dbus_connection_close",
    "dbus_connection_unref",
    "dbus_message_iter_init",
    "dbus_message_iter_next",
    "dbus_message_iter_get_arg_type",
    "dbus_message_iter_recurse",
    "dbus_message_iter_get_basic",
    "dbus_bus_get_private",
    "dbus_bus_add_match",
];

/// Number of wrapped functions.
pub const SYMBOL_COUNT: usize = 23;

/// `dbus_bool_t`: libdbus's boolean, a 32-bit integer.
pub type DbusBool = i32;

/// Opaque stand-in for `DBusError`. In libdbus it is a struct with
/// `name`/`message` strings; here it is an identifier plus the
/// set/unset state the wrappers test.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DbusError {
    pub id: u64,
    pub is_set: bool,
    pub name: Option<String>,
    pub message: Option<String>,
}

/// Opaque stand-in for `DBusMessage *`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DbusMessage(pub u64);

/// Opaque stand-in for `DBusConnection *`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DbusConnection(pub u64);

/// Opaque stand-in for `DBusMessageIter`: an iterator cursor over a
/// message's arguments, identified by the message it walks and its
/// position. The real struct is caller-allocated with internal
/// fields libdbus manages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DbusMessageIter {
    pub message: u64,
    pub position: u32,
}

/// `DBusDispatchStatus`: whether a connection has data left to
/// dispatch. Discriminants are the libdbus values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DbusDispatchStatus {
    /// `DBUS_DISPATCH_DATA_REMAINS`
    DataRemains = 0,
    /// `DBUS_DISPATCH_COMPLETE`
    Complete = 1,
    /// `DBUS_DISPATCH_NEED_MEMORY`
    NeedMemory = 2,
}

/// `DBusBusType`: which bus `dbus_bus_get_private` connects to.
/// Discriminants are the libdbus values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DbusBusType {
    /// `DBUS_BUS_SESSION`
    Session = 0,
    /// `DBUS_BUS_SYSTEM`
    System = 1,
    /// `DBUS_BUS_STARTER`
    Starter = 2,
}

/// `DBusHandlerResult`, returned by message filter functions.
/// Discriminants are the libdbus values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DbusHandlerResult {
    /// `DBUS_HANDLER_RESULT_HANDLED`
    Handled = 0,
    /// `DBUS_HANDLER_RESULT_NOT_YET_HANDLED`
    NotYetHandled = 1,
    /// `DBUS_HANDLER_RESULT_NEED_MEMORY`
    NeedMemory = 2,
}

/// Stand-in for `DBusHandleMessageFunction`, the filter callback
/// registered with `dbus_connection_add_filter`. The user-data
/// pointer becomes an opaque identifier.
pub type DbusHandleMessageFunction =
    fn(connection: DbusConnection, message: DbusMessage, user_data: u64) -> DbusHandlerResult;

/// Stand-in for `DBusFreeFunction`, called to release a filter's
/// user data when the filter is removed.
pub type DbusFreeFunction = fn(user_data: u64);

/// One argument to `dbus_message_append_args`. The original is
/// variadic: `(type, &value)` pairs terminated by
/// `DBUS_TYPE_INVALID`. The type codes are the libdbus
/// `DBUS_TYPE_*` character constants.
#[derive(Debug, Clone, PartialEq)]
pub enum DbusArg {
    /// `DBUS_TYPE_BYTE` ('y')
    Byte(u8),
    /// `DBUS_TYPE_BOOLEAN` ('b')
    Boolean(DbusBool),
    /// `DBUS_TYPE_INT16` ('n')
    Int16(i16),
    /// `DBUS_TYPE_UINT16` ('q')
    UInt16(u16),
    /// `DBUS_TYPE_INT32` ('i')
    Int32(i32),
    /// `DBUS_TYPE_UINT32` ('u')
    UInt32(u32),
    /// `DBUS_TYPE_INT64` ('x')
    Int64(i64),
    /// `DBUS_TYPE_UINT64` ('t')
    UInt64(u64),
    /// `DBUS_TYPE_DOUBLE` ('d')
    Double(f64),
    /// `DBUS_TYPE_STRING` ('s')
    String(String),
    /// `DBUS_TYPE_OBJECT_PATH` ('o')
    ObjectPath(String),
    /// `DBUS_TYPE_SIGNATURE` ('g')
    Signature(String),
    /// `DBUS_TYPE_UNIX_FD` ('h')
    UnixFd(i32),
}

impl DbusArg {
    /// The `DBUS_TYPE_*` code character for this argument.
    pub fn type_code(&self) -> u8 {
        match self {
            DbusArg::Byte(_) => b'y',
            DbusArg::Boolean(_) => b'b',
            DbusArg::Int16(_) => b'n',
            DbusArg::UInt16(_) => b'q',
            DbusArg::Int32(_) => b'i',
            DbusArg::UInt32(_) => b'u',
            DbusArg::Int64(_) => b'x',
            DbusArg::UInt64(_) => b't',
            DbusArg::Double(_) => b'd',
            DbusArg::String(_) => b's',
            DbusArg::ObjectPath(_) => b'o',
            DbusArg::Signature(_) => b'g',
            DbusArg::UnixFd(_) => b'h',
        }
    }
}

/// `DBUS_TYPE_INVALID`: the terminator code (0) ending the argument
/// list of `dbus_message_append_args`, and the value
/// `dbus_message_iter_get_arg_type` returns at the end of a message.
pub const DBUS_TYPE_INVALID: i32 = 0;

/// The `DBusDynload` function-pointer table, as resolved symbol
/// addresses in [`SYMBOL_NAMES`] order. A `None` slot is a `NULL`
/// function pointer: the state before initialization, and the
/// state the loader restores (by zeroing the struct) when any
/// symbol fails to resolve. Callers must only dispatch through the
/// table after `dbus_dynload_init` has returned true, exactly as
/// with the original macros.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbusDynload {
    pub slots: [Option<usize>; SYMBOL_COUNT],
}

impl Default for DbusDynload {
    fn default() -> Self {
        Self::ZEROED
    }
}

impl DbusDynload {
    /// The zeroed table: `struct DBusDynload dbus_dynload = {NULL}`.
    pub const ZEROED: Self = Self {
        slots: [None; SYMBOL_COUNT],
    };

    /// Index of `symbol` in the table, if it is a wrapped function.
    pub fn index_of(symbol: &str) -> Option<usize> {
        SYMBOL_NAMES.iter().position(|name| *name == symbol)
    }

    /// The resolved address for `symbol`, if present and resolved.
    pub fn address_of(&self, symbol: &str) -> Option<usize> {
        Self::index_of(symbol).and_then(|index| self.slots[index])
    }

    /// Whether every slot is resolved, i.e. initialization fully
    /// succeeded.
    pub fn is_complete(&self) -> bool {
        self.slots.iter().all(Option::is_some)
    }

    /// Names of the symbols not yet resolved, in table order.
    pub fn missing(&self) -> Vec<&'static str> {
        SYMBOL_NAMES
            .iter()
            .zip(self.slots.iter())
            .filter(|(_, slot)| slot.is_none())
            .map(|(name, _)| *name)
            .collect()
    }

    /// Zero the table, as the loader does with `memset` when a
    /// symbol lookup fails partway through initialization.
    pub fn clear(&mut self) {
        *self = Self::ZEROED;
    }
}

/// The wrapped libdbus call surface: one method per table entry, in
/// table order, with the original signatures translated to the
/// stand-in types above. This is what the dispatch macros expose to
/// callers once the table is loaded.
pub trait DbusFunctions {
    fn dbus_error_init(&mut self, error: &mut DbusError);
    fn dbus_error_is_set(&mut self, error: &DbusError) -> DbusBool;
    fn dbus_error_free(&mut self, error: &mut DbusError);
    fn dbus_message_new_method_call(
        &mut self,
        bus_name: &str,
        path: &str,
        iface: &str,
        method: &str,
    ) -> Option<DbusMessage>;
    fn dbus_message_append_args(
        &mut self,
        message: DbusMessage,
        args: &[DbusArg],
    ) -> DbusBool;
    fn dbus_message_is_signal(
        &mut self,
        message: DbusMessage,
        iface: &str,
        signal_name: &str,
    ) -> DbusBool;
    fn dbus_message_unref(&mut self, message: DbusMessage);
    fn dbus_connection_send_with_reply_and_block(
        &mut self,
        connection: DbusConnection,
        message: DbusMessage,
        timeout_milliseconds: i32,
        error: &mut DbusError,
    ) -> Option<DbusMessage>;
    fn dbus_connection_read_write_dispatch(
        &mut self,
        connection: DbusConnection,
        timeout_milliseconds: i32,
    ) -> DbusBool;
    fn dbus_connection_get_dispatch_status(
        &mut self,
        connection: DbusConnection,
    ) -> DbusDispatchStatus;
    fn dbus_connection_get_unix_fd(
        &mut self,
        connection: DbusConnection,
    ) -> (DbusBool, i32);
    fn dbus_connection_set_exit_on_disconnect(
        &mut self,
        connection: DbusConnection,
        exit_on_disconnect: DbusBool,
    );
    fn dbus_connection_add_filter(
        &mut self,
        connection: DbusConnection,
        function: DbusHandleMessageFunction,
        user_data: u64,
        free_data_function: Option<DbusFreeFunction>,
    ) -> DbusBool;
    fn dbus_connection_flush(&mut self, connection: DbusConnection);
    fn dbus_connection_close(&mut self, connection: DbusConnection);
    fn dbus_connection_unref(&mut self, connection: DbusConnection);
    fn dbus_message_iter_init(
        &mut self,
        message: DbusMessage,
    ) -> (DbusBool, DbusMessageIter);
    fn dbus_message_iter_next(&mut self, iter: &mut DbusMessageIter) -> DbusBool;
    fn dbus_message_iter_get_arg_type(&mut self, iter: &DbusMessageIter) -> i32;
    fn dbus_message_iter_recurse(
        &mut self,
        iter: &DbusMessageIter,
    ) -> DbusMessageIter;
    /// Reads the basic-typed value at `iter`. The original writes
    /// through a `void *`; here the value comes back as a
    /// [`DbusArg`], or `None` for container/invalid types.
    fn dbus_message_iter_get_basic(&mut self, iter: &DbusMessageIter) -> Option<DbusArg>;
    fn dbus_bus_get_private(
        &mut self,
        bus_type: DbusBusType,
        error: &mut DbusError,
    ) -> Option<DbusConnection>;
    fn dbus_bus_add_match(
        &mut self,
        connection: DbusConnection,
        rule: &str,
        error: &mut DbusError,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_list_shape() {
        assert_eq!(SYMBOL_NAMES.len(), SYMBOL_COUNT);
        assert_eq!(SYMBOL_NAMES[0], "dbus_error_init");
        assert_eq!(SYMBOL_NAMES[SYMBOL_COUNT - 1], "dbus_bus_add_match");
        // No duplicates: each name is one table slot.
        for (index, name) in SYMBOL_NAMES.iter().enumerate() {
            assert_eq!(DbusDynload::index_of(name), Some(index));
        }
        assert_eq!(DbusDynload::index_of("dbus_not_wrapped"), None);
    }

    #[test]
    fn zeroed_table_is_all_missing() {
        let table = DbusDynload::default();
        assert!(!table.is_complete());
        assert_eq!(table.missing().len(), SYMBOL_COUNT);
        assert_eq!(table.address_of("dbus_error_init"), None);
        assert_eq!(table.address_of("dbus_not_wrapped"), None);
    }

    #[test]
    fn filled_table_and_clear() {
        let mut table = DbusDynload::ZEROED;
        for (index, slot) in table.slots.iter_mut().enumerate() {
            *slot = Some(0x1000 + index);
        }
        assert!(table.is_complete());
        assert!(table.missing().is_empty());
        assert_eq!(
            table.address_of("dbus_bus_get_private"),
            Some(0x1000 + SYMBOL_COUNT - 2)
        );
        table.clear();
        assert_eq!(table, DbusDynload::ZEROED);
    }

    #[test]
    fn arg_type_codes() {
        assert_eq!(DbusArg::Byte(1).type_code(), b'y');
        assert_eq!(DbusArg::String("x".to_string()).type_code(), b's');
        assert_eq!(DbusArg::UnixFd(3).type_code(), b'h');
        assert_eq!(DBUS_TYPE_INVALID, 0);
    }

    #[test]
    fn enum_discriminants_match_libdbus() {
        assert_eq!(DbusDispatchStatus::DataRemains as i32, 0);
        assert_eq!(DbusDispatchStatus::Complete as i32, 1);
        assert_eq!(DbusDispatchStatus::NeedMemory as i32, 2);
        assert_eq!(DbusBusType::Session as i32, 0);
        assert_eq!(DbusBusType::System as i32, 1);
        assert_eq!(DbusBusType::Starter as i32, 2);
        assert_eq!(DbusHandlerResult::Handled as i32, 0);
        assert_eq!(DbusHandlerResult::NotYetHandled as i32, 1);
        assert_eq!(DbusHandlerResult::NeedMemory as i32, 2);
    }
}
